//! Toast texts in the console's language (as ps5-dump-forge notice.rs); English when it can't be
//! read. "Martos Loader" and arguments (names, sizes, paths) stay untranslated.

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
    /// `SCE_SYSTEM_PARAM_LANG_*`; regional variants share one text (pt: Brazil), unknown = English.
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

/// The console's language now (read per toast); English when it can't be read.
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

/// param.json `localizedParameters` tags by `SCE_SYSTEM_PARAM_LANG_*` (SMP sm_l10n.c order).
const TITLE_TAGS: [&str; 31] = [
    "ja-JP", "en-US", "fr-FR", "es-ES", "de-DE", "it-IT", "nl-NL", "pt-PT", "ru-RU", "ko-KR",
    "zh-Hant", "zh-Hans", "fi-FI", "sv-SE", "da-DK", "no-NO", "pl-PL", "pt-BR", "en-GB", "tr-TR",
    "es-419", "ar-AE", "fr-CA", "cs-CZ", "hu-HU", "el-GR", "ro-RO", "th-TH", "vi-VN", "id-ID",
    "uk-UA",
];

/// The console language's `localizedParameters` tag; en-US when it can't be read.
pub fn title_tag() -> &'static str {
    console_code().and_then(|c| TITLE_TAGS.get(usize::try_from(c).ok()?)).copied().unwrap_or("en-US")
}

/// The payload is up and serving the web UI.
pub fn started(l: Lang) -> &'static str {
    match l {
        Lang::En => "Martos Loader started",
        Lang::Ru => "Martos Loader запущен",
        Lang::Zh => "Martos Loader 已启动",
        Lang::De => "Martos Loader wurde gestartet",
        Lang::Es => "Martos Loader se ha iniciado",
        Lang::Fr => "Martos Loader est lancé",
        Lang::Ja => "Martos Loader を起動しました",
        Lang::Pt => "O Martos Loader foi iniciado",
        Lang::It => "Martos Loader è stato avviato",
        Lang::Ko => "Martos Loader가 실행되었습니다",
        Lang::Ar => "تم تشغيل Martos Loader",
        Lang::Nl => "Martos Loader is gestart",
        Lang::Fi => "Martos Loader käynnistyi",
        Lang::Sv => "Martos Loader har startat",
        Lang::Da => "Martos Loader er startet",
        Lang::No => "Martos Loader er startet",
        Lang::Pl => "Martos Loader został uruchomiony",
        Lang::Tr => "Martos Loader başlatıldı",
        Lang::Cs => "Martos Loader byl spuštěn",
        Lang::Hu => "Martos Loader elindult",
        Lang::El => "Martos Loader ξεκίνησε",
        Lang::Ro => "Martos Loader a pornit",
        Lang::Th => "Martos Loader เริ่มทำงานแล้ว",
        Lang::Vi => "Martos Loader đã khởi động",
        Lang::Id => "Martos Loader telah dimulai",
        Lang::Uk => "Martos Loader запущено",
        Lang::ZhHant => "Martos Loader 已啟動",
    }
}

/// Shut down from the web UI.
pub fn stopped(l: Lang) -> &'static str {
    match l {
        Lang::En => "Martos Loader stopped",
        Lang::Ru => "Martos Loader остановлен",
        Lang::Zh => "Martos Loader 已停止",
        Lang::De => "Martos Loader wurde beendet",
        Lang::Es => "Martos Loader se ha detenido",
        Lang::Fr => "Martos Loader est arrêté",
        Lang::Ja => "Martos Loader は停止しました",
        Lang::Pt => "O Martos Loader foi parado",
        Lang::It => "Martos Loader è stato arrestato",
        Lang::Ko => "Martos Loader가 중지되었습니다",
        Lang::Ar => "توقّف Martos Loader",
        Lang::Nl => "Martos Loader is gestopt",
        Lang::Fi => "Martos Loader pysäytettiin",
        Lang::Sv => "Martos Loader har stoppats",
        Lang::Da => "Martos Loader er stoppet",
        Lang::No => "Martos Loader er stoppet",
        Lang::Pl => "Martos Loader został zatrzymany",
        Lang::Tr => "Martos Loader durduruldu",
        Lang::Cs => "Martos Loader byl zastaven",
        Lang::Hu => "Martos Loader leállt",
        Lang::El => "Martos Loader σταμάτησε",
        Lang::Ro => "Martos Loader s-a oprit",
        Lang::Th => "Martos Loader หยุดทำงานแล้ว",
        Lang::Vi => "Martos Loader đã dừng",
        Lang::Id => "Martos Loader telah dihentikan",
        Lang::Uk => "Martos Loader зупинено",
        Lang::ZhHant => "Martos Loader 已停止",
    }
}

