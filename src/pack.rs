//! The content pack: names, descriptions, which achievements are hidden, and icons.
//!
//! The mod itself ships no game content. Everything that belongs to the game lives in a
//! separate pack, a folder the player adds:
//!
//! ```text
//! achievements\              (beside Achievements.dll in mods\, or <data folder>\pack)
//!   list.tsv                 id <TAB> hidden (0/1), one line per achievement, in display order
//!   names.<lang>.tsv         id <TAB> name <TAB> description (any of the languages in i18n)
//!   icons\<id>.png           PNG, JPEG or WebP, square looks best
//!   pack.ini                 optional: name = ..., version = ..., source = ...
//! ```
//!
//! Without a pack the mod still works: it lists the ids the game reported, by number.
use crate::i18n::Lang;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const EMBEDDED_LIST: &str = include_str!("../pack/achievements/list.tsv");
const EMBEDDED_EN: &str = include_str!("../pack/achievements/names.en.tsv");
const EMBEDDED_PL: &str = include_str!("../pack/achievements/names.pl.tsv");
const EMBEDDED_DE: &str = include_str!("../pack/achievements/names.de.tsv");
const EMBEDDED_FR: &str = include_str!("../pack/achievements/names.fr.tsv");
const EMBEDDED_RU: &str = include_str!("../pack/achievements/names.ru.tsv");
const EMBEDDED_ZH_CN: &str = include_str!("../pack/achievements/names.zh-CN.tsv");
const EMBEDDED_UK: &str = include_str!("../pack/achievements/names.uk.tsv");
const EMBEDDED_ES: &str = include_str!("../pack/achievements/names.es.tsv");
const EMBEDDED_IT: &str = include_str!("../pack/achievements/names.it.tsv");
const EMBEDDED_PT_BR: &str = include_str!("../pack/achievements/names.pt-BR.tsv");
const EMBEDDED_TR: &str = include_str!("../pack/achievements/names.tr.tsv");
const EMBEDDED_ZH_TW: &str = include_str!("../pack/achievements/names.zh-TW.tsv");
const EMBEDDED_GS: &str = include_str!("../pack/achievements/gamerscore.tsv");
const EMBEDDED_AGGREGATE: &str = include_str!("../pack/achievements/aggregate.tsv");

/// UI-only row for Xbox's system-generated Mythic award. It is not a game progressUpdate ID and
/// must never be accepted by the progress parser or written to the native progress file.
pub const AGGREGATE_ID: u32 = u32::MAX;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateAchievement {
    pub name: String,
    pub description: String,
    pub gamerscore: u16,
    pub hidden: bool,
    pub condition_note: String,
}

#[derive(Default, Debug)]
pub struct Pack {
    pub dir: Option<PathBuf>,
    /// Display order; empty without a pack.
    pub ids: Vec<u32>,
    pub hidden: BTreeSet<u32>,
    /// Name and description by id, in the chosen language (falling back as `load` says).
    pub names: BTreeMap<u32, (String, String)>,
    /// Gamerscore by Sumo-local ID; current ID mapping is provisional.
    pub gamerscore: BTreeMap<u32, u16>,
    pub label: String,
    /// Canonical native base-game IDs used only to derive the system-level completion award.
    pub(crate) base_ids: Vec<u32>,
    /// Xbox Mythic award, represented locally because it has no title-owned progressUpdate ID.
    pub aggregate: Option<AggregateAchievement>,
}

impl Pack {
    pub fn is_hidden(&self, id: u32) -> bool {
        if id == AGGREGATE_ID {
            return self.aggregate.as_ref().is_some_and(|a| a.hidden);
        }
        self.hidden.contains(&id)
    }

