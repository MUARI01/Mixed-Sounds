<div align="center">

# Mixed Sounds

[Deutsch](README.de.md) | [English](README.md) | [Español](README.es.md) | **Français** | [Türkçe](README.tr.md) | [Русский](README.ru.md)

**Routeur audio multi-sortie et par application à faible latence pour Windows.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows)](https://github.com/MUARI01/Mixed-Sounds)
[![Built With](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/Licence-MIT-white?style=flat-square)](LICENSE)
[![Sponsor](https://img.shields.io/badge/Soutenir-GitHub%20Sponsors-ea4aaa?style=flat-square&logo=githubsponsors)](https://github.com/sponsors/MUARI01)

Redirigez l'audio système ou des applications spécifiques simultanément vers jusqu'à **8 périphériques de sortie secondaires** — avec contrôle indépendant du volume, de la latence et des canaux pour chaque sortie.

</div>

---

## Aperçu de l'interface (Thèmes Sombre et Clair)

<div align="center">

| Routage (Routing) | Profils (Profiles) | Paramètres (Settings) |
| :---: | :---: | :---: |
| <img src="assets/preview-routing.png" alt="Onglet Routing - Thèmes Sombre et Clair" width="270"/> | <img src="assets/preview-profiles.png" alt="Onglet Profiles - Thèmes Sombre et Clair" width="270"/> | <img src="assets/preview-settings.png" alt="Onglet Settings - Thèmes Sombre et Clair" width="270"/> |

</div>

---

## Fonctionnalités

### Routage audio et DSP
- **Routage multi-sortie 1 vers N :** Diffusez l'audio simultanément vers votre périphérique principal et jusqu'à **8 périphériques de sortie secondaires** (casque filaire, enceinte Bluetooth, moniteur HDMI, dongle USB, etc.).
- **Mixage par application et multi-application (Windows 11) :** Capturez l'ensemble de l'audio système ou isolez une application principale et mixez-la avec des sources d'applications supplémentaires.
- **Double mode audio Windows :** Basculez directement depuis les Paramètres entre les modes **Windows 11** (Process Loopback) et **Windows 10** (System Loopback).
- **Contrôles indépendants par sortie :** Réglez individuellement le volume (`0 %–150 %`), le mode muet, la compensation de latence (`0–500 ms`) et le routage des canaux (`Stéréo`, `Mono`, `Gauche (L)`, `Droite (R)`) pour chaque sortie.
- **Test intégré de synchronisation :** Jouez une courte tonalité de test (`Test Delay`) pour synchroniser facilement les écarts de latence entre périphériques filaires et sans fil.

### Personnalisation et flux de travail
- **Thèmes Sombre et Clair + 11 couleurs d'accentuation :** Interface monochrome moderne avec modes clair/sombre et 11 couleurs d'accentuation personnalisables.
- **Profils rapides :** Enregistrez, appliquez et gérez vos configurations multi-périphériques complètes en un seul clic.
- **Multilingue et mise à l'échelle :** Prise en charge complète des interfaces **Deutsch**, **English**, **Español**, **Français**, **Türkçe** et **Русский** avec taille d'interface réglable (`Interface size`).
- **Barre d'état système et raccourcis globaux :** Raccourcis clavier globaux personnalisés, réduction dans la zone de notification à la fermeture, démarrage réduit et lancement automatique avec Windows.
- **Portable et sécurisé :** Protection d'instance unique et fichier de configuration local chiffré dans le dossier `_Data` à côté de l'exécutable.

---

## Configuration requise

- **Système d'exploitation :** Windows 11 (Build `20348` ou ultérieur recommandé pour la capture par application et multi-application) ou Windows 10 (mode de capture globale du système).
- **Matériel audio :** Au moins 2 périphériques de lecture audio actifs.

---

## Installation et utilisation

1. Téléchargez la dernière version de `Mixed-Sounds.zip` depuis la page [**Releases**](https://github.com/MUARI01/Mixed-Sounds/releases).
2. Lancez `Mixed-Sounds.exe` directement — aucune installation requise. *(Si Windows SmartScreen s'affiche au premier lancement, cliquez sur **Informations complémentaires → Exécuter quand même**.)*
3. Sélectionnez votre **Périphérique audio principal** et la **Source** audio (*Tout l'audio système* ou une application spécifique).
4. Ajoutez une ou plusieurs **Sorties secondaires** et ajustez le volume, le délai (`ms`) et le mode de canal de chaque périphérique.
5. Cliquez sur **Démarrer l'audio multi-sortie** (ou utilisez votre raccourci global à tout moment).

---

## Compiler depuis les sources

Nécessite un environnement Windows avec la [chaîne d'outils Rust](https://rustup.rs/) installée :

```powershell
git clone [https://github.com/MUARI01/Mixed-Sounds.git](https://github.com/MUARI01/Mixed-Sounds.git)
cd Mixed-Sounds
cargo build --release
```

Le binaire compilé sera généré à l'emplacement suivant :

```text
target\release\Mixed-Sounds.exe
```

---

## Soutien et Licence

Si **Mixed Sounds** améliore votre installation audio, n'hésitez pas à ajouter une étoile au dépôt ou à soutenir le développement via [**GitHub Sponsors**](https://github.com/sponsors/MUARI01).

Distribué sous **Licence MIT**. Voir [`LICENSE`](LICENSE) pour plus d'informations.