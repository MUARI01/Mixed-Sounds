<div align="center">

# Mixed Sounds

[Deutsch](README.de.md) | [English](README.md) | **Español** | [Français](README.fr.md) | [Türkçe](README.tr.md) | [Русский](README.ru.md)

**Enrutador de audio multisalida y por aplicación de baja latencia para Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows)](https://github.com/MUARI01/Mixed-Sounds)
[![Built With](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/Licencia-MIT-white?style=flat-square)](LICENSE)
[![Sponsor](https://img.shields.io/badge/Apoyar-GitHub%20Sponsors-ea4aaa?style=flat-square&logo=githubsponsors)](https://github.com/sponsors/MUARI01)

Enruta el audio del sistema o aplicaciones específicas simultáneamente a hasta **8 dispositivos de salida secundarios**, con control independiente de volumen, compensación de latencia y canal para cada salida.

</div>

---

## Vista previa de la interfaz (Temas Oscuro y Claro)

<div align="center">

| Enrutamiento (Routing) | Perfiles (Profiles) | Ajustes (Settings) |
| :---: | :---: | :---: |
| <img src="assets/preview-routing.png" alt="Pestaña Routing - Temas Oscuro y Claro" width="270"/> | <img src="assets/preview-profiles.png" alt="Pestaña Profiles - Temas Oscuro y Claro" width="270"/> | <img src="assets/preview-settings.png" alt="Pestaña Settings - Temas Oscuro y Claro" width="270"/> |

</div>

---

## Características

### Enrutamiento de audio y DSP
- **Enrutamiento multisalida 1 a N:** Transmite audio simultáneamente a tu dispositivo principal y hasta **8 dispositivos de salida secundarios** (auriculares con cable, altavoces Bluetooth, monitores HDMI, adaptadores USB, etc.).
- **Mezcla por aplicación y multiaplicación (Windows 11):** Captura todo el audio del sistema o aísla una aplicación principal y mézclala con fuentes de aplicaciones adicionales.
- **Modos duales de audio de Windows:** Cambia directamente desde Ajustes entre los modos **Windows 11** (Process Loopback) y **Windows 10** (System Loopback).
- **Controles independientes por salida:** Ajusta el volumen (`0%–150%`), silencio, compensación de retardo (`0–500 ms`) y modo de canal (`Estéreo`, `Mono`, `Izquierda (L)`, `Derecha (R)`) de forma individual para cada salida.
- **Prueba integrada de sincronización de retardo:** Reproduce un breve tono de prueba (`Test Delay`) para sincronizar fácilmente las diferencias de latencia entre dispositivos con cable e inalámbricos.

### Personalización y flujo de trabajo
- **Temas Oscuro y Claro + 11 colores de acento:** Interfaz monocromática moderna con modos claro/oscuro intercambiables y 11 colores de acento personalizables.
- **Perfiles rápidos:** Guarda, aplica y gestiona configuraciones completas de múltiples dispositivos con un solo clic.
- **Multilenguaje y escala de interfaz:** Soporte completo para **Deutsch**, **English**, **Español**, **Français**, **Türkçe** y **Русский**, además de ajuste de escala (`Interface size`).
- **Bandeja del sistema y atajos globales:** Configura atajos de teclado globales, minimiza a la bandeja del sistema al cerrar, inicia minimizado y ejecútalo automáticamente con Windows.
- **Almacenamiento portátil y seguro:** Protección de instancia única y archivo de configuración local cifrado en la carpeta `_Data` junto al ejecutable.

---

## Requisitos del sistema

- **Sistema operativo:** Windows 11 (se recomienda compilación `20348` o superior para captura por aplicación y multiaplicación) o Windows 10 (modo de captura global del sistema).
- **Hardware de audio:** Al menos 2 dispositivos de reproducción de audio activos.

---

## Instalación y uso

1. Descarga la última versión de `Mixed-Sounds.zip` desde la página de [**Releases**](https://github.com/MUARI01/Mixed-Sounds/releases).
2. Ejecuta `Mixed-Sounds.exe` directamente — no requiere instalación. *(Si aparece Windows SmartScreen en el primer inicio, haz clic en **Más información → Ejecutar de todas formas**.)*
3. Selecciona tu **Dispositivo de audio principal** y la **Fuente** de audio (*Todo el audio del sistema* o una aplicación específica).
4. Añade una o más **Salidas secundarias** y ajusta el volumen, el retardo (`ms`) y el modo de canal de cada dispositivo.
5. Haz clic en **Iniciar audio multisalida** (o usa tu atajo global en cualquier momento).

---

## Compilar desde el código fuente

Requiere un entorno Windows con la [cadena de herramientas de Rust](https://rustup.rs/) instalada:

```powershell
git clone [https://github.com/MUARI01/Mixed-Sounds.git](https://github.com/MUARI01/Mixed-Sounds.git)
cd Mixed-Sounds
cargo build --release
```

El ejecutable compilado se generará en:

```text
target\release\Mixed-Sounds.exe
```

---

## Soporte y Licencia

Si **Mixed Sounds** mejora tu configuración de audio, considera dar una estrella al repositorio o apoyar el desarrollo en [**GitHub Sponsors**](https://github.com/sponsors/MUARI01).

Distribuido bajo la **Licencia MIT**. Consulta [`LICENSE`](LICENSE) para más información.