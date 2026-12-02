//! Toast texts in the console's language (System Settings > Language), as ps5-dump-forge's
//! notice.rs: the console's languages SMP translates (pt-PT, en-GB, es-419 and fr-CA use the pt, en, es and fr texts), English when the language can't be read. "Kraken Mount"
//! stays untranslated; arguments (title names, sizes, paths) are kept as given.

/// A toast language, by the console's `SceSystemParamLang` code.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ru,
    Zh,
    De,
    Es,
    Fr,
    Ja,
    Pt,
    It,
    Ko,
    Ar,
    Nl,
    Fi,
    Sv,
    Da,
    No,
    Pl,
    Tr,
    Cs,
    Hu,
    El,
    Ro,
    Th,
    Vi,
    Id,
    Uk,
    ZhHant,
}

impl Lang {
    /// `SCE_SYSTEM_PARAM_LANG_*`: both Englishes, Spanishes, Frenches and Portugueses map to the
    /// one we have (Portuguese: Brazil); Chinese is Traditional or Simplified; any other is English.
    fn from_console(code: i32) -> Self {
        match code {
            0 => Self::Ja,
            2 | 22 => Self::Fr,
            3 | 20 => Self::Es,
            4 => Self::De,
            5 => Self::It,
            7 | 17 => Self::Pt,
            8 => Self::Ru,
            9 => Self::Ko,
            6 => Self::Nl,
            10 => Self::ZhHant,
            11 => Self::Zh,
            12 => Self::Fi,
            13 => Self::Sv,
            14 => Self::Da,
            15 => Self::No,
            16 => Self::Pl,
            19 => Self::Tr,
            21 => Self::Ar,
            23 => Self::Cs,
            24 => Self::Hu,
            25 => Self::El,
            26 => Self::Ro,
            27 => Self::Th,
            28 => Self::Vi,
            29 => Self::Id,
            30 => Self::Uk,
            _ => Self::En,
        }
    }
}

extern "C" {
    /// libSceSystemService: a system setting by id.
    fn sceSystemServiceParamGetInt(param_id: i32, value: *mut i32) -> i32;
}

/// The console's language now (read per toast, so a change applies without a restart);
/// English when it can't be read.
pub fn lang() -> Lang {
    console_code().map_or(Lang::En, Lang::from_console)
}

/// `SCE_SYSTEM_PARAM_LANG_*` of the console now, None when it can't be read.
fn console_code() -> Option<i32> {
    /// `SCE_SYSTEM_SERVICE_PARAM_ID_LANG`.
    const LANG: i32 = 1;
    let mut code = -1;
    // SAFETY: one i32 out-parameter that outlives the call.
    (unsafe { sceSystemServiceParamGetInt(LANG, &mut code) } == 0).then_some(code)
}

/// param.json `localizedParameters` tags by `SCE_SYSTEM_PARAM_LANG_*` (SMP sm_l10n.c order, the
/// tags LibProsperoPkg writes).
const TITLE_TAGS: [&str; 31] = [
    "ja-JP", "en-US", "fr-FR", "es-ES", "de-DE", "it-IT", "nl-NL", "pt-PT", "ru-RU", "ko-KR",
    "zh-Hant", "zh-Hans", "fi-FI", "sv-SE", "da-DK", "no-NO", "pl-PL", "pt-BR", "en-GB", "tr-TR",
    "es-419", "ar-AE", "fr-CA", "cs-CZ", "hu-HU", "el-GR", "ro-RO", "th-TH", "vi-VN", "id-ID",
    "uk-UA",
];

/// The console language's `localizedParameters` tag (all 31 console languages, not only the 11
/// toast languages); en-US when it can't be read.
pub fn title_tag() -> &'static str {
    console_code().and_then(|c| TITLE_TAGS.get(usize::try_from(c).ok()?)).copied().unwrap_or("en-US")
}

/// The payload is up and serving the web UI.
pub fn started(l: Lang) -> &'static str {
    match l {
        Lang::En => "Kraken Mount started",
        Lang::Ru => "Kraken Mount запущен",
        Lang::Zh => "Kraken Mount 已启动",
        Lang::De => "Kraken Mount wurde gestartet",
        Lang::Es => "Kraken Mount se ha iniciado",
        Lang::Fr => "Kraken Mount est lancé",
        Lang::Ja => "Kraken Mount を起動しました",
        Lang::Pt => "O Kraken Mount foi iniciado",
        Lang::It => "Kraken Mount è stato avviato",
        Lang::Ko => "Kraken Mount가 실행되었습니다",
        Lang::Ar => "تم تشغيل Kraken Mount",
        Lang::Nl => "Kraken Mount is gestart",
        Lang::Fi => "Kraken Mount käynnistyi",
        Lang::Sv => "Kraken Mount har startat",
        Lang::Da => "Kraken Mount er startet",
        Lang::No => "Kraken Mount er startet",
        Lang::Pl => "Kraken Mount został uruchomiony",
        Lang::Tr => "Kraken Mount başlatıldı",
        Lang::Cs => "Kraken Mount byl spuštěn",
        Lang::Hu => "Kraken Mount elindult",
        Lang::El => "Kraken Mount ξεκίνησε",
        Lang::Ro => "Kraken Mount a pornit",
        Lang::Th => "Kraken Mount เริ่มทำงานแล้ว",
        Lang::Vi => "Kraken Mount đã khởi động",
        Lang::Id => "Kraken Mount telah dimulai",
        Lang::Uk => "Kraken Mount запущено",
        Lang::ZhHant => "Kraken Mount 已啟動",
    }
}