/// The web UI port is taken: an older copy with a game running, or another app.
pub fn port_busy(l: Lang, port: u16) -> String {
    match l {
        Lang::En => format!("Martos Loader: port {port} busy (an older copy that has a game running, or another app?); not started"),
        Lang::Ru => format!("Martos Loader: порт {port} занят (старая копия с запущенной игрой или другое приложение?); не запущен"),
        Lang::Zh => format!("Martos Loader：端口 {port} 已被占用（正在运行游戏的旧版本，或其他应用？）；未启动"),
        Lang::De => format!("Martos Loader: Port {port} belegt (eine ältere Kopie mit laufendem Spiel oder eine andere App?); nicht gestartet"),
        Lang::Es => format!("Martos Loader: el puerto {port} está ocupado (¿una copia anterior con un juego en curso u otra aplicación?); no se ha iniciado"),
        Lang::Fr => format!("Martos Loader\u{202f}: le port {port} est occupé (une ancienne copie avec un jeu en cours, ou une autre application\u{202f}?)\u{202f}; non lancé"),
        Lang::Ja => format!("Martos Loader：ポート {port} は使用中です（ゲーム実行中の古いコピー、または別のアプリ？）。起動しませんでした"),
        Lang::Pt => format!("Martos Loader: a porta {port} está ocupada (uma cópia antiga com um jogo em execução ou outro aplicativo?); não foi iniciado"),
        Lang::It => format!("Martos Loader: la porta {port} è occupata (una copia precedente con un gioco in corso o un'altra app?); non avviato"),
        Lang::Ko => format!("Martos Loader: 포트 {port}이(가) 사용 중입니다(게임이 실행 중인 이전 사본 또는 다른 앱?). 시작하지 않았습니다"),
        Lang::Ar => format!("Martos Loader: المنفذ {port} مشغول (نسخة أقدم تشغّل لعبة، أو تطبيق آخر؟)؛ لم يتم التشغيل"),
        Lang::Nl => format!("Martos Loader: poort {port} is bezet (een oudere kopie met een actief spel, of een andere app?); niet gestart"),
        Lang::Fi => format!("Martos Loader: portti {port} on varattu (vanhempi kopio, jossa peli on käynnissä, tai toinen sovellus?); ei käynnistetty"),
        Lang::Sv => format!("Martos Loader: port {port} är upptagen (en äldre kopia med ett spel igång, eller en annan app?); startades inte"),
        Lang::Da => format!("Martos Loader: port {port} er optaget (en ældre kopi med et spil i gang, eller en anden app?); ikke startet"),
        Lang::No => format!("Martos Loader: port {port} er opptatt (en eldre kopi med et spill i gang, eller en annen app?); ikke startet"),
        Lang::Pl => format!("Martos Loader: port {port} jest zajęty (starsza kopia z uruchomioną grą lub inna aplikacja?); nie uruchomiono"),
        Lang::Tr => format!("Martos Loader: {port} numaralı bağlantı noktası meşgul (oyun çalışan eski bir kopya veya başka bir uygulama?); başlatılmadı"),
        Lang::Cs => format!("Martos Loader: port {port} je obsazený (starší kopie se spuštěnou hrou, nebo jiná aplikace?); nespuštěno"),
        Lang::Hu => format!("Martos Loader: a(z) {port} port foglalt (egy régebbi példány fut játékkal, vagy másik alkalmazás?); nem indult el"),
        Lang::El => format!("Martos Loader: η θύρα {port} είναι κατειλημμένη (παλαιότερο αντίγραφο με παιχνίδι σε εκτέλεση ή άλλη εφαρμογή;); δεν ξεκίνησε"),
        Lang::Ro => format!("Martos Loader: portul {port} este ocupat (o copie mai veche cu un joc în rulare sau altă aplicație?); nu a pornit"),
        Lang::Th => format!("Martos Loader: พอร์ต {port} ถูกใช้งานอยู่ (สำเนาเก่าที่กำลังเล่นเกม หรือแอปอื่น?); ไม่ได้เริ่มทำงาน"),
        Lang::Vi => format!("Martos Loader: cổng {port} đang bận (một bản cũ đang chạy game, hoặc ứng dụng khác?); chưa khởi động"),
        Lang::Id => format!("Martos Loader: port {port} sedang digunakan (salinan lama dengan game yang berjalan, atau aplikasi lain?); tidak dimulai"),
        Lang::Uk => format!("Martos Loader: порт {port} зайнятий (стара копія із запущеною грою або інший застосунок?); не запущено"),
        Lang::ZhHant => format!("Martos Loader：連接埠 {port} 已被占用（正在執行遊戲的舊版本，或其他應用程式？）；未啟動"),
    }
}

