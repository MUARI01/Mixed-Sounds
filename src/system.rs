use crate::localization::{text, Language};
use eframe::egui;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use windows_sys::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, ERROR_SUCCESS, HANDLE, HWND, LPARAM, LRESULT,
    POINT, RECT, WPARAM,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, VK_F10, VK_F9,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreateIconFromResourceEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyIcon, DestroyMenu, DestroyWindow, DispatchMessageW, FindWindowW, GetCursorPos,
    GetMessageW, GetWindowLongPtrW, GetWindowRect, LoadIconW, MessageBoxW, PostMessageW,
    PostQuitMessage, RegisterClassExW, SendMessageW, SetForegroundWindow, SetWindowLongPtrW,
    SetWindowPos, ShowWindow, TrackPopupMenu, TranslateMessage, GWLP_USERDATA, GWL_EXSTYLE, HICON,
    ICON_BIG, ICON_SMALL, IDI_APPLICATION, LR_DEFAULTSIZE, MB_ICONERROR, MB_OK, MF_SEPARATOR,
    MF_STRING, MSG, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SW_RESTORE, SW_SHOW, SW_SHOWNA, TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    WM_APP, WM_CLOSE, WM_CONTEXTMENU, WM_DESTROY, WM_HOTKEY, WM_LBUTTONDBLCLK, WM_LBUTTONUP,
    WM_NULL, WM_RBUTTONUP, WM_SETICON, WM_USER, WNDCLASSEXW, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
    WS_POPUP,
};

const WM_TRAYICON: u32 = WM_USER + 1;
const WM_UPDATE_HOTKEY: u32 = WM_APP + 1;
const WM_SHUTDOWN_BRIDGE: u32 = WM_APP + 2;
const WM_UPDATE_LANGUAGE: u32 = WM_APP + 3;
const WM_SHOW_EXISTING_INSTANCE: u32 = WM_APP + 4;

const HOTKEY_ID: i32 = 1;
const TRAY_ICON_ID: u32 = 1;

const MENU_TOGGLE_WINDOW: usize = 1001;
const MENU_QUIT: usize = 1003;

const RUN_KEY_PATH: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const STARTUP_VALUE_NAME: &str = "MixedSounds";
const APP_ICON_ICO: &[u8] = include_bytes!("../mixedsounds.ico");
const SINGLE_INSTANCE_MUTEX_NAME: &str = "Local\\MixedSoundsB.SingleInstance";

static MAIN_WINDOW_EX_STYLE: AtomicIsize = AtomicIsize::new(0);
static MAIN_WINDOW_POSITION: Mutex<Option<(i32, i32)>> = Mutex::new(None);

pub struct SingleInstanceGuard(HANDLE);

impl SingleInstanceGuard {
    pub fn acquire() -> Result<Option<Self>, std::io::Error> {
        let name = to_wide(SINGLE_INSTANCE_MUTEX_NAME);
        let handle = unsafe { CreateMutexW(null(), 0, name.as_ptr()) };
        if handle.is_null() {
            return Err(std::io::Error::last_os_error());
        }
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            unsafe {
                CloseHandle(handle);
            }
            Ok(None)
        } else {
            Ok(Some(Self(handle)))
        }
    }
}

impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub fn activate_existing_instance() -> bool {
    let class_name = to_wide("MixedSoundsBridgeClass");
    let window_name = to_wide("MixedSoundsBridgeWindow");

    for _ in 0..100 {
        let hwnd = unsafe { FindWindowW(class_name.as_ptr(), window_name.as_ptr()) };
        if !hwnd.is_null() && unsafe { PostMessageW(hwnd, WM_SHOW_EXISTING_INSTANCE, 0, 0) } != 0 {
            return true;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    false
}

pub fn show_startup_error(message: &str) {
    let title = to_wide("Mixed Sounds");
    let message = to_wide(message);
    unsafe {
        MessageBoxW(
            null_mut(),
            message.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotkeyConfig {
    pub modifiers: u32,
    pub virtual_key: u32,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            modifiers: MOD_ALT | MOD_SHIFT,
            virtual_key: b'S' as u32,
        }
    }
}

impl HotkeyConfig {
    pub const fn disabled() -> Self {
        Self {
            modifiers: 0,
            virtual_key: 0,
        }
    }

    pub fn from_legacy_index(index: usize) -> Self {
        match index {
            1 => Self {
                modifiers: MOD_CONTROL | MOD_SHIFT,
                virtual_key: b'A' as u32,
            },
            2 => Self {
                modifiers: MOD_CONTROL | MOD_SHIFT,
                virtual_key: b'S' as u32,
            },
            3 => Self {
                modifiers: MOD_CONTROL | MOD_ALT,
                virtual_key: b'M' as u32,
            },
            4 => Self {
                modifiers: 0,
                virtual_key: VK_F9 as u32,
            },
            5 => Self {
                modifiers: MOD_CONTROL | MOD_SHIFT,
                virtual_key: b'D' as u32,
            },
            6 => Self {
                modifiers: 0,
                virtual_key: VK_F10 as u32,
            },
            _ => Self::disabled(),
        }
    }

    pub fn from_saved(value: &str) -> Option<Self> {
        if let Ok(index) = value.parse::<usize>() {
            return Some(Self::from_legacy_index(index));
        }

        let (modifiers, virtual_key) = value.split_once(',')?;
        let config = Self {
            modifiers: modifiers.parse().ok()?,
            virtual_key: virtual_key.parse().ok()?,
        };
        (config.is_disabled() || config.is_valid()).then_some(config)
    }

    pub fn encode(self) -> String {
        format!("{},{}", self.modifiers, self.virtual_key)
    }

    pub fn is_disabled(self) -> bool {
        self.modifiers == 0 && self.virtual_key == 0
    }

    pub fn is_valid(self) -> bool {
        let supported_modifiers = MOD_CONTROL | MOD_ALT | MOD_SHIFT;
        let is_function_key = (0x70..=0x87).contains(&self.virtual_key);
        self.virtual_key != 0
            && self.virtual_key <= 0xFF
            && self.modifiers & !supported_modifiers == 0
            && (self.modifiers != 0 || is_function_key)
    }

    pub fn label(self, language: Language) -> String {
        if self.is_disabled() {
            return text(language, "Yok").into();
        }

        let mut parts = Vec::new();
        if self.modifiers & MOD_CONTROL != 0 {
            parts.push(text(language, "Ctrl").to_string());
        }
        if self.modifiers & MOD_ALT != 0 {
            parts.push(text(language, "Alt").to_string());
        }
        if self.modifiers & MOD_SHIFT != 0 {
            parts.push(text(language, "Shift").to_string());
        }

        let key = match self.virtual_key {
            0x30..=0x39 | 0x41..=0x5A => char::from_u32(self.virtual_key)
                .map(|ch| ch.to_string())
                .unwrap_or_else(|| format!("Tuş 0x{:02X}", self.virtual_key)),
            0x70..=0x87 => format!("F{}", self.virtual_key - 0x6F),
            0x08 => text(language, "Backspace").into(),
            0x09 => text(language, "Tab").into(),
            0x0D => text(language, "Enter").into(),
            0x1B => text(language, "Esc").into(),
            0x20 => text(language, "Space").into(),
            0x21 => text(language, "Page Up").into(),
            0x22 => text(language, "Page Down").into(),
            0x23 => text(language, "End").into(),
            0x24 => text(language, "Home").into(),
            0x25 => text(language, "Sol Ok").into(),
            0x26 => text(language, "Yukarı Ok").into(),
            0x27 => text(language, "Sağ Ok").into(),
            0x28 => text(language, "Aşağı Ok").into(),
            0x2D => text(language, "Insert").into(),
            0x2E => text(language, "Delete").into(),
            0xBA => ";".into(),
            0xBB => "+".into(),
            0xBC => ",".into(),
            0xBD => "-".into(),
            0xBE => ".".into(),
            0xBF => "/".into(),
            0xC0 => "`".into(),
            0xDB => "[".into(),
            0xDC => "\\".into(),
            0xDD => "]".into(),
            0xDE => "'".into(),
            _ => format!("{} 0x{:02X}", text(language, "Tuş"), self.virtual_key),
        };
        parts.push(key);
        parts.join(" + ")
    }

    fn key_combo(self) -> Option<(u32, u32)> {
        if self.is_disabled() || !self.is_valid() {
            None
        } else {
            Some((self.modifiers | MOD_NOREPEAT, self.virtual_key))
        }
    }
}

pub struct SystemEvents {
    pub is_audio_running: AtomicBool,
    pub is_window_hidden: AtomicBool,
    pub toggle_audio: AtomicUsize,
    pub show_window: AtomicBool,
    pub hide_window: AtomicBool,
    pub toggle_window: AtomicBool,
    pub quit_app: AtomicBool,
    pub hotkey_registered: AtomicBool,
    pub language: AtomicU8,
}

impl SystemEvents {
    fn new(language: Language) -> Self {
        Self {
            is_audio_running: AtomicBool::new(false),
            is_window_hidden: AtomicBool::new(false),
            toggle_audio: AtomicUsize::new(0),
            show_window: AtomicBool::new(false),
            hide_window: AtomicBool::new(false),
            toggle_window: AtomicBool::new(false),
            quit_app: AtomicBool::new(false),
            hotkey_registered: AtomicBool::new(false),
            language: AtomicU8::new(language as u8),
        }
    }
}

struct BridgeContext {
    ctx: egui::Context,
    events: Arc<SystemEvents>,
}

pub struct SystemBridge {
    pub events: Arc<SystemEvents>,
    hwnd: Arc<AtomicIsize>,
}

impl SystemBridge {
    pub fn start(ctx: egui::Context, initial_hotkey: HotkeyConfig, language: Language) -> Self {
        let events = Arc::new(SystemEvents::new(language));
        let hwnd_atomic = Arc::new(AtomicIsize::new(0));

        let thread_events = Arc::clone(&events);
        let thread_hwnd = Arc::clone(&hwnd_atomic);
        std::thread::spawn(move || {
            run_message_loop(ctx, thread_events, thread_hwnd, initial_hotkey);
        });

        Self {
            events,
            hwnd: hwnd_atomic,
        }
    }

    pub fn update_hotkey(&self, config: HotkeyConfig) {
        let raw = self.hwnd.load(Ordering::Acquire);
        if raw != 0 {
            unsafe {
                PostMessageW(
                    raw as HWND,
                    WM_UPDATE_HOTKEY,
                    config.modifiers as usize,
                    config.virtual_key as isize,
                );
            }
        }
    }

    pub fn set_language(&self, language: Language) {
        self.events
            .language
            .store(language as u8, Ordering::Release);
        let raw = self.hwnd.load(Ordering::Acquire);
        if raw != 0 {
            unsafe {
                PostMessageW(raw as HWND, WM_UPDATE_LANGUAGE, language as usize, 0);
            }
        }
    }

    pub fn shutdown(&self) {
        let raw = self.hwnd.swap(0, Ordering::AcqRel);
        if raw != 0 {
            unsafe {
                PostMessageW(raw as HWND, WM_SHUTDOWN_BRIDGE, 0, 0);
            }
        }
    }

    pub fn hide_main_window(&self) -> Result<(), &'static str> {
        unsafe { hide_main_window() }
    }

    pub fn show_main_window(&self) {
        unsafe {
            show_main_window();
        }
    }
}

fn to_wide(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn embedded_app_icon() -> HICON {
    let bytes = APP_ICON_ICO;
    if bytes.len() < 6 || bytes[0..4] != [0, 0, 1, 0] {
        return null_mut();
    }

    let image_count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    let mut best: Option<(u32, u32, usize, usize)> = None;
    for index in 0..image_count {
        let entry = 6 + index * 16;
        if entry + 16 > bytes.len() {
            break;
        }
        let width = if bytes[entry] == 0 {
            256
        } else {
            bytes[entry] as u32
        };
        let height = if bytes[entry + 1] == 0 {
            256
        } else {
            bytes[entry + 1] as u32
        };
        let size = u32::from_le_bytes([
            bytes[entry + 8],
            bytes[entry + 9],
            bytes[entry + 10],
            bytes[entry + 11],
        ]) as usize;
        let offset = u32::from_le_bytes([
            bytes[entry + 12],
            bytes[entry + 13],
            bytes[entry + 14],
            bytes[entry + 15],
        ]) as usize;
        if size == 0
            || offset
                .checked_add(size)
                .map_or(true, |end| end > bytes.len())
        {
            continue;
        }
        if best
            .as_ref()
            .map_or(true, |(best_width, best_height, _, _)| {
                width * height > best_width * best_height
            })
        {
            best = Some((width, height, size, offset));
        }
    }

    let Some((_, _, size, offset)) = best else {
        return null_mut();
    };

    unsafe {
        CreateIconFromResourceEx(
            bytes[offset..offset + size].as_ptr(),
            size as u32,
            1,
            0x0003_0000,
            0,
            0,
            LR_DEFAULTSIZE,
        )
    }
}

unsafe fn find_main_window() -> HWND {
    let title = to_wide("Mixed Sounds");
    FindWindowW(null_mut(), title.as_ptr())
}

unsafe fn set_main_window_icon(icon: HICON) {
    if icon.is_null() {
        return;
    }
    let hwnd = find_main_window();
    if !hwnd.is_null() {
        let _ = SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, icon as LPARAM);
        let _ = SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, icon as LPARAM);
    }
}

unsafe fn show_main_window() {
    let hwnd = find_main_window();
    if !hwnd.is_null() {
        let ex_style = MAIN_WINDOW_EX_STYLE.swap(0, Ordering::AcqRel);
        if ex_style != 0 {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);
            let _ = SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_FRAMECHANGED,
            );
        }
        if let Some((x, y)) = MAIN_WINDOW_POSITION.lock().unwrap().take() {
            let _ = SetWindowPos(
                hwnd,
                null_mut(),
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
        ShowWindow(hwnd, SW_RESTORE);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
    }
}

unsafe fn hide_main_window() -> Result<(), &'static str> {
    let hwnd = find_main_window();
    if hwnd.is_null() {
        return Err("main window not found");
    }

    let mut position = MAIN_WINDOW_POSITION.lock().unwrap();
    if position.is_none() {
        let mut rect: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return Err("could not read main window position");
        }
        *position = Some((rect.left, rect.top));
    }

    let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
    let style_changed = ex_style & WS_EX_TOOLWINDOW as isize == 0;
    if style_changed {
        MAIN_WINDOW_EX_STYLE.store(ex_style, Ordering::Release);
        let hidden_style = (ex_style | WS_EX_TOOLWINDOW as isize) & !(WS_EX_APPWINDOW as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, hidden_style);
    }

    if SetWindowPos(
        hwnd,
        null_mut(),
        -32000,
        -32000,
        0,
        0,
        SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
    ) == 0
    {
        if style_changed {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);
            MAIN_WINDOW_EX_STYLE.store(0, Ordering::Release);
        }
        *position = None;
        return Err("could not move main window off screen");
    }

    ShowWindow(hwnd, SW_SHOWNA);
    Ok(())
}