/// Shut down from the web UI.
pub fn stopped(l: Lang) -> &'static str {
    match l {
        Lang::En => "Kraken Mount stopped",
        Lang::Ru => "Kraken Mount остановлен",
        Lang::Zh => "Kraken Mount 已停止",
        Lang::De => "Kraken Mount wurde beendet",
        Lang::Es => "Kraken Mount se ha detenido",
        Lang::Fr => "Kraken Mount est arrêté",
        Lang::Ja => "Kraken Mount は停止しました",
        Lang::Pt => "O Kraken Mount foi parado",
        Lang::It => "Kraken Mount è stato arrestato",
        Lang::Ko => "Kraken Mount가 중지되었습니다",
        Lang::Ar => "توقّف Kraken Mount",
        Lang::Nl => "Kraken Mount is gestopt",
        Lang::Fi => "Kraken Mount pysäytettiin",
        Lang::Sv => "Kraken Mount har stoppats",
        Lang::Da => "Kraken Mount er stoppet",
        Lang::No => "Kraken Mount er stoppet",
        Lang::Pl => "Kraken Mount został zatrzymany",
        Lang::Tr => "Kraken Mount durduruldu",
        Lang::Cs => "Kraken Mount byl zastaven",
        Lang::Hu => "Kraken Mount leállt",
        Lang::El => "Kraken Mount σταμάτησε",
        Lang::Ro => "Kraken Mount s-a oprit",
        Lang::Th => "Kraken Mount หยุดทำงานแล้ว",
        Lang::Vi => "Kraken Mount đã dừng",
        Lang::Id => "Kraken Mount telah dihentikan",
        Lang::Uk => "Kraken Mount зупинено",
        Lang::ZhHant => "Kraken Mount 已停止",
    }
}