/// `/data` free space is below `low_space_gb`.
pub fn low_space(l: Lang, gb: u64) -> String {
    match l {
        Lang::En => format!("Martos Loader: /data has only {gb} GB free"),
        Lang::Ru => format!("Martos Loader: на /data свободно всего {gb} ГБ"),
        Lang::Zh => format!("Martos Loader：/data 仅剩 {gb} GB 可用空间"),
        Lang::De => format!("Martos Loader: /data hat nur noch {gb} GB frei"),
        Lang::Es => format!("Martos Loader: /data solo tiene {gb} GB libres"),
        Lang::Fr => format!("Martos Loader\u{202f}: /data n’a plus que {gb} Go libres"),
        Lang::Ja => format!("Martos Loader：/data の空き容量は {gb} GB のみです"),
        Lang::Pt => format!("Martos Loader: /data tem apenas {gb} GB livres"),
        Lang::It => format!("Martos Loader: /data ha solo {gb} GB liberi"),
        Lang::Ko => format!("Martos Loader: /data의 여유 공간이 {gb}GB밖에 없습니다"),
        Lang::Ar => format!("Martos Loader: لا يتوفر في /data سوى {gb} غيغابايت"),
        Lang::Nl => format!("Martos Loader: /data heeft nog maar {gb} GB vrij"),
        Lang::Fi => format!("Martos Loader: /data-tilaa on vapaana vain {gb} Gt"),
        Lang::Sv => format!("Martos Loader: /data har bara {gb} GB ledigt"),
        Lang::Da => format!("Martos Loader: /data har kun {gb} GB ledig"),
        Lang::No => format!("Martos Loader: /data har bare {gb} GB ledig"),
        Lang::Pl => format!("Martos Loader: na /data zostało tylko {gb} GB wolnego miejsca"),
        Lang::Tr => format!("Martos Loader: /data üzerinde yalnızca {gb} GB boş alan var"),
        Lang::Cs => format!("Martos Loader: na /data zbývá jen {gb} GB volného místa"),
        Lang::Hu => format!("Martos Loader: a /data helyén csak {gb} GB szabad"),
        Lang::El => format!("Martos Loader: το /data έχει μόνο {gb} GB ελεύθερα"),
        Lang::Ro => format!("Martos Loader: /data are doar {gb} GB liberi"),
        Lang::Th => format!("Martos Loader: /data เหลือพื้นที่ว่างเพียง {gb} GB"),
        Lang::Vi => format!("Martos Loader: /data chỉ còn trống {gb} GB"),
        Lang::Id => format!("Martos Loader: /data hanya memiliki {gb} GB tersisa"),
        Lang::Uk => format!("Martos Loader: на /data залишилося лише {gb} ГБ вільного місця"),
        Lang::ZhHant => format!("Martos Loader：/data 僅剩 {gb} GB 可用空間"),
    }
}

