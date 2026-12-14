<div align="center">

# Mixed Sounds

[Deutsch](README.de.md) | **English** | [Español](README.es.md) | [Français](README.fr.md) | [Türkçe](README.tr.md) | [Русский](README.ru.md)

**Low-latency multi-output and per-app audio router for Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows)](https://github.com/MUARI01/Mixed-Sounds)
[![Built With](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-white?style=flat-square)](LICENSE)
[![Sponsor](https://img.shields.io/badge/Sponsor-GitHub%20Sponsors-ea4aaa?style=flat-square&logo=githubsponsors)](https://github.com/sponsors/MUARI01)

Route system-wide audio or mix multiple specific applications simultaneously across up to **8 secondary output devices** — with independent volume, latency compensation, and channel control for every output.

</div>

---

## Interface Preview (Dark & Light Themes)

<div align="center">

| Routing | Profiles | Settings |
| :---: | :---: | :---: |
| <img src="assets/preview-routing.png" alt="Routing Tab - Dark and Light Theme" width="270"/> | <img src="assets/preview-profiles.png" alt="Profiles Tab - Dark and Light Theme" width="270"/> | <img src="assets/preview-settings.png" alt="Settings Tab - Dark and Light Theme" width="270"/> |

</div>

---

## Features

### Audio Routing & DSP
- **1-to-N Multi-Output Routing:** Stream audio simultaneously to your primary device and up to **8 secondary output devices** (wired headphones, Bluetooth speakers, HDMI monitors, USB dongles, etc.).
- **Per-App & Multi-App Source Mixing (Windows 11):** Capture system-wide audio or isolate a primary application and mix additional application sources together.
- **Dual Windows Audio Modes:** Switch between **Windows 11** (Process Loopback) and **Windows 10** (System Loopback) modes directly from Settings.
- **Independent Per-Output Controls:** Adjust volume (`0%–150%`), mute state, device delay compensation (`0–500 ms`), and channel routing (`Stereo`, `Mono`, `Left (L)`, `Right (R)`) individually for each output.
- **Built-in Delay Sync Test:** Play a short test tone (`Test Delay`) to easily synchronize latency differences between wired and wireless speakers.

### Personalization & Workflow
- **Dark & Light Themes + 11 Accent Colors:** Modern monochrome interface with switchable dark/light modes and 11 customizable accent colors.
- **Quick Profiles:** Save, apply, and manage complete multi-device routing presets with one click.
- **Multi-Language & UI Scaling:** Full support for **Deutsch**, **English**, **Español**, **Français**, **Türkçe**, and **Русский** interfaces with adjustable UI scaling (`Interface size`).
- **System Tray & Global Hotkeys:** Configure custom global keyboard shortcuts, minimize to system tray on close, start minimized, and launch automatically with Windows.
- **Portable & Secure Storage:** Single-instance protection and encrypted local configuration stored in the `_Data` folder next to the executable.

---

## System Requirements

- **OS:** Windows 11 (Build `20348` or newer recommended for per-app and multi-app loopback) or Windows 10 (system-wide loopback mode).
- **Audio Hardware:** At least 2 active audio playback endpoints.

---

## Installation & Usage

1. Download the latest `Mixed-Sounds.zip` from the [**Releases**](https://github.com/MUARI01/Mixed-Sounds/releases) page.
2. Run `Mixed-Sounds.exe` directly — no installation required. *(If Windows SmartScreen appears on first launch, click **More info → Run anyway**.)*
3. Select your **Main audio device** and audio **Source** (*All system audio* or a specific app).
4. Add one or more **Secondary outputs** and fine-tune each device's volume, delay (`ms`), and channel mode.
5. Click **Start multi-output audio** (or trigger it anytime using your global shortcut).

---

## Building from Source

Requires a Windows environment with the [Rust toolchain](https://rustup.rs/) installed:

```powershell
git clone [https://github.com/MUARI01/Mixed-Sounds.git](https://github.com/MUARI01/Mixed-Sounds.git)
cd Mixed-Sounds
cargo build --release
```

The compiled binary will be created at:

```text
target\release\Mixed-Sounds.exe
```

---

## Support & License

If **Mixed Sounds** helps your audio setup, consider starring the repository or supporting development via [**GitHub Sponsors**](https://github.com/sponsors/MUARI01).

Distributed under the **MIT License**. See [`LICENSE`](LICENSE) for more information.