/// The web UI port is taken: an older copy with a game running, or another app.
pub fn port_busy(l: Lang, port: u16) -> String {
    match l {
        Lang::En => format!("Kraken Mount: port {port} busy (an older copy that has a game running, or another app?); not started"),
        Lang::Ru => format!("Kraken Mount: порт {port} занят (старая копия с запущенной игрой или другое приложение?); не запущен"),
        Lang::Zh => format!("Kraken Mount：端口 {port} 已被占用（正在运行游戏的旧版本，或其他应用？）；未启动"),
        Lang::De => format!("Kraken Mount: Port {port} belegt (eine ältere Kopie mit laufendem Spiel oder eine andere App?); nicht gestartet"),
        Lang::Es => format!("Kraken Mount: el puerto {port} está ocupado (¿una copia anterior con un juego en curso u otra aplicación?); no se ha iniciado"),
        Lang::Fr => format!("Kraken Mount\u{202f}: le port {port} est occupé (une ancienne copie avec un jeu en cours, ou une autre application\u{202f}?)\u{202f}; non lancé"),
        Lang::Ja => format!("Kraken Mount：ポート {port} は使用中です（ゲーム実行中の古いコピー、または別のアプリ？）。起動しませんでした"),
        Lang::Pt => format!("Kraken Mount: a porta {port} está ocupada (uma cópia antiga com um jogo em execução ou outro aplicativo?); não foi iniciado"),
        Lang::It => format!("Kraken Mount: la porta {port} è occupata (una copia precedente con un gioco in corso o un'altra app?); non avviato"),
        Lang::Ko => format!("Kraken Mount: 포트 {port}이(가) 사용 중입니다(게임이 실행 중인 이전 사본 또는 다른 앱?). 시작하지 않았습니다"),
        Lang::Ar => format!("Kraken Mount: المنفذ {port} مشغول (نسخة أقدم تشغّل لعبة، أو تطبيق آخر؟)؛ لم يتم التشغيل"),
        Lang::Nl => format!("Kraken Mount: poort {port} is bezet (een oudere kopie met een actief spel, of een andere app?); niet gestart"),
        Lang::Fi => format!("Kraken Mount: portti {port} on varattu (vanhempi kopio, jossa peli on käynnissä, tai toinen sovellus?); ei käynnistetty"),
        Lang::Sv => format!("Kraken Mount: port {port} är upptagen (en äldre kopia med ett spel igång, eller en annan app?); startades inte"),
        Lang::Da => format!("Kraken Mount: port {port} er optaget (en ældre kopi med et spil i gang, eller en anden app?); ikke startet"),
        Lang::No => format!("Kraken Mount: port {port} er opptatt (en eldre kopi med et spill i gang, eller en annen app?); ikke startet"),
        Lang::Pl => format!("Kraken Mount: port {port} jest zajęty (starsza kopia z uruchomioną grą lub inna aplikacja?); nie uruchomiono"),
        Lang::Tr => format!("Kraken Mount: {port} numaralı bağlantı noktası meşgul (oyun çalışan eski bir kopya veya başka bir uygulama?); başlatılmadı"),
        Lang::Cs => format!("Kraken Mount: port {port} je obsazený (starší kopie se spuštěnou hrou, nebo jiná aplikace?); nespuštěno"),
        Lang::Hu => format!("Kraken Mount: a(z) {port} port foglalt (egy régebbi példány fut játékkal, vagy másik alkalmazás?); nem indult el"),
        Lang::El => format!("Kraken Mount: η θύρα {port} είναι κατειλημμένη (παλαιότερο αντίγραφο με παιχνίδι σε εκτέλεση ή άλλη εφαρμογή;); δεν ξεκίνησε"),
        Lang::Ro => format!("Kraken Mount: portul {port} este ocupat (o copie mai veche cu un joc în rulare sau altă aplicație?); nu a pornit"),
        Lang::Th => format!("Kraken Mount: พอร์ต {port} ถูกใช้งานอยู่ (สำเนาเก่าที่กำลังเล่นเกม หรือแอปอื่น?); ไม่ได้เริ่มทำงาน"),
        Lang::Vi => format!("Kraken Mount: cổng {port} đang bận (một bản cũ đang chạy game, hoặc ứng dụng khác?); chưa khởi động"),
        Lang::Id => format!("Kraken Mount: port {port} sedang digunakan (salinan lama dengan game yang berjalan, atau aplikasi lain?); tidak dimulai"),
        Lang::Uk => format!("Kraken Mount: порт {port} зайнятий (стара копія із запущеною грою або інший застосунок?); не запущено"),
        Lang::ZhHant => format!("Kraken Mount：連接埠 {port} 已被占用（正在執行遊戲的舊版本，或其他應用程式？）；未啟動"),
    }
}

/// `/data` free space is below `low_space_gb`.
pub fn low_space(l: Lang, gb: u64) -> String {
    match l {
        Lang::En => format!("Kraken Mount: /data has only {gb} GB free"),
        Lang::Ru => format!("Kraken Mount: на /data свободно всего {gb} ГБ"),
        Lang::Zh => format!("Kraken Mount：/data 仅剩 {gb} GB 可用空间"),
        Lang::De => format!("Kraken Mount: /data hat nur noch {gb} GB frei"),
        Lang::Es => format!("Kraken Mount: /data solo tiene {gb} GB libres"),
        Lang::Fr => format!("Kraken Mount\u{202f}: /data n’a plus que {gb} Go libres"),
        Lang::Ja => format!("Kraken Mount：/data の空き容量は {gb} GB のみです"),
        Lang::Pt => format!("Kraken Mount: /data tem apenas {gb} GB livres"),
        Lang::It => format!("Kraken Mount: /data ha solo {gb} GB liberi"),
        Lang::Ko => format!("Kraken Mount: /data의 여유 공간이 {gb}GB밖에 없습니다"),
        Lang::Ar => format!("Kraken Mount: لا يتوفر في /data سوى {gb} غيغابايت"),
        Lang::Nl => format!("Kraken Mount: /data heeft nog maar {gb} GB vrij"),
        Lang::Fi => format!("Kraken Mount: /data-tilaa on vapaana vain {gb} Gt"),
        Lang::Sv => format!("Kraken Mount: /data har bara {gb} GB ledigt"),
        Lang::Da => format!("Kraken Mount: /data har kun {gb} GB ledig"),
        Lang::No => format!("Kraken Mount: /data har bare {gb} GB ledig"),
        Lang::Pl => format!("Kraken Mount: na /data zostało tylko {gb} GB wolnego miejsca"),
        Lang::Tr => format!("Kraken Mount: /data üzerinde yalnızca {gb} GB boş alan var"),
        Lang::Cs => format!("Kraken Mount: na /data zbývá jen {gb} GB volného místa"),
        Lang::Hu => format!("Kraken Mount: a /data helyén csak {gb} GB szabad"),
        Lang::El => format!("Kraken Mount: το /data έχει μόνο {gb} GB ελεύθερα"),
        Lang::Ro => format!("Kraken Mount: /data are doar {gb} GB liberi"),
        Lang::Th => format!("Kraken Mount: /data เหลือพื้นที่ว่างเพียง {gb} GB"),
        Lang::Vi => format!("Kraken Mount: /data chỉ còn trống {gb} GB"),
        Lang::Id => format!("Kraken Mount: /data hanya memiliki {gb} GB tersisa"),
        Lang::Uk => format!("Kraken Mount: на /data залишилося лише {gb} ГБ вільного місця"),
        Lang::ZhHant => format!("Kraken Mount：/data 僅剩 {gb} GB 可用空間"),
    }
}