/// A data directory can't be created at start-up; `err` is the OS error (English).
pub fn cannot_create(l: Lang, dir: &str, err: &str) -> String {
    match l {
        Lang::En => format!("Martos Loader: cannot create {dir}: {err}"),
        Lang::Ru => format!("Martos Loader: не удаётся создать {dir}: {err}"),
        Lang::Zh => format!("Martos Loader：无法创建 {dir}：{err}"),
        Lang::De => format!("Martos Loader: {dir} kann nicht erstellt werden: {err}"),
        Lang::Es => format!("Martos Loader: no se puede crear {dir}: {err}"),
        Lang::Fr => format!("Martos Loader\u{202f}: impossible de créer {dir}\u{202f}: {err}"),
        Lang::Ja => format!("Martos Loader：{dir} を作成できません：{err}"),
        Lang::Pt => format!("Martos Loader: não é possível criar {dir}: {err}"),
        Lang::It => format!("Martos Loader: impossibile creare {dir}: {err}"),
        Lang::Ko => format!("Martos Loader: {dir}을(를) 만들 수 없습니다: {err}"),
        Lang::Ar => format!("Martos Loader: تعذّر إنشاء {dir}: {err}"),
        Lang::Nl => format!("Martos Loader: kan {dir} niet maken: {err}"),
        Lang::Fi => format!("Martos Loader: kansiota {dir} ei voi luoda: {err}"),
        Lang::Sv => format!("Martos Loader: kan inte skapa {dir}: {err}"),
        Lang::Da => format!("Martos Loader: kan ikke oprette {dir}: {err}"),
        Lang::No => format!("Martos Loader: kan ikke opprette {dir}: {err}"),
        Lang::Pl => format!("Martos Loader: nie można utworzyć {dir}: {err}"),
        Lang::Tr => format!("Martos Loader: {dir} oluşturulamıyor: {err}"),
        Lang::Cs => format!("Martos Loader: nelze vytvořit {dir}: {err}"),
        Lang::Hu => format!("Martos Loader: nem hozható létre: {dir}: {err}"),
        Lang::El => format!("Martos Loader: δεν είναι δυνατή η δημιουργία του {dir}: {err}"),
        Lang::Ro => format!("Martos Loader: nu se poate crea {dir}: {err}"),
        Lang::Th => format!("Martos Loader: ไม่สามารถสร้าง {dir}: {err}"),
        Lang::Vi => format!("Martos Loader: không thể tạo {dir}: {err}"),
        Lang::Id => format!("Martos Loader: tidak dapat membuat {dir}: {err}"),
        Lang::Uk => format!("Martos Loader: не вдається створити {dir}: {err}"),
        Lang::ZhHant => format!("Martos Loader：無法建立 {dir}：{err}"),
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
        Lang::En => format!("Martos Loader: {tid} did not start: kstuff is not running"),
        Lang::Ru => format!("Martos Loader: {tid} не запустилась: kstuff не запущен"),
        Lang::Zh => format!("Martos Loader：{tid} 未能启动：kstuff 未运行"),
        Lang::De => format!("Martos Loader: {tid} ist nicht gestartet: kstuff läuft nicht"),
        Lang::Es => format!("Martos Loader: {tid} no se inició: kstuff no se está ejecutando"),
        Lang::Fr => format!("Martos Loader : {tid} n'a pas démarré : kstuff n'est pas lancé"),
        Lang::Ja => format!("Martos Loader: {tid} を起動できませんでした: kstuff が実行されていません"),
        Lang::Pt => format!("Martos Loader: {tid} não iniciou: o kstuff não está em execução"),
        Lang::It => format!("Martos Loader: {tid} non si è avviato: kstuff non è in esecuzione"),
        Lang::Ko => format!("Martos Loader: {tid}이(가) 시작되지 않았습니다: kstuff가 실행 중이 아닙니다"),
        Lang::Ar => format!("Martos Loader: لم يبدأ {tid}: kstuff لا يعمل"),
        Lang::Nl => format!("Martos Loader: {tid} is niet gestart: kstuff draait niet"),
        Lang::Fi => format!("Martos Loader: {tid} ei käynnistynyt: kstuff ei ole käynnissä"),
        Lang::Sv => format!("Martos Loader: {tid} startade inte: kstuff körs inte"),
        Lang::Da => format!("Martos Loader: {tid} startede ikke: kstuff kører ikke"),
        Lang::No => format!("Martos Loader: {tid} startet ikke: kstuff kjører ikke"),
        Lang::Pl => format!("Martos Loader: {tid} nie uruchomiła się: kstuff nie działa"),
        Lang::Tr => format!("Martos Loader: {tid} başlamadı: kstuff çalışmıyor"),
        Lang::Cs => format!("Martos Loader: {tid} se nespustila: kstuff neběží"),
        Lang::Hu => format!("Martos Loader: {tid} nem indult el: a kstuff nem fut"),
        Lang::El => format!("Martos Loader: το {tid} δεν ξεκίνησε: το kstuff δεν εκτελείται"),
        Lang::Ro => format!("Martos Loader: {tid} nu a pornit: kstuff nu rulează"),
        Lang::Th => format!("Martos Loader: {tid} ไม่เริ่มทำงาน: kstuff ไม่ได้ทำงานอยู่"),
        Lang::Vi => format!("Martos Loader: {tid} không khởi động: kstuff không chạy"),
        Lang::Id => format!("Martos Loader: {tid} tidak dimulai: kstuff tidak berjalan"),
        Lang::Uk => format!("Martos Loader: {tid} не запустилася: kstuff не запущено"),
        Lang::ZhHant => format!("Martos Loader：{tid} 未能啟動：kstuff 未執行"),
    }
}

