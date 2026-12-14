use crate::audio::{
    get_atomic_f32, set_atomic_f32, AudioRouter, ChannelMode, LatencyTest, TargetMetrics,
};
use crate::localization::{format_text, status as translate_status, text, Language};
use crate::system::{is_startup_enabled, set_startup_enabled, HotkeyConfig, SystemBridge};
use crate::win_audio::{
    get_endpoint_volume, list_audio_apps, set_endpoint_volume, supports_process_loopback,
    AudioAppInfo, LoopbackTarget,
};
use cpal::Device;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

const MAX_SECONDARY_SLOTS: usize = 8;
const MAX_PRESET_NAME_CHARS: usize = 32;
const APP_DATA_FILE_NAME: &str = "msdata.ms";
const LEGACY_APP_DATA_FILE_NAME: &str = "MixedSounds.ms";
const APP_DATA_FILE_MAGIC: &[u8; 4] = b"MS01";
const APP_DATA_PAYLOAD_MAGIC: &[u8; 4] = b"MSD1";
const MAX_CONTENT_WIDTH: f32 = 760.0;
const CENTRAL_PANEL_SIDE_MARGIN: f32 = 16.0;
const UI_SCALE_OPTIONS: [u32; 7] = [50, 75, 100, 125, 150, 175, 200];
pub const INITIAL_WINDOW_SIZE: [f32; 2] = [470.0, 640.0];
pub const MIN_WINDOW_SIZE: [f32; 2] = [450.0, 520.0];

const BG_CARD: egui::Color32 = egui::Color32::from_rgb(25, 25, 27);
const BG_CONTROL: egui::Color32 = egui::Color32::from_rgb(35, 35, 38);
const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(44, 44, 48);
const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(245, 245, 247);
const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(168, 168, 175);
const ACCENT_WHITE: egui::Color32 = egui::Color32::from_rgb(245, 245, 245);
const METER_TRACK: egui::Color32 = egui::Color32::from_rgb(36, 36, 40);

const ALL_AUDIO_LABEL: &str = "Tüm Sesler (Sistem Geneli)";

fn accent_text_color(accent: egui::Color32) -> egui::Color32 {
    let luminance =
        (accent.r() as f32 * 0.299 + accent.g() as f32 * 0.587 + accent.b() as f32 * 0.114) / 255.0;
    if luminance > 0.62 {
        egui::Color32::from_rgb(14, 14, 15)
    } else {
        egui::Color32::from_rgb(255, 255, 255)
    }
}

fn lerp_theme_color(from: egui::Color32, to: egui::Color32, progress: f32) -> egui::Color32 {
    from.lerp_to_gamma(to, progress)
}

fn theme_canvas_blended(
    from: Option<AppThemeMode>,
    to: AppThemeMode,
    progress: f32,
) -> egui::Color32 {
    match from {
        Some(from) if progress < 1.0 => {
            lerp_theme_color(theme_canvas(from), theme_canvas(to), progress)
        }
        _ => theme_canvas(to),
    }
}

fn theme_header_blended(
    from: Option<AppThemeMode>,
    to: AppThemeMode,
    progress: f32,
) -> egui::Color32 {
    match from {
        Some(from) if progress < 1.0 => {
            lerp_theme_color(theme_header(from), theme_header(to), progress)
        }
        _ => theme_header(to),
    }
}

fn theme_canvas(mode: AppThemeMode) -> egui::Color32 {
    match mode {
        AppThemeMode::Dark => egui::Color32::from_rgb(14, 14, 15),
        AppThemeMode::Light => egui::Color32::from_rgb(224, 225, 228),
    }
}

fn theme_header(mode: AppThemeMode) -> egui::Color32 {
    match mode {
        AppThemeMode::Dark => egui::Color32::from_rgb(20, 20, 22),
        AppThemeMode::Light => egui::Color32::from_rgb(236, 237, 239),
    }
}

fn theme_card(mode: AppThemeMode) -> egui::Color32 {
    match mode {
        AppThemeMode::Dark => BG_CARD,
        AppThemeMode::Light => egui::Color32::from_rgb(242, 243, 245),
    }
}

fn theme_control(mode: AppThemeMode) -> egui::Color32 {
    match mode {
        AppThemeMode::Dark => BG_CONTROL,
        AppThemeMode::Light => egui::Color32::from_rgb(232, 233, 236),
    }
}