/// A data directory can't be created at start-up; `err` is the OS error (English).
pub fn cannot_create(l: Lang, dir: &str, err: &str) -> String {
    match l {
        Lang::En => format!("Kraken Mount: cannot create {dir}: {err}"),
        Lang::Ru => format!("Kraken Mount: не удаётся создать {dir}: {err}"),
        Lang::Zh => format!("Kraken Mount：无法创建 {dir}：{err}"),
        Lang::De => format!("Kraken Mount: {dir} kann nicht erstellt werden: {err}"),
        Lang::Es => format!("Kraken Mount: no se puede crear {dir}: {err}"),
        Lang::Fr => format!("Kraken Mount\u{202f}: impossible de créer {dir}\u{202f}: {err}"),
        Lang::Ja => format!("Kraken Mount：{dir} を作成できません：{err}"),
        Lang::Pt => format!("Kraken Mount: não é possível criar {dir}: {err}"),
        Lang::It => format!("Kraken Mount: impossibile creare {dir}: {err}"),
        Lang::Ko => format!("Kraken Mount: {dir}을(를) 만들 수 없습니다: {err}"),
        Lang::Ar => format!("Kraken Mount: تعذّر إنشاء {dir}: {err}"),
        Lang::Nl => format!("Kraken Mount: kan {dir} niet maken: {err}"),
        Lang::Fi => format!("Kraken Mount: kansiota {dir} ei voi luoda: {err}"),
        Lang::Sv => format!("Kraken Mount: kan inte skapa {dir}: {err}"),
        Lang::Da => format!("Kraken Mount: kan ikke oprette {dir}: {err}"),
        Lang::No => format!("Kraken Mount: kan ikke opprette {dir}: {err}"),
        Lang::Pl => format!("Kraken Mount: nie można utworzyć {dir}: {err}"),
        Lang::Tr => format!("Kraken Mount: {dir} oluşturulamıyor: {err}"),
        Lang::Cs => format!("Kraken Mount: nelze vytvořit {dir}: {err}"),
        Lang::Hu => format!("Kraken Mount: nem hozható létre: {dir}: {err}"),
        Lang::El => format!("Kraken Mount: δεν είναι δυνατή η δημιουργία του {dir}: {err}"),
        Lang::Ro => format!("Kraken Mount: nu se poate crea {dir}: {err}"),
        Lang::Th => format!("Kraken Mount: ไม่สามารถสร้าง {dir}: {err}"),
        Lang::Vi => format!("Kraken Mount: không thể tạo {dir}: {err}"),
        Lang::Id => format!("Kraken Mount: tidak dapat membuat {dir}: {err}"),
        Lang::Uk => format!("Kraken Mount: не вдається створити {dir}: {err}"),
        Lang::ZhHant => format!("Kraken Mount：無法建立 {dir}：{err}"),
    }
}

/// A game was newly registered on the home screen.
pub fn registered(l: Lang, name: &str) -> String {
    match l {
        Lang::En => format!("{name} registered"),
        Lang::Ru => format!("{name}: игра зарегистрирована"),
        Lang::Zh => format!("{name} 已注册"),
        Lang::De => format!("{name} registriert"),
        Lang::Es => format!("{name} registrado"),
        Lang::Fr => format!("{name} enregistré"),
        Lang::Ja => format!("{name} を登録しました"),
        Lang::Pt => format!("{name} registrado"),
        Lang::It => format!("{name} registrato"),
        Lang::Ko => format!("{name} 등록됨"),
        Lang::Ar => format!("تم تسجيل {name}"),
        Lang::Nl => format!("{name} geregistreerd"),
        Lang::Fi => format!("{name} rekisteröity"),
        Lang::Sv => format!("{name} registrerat"),
        Lang::Da => format!("{name} registreret"),
        Lang::No => format!("{name} registrert"),
        Lang::Pl => format!("{name}: zarejestrowano"),
        Lang::Tr => format!("{name} kaydedildi"),
        Lang::Cs => format!("{name}: zaregistrováno"),
        Lang::Hu => format!("{name} regisztrálva"),
        Lang::El => format!("Καταχωρίστηκε: {name}"),
        Lang::Ro => format!("{name} înregistrat"),
        Lang::Th => format!("ลงทะเบียน {name} แล้ว"),
        Lang::Vi => format!("Đã đăng ký {name}"),
        Lang::Id => format!("{name} terdaftar"),
        Lang::Uk => format!("{name}: гру зареєстровано"),
        Lang::ZhHant => format!("{name} 已註冊"),
    }
}

