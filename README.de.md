<div align="center">

# Mixed Sounds

**Deutsch** | [English](README.md) | [Español](README.es.md) | [Français](README.fr.md) | [Türkçe](README.tr.md) | [Русский](README.ru.md)

**Latenzarmer Multi-Output- und App-basierter Audio-Router für Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows)](https://github.com/MUARI01/Mixed-Sounds)
[![Built With](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/Lizenz-MIT-white?style=flat-square)](LICENSE)
[![Sponsor](https://img.shields.io/badge/Unterstützen-GitHub%20Sponsors-ea4aaa?style=flat-square&logo=githubsponsors)](https://github.com/sponsors/MUARI01)

Leiten Sie System-Audio oder ausgewählte Anwendungen gleichzeitig an bis zu **8 sekundäre Ausgabegeräte** weiter — mit unabhängiger Lautstärke-, Latenz- und Kanalsteuerung für jedes Gerät.

</div>

---

## Oberflächenvorschau (Dunkles & Helles Design)

<div align="center">

| Routing | Profile (Profiles) | Einstellungen (Settings) |
| :---: | :---: | :---: |
| <img src="assets/preview-routing.png" alt="Routing-Tab - Dunkles und Helles Design" width="270"/> | <img src="assets/preview-profiles.png" alt="Profile-Tab - Dunkles und Helles Design" width="270"/> | <img src="assets/preview-settings.png" alt="Einstellungen-Tab - Dunkles und Helles Design" width="270"/> |

</div>

---

## Funktionen

### Audio-Routing & DSP
- **1-zu-N Multi-Output-Routing:** Übertragen Sie Audio gleichzeitig an Ihr Hauptgerät und bis zu **8 sekundäre Ausgabegeräte** (kabelgebundene Kopfhörer, Bluetooth-Lautsprecher, HDMI-Monitore, USB-Dongles usw.).
- **App-basiertes & Multi-App-Mixing (Windows 11):** Erfassen Sie das gesamte System-Audio oder isolieren Sie eine Hauptanwendung und mischen Sie zusätzliche Anwendungen hinzu.
- **Duale Windows-Audiomodi:** Wechseln Sie direkt in den Einstellungen zwischen **Windows 11** (Process Loopback) und **Windows 10** (System Loopback).
- **Unabhängige Steuerung pro Ausgang:** Passen Sie Lautstärke (`0 %–150 %`), Stummschaltung, Geräteverzögerung (`0–500 ms`) und Kanalmodus (`Stereo`, `Mono`, `Links (L)`, `Rechts (R)`) für jeden Ausgang einzeln an.
- **Integrierter Verzögerungstest:** Spielen Sie einen kurzen Testton (`Test Delay`) ab, um Latenzunterschiede zwischen kabelgebundenen und kabellosen Geräten einfach auszugleichen.

### Personalisierung & Workflow
- **Dunkles & Helles Design + 11 Akzentfarben:** Moderne monochrome Oberfläche mit umschaltbarem Dark/Light-Modus und 11 anpassbaren Akzentfarben.
- **Schnellprofile:** Speichern, aktivieren und verwalten Sie komplette Multi-Device-Setups mit einem Klick.
- **Mehrsprachigkeit & UI-Skalierung:** Unterstützung für **Deutsch**, **English**, **Español**, **Français**, **Türkçe** und **Русский** sowie anpassbare Oberflächengröße (`Interface size`).
- **System-Tray & Globale Tastenkombinationen:** Benutzerdefinierte globale Hotkeys, Minimieren in den Infobereich beim Schließen, minimierter Start und Autostart mit Windows.
- **Portabel & Sicher:** Single-Instance-Schutz und verschlüsselte lokale Konfigurationsdatei im Ordner `_Data` neben der ausführbaren Datei.

---

## Systemanforderungen

- **Betriebssystem:** Windows 11 (Build `20348` oder neuer empfohlen für App-basiertes und Multi-App-Loopback) oder Windows 10 (systemweiter Loopback-Modus).
- **Audio-Hardware:** Mindestens 2 aktive Audiowiedergabegeräte.

---

## Installation & Verwendung

1. Laden Sie die neueste `Mixed-Sounds.zip` von der [**Releases**](https://github.com/MUARI01/Mixed-Sounds/releases)-Seite herunter.
2. Starten Sie `Mixed-Sounds.exe` direkt — keine Installation erforderlich. *(Falls beim ersten Start Windows SmartScreen erscheint, klicken Sie auf **Weitere Informationen → Trotzdem ausführen**.)*
3. Wählen Sie Ihr **Hauptaudiogerät** und die **Audioquelle** (*Gesamtes System-Audio* oder eine bestimmte Anwendung).
4. Fügen Sie einen oder mehrere **Sekundäre Ausgänge** hinzu und passen Sie Lautstärke, Verzögerung (`ms`) und Kanalmodus an.
5. Klicken Sie auf **Multi-Output-Audio starten** (oder nutzen Sie Ihren globalen Hotkey).

---

## Aus dem Quellcode kompilieren

Erfordert eine Windows-Umgebung mit installierter [Rust-Toolchain](https://rustup.rs/):

```powershell
git clone [https://github.com/MUARI01/Mixed-Sounds.git](https://github.com/MUARI01/Mixed-Sounds.git)
cd Mixed-Sounds
cargo build --release
```

Die kompilierte Datei wird erstellt unter:

```text
target\release\Mixed-Sounds.exe
```

---

## Unterstützung & Lizenz

Wenn **Mixed Sounds** Ihr Audio-Setup verbessert, geben Sie dem Repository gerne einen Stern oder unterstützen Sie die Entwicklung über [**GitHub Sponsors**](https://github.com/sponsors/MUARI01).

Veröffentlicht unter der **MIT-Lizenz**. Weitere Informationen finden Sie in der Datei [`LICENSE`](LICENSE).