fn theme_border(mode: AppThemeMode) -> egui::Color32 {
    match mode {
        AppThemeMode::Dark => BORDER_SUBTLE,
        AppThemeMode::Light => egui::Color32::from_rgb(205, 205, 210),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AppTab {
    Routing,
    Profiles,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WindowsAudioMode {
    Windows10,
    Windows11,
}

impl WindowsAudioMode {
    fn from_u8(value: u8) -> Self {
        if value == 0 {
            Self::Windows10
        } else {
            Self::Windows11
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::Windows10 => 0,
            Self::Windows11 => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AppThemeMode {
    Dark,
    Light,
}

impl AppThemeMode {
    fn from_u8(value: u8) -> Self {
        if value == 1 {
            Self::Light
        } else {
            Self::Dark
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::Dark => 0,
            Self::Light => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AccentColor {
    Monochrome,
    Blue,
    Purple,
    Green,
    Orange,
    Red,
    Pink,
    Yellow,
    Cyan,
    Indigo,
    Gray,
}

impl AccentColor {
    const ALL: [Self; 11] = [
        Self::Monochrome,
        Self::Blue,
        Self::Purple,
        Self::Green,
        Self::Orange,
        Self::Red,
        Self::Pink,
        Self::Yellow,
        Self::Cyan,
        Self::Indigo,
        Self::Gray,
    ];

    fn from_u8(value: u8) -> Self {
        match value {
            1 => Self::Blue,
            2 => Self::Purple,
            3 => Self::Green,
            4 => Self::Orange,
            5 => Self::Red,
            6 => Self::Pink,
            7 => Self::Yellow,
            8 => Self::Cyan,
            9 => Self::Indigo,
            10 => Self::Gray,
            _ => Self::Monochrome,
        }
    }

    fn to_u8(self) -> u8 {
        match self {
            Self::Monochrome => 0,
            Self::Blue => 1,
            Self::Purple => 2,
            Self::Green => 3,
            Self::Orange => 4,
            Self::Red => 5,
            Self::Pink => 6,
            Self::Yellow => 7,
            Self::Cyan => 8,
            Self::Indigo => 9,
            Self::Gray => 10,
        }
    }

    fn color(self) -> egui::Color32 {
        match self {
            Self::Monochrome => ACCENT_WHITE,
            Self::Blue => egui::Color32::from_rgb(70, 145, 255),
            Self::Purple => egui::Color32::from_rgb(175, 115, 255),
            Self::Green => egui::Color32::from_rgb(75, 190, 130),
            Self::Orange => egui::Color32::from_rgb(245, 155, 70),
            Self::Red => egui::Color32::from_rgb(235, 85, 95),
            Self::Pink => egui::Color32::from_rgb(235, 110, 180),
            Self::Yellow => egui::Color32::from_rgb(235, 205, 70),
            Self::Cyan => egui::Color32::from_rgb(55, 190, 210),
            Self::Indigo => egui::Color32::from_rgb(110, 115, 245),
            Self::Gray => egui::Color32::from_rgb(150, 150, 158),
        }
    }

    fn color_for_mode(self, mode: AppThemeMode) -> egui::Color32 {
        match self {
            Self::Monochrome => match mode {
                AppThemeMode::Dark => egui::Color32::from_rgb(245, 245, 247),
                AppThemeMode::Light => egui::Color32::from_rgb(20, 20, 22),
            },
            _ => self.color(),
        }
    }

    fn label(self, language: Language) -> &'static str {
        match self {
            Self::Monochrome => text(language, "Monokrom"),
            Self::Blue => text(language, "Mavi"),
            Self::Purple => text(language, "Mor"),
            Self::Green => text(language, "Yeşil"),
            Self::Orange => text(language, "Turuncu"),
            Self::Red => text(language, "Kırmızı"),
            Self::Pink => text(language, "Pembe"),
            Self::Yellow => text(language, "Sarı"),
            Self::Cyan => text(language, "Turkuaz"),
            Self::Indigo => text(language, "Lacivert"),
            Self::Gray => text(language, "Gri"),
        }
    }
}

enum HotkeyCaptureResult {
    Cancelled,
    Assigned(HotkeyConfig),
}

enum BackgroundScanResult {
    Devices(Vec<(String, Device)>),
    Apps(Vec<AudioAppInfo>),
    Volume(Option<(u32, bool)>),
}

fn normalize_ui_scale_percent(value: u32) -> u32 {
    UI_SCALE_OPTIONS
        .iter()
        .copied()
        .min_by_key(|option| option.abs_diff(value))
        .unwrap_or(100)
}

fn output_slot_animation_id(metrics: &Arc<TargetMetrics>) -> egui::Id {
    egui::Id::new(("secondary_slot", Arc::as_ptr(metrics)))
}

fn build_loopback_sources(
    primary_app: &str,
    extra_apps: &[String],
    audio_apps: &[AudioAppInfo],
) -> Result<(Vec<LoopbackTarget>, String), String> {
    if primary_app.is_empty() {
        return Ok((
            vec![LoopbackTarget::AllSystemAudio],
            "Tüm sesler".to_string(),
        ));
    }
    let primary = audio_apps
        .iter()
        .find(|app| app.exe_name.eq_ignore_ascii_case(primary_app))
        .ok_or_else(|| format!("Hata: '{}' uygulaması şu an açık değil", primary_app))?;
    let mut sources = vec![LoopbackTarget::ProcessTree(primary.pid)];
    let mut used_pids = vec![primary.pid];

    for extra_app in extra_apps {
        if extra_app.eq_ignore_ascii_case(primary_app) {
            continue;
        }
        let extra = audio_apps
            .iter()
            .find(|app| app.exe_name.eq_ignore_ascii_case(extra_app))
            .ok_or_else(|| format!("Hata: '{}' uygulaması şu an açık değil", extra_app))?;
        if used_pids.contains(&extra.pid) {
            continue;
        }
        used_pids.push(extra.pid);
        sources.push(LoopbackTarget::ProcessTree(extra.pid));
    }

    Ok((sources, primary.exe_name.clone()))
}

#[cfg(test)]
mod ui_scale_tests {
    use super::*;

    #[test]
    fn app_data_directory_is_next_to_the_executable() {
        let executable = Path::new(r"C:\Apps\MixedSounds\Mixed-Sounds.exe");
        assert_eq!(
            SavedConfig::data_dir_for_executable(executable),
            Some(PathBuf::from(r"C:\Apps\MixedSounds\_Data"))
        );
    }

    #[test]
    fn encrypted_data_payload_round_trips_config_and_presets() {
        let config = "language=tr\nstart_minimized=1\n";
        let presets = "Default|Speakers|device~1~50~1~0|0|\n";

        let payload = SavedConfig::encode_data_payload(config, presets).unwrap();
        assert_eq!(
            SavedConfig::decode_data_payload(&payload).unwrap(),
            (config.to_string(), presets.to_string())
        );
    }

    #[test]
    fn additional_app_names_round_trip_in_saved_settings() {
        let apps = vec!["Spotify.exe".to_string(), "Discord.exe".to_string()];
        let encoded = encode_extra_apps(&apps);
        assert_eq!(decode_extra_apps(&encoded), apps);
    }

    #[test]
    fn loopback_sources_include_primary_and_additional_apps() {
        let apps = vec![
            AudioAppInfo {
                pid: 10,
                exe_name: "Browser.exe".to_string(),
                display_name: "Browser".to_string(),
                has_audio_session: true,
            },
            AudioAppInfo {
                pid: 20,
                exe_name: "Music.exe".to_string(),
                display_name: "Music".to_string(),
                has_audio_session: true,
            },
        ];
        let extras = vec!["MUSIC.EXE".to_string()];

        let (sources, label) = build_loopback_sources("Browser.exe", &extras, &apps).unwrap();

        assert_eq!(
            sources,
            [
                LoopbackTarget::ProcessTree(10),
                LoopbackTarget::ProcessTree(20)
            ]
        );
        assert_eq!(label, "Browser.exe");
    }

    #[test]
    fn all_system_source_does_not_duplicate_app_audio() {
        let apps = vec![AudioAppInfo {
            pid: 10,
            exe_name: "Browser.exe".to_string(),
            display_name: "Browser".to_string(),
            has_audio_session: true,
        }];
        let extras = vec!["Browser.exe".to_string()];

        let (sources, _) = build_loopback_sources("", &extras, &apps).unwrap();

        assert_eq!(sources, [LoopbackTarget::AllSystemAudio]);
    }

    #[test]
    fn encrypted_data_payload_rejects_truncated_or_invalid_data() {
        assert!(SavedConfig::decode_data_payload(b"MSD1").is_err());
        assert!(SavedConfig::decode_data_payload(b"bad header!").is_err());

        let mut payload = SavedConfig::encode_data_payload("config", "presets").unwrap();
        payload.pop();
        assert!(SavedConfig::decode_data_payload(&payload).is_err());
    }

    #[test]
    fn windows_data_protection_round_trips_payload() {
        let payload = b"MixedSounds protected settings";
        let encrypted = SavedConfig::protect_data(payload).unwrap();
        assert_ne!(encrypted, payload);
        assert_eq!(SavedConfig::unprotect_data(&encrypted).unwrap(), payload);
    }

    #[test]
    fn saved_ui_scales_snap_to_supported_options() {
        assert_eq!(UI_SCALE_OPTIONS, [50, 75, 100, 125, 150, 175, 200]);
        assert_eq!(normalize_ui_scale_percent(111), 100);
        assert_eq!(normalize_ui_scale_percent(120), 125);
        assert_eq!(normalize_ui_scale_percent(250), 200);
    }

    #[test]
    fn theme_and_accent_choices_round_trip() {
        assert_eq!(
            AppThemeMode::from_u8(AppThemeMode::Light.to_u8()),
            AppThemeMode::Light
        );
        assert_eq!(
            AppThemeMode::from_u8(AppThemeMode::Dark.to_u8()),
            AppThemeMode::Dark
        );
        for accent in AccentColor::ALL {
            assert_eq!(AccentColor::from_u8(accent.to_u8()), accent);
        }
    }

    #[test]
    fn app_labels_show_names_without_exe_or_window_title() {
        assert_eq!(
            localize_app_display(Language::English, "chrome.exe — long tab title [Ses]"),
            "Chrome [Audio]"
        );
        assert_eq!(friendly_app_name("Spotify.EXE"), "Spotify");
    }
}

fn request_window_size_for_scale(
    ctx: &egui::Context,
    previous_scale_percent: u32,
    target_scale_percent: u32,
) {
    let target_monitor_scale =
        previous_scale_percent as f32 / target_scale_percent.max(1) as f32 * 0.88;
    let (window_size, min_window_size) = ctx.input(|input| {
        let base_size = egui::vec2(INITIAL_WINDOW_SIZE[0], INITIAL_WINDOW_SIZE[1]);
        let base_min_size = egui::vec2(MIN_WINDOW_SIZE[0], MIN_WINDOW_SIZE[1]);
        let max_size = input
            .viewport()
            .monitor_size
            .map(|size| size * target_monitor_scale);
        let window_size = if let Some(max_size) = max_size {
            egui::vec2(base_size.x.min(max_size.x), base_size.y.min(max_size.y))
        } else {
            base_size
        };
        let window_size = egui::vec2(window_size.x.max(1.0), window_size.y.max(1.0));
        let min_window_size = egui::vec2(
            base_min_size.x.min(window_size.x),
            base_min_size.y.min(window_size.y),
        );
        (window_size, min_window_size)
    });

    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(min_window_size));
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(window_size));
}

#[derive(Clone)]
struct TargetConfigEntry {
    device_name: String,
    volume_pct: u32,
    latency_ms: u32,
    channel_mode: u8,
}

impl TargetConfigEntry {
    fn encode(&self) -> String {
        format!(
            "{}~{}~{}~{}",
            self.device_name.replace(['|', ';', '~', '\n', '\r'], " "),
            self.volume_pct,
            self.latency_ms,
            self.channel_mode
        )
    }

    fn decode(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.split('~').collect();
        if parts.len() == 4 {
            Some(Self {
                device_name: parts[0].to_string(),
                volume_pct: parts[1].parse().unwrap_or(100).min(150),
                latency_ms: parts[2].parse().unwrap_or(0).min(500),
                channel_mode: parts[3].parse().unwrap_or(0),
            })
        } else {
            None
        }
    }
}

#[derive(Clone)]
struct AudioPreset {
    name: String,
    primary_name: String,
    targets: Vec<TargetConfigEntry>,
    target_app_exe: String,
    extra_apps: Vec<String>,
}

struct SavedConfig {
    primary_name: String,
    targets: Vec<TargetConfigEntry>,
    minimize_to_tray: bool,
    start_minimized: bool,
    auto_connect: bool,
    start_with_windows: bool,
    hotkey_config: HotkeyConfig,
    language: Language,
    ui_scale_percent: u32,
    theme_mode: AppThemeMode,
    accent_color: AccentColor,
    windows_audio_mode: WindowsAudioMode,
    target_app_exe: String,
    extra_apps: Vec<String>,
}

fn decode_extra_apps(value: &str) -> Vec<String> {
    value
        .split(';')
        .map(str::trim)
        .filter(|app| !app.is_empty())
        .map(str::to_string)
        .collect()
}

fn encode_extra_apps(apps: &[String]) -> String {
    apps.iter()
        .map(|app| app.replace([';', '|', '\n', '\r'], " "))
        .collect::<Vec<_>>()
        .join(";")
}

impl SavedConfig {
    fn data_dir_for_executable(executable: &Path) -> Option<PathBuf> {
        executable.parent().map(|parent| parent.join("_Data"))
    }

    fn dir() -> Option<PathBuf> {
        let executable = std::env::current_exe().ok()?;
        let dir = Self::data_dir_for_executable(&executable)?;
        if let Err(error) = std::fs::create_dir_all(&dir) {
            eprintln!(
                "Could not create app data directory {}: {error}",
                dir.display()
            );
            return None;
        }

        Some(dir)
    }

    fn legacy_file_paths(dir: &Path, file_name: &str) -> Vec<PathBuf> {
        let mut paths = vec![dir.join(file_name)];
        if let Some(local_app_data) = std::env::var_os("LOCALAPPDATA") {
            paths.push(
                PathBuf::from(local_app_data)
                    .join("MixedSounds")
                    .join(file_name),
            );
        }
        paths
    }

    fn read_legacy_file(dir: &Path, file_name: &str) -> Result<String, String> {
        for path in Self::legacy_file_paths(dir, file_name) {
            if path.is_file() {
                return std::fs::read_to_string(&path)
                    .map_err(|error| format!("Could not read {}: {error}", path.display()));
            }
        }
        Ok(String::new())
    }

    fn remove_legacy_files(dir: &Path) {
        for file_name in ["config.txt", "presets.txt"] {
            for path in Self::legacy_file_paths(dir, file_name) {
                if path.is_file() {
                    if let Err(error) = std::fs::remove_file(&path) {
                        eprintln!(
                            "Could not remove migrated app data {}: {error}",
                            path.display()
                        );
                    }
                }
            }
        }
    }

    fn encode_data_payload(config: &str, presets: &str) -> Result<Vec<u8>, String> {
        let config_len = u32::try_from(config.len())
            .map_err(|_| "App config is too large to save".to_string())?;
        let presets_len = u32::try_from(presets.len())
            .map_err(|_| "App presets are too large to save".to_string())?;
        let mut payload = Vec::with_capacity(12 + config.len() + presets.len());
        payload.extend_from_slice(APP_DATA_PAYLOAD_MAGIC);
        payload.extend_from_slice(&config_len.to_le_bytes());
        payload.extend_from_slice(&presets_len.to_le_bytes());
        payload.extend_from_slice(config.as_bytes());
        payload.extend_from_slice(presets.as_bytes());
        Ok(payload)
    }

    fn decode_data_payload(payload: &[u8]) -> Result<(String, String), String> {
        if payload.len() < 12 || &payload[..4] != APP_DATA_PAYLOAD_MAGIC {
            return Err("Encrypted app data has an invalid payload header".to_string());
        }
        let config_len = u32::from_le_bytes(payload[4..8].try_into().unwrap()) as usize;
        let presets_len = u32::from_le_bytes(payload[8..12].try_into().unwrap()) as usize;
        let expected_len = 12usize
            .checked_add(config_len)
            .and_then(|length| length.checked_add(presets_len))
            .ok_or_else(|| "Encrypted app data has invalid lengths".to_string())?;
        if payload.len() != expected_len {
            return Err("Encrypted app data has invalid lengths".to_string());
        }
        let config_end = 12 + config_len;
        let config = std::str::from_utf8(&payload[12..config_end])
            .map_err(|error| format!("Encrypted app config is invalid UTF-8: {error}"))?;
        let presets = std::str::from_utf8(&payload[config_end..])
            .map_err(|error| format!("Encrypted app presets are invalid UTF-8: {error}"))?;
        Ok((config.to_string(), presets.to_string()))
    }

    fn free_dpapi_buffer(buffer: *mut u8) -> Result<(), String> {
        let remaining = unsafe { windows_sys::Win32::Foundation::LocalFree(buffer.cast()) };
        if remaining.is_null() {
            Ok(())
        } else {
            Err(format!(
                "Windows could not release an app-data buffer: {}",
                std::io::Error::last_os_error()
            ))
        }
    }

    fn protect_data(data: &[u8]) -> Result<Vec<u8>, String> {
        use windows_sys::Win32::Security::Cryptography::{
            CryptProtectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        };

        let data_len = u32::try_from(data.len())
            .map_err(|_| "App data is too large to encrypt".to_string())?;
        let input = CRYPT_INTEGER_BLOB {
            cbData: data_len,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let succeeded = unsafe {
            CryptProtectData(
                &input,
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if succeeded == 0 {
            return Err(format!(
                "Windows could not encrypt app data: {}",
                std::io::Error::last_os_error()
            ));
        }
        if output.pbData.is_null() {
            return Err("Windows returned an empty encrypted app-data buffer".to_string());
        }
        let encrypted =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
        Self::free_dpapi_buffer(output.pbData)?;
        Ok(encrypted)
    }

    fn unprotect_data(data: &[u8]) -> Result<Vec<u8>, String> {
        use windows_sys::Win32::Security::Cryptography::{
            CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
        };

        let data_len =
            u32::try_from(data.len()).map_err(|_| "Encrypted app data is too large".to_string())?;
        let input = CRYPT_INTEGER_BLOB {
            cbData: data_len,
            pbData: data.as_ptr() as *mut u8,
        };
        let mut output = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        let succeeded = unsafe {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
        };
        if succeeded == 0 {
            return Err(format!(
                "Windows could not decrypt app data: {}",
                std::io::Error::last_os_error()
            ));
        }
        if output.pbData.is_null() {
            return Err("Windows returned an empty decrypted app-data buffer".to_string());
        }
        let decrypted =
            unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
        Self::free_dpapi_buffer(output.pbData)?;
        Ok(decrypted)
    }

    fn save_data(dir: &Path, config: &str, presets: &str) -> Result<(), String> {
        let payload = Self::encode_data_payload(config, presets)?;
        let encrypted_payload = Self::protect_data(&payload)?;
        let mut file_contents = Vec::with_capacity(4 + encrypted_payload.len());
        file_contents.extend_from_slice(APP_DATA_FILE_MAGIC);
        file_contents.extend_from_slice(&encrypted_payload);
        let path = dir.join(APP_DATA_FILE_NAME);
        std::fs::write(&path, file_contents)
            .map_err(|error| format!("Could not write {}: {error}", path.display()))
    }

    fn load_data() -> Result<(String, String), String> {
        let dir = Self::dir().ok_or_else(|| "Could not locate app data directory".to_string())?;
        let encrypted_path = dir.join(APP_DATA_FILE_NAME);
        let legacy_encrypted_path = dir.join(LEGACY_APP_DATA_FILE_NAME);
        if !encrypted_path.exists() && legacy_encrypted_path.is_file() {
            std::fs::rename(&legacy_encrypted_path, &encrypted_path).map_err(|error| {
                format!(
                    "Could not rename {} to {}: {error}",
                    legacy_encrypted_path.display(),
                    encrypted_path.display()
                )
            })?;
        }
        if encrypted_path.is_file() {
            let file_contents = std::fs::read(&encrypted_path)
                .map_err(|error| format!("Could not read {}: {error}", encrypted_path.display()))?;
            if file_contents.len() < 4 || &file_contents[..4] != APP_DATA_FILE_MAGIC {
                return Err(format!(
                    "{} has an invalid file header",
                    encrypted_path.display()
                ));
            }
            let payload = Self::unprotect_data(&file_contents[4..])?;
            let data = Self::decode_data_payload(&payload)?;
            if legacy_encrypted_path.is_file() {
                if let Err(error) = std::fs::remove_file(&legacy_encrypted_path) {
                    eprintln!(
                        "Could not remove old encrypted data file {}: {error}",
                        legacy_encrypted_path.display()
                    );
                }
            }
            return Ok(data);
        }

        let config = Self::read_legacy_file(&dir, "config.txt")?;
        let presets = Self::read_legacy_file(&dir, "presets.txt")?;
        Self::save_data(&dir, &config, &presets)?;
        Self::remove_legacy_files(&dir);
        Ok((config, presets))
    }

    fn load() -> Self {
        let mut cfg = Self {
            primary_name: String::new(),
            targets: Vec::new(),
            minimize_to_tray: true,
            start_minimized: false,
            auto_connect: false,
            start_with_windows: is_startup_enabled(),
            hotkey_config: HotkeyConfig::default(),
            language: Language::English,
            ui_scale_percent: 100,
            theme_mode: AppThemeMode::Dark,
            accent_color: AccentColor::Monochrome,
            windows_audio_mode: WindowsAudioMode::Windows11,
            target_app_exe: String::new(),
            extra_apps: Vec::new(),
        };
        let text = match Self::load_data() {
            Ok((config, _)) => config,
            Err(error) => {
                eprintln!("Could not load encrypted app config: {error}");
                return cfg;
            }
        };
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                match k {
                    "primary" => cfg.primary_name = v.to_string(),
                    "target" => {
                        if let Some(entry) = TargetConfigEntry::decode(v) {
                            cfg.targets.push(entry);
                        }
                    }
                    "tray" => cfg.minimize_to_tray = v == "1",
                    "start_minimized" => cfg.start_minimized = v == "1",
                    "autoconnect" => cfg.auto_connect = v == "1",
                    "start_with_windows" => cfg.start_with_windows = v == "1",
                    "hotkey" => cfg.hotkey_config = HotkeyConfig::from_saved(v).unwrap_or_default(),
                    "language" => cfg.language = Language::from_code(v),
                    "ui_scale" => {
                        cfg.ui_scale_percent =
                            normalize_ui_scale_percent(v.parse::<u32>().unwrap_or(100))
                    }
                    "theme" => cfg.theme_mode = AppThemeMode::from_u8(v.parse::<u8>().unwrap_or(0)),
                    "accent" => {
                        cfg.accent_color = AccentColor::from_u8(v.parse::<u8>().unwrap_or(0))
                    }
                    "audio_mode" => {
                        cfg.windows_audio_mode =
                            WindowsAudioMode::from_u8(v.parse::<u8>().unwrap_or(1))
                    }
                    "targetapp" => cfg.target_app_exe = v.to_string(),
                    "extraapps" => cfg.extra_apps = decode_extra_apps(v),
                    _ => {}
                }
            }
        }
        cfg
    }

    fn save(&self) {
        let mut content = format!(
            "primary={}\ntray={}\nstart_minimized={}\nautoconnect={}\nstart_with_windows={}\nhotkey={}\nlanguage={}\nui_scale={}\ntheme={}\naccent={}\naudio_mode={}\ntargetapp={}\nextraapps={}\n",
            self.primary_name,
            u8::from(self.minimize_to_tray),
            u8::from(self.start_minimized),
            u8::from(self.auto_connect),
            u8::from(self.start_with_windows),
            self.hotkey_config.encode(),
            self.language.code(),
            normalize_ui_scale_percent(self.ui_scale_percent),
            self.theme_mode.to_u8(),
            self.accent_color.to_u8(),
            self.windows_audio_mode.to_u8(),
            self.target_app_exe.replace(['\n', '\r'], " "),
            encode_extra_apps(&self.extra_apps),
        );
        for t in &self.targets {
            content.push_str(&format!("target={}\n", t.encode()));
        }
        let dir = match Self::dir() {
            Some(dir) => dir,
            None => {
                eprintln!("Could not locate app data directory to save config");
                return;
            }
        };
        let (_, presets) = match Self::load_data() {
            Ok(data) => data,
            Err(error) => {
                eprintln!("Could not preserve app presets while saving config: {error}");
                return;
            }
        };
        if let Err(error) = Self::save_data(&dir, &content, &presets) {
            eprintln!("Could not save encrypted app config: {error}");
        }
    }

    fn load_presets() -> Vec<AudioPreset> {
        let text = match Self::load_data() {
            Ok((_, presets)) => presets,
            Err(error) => {
                eprintln!("Could not load encrypted app presets: {error}");
                return Vec::new();
            }
        };
        text.lines()
            .filter_map(|line| {
                let parts: Vec<&str> = line.split('|').collect();
                if parts.len() == 3 || parts.len() == 5 || parts.len() == 6 {
                    let targets: Vec<TargetConfigEntry> = parts[2]
                        .split(';')
                        .filter_map(TargetConfigEntry::decode)
                        .collect();
                    if !targets.is_empty() {
                        let target_app_exe = if parts.len() >= 5 && parts[3] != "0" {
                            parts[4].to_string()
                        } else {
                            String::new()
                        };
                        let extra_apps = if parts.len() == 6 {
                            decode_extra_apps(parts[5])
                        } else {
                            Vec::new()
                        };
                        return Some(AudioPreset {
                            name: parts[0].chars().take(MAX_PRESET_NAME_CHARS).collect(),
                            primary_name: parts[1].to_string(),
                            targets,
                            target_app_exe,
                            extra_apps,
                        });
                    }
                }
                None
            })
            .collect()
    }

    fn save_presets(presets: &[AudioPreset]) {
        let Some(dir) = Self::dir() else {
            eprintln!("Could not locate app data directory to save presets");
            return;
        };
        let mut out = String::new();
        for p in presets {
            let encoded_targets: Vec<String> = p.targets.iter().map(|t| t.encode()).collect();
            let mode_num: u8 = if p.target_app_exe.is_empty() { 0 } else { 1 };
            let name: String = p.name.chars().take(MAX_PRESET_NAME_CHARS).collect();
            out.push_str(&format!(
                "{}|{}|{}|{}|{}|{}\n",
                name.replace(['|', ';', '~', '\n', '\r'], " "),
                p.primary_name.replace(['|', ';', '~', '\n', '\r'], " "),
                encoded_targets.join(";"),
                mode_num,
                p.target_app_exe.replace(['|', ';', '~', '\n', '\r'], " "),
                encode_extra_apps(&p.extra_apps),
            ));
        }
        let (config, _) = match Self::load_data() {
            Ok(data) => data,
            Err(error) => {
                eprintln!("Could not preserve app config while saving presets: {error}");
                return;
            }
        };
        if let Err(error) = Self::save_data(&dir, &config, &out) {
            eprintln!("Could not save encrypted app presets: {error}");
        }
    }
}

struct OutputSlot {
    device_idx: usize,
    target_name: String,
    volume_pct: u32,
    latency_ms: u32,
    channel_mode: ChannelMode,
    metrics: Arc<TargetMetrics>,
}

impl OutputSlot {
    fn from_entry(
        entry: &TargetConfigEntry,
        devices: &[(String, Device)],
        fallback_idx: usize,
    ) -> Self {
        let idx = devices
            .iter()
            .position(|(n, _)| n == &entry.device_name)
            .unwrap_or(fallback_idx);
        let name = if !entry.device_name.is_empty() {
            entry.device_name.clone()
        } else {
            devices.get(idx).map(|(n, _)| n.clone()).unwrap_or_default()
        };
        let vol_pct = entry.volume_pct.min(150);
        let lat = entry.latency_ms.min(500);
        let mode = ChannelMode::from_u8(entry.channel_mode);

        Self {
            device_idx: idx,
            target_name: name,
            volume_pct: vol_pct,
            latency_ms: lat,
            channel_mode: mode,
            metrics: TargetMetrics::new(vol_pct as f32 / 100.0, lat, entry.channel_mode),
        }
    }

    fn to_entry(&self, devices: &[(String, Device)]) -> TargetConfigEntry {
        let name = if !self.target_name.is_empty() {
            self.target_name.clone()
        } else {
            devices
                .get(self.device_idx)
                .map(|(n, _)| n.clone())
                .unwrap_or_default()
        };
        TargetConfigEntry {
            device_name: name,
            volume_pct: self.volume_pct,
            latency_ms: self.latency_ms,
            channel_mode: self.channel_mode as u8,
        }
    }
}

pub struct MixedSoundsApp {
    router: AudioRouter,
    sys_bridge: SystemBridge,
    devices: Vec<(String, Device)>,
    primary_idx: usize,
    primary_volume_pct: u32,
    primary_muted: bool,
    audio_apps: Vec<AudioAppInfo>,
    target_app_exe: String,
    extra_apps: Vec<String>,
    slots: Vec<OutputSlot>,
    minimize_to_tray: bool,
    start_minimized: bool,
    auto_connect: bool,
    start_with_windows: bool,
    hotkey_config: HotkeyConfig,
    capturing_hotkey: bool,
    language: Language,
    ui_scale_percent: u32,
    theme_mode: AppThemeMode,
    theme_transition_from: Option<AppThemeMode>,
    theme_transition_started: Option<Instant>,
    accent_color: AccentColor,
    windows_audio_mode: WindowsAudioMode,
    last_window_scale_percent: u32,
    scale_resize_pending: bool,
    presets: Vec<AudioPreset>,
    new_preset_name: String,
    active_tab: AppTab,
    removing_slot_id: Option<egui::Id>,
    window_hidden: bool,
    force_quit: bool,
    latency_test: Option<LatencyTest>,
    status_msg: String,
    last_device_scan: Instant,
    last_volume_poll: Instant,
    last_app_scan: Instant,
    scan_sender: Sender<BackgroundScanResult>,
    scan_results: Receiver<BackgroundScanResult>,
    device_scan_active: Arc<AtomicBool>,
    volume_scan_active: Arc<AtomicBool>,
    app_scan_active: Arc<AtomicBool>,
}

impl MixedSoundsApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let saved = SavedConfig::load();
        configure_win11_theme(&cc.egui_ctx, saved.theme_mode, saved.accent_color);
        cc.egui_ctx
            .set_zoom_factor(saved.ui_scale_percent as f32 / 100.0);
        let start_minimized = saved.start_minimized;
        let sys_bridge =
            SystemBridge::start(cc.egui_ctx.clone(), saved.hotkey_config, saved.language);
        let mut startup_status = "Hazır".to_owned();
        let window_hidden = if start_minimized {
            match sys_bridge.hide_main_window() {
                Ok(()) => {
                    sys_bridge
                        .events
                        .is_window_hidden
                        .store(true, Ordering::Relaxed);
                    true
                }
                Err(error) => {
                    startup_status = format!("Başlangıçta gizleme başarısız: {error}");
                    false
                }
            }
        } else {
            false
        };
        let router = AudioRouter::new();
        let (scan_sender, scan_results) = mpsc::channel();
        let devices = AudioRouter::list_output_devices();
        let default_name = AudioRouter::default_output_name();

        let primary_idx = devices
            .iter()
            .position(|(n, _)| n == &saved.primary_name)
            .or_else(|| {
                default_name
                    .as_ref()
                    .and_then(|def| devices.iter().position(|(n, _)| n == def))
            })
            .unwrap_or(0);

        let primary_name = devices
            .get(primary_idx)
            .map(|(n, _)| n.as_str())
            .unwrap_or("");
        let (primary_volume_pct, primary_muted) =
            get_endpoint_volume(primary_name).unwrap_or((100, false));
        let audio_apps = list_audio_apps(primary_name);

        let mut slots = Vec::new();
        if !saved.targets.is_empty() {
            for (i, entry) in saved.targets.iter().enumerate() {
                let fallback = if devices.is_empty() {
                    0
                } else {
                    (primary_idx + 1 + i) % devices.len()
                };
                slots.push(OutputSlot::from_entry(entry, &devices, fallback));
            }
        } else {
            let initial_count = if devices.len() >= 3 { 2 } else { 1 };
            for i in 0..initial_count {
                let idx = if devices.is_empty() {
                    0
                } else {
                    (primary_idx + 1 + i) % devices.len()
                };
                let name = devices.get(idx).map(|(n, _)| n.clone()).unwrap_or_default();
                slots.push(OutputSlot {
                    device_idx: idx,
                    target_name: name,
                    volume_pct: 100,
                    latency_ms: 0,
                    channel_mode: ChannelMode::Stereo,
                    metrics: TargetMetrics::new(1.0, 0, 0),
                });
            }
        }

        let mut app = Self {
            router,
            sys_bridge,
            devices,
            primary_idx,
            primary_volume_pct,
            primary_muted,
            audio_apps,
            target_app_exe: if saved.windows_audio_mode == WindowsAudioMode::Windows11
                && supports_process_loopback()
            {
                saved.target_app_exe
            } else {
                String::new()
            },
            extra_apps: if saved.windows_audio_mode == WindowsAudioMode::Windows11
                && supports_process_loopback()
            {
                saved.extra_apps
            } else {
                Vec::new()
            },
            slots,
            minimize_to_tray: saved.minimize_to_tray,
            start_minimized,
            auto_connect: saved.auto_connect,
            start_with_windows: saved.start_with_windows,
            hotkey_config: saved.hotkey_config,
            capturing_hotkey: false,
            language: saved.language,
            ui_scale_percent: saved.ui_scale_percent,
            theme_mode: saved.theme_mode,
            theme_transition_from: None,
            theme_transition_started: None,
            accent_color: saved.accent_color,
            windows_audio_mode: saved.windows_audio_mode,
            last_window_scale_percent: 100,
            scale_resize_pending: true,
            presets: SavedConfig::load_presets(),
            new_preset_name: String::new(),
            active_tab: AppTab::Routing,
            removing_slot_id: None,
            window_hidden,
            force_quit: false,
            latency_test: None,
            status_msg: startup_status,
            last_device_scan: Instant::now(),
            last_volume_poll: Instant::now(),
            last_app_scan: Instant::now(),
            scan_sender,
            scan_results,
            device_scan_active: Arc::new(AtomicBool::new(false)),
            volume_scan_active: Arc::new(AtomicBool::new(false)),
            app_scan_active: Arc::new(AtomicBool::new(false)),
        };

        if app.auto_connect {
            app.start_routing();
        }

        app
    }

    fn primary_device_name(&self) -> &str {
        self.devices
            .get(self.primary_idx)
            .map(|(n, _)| n.as_str())
            .unwrap_or("")
    }

    fn start_latency_test(&mut self) {
        let mut targets = Vec::new();
        if let Some((_, primary_device)) = self.devices.get(self.primary_idx) {
            targets.push((primary_device, 0));
        }

        let mut used_indices = vec![self.primary_idx];
        targets.extend(self.slots.iter().filter_map(|slot| {
            if used_indices.contains(&slot.device_idx) {
                return None;
            }
            let (name, device) = self.devices.get(slot.device_idx)?;
            if !slot.target_name.is_empty() && name != &slot.target_name {
                return None;
            }
            used_indices.push(slot.device_idx);
            Some((device, slot.latency_ms))
        }));

        match LatencyTest::start(&targets) {
            Ok(test) => {
                self.latency_test = Some(test);
                self.status_msg = "Gecikme test sesi çalınıyor".into();
            }
            Err(error) => {
                self.latency_test = None;
                self.status_msg = error;
            }
        }
    }

    fn refresh_primary_endpoint_volume(&mut self) {
        if let Some((vol, muted)) = get_endpoint_volume(self.primary_device_name()) {
            self.primary_volume_pct = vol;
            self.primary_muted = muted;
        }
    }

    fn apply_primary_endpoint_volume(&self) {
        let name = self.primary_device_name();
        if !name.is_empty() {
            set_endpoint_volume(name, self.primary_volume_pct, self.primary_muted);
        }
    }

    fn refresh_audio_apps(&mut self) {
        self.audio_apps = list_audio_apps(self.primary_device_name());
        if self.reconcile_app_selections() {
            self.save_current_config();
        }
    }

    fn reconcile_app_selections(&mut self) -> bool {
        let mut changed = false;

        if !self.target_app_exe.is_empty()
            && !self
                .audio_apps
                .iter()
                .any(|app| app.exe_name.eq_ignore_ascii_case(&self.target_app_exe))
        {
            self.target_app_exe.clear();
            changed = true;
        }

        let before = self.extra_apps.len();
        self.extra_apps.retain(|app| {
            !app.eq_ignore_ascii_case(&self.target_app_exe)
                && self
                    .audio_apps
                    .iter()
                    .any(|running| running.exe_name.eq_ignore_ascii_case(app))
        });
        changed |= self.extra_apps.len() != before;

        changed
    }

    fn start_background_scan<F>(&self, active: &Arc<AtomicBool>, ctx: &egui::Context, scan: F)
    where
        F: FnOnce() -> BackgroundScanResult + Send + 'static,
    {
        if active
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Relaxed)
            .is_err()
        {
            return;
        }

        let sender = self.scan_sender.clone();
        let active = Arc::clone(active);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = scan();
            let _ = sender.send(result);
            active.store(false, Ordering::Release);
            ctx.request_repaint();
        });
    }

    fn apply_background_scan_results(&mut self) {
        while let Ok(result) = self.scan_results.try_recv() {
            match result {
                BackgroundScanResult::Devices(devices) => {
                    self.apply_device_scan(devices, false);
                }
                BackgroundScanResult::Apps(apps) => {
                    self.audio_apps = apps;
                    if self.reconcile_app_selections() {
                        self.save_current_config();
                        if self.router.is_running.load(Ordering::Relaxed) {
                            self.start_routing();
                        }
                    }
                }
                BackgroundScanResult::Volume(Some((volume, muted))) => {
                    self.primary_volume_pct = volume;
                    self.primary_muted = muted;
                }
                BackgroundScanResult::Volume(None) => {}
            }
        }
    }

    fn capture_hotkey_from_input(&mut self, ctx: &egui::Context) {
        if !self.capturing_hotkey {
            return;
        }

        let captured = ctx.input(|input| {
            input.events.iter().find_map(|event| {
                let egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } = event
                else {
                    return None;
                };

                if *key == egui::Key::Escape
                    && !modifiers.ctrl
                    && !modifiers.alt
                    && !modifiers.shift
                {
                    return Some(HotkeyCaptureResult::Cancelled);
                }

                let mut hotkey_modifiers = 0;
                if modifiers.ctrl || modifiers.command {
                    hotkey_modifiers |=
                        windows_sys::Win32::UI::Input::KeyboardAndMouse::MOD_CONTROL;
                }
                if modifiers.alt {
                    hotkey_modifiers |= windows_sys::Win32::UI::Input::KeyboardAndMouse::MOD_ALT;
                }
                if modifiers.shift {
                    hotkey_modifiers |= windows_sys::Win32::UI::Input::KeyboardAndMouse::MOD_SHIFT;
                }

                let virtual_key = egui_key_to_virtual_key(*key)?;
                let is_function_key = (0x70..=0x87).contains(&virtual_key);
                if hotkey_modifiers == 0 && !is_function_key {
                    return None;
                }

                Some(HotkeyCaptureResult::Assigned(HotkeyConfig {
                    modifiers: hotkey_modifiers,
                    virtual_key,
                }))
            })
        });

        match captured {
            Some(HotkeyCaptureResult::Cancelled) => {
                self.capturing_hotkey = false;
            }
            Some(HotkeyCaptureResult::Assigned(config)) => {
                self.set_hotkey_config(config);
            }
            None => {}
        }
    }

    fn set_hotkey_config(&mut self, config: HotkeyConfig) {
        self.hotkey_config = config;
        self.capturing_hotkey = false;
        self.sys_bridge.update_hotkey(config);
        self.save_current_config();
    }

    fn set_language(&mut self, language: Language) {
        self.language = language;
        self.sys_bridge.set_language(language);
        self.save_current_config();
    }

    fn save_current_config(&self) {
        let primary_name = self.primary_device_name().to_string();
        let targets: Vec<TargetConfigEntry> = self
            .slots
            .iter()
            .map(|s| s.to_entry(&self.devices))
            .collect();

        SavedConfig {
            primary_name,
            targets,
            minimize_to_tray: self.minimize_to_tray,
            start_minimized: self.start_minimized,
            auto_connect: self.auto_connect,
            start_with_windows: self.start_with_windows,
            hotkey_config: self.hotkey_config,
            language: self.language,
            ui_scale_percent: self.ui_scale_percent,
            theme_mode: self.theme_mode,
            accent_color: self.accent_color,
            windows_audio_mode: self.windows_audio_mode,
            target_app_exe: self.target_app_exe.clone(),
            extra_apps: self.extra_apps.clone(),
        }
        .save();
    }

    fn add_output_slot(&mut self, ctx: &egui::Context) {
        if self.slots.len() >= MAX_SECONDARY_SLOTS {
            return;
        }
        let next_idx = (0..self.devices.len())
            .find(|&idx| idx != self.primary_idx && !self.slots.iter().any(|s| s.device_idx == idx))
            .unwrap_or_else(|| {
                if self.devices.is_empty() {
                    0
                } else {
                    (self.primary_idx + 1) % self.devices.len()
                }
            });

        let name = self
            .devices
            .get(next_idx)
            .map(|(n, _)| n.clone())
            .unwrap_or_default();

        let metrics = TargetMetrics::new(1.0, 0, 0);
        ctx.animate_bool_responsive(output_slot_animation_id(&metrics).with("visible"), false);
        self.slots.push(OutputSlot {
            device_idx: next_idx,
            target_name: name,
            volume_pct: 100,
            latency_ms: 0,
            channel_mode: ChannelMode::Stereo,
            metrics,
        });

        self.save_current_config();
        if self.router.is_running.load(Ordering::Relaxed) {
            self.start_routing();
        }
    }

    fn sync_devices(&mut self, manual: bool) {
        let new_devices = AudioRouter::list_output_devices();
        self.apply_device_scan(new_devices, manual);
        if manual {
            self.refresh_primary_endpoint_volume();
        }
    }

    fn apply_device_scan(&mut self, new_devices: Vec<(String, Device)>, manual: bool) {
        let old_primary = self.devices.get(self.primary_idx).map(|(n, _)| n.clone());
        let old_names: Vec<String> = self.devices.iter().map(|(n, _)| n.clone()).collect();

        let new_names: Vec<String> = new_devices.iter().map(|(n, _)| n.clone()).collect();
        let devices_changed = new_names != old_names;

        if !manual && !devices_changed {
            return;
        }

        self.devices = new_devices;

        if let Some(name) = old_primary {
            if let Some(idx) = self.devices.iter().position(|(n, _)| n == &name) {
                self.primary_idx = idx;
            }
        }
        self.primary_idx = self.primary_idx.min(self.devices.len().saturating_sub(1));

        let mut reappeared_slot = false;
        for slot in &mut self.slots {
            if !slot.target_name.is_empty() {
                if let Some(idx) = self
                    .devices
                    .iter()
                    .position(|(n, _)| n == &slot.target_name)
                {
                    if slot.metrics.error.load(Ordering::Relaxed) {
                        reappeared_slot = true;
                    }
                    slot.device_idx = idx;
                }
            }
            slot.device_idx = slot.device_idx.min(self.devices.len().saturating_sub(1));
        }

        if manual {
            self.status_msg = format!("{} ses cihazı algılandı", self.devices.len());
        }

        if self.auto_connect {
            let is_running = self.router.is_running.load(Ordering::Relaxed);
            if !is_running || (devices_changed && reappeared_slot) {
                self.start_routing();
            }
        }
    }

    fn start_routing(&mut self) {
        if self.devices.is_empty() {
            self.status_msg = "Hata: Bağlı ses çıkış cihazı bulunamadı".into();
            return;
        }
        if !self.target_app_exe.is_empty() || !self.extra_apps.is_empty() {
            self.refresh_audio_apps();
        }

        if self.devices.get(self.primary_idx).is_none() {
            self.status_msg = "Hata: Ana cihaz bulunamadı".into();
            return;
        }

        let mut target_pairs: Vec<(&Device, Arc<TargetMetrics>)> = Vec::new();
        let mut used_indices = vec![self.primary_idx];

        for slot in &self.slots {
            slot.metrics.active.store(false, Ordering::Relaxed);
            slot.metrics.error.store(false, Ordering::Relaxed);

            if slot.device_idx == self.primary_idx || used_indices.contains(&slot.device_idx) {
                slot.metrics.error.store(true, Ordering::Relaxed);
                continue;
            }

            if let Some((dev_name, dev)) = self.devices.get(slot.device_idx) {
                if slot.target_name.is_empty() || dev_name == &slot.target_name {
                    used_indices.push(slot.device_idx);
                    target_pairs.push((dev, Arc::clone(&slot.metrics)));
                } else {
                    slot.metrics.error.store(true, Ordering::Relaxed);
                }
            }
        }

        if target_pairs.is_empty() {
            self.status_msg = "Hata: Ana cihazdan farklı en az 1 aktif ikincil çıkış seçin".into();
            return;
        }

        self.save_current_config();

        if self.windows_audio_mode == WindowsAudioMode::Windows11
            && !self.target_app_exe.is_empty()
            && !supports_process_loopback()
        {
            self.status_msg =
                "Hata: Uygulama bazlı ses yakalama Windows 11 Build 20348 veya üzeri gerektirir"
                    .into();
            self.target_app_exe.clear();
            self.extra_apps.clear();
            self.save_current_config();
            return;
        }

        let (loopback_sources, source_label) = match build_loopback_sources(
            &self.target_app_exe,
            &self.extra_apps,
            &self.audio_apps,
        ) {
            Ok(sources) => sources,
            Err(error) => {
                self.status_msg = error;
                return;
            }
        };

        match self
            .router
            .start_loopback_sources(&loopback_sources, &target_pairs)
        {
            Ok(active_count) => {
                self.status_msg = format!(
                    "Aktif — {} → {} ikincil çıkışa aktarılıyor",
                    source_label, active_count
                );
            }
            Err(err) => {
                self.status_msg = err;
            }
        }
    }

    fn toggle_routing(&mut self) {
        if self.router.is_running.load(Ordering::Relaxed) {
            self.router.stop();
            for slot in &self.slots {
                slot.metrics.active.store(false, Ordering::Relaxed);
                set_atomic_f32(&slot.metrics.peak, 0.0);
            }
            self.status_msg = "Durduruldu".into();
        } else {
            self.start_routing();
        }
    }

    fn apply_preset(&mut self, preset: &AudioPreset) {
        let was_running = self.router.is_running.load(Ordering::Relaxed);
        if was_running {
            self.router.stop();
        }

        if let Some(idx) = self
            .devices
            .iter()
            .position(|(n, _)| n == &preset.primary_name)
        {
            self.primary_idx = idx;
        }
        self.refresh_primary_endpoint_volume();

        self.target_app_exe = preset.target_app_exe.clone();
        self.extra_apps = preset
            .extra_apps
            .iter()
            .filter(|app| !app.eq_ignore_ascii_case(&self.target_app_exe))
            .cloned()
            .collect();
        if !self.target_app_exe.is_empty() {
            self.refresh_audio_apps();
        }

        self.slots.clear();
        for (i, entry) in preset.targets.iter().enumerate() {
            let fallback = if self.devices.is_empty() {
                0
            } else {
                (self.primary_idx + 1 + i) % self.devices.len()
            };
            self.slots
                .push(OutputSlot::from_entry(entry, &self.devices, fallback));
        }

        self.save_current_config();
        self.status_msg = format!("Profil yüklendi: {}", preset.name);

        if was_running || self.auto_connect {
            self.start_routing();
        }
    }
}

impl eframe::App for MixedSoundsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let theme_transition_progress = if let Some(started) = self.theme_transition_started {
            let progress = (started.elapsed().as_millis() as f32 / 220.0).clamp(0.0, 1.0);
            if progress >= 1.0 {
                self.theme_transition_from = None;
                self.theme_transition_started = None;
                1.0
            } else {
                progress
            }
        } else {
            1.0
        };
        if theme_transition_progress < 1.0 {
            ctx.request_repaint();
        }
        let test_error = self
            .latency_test
            .as_ref()
            .map(LatencyTest::has_error)
            .unwrap_or(false);
        let test_finished = self
            .latency_test
            .as_ref()
            .map(LatencyTest::is_finished)
            .unwrap_or(false);
        if test_error {
            self.latency_test = None;
            self.status_msg = "Gecikme test sesi oynatılamadı".into();
        } else if test_finished {
            self.latency_test = None;
        }

        if self.scale_resize_pending {
            request_window_size_for_scale(
                ctx,
                self.last_window_scale_percent,
                self.ui_scale_percent,
            );
            self.last_window_scale_percent = self.ui_scale_percent;
            self.scale_resize_pending = false;
        }

        self.apply_background_scan_results();
        self.capture_hotkey_from_input(ctx);

        if self.router.input_error.swap(false, Ordering::Relaxed) {
            self.router.stop();
            for slot in &self.slots {
                slot.metrics.active.store(false, Ordering::Relaxed);
            }
            self.status_msg = if !self.target_app_exe.is_empty() {
                "Hedef uygulama kapandı — Bekleniyor".into()
            } else {
                "Ses yakalama akışı kesildi — Bekleniyor".into()
            };
        }

        let is_running = self.router.is_running.load(Ordering::Relaxed);
        if is_running
            && self
                .slots
                .iter()
                .all(|s| !s.metrics.active.load(Ordering::Relaxed))
        {
            self.router.stop();
            self.status_msg = "İkincil cihaz bağlantısı kesildi — Bekleniyor".into();
        }

        let is_running = self.router.is_running.load(Ordering::Relaxed);
        let accent = self.accent_color.color_for_mode(self.theme_mode);
        self.sys_bridge
            .events
            .is_audio_running
            .store(is_running, Ordering::Relaxed);

        let toggle_audio_requests = self
            .sys_bridge
            .events
            .toggle_audio
            .swap(0, Ordering::SeqCst);
        for _ in 0..toggle_audio_requests {
            self.toggle_routing();
        }
        self.sys_bridge
            .events
            .is_window_hidden
            .store(self.window_hidden, Ordering::Relaxed);
        if self
            .sys_bridge
            .events
            .show_window
            .swap(false, Ordering::SeqCst)
        {
            self.window_hidden = false;
            self.sys_bridge
                .events
                .is_window_hidden
                .store(false, Ordering::Relaxed);
            self.sys_bridge.show_main_window();
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if self
            .sys_bridge
            .events
            .hide_window
            .swap(false, Ordering::SeqCst)
        {
            if let Err(error) = self.sys_bridge.hide_main_window() {
                self.status_msg = format!("Pencere gizlenemedi: {error}");
            } else {
                self.window_hidden = true;
                self.sys_bridge
                    .events
                    .is_window_hidden
                    .store(true, Ordering::Relaxed);
            }
        }
        if self
            .sys_bridge
            .events
            .toggle_window
            .swap(false, Ordering::SeqCst)
        {
            if self.window_hidden {
                self.window_hidden = false;
                self.sys_bridge
                    .events
                    .is_window_hidden
                    .store(false, Ordering::Relaxed);
                self.sys_bridge.show_main_window();
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            } else {
                match self.sys_bridge.hide_main_window() {
                    Ok(()) => {
                        self.window_hidden = true;
                        self.sys_bridge
                            .events
                            .is_window_hidden
                            .store(true, Ordering::Relaxed);
                    }
                    Err(error) => {
                        self.status_msg = format!("Pencere gizlenemedi: {error}");
                    }
                }
            }
        }
        if self
            .sys_bridge
            .events
            .quit_app
            .swap(false, Ordering::SeqCst)
        {
            self.force_quit = true;
            self.router.stop();
            self.sys_bridge.shutdown();
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if ctx.input(|i| i.viewport().close_requested()) && !self.force_quit {
            if self.minimize_to_tray {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                if let Err(error) = self.sys_bridge.hide_main_window() {
                    self.status_msg = format!("Pencere gizlenemedi: {error}");
                } else {
                    self.window_hidden = true;
                    self.sys_bridge
                        .events
                        .is_window_hidden
                        .store(true, Ordering::Relaxed);
                }
            } else {
                self.router.stop();
                self.sys_bridge.shutdown();
            }
        }

        if self.last_device_scan.elapsed() >= Duration::from_secs(2) {
            self.last_device_scan = Instant::now();
            self.start_background_scan(&self.device_scan_active, ctx, || {
                BackgroundScanResult::Devices(AudioRouter::list_output_devices())
            });
        }

        if !self.window_hidden && self.last_volume_poll.elapsed() >= Duration::from_secs(1) {
            self.last_volume_poll = Instant::now();
            if !ctx.input(|i| i.pointer.any_down()) {
                let device_name = self.primary_device_name().to_owned();
                self.start_background_scan(&self.volume_scan_active, ctx, move || {
                    BackgroundScanResult::Volume(get_endpoint_volume(&device_name))
                });
            }
        }

        if !self.window_hidden && self.last_app_scan.elapsed() >= Duration::from_secs(4) {
            self.last_app_scan = Instant::now();
            let device_name = self.primary_device_name().to_owned();
            self.start_background_scan(&self.app_scan_active, ctx, move || {
                BackgroundScanResult::Apps(list_audio_apps(&device_name))
            });
        }

        if self.window_hidden {
            ctx.request_repaint();
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        } else if is_running {
            ctx.request_repaint_after(Duration::from_millis(30));
        } else {
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        egui::TopBottomPanel::top("win11_header")
            .frame(
                egui::Frame::none()
                    .fill(theme_header_blended(
                        self.theme_transition_from,
                        self.theme_mode,
                        theme_transition_progress,
                    ))
                    .stroke(egui::Stroke::new(1.0_f32, theme_border(self.theme_mode)))
                    .inner_margin(egui::Margin::symmetric(16.0, 11.0)),
            )
            .show(ctx, |ui| {
                centered_content(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new("Mixed Sounds")
                                        .size(16.5)
                                        .strong()
                                        .color(ui.visuals().text_color()),
                                );
                                ui.add_space(4.0);
                                let output_count = (self.slots.len() + 1).to_string();
                                let output_label =
                                    format_text(self.language, "{} Çıkış", &[&output_count]);
                                win11_pill(ui, &output_label, is_running);
                            });
                            ui.label(
                                egui::RichText::new(text(self.language, "Çoklu Ses Yönlendirme"))
                                    .size(11.5)
                                    .color(ui.visuals().weak_text_color()),
                            );
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let refresh_btn = egui::Button::new(
                                egui::RichText::new(text(self.language, "Cihazları Yenile"))
                                    .size(12.0)
                                    .color(ui.visuals().text_color()),
                            )
                            .fill(theme_control(if ui.visuals().dark_mode {
                                AppThemeMode::Dark
                            } else {
                                AppThemeMode::Light
                            }))
                            .stroke(egui::Stroke::new(
                                1.0_f32,
                                theme_border(if ui.visuals().dark_mode {
                                    AppThemeMode::Dark
                                } else {
                                    AppThemeMode::Light
                                }),
                            ))
                            .rounding(egui::Rounding::same(6.0))
                            .min_size(egui::vec2(0.0, 28.0));

                            if add_animated_button(ui, refresh_btn, 6.0).clicked() {
                                if is_running {
                                    self.router.stop();
                                }
                                self.sync_devices(true);
                                self.refresh_audio_apps();
                            }
                        });
                    });
                });
            });

        egui::TopBottomPanel::bottom("win11_footer")
            .frame(
                egui::Frame::none()
                    .fill(theme_header_blended(
                        self.theme_transition_from,
                        self.theme_mode,
                        theme_transition_progress,
                    ))
                    .stroke(egui::Stroke::new(1.0_f32, theme_border(self.theme_mode)))
                    .inner_margin(egui::Margin::symmetric(16.0, 12.0)),
            )
            .show(ctx, |ui| {
                centered_content(ui, false, |ui| {
                    let start_progress = ctx.animate_bool_responsive(
                        egui::Id::new("routing_button_start"),
                        !is_running,
                    );
                    let btn_label = if is_running {
                        "Tüm Çıkışları Durdur"
                    } else {
                        "Çoklu Ses Çıkışını Başlat"
                    };
                    let fill = theme_control(self.theme_mode).lerp_to_gamma(accent, start_progress);
                    let text_color = ui
                        .visuals()
                        .text_color()
                        .lerp_to_gamma(accent_text_color(accent), start_progress);

                    let cta = egui::Button::new(
                        egui::RichText::new(text(self.language, btn_label))
                            .size(13.5)
                            .strong()
                            .color(text_color),
                    )
                    .fill(fill)
                    .stroke(egui::Stroke::new(
                        1.0_f32,
                        BORDER_SUBTLE.lerp_to_gamma(accent, start_progress),
                    ))
                    .rounding(egui::Rounding::same(7.0))
                    .min_size(egui::vec2(ui.available_width(), 38.0));

                    let resp = add_animated_button(ui, cta, 7.0);
                    if resp.hovered() && !is_running {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if resp.clicked() {
                        self.toggle_routing();
                    }

                    ui.add_space(7.0);

                    ui.horizontal(|ui| {
                        let (dot_rect, _) =
                            ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                        let dot_color = if is_running {
                            accent
                        } else {
                            ui.visuals().weak_text_color()
                        };
                        ui.painter()
                            .circle_filled(dot_rect.center(), 3.2, dot_color);

                        ui.label(
                            egui::RichText::new(text(self.language, "Durum:"))
                                .size(11.5)
                                .color(ui.visuals().weak_text_color()),
                        );
                        ui.label(
                            egui::RichText::new(translate_status(self.language, &self.status_msg))
                                .size(11.5)
                                .color(if is_running {
                                    ui.visuals().text_color()
                                } else {
                                    ui.visuals().weak_text_color()
                                }),
                        );

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let donate_btn = egui::Button::new(
                                egui::RichText::new("♥").size(15.0).strong().color(accent),
                            )
                            .fill(theme_control(self.theme_mode))
                            .stroke(egui::Stroke::new(1.0_f32, theme_border(self.theme_mode)))
                            .rounding(egui::Rounding::same(7.0))
                            .min_size(egui::vec2(32.0, 28.0));
                            if add_animated_button(ui, donate_btn, 7.0)
                                .on_hover_text(text(self.language, "Projeyi destekle"))
                                .clicked()
                            {
                                ctx.open_url(egui::OpenUrl::new_tab(
                                    "https://github.com/sponsors/MUARI01",
                                ));
                            }
                        });
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme_canvas_blended(
                        self.theme_transition_from,
                        self.theme_mode,
                        theme_transition_progress,
                    ))
                    .inner_margin(egui::Margin::symmetric(CENTRAL_PANEL_SIDE_MARGIN, 12.0)),
            )
            .show(ctx, |ui| {
                centered_content(ui, true, |ui| {
                let tab_width = (ui.available_width() - 12.0) / 3.0;
                let mut active_page_progress = 1.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    for (index, (tab, label)) in [
                        (AppTab::Routing, "Yönlendirme"),
                        (AppTab::Profiles, "Profiller"),
                        (AppTab::Settings, "Ayarlar"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let selected = self.active_tab == tab;
                        let tab_id = ui.id().with(("main_tab", index));
                        let selected_progress = ui
                            .ctx()
                            .animate_bool_responsive(tab_id.with("selected"), selected);
                        if selected {
                            active_page_progress = selected_progress;
                        }
                        let fill =
                            theme_control(self.theme_mode).lerp_to_gamma(accent, selected_progress);
                        let text_color =
                            ui.visuals().weak_text_color()
                                .lerp_to_gamma(accent_text_color(accent), selected_progress);
                        let stroke_color =
                            BORDER_SUBTLE.lerp_to_gamma(accent, selected_progress);
                        let tab_button = egui::Button::new(
                            egui::RichText::new(text(self.language, label))
                                .size(12.0)
                                .strong()
                                .color(text_color),
                        )
                        .fill(fill)
                        .stroke(egui::Stroke::new(1.0_f32, stroke_color))
                        .rounding(egui::Rounding::same(6.0))
                        .min_size(egui::vec2(tab_width, 32.0));

                        if add_animated_button(ui, tab_button, 6.0).clicked() {
                            self.active_tab = tab;
                            if tab != AppTab::Settings {
                                self.capturing_hotkey = false;
                            }
                        }
                    }
                });
                ui.add_space(8.0);

                let content_width = ui.available_width();
                let available_rect = ui.available_rect_before_wrap();
                let scroll_area_rect = egui::Rect::from_min_max(
                    available_rect.min,
                    egui::pos2(
                        available_rect.right() + CENTRAL_PANEL_SIDE_MARGIN,
                        available_rect.bottom(),
                    ),
                );
                let scroll_style = ui.spacing().scroll;
                ui.spacing_mut().scroll = egui::style::ScrollStyle::floating();
                ui.allocate_new_ui(
                    egui::UiBuilder::new()
                        .max_rect(scroll_area_rect)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .scroll_bar_visibility(
                                egui::containers::scroll_area::ScrollBarVisibility::VisibleWhenNeeded,
                            )
                            .show(ui, |ui| {
                                ui.set_opacity(active_page_progress);
                                ui.set_width(content_width);
                                ui.spacing_mut().item_spacing = egui::vec2(8.0, 10.0);

                        if self.active_tab == AppTab::Routing {
                        win11_card(ui, self.theme_mode, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(text(
                                        self.language,
                                        "Ana Ses Cihazı ve Kaynak",
                                    ))
                                        .size(13.5)
                                        .strong()
                                        .color(ui.visuals().text_color()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(text(self.language, ""))
                                                .size(11.5)
                                                .color(ui.visuals().weak_text_color()),
                                        );
                                    },
                                );
                            });

                            ui.add_space(2.0);

                            if device_combo(
                                ui,
                                "primary_device",
                                &self.devices,
                                &mut self.primary_idx,
                                self.language,
                            ) {
                                self.refresh_primary_endpoint_volume();
                                self.refresh_audio_apps();
                                self.save_current_config();
                                if is_running {
                                    self.start_routing();
                                }
                            }

                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(56.0, 22.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(text(self.language, "Ses"))
                                                .size(12.5)
                                                .color(ui.visuals().weak_text_color()),
                                        );
                                    },
                                );

                                let mute_btn_width = 68.0;
                                let slider_width =
                                    (ui.available_width() - mute_btn_width - 10.0).max(120.0);
                                ui.spacing_mut().slider_width = slider_width - 58.0;

                                let p_slider =
                                    egui::Slider::new(&mut self.primary_volume_pct, 0..=100)
                                        .suffix("%");
                                if ui.add(p_slider).changed() {
                                    if self.primary_volume_pct > 0 && self.primary_muted {
                                        self.primary_muted = false;
                                    }
                                    self.apply_primary_endpoint_volume();
                                }

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let mute_progress = ui.ctx().animate_bool_responsive(
                                            egui::Id::new("primary_mute"),
                                            self.primary_muted,
                                        );
                                        let m_fill = theme_control(self.theme_mode)
                                            .lerp_to_gamma(accent, mute_progress);
                                        let m_txt = ui
                                            .visuals()
                                            .weak_text_color()
                                            .lerp_to_gamma(accent_text_color(accent), mute_progress);
                                        let m_stroke = egui::Stroke::new(
                                            1.0 - mute_progress,
                                            theme_border(self.theme_mode)
                                                .lerp_to_gamma(accent, mute_progress),
                                        );
                                        let mute_btn = egui::Button::new(
                                            egui::RichText::new(text(self.language, "Sessiz"))
                                                .size(11.5)
                                                .color(m_txt),
                                        )
                                        .fill(m_fill)
                                        .stroke(m_stroke)
                                        .rounding(egui::Rounding::same(5.0))
                                        .min_size(egui::vec2(mute_btn_width, 24.0));

                                        if add_animated_button(ui, mute_btn, 5.0).clicked() {
                                            self.primary_muted = !self.primary_muted;
                                            self.apply_primary_endpoint_volume();
                                        }
                                    },
                                );
                            });

                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(56.0, 24.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(text(self.language, "Kaynak"))
                                                .size(12.5)
                                                .color(ui.visuals().weak_text_color()),
                                        );
                                    },
                                );

                                let refresh_label = text(self.language, "Yenile").to_owned();
                                let refresh_label_width = ui.ctx().fonts(|fonts| {
                                    fonts
                                        .layout_no_wrap(
                                            refresh_label.clone(),
                                            egui::FontId::proportional(11.5),
                                            TEXT_SECONDARY,
                                        )
                                        .size()
                                        .x
                                });
                                let ref_w = (refresh_label_width
                                    + ui.spacing().button_padding.x * 2.0)
                                    .max(56.0);
                                let combo_w = (ui.available_width()
                                    - ref_w
                                    - ui.spacing().item_spacing.x)
                                    .max(0.0);
                                let current_source_text: String = if self.target_app_exe.is_empty()
                                {
                                    text(self.language, ALL_AUDIO_LABEL).to_string()
                                } else {
                                    self.audio_apps
                                        .iter()
                                        .find(|a| {
                                            a.exe_name.eq_ignore_ascii_case(&self.target_app_exe)
                                        })
                                        .map(|a| localize_app_display(self.language, &a.display_name))
                                        .unwrap_or_else(|| {
                                            let app_name = friendly_app_name(&self.target_app_exe);
                                            format_text(
                                                self.language,
                                                "{} (Kapalı)",
                                                &[&app_name],
                                            )
                                        })
                                };

                                let mut source_changed = false;
                                ui.allocate_ui_with_layout(
                                    egui::vec2(combo_w, 24.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        egui::ComboBox::from_id_salt("winloop_source_combo")
                                            .width(combo_w)
                                            .wrap_mode(egui::TextWrapMode::Truncate)
                                            .selected_text(current_source_text)
                                            .show_ui(ui, |ui| {
                                                ui.set_width(combo_w);
                                                ui.set_max_width(combo_w);
                                                let all_selected =
                                                    self.target_app_exe.is_empty();
                                                let accent = ui.visuals().selection.bg_fill;
                                                if ui
                                                    .selectable_label(
                                                        all_selected,
                                                        egui::RichText::new(ALL_AUDIO_LABEL)
                                                            .size(12.0)
                                                            .color(if all_selected {
                                                                accent_text_color(accent)
                                                            } else {
                                                                ui.visuals().text_color()
                                                            }),
                                                    )
                                                    .clicked()
                                                    && !all_selected
                                                {
                                                    self.target_app_exe.clear();
                                                    source_changed = true;
                                                }
                                                if self.windows_audio_mode == WindowsAudioMode::Windows11 {
                                                    for info in &self.audio_apps {
                                                    let is_sel = self
                                                        .target_app_exe
                                                        .eq_ignore_ascii_case(&info.exe_name);
                                                    let display_name = localize_app_display(
                                                        self.language,
                                                        &info.display_name,
                                                    );
                                                    if ui
                                                        .selectable_label(
                                                            is_sel,
                                                            egui::RichText::new(display_name)
                                                                .size(12.0)
                                                                .color(if is_sel {
                                                                    accent_text_color(accent)
                                                                } else {
                                                                    ui.visuals().text_color()
                                                                }),
                                                        )
                                                        .clicked()
                                                        && !is_sel
                                                    {
                                                        self.target_app_exe =
                                                            info.exe_name.clone();
                                                        source_changed = true;
                                                    }
                                                }
                                                }
                                            });
                                    },
                                );

                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let ref_btn = egui::Button::new(
                                            egui::RichText::new(refresh_label)
                                                .size(11.5)
                                                .color(ui.visuals().weak_text_color()),
                                        )
                                        .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                        .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                                        .rounding(egui::Rounding::same(5.0))
                                        .min_size(egui::vec2(ref_w, 24.0));
                                        if add_animated_button(ui, ref_btn, 5.0).clicked() {
                                            self.refresh_audio_apps();
                                        }
                                    },
                                );

                                if source_changed {
                                    if !self.target_app_exe.is_empty() {
                                        self.extra_apps.retain(|app| {
                                            !app.eq_ignore_ascii_case(&self.target_app_exe)
                                        });
                                    }
                                    self.save_current_config();
                                    if is_running {
                                        self.start_routing();
                                    }
                                }
                            });

                            let all_system_selected = self.target_app_exe.is_empty();
                            let primary_source_exe = self.target_app_exe.clone();
                            let mut extra_apps = self.extra_apps.clone();
                            let mut extra_apps_changed = false;
                            ui.horizontal(|ui| {
                                ui.allocate_ui_with_layout(
                                    egui::vec2(100.0, 24.0),
                                    egui::Layout::left_to_right(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(text(
                                                self.language,
                                                "Ek uygulamalar",
                                            ))
                                            .size(12.5)
                                            .color(ui.visuals().weak_text_color()),
                                        );
                                    },
                                );

                                let combo_width = ui.available_width();
                                let selection_text = if extra_apps.is_empty() {
                                    text(self.language, "Yok").to_owned()
                                } else {
                                    format_text(
                                        self.language,
                                        "{} uygulama",
                                        &[&extra_apps.len().to_string()],
                                    )
                                };
                                let popup_id =
                                    ui.make_persistent_id("additional_source_apps_popup");
                                let button = add_animated_button(
                                    ui,
                                    egui::Button::new(
                                        egui::RichText::new(selection_text)
                                            .size(12.0)
                                            .color(ui.visuals().text_color()),
                                    )
                                    .fill(theme_control(if ui.visuals().dark_mode {
                                        AppThemeMode::Dark
                                    } else {
                                        AppThemeMode::Light
                                    }))
                                    .stroke(egui::Stroke::new(
                                        1.0_f32,
                                        theme_border(if ui.visuals().dark_mode {
                                            AppThemeMode::Dark
                                        } else {
                                            AppThemeMode::Light
                                        }),
                                    ))
                                    .min_size(egui::vec2(combo_width, 24.0))
                                    .rounding(egui::Rounding::same(5.0)),
                                    5.0,
                                );
                                if button.clicked() {
                                    ui.memory_mut(|memory| memory.toggle_popup(popup_id));
                                }

                                egui::popup::popup_below_widget(
                                    ui,
                                    popup_id,
                                    &button,
                                    egui::popup::PopupCloseBehavior::CloseOnClickOutside,
                                    |ui| {
                                        egui::Frame::popup(ui.style())
                                            .inner_margin(egui::Margin::symmetric(10.0, 8.0))
                                            .show(ui, |ui| {
                                                ui.set_max_width((combo_width - 20.0).max(100.0));
                                                ui.style_mut().wrap_mode =
                                                    Some(egui::TextWrapMode::Wrap);
                                                ui.label(text(
                                                    self.language,
                                                    if all_system_selected {
                                                        "Tüm sistem kaynağı zaten uygulama seslerini içerir."
                                                    } else if self.windows_audio_mode == WindowsAudioMode::Windows10 {
                                                        "Windows 10 modunda ek uygulama seçimi kullanılamaz."
                                                    } else {
                                                        "Ek uygulamalar, seçili uygulama kaynağıyla birlikte mikslenir."
                                                    },
                                                ));
                                                ui.add_space(4.0);
                                                if !extra_apps.is_empty() {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new(text(
                                                                    self.language,
                                                                    "Seçimleri kaldır",
                                                                ))
                                                                .size(11.5),
                                                            )
                                                            .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                                            .stroke(egui::Stroke::new(
                                                                1.0_f32,
                                                                theme_border(self.theme_mode),
                                                            ))
                                                            .rounding(egui::Rounding::same(5.0)),
                                                        )
                                                        .clicked()
                                                    {
                                                        extra_apps.clear();
                                                        extra_apps_changed = true;
                                                    }
                                                    ui.add_space(4.0);
                                                }
                                                egui::ScrollArea::vertical()
                                                    .max_height(220.0)
                                                    .show(ui, |ui| {
                                                        ui.set_width(
                                                            (combo_width - 20.0).max(100.0),
                                                        );
                                                        ui.add_enabled_ui(
                                                            !all_system_selected
                                                                && self.windows_audio_mode
                                                                    == WindowsAudioMode::Windows11,
                                                            |ui| {
                                                                for info in &self.audio_apps {
                                                                    let is_primary = info
                                                                        .exe_name
                                                                        .eq_ignore_ascii_case(
                                                                            &primary_source_exe,
                                                                        );
                                                                    let mut selected =
                                                                        extra_apps.iter().any(
                                                                            |app| {
                                                                                app.eq_ignore_ascii_case(
                                                                                    &info.exe_name,
                                                                                )
                                                                            },
                                                                        );
                                                                    let response = ui.add_enabled(
                                                                        !is_primary,
                                                                        egui::Checkbox::new(
                                                                            &mut selected,
                                                                            localize_app_display(
                                                                                self.language,
                                                                                &info.display_name,
                                                                            ),
                                                                        ),
                                                                    );
                                                                    if response.changed() {
                                                                        extra_apps_changed =
                                                                            true;
                                                                        if selected {
                                                                            extra_apps.push(
                                                                                info.exe_name.clone(),
                                                                            );
                                                                        } else {
                                                                            extra_apps.retain(
                                                                                |app| {
                                                                                    !app.eq_ignore_ascii_case(
                                                                                        &info.exe_name,
                                                                                    )
                                                                                },
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                            },
                                                        );
                                                    });
                                            });
                                    },
                                );
                            });

                            if extra_apps_changed {
                                self.extra_apps = extra_apps;
                                self.save_current_config();
                                if is_running {
                                    self.start_routing();
                                }
                            }

                            ui.add_space(2.0);
                            let p_peak = get_atomic_f32(&self.router.primary_peak)
                                .clamp(0.0, 1.0)
                                .sqrt();
                            win11_meter(ui, p_peak, 4.5);
                        })
                        .response
                        .rect
                        .width();

                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(text(self.language, "İKİNCİL ÇIKIŞLAR"))
                                    .size(11.0)
                                    .strong()
                                    .color(ui.visuals().weak_text_color()),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} / {}",
                                            self.slots.len(),
                                            MAX_SECONDARY_SLOTS
                                        ))
                                        .size(11.0)
                                        .color(ui.visuals().weak_text_color()),
                                    );
                                    let test_button = egui::Button::new(
                                        egui::RichText::new(text(
                                            self.language,
                                            "Gecikmeyi Test Et",
                                        ))
                                        .size(10.5)
                                        .color(ui.visuals().text_color()),
                                    )
                                    .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                    .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                                    .rounding(egui::Rounding::same(5.0))
                                    .min_size(egui::vec2(112.0, 24.0));
                                    let test_clicked = add_animated_button(ui, test_button, 5.0)
                                        .on_hover_text(text(
                                            self.language,
                                            "Tüm ikincil çıkışlarda gecikme ayarına göre kısa bir ses çalar.",
                                        ))
                                        .clicked();
                                    if test_clicked {
                                        self.start_latency_test();
                                    }
                                },
                            );
                        });

                        let mut remove_slot_idx: Option<usize> = None;
                        let mut remove_requested_id: Option<egui::Id> = None;
                        let mut needs_restart = false;
                        let mut latency_changed = false;
                        let can_remove =
                            self.slots.len() > 1 && self.removing_slot_id.is_none();

                        for (i, slot) in self.slots.iter_mut().enumerate() {
                            let slot_index = (i + 1).to_string();
                            let slot_animation_id = output_slot_animation_id(&slot.metrics);
                            let is_removing =
                                self.removing_slot_id == Some(slot_animation_id);
                            let visibility = ui.ctx().animate_bool_responsive(
                                slot_animation_id.with("visible"),
                                !is_removing,
                            );
                            if is_removing && visibility <= 0.01 {
                                remove_slot_idx = Some(i);
                            }
                            ui.scope(|ui| {
                                ui.set_opacity(visibility);
                                win11_card(ui, self.theme_mode, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format_text(
                                            self.language,
                                            "İkincil Çıkış #{}",
                                            &[&slot_index],
                                        ))
                                            .size(13.5)
                                            .strong()
                                            .color(ui.visuals().text_color()),
                                    );

                                    if slot.metrics.active.load(Ordering::Relaxed) {
                                        win11_status_badge(ui, text(self.language, "Aktif"), true);
                                    } else if slot.metrics.error.load(Ordering::Relaxed) {
                                        win11_status_badge(
                                            ui,
                                            text(self.language, "Bağlı Değil / Çakışma"),
                                            false,
                                        );
                                    }

                                    if can_remove {
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                let del_btn = egui::Button::new(
                                                    egui::RichText::new(text(self.language, "Kaldır"))
                                                        .size(11.5)
                                                        .color(ui.visuals().weak_text_color()),
                                                )
                                                .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                                .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                                                .rounding(egui::Rounding::same(5.0))
                                                .min_size(egui::vec2(0.0, 22.0));
                                                if add_animated_button(ui, del_btn, 5.0).clicked() {
                                                    remove_requested_id = Some(slot_animation_id);
                                                }
                                            },
                                        );
                                    }
                                });

                                let combo_id = format!("secondary_device_{i}");
                                if device_combo(
                                    ui,
                                    &combo_id,
                                    &self.devices,
                                    &mut slot.device_idx,
                                    self.language,
                                )
                                {
                                    if let Some((name, _)) = self.devices.get(slot.device_idx) {
                                        slot.target_name = name.clone();
                                    }
                                    needs_restart = true;
                                }

                                ui.add_space(2.0);

                                let mut muted = slot.metrics.muted.load(Ordering::Relaxed);
                                ui.horizontal(|ui| {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(56.0, 22.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(text(self.language, "Ses"))
                                                    .size(12.5)
                                                    .color(ui.visuals().weak_text_color()),
                                            );
                                        },
                                    );

                                    let mute_btn_width = 68.0;
                                    let slider_width =
                                        (ui.available_width() - mute_btn_width - 10.0).max(120.0);
                                    ui.spacing_mut().slider_width = slider_width - 58.0;

                                    let slider = egui::Slider::new(&mut slot.volume_pct, 0..=150)
                                        .suffix("%");
                                    if ui.add(slider).changed() {
                                        set_atomic_f32(
                                            &slot.metrics.volume,
                                            slot.volume_pct as f32 / 100.0,
                                        );
                                    }

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let mute_progress = ui
                                                .ctx()
                                                .animate_bool_responsive(
                                                    slot_animation_id.with("muted"),
                                                    muted,
                                                );
                                            let m_fill = theme_control(self.theme_mode)
                                                .lerp_to_gamma(accent, mute_progress);
                                            let m_txt = ui
                                                .visuals()
                                                .weak_text_color()
                                                .lerp_to_gamma(accent_text_color(accent), mute_progress);
                                            let m_stroke = egui::Stroke::new(
                                                1.0 - mute_progress,
                                                theme_border(self.theme_mode).lerp_to_gamma(
                                                    accent,
                                                    mute_progress,
                                                ),
                                            );
                                            let mute_btn = egui::Button::new(
                                                egui::RichText::new(text(self.language, "Sessiz"))
                                                    .size(11.5)
                                                    .color(m_txt),
                                            )
                                            .fill(m_fill)
                                            .stroke(m_stroke)
                                            .rounding(egui::Rounding::same(5.0))
                                            .min_size(egui::vec2(mute_btn_width, 24.0));

                                            if add_animated_button(ui, mute_btn, 5.0).clicked() {
                                                muted = !muted;
                                                slot.metrics.muted.store(muted, Ordering::Relaxed);
                                            }
                                        },
                                    );
                                });

                                ui.horizontal(|ui| {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(56.0, 22.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(text(self.language, "Cihaz gec."))
                                                    .size(12.5)
                                                    .color(ui.visuals().weak_text_color()),
                                            )
                                            .on_hover_text(
                                                text(
                                                    self.language,
                                                    "Cihazın tahmini doğal gecikmesi. Daha hızlı çıkışlar en gecikmeli cihaza göre bekletilir.",
                                                ),
                                            );
                                        },
                                    );

                                    let available_width = ui.available_width();
                                    let item_spacing = ui.spacing().item_spacing.x;
                                    ui.spacing_mut().slider_width =
                                        (available_width - 64.0 - item_spacing).max(0.0);
                                    let lat_slider =
                                        egui::Slider::new(&mut slot.latency_ms, 0..=500)
                                            .suffix(" ms")
                                            .custom_formatter(|value, _| {
                                                let value = format!("{:.0}", value);
                                                format!(
                                                    "{}{}",
                                                    "\u{2007}".repeat(3usize.saturating_sub(value.len())),
                                                    value
                                                )
                                            });
                                    if ui.add(lat_slider).changed() {
                                        slot.metrics
                                            .latency_ms
                                            .store(slot.latency_ms, Ordering::Relaxed);
                                        latency_changed = true;
                                    }
                                });

                                ui.horizontal(|ui| {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(56.0, 24.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(text(self.language, "Kanal"))
                                                    .size(12.5)
                                                    .color(ui.visuals().weak_text_color()),
                                            );
                                        },
                                    );

                                    if win11_segmented_channel(
                                        ui,
                                        &mut slot.channel_mode,
                                        self.language,
                                    ) {
                                        slot.metrics
                                            .channel_mode
                                            .store(slot.channel_mode as u8, Ordering::Relaxed);
                                    }
                                });

                                ui.add_space(2.0);
                                let s_peak =
                                    get_atomic_f32(&slot.metrics.peak).clamp(0.0, 1.0).sqrt();
                                win11_meter(ui, s_peak, 4.0);
                            });
                            });
                        }

                        if latency_changed {
                            self.save_current_config();
                        }

                        if let Some(id) = remove_requested_id {
                            self.removing_slot_id = Some(id);
                        } else if let Some(idx) = remove_slot_idx {
                            self.slots.remove(idx);
                            self.removing_slot_id = None;
                            self.save_current_config();
                            if is_running {
                                self.start_routing();
                            }
                        } else if needs_restart {
                            self.save_current_config();
                            if is_running {
                                self.start_routing();
                            }
                        }

                        if self.slots.len() < MAX_SECONDARY_SLOTS {
                            let add_btn = egui::Button::new(
                                egui::RichText::new(format_text(
                                    self.language,
                                    "+ İkincil Çıkış Ekle ({}/{})",
                                    &[
                                        &self.slots.len().to_string(),
                                        &MAX_SECONDARY_SLOTS.to_string(),
                                    ],
                                ))
                                .size(12.5)
                                .color(ui.visuals().text_color()),
                            )
                            .fill(theme_card(self.theme_mode))
                            .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                            .rounding(egui::Rounding::same(8.0))
                            .min_size(egui::vec2(content_width, 34.0));

                            if add_animated_button(ui, add_btn, 8.0).clicked() {
                                self.add_output_slot(ui.ctx());
                            }
                        }
                        }

                        if self.active_tab == AppTab::Profiles {
                        win11_card_at_width(ui, content_width, self.theme_mode, |ui| {
                            ui.label(
                                egui::RichText::new(text(
                                    self.language,
                                    "Hızlı Profiller (Presets)",
                                ))
                                    .size(13.5)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            );

                            ui.horizontal(|ui| {
                                let save_label = text(self.language, "Mevcut Kurulumu Kaydet");
                                let label_width = ui.ctx().fonts(|fonts| {
                                    fonts
                                        .layout_no_wrap(
                                            save_label.to_owned(),
                                            egui::FontId::proportional(12.0),
                                            TEXT_PRIMARY,
                                        )
                                        .size()
                                        .x
                                });
                                let btn_w = (label_width
                                    + ui.spacing().button_padding.x * 2.0)
                                    .clamp(120.0, 170.0);
                                let edit_margin = egui::Margin::symmetric(4.0, 2.0);
                                let edit_w = (ui.available_width()
                                    - btn_w
                                    - ui.spacing().item_spacing.x
                                    - edit_margin.sum().x)
                                    .max(24.0);
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.new_preset_name)
                                        .hint_text(text(
                                            self.language,
                                            "Profil adı (örn. 5 Hoparlör Parti)...",
                                        ))
                                        .char_limit(MAX_PRESET_NAME_CHARS)
                                        .margin(edit_margin)
                                        .desired_width(edit_w),
                                );

                                let save_btn = add_animated_button(
                                    ui,
                                    egui::Button::new(
                                        egui::RichText::new(save_label)
                                        .size(12.0)
                                        .color(ui.visuals().text_color()),
                                    )
                                    .truncate()
                                    .fill(theme_control(if ui.visuals().dark_mode {
                                        AppThemeMode::Dark
                                    } else {
                                        AppThemeMode::Light
                                    }))
                                    .stroke(egui::Stroke::new(
                                        1.0_f32,
                                        theme_border(if ui.visuals().dark_mode {
                                            AppThemeMode::Dark
                                        } else {
                                            AppThemeMode::Light
                                        }),
                                    ))
                                    .rounding(egui::Rounding::same(6.0))
                                    .min_size(egui::vec2(btn_w, 28.0)),
                                    6.0,
                                );
                                if save_btn.clicked() {
                                    let clean: String = self
                                        .new_preset_name
                                        .trim()
                                        .chars()
                                        .take(MAX_PRESET_NAME_CHARS)
                                        .collect();
                                    if !clean.is_empty() {
                                        let p_name = self.primary_device_name().to_string();
                                        let targets: Vec<TargetConfigEntry> = self
                                            .slots
                                            .iter()
                                            .map(|s| s.to_entry(&self.devices))
                                            .collect();

                                        self.presets.retain(|p| p.name != clean);
                                        self.presets.push(AudioPreset {
                                            name: clean,
                                            primary_name: p_name,
                                            targets,
                                            target_app_exe: self.target_app_exe.clone(),
                                            extra_apps: self.extra_apps.clone(),
                                        });
                                        SavedConfig::save_presets(&self.presets);
                                        self.new_preset_name.clear();
                                    }
                                }
                            });

                            ui.label(
                                egui::RichText::new(format_text(
                                    self.language,
                                    "{} / {} karakter",
                                    &[
                                        &self.new_preset_name.chars().count().to_string(),
                                        &MAX_PRESET_NAME_CHARS.to_string(),
                                    ],
                                ))
                                .size(10.5)
                                .color(ui.visuals().weak_text_color()),
                            );

                            if !self.presets.is_empty() {
                                let mut load_idx = None;
                                let mut del_idx = None;
                                ui.add_space(2.0);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                    for (i, preset) in self.presets.iter().enumerate() {
                                        egui::Frame::none()
                                            .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                            .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                                            .rounding(egui::Rounding::same(6.0))
                                            .inner_margin(egui::Margin::symmetric(8.0, 5.0))
                                            .show(ui, |ui| {
                                                ui.set_width(ui.available_width());
                                                ui.horizontal(|ui| {
                                                    let button_width = 82.0;
                                                    let name_width = (ui.available_width()
                                                        - button_width * 2.0
                                                        - ui.spacing().item_spacing.x * 2.0)
                                                        .max(80.0);
                                                    let profile_name = ui.add_sized(
                                                        egui::vec2(name_width, 28.0),
                                                        egui::Label::new(
                                                            egui::RichText::new(&preset.name)
                                                                .size(12.0)
                                                                .color(ui.visuals().text_color()),
                                                        )
                                                        .truncate(),
                                                    );
                                                    let target_count =
                                                        (preset.targets.len() + 1).to_string();
                                                    let source = if preset.target_app_exe.is_empty() {
                                                        text(self.language, "Tüm sesler").to_owned()
                                                    } else {
                                                        friendly_app_name(&preset.target_app_exe)
                                                    };
                                                    profile_name.on_hover_text(format_text(
                                                        self.language,
                                                        "{} · {} çıkış · {}",
                                                        &[&preset.name, &target_count, &source],
                                                    ));

                                                    let apply_btn = egui::Button::new(
                                                        egui::RichText::new(text(
                                                            self.language,
                                                            "Uygula",
                                                        ))
                                                            .size(11.5)
                                                            .color(accent_text_color(
                                                                ui.visuals().selection.bg_fill,
                                                            )),
                                                    )
                                                    .fill(ui.visuals().selection.bg_fill)
                                                    .stroke(egui::Stroke::new(
                                                        1.0_f32,
                                                        theme_border(self.theme_mode),
                                                    ))
                                                    .rounding(egui::Rounding::same(5.0))
                                                    .min_size(egui::vec2(button_width, 28.0));
                                                    if add_animated_button(ui, apply_btn, 5.0)
                                                        .clicked()
                                                    {
                                                        load_idx = Some(i);
                                                    }

                                                    let remove_btn = egui::Button::new(
                                                        egui::RichText::new(text(
                                                            self.language,
                                                            "Kaldır",
                                                        ))
                                                            .size(11.5)
                                                            .color(ui.visuals().weak_text_color()),
                                                    )
                                                    .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                                    .stroke(egui::Stroke::new(
                                                        1.0_f32,
                                                        BORDER_SUBTLE,
                                                    ))
                                                    .rounding(egui::Rounding::same(5.0))
                                                    .min_size(egui::vec2(button_width, 28.0));
                                                    if add_animated_button(ui, remove_btn, 5.0)
                                                        .clicked()
                                                    {
                                                        del_idx = Some(i);
                                                    }
                                                });
                                            });
                                    }
                                });
                                if let Some(i) = load_idx {
                                    let chosen = self.presets[i].clone();
                                    self.apply_preset(&chosen);
                                }
                                if let Some(i) = del_idx {
                                    self.presets.remove(i);
                                    SavedConfig::save_presets(&self.presets);
                                }
                            }
                        });
                        }

                        if self.active_tab == AppTab::Settings {
                        win11_card(ui, self.theme_mode, |ui| {
                            ui.label(
                                egui::RichText::new(text(self.language, "Tema"))
                                    .size(13.5)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            );

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(text(self.language, "Arka plan"))
                                        .size(12.5)
                                        .color(ui.visuals().text_color()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let dark_selected =
                                            self.theme_mode == AppThemeMode::Dark;
                                        let accent = self.accent_color.color_for_mode(self.theme_mode);
                                        let dark_fill = if dark_selected {
                                            accent
                                        } else {
                                            theme_control(self.theme_mode)
                                        };
                                        let light_fill = if !dark_selected {
                                            accent
                                        } else {
                                            theme_control(self.theme_mode)
                                        };
                                        let dark_button = egui::Button::new(
                                            egui::RichText::new(text(self.language, "Koyu"))
                                                .size(12.0)
                                                .color(if dark_selected {
                                                    accent_text_color(accent)
                                                } else {
                                                    ui.visuals().text_color()
                                                }),
                                        )
                                        .fill(dark_fill)
                                        .stroke(egui::Stroke::new(
                                            1.0_f32,
                                            theme_border(self.theme_mode),
                                        ))
                                        .rounding(egui::Rounding::same(5.0))
                                        .min_size(egui::vec2(72.0, 28.0));
                                        if add_animated_button(ui, dark_button, 5.0).clicked()
                                            && !dark_selected
                                        {
                                            self.theme_transition_from = Some(self.theme_mode);
                                            self.theme_transition_started = Some(Instant::now());
                                            self.theme_mode = AppThemeMode::Dark;
                                            configure_win11_theme(
                                                ctx,
                                                self.theme_mode,
                                                self.accent_color,
                                            );
                                            self.save_current_config();
                                        }

                                        let light_button = egui::Button::new(
                                            egui::RichText::new(text(self.language, "Açık"))
                                                .size(12.0)
                                                .color(if !dark_selected {
                                                    accent_text_color(accent)
                                                } else {
                                                    ui.visuals().text_color()
                                                }),
                                        )
                                        .fill(light_fill)
                                        .stroke(egui::Stroke::new(
                                            1.0_f32,
                                            theme_border(self.theme_mode),
                                        ))
                                        .rounding(egui::Rounding::same(5.0))
                                        .min_size(egui::vec2(72.0, 28.0));
                                        if add_animated_button(ui, light_button, 5.0).clicked()
                                            && dark_selected
                                        {
                                            self.theme_transition_from = Some(self.theme_mode);
                                            self.theme_transition_started = Some(Instant::now());
                                            self.theme_mode = AppThemeMode::Light;
                                            configure_win11_theme(
                                                ctx,
                                                self.theme_mode,
                                                self.accent_color,
                                            );
                                            self.save_current_config();
                                        }
                                    },
                                );
                            });

                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(text(self.language, "Vurgu rengi"))
                                        .size(12.5)
                                        .color(ui.visuals().text_color()),
                                );
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    ui.spacing_mut().item_spacing.y = 6.0;
                                            for accent in AccentColor::ALL {
                                                let selected = self.accent_color == accent;
                                                let size = egui::vec2(28.0, 28.0);
                                                let (rect, response) =
                                                    ui.allocate_exact_size(size, egui::Sense::click());
                                                if response.clicked() && !selected {
                                                    self.accent_color = accent;
                                                    configure_win11_theme(
                                                        ctx,
                                                        self.theme_mode,
                                                        self.accent_color,
                                                    );
                                                    self.save_current_config();
                                                }
                                                ui.painter().circle_filled(
                                                    rect.center(),
                                                    12.0,
                                                    accent.color_for_mode(
                                                        if ui.visuals().dark_mode {
                                                            AppThemeMode::Dark
                                                        } else {
                                                            AppThemeMode::Light
                                                        },
                                                    ),
                                                );
                                                ui.painter().circle_stroke(
                                                    rect.center(),
                                                    12.0,
                                                    egui::Stroke::new(
                                                        1.0_f32,
                                                        if accent == AccentColor::Monochrome
                                                            && ui.visuals().dark_mode
                                                        {
                                                            egui::Color32::from_rgb(130, 130, 136)
                                                        } else if accent == AccentColor::Monochrome {
                                                            egui::Color32::from_rgb(155, 155, 160)
                                                        } else {
                                                            accent
                                                                .color_for_mode(
                                                                    if ui.visuals().dark_mode {
                                                                        AppThemeMode::Dark
                                                                    } else {
                                                                        AppThemeMode::Light
                                                                    },
                                                                )
                                                                .gamma_multiply(0.75)
                                                        },
                                                    ),
                                                );
                                                if selected {
                                                    ui.painter().circle_stroke(
                                                        rect.center(),
                                                        13.5,
                                                        egui::Stroke::new(
                                                            2.0_f32,
                                                            ui.visuals().text_color(),
                                                        ),
                                                    );
                                                }
                                                response.on_hover_text(accent.label(self.language));
                                            }
                                });
                            });
                        });

                        win11_card(ui, self.theme_mode, |ui| {
                            ui.label(
                                egui::RichText::new(text(self.language, "Otomasyon ve Sistem"))
                                    .size(13.5)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            );

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(text(self.language, "Uygulama dili"))
                                        .size(12.5)
                                        .color(ui.visuals().text_color()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        egui::ComboBox::from_id_salt("language_combo")
                                            .width(150.0)
                                            .selected_text(self.language.label())
                                            .show_ui(ui, |ui| {
                                                let accent = ui.visuals().selection.bg_fill;
                                                for language in Language::ALL {
                                                    let selected = self.language == language;
                                                    if ui
                                                        .selectable_label(
                                                            selected,
                                                            egui::RichText::new(language.label())
                                                                .size(12.0)
                                                                .color(if selected {
                                                                    accent_text_color(accent)
                                                                } else {
                                                                    ui.visuals().text_color()
                                                                }),
                                                        )
                                                        .clicked()
                                                    {
                                                        self.set_language(language);
                                                    }
                                                }
                                            });
                                    },
                                );
                            });

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(text(self.language, "Windows ses modu"))
                                        .size(12.5)
                                        .color(ui.visuals().text_color()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let selected_text = match self.windows_audio_mode {
                                            WindowsAudioMode::Windows10 => text(self.language, "Windows 10"),
                                            WindowsAudioMode::Windows11 => text(self.language, "Windows 11"),
                                        };
                                        egui::ComboBox::from_id_salt("windows_audio_mode_combo")
                                            .width(150.0)
                                            .selected_text(selected_text)
                                            .show_ui(ui, |ui| {
                                                let accent = ui.visuals().selection.bg_fill;
                                                let win10_selected =
                                                    self.windows_audio_mode == WindowsAudioMode::Windows10;
                                                if ui
                                                    .selectable_label(
                                                        win10_selected,
                                                        egui::RichText::new(text(
                                                            self.language,
                                                            "Windows 10",
                                                        ))
                                                        .size(12.0)
                                                        .color(if win10_selected {
                                                            accent_text_color(accent)
                                                        } else {
                                                            ui.visuals().text_color()
                                                        }),
                                                    )
                                                    .clicked()
                                                    && !win10_selected
                                                {
                                                    self.windows_audio_mode =
                                                        WindowsAudioMode::Windows10;
                                                    self.target_app_exe.clear();
                                                    self.extra_apps.clear();
                                                    self.save_current_config();
                                                }

                                                let win11_selected =
                                                    self.windows_audio_mode == WindowsAudioMode::Windows11;
                                                if ui
                                                    .selectable_label(
                                                        win11_selected,
                                                        egui::RichText::new(text(
                                                            self.language,
                                                            "Windows 11",
                                                        ))
                                                        .size(12.0)
                                                        .color(if win11_selected {
                                                            accent_text_color(accent)
                                                        } else {
                                                            ui.visuals().text_color()
                                                        }),
                                                    )
                                                    .clicked()
                                                    && !win11_selected
                                                {
                                                    self.windows_audio_mode =
                                                        WindowsAudioMode::Windows11;
                                                    self.save_current_config();
                                                }
                                            });
                                    },
                                );
                            });

                            let previous_scale = self.ui_scale_percent;
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(text(self.language, "Arayüz boyutu"))
                                        .size(12.5)
                                        .color(ui.visuals().text_color()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        egui::ComboBox::from_id_salt("ui_scale_combo")
                                            .width(100.0)
                                            .selected_text(format!("{}%", self.ui_scale_percent))
                                            .show_ui(ui, |ui| {
                                                for scale in UI_SCALE_OPTIONS {
                                                    ui.selectable_value(
                                                        &mut self.ui_scale_percent,
                                                        scale,
                                                        format!("{scale}%"),
                                                    );
                                                }
                                            });
                                    },
                                );
                            });
                            if self.ui_scale_percent != previous_scale {
                                ctx.set_zoom_factor(self.ui_scale_percent as f32 / 100.0);
                                self.scale_resize_pending = true;
                                self.save_current_config();
                            }

                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(text(self.language, "Global Kısayol"))
                                        .size(12.5)
                                        .color(ui.visuals().text_color()),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(
                                                self.hotkey_config.label(self.language),
                                            )
                                                .size(12.0)
                                                .strong()
                                                .color(ui.visuals().text_color()),
                                        );
                                    },
                                );
                            });

                            ui.horizontal(|ui| {
                                let assign_label = if self.capturing_hotkey {
                                    "Tuş kombinasyonunu girin..."
                                } else {
                                    "Kısayol Ata"
                                };
                                let assign_btn = egui::Button::new(
                                    egui::RichText::new(text(self.language, assign_label))
                                        .size(11.5)
                                        .color(ui.visuals().text_color()),
                                )
                                .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                                .rounding(egui::Rounding::same(5.0))
                                .min_size(egui::vec2(148.0, 26.0));
                                if add_animated_button(ui, assign_btn, 5.0).clicked() {
                                    self.capturing_hotkey = true;
                                }

                                let clear_btn = egui::Button::new(
                                    egui::RichText::new(text(self.language, "Temizle"))
                                        .size(11.5)
                                        .color(ui.visuals().weak_text_color()),
                                )
                                .fill(theme_control(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light }))
                                .stroke(egui::Stroke::new(1.0_f32, theme_border(if ui.visuals().dark_mode { AppThemeMode::Dark } else { AppThemeMode::Light })))
                                .rounding(egui::Rounding::same(5.0))
                                .min_size(egui::vec2(68.0, 26.0));
                                if add_animated_button(ui, clear_btn, 5.0).clicked() {
                                    self.set_hotkey_config(HotkeyConfig::disabled());
                                }
                            });

                            let hotkey_status = if self.capturing_hotkey {
                                text(
                                    self.language,
                                    "Ctrl/Alt/Shift ile bir tuşa basın; F tuşları tek başına olabilir. Esc: iptal",
                                )
                            } else if self.hotkey_config.is_disabled() {
                                text(self.language, "Global kısayol devre dışı.")
                            } else if self
                                .sys_bridge
                                .events
                                .hotkey_registered
                                .load(Ordering::Acquire)
                            {
                                text(self.language, "Global kısayol etkin.")
                            } else {
                                text(
                                    self.language,
                                    "Kısayol kaydedilemedi; başka bir kombinasyon deneyin.",
                                )
                            };
                            ui.label(
                                egui::RichText::new(hotkey_status)
                                    .size(11.0)
                                    .color(if self.capturing_hotkey
                                        || !self.sys_bridge.events.hotkey_registered.load(
                                            Ordering::Acquire,
                                        )
                                            && !self.hotkey_config.is_disabled()
                                    {
                                        ui.visuals().weak_text_color()
                                    } else {
                                        ui.visuals().weak_text_color()
                                    }),
                            );

                            win11_divider(ui);

                            if win11_toggle_row(
                                ui,
                                &mut self.auto_connect,
                                text(
                                    self.language,
                                    "Cihazlar bağlandığında yönlendirmeyi otomatik başlat",
                                ),
                            ) {
                                self.save_current_config();
                                if self.auto_connect {
                                    self.start_routing();
                                }
                            }

                            if win11_toggle_row(
                                ui,
                                &mut self.start_minimized,
                                text(self.language, "Küçültülmüş olarak başlat"),
                            ) {
                                self.save_current_config();
                            }
                            ui.label(
                                egui::RichText::new(text(
                                    self.language,
                                    "Açılışta sistem tepsisinde gizli başlar.",
                                ))
                                .size(10.5)
                                .color(ui.visuals().weak_text_color()),
                            );

                            ui.label(
                                egui::RichText::new(text(
                                    self.language,
                                    "Kapat tuşuna basıldığında:",
                                ))
                                    .size(12.5)
                                    .color(ui.visuals().text_color()),
                            );
                            ui.horizontal_wrapped(|ui| {
                                if ui
                                    .radio_value(
                                        &mut self.minimize_to_tray,
                                        true,
                                        text(self.language, "Sistem tepsisine küçült"),
                                    )
                                    .changed()
                                {
                                    self.save_current_config();
                                }
                                if ui
                                    .radio_value(
                                        &mut self.minimize_to_tray,
                                        false,
                                        text(self.language, "Programı tamamen kapat"),
                                    )
                                    .changed()
                                {
                                    self.save_current_config();
                                }
                            });

                            if win11_toggle_row(
                                ui,
                                &mut self.start_with_windows,
                                text(self.language, "Windows açılışında otomatik başlat"),
                            ) {
                                set_startup_enabled(self.start_with_windows);
                                self.save_current_config();
                            }
                        });

                        win11_card(ui, self.theme_mode, |ui| {
                            ui.label(
                                egui::RichText::new(text(self.language, "Hakkında"))
                                    .size(13.5)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            );

                            ui.label(
                                egui::RichText::new("Mixed Sounds")
                                    .size(16.0)
                                    .strong()
                                    .color(ui.visuals().text_color()),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Low-latency multi-output and per-app audio router for Windows",
                                )
                                .size(11.5)
                                .color(ui.visuals().weak_text_color()),
                            );

                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}: {}",
                                        text(self.language, "Sürüm"),
                                        env!("CARGO_PKG_VERSION")
                                    ))
                                    .size(12.0)
                                    .color(ui.visuals().text_color()),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}: MUARI01",
                                        text(self.language, "Geliştiren")
                                    ))
                                    .size(12.0)
                                    .color(ui.visuals().text_color()),
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}: MIT",
                                        text(self.language, "Lisans")
                                    ))
                                    .size(12.0)
                                    .color(ui.visuals().text_color()),
                                );
                            });

                            ui.add_space(6.0);
                            ui.horizontal_wrapped(|ui| {
                                let license_btn = egui::Button::new(
                                    egui::RichText::new(text(self.language, "MIT Lisansı"))
                                        .size(11.5)
                                        .color(ui.visuals().text_color()),
                                )
                                .fill(theme_control(self.theme_mode))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    theme_border(self.theme_mode),
                                ))
                                .rounding(egui::Rounding::same(5.0))
                                .min_size(egui::vec2(116.0, 28.0));
                                if add_animated_button(ui, license_btn, 5.0).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(
                                        "https://github.com/MUARI01/Mixed-Sounds/blob/main/LICENSE",
                                    ));
                                }

                                let source_btn = egui::Button::new(
                                    egui::RichText::new(text(self.language, "Kaynak kodu"))
                                        .size(11.5)
                                        .color(ui.visuals().text_color()),
                                )
                                .fill(theme_control(self.theme_mode))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    theme_border(self.theme_mode),
                                ))
                                .rounding(egui::Rounding::same(5.0))
                                .min_size(egui::vec2(118.0, 28.0));
                                if add_animated_button(ui, source_btn, 5.0).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(
                                        "https://github.com/MUARI01/Mixed-Sounds",
                                    ));
                                }

                                let donate_btn = egui::Button::new(
                                    egui::RichText::new(text(
                                        self.language,
                                        "Projeyi destekle",
                                    ))
                                    .size(11.5)
                                    .color(ui.visuals().text_color()),
                                )
                                .fill(theme_control(self.theme_mode))
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    theme_border(self.theme_mode),
                                ))
                                .rounding(egui::Rounding::same(5.0))
                                .min_size(egui::vec2(138.0, 28.0));
                                if add_animated_button(ui, donate_btn, 5.0).clicked() {
                                    ctx.open_url(egui::OpenUrl::new_tab(
                                        "https://github.com/sponsors/MUARI01",
                                    ));
                                }
                            });
                        });
                        }

                                ui.add_space(4.0);
                            });
                    },
                );
                    ui.spacing_mut().scroll = scroll_style;
                });
            });
    }
}