/// `n` games registered by one install call (FW 12+ batch): one toast instead of one per game.
pub fn registered_many(l: Lang, n: usize) -> String {
    match l {
        Lang::En => format!("{n} games registered"),
        Lang::Ru => format!("Зарегистрировано игр: {n}"),
        Lang::Zh => format!("已注册 {n} 款游戏"),
        Lang::De => format!("{n} Spiele registriert"),
        Lang::Es => format!("{n} juegos registrados"),
        Lang::Fr => format!("{n} jeux enregistrés"),
        Lang::Ja => format!("{n} 本のゲームを登録しました"),
        Lang::Pt => format!("{n} jogos registrados"),
        Lang::It => format!("{n} giochi registrati"),
        Lang::Ko => format!("게임 {n}개 등록됨"),
        Lang::Ar => format!("تم تسجيل الألعاب: {n}"),
        Lang::Nl => format!("{n} games geregistreerd"),
        Lang::Fi => format!("{n} peliä rekisteröity"),
        Lang::Sv => format!("{n} spel registrerade"),
        Lang::Da => format!("{n} spil registreret"),
        Lang::No => format!("{n} spill registrert"),
        Lang::Pl => format!("Zarejestrowano gier: {n}"),
        Lang::Tr => format!("{n} oyun kaydedildi"),
        Lang::Cs => format!("Zaregistrováno her: {n}"),
        Lang::Hu => format!("{n} játék regisztrálva"),
        Lang::El => format!("Καταχωρίστηκαν παιχνίδια: {n}"),
        Lang::Ro => format!("{n} jocuri înregistrate"),
        Lang::Th => format!("ลงทะเบียนเกมแล้ว {n} เกม"),
        Lang::Vi => format!("Đã đăng ký {n} game"),
        Lang::Id => format!("{n} game terdaftar"),
        Lang::Uk => format!("Зареєстровано ігор: {n}"),
        Lang::ZhHant => format!("已註冊 {n} 款遊戲"),
    }
}

/// A newer ampr-emu-ng release (`version`, its tag) was downloaded and installed.
pub fn ampr_updated(l: Lang, version: &str) -> String {
    match l {
        Lang::En => format!("ampr-emu-ng {version} installed"),
        Lang::Ru => format!("ampr-emu-ng {version} установлен"),
        Lang::Zh => format!("ampr-emu-ng {version} 已安装"),
        Lang::De => format!("ampr-emu-ng {version} installiert"),
        Lang::Es => format!("ampr-emu-ng {version} instalado"),
        Lang::Fr => format!("ampr-emu-ng {version} installé"),
        Lang::Ja => format!("ampr-emu-ng {version} をインストールしました"),
        Lang::Pt => format!("ampr-emu-ng {version} instalado"),
        Lang::It => format!("ampr-emu-ng {version} installato"),
        Lang::Ko => format!("ampr-emu-ng {version} 설치됨"),
        Lang::Ar => format!("تم تثبيت ampr-emu-ng {version}"),
        Lang::Nl => format!("ampr-emu-ng {version} geïnstalleerd"),
        Lang::Fi => format!("ampr-emu-ng {version} asennettu"),
        Lang::Sv => format!("ampr-emu-ng {version} installerat"),
        Lang::Da => format!("ampr-emu-ng {version} installeret"),
        Lang::No => format!("ampr-emu-ng {version} installert"),
        Lang::Pl => format!("ampr-emu-ng {version} zainstalowany"),
        Lang::Tr => format!("ampr-emu-ng {version} yüklendi"),
        Lang::Cs => format!("ampr-emu-ng {version} nainstalován"),
        Lang::Hu => format!("ampr-emu-ng {version} telepítve"),
        Lang::El => format!("Εγκαταστάθηκε το ampr-emu-ng {version}"),
        Lang::Ro => format!("ampr-emu-ng {version} instalat"),
        Lang::Th => format!("ติดตั้ง ampr-emu-ng {version} แล้ว"),
        Lang::Vi => format!("Đã cài đặt ampr-emu-ng {version}"),
        Lang::Id => format!("ampr-emu-ng {version} terpasang"),
        Lang::Uk => format!("ampr-emu-ng {version} встановлено"),
        Lang::ZhHant => format!("ampr-emu-ng {version} 已安裝"),
    }
}

