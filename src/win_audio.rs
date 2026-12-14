use crate::audio::push_normalized_multi;
use ringbuf::HeapProd;
use std::collections::HashMap;
use std::ffi::c_void;
use std::mem::size_of;
use std::ptr::{copy_nonoverlapping, null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;
use windows::core::{
    IUnknown, IUnknown_Vtbl, Interface, GUID, HRESULT, PCWSTR, PROPVARIANT, PWSTR,
};
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Foundation::{
    CloseHandle, BOOL, E_NOINTERFACE, E_POINTER, HANDLE, HWND, LPARAM, RPC_E_CHANGED_MODE, S_OK,
    WAIT_OBJECT_0,
};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eConsole, eRender, ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Vtbl,
    IAudioCaptureClient, IAudioClient, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED,
    AUDCLNT_STREAMFLAGS_EVENTCALLBACK, AUDCLNT_STREAMFLAGS_LOOPBACK, AUDIOCLIENT_ACTIVATION_PARAMS,
    AUDIOCLIENT_ACTIVATION_PARAMS_0, AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
    AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS, DEVICE_STATE_ACTIVE,
    PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVEFORMATEX,
};
use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemAlloc, CoUninitialize, CLSCTX_ALL,
    COINIT_MULTITHREADED, STGM_READ,
};
use windows::Win32::System::Threading::{
    CreateEventW, OpenProcess, QueryFullProcessImageNameW, SetEvent, WaitForSingleObject,
    PROCESS_NAME_FORMAT, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible,
};
use windows_sys::Win32::System::SystemInformation::{GetVersionExW, OSVERSIONINFOW};

const VT_BLOB: u16 = 65;
const IID_IAGILE_OBJECT: GUID = GUID::from_u128(0x94ea2b94_e9cc_49e0_c0ff_ee64ca8f5b90);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopbackTarget {
    AllSystemAudio,
    ProcessTree(u32),
}

#[derive(Clone)]
pub struct AudioAppInfo {
    pub pid: u32,
    pub exe_name: String,
    pub display_name: String,
    pub has_audio_session: bool,
}

pub fn supports_process_loopback() -> bool {
    unsafe {
        let mut info = OSVERSIONINFOW {
            dwOSVersionInfoSize: size_of::<OSVERSIONINFOW>() as u32,
            dwMajorVersion: 0,
            dwMinorVersion: 0,
            dwBuildNumber: 0,
            dwPlatformId: 0,
            szCSDVersion: [0; 128],
        };
        if GetVersionExW(&mut info) == 0 {
            return false;
        }
        info.dwMajorVersion == 10 && info.dwBuildNumber >= 22000
    }
}

struct ComGuard {
    should_uninit: bool,
}

impl ComGuard {
    fn new_mta() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        Self {
            should_uninit: hr.is_ok() && hr != RPC_E_CHANGED_MODE,
        }
    }
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            unsafe { CoUninitialize() };
        }
    }
}