fn apply_hotkey(hwnd: HWND, config: HotkeyConfig, events: &SystemEvents) {
    let Some((modifiers, virtual_key)) = config.key_combo() else {
        unsafe {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
        }
        events.hotkey_registered.store(true, Ordering::Release);
        return;
    };

    unsafe {
        let registered = RegisterHotKey(hwnd, HOTKEY_ID, modifiers, virtual_key) != 0;
        events
            .hotkey_registered
            .store(registered, Ordering::Release);
    }
}

unsafe fn show_tray_menu(hwnd: HWND, ctx_ptr: &BridgeContext) {
    let hmenu = CreatePopupMenu();
    if hmenu.is_null() {
        return;
    }

    let language = Language::from_u8(ctx_ptr.events.language.load(Ordering::Acquire));
    let show_label = to_wide(text(language, "Pencereyi Göster"));
    let quit_label = to_wide(text(language, "Çıkış"));

    AppendMenuW(hmenu, MF_STRING, MENU_TOGGLE_WINDOW, show_label.as_ptr());
    AppendMenuW(hmenu, MF_SEPARATOR, 0, null());
    AppendMenuW(hmenu, MF_STRING, MENU_QUIT, quit_label.as_ptr());

    let mut pt = POINT { x: 0, y: 0 };
    GetCursorPos(&mut pt);
    SetForegroundWindow(hwnd);

    let cmd = TrackPopupMenu(
        hmenu,
        TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        null(),
    );

    PostMessageW(hwnd, WM_NULL, 0, 0);
    DestroyMenu(hmenu);

    match cmd as usize {
        MENU_TOGGLE_WINDOW => {
            ctx_ptr.events.hide_window.store(false, Ordering::SeqCst);
            ctx_ptr.events.show_window.store(true, Ordering::SeqCst);
            show_main_window();
            ctx_ptr.ctx.request_repaint();
        }
        MENU_QUIT => {
            ctx_ptr.events.quit_app.store(true, Ordering::SeqCst);
            ctx_ptr.ctx.request_repaint();
        }
        _ => {}
    }
}