/// A game moved to another drive or folder (`path`, the new source) was relinked, no rebuild.
pub fn moved(l: Lang, name: &str, path: &str) -> String {
    match l {
        Lang::En => format!("{name} moved to {path}"),
        Lang::Ru => format!("{name}: игра перемещена в {path}"),
        Lang::Zh => format!("{name} 已移动到 {path}"),
        Lang::De => format!("{name} nach {path} verschoben"),
        Lang::Es => format!("{name} movido a {path}"),
        Lang::Fr => format!("{name} déplacé vers {path}"),
        Lang::Ja => format!("{name} を {path} に移動しました"),
        Lang::Pt => format!("{name} movido para {path}"),
        Lang::It => format!("{name} spostato in {path}"),
        Lang::Ko => format!("{name}이(가) {path}(으)로 이동됨"),
        Lang::Ar => format!("تم نقل {name} إلى {path}"),
        Lang::Nl => format!("{name} verplaatst naar {path}"),
        Lang::Fi => format!("{name} siirretty kohteeseen {path}"),
        Lang::Sv => format!("{name} flyttat till {path}"),
        Lang::Da => format!("{name} flyttet til {path}"),
        Lang::No => format!("{name} flyttet til {path}"),
        Lang::Pl => format!("{name}: przeniesiono do {path}"),
        Lang::Tr => format!("{name}, {path} konumuna taşındı"),
        Lang::Cs => format!("{name}: přesunuto do {path}"),
        Lang::Hu => format!("{name} áthelyezve ide: {path}"),
        Lang::El => format!("{name}: μεταφέρθηκε στο {path}"),
        Lang::Ro => format!("{name} mutat în {path}"),
        Lang::Th => format!("ย้าย {name} ไปที่ {path} แล้ว"),
        Lang::Vi => format!("Đã chuyển {name} đến {path}"),
        Lang::Id => format!("{name} dipindahkan ke {path}"),
        Lang::Uk => format!("{name}: гру переміщено до {path}"),
        Lang::ZhHant => format!("{name} 已移動到 {path}"),
    }
}

/// A game's build or registration failed; the error is in kraken.log and the UI.
pub fn failed(l: Lang, name: &str) -> String {
    match l {
        Lang::En => format!("{name}: failed, see the log"),
        Lang::Ru => format!("{name}: ошибка, см. журнал"),
        Lang::Zh => format!("{name}：失败，请查看日志"),
        Lang::De => format!("{name}: fehlgeschlagen, siehe Protokoll"),
        Lang::Es => format!("{name}: error, consulta el registro"),
        Lang::Fr => format!("{name}\u{202f}: échec, voir le journal"),
        Lang::Ja => format!("{name}：失敗しました。ログを確認してください"),
        Lang::Pt => format!("{name}: falhou, veja o log"),
        Lang::It => format!("{name}: non riuscito, vedi il log"),
        Lang::Ko => format!("{name}: 실패했습니다. 로그를 확인하세요"),
        Lang::Ar => format!("{name}: فشل، راجع السجل"),
        Lang::Nl => format!("{name}: mislukt, zie het logboek"),
        Lang::Fi => format!("{name}: epäonnistui, katso loki"),
        Lang::Sv => format!("{name}: misslyckades, se loggen"),
        Lang::Da => format!("{name}: mislykkedes, se loggen"),
        Lang::No => format!("{name}: mislyktes, se loggen"),
        Lang::Pl => format!("{name}: błąd, sprawdź dziennik"),
        Lang::Tr => format!("{name}: başarısız, günlüğe bakın"),
        Lang::Cs => format!("{name}: selhalo, viz protokol"),
        Lang::Hu => format!("{name}: sikertelen, lásd a naplót"),
        Lang::El => format!("{name}: αποτυχία, δείτε το αρχείο καταγραφής"),
        Lang::Ro => format!("{name}: eșuat, vezi jurnalul"),
        Lang::Th => format!("{name}: ล้มเหลว ดูบันทึก"),
        Lang::Vi => format!("{name}: thất bại, xem nhật ký"),
        Lang::Id => format!("{name}: gagal, lihat log"),
        Lang::Uk => format!("{name}: помилка, див. журнал"),
        Lang::ZhHant => format!("{name}：失敗，請查看記錄"),
    }
}