fn localize_app_display(language: Language, display_name: &str) -> String {
    let app_name = friendly_app_name(display_name);
    if display_name.contains("[Ses]") {
        format!("{} [{}]", app_name, text(language, "Ses oturumu"))
    } else {
        app_name
    }
}

fn friendly_app_name(value: &str) -> String {
    let exe_name = value
        .split_once(" — ")
        .map_or(value, |(exe_name, _)| exe_name);
    let exe_name = exe_name.strip_suffix(" [Ses]").unwrap_or(exe_name);
    let exe_name = exe_name.rsplit(['\\', '/']).next().unwrap_or(exe_name);
    let stem = exe_name
        .rsplit_once('.')
        .filter(|(_, extension)| extension.eq_ignore_ascii_case("exe"))
        .map_or(exe_name, |(stem, _)| stem);
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => {
            let mut app_name = String::new();
            app_name.extend(first.to_uppercase());
            app_name.push_str(chars.as_str());
            app_name
        }
        None => stem.to_owned(),
    }
}

fn egui_key_to_virtual_key(key: egui::Key) -> Option<u32> {
    Some(match key {
        egui::Key::A => b'A' as u32,
        egui::Key::B => b'B' as u32,
        egui::Key::C => b'C' as u32,
        egui::Key::D => b'D' as u32,
        egui::Key::E => b'E' as u32,
        egui::Key::F => b'F' as u32,
        egui::Key::G => b'G' as u32,
        egui::Key::H => b'H' as u32,
        egui::Key::I => b'I' as u32,
        egui::Key::J => b'J' as u32,
        egui::Key::K => b'K' as u32,
        egui::Key::L => b'L' as u32,
        egui::Key::M => b'M' as u32,
        egui::Key::N => b'N' as u32,
        egui::Key::O => b'O' as u32,
        egui::Key::P => b'P' as u32,
        egui::Key::Q => b'Q' as u32,
        egui::Key::R => b'R' as u32,
        egui::Key::S => b'S' as u32,
        egui::Key::T => b'T' as u32,
        egui::Key::U => b'U' as u32,
        egui::Key::V => b'V' as u32,
        egui::Key::W => b'W' as u32,
        egui::Key::X => b'X' as u32,
        egui::Key::Y => b'Y' as u32,
        egui::Key::Z => b'Z' as u32,
        egui::Key::Num0 => b'0' as u32,
        egui::Key::Num1 => b'1' as u32,
        egui::Key::Num2 => b'2' as u32,
        egui::Key::Num3 => b'3' as u32,
        egui::Key::Num4 => b'4' as u32,
        egui::Key::Num5 => b'5' as u32,
        egui::Key::Num6 => b'6' as u32,
        egui::Key::Num7 => b'7' as u32,
        egui::Key::Num8 => b'8' as u32,
        egui::Key::Num9 => b'9' as u32,
        egui::Key::F1 => 0x70,
        egui::Key::F2 => 0x71,
        egui::Key::F3 => 0x72,
        egui::Key::F4 => 0x73,
        egui::Key::F5 => 0x74,
        egui::Key::F6 => 0x75,
        egui::Key::F7 => 0x76,
        egui::Key::F8 => 0x77,
        egui::Key::F9 => 0x78,
        egui::Key::F10 => 0x79,
        egui::Key::F11 => 0x7A,
        egui::Key::F12 => 0x7B,
        egui::Key::F13 => 0x7C,
        egui::Key::F14 => 0x7D,
        egui::Key::F15 => 0x7E,
        egui::Key::F16 => 0x7F,
        egui::Key::F17 => 0x80,
        egui::Key::F18 => 0x81,
        egui::Key::F19 => 0x82,
        egui::Key::F20 => 0x83,
        egui::Key::F21 => 0x84,
        egui::Key::F22 => 0x85,
        egui::Key::F23 => 0x86,
        egui::Key::F24 => 0x87,
        egui::Key::Backspace => 0x08,
        egui::Key::Tab => 0x09,
        egui::Key::Enter => 0x0D,
        egui::Key::Escape => 0x1B,
        egui::Key::Space => 0x20,
        egui::Key::PageUp => 0x21,
        egui::Key::PageDown => 0x22,
        egui::Key::End => 0x23,
        egui::Key::Home => 0x24,
        egui::Key::ArrowLeft => 0x25,
        egui::Key::ArrowUp => 0x26,
        egui::Key::ArrowRight => 0x27,
        egui::Key::ArrowDown => 0x28,
        egui::Key::Insert => 0x2D,
        egui::Key::Delete => 0x2E,
        egui::Key::Semicolon | egui::Key::Colon => 0xBA,
        egui::Key::Plus | egui::Key::Equals => 0xBB,
        egui::Key::Comma => 0xBC,
        egui::Key::Minus => 0xBD,
        egui::Key::Period => 0xBE,
        egui::Key::Slash | egui::Key::Questionmark => 0xBF,
        egui::Key::Backtick => 0xC0,
        egui::Key::OpenBracket => 0xDB,
        egui::Key::Backslash | egui::Key::Pipe => 0xDC,
        egui::Key::CloseBracket => 0xDD,
        egui::Key::Quote => 0xDE,
        _ => return None,
    })
}

