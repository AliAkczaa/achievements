//! The mod's own words in each language, and which language to use.
//!
//! The language is `language` in the mod's `config.ini`, or with `auto` the system's display
//! languages, which the game itself follows under larp, or English.

use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
    Uk,
    De,
    Fr,
    Es,
    It,
    Pl,
    PtBr,
    Tr,
    ZhCn,
    ZhTw,
}

pub const ALL: [Lang; 12] = [
    Lang::En,
    Lang::Ru,
    Lang::Uk,
    Lang::De,
    Lang::Fr,
    Lang::Es,
    Lang::It,
    Lang::Pl,
    Lang::PtBr,
    Lang::Tr,
    Lang::ZhCn,
    Lang::ZhTw,
];

impl Lang {
    /// The tag the content pack's files are named by (`names.<tag>.tsv`).
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Uk => "uk",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::It => "it",
            Lang::Pl => "pl",
            Lang::PtBr => "pt-BR",
            Lang::Tr => "tr",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    /// A tag as Windows or larp writes it (`ru-RU`, `pt_BR`, `zh-Hant-TW`, `uk`), if it is one
    /// of ours.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let t = tag.trim().replace('_', "-").to_ascii_lowercase();
        if t.is_empty() {
            return None;
        }
        let primary = t.split('-').next().unwrap_or("");
        Some(match primary {
            "en" => Lang::En,
            "ru" => Lang::Ru,
            "uk" | "ua" => Lang::Uk,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "es" => Lang::Es,
            "it" => Lang::It,
            "pl" => Lang::Pl,
            "pt" => Lang::PtBr,
            "tr" => Lang::Tr,
            "zh" => {
                if t.contains("hant") || t.contains("-tw") || t.contains("-hk") || t.contains("-mo")
                {
                    Lang::ZhTw
                } else {
                    Lang::ZhCn
                }
            }
            _ => return None,
        })
    }
}

/// An explicit choice: a tag we know, not `auto`/`system`/empty.
fn explicit(v: Option<&str>) -> Option<Lang> {
    let v = v?.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("auto") || v.eq_ignore_ascii_case("system") {
        return None;
    }
    Lang::from_tag(v)
}

/// Picks the language: the mod's setting, then Windows' languages in preference order (the
/// game follows Windows too), then English.
pub fn choose(mod_setting: Option<&str>, system: &[String]) -> Lang {
    explicit(mod_setting)
        .or_else(|| system.iter().find_map(|t| Lang::from_tag(t)))
        .unwrap_or(Lang::En)
}

/// Every piece of text the mod shows.
pub struct Words {
    pub title: &'static str,
    pub unlocked_toast: &'static str,
    /// "{n} of {m}"
    pub n_of_m: &'static str,
    pub all: &'static str,
    pub unlocked: &'static str,
    pub locked: &'static str,
    pub hidden_name: &'static str,
    pub hidden_desc: &'static str,
    pub hidden_group: &'static str,
    pub hidden_group_desc: &'static str,
    /// "Achievement {n}" when the content pack has no name for it
    pub numbered: &'static str,
    pub empty: &'static str,
    pub hint_close: &'static str,
    pub hint_pages: &'static str,
    pub hint_filter: &'static str,
    pub hint_select: &'static str,
    /// "Page {n} / {m}"
    pub page: &'static str,
    pub no_pack: &'static str,
}

/// Localized detail, credits, and completion-activity text is embedded as key/value TSV.
/// These are project community translations, not official game/platform localizations.
const LOCALIZED_TEXT: [(&str, &str); 10] = [
    ("ru", include_str!("../pack/locales/ru.tsv")),
    ("uk", include_str!("../pack/locales/uk.tsv")),
    ("de", include_str!("../pack/locales/de.tsv")),
    ("fr", include_str!("../pack/locales/fr.tsv")),
    ("es", include_str!("../pack/locales/es.tsv")),
    ("it", include_str!("../pack/locales/it.tsv")),
    ("pt-BR", include_str!("../pack/locales/pt-BR.tsv")),
    ("tr", include_str!("../pack/locales/tr.tsv")),
    ("zh-CN", include_str!("../pack/locales/zh-CN.tsv")),
    ("zh-TW", include_str!("../pack/locales/zh-TW.tsv")),
];

const ACTIVITY_KEYS: [&str; 35] = [
    "activity.0",
    "activity.1",
    "activity.2",
    "activity.3",
    "activity.4",
    "activity.5",
    "activity.6",
    "activity.7",
    "activity.8",
    "activity.9",
    "activity.10",
    "activity.11",
    "activity.12",
    "activity.13",
    "activity.14",
    "activity.15",
    "activity.16",
    "activity.17",
    "activity.18",
    "activity.19",
    "activity.20",
    "activity.21",
    "activity.22",
    "activity.23",
    "activity.24",
    "activity.25",
    "activity.26",
    "activity.27",
    "activity.28",
    "activity.29",
    "activity.30",
    "activity.31",
    "activity.32",
    "activity.33",
    "activity.34",
];