/// ShadowMount+ is running (it mounts the same titles): start-up waits for it to stop.
pub fn smp_running(l: Lang) -> &'static str {
    match l {
        Lang::En => "Martos Loader: ShadowMount+ is running; waiting for it to stop",
        Lang::Ru => "Martos Loader: запущен ShadowMount+; ожидание его остановки",
        Lang::Zh => "Martos Loader：ShadowMount+ 正在运行，正在等待其停止",
        Lang::De => "Martos Loader: ShadowMount+ läuft; warte, bis es beendet wird",
        Lang::Es => "Martos Loader: ShadowMount+ está en ejecución; esperando a que se detenga",
        Lang::Fr => "Martos Loader : ShadowMount+ est en cours d'exécution ; en attente de son arrêt",
        Lang::Ja => "Martos Loader: ShadowMount+ が実行中です。停止を待っています",
        Lang::Pt => "Martos Loader: o ShadowMount+ está em execução; aguardando que ele pare",
        Lang::It => "Martos Loader: ShadowMount+ è in esecuzione; in attesa che si arresti",
        Lang::Ko => "Martos Loader: ShadowMount+가 실행 중입니다. 종료될 때까지 기다리는 중입니다",
        Lang::Ar => "Martos Loader: ShadowMount+ قيد التشغيل؛ جارٍ انتظار إيقافه",
        Lang::Nl => "Martos Loader: ShadowMount+ is actief; wacht tot het stopt",
        Lang::Fi => "Martos Loader: ShadowMount+ on käynnissä; odotetaan sen pysähtymistä",
        Lang::Sv => "Martos Loader: ShadowMount+ körs; väntar på att det ska stoppas",
        Lang::Da => "Martos Loader: ShadowMount+ kører; venter på, at det stopper",
        Lang::No => "Martos Loader: ShadowMount+ kjører; venter på at det stopper",
        Lang::Pl => "Martos Loader: ShadowMount+ działa; czekam na jego zatrzymanie",
        Lang::Tr => "Martos Loader: ShadowMount+ çalışıyor; durması bekleniyor",
        Lang::Cs => "Martos Loader: ShadowMount+ běží; čeká se na jeho zastavení",
        Lang::Hu => "Martos Loader: a ShadowMount+ fut; várakozás a leállására",
        Lang::El => "Martos Loader: το ShadowMount+ εκτελείται· αναμονή για τον τερματισμό του",
        Lang::Ro => "Martos Loader: ShadowMount+ rulează; se așteaptă oprirea lui",
        Lang::Th => "Martos Loader: ShadowMount+ กำลังทำงาน; กำลังรอให้หยุด",
        Lang::Vi => "Martos Loader: ShadowMount+ đang chạy; đang chờ nó dừng",
        Lang::Id => "Martos Loader: ShadowMount+ sedang berjalan; menunggu hingga berhenti",
        Lang::Uk => "Martos Loader: запущено ShadowMount+; очікування його зупинки",
        Lang::ZhHant => "Martos Loader：ShadowMount+ 正在執行，正在等待其停止",
    }
}