fn set_native_titlebar_theme(theme_mode: AppThemeMode) {
    let title: Vec<u16> = "Mixed Sounds"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let hwnd: HWND = FindWindowW(std::ptr::null(), title.as_ptr());
        if !hwnd.is_null() {
            let dark_mode: i32 = if theme_mode == AppThemeMode::Dark {
                1
            } else {
                0
            };
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark_mode as *const i32).cast(),
                std::mem::size_of::<i32>() as u32,
            );

            let caption = theme_canvas(theme_mode);
            let text = if theme_mode == AppThemeMode::Dark {
                egui::Color32::from_rgb(245, 245, 247)
            } else {
                egui::Color32::from_rgb(28, 28, 31)
            };
            let caption_color = u32::from(caption.r())
                | (u32::from(caption.g()) << 8)
                | (u32::from(caption.b()) << 16);
            let text_color =
                u32::from(text.r()) | (u32::from(text.g()) << 8) | (u32::from(text.b()) << 16);

            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CAPTION_COLOR as u32,
                (&caption_color as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_TEXT_COLOR as u32,
                (&text_color as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
}

fn configure_win11_theme(ctx: &egui::Context, theme_mode: AppThemeMode, accent: AccentColor) {
    set_native_titlebar_theme(theme_mode);
    let mut fonts = egui::FontDefinitions::default();
    if let Ok(segoe_bytes) = std::fs::read("C:\\Windows\\Fonts\\segoeui.ttf") {
        fonts.font_data.insert(
            "segoe_ui".to_owned(),
            egui::FontData::from_owned(segoe_bytes),
        );
        if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            family.insert(0, "segoe_ui".to_owned());
        }
    }
    ctx.set_fonts(fonts);

    let mut visuals = match theme_mode {
        AppThemeMode::Dark => egui::Visuals::dark(),
        AppThemeMode::Light => egui::Visuals::light(),
    };
    let accent_color = accent.color_for_mode(theme_mode);
    let (canvas, _header, card, control, _hover, _active, border, primary, _secondary) =
        if theme_mode == AppThemeMode::Dark {
            (
                egui::Color32::from_rgb(14, 14, 15),
                egui::Color32::from_rgb(20, 20, 22),
                egui::Color32::from_rgb(25, 25, 27),
                egui::Color32::from_rgb(35, 35, 38),
                egui::Color32::from_rgb(46, 46, 50),
                egui::Color32::from_rgb(58, 58, 63),
                egui::Color32::from_rgb(44, 44, 48),
                egui::Color32::from_rgb(245, 245, 247),
                egui::Color32::from_rgb(168, 168, 175),
            )
        } else {
            (
                egui::Color32::from_rgb(224, 225, 228),
                egui::Color32::from_rgb(236, 237, 239),
                egui::Color32::from_rgb(242, 243, 245),
                egui::Color32::from_rgb(232, 233, 236),
                egui::Color32::from_rgb(232, 232, 235),
                egui::Color32::from_rgb(220, 220, 224),
                egui::Color32::from_rgb(205, 205, 210),
                egui::Color32::from_rgb(28, 28, 31),
                egui::Color32::from_rgb(95, 95, 102),
            )
        };
    visuals.panel_fill = canvas;
    visuals.window_fill = card;
    visuals.extreme_bg_color = if theme_mode == AppThemeMode::Dark {
        egui::Color32::from_rgb(17, 17, 19)
    } else {
        egui::Color32::from_rgb(232, 233, 236)
    };
    visuals.faint_bg_color = control;
    visuals.window_rounding = egui::Rounding::same(10.0);
    visuals.window_stroke = egui::Stroke::new(1.0_f32, theme_border(theme_mode));
    visuals.selection.bg_fill = accent_color;
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, accent_color);
    visuals.slider_trailing_fill = true;

    let round = egui::Rounding::same(6.0);
    let hover_accent = if theme_mode == AppThemeMode::Light {
        accent_color.lerp_to_gamma(card, 0.82)
    } else {
        accent_color.lerp_to_gamma(card, 0.72)
    };
    let active_accent = if theme_mode == AppThemeMode::Light {
        accent_color.lerp_to_gamma(card, 0.55)
    } else {
        accent_color.lerp_to_gamma(card, 0.45)
    };
    visuals.widgets.noninteractive.bg_fill = card;
    visuals.widgets.noninteractive.weak_bg_fill = card;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, border);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, primary);
    visuals.widgets.noninteractive.rounding = round;

    visuals.widgets.inactive.bg_fill = control;
    visuals.widgets.inactive.weak_bg_fill = control;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, border);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, primary);
    visuals.widgets.inactive.rounding = round;

    visuals.widgets.hovered.bg_fill = hover_accent;
    visuals.widgets.hovered.weak_bg_fill = hover_accent;
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent_color);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, primary);
    visuals.widgets.hovered.rounding = round;

    visuals.widgets.active.bg_fill = active_accent;
    visuals.widgets.active.weak_bg_fill = active_accent;
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, accent_color);
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, accent_text_color(accent_color));
    visuals.widgets.active.rounding = round;

    visuals.widgets.open.bg_fill = hover_accent;
    visuals.widgets.open.weak_bg_fill = hover_accent;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, accent_color);
    visuals.widgets.open.fg_stroke = egui::Stroke::new(1.0_f32, primary);
    visuals.widgets.open.rounding = round;

    ctx.set_visuals(visuals);

    ctx.style_mut(|style| {
        style.animation_time = 0.2;
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        style.spacing.combo_height = 240.0;
    });
}

