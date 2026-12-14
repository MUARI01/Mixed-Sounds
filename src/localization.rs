#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Language {
    Turkish = 0,
    English = 1,
    German = 2,
    French = 3,
    Russian = 4,
    Spanish = 5,
}

impl Language {
    pub const ALL: [Self; 6] = [
        Self::German,
        Self::English,
        Self::Spanish,
        Self::French,
        Self::Russian,
        Self::Turkish,
    ];

    pub fn from_code(code: &str) -> Self {
        match code {
            "tr" => Self::Turkish,
            "en" => Self::English,
            "de" => Self::German,
            "fr" => Self::French,
            "ru" => Self::Russian,
            "es" => Self::Spanish,
            _ => Self::English,
        }
    }

    pub fn from_u8(value: u8) -> Self {
        match value {
            0 => Self::Turkish,
            1 => Self::English,
            2 => Self::German,
            3 => Self::French,
            4 => Self::Russian,
            5 => Self::Spanish,
            _ => Self::English,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Turkish => "tr",
            Self::English => "en",
            Self::German => "de",
            Self::French => "fr",
            Self::Russian => "ru",
            Self::Spanish => "es",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Turkish => "Türkçe",
            Self::English => "English",
            Self::German => "Deutsch",
            Self::French => "Français",
            Self::Russian => "Русский",
            Self::Spanish => "Español",
        }
    }
}