static LOCALIZED_TEXT_MAP: OnceLock<HashMap<&'static str, HashMap<&'static str, &'static str>>> =
    OnceLock::new();

fn localized_text_map() -> &'static HashMap<&'static str, HashMap<&'static str, &'static str>> {
    LOCALIZED_TEXT_MAP.get_or_init(|| {
        let mut all = HashMap::new();
        for (tag, source) in LOCALIZED_TEXT {
            let mut rows = HashMap::new();
            for line in source
                .lines()
                .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
            {
                if let Some((key, value)) = line.split_once('\t') {
                    rows.entry(key).or_insert(value);
                }
            }
            all.insert(tag, rows);
        }
        all
    })
}

/// Returns a static string from an embedded locale bundle, if that key has a translation.
pub fn localized_text(lang: Lang, key: &str) -> Option<&'static str> {
    localized_text_map().get(lang.tag())?.get(key).copied()
}

/// Extended-stat labels share the embedded key/value locale mechanism with detail and checklist
/// text. This separate bundle keeps the existing fixed-size locale integrity check unchanged.
static EXTENDED_TEXT: OnceLock<HashMap<(&'static str, &'static str), &'static str>> =
    OnceLock::new();

pub fn extended_text(lang: Lang, key: &str) -> Option<&'static str> {
    let rows = EXTENDED_TEXT.get_or_init(|| {
        let sources = [
            ("en", include_str!("../pack/locales/stats.en.tsv")),
            ("pl", include_str!("../pack/locales/stats.pl.tsv")),
            ("ru", include_str!("../pack/locales/stats.ru.tsv")),
            ("uk", include_str!("../pack/locales/stats.uk.tsv")),
            ("de", include_str!("../pack/locales/stats.de.tsv")),
            ("fr", include_str!("../pack/locales/stats.fr.tsv")),
            ("es", include_str!("../pack/locales/stats.es.tsv")),
            ("it", include_str!("../pack/locales/stats.it.tsv")),
            ("pt-BR", include_str!("../pack/locales/stats.pt-BR.tsv")),
            ("tr", include_str!("../pack/locales/stats.tr.tsv")),
            ("zh-CN", include_str!("../pack/locales/stats.zh-CN.tsv")),
            ("zh-TW", include_str!("../pack/locales/stats.zh-TW.tsv")),
        ];
        let mut all = HashMap::new();
        for (locale, source) in sources {
            for line in source
                .lines()
                .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
            {
                if let Some((id, value)) = line.split_once('\t') {
                    all.insert((locale, id), value);
                }
            }
        }
        all
    });
    rows.get(&(lang.tag(), key)).copied()
}

pub fn activity_label(lang: Lang, index: usize) -> Option<&'static str> {
    let item = crate::stats::CHECKLIST.get(index)?;
    match lang {
        Lang::En => Some(item.label_en),
        Lang::Pl => Some(item.label_pl),
        _ => localized_text(lang, ACTIVITY_KEYS.get(index)?),
    }
}

/// New detail/control strings preserve their existing English and Polish source text. Other
/// configured languages use their embedded project community translation with English fallback.
#[derive(Clone, Copy)]
pub struct DetailWords {
    pub details_title: &'static str,
    pub unlock_condition: &'static str,
    pub status: &'static str,
    pub unlocked: &'static str,
    pub in_progress: &'static str,
    pub locked: &'static str,
    pub secret: &'static str,
    pub progress: &'static str,
    pub score: &'static str,
    pub originally_secret: &'static str,
    pub date_unknown: &'static str,
    pub first_detected: &'static str,
    pub first_detected_short: &'static str,
    pub detected_time_note: &'static str,
    pub visible_positions: &'static str,
    pub action_details: &'static str,
    pub action_reveal: &'static str,
    pub action_expand: &'static str,
    pub action_collapse: &'static str,
    pub action_hide_spoiler: &'static str,
    pub action_back: &'static str,
    pub action_scroll: &'static str,
    pub action_filter: &'static str,
    pub action_toggle_overlay: &'static str,
    pub action_close_overlay: &'static str,
}