fn centered_content(
    ui: &mut egui::Ui,
    fill_height: bool,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let available_width = ui.available_width();
    let content_width = available_width.min(MAX_CONTENT_WIDTH);
    let side_space = (available_width - content_width) * 0.5;
    let item_spacing_x = ui.spacing().item_spacing.x;

    if fill_height {
        let available_rect = ui.available_rect_before_wrap();
        let content_rect = egui::Rect::from_min_size(
            egui::pos2(available_rect.left() + side_space, available_rect.top()),
            egui::vec2(content_width, available_rect.height()),
        );
        ui.allocate_new_ui(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(egui::Layout::top_down(egui::Align::Min)),
            |ui| {
                ui.spacing_mut().item_spacing.x = item_spacing_x;
                ui.set_min_height(content_rect.height());
                add_contents(ui);
            },
        );
        return;
    }

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(side_space);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.x = item_spacing_x;
            ui.set_width(content_width);
            add_contents(ui);
        });
    });
}

fn win11_card(
    ui: &mut egui::Ui,
    theme_mode: AppThemeMode,
    add_contents: impl FnOnce(&mut egui::Ui),
) -> egui::InnerResponse<()> {
    egui::Frame::none()
        .fill(theme_card(theme_mode))
        .stroke(egui::Stroke::new(1.0_f32, theme_border(theme_mode)))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            add_contents(ui);
        })
}