pub fn text<'a>(language: Language, source: &'a str) -> &'a str {
    use Language::*;

    match (language, source) {
        (Turkish, _) => source,
        (English, "Tüm Sesler (Sistem Geneli)") => "All system audio",
        (German, "Tüm Sesler (Sistem Geneli)") => "Gesamter Systemton",
        (French, "Tüm Sesler (Sistem Geneli)") => "Tout le son du système",
        (Russian, "Tüm Sesler (Sistem Geneli)") => "Весь системный звук",
        (Spanish, "Tüm Sesler (Sistem Geneli)") => "Todo el sonido del sistema",
        (English, "Hazır") => "Ready",
        (German, "Hazır") => "Bereit",
        (French, "Hazır") => "Prêt",
        (Russian, "Hazır") => "Готово",
        (Spanish, "Hazır") => "Listo",
        (English, "{} ses cihazı algılandı") => "{} audio device(s) detected",
        (German, "{} ses cihazı algılandı") => "{} Audiogerät(e) erkannt",
        (French, "{} ses cihazı algılandı") => "{} périphérique(s) audio détecté(s)",
        (Russian, "{} ses cihazı algılandı") => "Обнаружено аудиоустройств: {}",
        (Spanish, "{} ses cihazı algılandı") => "Se detectaron {} dispositivo(s) de audio",
        (English, "Hata: Bağlı ses çıkış cihazı bulunamadı") => "Error: No audio output devices found",
        (German, "Hata: Bağlı ses çıkış cihazı bulunamadı") => "Fehler: Keine Audioausgabegeräte gefunden",
        (French, "Hata: Bağlı ses çıkış cihazı bulunamadı") => "Erreur : aucun périphérique de sortie audio trouvé",
        (Russian, "Hata: Bağlı ses çıkış cihazı bulunamadı") => "Ошибка: аудиоустройства вывода не найдены",
        (Spanish, "Hata: Bağlı ses çıkış cihazı bulunamadı") => "Error: No se encontraron dispositivos de salida de audio",
        (English, "Hata: Ana cihaz bulunamadı") => "Error: Main device not found",
        (German, "Hata: Ana cihaz bulunamadı") => "Fehler: Hauptgerät nicht gefunden",
        (French, "Hata: Ana cihaz bulunamadı") => "Erreur : périphérique principal introuvable",
        (Russian, "Hata: Ana cihaz bulunamadı") => "Ошибка: основное устройство не найдено",
        (Spanish, "Hata: Ana cihaz bulunamadı") => "Error: No se encontró el dispositivo principal",
        (English, "Hata: Ana cihazdan farklı en az 1 aktif ikincil çıkış seçin") => {
            "Error: Select at least one active secondary output different from the main device"
        }
        (German, "Hata: Ana cihazdan farklı en az 1 aktif ikincil çıkış seçin") => {
            "Fehler: Wählen Sie mindestens einen aktiven Sekundärausgang aus, der nicht dem Hauptgerät entspricht"
        }
        (French, "Hata: Ana cihazdan farklı en az 1 aktif ikincil çıkış seçin") => {
            "Erreur : sélectionnez au moins une sortie secondaire active différente du périphérique principal"
        }
        (Russian, "Hata: Ana cihazdan farklı en az 1 aktif ikincil çıkış seçin") => {
            "Ошибка: выберите хотя бы один активный дополнительный выход, отличный от основного устройства"
        }
        (Spanish, "Hata: Ana cihazdan farklı en az 1 aktif ikincil çıkış seçin") => {
            "Error: Selecciona al menos una salida secundaria activa distinta del dispositivo principal"
        }
        (English, "Tüm sesler") => "All audio",
        (German, "Tüm sesler") => "Gesamter Ton",
        (French, "Tüm sesler") => "Tout le son",
        (Russian, "Tüm sesler") => "Весь звук",
        (Spanish, "Tüm sesler") => "Todo el audio",
        (English, "Ses oturumu") => "Audio",
        (German, "Ses oturumu") => "Audio",
        (French, "Ses oturumu") => "Audio",
        (Russian, "Ses oturumu") => "Аудио",
        (Spanish, "Ses oturumu") => "Audio",
        (English, "Hata: '{}' uygulaması şu an açık değil") => {
            "Error: The '{}' application is not currently running"
        }
        (German, "Hata: '{}' uygulaması şu an açık değil") => {
            "Fehler: Die Anwendung '{}' läuft derzeit nicht"
        }
        (French, "Hata: '{}' uygulaması şu an açık değil") => {
            "Erreur : l’application '{}' n’est pas en cours d’exécution"
        }
        (Russian, "Hata: '{}' uygulaması şu an açık değil") => {
            "Ошибка: приложение '{}' сейчас не запущено"
        }
        (Spanish, "Hata: '{}' uygulaması şu an açık değil") => {
            "Error: La aplicación '{}' no está abierta"
        }
        (English, "Aktif — {} → {} ikincil çıkışa aktarılıyor") => {
            "Active — routing {} to {} secondary output(s)"
        }
        (German, "Aktif — {} → {} ikincil çıkışa aktarılıyor") => {
            "Aktiv — {} wird an {} Sekundärausgang/-ausgänge übertragen"
        }
        (French, "Aktif — {} → {} ikincil çıkışa aktarılıyor") => {
            "Actif — {} est envoyé vers {} sortie(s) secondaire(s)"
        }
        (Russian, "Aktif — {} → {} ikincil çıkışa aktarılıyor") => {
            "Активно — {} передаётся на дополнительных выходов: {}"
        }
        (Spanish, "Aktif — {} → {} ikincil çıkışa aktarılıyor") => {
            "Activo — enviando {} a {} salida(s) secundaria(s)"
        }
        (English, "Durduruldu") => "Stopped",
        (German, "Durduruldu") => "Gestoppt",
        (French, "Durduruldu") => "Arrêté",
        (Russian, "Durduruldu") => "Остановлено",
        (Spanish, "Durduruldu") => "Detenido",
        (English, "Profil yüklendi: {}") => "Profile loaded: {}",
        (German, "Profil yüklendi: {}") => "Profil geladen: {}",
        (French, "Profil yüklendi: {}") => "Profil chargé : {}",
        (Russian, "Profil yüklendi: {}") => "Профиль загружен: {}",
        (Spanish, "Profil yüklendi: {}") => "Perfil cargado: {}",
        (English, "Hedef uygulama kapandı — Bekleniyor") => "Target app closed — waiting",
        (German, "Hedef uygulama kapandı — Bekleniyor") => "Zielanwendung geschlossen — warten",
        (French, "Hedef uygulama kapandı — Bekleniyor") => "Application cible fermée — en attente",
        (Russian, "Hedef uygulama kapandı — Bekleniyor") => "Целевое приложение закрыто — ожидание",
        (Spanish, "Hedef uygulama kapandı — Bekleniyor") => "Aplicación objetivo cerrada — esperando",
        (English, "Ses yakalama akışı kesildi — Bekleniyor") => "Audio capture stream stopped — waiting",
        (German, "Ses yakalama akışı kesildi — Bekleniyor") => "Audioaufnahmestrom unterbrochen — warten",
        (French, "Ses yakalama akışı kesildi — Bekleniyor") => "Flux de capture audio interrompu — en attente",
        (Russian, "Ses yakalama akışı kesildi — Bekleniyor") => "Поток захвата звука прерван — ожидание",
        (Spanish, "Ses yakalama akışı kesildi — Bekleniyor") => "Se interrumpió la captura de audio — esperando",
        (English, "İkincil cihaz bağlantısı kesildi — Bekleniyor") => {
            "Secondary device disconnected — waiting"
        }
        (German, "İkincil cihaz bağlantısı kesildi — Bekleniyor") => {
            "Sekundärgerät getrennt — warten"
        }
        (French, "İkincil cihaz bağlantısı kesildi — Bekleniyor") => {
            "Périphérique secondaire déconnecté — en attente"
        }
        (Russian, "İkincil cihaz bağlantısı kesildi — Bekleniyor") => {
            "Дополнительное устройство отключено — ожидание"
        }
        (Spanish, "İkincil cihaz bağlantısı kesildi — Bekleniyor") => {
            "Dispositivo secundario desconectado — esperando"
        }
        (English, "Mixed Sounds") => "Mixed Sounds",
        (German, "Mixed Sounds") => "Mixed Sounds",
        (French, "Mixed Sounds") => "Mixed Sounds",
        (Russian, "Mixed Sounds") => "Mixed Sounds",
        (Spanish, "Mixed Sounds") => "Mixed Sounds",
        (English, "Mixed Sounds — Çoklu Ses Çıkışı") => "Mixed Sounds — Multi-output audio",
        (German, "Mixed Sounds — Çoklu Ses Çıkışı") => "Mixed Sounds — Mehrfach-Audioausgabe",
        (French, "Mixed Sounds — Çoklu Ses Çıkışı") => "Mixed Sounds — Audio multi-sortie",
        (Russian, "Mixed Sounds — Çoklu Ses Çıkışı") => "Mixed Sounds — Многоканальный вывод",
        (Spanish, "Mixed Sounds — Çoklu Ses Çıkışı") => "Mixed Sounds — Audio multisalida",
        (English, "{} Çıkış") => "{} outputs",
        (German, "{} Çıkış") => "{} Ausgänge",
        (French, "{} Çıkış") => "{} sorties",
        (Russian, "{} Çıkış") => "Выходов: {}",
        (Spanish, "{} Çıkış") => "{} salidas",
        (English, "Çoklu Ses Yönlendirme") => "Multi-output audio routing",
        (German, "Çoklu Ses Yönlendirme") => "Mehrfach-Audioausgabe",
        (French, "Çoklu Ses Yönlendirme") => "Routage audio multi-sortie",
        (Russian, "Çoklu Ses Yönlendirme") => "Маршрутизация звука на несколько выходов",
        (Spanish, "Çoklu Ses Yönlendirme") => "Enrutamiento de audio multisalida",
        (English, "Cihazları Yenile") => "Refresh devices",
        (German, "Cihazları Yenile") => "Geräte aktualisieren",
        (French, "Cihazları Yenile") => "Actualiser les appareils",
        (Russian, "Cihazları Yenile") => "Обновить устройства",
        (Spanish, "Cihazları Yenile") => "Actualizar dispositivos",
        (English, "Tüm Çıkışları Durdur") => "Stop all outputs",
        (German, "Tüm Çıkışları Durdur") => "Alle Ausgänge stoppen",
        (French, "Tüm Çıkışları Durdur") => "Arrêter toutes les sorties",
        (Russian, "Tüm Çıkışları Durdur") => "Остановить все выходы",
        (Spanish, "Tüm Çıkışları Durdur") => "Detener todas las salidas",
        (English, "Çoklu Ses Çıkışını Başlat") => "Start multi-output audio",
        (German, "Çoklu Ses Çıkışını Başlat") => "Mehrfach-Audioausgabe starten",
        (French, "Çoklu Ses Çıkışını Başlat") => "Démarrer les sorties audio multiples",
        (Russian, "Çoklu Ses Çıkışını Başlat") => "Запустить вывод звука на несколько устройств",
        (Spanish, "Çoklu Ses Çıkışını Başlat") => "Iniciar audio multisalida",
        (English, "Durum:") => "Status:",
        (German, "Durum:") => "Status:",
        (French, "Durum:") => "État :",
        (Russian, "Durum:") => "Статус:",
        (Spanish, "Durum:") => "Estado:",
        (English, "Yönlendirme") => "Routing",
        (German, "Yönlendirme") => "Routing",
        (French, "Yönlendirme") => "Routage",
        (Russian, "Yönlendirme") => "Маршрутизация",
        (Spanish, "Yönlendirme") => "Enrutamiento",
        (English, "Profiller") => "Profiles",
        (German, "Profiller") => "Profile",
        (French, "Profiller") => "Profils",
        (Russian, "Profiller") => "Профили",
        (Spanish, "Profiller") => "Perfiles",
        (English, "Ayarlar") => "Settings",
        (German, "Ayarlar") => "Einstellungen",
        (French, "Ayarlar") => "Paramètres",
        (Russian, "Ayarlar") => "Настройки",
        (Spanish, "Ayarlar") => "Ajustes",
        (English, "Ana Ses Cihazı ve Kaynak") => "Main audio device and source",
        (German, "Ana Ses Cihazı ve Kaynak") => "Haupt-Audiogerät und Quelle",
        (French, "Ana Ses Cihazı ve Kaynak") => "Périphérique audio principal et source",
        (Russian, "Ana Ses Cihazı ve Kaynak") => "Основное аудиоустройство и источник",
        (Spanish, "Ana Ses Cihazı ve Kaynak") => "Dispositivo de audio principal y fuente",
        (English, "Ses") => "Volume",
        (German, "Ses") => "Lautstärke",
        (French, "Ses") => "Volume",
        (Russian, "Ses") => "Громкость",
        (Spanish, "Ses") => "Volumen",
        (English, "Sessiz") => "Mute",
        (German, "Sessiz") => "Stumm",
        (French, "Sessiz") => "Muet",
        (Russian, "Sessiz") => "Без звука",
        (Spanish, "Sessiz") => "Silenciar",
        (English, "Kaynak") => "Source",
        (German, "Kaynak") => "Quelle",
        (French, "Kaynak") => "Source",
        (Russian, "Kaynak") => "Источник",
        (Spanish, "Kaynak") => "Fuente",
        (English, "Ek uygulamalar") => "Additional apps",
        (German, "Ek uygulamalar") => "Zusätzliche Apps",
        (French, "Ek uygulamalar") => "Applications supplémentaires",
        (Russian, "Ek uygulamalar") => "Дополнительные приложения",
        (Spanish, "Ek uygulamalar") => "Aplicaciones adicionales",
        (English, "Seçimleri kaldır") => "Clear selections",
        (German, "Seçimleri kaldır") => "Auswahl entfernen",
        (French, "Seçimleri kaldır") => "Effacer la sélection",
        (Russian, "Seçimleri kaldır") => "Очистить выбор",
        (Spanish, "Seçimleri kaldır") => "Borrar selecciones",
        (English, "{} uygulama") => "{} apps",
        (German, "{} uygulama") => "{} Apps",
        (French, "{} uygulama") => "{} applications",
        (Russian, "{} uygulama") => "{} приложений",
        (Spanish, "{} uygulama") => "{} aplicaciones",
        (English, "Ek uygulamalar, seçili uygulama kaynağıyla birlikte mikslenir.") => {
            "Additional apps are mixed with the selected app source."
        }
        (German, "Ek uygulamalar, seçili uygulama kaynağıyla birlikte mikslenir.") => {
            "Zusätzliche Apps werden mit der ausgewählten App-Quelle gemischt."
        }
        (French, "Ek uygulamalar, seçili uygulama kaynağıyla birlikte mikslenir.") => {
            "Les applications supplémentaires sont mixées avec la source sélectionnée."
        }
        (Russian, "Ek uygulamalar, seçili uygulama kaynağıyla birlikte mikslenir.") => {
            "Дополнительные приложения микшируются с выбранным источником."
        }
        (Spanish, "Ek uygulamalar, seçili uygulama kaynağıyla birlikte mikslenir.") => {
            "Las aplicaciones adicionales se mezclan con la fuente seleccionada."
        }
        (English, "Tüm sistem kaynağı zaten uygulama seslerini içerir.") => {
            "The all-system source already includes app audio."
        }
        (German, "Tüm sistem kaynağı zaten uygulama seslerini içerir.") => {
            "Die Systemquelle enthält bereits den App-Ton."
        }
        (French, "Tüm sistem kaynağı zaten uygulama seslerini içerir.") => {
            "La source système inclut déjà le son des applications."
        }
        (Russian, "Tüm sistem kaynağı zaten uygulama seslerini içerir.") => {
            "Системный источник уже включает звук приложений."
        }
        (Spanish, "Tüm sistem kaynağı zaten uygulama seslerini içerir.") => {
            "La fuente de todo el sistema ya incluye el audio de las aplicaciones."
        }
        (English, "{} (Kapalı)") => "{} (Closed)",
        (German, "{} (Kapalı)") => "{} (geschlossen)",
        (French, "{} (Kapalı)") => "{} (fermé)",
        (Russian, "{} (Kapalı)") => "{} (закрыто)",
        (Spanish, "{} (Kapalı)") => "{} (cerrada)",
        (English, "Yenile") => "Refresh",
        (German, "Yenile") => "Aktualisieren",
        (French, "Yenile") => "Actualiser",
        (Russian, "Yenile") => "Обновить",
        (Spanish, "Yenile") => "Actualizar",
        (English, "İKİNCİL ÇIKIŞLAR") => "SECONDARY OUTPUTS",
        (German, "İKİNCİL ÇIKIŞLAR") => "SEKUNDÄRE AUSGÄNGE",
        (French, "İKİNCİL ÇIKIŞLAR") => "SORTIES SECONDAIRES",
        (Russian, "İKİNCİL ÇIKIŞLAR") => "ДОПОЛНИТЕЛЬНЫЕ ВЫХОДЫ",
        (Spanish, "İKİNCİL ÇIKIŞLAR") => "SALIDAS SECUNDARIAS",
        (English, "İkincil Çıkış #{}") => "Secondary output #{}",
        (German, "İkincil Çıkış #{}") => "Sekundärer Ausgang #{}",
        (French, "İkincil Çıkış #{}") => "Sortie secondaire n°{}",
        (Russian, "İkincil Çıkış #{}") => "Дополнительный выход №{}",
        (Spanish, "İkincil Çıkış #{}") => "Salida secundaria n.º {}",
        (English, "Aktif") => "Active",
        (German, "Aktif") => "Aktiv",
        (French, "Aktif") => "Actif",
        (Russian, "Aktif") => "Активно",
        (Spanish, "Aktif") => "Activo",
        (English, "Bağlı Değil / Çakışma") => "Disconnected / conflict",
        (German, "Bağlı Değil / Çakışma") => "Getrennt / Konflikt",
        (French, "Bağlı Değil / Çakışma") => "Déconnecté / conflit",
        (Russian, "Bağlı Değil / Çakışma") => "Отключено / конфликт",
        (Spanish, "Bağlı Değil / Çakışma") => "Desconectado / conflicto",
        (English, "Kaldır") => "Remove",
        (German, "Kaldır") => "Entfernen",
        (French, "Kaldır") => "Retirer",
        (Russian, "Kaldır") => "Удалить",
        (Spanish, "Kaldır") => "Quitar",
        (English, "Cihaz gec.") => "Device delay",
        (German, "Cihaz gec.") => "Geräteverzögerung",
        (French, "Cihaz gec.") => "Délai de l’appareil",
        (Russian, "Cihaz gec.") => "Задержка устройства",
        (Spanish, "Cihaz gec.") => "Retardo del dispositivo",
        (English, "Gecikmeyi Test Et") => "Test Delay",
        (German, "Gecikmeyi Test Et") => "Verzögerung testen",
        (French, "Gecikmeyi Test Et") => "Tester le délai",
        (Russian, "Gecikmeyi Test Et") => "Проверить задержку",
        (Spanish, "Gecikmeyi Test Et") => "Probar retraso",
        (English, "Tüm ikincil çıkışlarda gecikme ayarına göre kısa bir ses çalar.") => {
            "Plays a short sound on all secondary outputs using their configured delays."
        }
        (German, "Tüm ikincil çıkışlarda gecikme ayarına göre kısa bir ses çalar.") => {
            "Spielt auf allen sekundären Ausgängen einen kurzen Ton mit der eingestellten Verzögerung ab."
        }
        (French, "Tüm ikincil çıkışlarda gecikme ayarına göre kısa bir ses çalar.") => {
            "Joue un court son sur toutes les sorties secondaires selon leur délai configuré."
        }
        (Russian, "Tüm ikincil çıkışlarda gecikme ayarına göre kısa bir ses çalar.") => {
            "Воспроизводит короткий звук на всех дополнительных выходах с заданной задержкой."
        }
        (Spanish, "Tüm ikincil çıkışlarda gecikme ayarına göre kısa bir ses çalar.") => {
            "Reproduce un sonido breve en todas las salidas secundarias según el retraso configurado."
        }
        (English, "Gecikme test sesi çalınıyor") => "Playing latency test sound",
        (German, "Gecikme test sesi çalınıyor") => "Latenztestton wird abgespielt",
        (French, "Gecikme test sesi çalınıyor") => "Lecture du son de test de latence",
        (Russian, "Gecikme test sesi çalınıyor") => "Воспроизводится тестовый звук задержки",
        (Spanish, "Gecikme test sesi çalınıyor") => "Reproduciendo sonido de prueba de latencia",
        (English, "Gecikme test sesi oynatılamadı") => "Could not play latency test sound",
        (German, "Gecikme test sesi oynatılamadı") => "Latenztestton konnte nicht abgespielt werden",
        (French, "Gecikme test sesi oynatılamadı") => "Impossible de lire le son de test de latence",
        (Russian, "Gecikme test sesi oynatılamadı") => "Не удалось воспроизвести тестовый звук задержки",
        (Spanish, "Gecikme test sesi oynatılamadı") => "No se pudo reproducir el sonido de prueba de latencia",
        (English, "Gecikme testi için en az bir çıkış seçin") => {
            "Select at least one output for the latency test"
        }
        (German, "Gecikme testi için en az bir çıkış seçin") => {
            "Wählen Sie mindestens einen Ausgang für den Latenztest aus"
        }
        (French, "Gecikme testi için en az bir çıkış seçin") => {
            "Sélectionnez au moins une sortie pour le test de latence"
        }
        (Russian, "Gecikme testi için en az bir çıkış seçin") => {
            "Выберите хотя бы один выход для проверки задержки"
        }
        (Spanish, "Gecikme testi için en az bir çıkış seçin") => {
            "Selecciona al menos una salida para la prueba de latencia"
        }
        (English, "Test cihazı yapılandırması okunamadı: {}") => {
            "Could not read test device configuration: {}"
        }
        (German, "Test cihazı yapılandırması okunamadı: {}") => {
            "Testgerätekonfiguration konnte nicht gelesen werden: {}"
        }
        (French, "Test cihazı yapılandırması okunamadı: {}") => {
            "Impossible de lire la configuration du périphérique de test : {}"
        }
        (Russian, "Test cihazı yapılandırması okunamadı: {}") => {
            "Не удалось прочитать конфигурацию тестового устройства: {}"
        }
        (Spanish, "Test cihazı yapılandırması okunamadı: {}") => {
            "No se pudo leer la configuración del dispositivo de prueba: {}"
        }
        (English, "Gecikme test sesi başlatılamadı: {}") => {
            "Could not start latency test sound: {}"
        }
        (German, "Gecikme test sesi başlatılamadı: {}") => {
            "Latenztestton konnte nicht gestartet werden: {}"
        }
        (French, "Gecikme test sesi başlatılamadı: {}") => {
            "Impossible de démarrer le son de test de latence : {}"
        }
        (Russian, "Gecikme test sesi başlatılamadı: {}") => {
            "Не удалось запустить тестовый звук задержки: {}"
        }
        (Spanish, "Gecikme test sesi başlatılamadı: {}") => {
            "No se pudo iniciar el sonido de prueba de latencia: {}"
        }
        (English, "Test sesi için çıkış akışı kurulamadı: {}") => {
            "Could not create output stream for test sound: {}"
        }
        (German, "Test sesi için çıkış akışı kurulamadı: {}") => {
            "Ausgabestream für den Testton konnte nicht erstellt werden: {}"
        }
        (French, "Test sesi için çıkış akışı kurulamadı: {}") => {
            "Impossible de créer le flux de sortie du son de test : {}"
        }
        (Russian, "Test sesi için çıkış akışı kurulamadı: {}") => {
            "Не удалось создать поток вывода тестового звука: {}"
        }
        (Spanish, "Test sesi için çıkış akışı kurulamadı: {}") => {
            "No se pudo crear el flujo de salida del sonido de prueba: {}"
        }
        (English, "Test sesi için desteklenmeyen ses biçimi") => {
            "Unsupported audio format for test sound"
        }
        (German, "Test sesi için desteklenmeyen ses biçimi") => {
            "Nicht unterstütztes Audioformat für den Testton"
        }
        (French, "Test sesi için desteklenmeyen ses biçimi") => {
            "Format audio non pris en charge pour le son de test"
        }
        (Russian, "Test sesi için desteklenmeyen ses biçimi") => {
            "Неподдерживаемый аудиоформат для тестового звука"
        }
        (Spanish, "Test sesi için desteklenmeyen ses biçimi") => {
            "Formato de audio no compatible para el sonido de prueba"
        }
        (English, "Cihazın tahmini doğal gecikmesi. Daha hızlı çıkışlar en gecikmeli cihaza göre bekletilir.") => {
            "Estimated natural device latency. Faster outputs are delayed to match the slowest device."
        }
        (German, "Cihazın tahmini doğal gecikmesi. Daha hızlı çıkışlar en gecikmeli cihaza göre bekletilir.") => {
            "Geschätzte natürliche Geräteverzögerung. Schnellere Ausgänge werden an das langsamste Gerät angepasst."
        }
        (French, "Cihazın tahmini doğal gecikmesi. Daha hızlı çıkışlar en gecikmeli cihaza göre bekletilir.") => {
            "Latence naturelle estimée de l’appareil. Les sorties plus rapides sont alignées sur la plus lente."
        }
        (Russian, "Cihazın tahmini doğal gecikmesi. Daha hızlı çıkışlar en gecikmeli cihaza göre bekletilir.") => {
            "Оценка естественной задержки устройства. Более быстрые выходы выравниваются по самому медленному."
        }
        (Spanish, "Cihazın tahmini doğal gecikmesi. Daha hızlı çıkışlar en gecikmeli cihaza göre bekletilir.") => {
            "Latencia natural estimada. Las salidas más rápidas se ajustan a la más lenta."
        }
        (English, "Kanal") => "Channel",
        (German, "Kanal") => "Kanal",
        (French, "Kanal") => "Canal",
        (Russian, "Kanal") => "Канал",
        (Spanish, "Kanal") => "Canal",
        (English, "Sadece Sol (L)") => "Left only (L)",
        (German, "Sadece Sol (L)") => "Nur links (L)",
        (French, "Sadece Sol (L)") => "Gauche uniquement (G)",
        (Russian, "Sadece Sol (L)") => "Только левый (L)",
        (Spanish, "Sadece Sol (L)") => "Solo izquierdo (I)",
        (English, "Sadece Sağ (R)") => "Right only (R)",
        (German, "Sadece Sağ (R)") => "Nur rechts (R)",
        (French, "Sadece Sağ (R)") => "Droite uniquement (D)",
        (Russian, "Sadece Sağ (R)") => "Только правый (R)",
        (Spanish, "Sadece Sağ (R)") => "Solo derecho (D)",
        (English, "+ İkincil Çıkış Ekle ({}/{})") => "+ Add secondary output ({}/{})",
        (German, "+ İkincil Çıkış Ekle ({}/{})") => "+ Sekundären Ausgang hinzufügen ({}/{})",
        (French, "+ İkincil Çıkış Ekle ({}/{})") => "+ Ajouter une sortie secondaire ({}/{})",
        (Russian, "+ İkincil Çıkış Ekle ({}/{})") => "+ Добавить дополнительный выход ({}/{})",
        (Spanish, "+ İkincil Çıkış Ekle ({}/{})") => "+ Añadir salida secundaria ({}/{})",
        (English, "Hızlı Profiller (Presets)") => "Quick profiles",
        (German, "Hızlı Profiller (Presets)") => "Schnellprofile",
        (French, "Hızlı Profiller (Presets)") => "Profils rapides",
        (Russian, "Hızlı Profiller (Presets)") => "Быстрые профили",
        (Spanish, "Hızlı Profiller (Presets)") => "Perfiles rápidos",
        (English, "Profil adı (örn. 5 Hoparlör Parti)...") => "Profile name (e.g. Party speakers)...",
        (German, "Profil adı (örn. 5 Hoparlör Parti)...") => "Profilname (z. B. Party-Lautsprecher)...",
        (French, "Profil adı (örn. 5 Hoparlör Parti)...") => "Nom du profil (ex. enceintes de fête)...",
        (Russian, "Profil adı (örn. 5 Hoparlör Parti)...") => "Название профиля (например, Вечеринка)...",
        (Spanish, "Profil adı (örn. 5 Hoparlör Parti)...") => "Nombre del perfil (p. ej., altavoces fiesta)...",
        (English, "Mevcut Kurulumu Kaydet") => "Save current setup",
        (German, "Mevcut Kurulumu Kaydet") => "Aktuelle Konfiguration speichern",
        (French, "Mevcut Kurulumu Kaydet") => "Enregistrer la configuration actuelle",
        (Russian, "Mevcut Kurulumu Kaydet") => "Сохранить текущую конфигурацию",
        (Spanish, "Mevcut Kurulumu Kaydet") => "Guardar configuración actual",
        (English, "{} / {} karakter") => "{} / {} characters",
        (German, "{} / {} karakter") => "{} / {} Zeichen",
        (French, "{} / {} karakter") => "{} / {} caractères",
        (Russian, "{} / {} karakter") => "{} / {} символов",
        (Spanish, "{} / {} karakter") => "{} / {} caracteres",
        (English, "{} · {} çıkış · {}") => "{} · {} output(s) · {}",
        (German, "{} · {} çıkış · {}") => "{} · {} Ausgang/Ausgänge · {}",
        (French, "{} · {} çıkış · {}") => "{} · {} sortie(s) · {}",
        (Russian, "{} · {} çıkış · {}") => "{} · выходов: {} · {}",
        (Spanish, "{} · {} çıkış · {}") => "{} · {} salida(s) · {}",
        (English, "Uygula") => "Apply",
        (German, "Uygula") => "Anwenden",
        (French, "Uygula") => "Appliquer",
        (Russian, "Uygula") => "Применить",
        (Spanish, "Uygula") => "Aplicar",
        (English, "Otomasyon ve Sistem") => "Automation and system",
        (German, "Otomasyon ve Sistem") => "Automatisierung und System",
        (French, "Otomasyon ve Sistem") => "Automatisation et système",
        (Russian, "Otomasyon ve Sistem") => "Автоматизация и система",
        (Spanish, "Otomasyon ve Sistem") => "Automatización y sistema",
        (English, "Tema") => "Theme",
        (German, "Tema") => "Design",
        (French, "Tema") => "Thème",
        (Russian, "Tema") => "Тема",
        (Spanish, "Tema") => "Tema",
        (English, "Arka plan") => "Background",
        (German, "Arka plan") => "Hintergrund",
        (French, "Arka plan") => "Arrière-plan",
        (Russian, "Arka plan") => "Фон",
        (Spanish, "Arka plan") => "Fondo",
        (English, "Koyu") => "Dark",
        (German, "Koyu") => "Dunkel",
        (French, "Koyu") => "Sombre",
        (Russian, "Koyu") => "Тёмная",
        (Spanish, "Koyu") => "Oscuro",
        (English, "Açık") => "Light",
        (German, "Açık") => "Hell",
        (French, "Açık") => "Clair",
        (Russian, "Açık") => "Светлая",
        (Spanish, "Açık") => "Claro",
        (English, "Vurgu rengi") => "Accent color",
        (German, "Vurgu rengi") => "Akzentfarbe",
        (French, "Vurgu rengi") => "Couleur d’accentuation",
        (Russian, "Vurgu rengi") => "Акцентный цвет",
        (Spanish, "Vurgu rengi") => "Color de acento",
        (English, "Monokrom") => "Monochrome",
        (German, "Monokrom") => "Monochrom",
        (French, "Monokrom") => "Monochrome",
        (Russian, "Monokrom") => "Монохром",
        (Spanish, "Monokrom") => "Monocromo",
        (English, "Mavi") => "Blue",
        (German, "Mavi") => "Blau",
        (French, "Mavi") => "Bleu",
        (Russian, "Mavi") => "Синий",
        (Spanish, "Mavi") => "Azul",
        (English, "Mor") => "Purple",
        (German, "Mor") => "Lila",
        (French, "Mor") => "Violet",
        (Russian, "Mor") => "Фиолетовый",
        (Spanish, "Mor") => "Morado",
        (English, "Yeşil") => "Green",
        (German, "Yeşil") => "Grün",
        (French, "Yeşil") => "Vert",
        (Russian, "Yeşil") => "Зелёный",
        (Spanish, "Yeşil") => "Verde",
        (English, "Turuncu") => "Orange",
        (German, "Turuncu") => "Orange",
        (French, "Turuncu") => "Orange",
        (Russian, "Turuncu") => "Оранжевый",
        (Spanish, "Turuncu") => "Naranja",
        (English, "Kırmızı") => "Red",
        (German, "Kırmızı") => "Rot",
        (French, "Kırmızı") => "Rouge",
        (Russian, "Kırmızı") => "Красный",
        (Spanish, "Kırmızı") => "Rojo",
        (English, "Pembe") => "Pink",
        (German, "Pembe") => "Pink",
        (French, "Pembe") => "Rose",
        (Russian, "Pembe") => "Розовый",
        (Spanish, "Pembe") => "Rosa",
        (English, "Sarı") => "Yellow",
        (German, "Sarı") => "Gelb",
        (French, "Sarı") => "Jaune",
        (Russian, "Sarı") => "Жёлтый",
        (Spanish, "Sarı") => "Amarillo",
        (English, "Turkuaz") => "Cyan",
        (German, "Turkuaz") => "Türkis",
        (French, "Turkuaz") => "Cyan",
        (Russian, "Turkuaz") => "Бирюзовый",
        (Spanish, "Turkuaz") => "Cian",
        (English, "Lacivert") => "Indigo",
        (German, "Lacivert") => "Indigo",
        (French, "Lacivert") => "Indigo",
        (Russian, "Lacivert") => "Индиго",
        (Spanish, "Lacivert") => "Añil",
        (English, "Gri") => "Gray",
        (German, "Gri") => "Grau",
        (French, "Gri") => "Gris",
        (Russian, "Gri") => "Серый",
        (Spanish, "Gri") => "Gris",
        (English, "Global Kısayol") => "Global shortcut",
        (German, "Global Kısayol") => "Globaler Tastaturbefehl",
        (French, "Global Kısayol") => "Raccourci global",
        (Russian, "Global Kısayol") => "Глобальная клавиша",
        (Spanish, "Global Kısayol") => "Atajo global",
        (English, "Tuş kombinasyonunu girin...") => "Press a key combination...",
        (German, "Tuş kombinasyonunu girin...") => "Tastenkombination drücken...",
        (French, "Tuş kombinasyonunu girin...") => "Saisissez une combinaison...",
        (Russian, "Tuş kombinasyonunu girin...") => "Нажмите сочетание клавиш...",
        (Spanish, "Tuş kombinasyonunu girin...") => "Pulsa una combinación...",
        (English, "Kısayol Ata") => "Set shortcut",
        (German, "Kısayol Ata") => "Tastenkürzel festlegen",
        (French, "Kısayol Ata") => "Définir le raccourci",
        (Russian, "Kısayol Ata") => "Назначить сочетание",
        (Spanish, "Kısayol Ata") => "Asignar atajo",
        (English, "Temizle") => "Clear",
        (German, "Temizle") => "Löschen",
        (French, "Temizle") => "Effacer",
        (Russian, "Temizle") => "Очистить",
        (Spanish, "Temizle") => "Borrar",
        (English, "Ctrl/Alt/Shift ile bir tuşa basın; F tuşları tek başına olabilir. Esc: iptal") => {
            "Press a key with Ctrl/Alt/Shift; function keys can be used alone. Esc: cancel"
        }
        (German, "Ctrl/Alt/Shift ile bir tuşa basın; F tuşları tek başına olabilir. Esc: iptal") => {
            "Taste mit Strg/Alt/Umschalt drücken; F-Tasten gehen allein. Esc: Abbrechen"
        }
        (French, "Ctrl/Alt/Shift ile bir tuşa basın; F tuşları tek başına olabilir. Esc: iptal") => {
            "Appuyez avec Ctrl/Alt/Maj ; les touches F peuvent être seules. Échap : annuler"
        }
        (Russian, "Ctrl/Alt/Shift ile bir tuşa basın; F tuşları tek başına olabilir. Esc: iptal") => {
            "Нажмите клавишу с Ctrl/Alt/Shift; F-клавиши можно отдельно. Esc: отмена"
        }
        (Spanish, "Ctrl/Alt/Shift ile bir tuşa basın; F tuşları tek başına olabilir. Esc: iptal") => {
            "Pulsa una tecla con Ctrl/Alt/Mayús; las teclas F pueden ir solas. Esc: cancelar"
        }
        (English, "Global kısayol devre dışı.") => "Global shortcut is disabled.",
        (German, "Global kısayol devre dışı.") => "Globaler Tastaturbefehl ist deaktiviert.",
        (French, "Global kısayol devre dışı.") => "Le raccourci global est désactivé.",
        (Russian, "Global kısayol devre dışı.") => "Глобальное сочетание отключено.",
        (Spanish, "Global kısayol devre dışı.") => "El atajo global está desactivado.",
        (English, "Global kısayol etkin.") => "Global shortcut is active.",
        (German, "Global kısayol etkin.") => "Globaler Tastaturbefehl ist aktiv.",
        (French, "Global kısayol etkin.") => "Le raccourci global est actif.",
        (Russian, "Global kısayol etkin.") => "Глобальное сочетание активно.",
        (Spanish, "Global kısayol etkin.") => "El atajo global está activo.",
        (English, "Kısayol kaydedilemedi; başka bir kombinasyon deneyin.") => {
            "Could not register shortcut; try another combination."
        }
        (German, "Kısayol kaydedilemedi; başka bir kombinasyon deneyin.") => {
            "Tastenkürzel konnte nicht registriert werden; versuchen Sie eine andere Kombination."
        }
        (French, "Kısayol kaydedilemedi; başka bir kombinasyon deneyin.") => {
            "Impossible d’enregistrer le raccourci ; essayez une autre combinaison."
        }
        (Russian, "Kısayol kaydedilemedi; başka bir kombinasyon deneyin.") => {
            "Не удалось зарегистрировать сочетание; попробуйте другое."
        }
        (Spanish, "Kısayol kaydedilemedi; başka bir kombinasyon deneyin.") => {
            "No se pudo registrar el atajo; prueba otra combinación."
        }
        (English, "Cihazlar bağlandığında yönlendirmeyi otomatik başlat") => {
            "Automatically start routing when devices connect"
        }
        (German, "Cihazlar bağlandığında yönlendirmeyi otomatik başlat") => {
            "Routing beim Verbinden von Geräten automatisch starten"
        }
        (French, "Cihazlar bağlandığında yönlendirmeyi otomatik başlat") => {
            "Démarrer automatiquement le routage à la connexion des appareils"
        }
        (Russian, "Cihazlar bağlandığında yönlendirmeyi otomatik başlat") => {
            "Автоматически запускать маршрутизацию при подключении устройств"
        }
        (Spanish, "Cihazlar bağlandığında yönlendirmeyi otomatik başlat") => {
            "Iniciar el enrutamiento al conectar dispositivos"
        }
        (English, "Kapat tuşuna basıldığında:") => "When the Close button is clicked:",
        (German, "Kapat tuşuna basıldığında:") => "Beim Klicken auf die Schließen-Schaltfläche:",
        (French, "Kapat tuşuna basıldığında:") => "Lorsque le bouton Fermer est cliqué :",
        (Russian, "Kapat tuşuna basıldığında:") => "При нажатии кнопки «Закрыть»:",
        (Spanish, "Kapat tuşuna basıldığında:") => "Al hacer clic en el botón Cerrar:",
        (English, "Sistem tepsisine küçült") => "Minimize to system tray",
        (German, "Sistem tepsisine küçült") => "In den Infobereich minimieren",
        (French, "Sistem tepsisine küçült") => "Réduire dans la zone de notification",
        (Russian, "Sistem tepsisine küçült") => "Свернуть в системный трей",
        (Spanish, "Sistem tepsisine küçült") => "Minimizar a la bandeja del sistema",
        (English, "Programı tamamen kapat") => "Exit the application",
        (German, "Programı tamamen kapat") => "Anwendung vollständig beenden",
        (French, "Programı tamamen kapat") => "Fermer complètement l’application",
        (Russian, "Programı tamamen kapat") => "Полностью закрыть приложение",
        (Spanish, "Programı tamamen kapat") => "Cerrar la aplicación por completo",
        (English, "Windows açılışında otomatik başlat") => "Start automatically when Windows starts",
        (German, "Windows açılışında otomatik başlat") => "Beim Windows-Start automatisch starten",
        (French, "Windows açılışında otomatik başlat") => "Démarrer au lancement de Windows",
        (Russian, "Windows açılışında otomatik başlat") => "Запускать вместе с Windows",
        (Spanish, "Windows açılışında otomatik başlat") => "Iniciar con Windows",
        (English, "Hakkında") => "About",
        (German, "Hakkında") => "Über",
        (French, "Hakkında") => "À propos",
        (Russian, "Hakkında") => "О программе",
        (Spanish, "Hakkında") => "Acerca de",
        (English, "Sürüm") => "Version",
        (German, "Sürüm") => "Version",
        (French, "Sürüm") => "Version",
        (Russian, "Sürüm") => "Версия",
        (Spanish, "Sürüm") => "Versión",
        (English, "Geliştiren") => "Developer",
        (German, "Geliştiren") => "Entwickler",
        (French, "Geliştiren") => "Développeur",
        (Russian, "Geliştiren") => "Разработчик",
        (Spanish, "Geliştiren") => "Desarrollador",
        (English, "Lisans") => "License",
        (German, "Lisans") => "Lizenz",
        (French, "Lisans") => "Licence",
        (Russian, "Lisans") => "Лицензия",
        (Spanish, "Lisans") => "Licencia",
        (English, "MIT Lisansı") => "MIT License",
        (German, "MIT Lisansı") => "MIT-Lizenz",
        (French, "MIT Lisansı") => "Licence MIT",
        (Russian, "MIT Lisansı") => "Лицензия MIT",
        (Spanish, "MIT Lisansı") => "Licencia MIT",
        (English, "Kaynak kodu") => "Source code",
        (German, "Kaynak kodu") => "Quellcode",
        (French, "Kaynak kodu") => "Code source",
        (Russian, "Kaynak kodu") => "Исходный код",
        (Spanish, "Kaynak kodu") => "Código fuente",
        (English, "Projeyi destekle") => "Support the project",
        (German, "Projeyi destekle") => "Projekt unterstützen",
        (French, "Projeyi destekle") => "Soutenir le projet",
        (Russian, "Projeyi destekle") => "Поддержать проект",
        (Spanish, "Projeyi destekle") => "Apoyar el proyecto",
        (English, "Bağlantılar daha sonra eklenecek.") => "Links will be added later.",
        (German, "Bağlantılar daha sonra eklenecek.") => "Links werden später hinzugefügt.",
        (French, "Bağlantılar daha sonra eklenecek.") => "Les liens seront ajoutés ultérieurement.",
        (Russian, "Bağlantılar daha sonra eklenecek.") => "Ссылки будут добавлены позже.",
        (Spanish, "Bağlantılar daha sonra eklenecek.") => "Los enlaces se añadirán más adelante.",
        (English, "Ctrl") => "Ctrl",
        (German, "Ctrl") => "Strg",
        (French, "Ctrl") => "Ctrl",
        (Russian, "Ctrl") => "Ctrl",
        (Spanish, "Ctrl") => "Ctrl",
        (English, "Alt") => "Alt",
        (German, "Alt") => "Alt",
        (French, "Alt") => "Alt",
        (Russian, "Alt") => "Alt",
        (Spanish, "Alt") => "Alt",
        (English, "Shift") => "Shift",
        (German, "Shift") => "Umschalt",
        (French, "Shift") => "Maj",
        (Russian, "Shift") => "Shift",
        (Spanish, "Shift") => "Mayús",
        (English, "Backspace") => "Backspace",
        (German, "Backspace") => "Rücktaste",
        (French, "Backspace") => "Retour arrière",
        (Russian, "Backspace") => "Backspace",
        (Spanish, "Backspace") => "Retroceso",
        (English, "Tab") => "Tab",
        (German, "Tab") => "Tab",
        (French, "Tab") => "Tab",
        (Russian, "Tab") => "Tab",
        (Spanish, "Tab") => "Tab",
        (English, "Enter") => "Enter",
        (German, "Enter") => "Eingabe",
        (French, "Enter") => "Entrée",
        (Russian, "Enter") => "Ввод",
        (Spanish, "Enter") => "Intro",
        (English, "Esc") => "Esc",
        (German, "Esc") => "Esc",
        (French, "Esc") => "Échap",
        (Russian, "Esc") => "Esc",
        (Spanish, "Esc") => "Esc",
        (English, "Space") => "Space",
        (German, "Space") => "Leertaste",
        (French, "Space") => "Espace",
        (Russian, "Space") => "Пробел",
        (Spanish, "Space") => "Espacio",
        (English, "End") => "End",
        (German, "End") => "Ende",
        (French, "End") => "Fin",
        (Russian, "End") => "End",
        (Spanish, "End") => "Fin",
        (English, "Home") => "Home",
        (German, "Home") => "Pos1",
        (French, "Home") => "Début",
        (Russian, "Home") => "Home",
        (Spanish, "Home") => "Inicio",
        (English, "Insert") => "Insert",
        (German, "Insert") => "Einfg",
        (French, "Insert") => "Inser",
        (Russian, "Insert") => "Insert",
        (Spanish, "Insert") => "Insert",
        (English, "Delete") => "Delete",
        (German, "Delete") => "Entf",
        (French, "Delete") => "Suppr",
        (Russian, "Delete") => "Delete",
        (Spanish, "Delete") => "Supr",
        (English, "Tuş") => "Key",
        (German, "Tuş") => "Taste",
        (French, "Tuş") => "Touche",
        (Russian, "Tuş") => "Клавиша",
        (Spanish, "Tuş") => "Tecla",
        (English, "Yok") => "None",
        (German, "Yok") => "Keine",
        (French, "Yok") => "Aucun",
        (Russian, "Yok") => "Нет",
        (Spanish, "Yok") => "Ninguno",
        (English, "Sol Ok") => "Left",
        (German, "Sol Ok") => "Links",
        (French, "Sol Ok") => "Gauche",
        (Russian, "Sol Ok") => "Влево",
        (Spanish, "Sol Ok") => "Izquierda",
        (English, "Yukarı Ok") => "Up",
        (German, "Yukarı Ok") => "Oben",
        (French, "Yukarı Ok") => "Haut",
        (Russian, "Yukarı Ok") => "Вверх",
        (Spanish, "Yukarı Ok") => "Arriba",
        (English, "Sağ Ok") => "Right",
        (German, "Sağ Ok") => "Rechts",
        (French, "Sağ Ok") => "Droite",
        (Russian, "Sağ Ok") => "Вправо",
        (Spanish, "Sağ Ok") => "Derecha",
        (English, "Aşağı Ok") => "Down",
        (German, "Aşağı Ok") => "Unten",
        (French, "Aşağı Ok") => "Bas",
        (Russian, "Aşağı Ok") => "Вниз",
        (Spanish, "Aşağı Ok") => "Abajo",
        (English, "Page Up") => "Page Up",
        (German, "Page Up") => "Bild auf",
        (French, "Page Up") => "Page précédente",
        (Russian, "Page Up") => "Page Up",
        (Spanish, "Page Up") => "Re Pág",
        (English, "Page Down") => "Page Down",
        (German, "Page Down") => "Bild ab",
        (French, "Page Down") => "Page suivante",
        (Russian, "Page Down") => "Page Down",
        (Spanish, "Page Down") => "Av Pág",
        (English, "Ses cihazı bulunamadı") => "No audio device found",
        (German, "Ses cihazı bulunamadı") => "Kein Audiogerät gefunden",
        (French, "Ses cihazı bulunamadı") => "Aucun périphérique audio trouvé",
        (Russian, "Ses cihazı bulunamadı") => "Аудиоустройство не найдено",
        (Spanish, "Ses cihazı bulunamadı") => "No se encontró ningún dispositivo de audio",
        (English, "Uygulama dili") => "Application language",
        (German, "Uygulama dili") => "Anwendungssprache",
        (French, "Uygulama dili") => "Langue de l’application",
        (Russian, "Uygulama dili") => "Язык приложения",
        (Spanish, "Uygulama dili") => "Idioma de la aplicación",
        (English, "Windows ses modu") => "Windows audio mode",
        (German, "Windows ses modu") => "Windows-Audiomodus",
        (French, "Windows ses modu") => "Mode audio Windows",
        (Russian, "Windows ses modu") => "Режим аудио Windows",
        (Spanish, "Windows ses modu") => "Modo de audio de Windows",
        (English, "Arayüz boyutu") => "Interface size",
        (German, "Arayüz boyutu") => "Oberflächengröße",
        (French, "Arayüz boyutu") => "Taille de l’interface",
        (Russian, "Arayüz boyutu") => "Размер интерфейса",
        (Spanish, "Arayüz boyutu") => "Tamaño de la interfaz",
        (English, "Küçültülmüş olarak başlat") => "Start minimized",
        (German, "Küçültülmüş olarak başlat") => "Minimiert starten",
        (French, "Küçültülmüş olarak başlat") => "Démarrer minimisé",
        (Russian, "Küçültülmüş olarak başlat") => "Запускать свёрнутым",
        (Spanish, "Küçültülmüş olarak başlat") => "Iniciar minimizado",
        (English, "Açılışta sistem tepsisinde gizli başlar.") => {
            "Starts hidden in the system tray."
        }
        (German, "Açılışta sistem tepsisinde gizli başlar.") => {
            "Wird im Infobereich ausgeblendet gestartet."
        }
        (French, "Açılışta sistem tepsisinde gizli başlar.") => {
            "Démarre masqué dans la zone de notification."
        }
        (Russian, "Açılışta sistem tepsisinde gizli başlar.") => {
            "Запускать скрытым в системном трее."
        }
        (Spanish, "Açılışta sistem tepsisinde gizli başlar.") => {
            "Se inicia oculto en la bandeja del sistema."
        }
        (English, "Stereo") => "Stereo",
        (German, "Stereo") => "Stereo",
        (French, "Stereo") => "Stéréo",
        (Russian, "Stereo") => "Стерео",
        (Spanish, "Stereo") => "Estéreo",
        (English, "Mono") => "Mono",
        (German, "Mono") => "Mono",
        (French, "Mono") => "Mono",
        (Russian, "Mono") => "Моно",
        (Spanish, "Mono") => "Mono",
        (English, "Sol (L)") => "Left (L)",
        (German, "Sol (L)") => "Links (L)",
        (French, "Sol (L)") => "Gauche (G)",
        (Russian, "Sol (L)") => "Левый (L)",
        (Spanish, "Sol (L)") => "Izquierdo (I)",
        (English, "Sağ (R)") => "Right (R)",
        (German, "Sağ (R)") => "Rechts (R)",
        (French, "Sağ (R)") => "Droite (D)",
        (Russian, "Sağ (R)") => "Правый (R)",
        (Spanish, "Sağ (R)") => "Derecho (D)",
        (English, "CoTaskMemAlloc başarısız") => "CoTaskMemAlloc failed",
        (German, "CoTaskMemAlloc başarısız") => "CoTaskMemAlloc fehlgeschlagen",
        (French, "CoTaskMemAlloc başarısız") => "Échec de CoTaskMemAlloc",
        (Russian, "CoTaskMemAlloc başarısız") => "Ошибка CoTaskMemAlloc",
        (Spanish, "CoTaskMemAlloc başarısız") => "Error en CoTaskMemAlloc",
        (English, "Uygulama ses arayüzü zaman aşımına uğradı") => {
            "Timed out waiting for the application audio interface"
        }
        (German, "Uygulama ses arayüzü zaman aşımına uğradı") => {
            "Zeitüberschreitung beim Warten auf die Audio-Schnittstelle der Anwendung"
        }
        (French, "Uygulama ses arayüzü zaman aşımına uğradı") => {
            "Délai d’attente dépassé pour l’interface audio de l’application"
        }
        (Russian, "Uygulama ses arayüzü zaman aşımına uğradı") => {
            "Истекло время ожидания аудиоинтерфейса приложения"
        }
        (Spanish, "Uygulama ses arayüzü zaman aşımına uğradı") => {
            "Se agotó el tiempo de espera de la interfaz de audio"
        }
        (English, "IAudioClient alınamadı") => "Could not obtain IAudioClient",
        (German, "IAudioClient alınamadı") => "IAudioClient konnte nicht abgerufen werden",
        (French, "IAudioClient alınamadı") => "Impossible d’obtenir IAudioClient",
        (Russian, "IAudioClient alınamadı") => "Не удалось получить IAudioClient",
        (Spanish, "IAudioClient alınamadı") => "No se pudo obtener IAudioClient",
        (English, "IAudioClient dönüştürülemedi: {}") => "Could not cast IAudioClient: {}",
        (German, "IAudioClient dönüştürülemedi: {}") => "IAudioClient konnte nicht umgewandelt werden: {}",
        (French, "IAudioClient dönüştürülemedi: {}") => "Impossible de convertir IAudioClient : {}",
        (Russian, "IAudioClient dönüştürülemedi: {}") => "Не удалось преобразовать IAudioClient: {}",
        (Spanish, "IAudioClient dönüştürülemedi: {}") => "No se pudo convertir IAudioClient: {}",
        (English, "Olay oluşturulamadı: {}") => "Could not create event: {}",
        (German, "Olay oluşturulamadı: {}") => "Ereignis konnte nicht erstellt werden: {}",
        (French, "Olay oluşturulamadı: {}") => "Impossible de créer l’événement : {}",
        (Russian, "Olay oluşturulamadı: {}") => "Не удалось создать событие: {}",
        (Spanish, "Olay oluşturulamadı: {}") => "No se pudo crear el evento: {}",
        (English, "Aktivasyon sonucu okunamadı: {}") => "Could not read activation result: {}",
        (German, "Aktivasyon sonucu okunamadı: {}") => "Aktivierungsergebnis konnte nicht gelesen werden: {}",
        (French, "Aktivasyon sonucu okunamadı: {}") => "Impossible de lire le résultat d’activation : {}",
        (Russian, "Aktivasyon sonucu okunamadı: {}") => "Не удалось прочитать результат активации: {}",
        (Spanish, "Aktivasyon sonucu okunamadı: {}") => "No se pudo leer el resultado de activación: {}",
        (English, "Uygulama ses yakalama reddedildi: {}") => {
            "Application audio capture was rejected: {}"
        }
        (German, "Uygulama ses yakalama reddedildi: {}") => {
            "Anwendungs-Audioaufnahme wurde abgelehnt: {}"
        }
        (French, "Uygulama ses yakalama reddedildi: {}") => {
            "La capture audio de l’application a été refusée : {}"
        }
        (Russian, "Uygulama ses yakalama reddedildi: {}") => {
            "Захват звука приложения отклонён: {}"
        }
        (Spanish, "Uygulama ses yakalama reddedildi: {}") => {
            "Se rechazó la captura de audio de la aplicación: {}"
        }
        (English, "IAudioClient::Initialize hatası: {}") => {
            "IAudioClient::Initialize error: {}"
        }
        (German, "IAudioClient::Initialize hatası: {}") => {
            "IAudioClient::Initialize-Fehler: {}"
        }
        (French, "IAudioClient::Initialize hatası: {}") => {
            "Erreur IAudioClient::Initialize : {}"
        }
        (Russian, "IAudioClient::Initialize hatası: {}") => {
            "Ошибка IAudioClient::Initialize: {}"
        }
        (Spanish, "IAudioClient::Initialize hatası: {}") => {
            "Error de IAudioClient::Initialize: {}"
        }
        (English, "Capture event hatası: {}") => "Capture event error: {}",
        (German, "Capture event hatası: {}") => "Capture-Ereignisfehler: {}",
        (French, "Capture event hatası: {}") => "Erreur d’événement de capture : {}",
        (Russian, "Capture event hatası: {}") => "Ошибка события захвата: {}",
        (Spanish, "Capture event hatası: {}") => "Error del evento de captura: {}",
        (English, "SetEventHandle hatası: {}") => "SetEventHandle error: {}",
        (German, "SetEventHandle hatası: {}") => "SetEventHandle-Fehler: {}",
        (French, "SetEventHandle hatası: {}") => "Erreur SetEventHandle : {}",
        (Russian, "SetEventHandle hatası: {}") => "Ошибка SetEventHandle: {}",
        (Spanish, "SetEventHandle hatası: {}") => "Error de SetEventHandle: {}",
        (English, "IAudioCaptureClient hatası: {}") => "IAudioCaptureClient error: {}",
        (German, "IAudioCaptureClient hatası: {}") => "IAudioCaptureClient-Fehler: {}",
        (French, "IAudioCaptureClient hatası: {}") => "Erreur IAudioCaptureClient : {}",
        (Russian, "IAudioCaptureClient hatası: {}") => "Ошибка IAudioCaptureClient: {}",
        (Spanish, "IAudioCaptureClient hatası: {}") => "Error de IAudioCaptureClient: {}",
        (English, "Yakalama başlatılamadı: {}") => "Could not start capture: {}",
        (German, "Yakalama başlatılamadı: {}") => "Aufnahme konnte nicht gestartet werden: {}",
        (French, "Yakalama başlatılamadı: {}") => "Impossible de démarrer la capture : {}",
        (Russian, "Yakalama başlatılamadı: {}") => "Не удалось запустить захват: {}",
        (Spanish, "Yakalama başlatılamadı: {}") => "No se pudo iniciar la captura: {}",
        (English, "Pencereyi Göster") => "Show window",
        (German, "Pencereyi Göster") => "Fenster anzeigen",
        (French, "Pencereyi Göster") => "Afficher la fenêtre",
        (Russian, "Pencereyi Göster") => "Показать окно",
        (Spanish, "Pencereyi Göster") => "Mostrar ventana",
        (English, "Pencereyi Gizle") => "Hide window",
        (German, "Pencereyi Gizle") => "Fenster ausblenden",
        (French, "Pencereyi Gizle") => "Masquer la fenêtre",
        (Russian, "Pencereyi Gizle") => "Скрыть окно",
        (Spanish, "Pencereyi Gizle") => "Ocultar ventana",
        (English, "Ses Yönlendirmeyi Durdur") => "Stop audio routing",
        (German, "Ses Yönlendirmeyi Durdur") => "Audio-Routing stoppen",
        (French, "Ses Yönlendirmeyi Durdur") => "Arrêter le routage audio",
        (Russian, "Ses Yönlendirmeyi Durdur") => "Остановить маршрутизацию звука",
        (Spanish, "Ses Yönlendirmeyi Durdur") => "Detener el enrutamiento de audio",
        (English, "Ses Yönlendirmeyi Başlat") => "Start audio routing",
        (German, "Ses Yönlendirmeyi Başlat") => "Audio-Routing starten",
        (French, "Ses Yönlendirmeyi Başlat") => "Démarrer le routage audio",
        (Russian, "Ses Yönlendirmeyi Başlat") => "Запустить маршрутизацию звука",
        (Spanish, "Ses Yönlendirmeyi Başlat") => "Iniciar el enrutamiento de audio",
        (English, "Çıkış") => "Exit",
        (German, "Çıkış") => "Beenden",
        (French, "Çıkış") => "Quitter",
        (Russian, "Çıkış") => "Выход",
        (Spanish, "Çıkış") => "Salir",
        (English, "En az bir ikincil çıkış cihazı ekleyin") => {
            "Add at least one secondary output device"
        }
        (German, "En az bir ikincil çıkış cihazı ekleyin") => {
            "Fügen Sie mindestens ein sekundäres Ausgabegerät hinzu"
        }
        (French, "En az bir ikincil çıkış cihazı ekleyin") => {
            "Ajoutez au moins un périphérique de sortie secondaire"
        }
        (Russian, "En az bir ikincil çıkış cihazı ekleyin") => {
            "Добавьте хотя бы одно дополнительное устройство вывода"
        }
        (Spanish, "En az bir ikincil çıkış cihazı ekleyin") => {
            "Añade al menos un dispositivo de salida secundario"
        }
        (English, "Seçili ikincil cihazların hiçbirine bağlanılamadı") => {
            "Could not connect to any selected secondary device"
        }
        (German, "Seçili ikincil cihazların hiçbirine bağlanılamadı") => {
            "Verbindung zu keinem ausgewählten Sekundärgerät möglich"
        }
        (French, "Seçili ikincil cihazların hiçbirine bağlanılamadı") => {
            "Impossible de se connecter aux périphériques secondaires sélectionnés"
        }
        (Russian, "Seçili ikincil cihazların hiçbirine bağlanılamadı") => {
            "Не удалось подключиться ни к одному выбранному дополнительному устройству"
        }
        (Spanish, "Seçili ikincil cihazların hiçbirine bağlanılamadı") => {
            "No se pudo conectar con ningún dispositivo secundario seleccionado"
        }
        (English, "Cihaz yapılandırması okunamadı: {}") => "Could not read device configuration: {}",
        (German, "Cihaz yapılandırması okunamadı: {}") => "Gerätekonfiguration konnte nicht gelesen werden: {}",
        (French, "Cihaz yapılandırması okunamadı: {}") => "Impossible de lire la configuration du périphérique : {}",
        (Russian, "Cihaz yapılandırması okunamadı: {}") => "Не удалось прочитать конфигурацию устройства: {}",
        (Spanish, "Cihaz yapılandırması okunamadı: {}") => "No se pudo leer la configuración del dispositivo: {}",
        (English, "Desteklenmeyen ses formatı") => "Unsupported audio format",
        (German, "Desteklenmeyen ses formatı") => "Nicht unterstütztes Audioformat",
        (French, "Desteklenmeyen ses formatı") => "Format audio non pris en charge",
        (Russian, "Desteklenmeyen ses formatı") => "Неподдерживаемый аудиоформат",
        (Spanish, "Desteklenmeyen ses formatı") => "Formato de audio no compatible",
        (English, "Çıkış akışı kurulamadı: {}") => "Could not create output stream: {}",
        (German, "Çıkış akışı kurulamadı: {}") => "Ausgabestream konnte nicht erstellt werden: {}",
        (French, "Çıkış akışı kurulamadı: {}") => "Impossible de créer le flux de sortie : {}",
        (Russian, "Çıkış akışı kurulamadı: {}") => "Не удалось создать поток вывода: {}",
        (Spanish, "Çıkış akışı kurulamadı: {}") => "No se pudo crear el flujo de salida: {}",
        (English, "Uygulama ses yakalama iş parçacığı beklenmedik şekilde sonlandı") => {
            "The application audio capture thread ended unexpectedly"
        }
        (German, "Uygulama ses yakalama iş parçacığı beklenmedik şekilde sonlandı") => {
            "Der Audioaufnahmethread der Anwendung wurde unerwartet beendet"
        }
        (French, "Uygulama ses yakalama iş parçacığı beklenmedik şekilde sonlandı") => {
            "Le thread de capture audio de l’application s’est arrêté de manière inattendue"
        }
        (Russian, "Uygulama ses yakalama iş parçacığı beklenmedik şekilde sonlandı") => {
            "Поток захвата звука приложения неожиданно завершился"
        }
        (Spanish, "Uygulama ses yakalama iş parçacığı beklenmedik şekilde sonlandı") => {
            "El hilo de captura de audio terminó inesperadamente"
        }
        _ => source,
    }
}