/// The install call for a batch of `n` games failed; each error is in kraken.log and the UI.
pub fn failed_many(l: Lang, n: usize) -> String {
    match l {
        Lang::En => format!("{n} games failed, see the log"),
        Lang::Ru => format!("Ошибка у игр: {n}, см. журнал"),
        Lang::Zh => format!("{n} 款游戏失败，请查看日志"),
        Lang::De => format!("{n} Spiele fehlgeschlagen, siehe Protokoll"),
        Lang::Es => format!("{n} juegos con error, consulta el registro"),
        Lang::Fr => format!("{n} jeux en échec, voir le journal"),
        Lang::Ja => format!("{n} 本のゲームが失敗しました。ログを確認してください"),
        Lang::Pt => format!("{n} jogos falharam, veja o log"),
        Lang::It => format!("{n} giochi non riusciti, vedi il log"),
        Lang::Ko => format!("게임 {n}개 실패. 로그를 확인하세요"),
        Lang::Ar => format!("فشلت الألعاب: {n}، راجع السجل"),
        Lang::Nl => format!("{n} games mislukt, zie het logboek"),
        Lang::Fi => format!("{n} peliä epäonnistui, katso loki"),
        Lang::Sv => format!("{n} spel misslyckades, se loggen"),
        Lang::Da => format!("{n} spil mislykkedes, se loggen"),
        Lang::No => format!("{n} spill mislyktes, se loggen"),
        Lang::Pl => format!("Błąd w grach: {n}, sprawdź dziennik"),
        Lang::Tr => format!("{n} oyun başarısız, günlüğe bakın"),
        Lang::Cs => format!("Selhalo her: {n}, viz protokol"),
        Lang::Hu => format!("{n} játék sikertelen, lásd a naplót"),
        Lang::El => format!("Αποτυχία σε παιχνίδια: {n}, δείτε το αρχείο καταγραφής"),
        Lang::Ro => format!("{n} jocuri eșuate, vezi jurnalul"),
        Lang::Th => format!("เกมล้มเหลว {n} เกม ดูบันทึก"),
        Lang::Vi => format!("{n} game thất bại, xem nhật ký"),
        Lang::Id => format!("{n} game gagal, lihat log"),
        Lang::Uk => format!("Помилка в іграх: {n}, див. журнал"),
        Lang::ZhHant => format!("{n} 款遊戲失敗，請查看記錄"),
    }
}

/// A game's source and cache were deleted from the web UI.
pub fn deleted(l: Lang, name: &str) -> String {
    match l {
        Lang::En => format!("{name} deleted"),
        Lang::Ru => format!("{name}: игра удалена"),
        Lang::Zh => format!("{name} 已删除"),
        Lang::De => format!("{name} gelöscht"),
        Lang::Es => format!("{name} eliminado"),
        Lang::Fr => format!("{name} supprimé"),
        Lang::Ja => format!("{name} を削除しました"),
        Lang::Pt => format!("{name} excluído"),
        Lang::It => format!("{name} eliminato"),
        Lang::Ko => format!("{name} 삭제됨"),
        Lang::Ar => format!("تم حذف {name}"),
        Lang::Nl => format!("{name} verwijderd"),
        Lang::Fi => format!("{name} poistettu"),
        Lang::Sv => format!("{name} borttaget"),
        Lang::Da => format!("{name} slettet"),
        Lang::No => format!("{name} slettet"),
        Lang::Pl => format!("{name}: usunięto"),
        Lang::Tr => format!("{name} silindi"),
        Lang::Cs => format!("{name}: smazáno"),
        Lang::Hu => format!("{name} törölve"),
        Lang::El => format!("Διαγράφηκε: {name}"),
        Lang::Ro => format!("{name} șters"),
        Lang::Th => format!("ลบ {name} แล้ว"),
        Lang::Vi => format!("Đã xóa {name}"),
        Lang::Id => format!("{name} dihapus"),
        Lang::Uk => format!("{name}: гру видалено"),
        Lang::ZhHant => format!("{name} 已刪除"),
    }
}