fn win11_card_at_width(
    ui: &mut egui::Ui,
    card_width: f32,
    theme_mode: AppThemeMode,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let mut frame = egui::Frame::none()
        .fill(theme_card(theme_mode))
        .stroke(egui::Stroke::new(1.0_f32, theme_border(theme_mode)))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(14.0, 12.0))
        .begin(ui);
    frame.content_ui.set_width((card_width - 28.0).max(0.0));
    frame.content_ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
    add_contents(&mut frame.content_ui);
    frame.end(ui);
}

fn add_animated_button(
    ui: &mut egui::Ui,
    button: egui::Button<'_>,
    rounding: f32,
) -> egui::Response {
    let response = ui.add(button);
    let hover_progress = ui
        .ctx()
        .animate_bool_responsive(response.id.with("hover_transition"), response.hovered());
    if hover_progress > 0.0 {
        let accent = ui.visuals().selection.bg_fill;
        let stroke_color = theme_border(if ui.visuals().dark_mode {
            AppThemeMode::Dark
        } else {
            AppThemeMode::Light
        })
        .lerp_to_gamma(accent, hover_progress);
        ui.painter().rect_stroke(
            response.rect,
            egui::Rounding::same(rounding),
            egui::Stroke::new(hover_progress, stroke_color),
        );
    }
    response
}