unsafe fn update_tray_tooltip(hwnd: HWND, language: Language) {
    let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
    nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = hwnd;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_TIP;
    let tip = to_wide(text(language, "Mixed Sounds — Çoklu Ses Çıkışı"));
    let copy_len = tip.len().min(nid.szTip.len());
    nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);
    Shell_NotifyIconW(NIM_MODIFY, &nid);
}

unsafe extern "system" fn bridge_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut BridgeContext;

    match msg {
        WM_SHOW_EXISTING_INSTANCE => {
            if !ptr.is_null() {
                let context = &*ptr;
                context.events.hide_window.store(false, Ordering::SeqCst);
                context.events.show_window.store(true, Ordering::SeqCst);
                show_main_window();
                context.ctx.request_repaint();
            }
            0
        }
        WM_HOTKEY => {
            if !ptr.is_null() && wparam == HOTKEY_ID as usize {
                let ctx_ref = &*ptr;
                ctx_ref.events.toggle_audio.fetch_add(1, Ordering::SeqCst);
                ctx_ref.ctx.request_repaint();
            }
            0
        }
        WM_UPDATE_HOTKEY => {
            if !ptr.is_null() {
                let context = &*ptr;
                let config = HotkeyConfig {
                    modifiers: wparam as u32,
                    virtual_key: lparam as u32,
                };
                apply_hotkey(hwnd, config, &context.events);
                context.ctx.request_repaint();
            }
            0
        }
        WM_UPDATE_LANGUAGE => {
            update_tray_tooltip(hwnd, Language::from_u8(wparam as u8));
            0
        }
        WM_TRAYICON => {
            if !ptr.is_null() {
                let ctx_ref = &*ptr;
                let event = (lparam & 0xffff) as u32;
                if event == WM_LBUTTONDBLCLK {
                    ctx_ref.events.show_window.store(true, Ordering::SeqCst);
                    show_main_window();
                    ctx_ref.ctx.request_repaint();
                } else if event == WM_LBUTTONUP {
                    ctx_ref.events.show_window.store(true, Ordering::SeqCst);
                    show_main_window();
                    ctx_ref.ctx.request_repaint();
                } else if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                    show_tray_menu(hwnd, ctx_ref);
                }
            }
            0
        }
        WM_SHUTDOWN_BRIDGE | WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            let _ = UnregisterHotKey(hwnd, HOTKEY_ID);
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = TRAY_ICON_ID;
            Shell_NotifyIconW(NIM_DELETE, &nid);
            if !ptr.is_null() {
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                drop(Box::from_raw(ptr));
            }
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn run_message_loop(
    ctx: egui::Context,
    events: Arc<SystemEvents>,
    hwnd_out: Arc<AtomicIsize>,
    initial_hotkey: HotkeyConfig,
) {
    unsafe {
        let hinstance = GetModuleHandleW(null());
        let class_name = to_wide("MixedSoundsBridgeClass");
        let window_name = to_wide("MixedSoundsBridgeWindow");

        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: 0,
            lpfnWndProc: Some(bridge_wnd_proc),
            cbClsExtra: 0,
            cbWndExtra: 0,
            hInstance: hinstance,
            hIcon: null_mut(),
            hCursor: null_mut(),
            hbrBackground: null_mut(),
            lpszMenuName: null(),
            lpszClassName: class_name.as_ptr(),
            hIconSm: null_mut(),
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class_name.as_ptr(),
            window_name.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            hinstance,
            null(),
        );

        if hwnd.is_null() {
            return;
        }

        let boxed = Box::new(BridgeContext {
            ctx,
            events: Arc::clone(&events),
        });
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, Box::into_raw(boxed) as isize);
        hwnd_out.store(hwnd as isize, Ordering::Release);

        let app_icon = embedded_app_icon();
        set_main_window_icon(app_icon);

        let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
        nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = hwnd;
        nid.uID = TRAY_ICON_ID;
        nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        nid.uCallbackMessage = WM_TRAYICON;
        nid.hIcon = if app_icon.is_null() {
            LoadIconW(null_mut(), IDI_APPLICATION)
        } else {
            app_icon
        };
        let language = Language::from_u8(events.language.load(Ordering::Acquire));
        let tip = to_wide(text(language, "Mixed Sounds — Çoklu Ses Çıkışı"));
        let copy_len = tip.len().min(nid.szTip.len());
        nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);
        Shell_NotifyIconW(NIM_ADD, &nid);

        apply_hotkey(hwnd, initial_hotkey, &events);

        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        if !app_icon.is_null() {
            DestroyIcon(app_icon);
        }
        hwnd_out.store(0, Ordering::Release);
    }
}