static DETAIL_EN: DetailWords = DetailWords {
    details_title: "Achievement details",
    unlock_condition: "Unlock condition",
    status: "Status",
    unlocked: "Unlocked",
    in_progress: "In progress",
    locked: "Locked",
    secret: "Hidden secret",
    progress: "Progress",
    score: "Gamerscore",
    originally_secret: "Originally hidden",
    date_unknown: "Recovered — unlock date unknown",
    first_detected: "First observed by the mod (local time)",
    first_detected_short: "Seen",
    detected_time_note: "Detection time; the actual unlock time may differ",
    visible_positions: "Visible: {start}–{end} of {total} positions",
    action_details: "Details",
    action_reveal: "Reveal",
    action_expand: "Expand",
    action_collapse: "Collapse",
    action_hide_spoiler: "Hide spoiler",
    action_back: "Back",
    action_scroll: "Scroll",
    action_filter: "Change tabs",
    action_toggle_overlay: "Toggle overlay",
    action_close_overlay: "Close",
};

static DETAIL_PL: DetailWords = DetailWords {
    details_title: "Szczegóły osiągnięcia",
    unlock_condition: "Warunek odblokowania",
    status: "Status",
    unlocked: "Odblokowane",
    in_progress: "W trakcie",
    locked: "Zablokowane",
    secret: "Ukryte osiągnięcie",
    progress: "Postęp",
    score: "Gamerscore",
    originally_secret: "Pierwotnie ukryte",
    date_unknown: "Osiągnięcie odzyskane — data odblokowania nieznana",
    first_detected: "Pierwsze wykrycie przez mod (czas lokalny)",
    first_detected_short: "Wykryto",
    detected_time_note: "Czas wykrycia; rzeczywista chwila zdobycia może być inna",
    visible_positions: "Widoczne: {start}–{end} z {total} pozycji",
    action_details: "Szczegóły",
    action_reveal: "Ujawnij",
    action_expand: "Rozwiń",
    action_collapse: "Zwiń",
    action_hide_spoiler: "Ukryj spoiler",
    action_back: "Wróć",
    action_scroll: "Przewiń",
    action_filter: "Zmień zakładkę",
    action_toggle_overlay: "Przełącz overlay",
    action_close_overlay: "Zamknij",
};

pub fn detail_words(lang: Lang) -> DetailWords {
    if lang == Lang::Pl {
        return DETAIL_PL;
    }
    if lang == Lang::En {
        return DETAIL_EN;
    }
    let t = |key, fallback| localized_text(lang, key).unwrap_or(fallback);
    DetailWords {
        details_title: t("detail_title", DETAIL_EN.details_title),
        unlock_condition: t("unlock_condition", DETAIL_EN.unlock_condition),
        status: t("status", DETAIL_EN.status),
        unlocked: t("unlocked", DETAIL_EN.unlocked),
        in_progress: t("in_progress", DETAIL_EN.in_progress),
        locked: t("locked", DETAIL_EN.locked),
        secret: t("secret", DETAIL_EN.secret),
        progress: t("progress", DETAIL_EN.progress),
        score: t("score", DETAIL_EN.score),
        originally_secret: t("originally_secret", DETAIL_EN.originally_secret),
        date_unknown: t("date_unknown", DETAIL_EN.date_unknown),
        first_detected: t("first_detected", DETAIL_EN.first_detected),
        first_detected_short: t("first_detected_short", DETAIL_EN.first_detected_short),
        detected_time_note: t("detected_time_note", DETAIL_EN.detected_time_note),
        visible_positions: t("visible_positions", DETAIL_EN.visible_positions),
        action_details: t("action_details", DETAIL_EN.action_details),
        action_reveal: t("action_reveal", DETAIL_EN.action_reveal),
        action_expand: t("action_expand", DETAIL_EN.action_expand),
        action_collapse: t("action_collapse", DETAIL_EN.action_collapse),
        action_hide_spoiler: t("action_hide_spoiler", DETAIL_EN.action_hide_spoiler),
        action_back: t("action_back", DETAIL_EN.action_back),
        action_scroll: t("action_scroll", DETAIL_EN.action_scroll),
        action_filter: t("action_filter", DETAIL_EN.action_filter),
        action_toggle_overlay: t("action_toggle_overlay", DETAIL_EN.action_toggle_overlay),
        action_close_overlay: t("action_close_overlay", DETAIL_EN.action_close_overlay),
    }
}

pub fn words(l: Lang) -> &'static Words {
    match l {
        Lang::En => &EN,
        Lang::Ru => &RU,
        Lang::Uk => &UK,
        Lang::De => &DE,
        Lang::Fr => &FR,
        Lang::Es => &ES,
        Lang::It => &IT,
        Lang::Pl => &PL,
        Lang::PtBr => &PT,
        Lang::Tr => &TR,
        Lang::ZhCn => &ZH_CN,
        Lang::ZhTw => &ZH_TW,
    }
}