pub fn format_text(language: Language, template: &str, values: &[&str]) -> String {
    let mut rendered = text(language, template).to_owned();
    for value in values {
        rendered = rendered.replacen("{}", value, 1);
    }
    rendered
}

pub fn translate_error(language: Language, error: &str) -> String {
    for template in [
        "Cihaz yapılandırması okunamadı: {}",
        "Çıkış akışı kurulamadı: {}",
        "Test cihazı yapılandırması okunamadı: {}",
        "Gecikme test sesi başlatılamadı: {}",
        "Test sesi için çıkış akışı kurulamadı: {}",
        "Olay oluşturulamadı: {}",
        "Aktivasyon sonucu okunamadı: {}",
        "Uygulama ses yakalama reddedildi: {}",
        "IAudioClient dönüştürülemedi: {}",
        "Win11 Uygulama Yakalama başlatılamadı (Windows 11 Build 20348+ gerekli): {}",
        "IAudioClient::Initialize hatası: {}",
        "Capture event hatası: {}",
        "SetEventHandle hatası: {}",
        "IAudioCaptureClient hatası: {}",
        "Yakalama başlatılamadı: {}",
    ] {
        let prefix = template.split("{}").next().unwrap_or_default();
        if let Some(detail) = error.strip_prefix(prefix) {
            return format_text(language, template, &[detail]);
        }
    }

    text(language, error).to_owned()
}