fn win11_divider(ui: &mut egui::Ui) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, BORDER_SUBTLE);
}

fn win11_pill(ui: &mut egui::Ui, text: &str, highlighted: bool) {
    let accent = ui.visuals().selection.bg_fill;
    let (fill, txt_col, stroke) = if highlighted {
        (accent, accent_text_color(accent), egui::Stroke::NONE)
    } else {
        (
            theme_control(if ui.visuals().dark_mode {
                AppThemeMode::Dark
            } else {
                AppThemeMode::Light
            }),
            ui.visuals().weak_text_color(),
            egui::Stroke::new(
                1.0_f32,
                theme_border(if ui.visuals().dark_mode {
                    AppThemeMode::Dark
                } else {
                    AppThemeMode::Light
                }),
            ),
        )
    };
    egui::Frame::none()
        .fill(fill)
        .stroke(stroke)
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(8.0, 2.0))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).strong().color(txt_col));
        });
}

fn win11_status_badge(ui: &mut egui::Ui, text: &str, active: bool) {
    let accent = ui.visuals().selection.bg_fill;
    let (fill, txt_col, dot_col) = if active {
        (
            theme_control(if ui.visuals().dark_mode {
                AppThemeMode::Dark
            } else {
                AppThemeMode::Light
            }),
            ui.visuals().text_color(),
            accent,
        )
    } else {
        (
            BG_CONTROL,
            ui.visuals().weak_text_color(),
            ui.visuals().weak_text_color(),
        )
    };
    egui::Frame::none()
        .fill(fill)
        .stroke(egui::Stroke::new(
            1.0_f32,
            theme_border(if ui.visuals().dark_mode {
                AppThemeMode::Dark
            } else {
                AppThemeMode::Light
            }),
        ))
        .rounding(egui::Rounding::same(10.0))
        .inner_margin(egui::Margin::symmetric(7.0, 2.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dot_rect, _) =
                    ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 2.8, dot_col);
                ui.label(egui::RichText::new(text).size(11.0).color(txt_col));
            });
        });
}