/// `pattern` with `{n}` and `{m}` filled in.
pub fn fill(pattern: &str, n: impl ToString, m: impl ToString) -> String {
    pattern
        .replace("{n}", &n.to_string())
        .replace("{m}", &m.to_string())
}

/// A unix time as a calendar date, in the order the language writes dates.
pub fn date(l: Lang, unix: u64) -> String {
    format_date(l, civil(unix / 86400))
}

/// Local-calendar date for a stored UTC timestamp.
pub fn date_local(l: Lang, unix: u64) -> String {
    let (year, month, day, _, _) = local_parts(unix).unwrap_or_else(|| utc_parts(unix));
    format_date(l, (year, month, day))
}

fn format_date(l: Lang, (y, m, d): (i64, u32, u32)) -> String {
    match l {
        Lang::En | Lang::ZhCn | Lang::ZhTw => format!("{y}-{m:02}-{d:02}"),
        Lang::Fr | Lang::Es | Lang::It | Lang::PtBr => format!("{d:02}/{m:02}/{y}"),
        _ => format!("{d:02}.{m:02}.{y}"),
    }
}

/// UTC timestamp for an observed report. Callers must describe this as detection time, not
/// as the exact moment the game condition was completed.
pub fn date_time_utc(l: Lang, unix: u64) -> String {
    format_date_time(l, utc_parts(unix), " UTC")
}

/// Localized wall-clock time for the machine's current Windows time zone. The stored timestamp
/// remains UTC, and this is still the mod's observation time rather than proof of unlock time.
pub fn date_time_local(l: Lang, unix: u64) -> String {
    format_date_time(l, local_parts(unix).unwrap_or_else(|| utc_parts(unix)), "")
}

fn format_date_time(l: Lang, parts: (i64, u32, u32, u32, u32), suffix: &str) -> String {
    let (y, m, d, hour, minute) = parts;
    let date = format_date(l, (y, m, d));
    format!("{date} {hour:02}:{minute:02}{suffix}")
}

fn utc_parts(unix: u64) -> (i64, u32, u32, u32, u32) {
    let (y, m, d) = civil(unix / 86_400);
    let seconds = unix % 86_400;
    (
        y,
        m,
        d,
        (seconds / 3_600) as u32,
        ((seconds % 3_600) / 60) as u32,
    )
}

#[cfg(not(windows))]
fn local_parts(unix: u64) -> Option<(i64, u32, u32, u32, u32)> {
    // Offline preview builds use UTC; the Windows DLL uses the OS time zone below.
    Some(utc_parts(unix))
}

#[cfg(windows)]
fn local_parts(unix: u64) -> Option<(i64, u32, u32, u32, u32)> {
    #[repr(C)]
    #[derive(Default)]
    struct FileTime {
        low: u32,
        high: u32,
    }
    #[repr(C)]
    #[derive(Default)]
    struct SystemTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        milliseconds: u16,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn FileTimeToSystemTime(file_time: *const FileTime, system_time: *mut SystemTime) -> i32;
        fn SystemTimeToTzSpecificLocalTime(
            time_zone: *const std::ffi::c_void,
            universal: *const SystemTime,
            local: *mut SystemTime,
        ) -> i32;
    }

    let ticks = unix
        .checked_mul(10_000_000)?
        .checked_add(116_444_736_000_000_000)?;
    let file_time = FileTime {
        low: ticks as u32,
        high: (ticks >> 32) as u32,
    };
    let mut utc = SystemTime::default();
    let mut local = SystemTime::default();
    unsafe {
        if FileTimeToSystemTime(&file_time, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) == 0
        {
            return None;
        }
    }
    Some((
        local.year as i64,
        local.month as u32,
        local.day as u32,
        local.hour as u32,
        local.minute as u32,
    ))
}

/// Days since 1970-01-01 as (year, month, day), proleptic Gregorian.
fn civil(days: u64) -> (i64, u32, u32) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