    pub fn name(&self, id: u32) -> Option<&str> {
        if id == AGGREGATE_ID {
            return self.aggregate.as_ref().map(|a| a.name.as_str());
        }
        self.names
            .get(&id)
            .map(|n| n.0.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn description(&self, id: u32) -> Option<&str> {
        if id == AGGREGATE_ID {
            return self.aggregate.as_ref().map(|a| a.description.as_str());
        }
        self.names
            .get(&id)
            .map(|n| n.1.as_str())
            .filter(|s| !s.is_empty())
    }

    pub fn score(&self, id: u32) -> Option<u16> {
        if id == AGGREGATE_ID {
            return self.aggregate.as_ref().map(|a| a.gamerscore);
        }
        self.gamerscore.get(&id).copied()
    }

    pub fn is_unlocked(&self, progress: &crate::progress::Progress, id: u32) -> bool {
        if id == AGGREGATE_ID {
            return self.aggregate.is_some()
                && self.base_ids.len() == 54
                && progress.unlocked_among(&self.base_ids) == self.base_ids.len();
        }
        progress.get(id).unlocked()
    }

    pub fn percent(&self, progress: &crate::progress::Progress, id: u32) -> u8 {
        if id == AGGREGATE_ID {
            return crate::progress::rounded_percent(
                progress.unlocked_among(&self.base_ids),
                self.base_ids.len(),
            );
        }
        progress.get(id).pct
    }

    pub fn unlocked_among(&self, ids: &[u32], progress: &crate::progress::Progress) -> usize {
        ids.iter()
            .filter(|id| self.is_unlocked(progress, **id))
            .count()
    }

    pub fn score_total(&self, ids: &[u32]) -> u32 {
        ids.iter()
            .filter_map(|id| self.score(*id))
            .map(u32::from)
            .sum()
    }

    pub fn score_unlocked(&self, ids: &[u32], progress: &crate::progress::Progress) -> u32 {
        ids.iter()
            .filter(|id| self.is_unlocked(progress, **id))
            .filter_map(|id| self.score(*id))
            .map(u32::from)
            .sum()
    }

    /// The ids to show: the pack's, then any the game reported that the pack does not know.
    pub fn all_ids(&self, seen: impl Iterator<Item = u32>) -> Vec<u32> {
        let mut out = self.ids.clone();
        let known: BTreeSet<u32> = out.iter().copied().collect();
        let mut extra: Vec<u32> = seen.filter(|id| !known.contains(id)).collect();
        extra.sort_unstable();
        extra.dedup();
        out.extend(extra);
        if self.aggregate.is_some() {
            out.push(AGGREGATE_ID);
        }
        out
    }

    /// The icon file for `id`: the player's own (`overrides`) first, then the pack's.
    pub fn icon_path(&self, overrides: &Path, id: u32) -> Option<PathBuf> {
        let dirs = [
            Some(overrides.to_path_buf()),
            self.dir.as_ref().map(|d| d.join("icons")),
        ];
        for dir in dirs.into_iter().flatten() {
            for ext in ["png", "jpg", "jpeg", "webp", "bmp"] {
                let p = dir.join(format!("{id}.{ext}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }
}

/// `list.tsv`: (ids in order, hidden ids). Comments start with `#`.
pub fn parse_list(text: &str) -> (Vec<u32>, BTreeSet<u32>) {
    let mut ids = Vec::new();
    let mut hidden = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for line in lines(text) {
        let mut cols = line.split('\t');
        let Some(id) = cols
            .next()
            .and_then(|c| c.trim().parse::<u32>().ok())
            .filter(|id| *id > 0 && *id != AGGREGATE_ID)
        else {
            continue;
        };
        if !seen.insert(id) {
            continue;
        }
        ids.push(id);
        if matches!(
            cols.next().map(str::trim),
            Some("1" | "yes" | "hidden" | "true")
        ) {
            hidden.insert(id);
        }
    }
    (ids, hidden)
}

/// `names.<lang>.tsv`: id -> (name, description).
pub fn parse_names(text: &str) -> BTreeMap<u32, (String, String)> {
    let mut out = BTreeMap::new();
    for line in lines(text) {
        let mut cols = line.split('\t');
        let Some(id) = cols.next().and_then(|c| c.trim().parse::<u32>().ok()) else {
            continue;
        };
        let name = cols.next().unwrap_or("").trim().to_string();
        let desc = cols.next().unwrap_or("").trim().to_string();
        if !name.is_empty() {
            out.entry(id).or_insert((name, desc));
        }
    }
    out
}

pub fn parse_scores(text: &str) -> BTreeMap<u32, u16> {
    let mut out = BTreeMap::new();
    for line in lines(text) {
        let mut cols = line.split('\t');
        let (Some(id), Some(score)) = (
            cols.next().and_then(|c| c.trim().parse::<u32>().ok()),
            cols.next().and_then(|c| c.trim().parse::<u16>().ok()),
        ) else {
            continue;
        };
        if id > 0 && score <= 200 {
            out.entry(id).or_insert(score);
        }
    }
    out
}

fn parse_aggregate(text: &str, lang: Lang) -> Option<AggregateAchievement> {
    let line = lines(text).next()?;
    let mut cols = line.split('\t');
    let (name_en, description_en, name_pl, description_pl, gamerscore, hidden, condition_note) = (
        cols.next()?,
        cols.next()?,
        cols.next()?,
        cols.next()?,
        cols.next()?.parse().ok()?,
        cols.next()?.parse::<u8>().ok()?,
        cols.next()?,
    );
    if gamerscore > 200 || hidden > 1 || name_en.is_empty() || name_pl.is_empty() {
        return None;
    }
    let (name, description) = match lang {
        Lang::En => (name_en, description_en),
        Lang::Pl => (name_pl, description_pl),
        _ => (
            crate::i18n::localized_text(lang, "aggregate_name").unwrap_or(name_en),
            crate::i18n::localized_text(lang, "aggregate_description").unwrap_or(description_en),
        ),
    };
    let condition_note = match lang {
        Lang::En => condition_note,
        Lang::Pl => "To lokalny wpis systemowej nagrody Mythic po zdobyciu wszystkich 54 osiągnięć gry. Nie ma własnego identyfikatora w grze.",
        _ => crate::i18n::localized_text(lang, "aggregate_note").unwrap_or(condition_note),
    };
    Some(AggregateAchievement {
        name: name.into(),
        description: description.into(),
        gamerscore,
        hidden: hidden == 1,
        condition_note: condition_note.into(),
    })
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
}

fn read(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    // Notepad's "Unicode" is UTF-16 LE with a BOM
    if bytes.starts_with(&[0xff, 0xfe]) {
        let units: Vec<u16> = bytes[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        return String::from_utf16(&units).ok();
    }
    String::from_utf8(bytes).ok()
}

/// The first of `dirs` that holds a pack.
pub fn find(dirs: &[PathBuf]) -> Option<PathBuf> {
    dirs.iter().find(|d| d.join("list.tsv").is_file()).cloned()
}

/// A compile-time pack. Its titles, flags, and scores are joined to Sumo-local IDs by title,
/// but the ID map still needs runtime verification. All 55 catalog images are embedded.
pub fn builtin(lang: Lang) -> Pack {
    let (ids, hidden) = parse_list(EMBEDDED_LIST);
    let base_ids = ids.clone();
    let mut names = parse_names(EMBEDDED_EN);
    let localized = match lang {
        Lang::Pl => Some(EMBEDDED_PL),
        Lang::Uk => Some(EMBEDDED_UK),
        Lang::De => Some(EMBEDDED_DE),
        Lang::Fr => Some(EMBEDDED_FR),
        Lang::Ru => Some(EMBEDDED_RU),
        Lang::Es => Some(EMBEDDED_ES),
        Lang::It => Some(EMBEDDED_IT),
        Lang::PtBr => Some(EMBEDDED_PT_BR),
        Lang::Tr => Some(EMBEDDED_TR),
        Lang::ZhCn => Some(EMBEDDED_ZH_CN),
        Lang::ZhTw => Some(EMBEDDED_ZH_TW),
        _ => None,
    };
    if let Some(localized) = localized {
        names.extend(parse_names(localized));
    }
    Pack {
        dir: None,
        ids,
        hidden,
        names,
        gamerscore: parse_scores(EMBEDDED_GS),
        label: if lang == Lang::Pl {
            "Dane społecznościowe Sumo1433 · mapowanie ID niezweryfikowane"
        } else {
            "Sumo1433 community data · ID mapping unverified"
        }
        .into(),
        base_ids,
        aggregate: parse_aggregate(EMBEDDED_AGGREGATE, lang),
    }
}

/// Loads the pack in `dir` for `lang`. Names come from that language, then English, then
/// Russian, then any other file in the pack, id by id.
pub fn load(dir: Option<&Path>, lang: Lang) -> Pack {
    let Some(dir) = dir else { return builtin(lang) };
    let (ids, hidden) = read(&dir.join("list.tsv"))
        .map(|t| parse_list(&t))
        .unwrap_or_default();
    let mut names = BTreeMap::new();
    let mut order: Vec<String> = vec![lang.tag().into(), "en".into(), "ru".into()];
    order.extend(crate::i18n::ALL.iter().map(|l| l.tag().to_string()));
    let mut done = BTreeSet::new();
    for tag in order {
        if !done.insert(tag.clone()) {
            continue;
        }
        if let Some(t) = read(&dir.join(format!("names.{tag}.tsv"))) {
            for (id, n) in parse_names(&t) {
                names.entry(id).or_insert(n);
            }
        }
    }
    let label = read(&dir.join("pack.ini"))
        .and_then(|t| {
            t.lines().find_map(|l| {
                l.split_once('=')
                    .filter(|(k, _)| k.trim() == "name")
                    .map(|(_, v)| v.trim().to_string())
            })
        })
        .unwrap_or_default();
    let gamerscore = read(&dir.join("gamerscore.tsv"))
        .map(|t| parse_scores(&t))
        .unwrap_or_default();
    let base_ids = parse_list(EMBEDDED_LIST).0;
    Pack {
        dir: Some(dir.to_path_buf()),
        ids,
        hidden,
        names,
        gamerscore,
        label,
        base_ids,
        aggregate: parse_aggregate(EMBEDDED_AGGREGATE, lang),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_names_without_a_pack() {
        let p = load(None, Lang::Ru);
        assert!(p.dir.is_none());
        assert_eq!(p.ids.len(), 54);
        assert_eq!(p.name(3), Some("С****и, жопы, наркоденьги"));
        assert_eq!(
            load(None, Lang::De).name(3),
            Some("T**en, Arsch und Drogengeld")
        );
        assert_eq!(
            load(None, Lang::Fr).name(3),
            Some("Seins, fesses et argent de la drogue")
        );
        assert_eq!(
            load(None, Lang::De).description(1),
            Some("Die Mission „Gone Fishing“ abschließen.")
        );
        assert_eq!(
            load(None, Lang::Fr).description(1),
            Some("Terminer la mission « Gone Fishing ».")
        );
        assert_eq!(
            load(None, Lang::PtBr).description(1),
            Some("Conclua Gone Fishing.")
        );
        assert_ne!(
            load(None, Lang::ZhTw).description(1),
            load(None, Lang::En).description(1)
        );
        let pl = load(None, Lang::Pl);
        assert_eq!(pl.name(54), Some("Na miejscu"));
        assert_eq!(pl.score_total(&pl.ids), 1000);
        assert_eq!(pl.hidden.len(), 28);
        assert_eq!(
            pl.aggregate.as_ref().map(|a| a.name.as_str()),
            Some("Vice ma swoją cenę!")
        );
        assert_eq!(
            load(None, Lang::En)
                .aggregate
                .as_ref()
                .map(|a| a.name.as_str()),
            Some("Vice Got a Price!")
        );
    }

    #[test]
    fn embedded_catalog_is_complete_and_consistent() {
        assert!(std::str::from_utf8(EMBEDDED_EN.as_bytes()).is_ok());
        assert!(std::str::from_utf8(EMBEDDED_PL.as_bytes()).is_ok());
        let all_locales = [
            EMBEDDED_DE,
            EMBEDDED_FR,
            EMBEDDED_RU,
            EMBEDDED_ZH_CN,
            EMBEDDED_UK,
            EMBEDDED_ES,
            EMBEDDED_IT,
            EMBEDDED_PT_BR,
            EMBEDDED_TR,
            EMBEDDED_ZH_TW,
        ];
        for localized in all_locales {
            assert!(std::str::from_utf8(localized.as_bytes()).is_ok());
        }
        let rows: Vec<_> = lines(EMBEDDED_LIST).collect();
        let (ids, hidden) = parse_list(EMBEDDED_LIST);
        assert_eq!(rows.len(), 54, "duplicate or missing local IDs in list.tsv");
        assert_eq!(ids.len(), rows.len(), "duplicate local ID in list.tsv");
        let en = parse_names(EMBEDDED_EN);
        let pl = parse_names(EMBEDDED_PL);
        let de = parse_names(EMBEDDED_DE);
        let fr = parse_names(EMBEDDED_FR);
        let ru = parse_names(EMBEDDED_RU);
        let zh_cn = parse_names(EMBEDDED_ZH_CN);
        let all_names: Vec<_> = all_locales.iter().map(|text| parse_names(text)).collect();
        let scores = parse_scores(EMBEDDED_GS);
        assert_eq!(en.len(), ids.len());
        assert_eq!(pl.len(), ids.len());
        assert_eq!(de.len(), ids.len());
        assert_eq!(fr.len(), ids.len());
        assert_eq!(ru.len(), ids.len());
        assert_eq!(zh_cn.len(), ids.len());
        assert!(all_names.iter().all(|names| names.len() == ids.len()));
        assert_eq!(scores.len(), ids.len());
        assert!(ids.iter().all(|id| {
            en.contains_key(id)
                && pl.contains_key(id)
                && de.contains_key(id)
                && fr.contains_key(id)
                && ru.contains_key(id)
                && zh_cn.contains_key(id)
                && all_names.iter().all(|names| names.contains_key(id))
                && scores.contains_key(id)
        }));
        for lang in crate::i18n::ALL {
            let localized = load(None, lang);
            assert_eq!(
                localized.ids.len(),
                54,
                "catalog row count for {}",
                lang.tag()
            );
            assert!(
                ids.iter().all(|id| {
                    localized.name(*id).is_some_and(|s| !s.is_empty())
                        && localized.description(*id).is_some_and(|s| !s.is_empty())
                }),
                "missing names/descriptions for {}",
                lang.tag()
            );
            let mythic = localized.aggregate.as_ref().expect("localized Mythic row");
            assert!(!mythic.name.is_empty() && !mythic.description.is_empty());
        }
        assert_eq!(scores.values().map(|n| u32::from(*n)).sum::<u32>(), 1000);
        assert_eq!(hidden.len(), 28);
        let final_record = parse_aggregate(EMBEDDED_AGGREGATE, Lang::En)
            .expect("the system aggregate is documented");
        assert_eq!(final_record.name, "Vice Got a Price!");
        assert_eq!(final_record.gamerscore, 0);
        assert!(!final_record.hidden);
        assert!(final_record.condition_note.contains("all 54"));
    }

    #[test]
    fn mythic_aggregate_is_derived_and_never_persisted_as_a_game_id() {
        let pack = builtin(Lang::En);
        let all = pack.all_ids(std::iter::empty());
        assert_eq!(all.len(), 55);
        assert_eq!(all.last(), Some(&AGGREGATE_ID));
        assert_eq!(pack.score_total(&all), 1000);

        let mut progress = crate::progress::Progress::new();
        for id in &pack.base_ids[..pack.base_ids.len() - 1] {
            assert!(!pack.is_unlocked(&progress, *id));
            progress.apply(*id, 100, 0);
        }
        assert_eq!(pack.percent(&progress, AGGREGATE_ID), 98);
        assert!(!pack.is_unlocked(&progress, AGGREGATE_ID));
        progress.apply(*pack.base_ids.last().unwrap(), 100, 0);
        assert!(pack.is_unlocked(&progress, AGGREGATE_ID));
        assert_eq!(pack.percent(&progress, AGGREGATE_ID), 100);
        assert_eq!(pack.unlocked_among(&all, &progress), 55);
        assert_eq!(pack.score_unlocked(&all, &progress), 1000);
        assert_eq!(
            progress.get(AGGREGATE_ID),
            crate::progress::Entry::default()
        );
        assert!(!crate::progress::record_report(&mut progress, AGGREGATE_ID, 100, 1, true).changed);
    }

    #[test]
    fn list_and_names() {
        let (ids, hidden) = parse_list("# id\thidden\n1\t1\n2\t0\n\n2\t1\nx\t1\n13\n0\t1\n");
        assert_eq!(ids, vec![1, 2, 13]);
        assert_eq!(hidden.into_iter().collect::<Vec<_>>(), vec![1]);
        let n = parse_names("\u{feff}1\tJust Like Paradise\tFinish the opening mission.\r\n2\t\tno name\n3\tOnly a name\n");
        assert_eq!(n[&1].0, "Just Like Paradise");
        assert!(!n.contains_key(&2));
        assert_eq!(n[&3].1, "");
    }

    #[test]
    fn loads_a_pack_with_language_fallback() {
        let dir = std::env::temp_dir().join(format!("ach-pack-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("icons")).unwrap();
        std::fs::write(dir.join("list.tsv"), "1\t1\n2\t0\n").unwrap();
        std::fs::write(dir.join("names.en.tsv"), "1\tOne\tFirst\n2\tTwo\tSecond\n").unwrap();
        std::fs::write(dir.join("gamerscore.tsv"), "1\t5\n2\t250\n").unwrap();
        // UTF-16 file, as Notepad saves "Unicode"
        let mut uk = vec![0xff, 0xfe];
        uk.extend("1\tОдин\tПерше\n".encode_utf16().flat_map(u16::to_le_bytes));
        std::fs::write(dir.join("names.uk.tsv"), uk).unwrap();
        std::fs::write(dir.join("pack.ini"), "name = Test pack\n").unwrap();
        std::fs::write(dir.join("icons").join("2.png"), b"x").unwrap();
        assert_eq!(find(&[dir.join("nope"), dir.clone()]), Some(dir.clone()));

        let p = load(Some(&dir), Lang::Uk);
        assert_eq!(p.ids, vec![1, 2]);
        assert!(p.is_hidden(1) && !p.is_hidden(2));
        assert_eq!(p.name(1), Some("Один"));
        assert_eq!(p.name(2), Some("Two"));
        assert_eq!(p.label, "Test pack");
        assert_eq!(p.score(1), Some(5));
        assert_eq!(p.score(2), None);
        assert_eq!(
            p.all_ids([2, 7, 5, 7].into_iter()),
            vec![1, 2, 5, 7, AGGREGATE_ID]
        );
        assert!(p.icon_path(&dir.join("own"), 2).is_some());
        assert!(p.icon_path(&dir.join("own"), 1).is_none());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn no_pack() {
        let p = Pack::default();
        assert!(p.ids.is_empty() && p.name(1).is_none() && p.gamerscore.is_empty());
        assert_eq!(p.all_ids([3, 1].into_iter()), vec![1, 3]);
        // ids the built-in list does not know still show, after it
        assert_eq!(
            load(None, Lang::Ru).all_ids([60].into_iter()),
            [load(None, Lang::Ru).ids.as_slice(), &[60], &[AGGREGATE_ID]].concat()
        );
    }
}