/// A fake-signed title's sandbox went (or timed out) without its game process and the kstuff probe
/// does not answer (launch.rs).
pub fn kstuff_missing(l: Lang, tid: &str) -> String {
    match l {
        Lang::En => format!("Kraken Mount: {tid} did not start: kstuff is not running"),
        Lang::Ru => format!("Kraken Mount: {tid} не запустилась: kstuff не запущен"),
        Lang::Zh => format!("Kraken Mount：{tid} 未能启动：kstuff 未运行"),
        Lang::De => format!("Kraken Mount: {tid} ist nicht gestartet: kstuff läuft nicht"),
        Lang::Es => format!("Kraken Mount: {tid} no se inició: kstuff no se está ejecutando"),
        Lang::Fr => format!("Kraken Mount : {tid} n'a pas démarré : kstuff n'est pas lancé"),
        Lang::Ja => format!("Kraken Mount: {tid} を起動できませんでした: kstuff が実行されていません"),
        Lang::Pt => format!("Kraken Mount: {tid} não iniciou: o kstuff não está em execução"),
        Lang::It => format!("Kraken Mount: {tid} non si è avviato: kstuff non è in esecuzione"),
        Lang::Ko => format!("Kraken Mount: {tid}이(가) 시작되지 않았습니다: kstuff가 실행 중이 아닙니다"),
        Lang::Ar => format!("Kraken Mount: لم يبدأ {tid}: kstuff لا يعمل"),
        Lang::Nl => format!("Kraken Mount: {tid} is niet gestart: kstuff draait niet"),
        Lang::Fi => format!("Kraken Mount: {tid} ei käynnistynyt: kstuff ei ole käynnissä"),
        Lang::Sv => format!("Kraken Mount: {tid} startade inte: kstuff körs inte"),
        Lang::Da => format!("Kraken Mount: {tid} startede ikke: kstuff kører ikke"),
        Lang::No => format!("Kraken Mount: {tid} startet ikke: kstuff kjører ikke"),
        Lang::Pl => format!("Kraken Mount: {tid} nie uruchomiła się: kstuff nie działa"),
        Lang::Tr => format!("Kraken Mount: {tid} başlamadı: kstuff çalışmıyor"),
        Lang::Cs => format!("Kraken Mount: {tid} se nespustila: kstuff neběží"),
        Lang::Hu => format!("Kraken Mount: {tid} nem indult el: a kstuff nem fut"),
        Lang::El => format!("Kraken Mount: το {tid} δεν ξεκίνησε: το kstuff δεν εκτελείται"),
        Lang::Ro => format!("Kraken Mount: {tid} nu a pornit: kstuff nu rulează"),
        Lang::Th => format!("Kraken Mount: {tid} ไม่เริ่มทำงาน: kstuff ไม่ได้ทำงานอยู่"),
        Lang::Vi => format!("Kraken Mount: {tid} không khởi động: kstuff không chạy"),
        Lang::Id => format!("Kraken Mount: {tid} tidak dimulai: kstuff tidak berjalan"),
        Lang::Uk => format!("Kraken Mount: {tid} не запустилася: kstuff не запущено"),
        Lang::ZhHant => format!("Kraken Mount：{tid} 未能啟動：kstuff 未執行"),
    }
}

/// ShadowMount+ is running (it mounts the same titles): start-up waits for it to stop.
pub fn smp_running(l: Lang) -> &'static str {
    match l {
        Lang::En => "Kraken Mount: ShadowMount+ is running; waiting for it to stop",
        Lang::Ru => "Kraken Mount: запущен ShadowMount+; ожидание его остановки",
        Lang::Zh => "Kraken Mount：ShadowMount+ 正在运行，正在等待其停止",
        Lang::De => "Kraken Mount: ShadowMount+ läuft; warte, bis es beendet wird",
        Lang::Es => "Kraken Mount: ShadowMount+ está en ejecución; esperando a que se detenga",
        Lang::Fr => "Kraken Mount : ShadowMount+ est en cours d'exécution ; en attente de son arrêt",
        Lang::Ja => "Kraken Mount: ShadowMount+ が実行中です。停止を待っています",
        Lang::Pt => "Kraken Mount: o ShadowMount+ está em execução; aguardando que ele pare",
        Lang::It => "Kraken Mount: ShadowMount+ è in esecuzione; in attesa che si arresti",
        Lang::Ko => "Kraken Mount: ShadowMount+가 실행 중입니다. 종료될 때까지 기다리는 중입니다",
        Lang::Ar => "Kraken Mount: ShadowMount+ قيد التشغيل؛ جارٍ انتظار إيقافه",
        Lang::Nl => "Kraken Mount: ShadowMount+ is actief; wacht tot het stopt",
        Lang::Fi => "Kraken Mount: ShadowMount+ on käynnissä; odotetaan sen pysähtymistä",
        Lang::Sv => "Kraken Mount: ShadowMount+ körs; väntar på att det ska stoppas",
        Lang::Da => "Kraken Mount: ShadowMount+ kører; venter på, at det stopper",
        Lang::No => "Kraken Mount: ShadowMount+ kjører; venter på at det stopper",
        Lang::Pl => "Kraken Mount: ShadowMount+ działa; czekam na jego zatrzymanie",
        Lang::Tr => "Kraken Mount: ShadowMount+ çalışıyor; durması bekleniyor",
        Lang::Cs => "Kraken Mount: ShadowMount+ běží; čeká se na jeho zastavení",
        Lang::Hu => "Kraken Mount: a ShadowMount+ fut; várakozás a leállására",
        Lang::El => "Kraken Mount: το ShadowMount+ εκτελείται· αναμονή για τον τερματισμό του",
        Lang::Ro => "Kraken Mount: ShadowMount+ rulează; se așteaptă oprirea lui",
        Lang::Th => "Kraken Mount: ShadowMount+ กำลังทำงาน; กำลังรอให้หยุด",
        Lang::Vi => "Kraken Mount: ShadowMount+ đang chạy; đang chờ nó dừng",
        Lang::Id => "Kraken Mount: ShadowMount+ sedang berjalan; menunggu hingga berhenti",
        Lang::Uk => "Kraken Mount: запущено ShadowMount+; очікування його зупинки",
        Lang::ZhHant => "Kraken Mount：ShadowMount+ 正在執行，正在等待其停止",
    }
}