static EN: Words = Words {
    title: "Achievements",
    unlocked_toast: "Achievement unlocked",
    n_of_m: "{n} of {m}",
    all: "All",
    unlocked: "Unlocked",
    locked: "Locked",
    hidden_name: "Hidden achievement",
    hidden_desc: "Keep playing to reveal it",
    hidden_group: "Hidden achievements",
    hidden_group_desc: "Enter / A expands or collapses the list",
    numbered: "Achievement {n}",
    empty: "Nothing here yet",
    hint_close: "close",
    hint_pages: "scroll",
    hint_filter: "filter",
    hint_select: "expand / reveal",
    page: "Page {n} / {m}",
    no_pack: "no names: put the pack in mods\\achievements",
};
static RU: Words = Words {
    title: "Достижения",
    unlocked_toast: "Достижение получено",
    n_of_m: "{n} из {m}",
    all: "Все",
    unlocked: "Получено",
    locked: "Не получено",
    hidden_name: "Скрытое достижение",
    hidden_desc: "Продолжайте играть, чтобы открыть",
    hidden_group: "Скрытые достижения",
    hidden_group_desc: "Enter / A — развернуть или свернуть список",
    numbered: "Достижение {n}",
    empty: "Здесь пока пусто",
    hint_close: "закрыть",
    hint_pages: "прокрутка",
    hint_filter: "фильтр",
    hint_select: "показать",
    page: "Стр. {n} / {m}",
    no_pack: "нет названий: положите пакет в mods\\achievements",
};
static UK: Words = Words {
    title: "Досягнення",
    unlocked_toast: "Досягнення отримано",
    n_of_m: "{n} з {m}",
    all: "Усі",
    unlocked: "Отримано",
    locked: "Не отримано",
    hidden_name: "Приховане досягнення",
    hidden_desc: "Грайте далі, щоб відкрити",
    hidden_group: "Приховані досягнення",
    hidden_group_desc: "Enter / A — розгорнути або згорнути список",
    numbered: "Досягнення {n}",
    empty: "Тут поки порожньо",
    hint_close: "закрити",
    hint_pages: "прокручувати",
    hint_filter: "фільтр",
    hint_select: "показати",
    page: "Стор. {n} / {m}",
    no_pack: "немає назв: покладіть пакет у mods\\achievements",
};
static DE: Words = Words {
    title: "Erfolge",
    unlocked_toast: "Erfolg freigeschaltet",
    n_of_m: "{n} von {m}",
    all: "Alle",
    unlocked: "Freigeschaltet",
    locked: "Gesperrt",
    hidden_name: "Geheimer Erfolg",
    hidden_desc: "Spiel weiter, um ihn aufzudecken",
    hidden_group: "Geheime Erfolge",
    hidden_group_desc: "Enter / A erweitert oder reduziert die Liste",
    numbered: "Erfolg {n}",
    empty: "Hier ist noch nichts",
    hint_close: "schließen",
    hint_pages: "scrollen",
    hint_filter: "Filter",
    hint_select: "zeigen",
    page: "Seite {n} / {m}",
    no_pack: "keine Namen: Paket nach mods\\achievements legen",
};
static FR: Words = Words {
    title: "Succès",
    unlocked_toast: "Succès débloqué",
    n_of_m: "{n} sur {m}",
    all: "Tous",
    unlocked: "Débloqués",
    locked: "Verrouillés",
    hidden_name: "Succès secret",
    hidden_desc: "Continuez à jouer pour le révéler",
    hidden_group: "Succès secrets",
    hidden_group_desc: "Entrée / A développe ou réduit la liste",
    numbered: "Succès {n}",
    empty: "Rien pour l'instant",
    hint_close: "fermer",
    hint_pages: "défiler",
    hint_filter: "filtre",
    hint_select: "révéler",
    page: "Page {n} / {m}",
    no_pack: "pas de noms : mettez le pack dans mods\\achievements",
};
static ES: Words = Words {
    title: "Logros",
    unlocked_toast: "Logro desbloqueado",
    n_of_m: "{n} de {m}",
    all: "Todos",
    unlocked: "Desbloqueados",
    locked: "Bloqueados",
    hidden_name: "Logro secreto",
    hidden_desc: "Sigue jugando para descubrirlo",
    hidden_group: "Logros ocultos",
    hidden_group_desc: "Enter / A expande o contrae la lista",
    numbered: "Logro {n}",
    empty: "Aún no hay nada",
    hint_close: "cerrar",
    hint_pages: "desplazar",
    hint_filter: "filtro",
    hint_select: "revelar",
    page: "Pág. {n} / {m}",
    no_pack: "sin nombres: pon el paquete en mods\\achievements",
};
static IT: Words = Words {
    title: "Obiettivi",
    unlocked_toast: "Obiettivo sbloccato",
    n_of_m: "{n} su {m}",
    all: "Tutti",
    unlocked: "Sbloccati",
    locked: "Bloccati",
    hidden_name: "Obiettivo segreto",
    hidden_desc: "Continua a giocare per scoprirlo",
    hidden_group: "Obiettivi segreti",
    hidden_group_desc: "Enter / A espande o riduce l'elenco",
    numbered: "Obiettivo {n}",
    empty: "Ancora niente",
    hint_close: "chiudi",
    hint_pages: "scorri",
    hint_filter: "filtro",
    hint_select: "mostra",
    page: "Pag. {n} / {m}",
    no_pack: "nessun nome: metti il pacchetto in mods\\achievements",
};
static PL: Words = Words {
    title: "Osiągnięcia",
    unlocked_toast: "Odblokowano osiągnięcie",
    n_of_m: "{n} z {m}",
    all: "Wszystkie",
    unlocked: "Odblokowane",
    locked: "Zablokowane",
    hidden_name: "Ukryte osiągnięcie",
    hidden_desc: "Graj dalej, aby je odkryć",
    hidden_group: "Ukryte osiągnięcia",
    hidden_group_desc: "Enter / A rozwija lub zwija listę",
    numbered: "Osiągnięcie {n}",
    empty: "Na razie pusto",
    hint_close: "zamknij",
    hint_pages: "przewijaj",
    hint_filter: "filtr",
    hint_select: "rozwiń / ujawnij",
    page: "Str. {n} / {m}",
    no_pack: "brak nazw: umieść pakiet w mods\\achievements",
};
static PT: Words = Words {
    title: "Conquistas",
    unlocked_toast: "Conquista desbloqueada",
    n_of_m: "{n} de {m}",
    all: "Todas",
    unlocked: "Desbloqueadas",
    locked: "Bloqueadas",
    hidden_name: "Conquista secreta",
    hidden_desc: "Continue jogando para revelá-la",
    hidden_group: "Conquistas ocultas",
    hidden_group_desc: "Enter / A expande ou recolhe a lista",
    numbered: "Conquista {n}",
    empty: "Nada por aqui ainda",
    hint_close: "fechar",
    hint_pages: "rolar",
    hint_filter: "filtro",
    hint_select: "revelar",
    page: "Pág. {n} / {m}",
    no_pack: "sem nomes: coloque o pacote em mods\\achievements",
};
static TR: Words = Words {
    title: "Başarımlar",
    unlocked_toast: "Başarım açıldı",
    n_of_m: "{n} / {m}",
    all: "Tümü",
    unlocked: "Açılanlar",
    locked: "Kilitli",
    hidden_name: "Gizli başarım",
    hidden_desc: "Açmak için oynamaya devam et",
    hidden_group: "Gizli başarımlar",
    hidden_group_desc: "Enter / A listeyi açar veya kapatır",
    numbered: "Başarım {n}",
    empty: "Henüz bir şey yok",
    hint_close: "kapat",
    hint_pages: "kaydır",
    hint_filter: "filtre",
    hint_select: "göster",
    page: "Sayfa {n} / {m}",
    no_pack: "ad yok: paketi mods\\achievements içine koyun",
};
static ZH_CN: Words = Words {
    title: "成就",
    unlocked_toast: "成就已解锁",
    n_of_m: "{n} / {m}",
    all: "全部",
    unlocked: "已解锁",
    locked: "未解锁",
    hidden_name: "隐藏成就",
    hidden_desc: "继续游戏以揭晓",
    hidden_group: "隐藏成就",
    hidden_group_desc: "Enter / A 展开或收起列表",
    numbered: "成就 {n}",
    empty: "这里还没有内容",
    hint_close: "关闭",
    hint_pages: "滚动",
    hint_filter: "筛选",
    hint_select: "显示",
    page: "第 {n} / {m} 页",
    no_pack: "无名称：请把名称包放到 mods\\achievements",
};
static ZH_TW: Words = Words {
    title: "成就",
    unlocked_toast: "成就已解鎖",
    n_of_m: "{n} / {m}",
    all: "全部",
    unlocked: "已解鎖",
    locked: "未解鎖",
    hidden_name: "隱藏成就",
    hidden_desc: "繼續遊戲以揭曉",
    hidden_group: "隱藏成就",
    hidden_group_desc: "Enter / A 展開或收合清單",
    numbered: "成就 {n}",
    empty: "這裡還沒有內容",
    hint_close: "關閉",
    hint_pages: "捲動",
    hint_filter: "篩選",
    hint_select: "顯示",
    page: "第 {n} / {m} 頁",
    no_pack: "無名稱：請把名稱包放到 mods\\achievements",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_from_windows_and_larp() {
        assert_eq!(Lang::from_tag("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("uk-UA"), Some(Lang::Uk));
        assert_eq!(Lang::from_tag("pt_BR"), Some(Lang::PtBr));
        assert_eq!(Lang::from_tag("zh-Hant-TW"), Some(Lang::ZhTw));
        assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_tag("ja-JP"), None);
        assert_eq!(Lang::from_tag(""), None);
        for l in ALL {
            assert_eq!(Lang::from_tag(l.tag()), Some(l));
        }
    }

    #[test]
    fn choice_order() {
        let sys = vec![
            "ja-JP".to_string(),
            "uk-UA".to_string(),
            "en-US".to_string(),
        ];
        assert_eq!(choose(None, &sys), Lang::Uk);
        assert_eq!(choose(Some("auto"), &sys), Lang::Uk);
        assert_eq!(choose(Some("en"), &sys), Lang::En);
        assert_eq!(choose(Some("xx"), &[]), Lang::En);
    }

    #[test]
    fn dates() {
        assert_eq!(date(Lang::Ru, 0), "01.01.1970");
        assert_eq!(date(Lang::En, 1_765_152_000), "2025-12-08");
        assert_eq!(date(Lang::Fr, 951_782_400), "29/02/2000");
    }

    #[test]
    fn observed_unlock_time_uses_localized_date_and_minute_precision() {
        assert_eq!(date_time_utc(Lang::Pl, 0), "01.01.1970 00:00 UTC");
        assert_eq!(date_time_utc(Lang::En, 0), "1970-01-01 00:00 UTC");
        assert_eq!(
            format_date_time(Lang::Pl, (2026, 12, 11, 18, 42), ""),
            "11.12.2026 18:42"
        );
        assert_eq!(
            format_date_time(Lang::En, (2026, 12, 11, 18, 42), ""),
            "2026-12-11 18:42"
        );
    }

    #[test]
    fn every_language_fills_its_patterns() {
        for l in ALL {
            let w = words(l);
            assert!(fill(w.n_of_m, 3, 54).contains("54"));
            assert!(fill(w.page, 1, 4).contains('4'));
            assert!(fill(w.numbered, 12, 0).contains("12"));
        }
    }

    #[test]
    fn embedded_ui_locales_are_complete_utf8_and_keep_placeholders() {
        const DETAILS: &[&str] = &[
            "detail_title",
            "unlock_condition",
            "status",
            "unlocked",
            "in_progress",
            "locked",
            "secret",
            "progress",
            "score",
            "originally_secret",
            "date_unknown",
            "first_detected",
            "first_detected_short",
            "detected_time_note",
            "visible_positions",
            "action_details",
            "action_reveal",
            "action_expand",
            "action_collapse",
            "action_hide_spoiler",
            "action_back",
            "action_scroll",
            "action_filter",
            "action_toggle_overlay",
            "action_close_overlay",
        ];
        const CREDITS: &[&str] = &[
            "credits_about_tab",
            "credits_slogan",
            "credits_subtitle",
            "credits_version",
            "credits_developer_title",
            "credits_developer_name",
            "credits_original_title",
            "credits_original_line",
            "credits_sources_title",
            "credits_extra_info",
            "credits_disclaimer",
            "credits_license_label",
            "credits_licenses",
            "credits_licenses_title",
            "credits_back",
            "credits_scroll",
            "aggregate_name",
            "aggregate_description",
            "aggregate_note",
        ];
        let required: Vec<String> = DETAILS
            .iter()
            .chain(CREDITS.iter())
            .map(|key| (*key).to_string())
            .chain((0..35).map(|index| format!("activity.{index}")))
            .collect();
        assert_eq!(required.len(), 79);
        assert_eq!(ACTIVITY_KEYS.len(), crate::stats::CHECKLIST.len());

        for (tag, source) in LOCALIZED_TEXT {
            assert!(std::str::from_utf8(source.as_bytes()).is_ok(), "{tag}");
            let mut rows = HashMap::new();
            for line in source
                .lines()
                .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
            {
                let (key, value) = line.split_once('\t').expect("key/value TSV row");
                assert!(!value.trim().is_empty(), "empty {tag}:{key}");
                assert!(rows.insert(key, value).is_none(), "duplicate {tag}:{key}");
                assert!(!value.contains('\n') && !value.contains('\r') && !value.contains('\t'));
            }
            assert_eq!(rows.len(), required.len(), "unexpected row count for {tag}");
            for key in &required {
                assert!(rows.contains_key(key.as_str()), "missing {tag}:{key}");
            }
            let positions = rows["visible_positions"];
            for token in ["{start}", "{end}", "{total}"] {
                assert!(
                    positions.contains(token),
                    "missing placeholder {tag}:{token}"
                );
            }
            assert!(
                rows["credits_disclaimer"].chars().count() < 180,
                "layout-length guard {tag}"
            );
        }

        for lang in ALL {
            let d = detail_words(lang);
            let detail_values = [
                d.details_title,
                d.unlock_condition,
                d.status,
                d.unlocked,
                d.in_progress,
                d.locked,
                d.secret,
                d.progress,
                d.score,
                d.originally_secret,
                d.date_unknown,
                d.first_detected,
                d.first_detected_short,
                d.detected_time_note,
                d.visible_positions,
                d.action_details,
                d.action_reveal,
                d.action_expand,
                d.action_collapse,
                d.action_hide_spoiler,
                d.action_back,
                d.action_scroll,
                d.action_filter,
                d.action_toggle_overlay,
                d.action_close_overlay,
            ];
            assert!(
                detail_values.iter().all(|value| !value.is_empty()),
                "detail strings {}",
                lang.tag()
            );
            assert!(
                (0..35).all(|index| activity_label(lang, index).is_some_and(|s| !s.is_empty())),
                "activities {}",
                lang.tag()
            );
            let credits = crate::project::credits(lang);
            assert!(
                !credits.developer_title.is_empty()
                    && !credits.slogan.is_empty()
                    && !credits.subtitle.is_empty()
                    && !credits.disclaimer.is_empty()
            );
        }
        assert!(localized_text(Lang::ZhCn, "activity.0")
            .unwrap()
            .chars()
            .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
        assert!(localized_text(Lang::ZhTw, "detail_title")
            .unwrap()
            .chars()
            .any(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)));
        assert!(localized_text(Lang::Ru, "detail_title")
            .unwrap()
            .chars()
            .any(|c| ('\u{0400}'..='\u{04ff}').contains(&c)));
        assert!(localized_text(Lang::Uk, "detail_title")
            .unwrap()
            .contains('і'));
    }

    #[test]
    fn extended_statistics_locales_cover_every_rendered_key() {
        let mut required: std::collections::HashSet<&'static str> = crate::game_stats::DEFINITIONS
            .iter()
            .map(|definition| definition.key)
            .collect();
        required.extend([
            "stats.tab",
            "stats.category_owner_hint",
            "stats.nav.category",
            "stats.nav.character",
            "stats.visible_range",
            "stats.category.overview",
            "stats.category.finances",
            "stats.category.combat",
            "stats.category.development",
            "stats.category.travel",
            "stats.category.activities",
            "stats.category.collections",
            "stats.category.records",
            "stats.finance.summary",
            "stats.finance.income",
            "stats.finance.expenses",
            "stats.finance.bank_both",
            "stats.finance.cash_both",
            "stats.finance.categories_may_overlap",
            "stats.progress.live_completion",
            "stats.progress.last_completion",
            "stats.progress.save_completion",
            "stats.progress.story",
            "stats.investments_made",
            "stats.travel.overlap_note",
            "stats.equipment.acquired",
            "stats.equipment.not_acquired",
            "stats.owner.general",
            "stats.owner.jason",
            "stats.owner.lucia",
            "stats.save_source",
            "stats.source_game_save",
            "stats.source_larp",
            "stats.save_not_active",
            "stats.stale",
            "stats.no_save",
            "stats.no_values",
            "stats.unit.distance",
            "stats.unit.meter",
            "stats.unit.kilometer",
            "stats.duration_day",
            "stats.duration_hour",
            "stats.duration_minute",
            "stats.duration_second",
            "stats.duration_format",
            "stats.yes",
            "stats.no",
            "stats.hoop_location",
            "stats.hoops_found",
            "stats.wanted_reached_level",
            "stats.wanted_evaded_level",
            "stats.wanted_time_level",
            "stats.criminal_profile_score",
            "stats.criminal_profile_level",
            "stats.relationship",
            "stats.relationship.detail",
            "stats.total_funds",
            "stats.special_meter",
            "stats.strength_level",
            "stats.cardio_level",
            "stats.focus_level",
            "stats.map_regions_revealed",
            "stats.map_named_regions_visited",
            "stats.fish_species",
            "stats.fish_lost",
            "stats.fish_largest_species",
            "stats.favorite_weapon",
            "stats.favorite_vehicle",
            "stats.favorite_land_vehicle",
            "stats.favorite_aircraft",
            "stats.favorite_watercraft",
        ]);
        for lang in ALL {
            for key in &required {
                let value = extended_text(lang, key)
                    .unwrap_or_else(|| panic!("missing {}:{key}", lang.tag()));
                assert!(!value.is_empty(), "empty {}:{key}", lang.tag());
                assert!(!value.contains('\n') && !value.contains('\r') && !value.contains('\t'));
            }
            for (key, placeholders) in [
                ("stats.save_source", &["{slot}", "{date}", "{source}"][..]),
                ("stats.duration_format", &["{d}", "{h}", "{m}", "{s}"][..]),
                ("stats.hoop_location", &["{n}"][..]),
                ("stats.wanted_reached_level", &["{n}"][..]),
                ("stats.wanted_evaded_level", &["{n}"][..]),
                ("stats.wanted_time_level", &["{n}"][..]),
                (
                    "stats.relationship.detail",
                    &["{level}", "{min}", "{max}"][..],
                ),
            ] {
                let value = extended_text(lang, key).unwrap();
                for placeholder in placeholders {
                    assert!(
                        value.contains(placeholder),
                        "{}:{key} missing {placeholder}",
                        lang.tag()
                    );
                }
            }
        }
    }
}