fn win11_meter(ui: &mut egui::Ui, level: f32, height: f32) {
    let accent = ui.visuals().selection.bg_fill;
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let rounding = egui::Rounding::same(height * 0.5);
    let painter = ui.painter();

    let track = if ui.visuals().dark_mode {
        METER_TRACK
    } else {
        egui::Color32::from_rgb(214, 215, 218)
    };
    painter.rect_filled(rect, rounding, track);

    let clamped = level.clamp(0.0, 1.0);
    if clamped > 0.005 {
        let fill_w = (rect.width() * clamped).max(height);
        let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_w, rect.height()));
        let fill_color = if clamped > 0.85 { accent } else { accent };
        painter.rect_filled(fill_rect, rounding, fill_color);
    }
}

fn win11_segmented_channel(
    ui: &mut egui::Ui,
    current: &mut ChannelMode,
    language: Language,
) -> bool {
    let accent = ui.visuals().selection.bg_fill;
    let mut changed = false;
    let modes = [
        (ChannelMode::Stereo, "Stereo"),
        (ChannelMode::Mono, "Mono"),
        (ChannelMode::LeftOnly, "Sol (L)"),
        (ChannelMode::RightOnly, "Sağ (R)"),
    ];

    egui::Frame::none()
        .fill(theme_control(if ui.visuals().dark_mode {
            AppThemeMode::Dark
        } else {
            AppThemeMode::Light
        }))
        .stroke(egui::Stroke::new(
            1.0_f32,
            theme_border(if ui.visuals().dark_mode {
                AppThemeMode::Dark
            } else {
                AppThemeMode::Light
            }),
        ))
        .rounding(egui::Rounding::same(6.0))
        .inner_margin(egui::Margin::same(2.0))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (mode, short_label) in modes {
                    let selected = *current == mode;
                    let (fill, text_col) = if selected {
                        (accent, accent_text_color(accent))
                    } else {
                        (egui::Color32::TRANSPARENT, ui.visuals().weak_text_color())
                    };
                    let btn = egui::Button::new(
                        egui::RichText::new(text(language, short_label))
                            .size(11.5)
                            .color(text_col),
                    )
                    .fill(fill)
                    .stroke(egui::Stroke::NONE)
                    .rounding(egui::Rounding::same(4.0))
                    .min_size(egui::vec2(0.0, 22.0));

                    if add_animated_button(ui, btn, 4.0)
                        .on_hover_text(text(language, mode.label()))
                        .clicked()
                        && !selected
                    {
                        *current = mode;
                        changed = true;
                    }
                }
            });
        });

    changed
}

fn win11_toggle_row(ui: &mut egui::Ui, value: &mut bool, label: &str) -> bool {
    let accent = ui.visuals().selection.bg_fill;
    let mut changed = false;
    ui.horizontal(|ui| {
        let toggle_w = 36.0;
        let text_w = (ui.available_width() - toggle_w - 10.0).max(120.0);
        ui.allocate_ui_with_layout(
            egui::vec2(text_w, 22.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(label)
                            .size(12.5)
                            .color(ui.visuals().text_color()),
                    )
                    .wrap(),
                );
            },
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let desired_size = egui::vec2(toggle_w, 20.0);
            let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
            if response.clicked() {
                *value = !*value;
                changed = true;
            }

            let how_on = ui.ctx().animate_bool_responsive(response.id, *value);
            let hover_progress = ui
                .ctx()
                .animate_bool_responsive(response.id.with("hover_transition"), response.hovered());
            let painter = ui.painter();
            let radius = rect.height() * 0.5;

            let control = theme_control(if ui.visuals().dark_mode {
                AppThemeMode::Dark
            } else {
                AppThemeMode::Light
            });
            let off_fill = if hover_progress > 0.0 {
                control.lerp_to_gamma(accent.gamma_multiply(0.18), hover_progress)
            } else {
                control
            };
            let on_fill = if hover_progress > 0.0 {
                accent.lerp_to_gamma(accent.gamma_multiply(0.88), hover_progress)
            } else {
                accent
            };
            let track_fill = off_fill.lerp_to_gamma(on_fill, how_on);
            let track_stroke = egui::Stroke::new(
                1.0_f32,
                theme_border(if ui.visuals().dark_mode {
                    AppThemeMode::Dark
                } else {
                    AppThemeMode::Light
                })
                .lerp_to_gamma(accent, (hover_progress + how_on).clamp(0.0, 1.0)),
            );

            painter.rect(rect, radius, track_fill, track_stroke);

            let thumb_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), how_on);
            let thumb_center = egui::pos2(thumb_x, rect.center().y);
            let thumb_radius = 7.0;
            let thumb_color = if how_on > 0.5 {
                accent_text_color(accent)
            } else {
                ui.visuals().text_color()
            };
            painter.circle_filled(thumb_center, thumb_radius, thumb_color);
            painter.circle_stroke(
                thumb_center,
                thumb_radius,
                egui::Stroke::new(
                    1.0_f32,
                    theme_border(if ui.visuals().dark_mode {
                        AppThemeMode::Dark
                    } else {
                        AppThemeMode::Light
                    }),
                ),
            );
        });
    });
    changed
}

fn device_combo(
    ui: &mut egui::Ui,
    id: &str,
    devices: &[(String, Device)],
    selected: &mut usize,
    language: Language,
) -> bool {
    let mut changed = false;
    let current_name = devices
        .get(*selected)
        .map(|(n, _)| n.as_str())
        .unwrap_or(text(language, "Ses cihazı bulunamadı"));
    let combo_width = ui.available_width();

    egui::ComboBox::from_id_salt(id)
        .width(combo_width)
        .wrap_mode(egui::TextWrapMode::Truncate)
        .selected_text(current_name)
        .show_ui(ui, |ui| {
            ui.set_width(combo_width);
            ui.set_max_width(combo_width);
            let accent = ui.visuals().selection.bg_fill;
            for (idx, (name, _)) in devices.iter().enumerate() {
                let is_selected = *selected == idx;
                let device_response = ui.selectable_label(
                    is_selected,
                    egui::RichText::new(name).size(12.0).color(if is_selected {
                        accent_text_color(accent)
                    } else {
                        ui.visuals().text_color()
                    }),
                );
                if device_response.clicked() && !is_selected {
                    *selected = idx;
                    changed = true;
                }
            }
        });
    changed
}