pub fn is_startup_enabled() -> bool {
    let subkey = to_wide(RUN_KEY_PATH);
    let value_name = to_wide(STARTUP_VALUE_NAME);
    unsafe {
        let mut hkey = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
            != ERROR_SUCCESS
        {
            return false;
        }
        let res = RegQueryValueExW(
            hkey,
            value_name.as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        RegCloseKey(hkey);
        res == ERROR_SUCCESS
    }
}

pub fn set_startup_enabled(enabled: bool) {
    let subkey = to_wide(RUN_KEY_PATH);
    let value_name = to_wide(STARTUP_VALUE_NAME);
    unsafe {
        let mut hkey = null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey)
            != ERROR_SUCCESS
        {
            return;
        }
        if enabled {
            if let Ok(exe) = std::env::current_exe() {
                let cmd = format!("\"{}\"", exe.display());
                let wide = to_wide(&cmd);
                let byte_len = (wide.len() * std::mem::size_of::<u16>()) as u32;
                let _ = RegSetValueExW(
                    hkey,
                    value_name.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    byte_len,
                );
            }
        } else {
            let _ = RegDeleteValueW(hkey, value_name.as_ptr());
        }
        RegCloseKey(hkey);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_application_icon_loads() {
        let icon = embedded_app_icon();
        assert!(!icon.is_null());
        unsafe {
            DestroyIcon(icon);
        }
    }

    #[test]
    fn custom_hotkey_config_round_trips_and_legacy_values_load() {
        let legacy = HotkeyConfig::from_saved("1").unwrap();
        assert_eq!(legacy.modifiers, MOD_CONTROL | MOD_SHIFT);
        assert_eq!(legacy.virtual_key, b'A' as u32);

        let legacy_function_key = HotkeyConfig::from_saved("4").unwrap();
        assert_eq!(legacy_function_key.virtual_key, VK_F9 as u32);

        let custom = HotkeyConfig {
            modifiers: MOD_CONTROL | MOD_ALT,
            virtual_key: b'B' as u32,
        };
        assert_eq!(HotkeyConfig::from_saved(&custom.encode()), Some(custom));
    }

    #[test]
    fn default_hotkey_is_alt_shift_s() {
        assert_eq!(
            HotkeyConfig::default(),
            HotkeyConfig {
                modifiers: MOD_ALT | MOD_SHIFT,
                virtual_key: b'S' as u32,
            }
        );
    }

    #[test]
    fn custom_hotkey_config_rejects_unsupported_modifier_bits() {
        assert!(HotkeyConfig::from_saved("65536,66").is_none());
    }
}