unsafe fn find_render_device(device_name: &str) -> Option<IMMDevice> {
    let enumerator: IMMDeviceEnumerator =
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;

    if !device_name.is_empty() {
        if let Ok(collection) = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE) {
            if let Ok(count) = collection.GetCount() {
                for i in 0..count {
                    if let Ok(dev) = collection.Item(i) {
                        if let Ok(store) = dev.OpenPropertyStore(STGM_READ) {
                            if let Ok(prop) = store.GetValue(&PKEY_Device_FriendlyName) {
                                let name = prop.to_string();
                                if name == device_name {
                                    return Some(dev);
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    enumerator.GetDefaultAudioEndpoint(eRender, eConsole).ok()
}

unsafe fn activate_system_loopback_client(device_name: &str) -> Result<IAudioClient, String> {
    let _com = ComGuard::new_mta();
    let device = find_render_device(device_name)
        .ok_or_else(|| "Windows 10 için varsayılan ses çıkışı bulunamadı".to_string())?;
    device
        .Activate(CLSCTX_ALL, None)
        .map_err(|error| format!("WASAPI ses yakalama arayüzü açılamadı: {error}"))
}

pub fn get_endpoint_volume(device_name: &str) -> Option<(u32, bool)> {
    let _com = ComGuard::new_mta();
    unsafe {
        let dev = find_render_device(device_name)?;
        let ep: IAudioEndpointVolume = dev.Activate(CLSCTX_ALL, None).ok()?;
        let scalar = ep.GetMasterVolumeLevelScalar().ok()?.clamp(0.0, 1.0);
        let muted = ep.GetMute().ok()?.as_bool();
        Some(((scalar * 100.0).round() as u32, muted))
    }
}

pub fn set_endpoint_volume(device_name: &str, volume_pct: u32, muted: bool) -> bool {
    let _com = ComGuard::new_mta();
    unsafe {
        let Some(dev) = find_render_device(device_name) else {
            return false;
        };
        let Ok(ep) = dev.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) else {
            return false;
        };
        let scalar = (volume_pct.min(100) as f32) / 100.0;
        let ok1 = ep.SetMasterVolumeLevelScalar(scalar, null()).is_ok();
        let ok2 = ep.SetMute(BOOL::from(muted), null()).is_ok();
        ok1 && ok2
    }
}

fn process_exe_name(pid: u32) -> Option<String> {
    if pid == 0 {
        return None;
    }
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = vec![0u16; 512];
        let mut len = buf.len() as u32;
        let res = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            PWSTR(buf.as_mut_ptr()),
            &mut len,
        );
        let _ = CloseHandle(handle);
        if res.is_err() || len == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]);
        let name = full.rsplit(['\\', '/']).next().unwrap_or(&full).to_string();
        if name.is_empty() {
            None
        } else {
            Some(name)
        }
    }
}

unsafe extern "system" fn enum_windows_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if IsWindowVisible(hwnd).as_bool() {
        let len = GetWindowTextLengthW(hwnd);
        if len > 0 {
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid != 0 {
                let mut buf = vec![0u16; (len + 1) as usize];
                let copied = GetWindowTextW(hwnd, &mut buf);
                if copied > 0 {
                    let title = String::from_utf16_lossy(&buf[..copied as usize]);
                    let map = &mut *(lparam.0 as *mut HashMap<u32, String>);
                    map.entry(pid).or_insert(title);
                }
            }
        }
    }
    BOOL(1)
}

pub fn list_audio_apps(primary_device_name: &str) -> Vec<AudioAppInfo> {
    let _com = ComGuard::new_mta();
    let self_pid = std::process::id();

    let mut session_pids: Vec<(u32, String)> = Vec::new();
    unsafe {
        if let Some(dev) = find_render_device(primary_device_name) {
            if let Ok(mgr) = dev.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None) {
                if let Ok(enumerator) = mgr.GetSessionEnumerator() {
                    if let Ok(count) = enumerator.GetCount() {
                        for i in 0..count {
                            if let Ok(ctrl) = enumerator.GetSession(i) {
                                if let Ok(ctrl2) = ctrl.cast::<IAudioSessionControl2>() {
                                    if let Ok(pid) = ctrl2.GetProcessId() {
                                        if pid != 0 && pid != self_pid {
                                            if let Some(exe) = process_exe_name(pid) {
                                                session_pids.push((pid, exe));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let mut window_titles: HashMap<u32, String> = HashMap::new();
    unsafe {
        let _ = EnumWindows(
            Some(enum_windows_cb),
            LPARAM(&mut window_titles as *mut _ as isize),
        );
    }

    let mut by_exe: HashMap<String, AudioAppInfo> = HashMap::new();

    for (pid, title) in &window_titles {
        if *pid == self_pid {
            continue;
        }
        let Some(exe) = process_exe_name(*pid) else {
            continue;
        };
        let key = exe.to_lowercase();
        let has_session = session_pids
            .iter()
            .any(|(_, s_exe)| s_exe.eq_ignore_ascii_case(&exe));
        let clean_title = if title.chars().count() > 36 {
            let prefix: String = title.chars().take(34).collect();
            format!("{prefix}…")
        } else {
            title.clone()
        };
        let display_name = if has_session {
            format!("{exe} — {clean_title} [Ses]")
        } else {
            format!("{exe} — {clean_title}")
        };

        by_exe.entry(key).or_insert(AudioAppInfo {
            pid: *pid,
            exe_name: exe,
            display_name,
            has_audio_session: has_session,
        });
    }

    for (pid, exe) in session_pids {
        let key = exe.to_lowercase();
        by_exe.entry(key).or_insert_with(|| AudioAppInfo {
            pid,
            display_name: format!("{exe} [Ses]"),
            exe_name: exe,
            has_audio_session: true,
        });
    }

    let mut result: Vec<AudioAppInfo> = by_exe.into_values().collect();
    result.sort_by(|a, b| {
        b.has_audio_session
            .cmp(&a.has_audio_session)
            .then_with(|| a.exe_name.to_lowercase().cmp(&b.exe_name.to_lowercase()))
    });
    result
}

#[repr(C)]
struct RawPropVariantBlob {
    vt: u16,
    w_reserved1: u16,
    w_reserved2: u16,
    w_reserved3: u16,
    cb_size: u32,
    #[cfg(target_pointer_width = "64")]
    _pad: u32,
    p_blob_data: *mut u8,
}

#[repr(C)]
struct CompletionHandlerCom {
    vtbl: *const IActivateAudioInterfaceCompletionHandler_Vtbl,
    ref_count: AtomicU32,
    event: HANDLE,
}

static COMPLETION_HANDLER_VTBL: IActivateAudioInterfaceCompletionHandler_Vtbl =
    IActivateAudioInterfaceCompletionHandler_Vtbl {
        base__: IUnknown_Vtbl {
            QueryInterface: ch_query_interface,
            AddRef: ch_add_ref,
            Release: ch_release,
        },
        ActivateCompleted: ch_activate_completed,
    };

unsafe extern "system" fn ch_query_interface(
    this: *mut c_void,
    iid: *const GUID,
    interface: *mut *mut c_void,
) -> HRESULT {
    if interface.is_null() || iid.is_null() {
        return E_POINTER;
    }
    let id = *iid;
    if id == IUnknown::IID
        || id == IActivateAudioInterfaceCompletionHandler::IID
        || id == IID_IAGILE_OBJECT
    {
        *interface = this;
        ch_add_ref(this);
        S_OK
    } else {
        *interface = null_mut();
        E_NOINTERFACE
    }
}

unsafe extern "system" fn ch_add_ref(this: *mut c_void) -> u32 {
    let obj = &*(this as *const CompletionHandlerCom);
    obj.ref_count.fetch_add(1, Ordering::Relaxed) + 1
}

unsafe extern "system" fn ch_release(this: *mut c_void) -> u32 {
    let obj = &*(this as *const CompletionHandlerCom);
    let prev = obj.ref_count.fetch_sub(1, Ordering::Release);
    if prev == 1 {
        std::sync::atomic::fence(Ordering::Acquire);
        drop(Box::from_raw(this as *mut CompletionHandlerCom));
    }
    prev - 1
}

unsafe extern "system" fn ch_activate_completed(
    this: *mut c_void,
    _operation: *mut c_void,
) -> HRESULT {
    let obj = &*(this as *const CompletionHandlerCom);
    let _ = SetEvent(obj.event);
    S_OK
}

unsafe fn activate_process_loopback_client(target: LoopbackTarget) -> Result<IAudioClient, String> {
    let event = CreateEventW(None, true, false, PCWSTR::null())
        .map_err(|e| format!("Olay oluşturulamadı: {e}"))?;

    let handler_raw = Box::into_raw(Box::new(CompletionHandlerCom {
        vtbl: &COMPLETION_HANDLER_VTBL,
        ref_count: AtomicU32::new(1),
        event,
    }));
    let handler: IActivateAudioInterfaceCompletionHandler =
        Interface::from_raw(handler_raw as *mut c_void);

    let (pid, mode) = match target {
        LoopbackTarget::AllSystemAudio => (
            std::process::id(),
            PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE,
        ),
        LoopbackTarget::ProcessTree(pid) => {
            (pid, PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE)
        }
    };

    let params = AUDIOCLIENT_ACTIVATION_PARAMS {
        ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
        Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
            ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                TargetProcessId: pid,
                ProcessLoopbackMode: mode,
            },
        },
    };

    let blob_size = size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>();
    let blob_mem = CoTaskMemAlloc(blob_size) as *mut u8;
    if blob_mem.is_null() {
        let _ = CloseHandle(event);
        return Err("CoTaskMemAlloc başarısız".into());
    }
    copy_nonoverlapping(&params as *const _ as *const u8, blob_mem, blob_size);

    assert_eq!(size_of::<RawPropVariantBlob>(), size_of::<PROPVARIANT>());
    let raw_prop = RawPropVariantBlob {
        vt: VT_BLOB,
        w_reserved1: 0,
        w_reserved2: 0,
        w_reserved3: 0,
        cb_size: blob_size as u32,
        #[cfg(target_pointer_width = "64")]
        _pad: 0,
        p_blob_data: blob_mem,
    };
    let propvar: PROPVARIANT = std::mem::transmute(raw_prop);

    let op: IActivateAudioInterfaceAsyncOperation = ActivateAudioInterfaceAsync(
        VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
        &IAudioClient::IID,
        Some(&propvar as *const PROPVARIANT),
        &handler,
    )
    .map_err(|e| {
        let _ = CloseHandle(event);
        format!("Win11 Uygulama Yakalama başlatılamadı (Windows 11 Build 20348+ gerekli): {e}")
    })?;

    let wait = WaitForSingleObject(event, 5000);
    let _ = CloseHandle(event);
    if wait != WAIT_OBJECT_0 {
        return Err("Uygulama ses arayüzü zaman aşımına uğradı".into());
    }

    let mut activate_hr = S_OK;
    let mut activated_unk: Option<IUnknown> = None;
    op.GetActivateResult(&mut activate_hr, &mut activated_unk)
        .map_err(|e| format!("Aktivasyon sonucu okunamadı: {e}"))?;
    activate_hr
        .ok()
        .map_err(|e| format!("Uygulama ses yakalama reddedildi: {e}"))?;

    let unk = activated_unk.ok_or_else(|| "IAudioClient alınamadı".to_string())?;
    unk.cast::<IAudioClient>()
        .map_err(|e| format!("IAudioClient dönüştürülemedi: {e}"))
}

pub struct ProcessLoopbackHandle {
    stop_flag: Arc<AtomicBool>,
    join_handle: Option<JoinHandle<()>>,
}

impl ProcessLoopbackHandle {
    pub fn start(
        target: LoopbackTarget,
        mut producers: Vec<HeapProd<f32>>,
        primary_peak: Arc<AtomicU32>,
        input_error: Arc<AtomicBool>,
    ) -> Result<Self, String> {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_worker = Arc::clone(&stop_flag);
        let (tx, rx) = mpsc::channel::<Result<(), String>>();

        let join_handle = std::thread::spawn(move || {
            let _com = ComGuard::new_mta();
            unsafe {
                let client = match target {
                    LoopbackTarget::AllSystemAudio => match activate_system_loopback_client("") {
                        Ok(client) => client,
                        Err(error) => {
                            let _ = tx.send(Err(error));
                            return;
                        }
                    },
                    LoopbackTarget::ProcessTree(_) => {
                        match activate_process_loopback_client(target) {
                            Ok(client) => client,
                            Err(error) => {
                                let _ = tx.send(Err(error));
                                return;
                            }
                        }
                    }
                };

                let wfx = WAVEFORMATEX {
                    wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16,
                    nChannels: 2,
                    nSamplesPerSec: 48_000,
                    nAvgBytesPerSec: 48_000 * 8,
                    nBlockAlign: 8,
                    wBitsPerSample: 32,
                    cbSize: 0,
                };

                if let Err(e) = client.Initialize(
                    AUDCLNT_SHAREMODE_SHARED,
                    AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                    200_000,
                    0,
                    &wfx,
                    None,
                ) {
                    let _ = tx.send(Err(format!("IAudioClient::Initialize hatası: {e}")));
                    return;
                }

                let cap_event = match CreateEventW(None, false, false, PCWSTR::null()) {
                    Ok(ev) => ev,
                    Err(e) => {
                        let _ = tx.send(Err(format!("Capture event hatası: {e}")));
                        return;
                    }
                };

                if let Err(e) = client.SetEventHandle(cap_event) {
                    let _ = CloseHandle(cap_event);
                    let _ = tx.send(Err(format!("SetEventHandle hatası: {e}")));
                    return;
                }

                let capture: IAudioCaptureClient = match client.GetService() {
                    Ok(c) => c,
                    Err(e) => {
                        let _ = CloseHandle(cap_event);
                        let _ = tx.send(Err(format!("IAudioCaptureClient hatası: {e}")));
                        return;
                    }
                };

                if let Err(e) = client.Start() {
                    let _ = CloseHandle(cap_event);
                    let _ = tx.send(Err(format!("Yakalama başlatılamadı: {e}")));
                    return;
                }

                let _ = tx.send(Ok(()));

                let mut silence_buf = vec![0.0_f32; 2048];
                while !stop_worker.load(Ordering::Relaxed) {
                    let _ = WaitForSingleObject(cap_event, 60);
                    if stop_worker.load(Ordering::Relaxed) {
                        break;
                    }

                    loop {
                        let pkt_len = match capture.GetNextPacketSize() {
                            Ok(n) => n,
                            Err(_) => {
                                input_error.store(true, Ordering::Relaxed);
                                break;
                            }
                        };
                        if pkt_len == 0 {
                            break;
                        }

                        let mut data_ptr: *mut u8 = null_mut();
                        let mut num_frames: u32 = 0;
                        let mut flags: u32 = 0;
                        if capture
                            .GetBuffer(&mut data_ptr, &mut num_frames, &mut flags, None, None)
                            .is_err()
                        {
                            input_error.store(true, Ordering::Relaxed);
                            break;
                        }

                        if num_frames > 0 {
                            let sample_count = (num_frames as usize) * 2;
                            if (flags & (AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)) != 0
                                || data_ptr.is_null()
                            {
                                if silence_buf.len() < sample_count {
                                    silence_buf.resize(sample_count, 0.0);
                                }
                                push_normalized_multi(
                                    &silence_buf[..sample_count],
                                    2,
                                    &mut producers,
                                    &primary_peak,
                                );
                            } else {
                                let slice = std::slice::from_raw_parts(
                                    data_ptr as *const f32,
                                    sample_count,
                                );
                                push_normalized_multi(slice, 2, &mut producers, &primary_peak);
                            }
                        }

                        let _ = capture.ReleaseBuffer(num_frames);
                    }
                }

                let _ = client.Stop();
                let _ = CloseHandle(cap_event);
            }
        });

        match rx.recv() {
            Ok(Ok(())) => Ok(Self {
                stop_flag,
                join_handle: Some(join_handle),
            }),
            Ok(Err(e)) => {
                stop_flag.store(true, Ordering::Relaxed);
                let _ = join_handle.join();
                Err(e)
            }
            Err(_) => {
                stop_flag.store(true, Ordering::Relaxed);
                let _ = join_handle.join();
                Err("Uygulama ses yakalama iş parçacığı beklenmedik şekilde sonlandı".into())
            }
        }
    }

    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.join_handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for ProcessLoopbackHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ringbuf::traits::Split;
    use ringbuf::HeapRb;

    #[test]
    fn test_endpoint_volume_and_app_listing() {
        let vol = get_endpoint_volume("");
        assert!(vol.is_some(), "Default endpoint volume should be readable");
        let apps = list_audio_apps("");
        assert!(
            !apps.is_empty(),
            "Running visible/audio apps should be listed"
        );
    }

    #[test]
    fn test_win11_process_loopback_start_stop() {
        for target in [
            LoopbackTarget::AllSystemAudio,
            LoopbackTarget::ProcessTree(std::process::id()),
        ] {
            let rb = HeapRb::<f32>::new(48_000 * 2);
            let (prod, _cons) = rb.split();
            let peak = Arc::new(AtomicU32::new(0.0_f32.to_bits()));
            let err = Arc::new(AtomicBool::new(false));
            let mut handle = ProcessLoopbackHandle::start(target, vec![prod], peak, err)
                .expect("Win11 loopback should initialize on Windows 11");
            std::thread::sleep(std::time::Duration::from_millis(60));
            handle.stop();
        }
    }
}