pub fn status(language: Language, source: &str) -> String {
    if let Some(count) = source.strip_suffix(" ses cihazı algılandı") {
        return format_text(language, "{} ses cihazı algılandı", &[count]);
    }

    if let Some(rest) = source.strip_prefix("Aktif — ") {
        if let Some((source_name, count)) = rest.split_once(" → ") {
            if let Some(count) = count.strip_suffix(" ikincil çıkışa aktarılıyor") {
                return format_text(
                    language,
                    "Aktif — {} → {} ikincil çıkışa aktarılıyor",
                    &[text(language, source_name), count],
                );
            }
        }
    }

    if let Some(rest) = source.strip_prefix("Hata: '") {
        if let Some((app_name, _)) = rest.split_once("' uygulaması şu an açık değil") {
            return format_text(
                language,
                "Hata: '{}' uygulaması şu an açık değil",
                &[app_name],
            );
        }
    }

    if let Some(profile_name) = source.strip_prefix("Profil yüklendi: ") {
        return format_text(language, "Profil yüklendi: {}", &[profile_name]);
    }

    translate_error(language, source)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn translates_static_and_formatted_ui_text() {
        assert_eq!(text(Language::English, "Ayarlar"), "Settings");
        assert_eq!(text(Language::English, "Gecikmeyi Test Et"), "Test Delay");
        assert_eq!(
            status(Language::English, "Gecikme test sesi çalınıyor"),
            "Playing latency test sound"
        );
        assert_eq!(
            status(
                Language::English,
                "Test sesi için çıkış akışı kurulamadı: device busy"
            ),
            "Could not create output stream for test sound: device busy"
        );
        assert_eq!(
            format_text(Language::French, "{} Çıkış", &["3"]),
            "3 sorties"
        );
    }

    #[test]
    fn translates_dynamic_status_messages() {
        assert_eq!(
            status(
                Language::Spanish,
                "Aktif — Tüm sesler → 2 ikincil çıkışa aktarılıyor"
            ),
            "Activo — enviando Todo el audio a 2 salida(s) secundaria(s)"
        );
    }

    #[test]
    fn persists_supported_language_codes() {
        for language in [
            Language::Turkish,
            Language::English,
            Language::German,
            Language::French,
            Language::Russian,
            Language::Spanish,
        ] {
            assert_eq!(Language::from_code(language.code()), language);
            if language != Language::Turkish {
                assert_ne!(text(language, "Ayarlar"), "Ayarlar");
            }
        }
    }

    #[test]
    fn unknown_language_codes_default_to_english() {
        assert_eq!(Language::from_code("unknown"), Language::English);
        assert_eq!(Language::from_u8(u8::MAX), Language::English);
    }

    #[test]
    fn tray_language_code_zero_is_turkish() {
        assert_eq!(Language::from_u8(0), Language::Turkish);
        assert_eq!(
            text(Language::from_u8(0), "Pencereyi Göster"),
            "Pencereyi Göster"
        );
        assert_eq!(text(Language::from_u8(0), "Çıkış"), "Çıkış");
    }

    #[test]
    fn language_options_are_alphabetical_by_display_name() {
        let labels: Vec<_> = Language::ALL
            .iter()
            .map(|language| language.label())
            .collect();
        assert_eq!(
            labels,
            [
                "Deutsch",
                "English",
                "Español",
                "Français",
                "Русский",
                "Türkçe"
            ]
        );
    }
}
