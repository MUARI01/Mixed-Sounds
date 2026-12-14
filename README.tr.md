<div align="center">

# Mixed Sounds

[Deutsch](README.de.md) | [English](README.md) | [Español](README.es.md) | [Français](README.fr.md) | **Türkçe** | [Русский](README.ru.md)

**Windows için düşük gecikmeli çoklu ses çıkışı ve uygulama bazlı ses yönlendirme aracı.**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%7C%2011-0078D4?style=flat-square&logo=windows)](https://github.com/MUARI01/Mixed-Sounds)
[![Built With](https://img.shields.io/badge/Built%20with-Rust-000000?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/Lisans-MIT-white?style=flat-square)](LICENSE)
[![Sponsor](https://img.shields.io/badge/Destek%20Ol-GitHub%20Sponsors-ea4aaa?style=flat-square&logo=githubsponsors)](https://github.com/sponsors/MUARI01)

Sistem sesini veya seçtiğiniz uygulamaları aynı anda **8 adede kadar ikincil ses çıkış cihazına** yönlendirin — her cihaz için bağımsız ses seviyesi, gecikme telafisi ve kanal kontrolüyle.

</div>

---

## Arayüz Önizlemesi (Koyu & Açık Tema)

<div align="center">

| Yönlendirme (Routing) | Profiller (Profiles) | Ayarlar (Settings) |
| :---: | :---: | :---: |
| <img src="assets/preview-routing.png" alt="Yönlendirme Sekmesi - Koyu ve Açık Tema" width="270"/> | <img src="assets/preview-profiles.png" alt="Profiller Sekmesi - Koyu ve Açık Tema" width="270"/> | <img src="assets/preview-settings.png" alt="Ayarlar Sekmesi - Koyu ve Açık Tema" width="270"/> |

</div>

---

## Özellikler

### Ses Yönlendirme ve İşleme
- **1'e N Çoklu Çıkış Yönlendirme:** Sesi birincil çıkış cihazınızla birlikte aynı anda **8 adede kadar ikincil cihaza** (kablolu kulaklık, Bluetooth hoparlör, HDMI monitör, USB dongle vb.) aktarın.
- **Uygulama Bazlı ve Çoklu Uygulama Miksleme (Windows 11):** Tüm sistem sesini yakalayın veya belirli bir ana uygulamayı seçip üzerine ek uygulamaların sesini karıştırın.
- **Çift Windows Ses Modu:** Ayarlar sekmesinden doğrudan **Windows 11** (Process Loopback) ve **Windows 10** (System Loopback) modları arasında geçiş yapın.
- **Cihaz Başına Bağımsız Kontroller:** Her ikincil çıkış için ses seviyesini (`%0–%150`), sessize alma durumunu, cihaz gecikme telafisini (`0–500 ms`) ve kanal modunu (`Stereo`, `Mono`, `Sol (L)`, `Sağ (R)`) ayrı ayrı ayarlayın.
- **Dahili Gecikme Senkronizasyon Testi:** Kablolu ve kablosuz cihazlar arasındaki ses gecikmesini kolayca eşitlemek için kısa bir test tonu (`Test Delay`) çalın.

### Kişiselleştirme ve Kullanım Kolaylığı
- **Koyu & Açık Tema + 11 Vurgu Rengi:** Geçiş yapılabilir koyu/açık tema ve 11 farklı vurgu rengiyle sade arayüz.
- **Hızlı Profiller:** Çoklu cihaz kurulumlarınızı kaydedin, tek tıkla uygulayın ve yönetin.
- **Çoklu Dil ve Arayüz Ölçekleme:** **Deutsch**, **English**, **Español**, **Français**, **Türkçe** ve **Русский** dil seçenekleri ile anlık arayüz boyutu (`Interface size`) ayarı.
- **Sistem Tepsisi ve Global Kısayollar:** Özel klavye kısayolu atama, kapatıldığında sistem tepsisine küçültme, simge durumunda başlatma ve Windows ile otomatik başlatma.
- **Taşınabilir ve Güvenli Depolama:** Tek örnek (single-instance) koruması ve uygulama yanındaki `_Data` klasöründe şifrelenmiş yerel ayar dosyası.

---

## Sistem Gereksinimleri

- **İşletim Sistemi:** Windows 11 (Uygulama bazlı ve çoklu uygulama yakalama için Derleme `20348` veya üzeri önerilir) ya da Windows 10 (sistem geneli ses yakalama modu).
- **Ses Donanımı:** En az 2 aktif ses çıkış cihazı.

---

## Kurulum ve Kullanım

1. [**Releases**](https://github.com/MUARI01/Mixed-Sounds/releases) sayfasından en güncel `Mixed-Sounds.zip` dosyasını indirin.
2. `Mixed-Sounds.exe` dosyasını doğrudan çalıştırın — kurulum gerektirmez. *(İlk açılışta Windows SmartScreen uyarısı çıkarsa **Ek bilgi → Yine de çalıştır** seçeneğine tıklayın.)*
3. **Ana ses cihazını** ve ses **Kaynağını** (*Tüm sistem sesi* veya belirli bir uygulama) seçin.
4. Bir veya daha fazla **İkincil çıkış** ekleyin; her cihazın ses seviyesini, gecikmesini (`ms`) ve kanal modunu ayarlayın.
5. **Çoklu ses çıkışını başlat** butonuna basın (veya atadığınız global kısayolu kullanın).

---

## Kaynak Koddan Derleme

[Rust araç zinciri](https://rustup.rs/) kurulu bir Windows ortamı gerekir:

```powershell
git clone [https://github.com/MUARI01/Mixed-Sounds.git](https://github.com/MUARI01/Mixed-Sounds.git)
cd Mixed-Sounds
cargo build --release
```

Derlenen çalıştırılabilir dosya şu konumda oluşturulur:

```text
target\release\Mixed-Sounds.exe
```

---

## Destek ve Lisans

**Mixed Sounds** işinize yaradıysa depoya yıldız verebilir veya [**GitHub Sponsors**](https://github.com/sponsors/MUARI01) üzerinden geliştirmeye destek olabilirsiniz.

**MIT Lisansı** ile dağıtılmaktadır. Ayrıntılar için [`LICENSE`](LICENSE) dosyasına bakın.