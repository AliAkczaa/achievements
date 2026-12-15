// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License; see LICENSE.
// The checklist metadata below is adapted from SumoNoir-Achievements/src/saves.rs (which
// attributes checklist targets and weights to GTABase); the parser follows its stats.rs research.
//! Read-only parser for the game's `totalprogressmade` stat table.
//!
//! The production V3 Game Completion page reads process memory on demand. The optional
//! diagnostics build adds F1/F2 controls and detailed profiling; both use the same read-only
//! worker and never write game memory or save files.
use std::collections::HashMap;

/// joaat("totalprogressmade").
pub const TOTAL_PROGRESS: u32 = 0xd352_6971;
pub const OPTIONAL_TASKS_QUALIFIER: u32 = 0x9cf7_e52d;

/// Checklist definition adapted from SumoNoir Achievements 3.1.1 `saves.rs` (MIT), with the
/// optional-task quota corrected to 100 from the game's progress-menu data. Percentages are read
/// directly from `totalprogressmade`; counts are estimates reconstructed from those percentages.
/// The optional-task association is attributed to the game's checklist by SumoNoir and matches
/// GTA VI Explorer's extracted Record menu. The public goal is 100 qualifying tasks; older Sumo
/// code uses 101, so we retain the direct percentage instead of reconstructing a count for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountPolicy {
    /// The game's percentage is a useful proportional estimate, not a raw counter.
    EstimateFromPercent,
    /// Story completion is not linear; only 0% and 100% establish an exact chapter bound.
    NonLinear,
    /// Keep a directly reported percentage where the internal denominator is disputed.
    DirectPercent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountEstimate {
    Exact(u32),
    Approximate(u32),
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChecklistItem {
    pub group: u8,
    pub label_en: &'static str,
    pub label_pl: &'static str,
    pub target: u32,
    pub weight: u8,
    pub dollars: bool,
    pub qualifier: u32,
    pub count_policy: CountPolicy,
}

pub const CHECKLIST_GROUPS: [(u8, &str, &str); 3] = [
    (0, "Story & Tasks", "Fabuła i zadania"),
    (1, "Exploration & Activities", "Eksploracja i aktywności"),
    (2, "Discovery", "Odkrycia"),
];

/// Targets, category weights and qualifiers from upstream's GTABase-attributed checklist.
const fn checklist_item(
    group: u8,
    label_en: &'static str,
    label_pl: &'static str,
    target: u32,
    weight: u8,
    dollars: bool,
    qualifier: u32,
    count_policy: CountPolicy,
) -> ChecklistItem {
    ChecklistItem {
        group,
        label_en,
        label_pl,
        target,
        weight,
        dollars,
        qualifier,
        count_policy,
    }
}

pub const CHECKLIST: [ChecklistItem; 35] = [
    checklist_item(
        0,
        "Story chapters",
        "Rozdziały fabularne",
        5,
        50,
        false,
        0xae6e_9c22,
        CountPolicy::NonLinear,
    ),
    checklist_item(
        0,
        "Optional tasks",
        "Zadania opcjonalne",
        100,
        6,
        false,
        OPTIONAL_TASKS_QUALIFIER,
        CountPolicy::DirectPercent,
    ),
    checklist_item(
        0,
        "Gang operations cleared",
        "Oczyszczone operacje gangów",
        39,
        3,
        false,
        0x3361_65a1,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Bank jobs",
        "Napady na banki",
        22,
        2,
        false,
        0xff8e_60ab,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Payday loan jobs",
        "Zlecenia Payday Loans",
        7,
        2,
        false,
        0x394a_10cc,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Smash 'n' grabs",
        "Napady Smash 'n' Grab",
        34,
        2,
        false,
        0x03db_1ca3,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Stick ups",
        "Napady z bronią",
        50,
        2,
        false,
        0x9fd5_c77f,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Narcotics fenced",
        "Sprzedane narkotyki",
        100_000,
        2,
        true,
        0x986f_9d9b,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Jewelry fenced",
        "Sprzedana biżuteria",
        100_000,
        2,
        true,
        0x830d_57d1,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Marked bills fenced",
        "Sprzedane oznaczone banknoty",
        250_000,
        2,
        true,
        0xf210_0f6e,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Vaults hit",
        "Obrabowane skarbce",
        8,
        2,
        false,
        0x7aee_1fa5,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        0,
        "Vehicles fenced",
        "Sprzedane pojazdy",
        200_000,
        2,
        true,
        0x45d2_d4c4,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Kenton sets",
        "Zestawy Kenton",
        5,
        1,
        false,
        0x064b_814a,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Collectible card sets",
        "Zestawy kart kolekcjonerskich",
        15,
        1,
        false,
        0x0905_5145,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "WAiNK locations",
        "Lokalizacje WAiNK",
        100,
        1,
        false,
        0x3854_e2d1,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Underwater discoveries",
        "Odkrycia pod wodą",
        33,
        1,
        false,
        0x3c1f_f692,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Magazines, books and comics",
        "Magazyny, książki i komiksy",
        30,
        1,
        false,
        0xa224_761e,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Meditation spots",
        "Miejsca medytacji",
        15,
        1,
        false,
        0xe07d_ddc2,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Cocaine flamingos",
        "Kokainowe flamingi",
        100,
        1,
        false,
        0x66d7_b9dd,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Unique playlists",
        "Unikalne playlisty",
        2,
        1,
        false,
        0x69ed_6abb,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Styles discovered",
        "Odkryte style",
        70,
        1,
        false,
        0x8b41_af94,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Unique races won",
        "Wygrane unikalne wyścigi",
        30,
        1,
        false,
        0xd70b_b3fc,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Race challenge golds",
        "Złoto w wyzwaniach",
        10,
        1,
        false,
        0x785b_43aa,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Shooting range golds",
        "Złote wyniki na strzelnicy",
        42,
        1,
        false,
        0x3568_f5fe,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Video games played",
        "Zagrane gry wideo",
        4,
        1,
        false,
        0xe922_06e3,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Pool opponents beaten",
        "Pokonani przeciwnicy w bilardzie",
        5,
        1,
        false,
        0xda95_6bab,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Mini golf courses",
        "Trasy minigolfa",
        2,
        1,
        false,
        0xef2d_00a2,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Basketball hoops",
        "Kosze do koszykówki",
        90,
        1,
        false,
        0x5768_2bab,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Drone time trials",
        "Próby czasowe dronem",
        42,
        1,
        false,
        0xed95_c41d,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Stunts",
        "Akrobacje",
        300,
        1,
        false,
        0x0a1a_8fe7,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Challenges",
        "Wyzwania",
        70,
        1,
        false,
        0xa1a4_b648,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        1,
        "Bret's target decks",
        "Tarcze Breta",
        15,
        1,
        false,
        0xa49f_352b,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        2,
        "Vehicles scanned",
        "Zeskanowane pojazdy",
        200,
        1,
        false,
        0x7fda_f325,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        2,
        "Standard weapons found",
        "Znalezione bronie standardowe",
        50,
        1,
        false,
        0x7f85_cc27,
        CountPolicy::EstimateFromPercent,
    ),
    checklist_item(
        2,
        "Animals studied",
        "Zbadane zwierzęta",
        100,
        1,
        false,
        0xe759_c3f0,
        CountPolicy::EstimateFromPercent,
    ),
];

pub const CATEGORIES: [(u32, &str); 35] = {
    let mut out = [(0, ""); 35];
    let mut i = 0;
    while i < CHECKLIST.len() {
        out[i] = (CHECKLIST[i].qualifier, CHECKLIST[i].label_en);
        i += 1;
    }
    out
};

pub const CATEGORIES_PL: [&str; 35] = {
    let mut out = [""; 35];
    let mut i = 0;
    while i < CHECKLIST.len() {
        out[i] = CHECKLIST[i].label_pl;
        i += 1;
    }
    out
};

pub fn category_label(hash: u32, polish: bool) -> Option<&'static str> {
    let item = CHECKLIST.iter().find(|item| item.qualifier == hash)?;
    Some(if polish { item.label_pl } else { item.label_en })
}

pub fn estimate_count(item: &ChecklistItem, percent: Option<f32>) -> CountEstimate {
    estimate_count_for_target(item.target, item.count_policy, percent)
}

fn estimate_count_for_target(
    target: u32,
    policy: CountPolicy,
    percent: Option<f32>,
) -> CountEstimate {
    if policy == CountPolicy::DirectPercent {
        return CountEstimate::Unknown;
    }
    let Some(percent) = percent.filter(|p| p.is_finite() && (0.0..=100.5).contains(p)) else {
        return CountEstimate::Unknown;
    };
    if percent <= 0.0 {
        return CountEstimate::Exact(0);
    }
    if percent >= 100.0 {
        return CountEstimate::Exact(target);
    }
    if matches!(policy, CountPolicy::NonLinear | CountPolicy::DirectPercent) {
        return CountEstimate::Unknown;
    }
    let count = (target as f64 * percent as f64 / 100.0).round() as u32;
    // A rounded estimate must not visually complete an activity whose raw value is < 100%.
    CountEstimate::Approximate(count.min(target.saturating_sub(1)))
}

/// Only ID 27 has a runtime-correlated checklist association. Other COUNTS mappings from Sumo
/// remain source references and must not replace the game's raw percentage on achievement cards.
pub fn estimate_achievement_count(id: u32, percent: u8) -> Option<CountEstimate> {
    let (target, policy) = match id {
        27 => (18, CountPolicy::EstimateFromPercent),
        _ => return None,
    };
    Some(estimate_count_for_target(
        target,
        policy,
        Some(percent as f32),
    ))
}

pub fn group_weight(group: u8) -> u16 {
    CHECKLIST
        .iter()
        .filter(|item| item.group == group)
        .map(|item| item.weight as u16)
        .sum()
}

/// Category completion is meaningful only when every underlying checklist percentage is known.
pub fn weighted_group_progress(group: u8, values: &HashMap<u32, f32>) -> Option<f32> {
    let mut weight = 0.0f32;
    let mut done = 0.0f32;
    for item in CHECKLIST.iter().filter(|item| item.group == group) {
        let percent = values
            .get(&item.qualifier)
            .copied()
            .filter(|p| p.is_finite() && (0.0..=100.5).contains(p))?;
        let item_weight = item.weight as f32;
        weight += item_weight;
        done += item_weight * percent.clamp(0.0, 100.0);
    }
    (weight > 0.0).then_some(done / weight)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapshotStatus {
    #[default]
    Unknown,
    Scanning,
    Current,
    Stale,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Snapshot {
    pub status: SnapshotStatus,
    pub values: HashMap<u32, f32>,
}

/// Hash-linked raw row from the shared stat arrays. `owner_index` and `value_bits` intentionally
/// stay undecoded until their runtime meaning and type have been validated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SharedStatEntry {
    pub stat_name: u32,
    pub qualifier: u32,
    pub owner_index: u32,
    pub value_bits: u32,
}

const TABLE_MAX: usize = 8192;
/// A total-progress stat should only refer to a small subset of the qualifier name table.
/// This keeps reads bounded even if a candidate header describes a very large table.
const MAX_RELEVANT_QUALIFIERS: usize = 256;
const MAX_QUALIFIER_READ_BYTES: usize = 4096;

#[derive(Clone, Copy, Debug)]
struct Block {
    off: usize,
    data: usize,
    header_size: usize,
    size: Option<usize>,
    n: usize,
}

#[derive(Clone, Copy, Debug)]
struct CachedTable {
    stat_names: Block,
    qualifier_names: Block,
    rows: [Block; 4],
    total_index: usize,
}

struct ParsedTable {
    values: HashMap<u32, f32>,
    location: CachedTable,
}

#[derive(Clone, Copy, Debug)]
#[cfg(windows)]
struct CachedRegion {
    base: usize,
    size: usize,
    table: CachedTable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CacheReject {
    HeaderRead,
    HeaderChanged,
    Bounds,
    StatNameChanged,
    ArrayRead,
    TooManyQualifiers,
    MissingTotal,
    ConflictingRows,
    TooFewKnownQualifiers,
}

impl CacheReject {
    #[cfg(windows)]
    fn as_str(self) -> &'static str {
        match self {
            Self::HeaderRead => "header-read-failed",
            Self::HeaderChanged => "header-validation-failed",
            Self::Bounds => "cached-offset-out-of-bounds",
            Self::StatNameChanged => "totalprogressmade-index-changed",
            Self::ArrayRead => "cached-array-read-failed",
            Self::TooManyQualifiers => "too-many-relevant-qualifiers",
            Self::MissingTotal => "total-row-missing",
            Self::ConflictingRows => "conflicting-duplicate-rows",
            Self::TooFewKnownQualifiers => "known-qualifiers-below-validation-threshold",
        }
    }

    #[cfg(windows)]
    fn is_read_error(self) -> bool {
        matches!(self, Self::HeaderRead | Self::ArrayRead)
    }
}

fn validate_cached_block(
    base: u64,
    region_size: usize,
    block: Block,
    read: &mut impl FnMut(u64, &mut [u8]) -> bool,
) -> Result<(), CacheReject> {
    let header_end = block.off.checked_add(16).ok_or(CacheReject::Bounds)?;
    if header_end > region_size || block.data != header_end {
        return Err(CacheReject::Bounds);
    }
    let data_len = block.n.checked_mul(4).ok_or(CacheReject::Bounds)?;
    if !block
        .data
        .checked_add(data_len)
        .is_some_and(|end| end <= region_size)
    {
        return Err(CacheReject::Bounds);
    }
    let address = base
        .checked_add(block.off as u64)
        .ok_or(CacheReject::Bounds)?;
    let mut header = [0u8; 8];
    if !read(address, &mut header) {
        return Err(CacheReject::HeaderRead);
    }
    if word(&header, 0) != address as u32 || word(&header, 4) as usize != block.header_size {
        return Err(CacheReject::HeaderChanged);
    }
    Ok(())
}

fn read_cached_words(
    base: u64,
    region_size: usize,
    block: Block,
    read: &mut impl FnMut(u64, &mut [u8]) -> bool,
    raw: &mut Vec<u8>,
    words: &mut Vec<u32>,
) -> Result<(), CacheReject> {
    let byte_len = block.n.checked_mul(4).ok_or(CacheReject::Bounds)?;
    if !block
        .data
        .checked_add(byte_len)
        .is_some_and(|end| end <= region_size)
    {
        return Err(CacheReject::Bounds);
    }
    let address = base
        .checked_add(block.data as u64)
        .ok_or(CacheReject::Bounds)?;
    raw.resize(byte_len, 0);
    if !read(address, raw) {
        return Err(CacheReject::ArrayRead);
    }
    words.resize(block.n, 0);
    for (out, chunk) in words.iter_mut().zip(raw.chunks_exact(4)) {
        *out = u32::from_le_bytes(chunk.try_into().expect("word"));
    }
    Ok(())
}

#[derive(Clone, Copy, Default)]
struct ReadProfile {
    header_validation_us: u64,
    table_read_us: u64,
    value_parse_us: u64,
}

fn elapsed_us(start: std::time::Instant) -> u64 {
    start.elapsed().as_micros().min(u64::MAX as u128) as u64
}

/// Read only qualifier hashes referenced by the total-progress rows. The name table can be
/// tens of MiB, while the checklist uses only a few dozen entries. Adjacent indexes are batched.
fn read_qualifier_subset(
    base: u64,
    block: Block,
    read: &mut impl FnMut(u64, &mut [u8]) -> bool,
    scratch: &mut ParseScratch,
) -> Result<(), CacheReject> {
    scratch.qualifier_indices.sort_unstable();
    scratch.qualifier_indices.dedup();
    if scratch.qualifier_indices.len() > MAX_RELEVANT_QUALIFIERS {
        return Err(CacheReject::TooManyQualifiers);
    }
    scratch.qualifier_entries.clear();

    let mut first = 0;
    while first < scratch.qualifier_indices.len() {
        let start_index = scratch.qualifier_indices[first];
        if start_index >= block.n {
            return Err(CacheReject::Bounds);
        }
        let mut end = first + 1;
        while end < scratch.qualifier_indices.len()
            && scratch.qualifier_indices[end]
                == scratch.qualifier_indices[end - 1].saturating_add(1)
            && scratch.qualifier_indices[end]
                .saturating_sub(start_index)
                .saturating_add(1)
                .checked_mul(4)
                .is_some_and(|len| len <= MAX_QUALIFIER_READ_BYTES)
        {
            end += 1;
        }
        let end_index = scratch.qualifier_indices[end - 1];
        let byte_len = end_index
            .checked_sub(start_index)
            .and_then(|n| n.checked_add(1))
            .and_then(|n| n.checked_mul(4))
            .ok_or(CacheReject::Bounds)?;
        let offset = block
            .data
            .checked_add(start_index.checked_mul(4).ok_or(CacheReject::Bounds)?)
            .ok_or(CacheReject::Bounds)?;
        let address = base.checked_add(offset as u64).ok_or(CacheReject::Bounds)?;
        scratch.raw.resize(byte_len, 0);
        if !read(address, &mut scratch.raw) {
            return Err(CacheReject::ArrayRead);
        }
        for &index in &scratch.qualifier_indices[first..end] {
            scratch
                .qualifier_entries
                .push((index, word(&scratch.raw, (index - start_index) * 4)));
        }
        first = end;
    }
    Ok(())
}

/// Refresh a previously validated table by rereading its exact headers and arrays. The returned
/// values are fresh; callers must retain them only as the latest snapshot, never as current data
/// after a failed read.
fn read_cached_table(
    base: u64,
    region_size: usize,
    table: CachedTable,
    known: &[u32],
    read: &mut impl FnMut(u64, &mut [u8]) -> bool,
    scratch: &mut ParseScratch,
    profile: &mut ReadProfile,
) -> Result<HashMap<u32, f32>, CacheReject> {
    let stage = std::time::Instant::now();
    if known.is_empty() || table.total_index >= table.stat_names.n {
        return Err(CacheReject::Bounds);
    }
    validate_cached_block(base, region_size, table.stat_names, read)?;
    validate_cached_block(base, region_size, table.qualifier_names, read)?;
    for block in table.rows {
        validate_cached_block(base, region_size, block, read)?;
    }
    profile.header_validation_us += elapsed_us(stage);

    let stage = std::time::Instant::now();
    let stat_name_addr = base
        .checked_add(table.stat_names.data as u64)
        .and_then(|addr| addr.checked_add((table.total_index * 4) as u64))
        .ok_or(CacheReject::Bounds)?;
    scratch.raw.resize(4, 0);
    if !read(stat_name_addr, &mut scratch.raw) {
        return Err(CacheReject::ArrayRead);
    }
    if word(&scratch.raw, 0) != TOTAL_PROGRESS {
        return Err(CacheReject::StatNameChanged);
    }
    let rows = table.rows[0].n;
    if rows == 0 || rows > MAX_STAT_ROWS || table.rows.iter().any(|block| block.n != rows) {
        return Err(CacheReject::Bounds);
    }
    read_cached_words(
        base,
        region_size,
        table.rows[0],
        read,
        &mut scratch.raw,
        &mut scratch.names,
    )?;
    read_cached_words(
        base,
        region_size,
        table.rows[1],
        read,
        &mut scratch.raw,
        &mut scratch.qualifiers,
    )?;
    read_cached_words(
        base,
        region_size,
        table.rows[2],
        read,
        &mut scratch.raw,
        &mut scratch.owners,
    )?;
    scratch.qualifier_indices.clear();
    for row in 0..rows {
        if scratch.names[row] as usize == table.total_index
            && scratch.owners[row] == 0
            && (scratch.qualifiers[row] as usize) < table.qualifier_names.n
        {
            scratch
                .qualifier_indices
                .push(scratch.qualifiers[row] as usize);
        }
    }
    read_qualifier_subset(base, table.qualifier_names, read, scratch)?;
    let value_block = table.rows[3];
    let value_len = rows.checked_mul(4).ok_or(CacheReject::Bounds)?;
    if !value_block
        .data
        .checked_add(value_len)
        .is_some_and(|end| end <= region_size)
    {
        return Err(CacheReject::Bounds);
    }
    let value_addr = base
        .checked_add(value_block.data as u64)
        .ok_or(CacheReject::Bounds)?;
    scratch.raw.resize(value_len, 0);
    if !read(value_addr, &mut scratch.raw) {
        return Err(CacheReject::ArrayRead);
    }
    profile.table_read_us += elapsed_us(stage);

    let stage = std::time::Instant::now();
    let mut found = HashMap::new();
    for row in 0..rows {
        if scratch.names[row] as usize != table.total_index || scratch.owners[row] != 0 {
            continue;
        }
        let qualifier_index = scratch.qualifiers[row] as usize;
        let Ok(entry) = scratch
            .qualifier_entries
            .binary_search_by_key(&qualifier_index, |(index, _)| *index)
        else {
            continue;
        };
        let hash = scratch.qualifier_entries[entry].1;
        if hash != 0 && !known.contains(&hash) {
            continue;
        }
        let percent = f32::from_bits(word(&scratch.raw, row * 4));
        if !percent.is_finite() || !(0.0..=100.5).contains(&percent) {
            continue;
        }
        if found
            .insert(hash, percent)
            .is_some_and(|old| (old - percent).abs() >= 0.001)
        {
            return Err(CacheReject::ConflictingRows);
        }
    }
    if !found.contains_key(&0) {
        return Err(CacheReject::MissingTotal);
    }
    if found.keys().filter(|hash| known.contains(hash)).count() < known.len().div_ceil(2) {
        return Err(CacheReject::TooFewKnownQualifiers);
    }
    profile.value_parse_us += elapsed_us(stage);
    let stage = std::time::Instant::now();
    validate_cached_block(base, region_size, table.stat_names, read)?;
    validate_cached_block(base, region_size, table.qualifier_names, read)?;
    for block in table.rows {
        validate_cached_block(base, region_size, block, read)?;
    }
    profile.header_validation_us += elapsed_us(stage);
    Ok(found)
}

fn word(m: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(m[at..at + 4].try_into().expect("bounded word"))
}

fn blocks(m: &[u8], base: u64) -> Vec<Block> {
    let mut out = Vec::new();
    let mut off = (16 - (base % 16) as usize) % 16;
    while off.checked_add(16).is_some_and(|end| end <= m.len()) {
        if word(m, off) == (base.wrapping_add(off as u64)) as u32 {
            let size = word(m, off + 4) as usize;
            let data = off + 16;
            if size >= 8 {
                let fits = data.checked_add(size).is_some_and(|end| end <= m.len());
                let n = if fits {
                    (size - 8) / 4
                } else {
                    TABLE_MAX.min((m.len() - data) / 4)
                };
                out.push(Block {
                    off,
                    data,
                    header_size: size,
                    size: fits.then_some(size),
                    n,
                });
            }
        }
        off += 16;
    }
    out
}

const MAX_STAT_ROWS: usize = 65_536;

/// Select the first address-sorted region containing or following a continuation cursor, wrapping
/// only when that cursor is beyond the current region list. This tolerates changed region bounds.
fn cursor_region_index(regions: &[(usize, usize)], cursor: usize) -> usize {
    if regions.is_empty() || cursor == 0 {
        return 0;
    }
    let index = regions.partition_point(|(base, size)| base.saturating_add(*size) <= cursor);
    if index == regions.len() {
        0
    } else {
        index
    }
}

#[cfg(any(windows, test))]
fn skip_scanned_cache_region(skipped: &mut Option<(usize, usize)>, region: (usize, usize)) -> bool {
    if *skipped == Some(region) {
        *skipped = None;
        true
    } else {
        false
    }
}

#[derive(Default)]
struct ParseScratch {
    raw: Vec<u8>,
    names: Vec<u32>,
    qualifiers: Vec<u32>,
    owners: Vec<u32>,
    qualifier_indices: Vec<usize>,
    qualifier_entries: Vec<(usize, u32)>,
    summaries: Vec<(usize, Option<usize>)>,
}

/// Parses the stat arrays through a bounded read callback. Live reads inspect candidate chunks
/// and matching stat arrays; they never copy an entire game heap.
fn parse_blocks(
    bs: &[Block],
    base: u64,
    known: &[u32],
    read: &mut impl FnMut(u64, &mut [u8]) -> bool,
    scratch: &mut ParseScratch,
) -> Option<ParsedTable> {
    if bs.is_empty() || known.is_empty() {
        return None;
    }
    scratch.summaries.clear();
    for block in bs {
        let n = block.n.min(TABLE_MAX);
        scratch.raw.resize(n.checked_mul(4)?, 0);
        if !read(base.checked_add(block.data as u64)?, &mut scratch.raw) {
            scratch.summaries.push((0, None));
            continue;
        }
        let mut score = 0;
        let mut total_index = None;
        for i in 0..n {
            let value = word(&scratch.raw, i * 4);
            score += usize::from(known.contains(&value));
            if value == TOTAL_PROGRESS {
                total_index = Some(i);
            }
        }
        scratch.summaries.push((score, total_index));
    }

    let threshold = known.len().div_ceil(2);
    let mut best: Option<(usize, usize)> = None;
    let mut tied = false;
    for (index, (score, _)) in scratch.summaries.iter().enumerate() {
        if *score < threshold {
            continue;
        }
        match best {
            None => best = Some((*score, index)),
            Some((best_score, _)) if *score > best_score => {
                best = Some((*score, index));
                tied = false;
            }
            Some((best_score, _)) if *score == best_score => tied = true,
            _ => {}
        }
    }
    let (_, qualifier_index) = best?;
    if tied {
        return None;
    }
    let qualifier_block = bs[qualifier_index];

    let mut accepted: Option<ParsedTable> = None;
    for name_index in 0..scratch.summaries.len() {
        let Some(total_index) = scratch.summaries[name_index].1 else {
            continue;
        };
        for start in 0..bs.len() {
            let first = &bs[start];
            let Some(size) = first.size else { continue };
            let mut run = [usize::MAX; 4];
            run[0] = start;
            let mut count = 1;
            for next in start + 1..bs.len() {
                let last = &bs[run[count - 1]];
                let Some(end) = last
                    .data
                    .checked_add(size)
                    .and_then(|v| v.checked_add(0x80))
                else {
                    break;
                };
                if bs[next].off > end || count == 4 {
                    break;
                }
                if bs[next].size == Some(size) {
                    run[count] = next;
                    count += 1;
                }
            }
            if count != 4 {
                continue;
            }
            let rows = first.n;
            let Some(byte_len) = rows.checked_mul(4) else {
                continue;
            };
            if rows == 0 || rows > MAX_STAT_ROWS {
                continue;
            }
            scratch.names.resize(rows, 0);
            scratch.qualifiers.resize(rows, 0);
            scratch.owners.resize(rows, 0);
            let mut valid = true;
            for (slot, target) in [
                (run[0], &mut scratch.names),
                (run[1], &mut scratch.qualifiers),
                (run[2], &mut scratch.owners),
            ] {
                scratch.raw.resize(byte_len, 0);
                if !read(base.checked_add(bs[slot].data as u64)?, &mut scratch.raw) {
                    valid = false;
                    break;
                }
                for (i, chunk) in scratch.raw.chunks_exact(4).enumerate() {
                    target[i] = u32::from_le_bytes(chunk.try_into().expect("word"));
                }
            }
            if !valid {
                continue;
            }
            scratch.qualifier_indices.clear();
            for row in 0..rows {
                if scratch.names[row] as usize == total_index && scratch.owners[row] == 0 {
                    let q = scratch.qualifiers[row] as usize;
                    if q < qualifier_block.n {
                        scratch.qualifier_indices.push(q);
                    }
                }
            }
            if read_qualifier_subset(base, qualifier_block, read, scratch).is_err() {
                continue;
            }
            scratch.raw.resize(byte_len, 0);
            if !read(base.checked_add(bs[run[3]].data as u64)?, &mut scratch.raw) {
                continue;
            }
            let mut found = HashMap::new();
            let mut conflict = false;
            for row in 0..rows {
                if scratch.names[row] as usize != total_index || scratch.owners[row] != 0 {
                    continue;
                }
                let q = scratch.qualifiers[row] as usize;
                let Ok(entry) = scratch
                    .qualifier_entries
                    .binary_search_by_key(&q, |(index, _)| *index)
                else {
                    continue;
                };
                let hash = scratch.qualifier_entries[entry].1;
                if hash != 0 && !known.contains(&hash) {
                    continue;
                }
                let percent = f32::from_bits(word(&scratch.raw, row * 4));
                if !percent.is_finite() || !(0.0..=100.5).contains(&percent) {
                    continue;
                }
                if found
                    .insert(hash, percent)
                    .is_some_and(|old| (old - percent).abs() >= 0.001)
                {
                    conflict = true;
                    break;
                }
            }
            let known_found = found.keys().filter(|q| known.contains(q)).count();
            if !conflict && found.contains_key(&0) && known_found >= threshold {
                if accepted.as_ref().is_some_and(|old| old.values != found) {
                    return None;
                }
                accepted = Some(ParsedTable {
                    values: found,
                    location: CachedTable {
                        stat_names: bs[name_index],
                        qualifier_names: qualifier_block,
                        rows: [bs[run[0]], bs[run[1]], bs[run[2]], bs[run[3]]],
                        total_index,
                    },
                });
            }
        }
    }
    accepted
}

/// Parses a synthetic or already copied region through the same bounded parser used by the live
/// reader. This exists for offline fixture tests; the diagnostic scanner does not call it with a
/// full live heap copy.
pub fn parse_region(m: &[u8], base: u64, known: &[u32]) -> Option<HashMap<u32, f32>> {
    let bs = blocks(m, base);
    let mut scratch = ParseScratch::default();
    parse_blocks(
        &bs,
        base,
        known,
        &mut |addr, out| {
            let Some(delta) = addr.checked_sub(base) else {
                return false;
            };
            let Ok(offset) = usize::try_from(delta) else {
                return false;
            };
            let Some(end) = offset.checked_add(out.len()) else {
                return false;
            };
            let Some(src) = m.get(offset..end) else {
                return false;
            };
            out.copy_from_slice(src);
            true
        },
        &mut scratch,
    )
    .map(|parsed| parsed.values)
}

/// Experimental full-table extraction for the shared four-array layout. It uses the same
/// structural validation and source-qualifier check as the completion reader, then reads each
/// aligned array once and returns every row, not just `totalprogressmade`. This is a parser POC;
/// the live worker does not call it yet, and the raw value/owner semantics remain unverified.
pub fn parse_shared_stats_region(
    m: &[u8],
    base: u64,
    known: &[u32],
) -> Option<Vec<SharedStatEntry>> {
    let bs = blocks(m, base);
    let mut scratch = ParseScratch::default();
    let mut read = |addr: u64, out: &mut [u8]| {
        let Some(offset) = addr.checked_sub(base).and_then(|v| usize::try_from(v).ok()) else {
            return false;
        };
        let Some(end) = offset.checked_add(out.len()) else {
            return false;
        };
        let Some(src) = m.get(offset..end) else {
            return false;
        };
        out.copy_from_slice(src);
        true
    };
    let parsed = parse_blocks(&bs, base, known, &mut read, &mut scratch)?;
    let table = parsed.location;
    let rows = table.rows[0].n;
    if rows == 0 || rows > MAX_STAT_ROWS || table.rows.iter().any(|block| block.n != rows) {
        return None;
    }

    let mut stat_names = Vec::new();
    read_cached_words(
        base,
        m.len(),
        table.stat_names,
        &mut read,
        &mut scratch.raw,
        &mut stat_names,
    )
    .ok()?;
    let mut qualifiers = Vec::new();
    read_cached_words(
        base,
        m.len(),
        table.qualifier_names,
        &mut read,
        &mut scratch.raw,
        &mut qualifiers,
    )
    .ok()?;

    let mut indexes = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    for (block, out) in table.rows.into_iter().zip(indexes.iter_mut()) {
        read_cached_words(base, m.len(), block, &mut read, &mut scratch.raw, out).ok()?;
    }
    let [stat_indexes, qualifier_indexes, owners, values] = indexes;
    let mut entries = Vec::with_capacity(rows);
    for row in 0..rows {
        let stat_name = *stat_names.get(stat_indexes[row] as usize)?;
        let qualifier = *qualifiers.get(qualifier_indexes[row] as usize)?;
        entries.push(SharedStatEntry {
            stat_name,
            qualifier,
            owner_index: owners[row],
            value_bits: values[row],
        });
    }
    Some(entries)
}

#[cfg(windows)]
pub mod live {
    use super::*;
    #[cfg(feature = "diagnostics")]
    use crate::stats_hash_db_catalog as hash_db_catalog;
    #[cfg(feature = "diagnostics")]
    use crate::win::{
        GetAsyncKeyState, GetCurrentProcessId, GetForegroundWindow, GetWindowThreadProcessId,
        HANDLE,
    };
    use crate::win::{
        GetCurrentProcess, ReadProcessMemory, VirtualQuery, MEMORY_BASIC_INFORMATION,
    };
    #[cfg(feature = "diagnostics")]
    use std::collections::BTreeMap;
    #[cfg(feature = "diagnostics")]
    use std::collections::HashSet;
    use std::ffi::c_void;
    #[cfg(feature = "diagnostics")]
    use std::fs::OpenOptions;
    #[cfg(feature = "diagnostics")]
    use std::io::{BufRead, BufReader, BufWriter, Write};
    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::OnceLock;
    use std::time::Instant;
    #[cfg(feature = "diagnostics")]
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    const CHUNK_SIZE: usize = 1024 * 1024;
    const MAX_REGION: usize = 128 * 1024 * 1024;
    const MAX_TOTAL_SCAN: usize = 1024 * 1024 * 1024;
    #[cfg(feature = "diagnostics")]
    const VK_F1: i32 = 0x70;
    #[cfg(feature = "diagnostics")]
    const VK_F2: i32 = 0x71;
    #[cfg(feature = "diagnostics")]
    const VK_F3: i32 = 0x72;
    #[cfg(feature = "diagnostics")]
    const KEY_DOWN: i16 = i16::MIN;

    static REQUEST: OnceLock<Sender<Request>> = OnceLock::new();
    /// Next unsearched address after a budget stop; zero starts a new address-space pass.
    static NEXT_REGION: AtomicUsize = AtomicUsize::new(0);
    /// Read errors carried across budget-limited requests until a full pass is completed.
    static PASS_READ_FAILURES: AtomicUsize = AtomicUsize::new(0);
    static REPORT_SEQ: AtomicU64 = AtomicU64::new(0);
    static SNAPSHOT_SEQ: AtomicU64 = AtomicU64::new(0);
    #[cfg(feature = "diagnostics")]
    static CAPTURE_SEQ: AtomicU64 = AtomicU64::new(0);
    static COMPLETION_ACTIVE: AtomicBool = AtomicBool::new(false);
    static UI_UPDATE: std::sync::Mutex<Option<Snapshot>> = std::sync::Mutex::new(None);
    #[cfg(feature = "diagnostics")]
    static DIAGNOSTIC_SESSION_ID: OnceLock<String> = OnceLock::new();
    #[cfg(feature = "diagnostics")]
    static DIAGNOSTIC_DICTIONARY_IDS: OnceLock<std::sync::Mutex<HashSet<u64>>> = OnceLock::new();

    #[derive(Clone, Copy)]
    enum Request {
        #[cfg(feature = "diagnostics")]
        Snapshot,
        Completion,
        #[cfg(feature = "diagnostics")]
        ResetBaseline,
    }

    #[cfg(feature = "diagnostics")]
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct FileTime {
        low: u32,
        high: u32,
    }

    #[cfg(feature = "diagnostics")]
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> HANDLE;
        fn GetThreadTimes(
            thread: HANDLE,
            creation: *mut FileTime,
            exit: *mut FileTime,
            kernel: *mut FileTime,
            user: *mut FileTime,
        ) -> i32;
    }

    #[cfg(feature = "diagnostics")]
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct ProcessMemoryCountersEx {
        cb: u32,
        page_fault_count: u32,
        peak_working_set_size: usize,
        working_set_size: usize,
        quota_peak_paged_pool_usage: usize,
        quota_paged_pool_usage: usize,
        quota_peak_non_paged_pool_usage: usize,
        quota_non_paged_pool_usage: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }

    #[cfg(feature = "diagnostics")]
    #[link(name = "kernel32")]
    extern "system" {
        #[link_name = "K32GetProcessMemoryInfo"]
        fn get_process_memory_info(
            process: HANDLE,
            counters: *mut ProcessMemoryCountersEx,
            size: u32,
        ) -> i32;
    }

    #[derive(Default)]
    struct Scratch {
        chunk: Vec<u8>,
        blocks: Vec<Block>,
        regions: Vec<(usize, usize)>,
        parser: ParseScratch,
    }

    #[derive(Default)]
    struct Metrics {
        regions_total: usize,
        regions_scanned: usize,
        enumeration_skipped: bool,
        scan_path: &'static str,
        region_enumeration_us: u64,
        cached_header_validation_us: u64,
        cached_table_read_us: u64,
        cached_value_parse_us: u64,
        block_header_scan_us: u64,
        region_scan_us: u64,
        bytes_scanned: usize,
        bytes_copied: usize,
        read_failures: usize,
        start_address: usize,
        last_address: usize,
        cached_hint_address: usize,
        next_address: usize,
        stop_reason: &'static str,
        reject_reason: &'static str,
        reject_address: usize,
        completed: bool,
    }

    #[cfg(feature = "diagnostics")]
    #[derive(Clone, Copy)]
    struct SharedGroupHeader {
        blocks: [Block; 4],
        overlaps: bool,
        row_count: usize,
        value_width_bytes: usize,
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_group_headers(blocks: &[Block]) -> Vec<SharedGroupHeader> {
        fn payload_bytes(block: Block) -> Option<usize> {
            block.size?.checked_sub(8)
        }

        fn follows(previous: Block, next: Block) -> bool {
            previous
                .data
                .checked_add(previous.header_size)
                .and_then(|end| end.checked_add(0x80))
                .is_some_and(|end| next.off <= end)
        }

        let mut candidates = Vec::<SharedGroupHeader>::new();
        for first in 0..blocks.len() {
            let first_block = blocks[first];
            let Some(index_bytes) = payload_bytes(first_block) else {
                continue;
            };
            if index_bytes == 0 || index_bytes % 4 != 0 {
                continue;
            }
            let rows = index_bytes / 4;
            if first_block.n != rows {
                continue;
            }

            for second in first + 1..blocks.len() {
                let second_block = blocks[second];
                if !follows(first_block, second_block) {
                    break;
                }
                if payload_bytes(second_block) != Some(index_bytes) || second_block.n != rows {
                    continue;
                }
                for third in second + 1..blocks.len() {
                    let third_block = blocks[third];
                    if !follows(second_block, third_block) {
                        break;
                    }
                    if payload_bytes(third_block) != Some(index_bytes) || third_block.n != rows {
                        continue;
                    }
                    for fourth in third + 1..blocks.len() {
                        let value_block = blocks[fourth];
                        if !follows(third_block, value_block) {
                            break;
                        }
                        let Some(value_bytes) = payload_bytes(value_block) else {
                            continue;
                        };
                        let Some(width_bytes) = value_bytes.checked_div(rows) else {
                            continue;
                        };
                        if !matches!(width_bytes, 1 | 2 | 4 | 8)
                            || width_bytes.checked_mul(rows) != Some(value_bytes)
                        {
                            continue;
                        }
                        let candidate = [first_block, second_block, third_block, value_block];
                        if candidates.iter().any(|group| {
                            group.blocks.map(|block| block.off) == candidate.map(|block| block.off)
                        }) {
                            continue;
                        }
                        candidates.push(SharedGroupHeader {
                            blocks: candidate,
                            overlaps: false,
                            row_count: rows,
                            value_width_bytes: width_bytes,
                        });
                    }
                }
            }
        }
        candidates.sort_by_key(|group| group.blocks[0].off);
        let offsets = candidates
            .iter()
            .map(|group| group.blocks.map(|block| block.off))
            .collect::<Vec<_>>();
        for (index, group) in candidates.iter_mut().enumerate() {
            group.overlaps = offsets.iter().enumerate().any(|(other, candidate)| {
                other != index
                    && group
                        .blocks
                        .iter()
                        .any(|block| candidate.contains(&block.off))
            });
        }
        candidates
    }

    #[cfg(feature = "diagnostics")]
    fn read_diagnostic_values(
        base: u64,
        region_size: usize,
        block: Block,
        rows: usize,
        width_bytes: usize,
        read: &mut impl FnMut(u64, &mut [u8]) -> bool,
        raw: &mut Vec<u8>,
        values: &mut Vec<u64>,
    ) -> Result<(), CacheReject> {
        let byte_len = rows.checked_mul(width_bytes).ok_or(CacheReject::Bounds)?;
        if block.size.and_then(|size| size.checked_sub(8)) != Some(byte_len)
            || !block
                .data
                .checked_add(byte_len)
                .is_some_and(|end| end <= region_size)
        {
            return Err(CacheReject::Bounds);
        }
        let address = base
            .checked_add(block.data as u64)
            .ok_or(CacheReject::Bounds)?;
        raw.resize(byte_len, 0);
        if !read(address, raw) {
            return Err(CacheReject::ArrayRead);
        }
        values.clear();
        values.reserve(rows);
        for chunk in raw.chunks_exact(width_bytes) {
            let mut bytes = [0u8; 8];
            bytes[..width_bytes].copy_from_slice(chunk);
            values.push(u64::from_le_bytes(bytes));
        }
        Ok(())
    }

    #[cfg(feature = "diagnostics")]
    fn validate_diagnostic_header(
        base: u64,
        region_size: usize,
        block: Block,
        read: &mut impl FnMut(u64, &mut [u8]) -> bool,
    ) -> Result<(), CacheReject> {
        let header_end = block.off.checked_add(16).ok_or(CacheReject::Bounds)?;
        let payload_len = block
            .size
            .and_then(|size| size.checked_sub(8))
            .ok_or(CacheReject::Bounds)?;
        if header_end > region_size
            || block.data != header_end
            || !block
                .data
                .checked_add(payload_len)
                .is_some_and(|end| end <= region_size)
        {
            return Err(CacheReject::Bounds);
        }
        let address = base
            .checked_add(block.off as u64)
            .ok_or(CacheReject::Bounds)?;
        let mut header = [0u8; 8];
        if !read(address, &mut header) {
            return Err(CacheReject::HeaderRead);
        }
        if word(&header, 0) != address as u32 || word(&header, 4) as usize != block.header_size {
            return Err(CacheReject::HeaderChanged);
        }
        Ok(())
    }

    #[cfg(feature = "diagnostics")]
    #[derive(Clone)]
    struct DictionaryCandidate {
        block: Block,
        fingerprint: u64,
        entry_count: usize,
        values: Vec<u32>,
        stat_hits: usize,
        qualifier_hits: usize,
        owner_hits: usize,
    }

    #[cfg(feature = "diagnostics")]
    #[derive(Clone)]
    struct DictionaryBinding {
        fingerprint: Option<u64>,
        hits: usize,
        status: &'static str,
        representation: &'static str,
        index_values: Vec<Option<u32>>,
    }

    #[cfg(feature = "diagnostics")]
    struct DiagnosticRow {
        group_fingerprint: u64,
        group_ordinal: usize,
        group_offset: usize,
        row_index: usize,
        stat_index: u32,
        stat_dictionary_id: Option<u64>,
        stat_hash: Option<u32>,
        stat_mapping_status: &'static str,
        qualifier_index: u32,
        qualifier_dictionary_id: Option<u64>,
        qualifier_hash: Option<u32>,
        qualifier_mapping_status: &'static str,
        owner_index: u32,
        owner_dictionary_id: Option<u64>,
        owner_hash: Option<u32>,
        owner_mapping_status: &'static str,
        value_width_bytes: usize,
        value_bits: u64,
        stat_source_type_mask: u8,
        stat_source_confidence: u8,
        qualifier_source_confidence: u8,
        owner_source_confidence: u8,
        stat_catalog_match: bool,
        qualifier_catalog_match: bool,
        owner_catalog_match: bool,
        screen_label_match: bool,
    }

    #[cfg(feature = "diagnostics")]
    struct DiagnosticGroup {
        group_id: String,
        fingerprint: u64,
        ordinal: usize,
        blocks: [Block; 4],
        row_count: usize,
        overlaps: bool,
        value_width_bytes: usize,
        stat: DictionaryBinding,
        qualifier: DictionaryBinding,
        owner: DictionaryBinding,
        screen_label_rows: usize,
        screen_label_distinct: usize,
    }

    #[cfg(feature = "diagnostics")]
    struct DictionaryEvidence {
        group_fingerprint: u64,
        group_id: String,
        kind: &'static str,
        candidate: usize,
        representation: &'static str,
        rows_in_range: usize,
        known_hash_hits: usize,
        binding_status: &'static str,
        selected: bool,
    }

    #[cfg(feature = "diagnostics")]
    struct DiagnosticCapture {
        rows: Vec<DiagnosticRow>,
        groups: Vec<DiagnosticGroup>,
        dictionaries: Vec<DictionaryCandidate>,
        evidence: Vec<DictionaryEvidence>,
        block_count: usize,
        bytes: usize,
        read_us: u64,
        header_scan_us: u64,
        owner_row_catalog_matches: usize,
        candidate_group_count: usize,
        rejected_overlap_count: usize,
        rejected_index_shape_count: usize,
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_fnv64(bytes: &[u8]) -> u64 {
        let mut hash = 0xcbf2_9ce4_8422_2325u64;
        for byte in bytes {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        hash
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_dictionary_fingerprint(words: &[u32]) -> u64 {
        let mut bytes = Vec::with_capacity(16 + words.len() * 4);
        bytes.extend_from_slice(b"STATDICT");
        bytes.extend_from_slice(&(words.len() as u64).to_le_bytes());
        for word in words {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
        diagnostic_fnv64(&bytes)
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_group_fingerprint(
        stat_indexes: &[u32],
        qualifier_indexes: &[u32],
        owner_indexes: &[u32],
        value_width_bytes: usize,
    ) -> u64 {
        let mut bytes = Vec::with_capacity(24 + stat_indexes.len() * 12);
        bytes.extend_from_slice(b"STATGROUP");
        bytes.extend_from_slice(&(stat_indexes.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&(value_width_bytes as u64).to_le_bytes());
        for column in [stat_indexes, qualifier_indexes, owner_indexes] {
            for index in column {
                bytes.extend_from_slice(&index.to_le_bytes());
            }
        }
        diagnostic_fnv64(&bytes)
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_known_hit(value: u32, kind: &str) -> bool {
        fn catalogs() -> &'static (HashSet<u32>, HashSet<u32>, HashSet<u32>) {
            static CATALOGS: OnceLock<(HashSet<u32>, HashSet<u32>, HashSet<u32>)> = OnceLock::new();
            CATALOGS.get_or_init(|| {
                (
                    hash_db_catalog::STAT_BASE_HASHES.iter().copied().collect(),
                    hash_db_catalog::STAT_QUALIFIER_HASHES
                        .iter()
                        .copied()
                        .collect(),
                    hash_db_catalog::STAT_OWNER_HASHES.iter().copied().collect(),
                )
            })
        }
        let catalogs = catalogs();
        match kind {
            "stat" => catalogs.0.contains(&value),
            "qualifier" => catalogs.1.contains(&value),
            "owner" => catalogs.2.contains(&value),
            _ => false,
        }
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_source_type_mask(hash: Option<u32>) -> u8 {
        let Some(hash) = hash else { return 0 };
        hash_db_catalog::STAT_BASE_HASHES
            .binary_search(&hash)
            .ok()
            .and_then(|index| hash_db_catalog::STAT_BASE_TYPE_MASKS.get(index).copied())
            .unwrap_or_default()
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_source_confidence(hash: Option<u32>, kind: &'static str) -> u8 {
        let Some(hash) = hash else { return 0 };
        let (hashes, confidence): (&[u32], &[u8]) = match kind {
            "stat" => (
                &hash_db_catalog::STAT_BASE_HASHES,
                &hash_db_catalog::STAT_BASE_CONFIDENCE,
            ),
            "qualifier" => (
                &hash_db_catalog::STAT_QUALIFIER_HASHES,
                &hash_db_catalog::STAT_QUALIFIER_CONFIDENCE,
            ),
            "owner" => (
                &hash_db_catalog::STAT_OWNER_HASHES,
                &hash_db_catalog::STAT_OWNER_CONFIDENCE,
            ),
            _ => return 0,
        };
        hashes
            .binary_search(&hash)
            .ok()
            .and_then(|index| confidence.get(index).copied())
            .unwrap_or_default()
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_screen_label_hit(base: u32, qualifier: u32, owner: u32) -> bool {
        hash_db_catalog::SCREEN_LABEL_TRIPLES
            .binary_search(&(base, qualifier, owner))
            .is_ok()
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_candidate_hits(values: &[u32], kind: &str) -> usize {
        values
            .iter()
            .filter(|value| diagnostic_known_hit(**value, kind))
            .count()
    }

    #[cfg(feature = "diagnostics")]
    struct BindingCandidate {
        candidate: usize,
        hits: usize,
        coverage: usize,
        representation: &'static str,
        index_values: Vec<Option<u32>>,
    }

    #[cfg(feature = "diagnostics")]
    const MAX_DIAGNOSTIC_INDEX: usize = 65_536;

    #[cfg(feature = "diagnostics")]
    fn diagnostic_sparse_index_map(
        values: &[u32],
        kind: &'static str,
        max_referenced_index: usize,
    ) -> Option<Vec<Option<u32>>> {
        if values.len() < 4 || values.len() % 2 != 0 {
            return None;
        }
        let pair_count = values.len() / 2;
        let mut best: Option<(usize, usize, Vec<Option<u32>>)> = None;
        for hash_first in [true, false] {
            let mut plausible = 0usize;
            let mut known_hashes = 0usize;
            let mut conflicts = 0usize;
            let mut mapped = vec![None; max_referenced_index.saturating_add(1)];
            let mut seen = HashSet::new();
            for pair in values.chunks_exact(2) {
                let (hash, index) = if hash_first {
                    (pair[0], pair[1] as usize)
                } else {
                    (pair[1], pair[0] as usize)
                };
                known_hashes += usize::from(diagnostic_known_hit(hash, kind));
                if index > MAX_DIAGNOSTIC_INDEX {
                    continue;
                }
                plausible += 1;
                if !seen.insert(index) {
                    if mapped
                        .get(index)
                        .is_some_and(|existing| existing.is_some_and(|value| value != hash))
                    {
                        conflicts += 1;
                    }
                }
                if let Some(slot) = mapped.get_mut(index) {
                    if slot.is_some_and(|value| value != hash) {
                        conflicts += 1;
                    } else {
                        *slot = Some(hash);
                    }
                }
            }
            let mostly_hashes = known_hashes.saturating_mul(2) >= pair_count;
            let mostly_indexes = plausible.saturating_mul(100) >= pair_count.saturating_mul(95);
            let mostly_unique = seen.len().saturating_mul(100) >= pair_count.saturating_mul(95);
            if !mostly_hashes || !mostly_indexes || !mostly_unique || conflicts > 0 {
                continue;
            }
            let score = (known_hashes, plausible);
            if best
                .as_ref()
                .is_none_or(|(best_hashes, best_plausible, _)| {
                    score > (*best_hashes, *best_plausible)
                })
            {
                best = Some((score.0, score.1, mapped));
            }
        }
        best.map(|(_, _, mapping)| mapping)
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_binding_candidates(
        indexes: &[u32],
        candidates: &[DictionaryCandidate],
        kind: &'static str,
    ) -> Vec<BindingCandidate> {
        let mut scored = Vec::new();
        let mut best_hits = 0usize;
        let max_index = indexes.iter().copied().max().unwrap_or_default() as usize;
        if max_index > MAX_DIAGNOSTIC_INDEX {
            return scored;
        }
        for (candidate_index, candidate) in candidates.iter().enumerate() {
            let mut interpretations = vec![(
                "dense-u32",
                candidate
                    .values
                    .iter()
                    .copied()
                    .map(Some)
                    .collect::<Vec<_>>(),
            )];
            if let Some(mapping) = diagnostic_sparse_index_map(&candidate.values, kind, max_index) {
                interpretations.push(("hash-index-pairs", mapping));
            }
            for (representation, index_values) in interpretations {
                let coverage = indexes
                    .iter()
                    .filter(|index| {
                        index_values
                            .get(**index as usize)
                            .is_some_and(Option::is_some)
                    })
                    .count();
                if coverage.saturating_mul(100) < indexes.len().saturating_mul(95) {
                    continue;
                }
                let hits = indexes
                    .iter()
                    .filter_map(|index| index_values.get(*index as usize).copied().flatten())
                    .filter(|value| diagnostic_known_hit(*value, kind))
                    .count();
                if hits > 0 {
                    best_hits = best_hits.max(hits);
                    scored.push(BindingCandidate {
                        candidate: candidate_index,
                        hits,
                        coverage,
                        representation,
                        index_values,
                    });
                }
            }
        }
        scored.retain(|candidate| candidate.hits == best_hits);
        scored
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_bindings(
        indexes: [&[u32]; 3],
        candidates: &[DictionaryCandidate],
    ) -> ([DictionaryBinding; 3], usize, usize) {
        let kinds = ["stat", "qualifier", "owner"];
        let options: [Vec<BindingCandidate>; 3] = std::array::from_fn(|slot| {
            diagnostic_binding_candidates(indexes[slot], candidates, kinds[slot])
        });
        let mut bindings = std::array::from_fn(|_| DictionaryBinding {
            fingerprint: None,
            hits: 0,
            status: "unresolved",
            representation: "unresolved",
            index_values: Vec::new(),
        });

        if options.iter().any(Vec::is_empty) {
            return (bindings, 0, 0);
        }

        let mut best_score: Option<(usize, usize)> = None;
        let mut best_options: [std::collections::BTreeSet<(u64, &'static str)>; 3] =
            std::array::from_fn(|_| std::collections::BTreeSet::new());
        for stat in &options[0] {
            for qualifier in &options[1] {
                for owner in &options[2] {
                    let mut matched_labels = std::collections::BTreeSet::new();
                    let mut label_rows = 0usize;
                    for row in 0..indexes[0].len() {
                        let (Some(base), Some(qualifier), Some(owner)) = (
                            stat.index_values
                                .get(indexes[0][row] as usize)
                                .copied()
                                .flatten(),
                            qualifier
                                .index_values
                                .get(indexes[1][row] as usize)
                                .copied()
                                .flatten(),
                            owner
                                .index_values
                                .get(indexes[2][row] as usize)
                                .copied()
                                .flatten(),
                        ) else {
                            continue;
                        };
                        let label = (base, qualifier, owner);
                        if diagnostic_screen_label_hit(label.0, label.1, label.2) {
                            label_rows += 1;
                            matched_labels.insert(label);
                        }
                    }
                    let score = (matched_labels.len(), label_rows);
                    let identities = [
                        (candidates[stat.candidate].fingerprint, stat.representation),
                        (
                            candidates[qualifier.candidate].fingerprint,
                            qualifier.representation,
                        ),
                        (
                            candidates[owner.candidate].fingerprint,
                            owner.representation,
                        ),
                    ];
                    match best_score {
                        None => {
                            best_score = Some(score);
                            for slot in 0..3 {
                                best_options[slot].insert(identities[slot]);
                            }
                        }
                        Some(best) if score > best => {
                            best_score = Some(score);
                            for slot in 0..3 {
                                best_options[slot].clear();
                                best_options[slot].insert(identities[slot]);
                            }
                        }
                        Some(best) if score == best => {
                            for slot in 0..3 {
                                best_options[slot].insert(identities[slot]);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        let (distinct_labels, label_rows) = best_score.unwrap_or_default();
        let label_supported = distinct_labels > 0;
        for slot in 0..3 {
            if best_options[slot].len() == 1 {
                let (fingerprint, representation) = *best_options[slot].first().unwrap();
                let selected = options[slot]
                    .iter()
                    .find(|option| {
                        candidates[option.candidate].fingerprint == fingerprint
                            && option.representation == representation
                    })
                    .expect("selected binding candidate");
                bindings[slot] = DictionaryBinding {
                    fingerprint: Some(fingerprint),
                    hits: selected.hits,
                    status: if label_supported {
                        "unique-screen-label-supported-candidate"
                    } else {
                        "unique-known-hash-candidate"
                    },
                    representation,
                    index_values: selected.index_values.clone(),
                };
            } else if best_options[slot].len() > 1 {
                let equivalent = |identity: &(u64, &'static str)| {
                    options[slot]
                        .iter()
                        .find(|option| {
                            candidates[option.candidate].fingerprint == identity.0
                                && option.representation == identity.1
                        })
                        .map(|option| {
                            indexes[slot]
                                .iter()
                                .map(|index| {
                                    option.index_values.get(*index as usize).copied().flatten()
                                })
                                .collect::<Vec<_>>()
                        })
                };
                let mut identities = best_options[slot].iter();
                let first = *identities.next().unwrap();
                let first_values = equivalent(&first);
                let same_row_mapping = first_values.is_some()
                    && identities.all(|identity| equivalent(identity) == first_values);
                if same_row_mapping {
                    let (fingerprint, representation) = first;
                    let selected = options[slot]
                        .iter()
                        .find(|option| {
                            candidates[option.candidate].fingerprint == fingerprint
                                && option.representation == representation
                        })
                        .expect("equivalent binding candidate");
                    bindings[slot] = DictionaryBinding {
                        fingerprint: Some(fingerprint),
                        hits: selected.hits,
                        status: if label_supported {
                            "equivalent-screen-label-supported-candidates"
                        } else {
                            "equivalent-known-hash-candidates"
                        },
                        representation,
                        index_values: selected.index_values.clone(),
                    };
                } else {
                    bindings[slot].hits = options[slot][0].hits;
                    bindings[slot].status = if label_supported {
                        "ambiguous-screen-label-supported-candidates"
                    } else {
                        "ambiguous-known-hash-candidates"
                    };
                }
            }
        }
        (bindings, label_rows, distinct_labels)
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_row_mapping_status(
        binding: &DictionaryBinding,
        mapped_hash: Option<u32>,
        kind: &'static str,
    ) -> &'static str {
        match (binding.fingerprint, mapped_hash) {
            (Some(_), None) => "selected-dictionary-index-out-of-range",
            (Some(_), Some(value)) if !diagnostic_known_hit(value, kind) => {
                "mapped-unrecognized-hash"
            }
            _ => binding.status,
        }
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_read_shared_tables(
        cached: CachedRegion,
        scratch: &mut Scratch,
        capture_id: u64,
    ) -> Option<DiagnosticCapture> {
        let started = Instant::now();
        // A cache hit skips parser discovery. Re-enumerate this small cached region before taking
        // dictionary/group evidence so the diagnostic does not use a stale block inventory.
        let mut header_metrics = Metrics::default();
        if !scan_region_headers(
            cached.base,
            cached.size,
            scratch,
            &mut header_metrics,
            false,
        ) {
            return None;
        }
        let mut bytes = header_metrics.bytes_copied;
        let mut parser_scratch = ParseScratch::default();
        let mut read = |addr: u64, out: &mut [u8]| {
            let Ok(addr) = usize::try_from(addr) else {
                return false;
            };
            if !read_into(addr, out) {
                return false;
            }
            bytes = bytes.saturating_add(out.len());
            true
        };

        struct PreparedGroup {
            header: SharedGroupHeader,
            stat_indexes: Vec<u32>,
            qualifier_indexes: Vec<u32>,
            owner_indexes: Vec<u32>,
            value_bits: Vec<u64>,
        }

        let headers = diagnostic_group_headers(&scratch.blocks);
        let candidate_group_count = headers.len();
        let mut rejected_overlap_count = 0usize;
        let mut rejected_index_shape_count = 0usize;
        let mut prepared = Vec::new();
        let mut excluded_blocks = HashSet::new();
        for header in headers.iter().copied() {
            for block in header.blocks {
                excluded_blocks.insert(block.off);
            }
            if header.overlaps {
                rejected_overlap_count += 1;
                continue;
            }
            let count = header.row_count;
            let mut columns = [Vec::new(), Vec::new(), Vec::new()];
            let mut valid = count > 0;
            for (block, column) in header.blocks[..3].iter().copied().zip(columns.iter_mut()) {
                if validate_cached_block(cached.base as u64, cached.size, block, &mut read).is_err()
                    || read_cached_words(
                        cached.base as u64,
                        cached.size,
                        block,
                        &mut read,
                        &mut parser_scratch.raw,
                        column,
                    )
                    .is_err()
                    || column.len() != count
                {
                    valid = false;
                    break;
                }
            }
            let mut value_bits = Vec::new();
            if !valid
                || validate_diagnostic_header(
                    cached.base as u64,
                    cached.size,
                    header.blocks[3],
                    &mut read,
                )
                .is_err()
                || read_diagnostic_values(
                    cached.base as u64,
                    cached.size,
                    header.blocks[3],
                    count,
                    header.value_width_bytes,
                    &mut read,
                    &mut parser_scratch.raw,
                    &mut value_bits,
                )
                .is_err()
            {
                continue;
            }
            let [stat_indexes, qualifier_indexes, owner_indexes] = columns;
            let plausible_index = |values: &[u32]| {
                values
                    .iter()
                    .filter(|value| **value as usize <= MAX_DIAGNOSTIC_INDEX)
                    .count()
            };
            let shape_ok = [
                plausible_index(&stat_indexes),
                plausible_index(&qualifier_indexes),
                plausible_index(&owner_indexes),
            ]
            .into_iter()
            .all(|in_range| in_range.saturating_mul(100) >= count.saturating_mul(95))
                && stat_indexes != qualifier_indexes
                && stat_indexes != owner_indexes
                && qualifier_indexes != owner_indexes;
            if !shape_ok {
                rejected_index_shape_count += 1;
                continue;
            }
            prepared.push(PreparedGroup {
                header,
                stat_indexes,
                qualifier_indexes,
                owner_indexes,
                value_bits,
            });
        }

        // Full typed hash catalogs are discovery anchors for dictionary arrays. Keep each whole
        // candidate so unknown words inside it remain available for remapping and review. Never
        // treat one of the accepted row arrays as its own dictionary candidate.
        let mut dictionaries = Vec::new();
        for block in scratch.blocks.iter().copied() {
            if excluded_blocks.contains(&block.off)
                || block.n == 0
                || block.n > TABLE_MAX
                || validate_cached_block(cached.base as u64, cached.size, block, &mut read).is_err()
            {
                continue;
            }
            let mut values = Vec::new();
            if read_cached_words(
                cached.base as u64,
                cached.size,
                block,
                &mut read,
                &mut parser_scratch.raw,
                &mut values,
            )
            .is_err()
            {
                continue;
            }
            let stat_hits = diagnostic_candidate_hits(&values, "stat");
            let qualifier_hits = diagnostic_candidate_hits(&values, "qualifier");
            let owner_hits = diagnostic_candidate_hits(&values, "owner");
            if stat_hits + qualifier_hits + owner_hits == 0 {
                continue;
            }
            dictionaries.push(DictionaryCandidate {
                block,
                fingerprint: diagnostic_dictionary_fingerprint(&values),
                entry_count: values.len(),
                values,
                stat_hits,
                qualifier_hits,
                owner_hits,
            });
        }

        let mut rows = Vec::new();
        let mut groups = Vec::new();
        let mut evidence = Vec::new();
        let mut fingerprint_ordinals = BTreeMap::<u64, usize>::new();
        for prepared in prepared {
            let PreparedGroup {
                header,
                stat_indexes,
                qualifier_indexes,
                owner_indexes,
                value_bits,
            } = prepared;
            let count = header.row_count;
            let fingerprint = diagnostic_group_fingerprint(
                &stat_indexes,
                &qualifier_indexes,
                &owner_indexes,
                header.value_width_bytes,
            );
            let ordinal = fingerprint_ordinals.entry(fingerprint).or_default();
            let group_ordinal = *ordinal;
            *ordinal += 1;
            let group_id = format!("c{capture_id}-g{}", groups.len());
            let (bindings, screen_label_rows, screen_label_distinct) = diagnostic_bindings(
                [&stat_indexes, &qualifier_indexes, &owner_indexes],
                &dictionaries,
            );
            let [stat, qualifier, owner] = bindings;
            for (kind, indexes, binding) in [
                ("stat", &stat_indexes, &stat),
                ("qualifier", &qualifier_indexes, &qualifier),
                ("owner", &owner_indexes, &owner),
            ] {
                for (candidate_index, candidate) in dictionaries.iter().enumerate() {
                    let kind_hits = match kind {
                        "stat" => candidate.stat_hits,
                        "qualifier" => candidate.qualifier_hits,
                        _ => candidate.owner_hits,
                    };
                    if kind_hits == 0 {
                        continue;
                    }
                    for option in diagnostic_binding_candidates(
                        indexes,
                        std::slice::from_ref(candidate),
                        kind,
                    ) {
                        evidence.push(DictionaryEvidence {
                            group_fingerprint: fingerprint,
                            group_id: group_id.clone(),
                            kind,
                            candidate: candidate_index,
                            representation: option.representation,
                            rows_in_range: option.coverage,
                            known_hash_hits: option.hits,
                            binding_status: binding.status,
                            selected: binding.fingerprint == Some(candidate.fingerprint)
                                && binding.representation == option.representation,
                        });
                    }
                }
            }
            for row_index in 0..count {
                let mapped = |binding: &DictionaryBinding, index: u32| {
                    binding
                        .fingerprint
                        .and_then(|_| binding.index_values.get(index as usize).copied().flatten())
                };
                let stat_hash = mapped(&stat, stat_indexes[row_index]);
                let qualifier_hash = mapped(&qualifier, qualifier_indexes[row_index]);
                let owner_hash = mapped(&owner, owner_indexes[row_index]);
                let stat_catalog_match =
                    stat_hash.is_some_and(|value| diagnostic_known_hit(value, "stat"));
                let qualifier_catalog_match =
                    qualifier_hash.is_some_and(|value| diagnostic_known_hit(value, "qualifier"));
                let owner_catalog_match =
                    owner_hash.is_some_and(|value| diagnostic_known_hit(value, "owner"));
                let screen_label_match = stat_hash.zip(qualifier_hash).zip(owner_hash).is_some_and(
                    |((base, qualifier), owner)| {
                        diagnostic_screen_label_hit(base, qualifier, owner)
                    },
                );
                rows.push(DiagnosticRow {
                    group_fingerprint: fingerprint,
                    group_ordinal,
                    group_offset: header.blocks[0].off,
                    row_index,
                    stat_index: stat_indexes[row_index],
                    stat_dictionary_id: stat.fingerprint,
                    stat_hash,
                    stat_mapping_status: diagnostic_row_mapping_status(&stat, stat_hash, "stat"),
                    qualifier_index: qualifier_indexes[row_index],
                    qualifier_dictionary_id: qualifier.fingerprint,
                    qualifier_hash,
                    qualifier_mapping_status: diagnostic_row_mapping_status(
                        &qualifier,
                        qualifier_hash,
                        "qualifier",
                    ),
                    owner_index: owner_indexes[row_index],
                    owner_dictionary_id: owner.fingerprint,
                    owner_hash,
                    owner_mapping_status: diagnostic_row_mapping_status(
                        &owner, owner_hash, "owner",
                    ),
                    value_width_bytes: header.value_width_bytes,
                    value_bits: value_bits[row_index],
                    stat_source_type_mask: diagnostic_source_type_mask(stat_hash),
                    stat_source_confidence: diagnostic_source_confidence(stat_hash, "stat"),
                    qualifier_source_confidence: diagnostic_source_confidence(
                        qualifier_hash,
                        "qualifier",
                    ),
                    owner_source_confidence: diagnostic_source_confidence(owner_hash, "owner"),
                    stat_catalog_match,
                    qualifier_catalog_match,
                    owner_catalog_match,
                    screen_label_match,
                });
            }
            groups.push(DiagnosticGroup {
                group_id,
                fingerprint,
                ordinal: group_ordinal,
                blocks: header.blocks,
                row_count: count,
                overlaps: header.overlaps,
                value_width_bytes: header.value_width_bytes,
                stat,
                qualifier,
                owner,
                screen_label_rows,
                screen_label_distinct,
            });
        }
        Some(DiagnosticCapture {
            rows,
            owner_row_catalog_matches: groups_owner_dictionary_catalog_hits(&groups),
            groups,
            dictionaries,
            evidence,
            block_count: scratch.blocks.len(),
            bytes,
            read_us: started.elapsed().as_micros() as u64,
            header_scan_us: header_metrics.block_header_scan_us,
            candidate_group_count,
            rejected_overlap_count,
            rejected_index_shape_count,
        })
    }

    #[cfg(feature = "diagnostics")]
    fn groups_owner_dictionary_catalog_hits(groups: &[DiagnosticGroup]) -> usize {
        groups
            .iter()
            .map(|group| group.owner.hits)
            .max()
            .unwrap_or(0)
    }

    #[cfg(feature = "diagnostics")]
    fn fingerprint_id(fingerprint: Option<u64>) -> String {
        fingerprint
            .map(|value| format!("fnv1a64-{value:016x}"))
            .unwrap_or_default()
    }

    #[cfg(feature = "diagnostics")]
    fn append_diagnostic_file(
        path: std::path::PathBuf,
        header: &str,
    ) -> Option<BufWriter<std::fs::File>> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        if file.metadata().ok()?.len() == 0 {
            writeln!(file, "{header}").ok()?;
        }
        Some(BufWriter::with_capacity(256 * 1024, file))
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_dictionary_ids() -> &'static std::sync::Mutex<HashSet<u64>> {
        DIAGNOSTIC_DICTIONARY_IDS.get_or_init(|| {
            let mut ids = HashSet::new();
            let index_path = crate::runtime::data_dir()
                .join("diagnostics")
                .join("stats-shared-dictionary-index-v4.tsv");
            if let Ok(file) = std::fs::File::open(index_path) {
                for (line_number, line) in BufReader::new(file).lines().enumerate() {
                    if line_number == 0 {
                        continue;
                    }
                    let Ok(line) = line else { break };
                    if let Some(id) = line.split('\t').next().and_then(|value| {
                        value
                            .strip_prefix("fnv1a64-")
                            .and_then(|hex| u64::from_str_radix(hex, 16).ok())
                    }) {
                        ids.insert(id);
                    }
                }
            }
            std::sync::Mutex::new(ids)
        })
    }

    #[cfg(feature = "diagnostics")]
    fn write_diagnostic_dictionary_store(
        dir: &std::path::Path,
        dictionaries: &[DictionaryCandidate],
    ) -> (usize, bool) {
        const MAGIC: &[u8; 8] = b"G6D4DICT";
        let Some(mut known_ids) = diagnostic_dictionary_ids().lock().ok() else {
            return (0, false);
        };
        let path = dir.join("stats-shared-dictionaries-v4.bin");
        let Ok(file) = OpenOptions::new().create(true).append(true).open(path) else {
            return (0, false);
        };
        let Ok(existing_len) = file.metadata().map(|metadata| metadata.len()) else {
            return (0, false);
        };
        let mut output = BufWriter::with_capacity(256 * 1024, file);
        let mut offset = existing_len;
        if existing_len == 0 {
            if output.write_all(MAGIC).is_err() {
                return (0, false);
            }
            offset = MAGIC.len() as u64;
        }
        let Some(mut index) = append_diagnostic_file(
            dir.join("stats-shared-dictionary-index-v4.tsv"),
            "dictionary_id\trecord_offset\tentry_count\tencoding",
        ) else {
            return (0, false);
        };
        let mut word_count = 0usize;
        for candidate in dictionaries {
            if !known_ids.insert(candidate.fingerprint) {
                continue;
            }
            let Some(entry_count) = u32::try_from(candidate.values.len()).ok() else {
                continue;
            };
            if output
                .write_all(&candidate.fingerprint.to_le_bytes())
                .and_then(|_| output.write_all(&entry_count.to_le_bytes()))
                .is_err()
            {
                known_ids.remove(&candidate.fingerprint);
                let _ = output.flush();
                let _ = index.flush();
                return (word_count, false);
            }
            for value in &candidate.values {
                if output.write_all(&value.to_le_bytes()).is_err() {
                    known_ids.remove(&candidate.fingerprint);
                    let _ = output.flush();
                    let _ = index.flush();
                    return (word_count, false);
                }
            }
            if writeln!(
                index,
                "fnv1a64-{:016x}\t{}\t{}\tu32le",
                candidate.fingerprint, offset, entry_count
            )
            .is_err()
            {
                let _ = output.flush();
                let _ = index.flush();
                return (word_count, false);
            }
            offset = offset.saturating_add(12 + u64::from(entry_count) * 4);
            word_count = word_count.saturating_add(candidate.values.len());
        }
        let output_ok = output.flush().is_ok();
        let index_ok = index.flush().is_ok();
        (word_count, output_ok && index_ok)
    }

    #[cfg(feature = "diagnostics")]
    fn write_diagnostic_snapshot(
        session_id: &str,
        capture_id: u64,
        snapshot_id: u64,
        scan_path: &str,
        auto_resume_count: usize,
        cached: CachedRegion,
        capture: &DiagnosticCapture,
    ) {
        let write_started = Instant::now();
        let dir = crate::runtime::data_dir().join("diagnostics");
        if std::fs::create_dir_all(&dir).is_err() {
            log("stats-shared-snapshot status=directory-create-failed");
            return;
        }
        let Some(mut snapshot) = append_diagnostic_file(
            dir.join("stats-shared-snapshots-v4.tsv"),
            "session_id\tcapture_id\tsnapshot_id\tscan_path\tgroup_id\tgroup_fingerprint\tgroup_ordinal\tgroup_offset\trow_index\tstat_index\tstat_dictionary_id\tstat_hash\tstat_mapping_status\tstat_source_type_mask\tstat_source_confidence\tqualifier_index\tqualifier_dictionary_id\tqualifier_hash\tqualifier_mapping_status\tqualifier_source_confidence\towner_index\towner_dictionary_id\towner_hash\towner_mapping_status\towner_source_confidence\tvalue_width_bits\tvalue_bits\tstat_catalog_match\tqualifier_catalog_match\towner_catalog_match\tscreen_label_match",
        ) else {
            log("stats-shared-snapshot status=file-open-failed");
            return;
        };
        let mut write_ok = writeln!(
            snapshot,
            "# schema_version=4 session_id={session_id} capture_id={capture_id} snapshot_id={snapshot_id} scan_path={scan_path} region_base=0x{:x} region_size={} group_count={} candidate_group_count={} rejected_overlap_count={} rejected_index_shape_count={} rows={} block_count={} candidate_dictionary_count={} bytes={} read_us={} header_scan_us={} owner_row_catalog_matches={} auto_resume_count={} fingerprint=fnv1a64",
            cached.base,
            cached.size,
            capture.groups.len(),
            capture.candidate_group_count,
            capture.rejected_overlap_count,
            capture.rejected_index_shape_count,
            capture.rows.len(),
            capture.block_count,
            capture.dictionaries.len(),
            capture.bytes,
            capture.read_us,
            capture.header_scan_us,
            capture.owner_row_catalog_matches,
            auto_resume_count
        )
        .is_ok();
        let group_ids = capture
            .groups
            .iter()
            .map(|group| ((group.fingerprint, group.ordinal), group.group_id.as_str()))
            .collect::<BTreeMap<_, _>>();
        for row in &capture.rows {
            let group_id = group_ids
                .get(&(row.group_fingerprint, row.group_ordinal))
                .copied()
                .unwrap_or("");
            if writeln!(
                snapshot,
                "{session_id}\t{capture_id}\t{snapshot_id}\t{scan_path}\t{group_id}\tfnv1a64-{:016x}\t{}\t0x{:x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t0x{:016x}\t{}\t{}\t{}\t{}\t{}",
                row.group_fingerprint,
                row.group_ordinal,
                row.group_offset,
                row.row_index,
                row.stat_index,
                fingerprint_id(row.stat_dictionary_id),
                row.stat_hash.map(|value| format!("0x{value:08x}")).unwrap_or_default(),
                row.stat_mapping_status,
                row.stat_source_type_mask,
                row.stat_source_confidence,
                row.qualifier_index,
                fingerprint_id(row.qualifier_dictionary_id),
                row.qualifier_hash.map(|value| format!("0x{value:08x}")).unwrap_or_default(),
                row.qualifier_mapping_status,
                row.qualifier_source_confidence,
                row.owner_index,
                fingerprint_id(row.owner_dictionary_id),
                row.owner_hash.map(|value| format!("0x{value:08x}")).unwrap_or_default(),
                row.owner_mapping_status,
                row.owner_source_confidence,
                row.value_width_bytes * 8,
                row.value_bits,
                row.stat_catalog_match,
                row.qualifier_catalog_match,
                row.owner_catalog_match,
                row.screen_label_match
            )
            .is_err()
            {
                write_ok = false;
                break;
            }
        }
        write_ok &= snapshot.flush().is_ok();

        if let Some(mut file) = append_diagnostic_file(
            dir.join("stats-shared-groups-v4.tsv"),
            "session_id\tcapture_id\tsnapshot_id\tscan_path\tgroup_id\tgroup_fingerprint\tgroup_ordinal\tgroup_offset\trow_count\tblock0_offset\tblock1_offset\tblock2_offset\tblock3_offset\toverlap_candidate\tstructural_status\tvalue_width_bits\tscreen_label_rows\tscreen_label_distinct\tstat_dictionary_id\tstat_representation\tstat_binding_status\tstat_known_hash_hits\tqualifier_dictionary_id\tqualifier_representation\tqualifier_binding_status\tqualifier_known_hash_hits\towner_dictionary_id\towner_representation\towner_binding_status\towner_known_hash_hits",
        ) {
            for group in &capture.groups {
                write_ok &= writeln!(
                    file,
                    "{session_id}\t{capture_id}\t{snapshot_id}\t{scan_path}\t{}\tfnv1a64-{:016x}\t{}\t0x{:x}\t{}\t0x{:x}\t0x{:x}\t0x{:x}\t0x{:x}\t{}\tindexed-four-array-group\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    group.group_id,
                    group.fingerprint,
                    group.ordinal,
                    group.blocks[0].off,
                    group.row_count,
                    group.blocks[0].off,
                    group.blocks[1].off,
                    group.blocks[2].off,
                    group.blocks[3].off,
                    group.overlaps,
                    group.value_width_bytes * 8,
                    group.screen_label_rows,
                    group.screen_label_distinct,
                    fingerprint_id(group.stat.fingerprint),
                    group.stat.representation,
                    group.stat.status,
                    group.stat.hits,
                    fingerprint_id(group.qualifier.fingerprint),
                    group.qualifier.representation,
                    group.qualifier.status,
                    group.qualifier.hits,
                    fingerprint_id(group.owner.fingerprint),
                    group.owner.representation,
                    group.owner.status,
                    group.owner.hits
                )
                .is_ok();
            }
            write_ok &= file.flush().is_ok();
        } else {
            write_ok = false;
        }

        if let Some(mut file) = append_diagnostic_file(
            dir.join("stats-shared-dictionaries-v4.tsv"),
            "session_id\tcapture_id\tsnapshot_id\tscan_path\tgroup_id\tgroup_fingerprint\tkind\tdictionary_id\tdictionary_offset\tentry_count\trepresentation\trows_in_range\tknown_hash_hits\tbinding_status\tselected\tscreen_label_rows\tscreen_label_distinct",
        ) {
            for item in &capture.evidence {
                let candidate = &capture.dictionaries[item.candidate];
                write_ok &= writeln!(
                    file,
                    "{session_id}\t{capture_id}\t{snapshot_id}\t{scan_path}\t{}\tfnv1a64-{:016x}\t{}\tfnv1a64-{:016x}\t0x{:x}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    item.group_id,
                    item.group_fingerprint,
                    item.kind,
                    candidate.fingerprint,
                    candidate.block.off,
                    candidate.entry_count,
                    item.representation,
                    item.rows_in_range,
                    item.known_hash_hits,
                    item.binding_status,
                    item.selected,
                    capture
                        .groups
                        .iter()
                        .find(|group| group.group_id == item.group_id)
                        .map(|group| group.screen_label_rows)
                        .unwrap_or_default(),
                    capture
                        .groups
                        .iter()
                        .find(|group| group.group_id == item.group_id)
                        .map(|group| group.screen_label_distinct)
                        .unwrap_or_default()
                )
                .is_ok();
            }
            write_ok &= file.flush().is_ok();
        } else {
            write_ok = false;
        }
        let (dictionary_word_count, dictionary_store_ok) =
            write_diagnostic_dictionary_store(&dir, &capture.dictionaries);
        write_ok &= dictionary_store_ok;
        log(&format!(
            "stats-shared-snapshot session_id={session_id} capture_id={capture_id} id={snapshot_id} status={} scan_path={scan_path} groups={} candidate_groups={} rejected_overlaps={} rejected_index_shape={} rows={} bytes={} read_us={} header_scan_us={} owner_row_catalog_matches={} dictionary_candidates={} dictionary_words_written={} write_us={} output=stats-shared-snapshots-v4.tsv dictionary_store=stats-shared-dictionaries-v4.bin",
            if !write_ok { "export-failed" } else if capture.rows.is_empty() { "no-shared-groups" } else { "ok" },
            capture.groups.len(),
            capture.candidate_group_count,
            capture.rejected_overlap_count,
            capture.rejected_index_shape_count,
            capture.rows.len(),
            capture.bytes,
            capture.read_us,
            capture.header_scan_us,
            capture.owner_row_catalog_matches,
            capture.dictionaries.len(),
            dictionary_word_count,
            write_started.elapsed().as_micros()
        ));
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_session_id() -> &'static str {
        DIAGNOSTIC_SESSION_ID.get_or_init(|| {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_nanos())
                .unwrap_or_default();
            format!("{:08x}-{:032x}", std::process::id(), nanos)
        })
    }

    #[cfg(feature = "diagnostics")]
    fn diagnostic_auto_resume(snapshot_request: bool, stop_reason: &str, count: usize) -> bool {
        snapshot_request && stop_reason == "budget" && count < 1
    }

    fn log(s: &str) {
        crate::runtime::log(s);
    }

    /// Called by the diagnostic progress sink; snapshots bracket these numeric reports.
    pub fn note_report() -> u64 {
        REPORT_SEQ.fetch_add(1, Ordering::AcqRel) + 1
    }

    pub fn start() {
        let (tx, rx) = mpsc::channel();
        let _ = REQUEST.set(tx);
        std::thread::spawn(move || worker(rx));
        #[cfg(feature = "diagnostics")]
        std::thread::spawn(poll_hotkey);
        #[cfg(feature = "diagnostics")]
        log(&format!(
            "stats-diagnostic-ready session_id={}; F1 captures stats, F2 resets scan cursor, F3 reads save stats",
            diagnostic_session_id()
        ));
    }

    pub fn request_completion() {
        COMPLETION_ACTIVE.store(true, Ordering::Release);
        if let Some(tx) = REQUEST.get() {
            let _ = tx.send(Request::Completion);
        }
    }

    pub fn set_completion_active(active: bool) {
        COMPLETION_ACTIVE.store(active, Ordering::Release);
    }

    pub fn take_update() -> Option<Snapshot> {
        UI_UPDATE.lock().ok()?.take()
    }

    fn publish_update(snapshot: Snapshot) {
        if let Ok(mut update) = UI_UPDATE.lock() {
            *update = Some(snapshot);
        }
    }

    #[cfg(feature = "diagnostics")]
    fn poll_hotkey() {
        let (mut was_snapshot_down, mut was_reset_down, mut was_save_down) = (false, false, false);
        loop {
            let foreground = unsafe { GetForegroundWindow() };
            let mut pid = 0;
            if !foreground.is_null() {
                unsafe { GetWindowThreadProcessId(foreground, &mut pid) };
            }
            let foreground_game = pid == unsafe { GetCurrentProcessId() };
            let snapshot_down =
                foreground_game && unsafe { GetAsyncKeyState(VK_F1) & KEY_DOWN != 0 };
            let reset_down = foreground_game && unsafe { GetAsyncKeyState(VK_F2) & KEY_DOWN != 0 };
            let save_down = foreground_game && unsafe { GetAsyncKeyState(VK_F3) & KEY_DOWN != 0 };
            if let Some(tx) = REQUEST.get() {
                if snapshot_down && !was_snapshot_down {
                    let _ = tx.send(Request::Snapshot);
                }
                if reset_down && !was_reset_down {
                    let _ = tx.send(Request::ResetBaseline);
                }
            }
            if save_down && !was_save_down {
                crate::save_reader::request();
            }
            was_snapshot_down = snapshot_down;
            was_reset_down = reset_down;
            was_save_down = save_down;
            std::thread::sleep(Duration::from_millis(40));
        }
    }

    fn worker(rx: Receiver<Request>) {
        let mut scratch = Scratch::default();
        let mut previous: Option<(u64, HashMap<u32, f32>)> = None;
        let mut cached_table: Option<CachedRegion> = None;
        let mut cache_recovery_pending = false;
        while let Ok(request) = rx.recv() {
            // A rejected cached region has already been scanned once. Preserve that fact only
            // while this on-demand full-search request resumes across budget-limited passes.
            let mut scanned_cache_region: Option<(usize, usize)> = None;
            #[cfg(feature = "diagnostics")]
            if matches!(request, Request::ResetBaseline) {
                previous = None;
                cached_table = None;
                cache_recovery_pending = false;
                NEXT_REGION.store(0, Ordering::Release);
                PASS_READ_FAILURES.store(0, Ordering::Release);
                log("stats-comparison-baseline-reset; scan-cursor-cleared");
                continue;
            }
            let mut completion_request = matches!(request, Request::Completion);
            #[cfg(feature = "diagnostics")]
            let mut diagnostic_request = matches!(request, Request::Snapshot);
            while let Ok(pending) = rx.try_recv() {
                match pending {
                    #[cfg(feature = "diagnostics")]
                    Request::ResetBaseline => {
                        previous = None;
                        cached_table = None;
                        cache_recovery_pending = false;
                        scanned_cache_region = None;
                        NEXT_REGION.store(0, Ordering::Release);
                        PASS_READ_FAILURES.store(0, Ordering::Release);
                        log("stats-comparison-baseline-reset; scan-cursor-cleared");
                    }
                    Request::Completion => completion_request = true,
                    #[cfg(feature = "diagnostics")]
                    Request::Snapshot => diagnostic_request = true,
                }
            }
            #[cfg(feature = "diagnostics")]
            let capture_id = if diagnostic_request {
                CAPTURE_SEQ.fetch_add(1, Ordering::AcqRel) + 1
            } else {
                0
            };
            #[cfg(feature = "diagnostics")]
            let mut auto_resume_count = 0usize;
            #[cfg(feature = "diagnostics")]
            let cancel_on_close = completion_request && !diagnostic_request;
            #[cfg(not(feature = "diagnostics"))]
            let cancel_on_close = completion_request;
            if completion_request {
                publish_update(Snapshot {
                    status: SnapshotStatus::Scanning,
                    values: previous
                        .as_ref()
                        .map(|(_, values)| values.clone())
                        .unwrap_or_default(),
                });
            }

            loop {
                if completion_request && !COMPLETION_ACTIVE.load(Ordering::Acquire) {
                    if cache_recovery_pending {
                        NEXT_REGION.store(0, Ordering::Release);
                    }
                    break;
                }
                let id = SNAPSHOT_SEQ.fetch_add(1, Ordering::AcqRel) + 1;
                #[cfg(feature = "diagnostics")]
                let before_seq = REPORT_SEQ.load(Ordering::Acquire);
                #[cfg(feature = "diagnostics")]
                let rss_before = process_memory();
                #[cfg(feature = "diagnostics")]
                let cpu_before = thread_cpu_100ns();
                #[cfg(feature = "diagnostics")]
                let started = Instant::now();
                let (result, metrics) = scan(
                    &mut scratch,
                    id,
                    &mut cached_table,
                    &mut scanned_cache_region,
                    &mut cache_recovery_pending,
                    cancel_on_close,
                );
                #[cfg(feature = "diagnostics")]
                {
                    let elapsed_us = started.elapsed().as_micros();
                    let cpu_after = thread_cpu_100ns();
                    let rss_after = process_memory();
                    let after_seq = REPORT_SEQ.load(Ordering::Acquire);
                    let scratch_bytes = scratch_capacity(&scratch);
                    log(&format!(
                        "stats-snapshot id={id} capture_id={capture_id} auto_resume_count={auto_resume_count} scan_path={} report_seq={before_seq}..{after_seq} elapsed_us={elapsed_us} cpu_ms={} regions_scanned={}/{} region_enumeration={} region_enumeration_us={} cached_header_validation_us={} cached_table_read_us={} cached_value_parse_us={} block_header_scan_us={} region_scan_us={} other_us={} address_start=0x{:x} address_last=0x{:x} cached_hint=0x{:x} next_address=0x{:x} stop_reason={} reject_reason={} reject_address=0x{:x} bytes_scanned={} bytes_copied={} read_failures={} scan_complete={} reused_scratch_capacity_bytes={scratch_bytes} process_ws_before={} process_ws_after={} process_private_before={} process_private_after={}",
                        metrics.scan_path,
                        cpu_after.saturating_sub(cpu_before) / 10_000,
                        metrics.regions_scanned,
                        metrics.regions_total,
                        if metrics.enumeration_skipped { "skipped-cache-hit" } else { "performed" },
                        metrics.region_enumeration_us,
                        metrics.cached_header_validation_us,
                        metrics.cached_table_read_us,
                        metrics.cached_value_parse_us,
                        metrics.block_header_scan_us,
                        metrics.region_scan_us,
                        elapsed_us.saturating_sub(
                            (metrics.region_enumeration_us
                                + metrics.cached_header_validation_us
                                + metrics.cached_table_read_us
                                + metrics.cached_value_parse_us
                                + metrics.region_scan_us) as u128,
                        ),
                        metrics.start_address,
                        metrics.last_address,
                        metrics.cached_hint_address,
                        metrics.next_address,
                        metrics.stop_reason,
                        metrics.reject_reason,
                        metrics.reject_address,
                        metrics.bytes_scanned,
                        metrics.bytes_copied,
                        metrics.read_failures,
                        metrics.completed,
                        rss_before.map(|m| m.working_set_size).unwrap_or(0),
                        rss_after.map(|m| m.working_set_size).unwrap_or(0),
                        rss_before.map(|m| m.private_usage).unwrap_or(0),
                        rss_after.map(|m| m.private_usage).unwrap_or(0),
                    ));
                }

                match result {
                    Some(current) => {
                        cache_recovery_pending = false;
                        #[cfg(feature = "diagnostics")]
                        {
                            let total = current.get(&0).copied().unwrap_or(f32::NAN);
                            log(&format!(
                                "stats-total-completion snapshot={id} percent={total:.3}"
                            ));
                            for (hash, label) in CATEGORIES {
                                let association = "upstream-checklist-reference";
                                if let Some(percent) = current.get(&hash) {
                                    log(&format!(
                                        "stats-row snapshot={id} qualifier=0x{hash:08x} label=\"{label}\" association={association} raw_percent={percent:.3}"
                                    ));
                                } else {
                                    log(&format!(
                                        "stats-row snapshot={id} qualifier=0x{hash:08x} label=\"{label}\" association={association} status=unavailable"
                                    ));
                                }
                            }
                            if let Some((_, old)) = previous.as_ref() {
                                for (hash, label) in CATEGORIES {
                                    let (Some(a), Some(b)) = (old.get(&hash), current.get(&hash))
                                    else {
                                        continue;
                                    };
                                    if (a - b).abs() >= 0.001 {
                                        log(&format!(
                                            "stats-delta snapshot={id} reports_since={before_seq} qualifier=0x{hash:08x} label=\"{label}\" old={a:.3} new={b:.3}"
                                        ));
                                    }
                                }
                            }
                            if diagnostic_request {
                                if let Some(cached) = cached_table {
                                    if let Some(capture) = diagnostic_read_shared_tables(
                                        cached,
                                        &mut scratch,
                                        capture_id,
                                    ) {
                                        write_diagnostic_snapshot(
                                            diagnostic_session_id(),
                                            capture_id,
                                            id,
                                            metrics.scan_path,
                                            auto_resume_count,
                                            cached,
                                            &capture,
                                        );
                                    } else {
                                        log(&format!(
                                            "stats-shared-snapshot session_id={} capture_id={capture_id} id={id} status=header-refresh-failed scan_path={}",
                                            diagnostic_session_id(),
                                            metrics.scan_path
                                        ));
                                    }
                                } else {
                                    log(&format!(
                                        "stats-shared-snapshot session_id={} capture_id={capture_id} id={id} status=no-cached-table scan_path={}",
                                        diagnostic_session_id(),
                                        metrics.scan_path
                                    ));
                                }
                            }
                        }
                        publish_update(Snapshot {
                            status: SnapshotStatus::Current,
                            values: current.clone(),
                        });
                        previous = Some((id, current));
                        break;
                    }
                    None => {
                        if metrics.stop_reason == "cancelled" && cache_recovery_pending {
                            // Do not resume a partial recovery after a later address: the moved
                            // table may be below this cursor. The next open starts the pass anew.
                            NEXT_REGION.store(0, Ordering::Release);
                        }
                        #[cfg(feature = "diagnostics")]
                        let keep_diagnostic_scanning = diagnostic_auto_resume(
                            diagnostic_request,
                            metrics.stop_reason,
                            auto_resume_count,
                        );
                        #[cfg(feature = "diagnostics")]
                        if keep_diagnostic_scanning {
                            auto_resume_count += 1;
                            log(&format!(
                                "stats-diagnostic-auto-resume capture_id={capture_id} count={auto_resume_count} resume_at=0x{:x}",
                                metrics.next_address
                            ));
                        }
                        let keep_scanning = (completion_request
                            && metrics.stop_reason == "budget"
                            && COMPLETION_ACTIVE.load(Ordering::Acquire))
                            || {
                                #[cfg(feature = "diagnostics")]
                                {
                                    keep_diagnostic_scanning
                                }
                                #[cfg(not(feature = "diagnostics"))]
                                {
                                    false
                                }
                            };
                        if !keep_scanning {
                            if completion_request {
                                publish_update(Snapshot {
                                    status: if previous.is_some() {
                                        SnapshotStatus::Stale
                                    } else {
                                        SnapshotStatus::Unknown
                                    },
                                    values: previous
                                        .as_ref()
                                        .map(|(_, values)| values.clone())
                                        .unwrap_or_default(),
                                });
                            }
                            if metrics.stop_reason != "cancelled" {
                                cache_recovery_pending = false;
                            }
                            #[cfg(feature = "diagnostics")]
                            {
                                if metrics.stop_reason == "budget" {
                                    log(&format!(
                                        "stats-snapshot-result=budget-exhausted; resume_at=0x{:x}; result-unknown",
                                        metrics.next_address
                                    ));
                                } else if metrics.completed {
                                    log("stats-snapshot-result=no-validated-table-after-full-pass");
                                } else {
                                    log("stats-snapshot-result=scan-incomplete; result-unknown");
                                }
                                if let Some((last_id, last)) = previous.as_ref() {
                                    log(&format!(
                                        "stats-last-valid-snapshot id={last_id} current_attempt={id} status=stale total_percent={:.3}",
                                        last.get(&0).copied().unwrap_or(f32::NAN)
                                    ));
                                } else {
                                    log(&format!(
                                        "stats-last-valid-snapshot current_attempt={id} status=unavailable"
                                    ));
                                }
                            }
                            break;
                        }
                        std::thread::yield_now();
                    }
                }
            }
        }
    }

    #[cfg(feature = "diagnostics")]
    fn process_memory() -> Option<ProcessMemoryCountersEx> {
        let mut result = ProcessMemoryCountersEx {
            cb: std::mem::size_of::<ProcessMemoryCountersEx>() as u32,
            ..Default::default()
        };
        let ok = unsafe {
            get_process_memory_info(
                GetCurrentProcess(),
                &mut result,
                std::mem::size_of_val(&result) as u32,
            )
        };
        (ok != 0).then_some(result)
    }

    #[cfg(feature = "diagnostics")]
    fn filetime_value(ft: FileTime) -> u64 {
        (u64::from(ft.high) << 32) | u64::from(ft.low)
    }

    #[cfg(feature = "diagnostics")]
    fn thread_cpu_100ns() -> u64 {
        let (mut created, mut exited, mut kernel, mut user) = (
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
            FileTime::default(),
        );
        let ok = unsafe {
            GetThreadTimes(
                GetCurrentThread(),
                &mut created,
                &mut exited,
                &mut kernel,
                &mut user,
            )
        };
        if ok == 0 {
            0
        } else {
            filetime_value(kernel).saturating_add(filetime_value(user))
        }
    }

    fn eligible(m: &MEMORY_BASIC_INFORMATION) -> bool {
        m.state == 0x1000
            && m.kind == 0x20000
            && m.protect == 0x04
            && (1 << 20..=MAX_REGION).contains(&m.region_size)
    }

    fn regions(out: &mut Vec<(usize, usize)>) {
        out.clear();
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let mut addr = 0x10000usize;
        while unsafe {
            VirtualQuery(
                addr as *const c_void,
                &mut info,
                std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
            )
        } != 0
            && info.region_size > 0
        {
            if eligible(&info) {
                out.push((info.base, info.region_size));
            }
            let Some(next) = info.base.checked_add(info.region_size) else {
                break;
            };
            if next <= addr {
                break;
            }
            addr = next;
        }
    }

    fn read_into(addr: usize, out: &mut [u8]) -> bool {
        if addr < 0x10000 || out.is_empty() {
            return false;
        }
        let mut got = 0usize;
        let ok = unsafe {
            ReadProcessMemory(
                GetCurrentProcess(),
                addr as *const c_void,
                out.as_mut_ptr().cast(),
                out.len(),
                &mut got,
            )
        };
        ok != 0 && got == out.len()
    }

    fn scan_region_headers(
        base: usize,
        size: usize,
        scratch: &mut Scratch,
        metrics: &mut Metrics,
        cancel_on_close: bool,
    ) -> bool {
        let started = Instant::now();
        let mut offset = 0usize;
        scratch.blocks.clear();
        let aligned = (16 - (base % 16)) % 16;
        while offset < size {
            if cancel_on_close && !COMPLETION_ACTIVE.load(Ordering::Acquire) {
                let resume_at = base.saturating_add(offset);
                metrics.stop_reason = "cancelled";
                metrics.next_address = resume_at;
                NEXT_REGION.store(resume_at, Ordering::Release);
                metrics.block_header_scan_us += started.elapsed().as_micros() as u64;
                return false;
            }
            // Read a small overlap so a 16-byte header beginning near a chunk end is visible.
            // Only scan starts in the primary chunk, so overlap bytes are never processed twice.
            let primary_len = CHUNK_SIZE.min(size - offset);
            let read_len = primary_len.saturating_add(15).min(size - offset);
            scratch.chunk.resize(read_len, 0);
            let Some(chunk_address) = base.checked_add(offset) else {
                metrics.read_failures += 1;
                metrics.reject_reason = "region-chunk-address-overflow";
                metrics.reject_address = usize::MAX;
                metrics.block_header_scan_us += started.elapsed().as_micros() as u64;
                return false;
            };
            if !read_into(chunk_address, &mut scratch.chunk) {
                metrics.read_failures += 1;
                metrics.reject_reason = "region-chunk-read-failed";
                metrics.reject_address = base.saturating_add(offset);
                metrics.block_header_scan_us += started.elapsed().as_micros() as u64;
                return false;
            }
            metrics.bytes_scanned = metrics.bytes_scanned.saturating_add(primary_len);
            metrics.bytes_copied = metrics.bytes_copied.saturating_add(read_len);
            let mut local = if offset == 0 { aligned } else { 0 };
            while local < primary_len && local.checked_add(16).is_some_and(|end| end <= read_len) {
                let region_off = offset + local;
                if word(&scratch.chunk, local) == base.wrapping_add(region_off) as u32 {
                    let block_size = word(&scratch.chunk, local + 4) as usize;
                    let data = region_off + 16;
                    if block_size >= 8 && data < size {
                        let fits = data.checked_add(block_size).is_some_and(|end| end <= size);
                        let n = if fits {
                            (block_size - 8) / 4
                        } else {
                            TABLE_MAX.min((size - data) / 4)
                        };
                        scratch.blocks.push(Block {
                            off: region_off,
                            data,
                            header_size: block_size,
                            size: fits.then_some(block_size),
                            n,
                        });
                    }
                }
                local += 16;
            }
            offset += primary_len;
        }

        metrics.block_header_scan_us += started.elapsed().as_micros() as u64;
        true
    }

    fn scan_region(
        base: usize,
        size: usize,
        scratch: &mut Scratch,
        metrics: &mut Metrics,
        cancel_on_close: bool,
    ) -> Option<ParsedTable> {
        if !scan_region_headers(base, size, scratch, metrics, cancel_on_close) {
            return None;
        }

        let result = parse_blocks(
            &scratch.blocks,
            base as u64,
            &CATEGORIES.map(|(hash, _)| hash),
            &mut |addr, out| {
                let Ok(addr) = usize::try_from(addr) else {
                    return false;
                };
                let Some(end) = addr.checked_add(out.len()) else {
                    metrics.reject_reason = "candidate-array-address-overflow";
                    metrics.reject_address = usize::MAX;
                    return false;
                };
                if !read_into(addr, out) {
                    metrics.read_failures += 1;
                    metrics.reject_reason = "candidate-array-read-failed";
                    metrics.reject_address = addr;
                    return false;
                }
                metrics.bytes_copied = metrics.bytes_copied.saturating_add(end - addr);
                true
            },
            &mut scratch.parser,
        );
        if result.is_none() && metrics.reject_reason.is_empty() {
            metrics.reject_reason = "structure-validation-rejected";
            metrics.reject_address = base;
        }
        result
    }

    #[cfg(feature = "diagnostics")]
    fn scratch_capacity(scratch: &Scratch) -> usize {
        scratch.chunk.capacity()
            + scratch.blocks.capacity() * std::mem::size_of::<Block>()
            + scratch.regions.capacity() * std::mem::size_of::<(usize, usize)>()
            + scratch.parser.raw.capacity()
            + (scratch.parser.names.capacity()
                + scratch.parser.qualifiers.capacity()
                + scratch.parser.owners.capacity())
                * std::mem::size_of::<u32>()
            + scratch.parser.qualifier_indices.capacity() * std::mem::size_of::<usize>()
            + scratch.parser.qualifier_entries.capacity() * std::mem::size_of::<(usize, u32)>()
            + scratch.parser.summaries.capacity() * std::mem::size_of::<(usize, Option<usize>)>()
    }

    fn record_region(metrics: &mut Metrics, base: usize) {
        metrics.last_address = base;
        metrics.regions_scanned += 1;
    }

    fn next_region_address(regions: &[(usize, usize)], index: usize) -> usize {
        regions.get(index + 1).map(|(base, _)| *base).unwrap_or(0)
    }

    fn scan(
        scratch: &mut Scratch,
        snapshot_id: u64,
        cached_table: &mut Option<CachedRegion>,
        scanned_cache_region: &mut Option<(usize, usize)>,
        cache_recovery_pending: &mut bool,
        cancel_on_close: bool,
    ) -> (Option<HashMap<u32, f32>>, Metrics) {
        let mut metrics = Metrics::default();

        // Re-read the exact previously validated headers and arrays first. This is the fast path.
        // If it fails, follow SumoNoir's recovery strategy: try the cached region, then search
        // other eligible regions. The bounded full search happens only after cache rejection.
        let mut budget_used = 0usize;
        if let Some(cached) = *cached_table {
            metrics.cached_hint_address = cached.base;
            if eligible_at(cached.base, cached.size) {
                metrics.enumeration_skipped = true;
                metrics.scan_path = "cache-validation";
                metrics.start_address = cached.base;
                metrics.last_address = cached.base;
                metrics.regions_scanned = 1;
                let mut rejected_at = cached.base;
                let mut read_cached = |addr: u64, out: &mut [u8]| {
                    let Ok(addr) = usize::try_from(addr) else {
                        rejected_at = usize::MAX;
                        return false;
                    };
                    if !read_into(addr, out) {
                        metrics.read_failures += 1;
                        rejected_at = addr;
                        return false;
                    }
                    metrics.bytes_scanned = metrics.bytes_scanned.saturating_add(out.len());
                    metrics.bytes_copied = metrics.bytes_copied.saturating_add(out.len());
                    true
                };
                let mut profile = ReadProfile::default();
                let refreshed = read_cached_table(
                    cached.base as u64,
                    cached.size,
                    cached.table,
                    &CATEGORIES.map(|(hash, _)| hash),
                    &mut read_cached,
                    &mut scratch.parser,
                    &mut profile,
                );
                drop(read_cached);
                metrics.cached_header_validation_us = profile.header_validation_us;
                metrics.cached_table_read_us = profile.table_read_us;
                metrics.cached_value_parse_us = profile.value_parse_us;
                match refreshed {
                    Ok(current) => {
                        metrics.completed = true;
                        metrics.stop_reason = "found-cached-table";
                        metrics.scan_path = "cache-hit";
                        metrics.next_address = NEXT_REGION.load(Ordering::Acquire);
                        PASS_READ_FAILURES.store(0, Ordering::Release);
                        return (Some(current), metrics);
                    }
                    Err(reason) => {
                        if reason.is_read_error() && metrics.read_failures == 0 {
                            metrics.read_failures = 1;
                        }
                        metrics.reject_reason = reason.as_str();
                        metrics.reject_address = rejected_at;
                        log(&format!(
                            "stats-cache-refresh-rejected snapshot={snapshot_id} base=0x{:x} at=0x{:x} reason={} action=rescan-cached-region",
                            cached.base,
                            rejected_at,
                            reason.as_str()
                        ));
                        metrics.reject_reason = "";
                        metrics.reject_address = 0;
                    }
                }
                let stage = Instant::now();
                let parsed = scan_region(
                    cached.base,
                    cached.size,
                    scratch,
                    &mut metrics,
                    cancel_on_close,
                );
                metrics.region_scan_us += stage.elapsed().as_micros() as u64;
                if metrics.stop_reason == "cancelled" {
                    return (None, metrics);
                }
                if let Some(parsed) = parsed {
                    *cached_table = Some(CachedRegion {
                        base: cached.base,
                        size: cached.size,
                        table: parsed.location,
                    });
                    metrics.completed = true;
                    metrics.stop_reason = "found-after-cached-region-rescan";
                    metrics.scan_path = "cached-region-recovery";
                    PASS_READ_FAILURES.store(0, Ordering::Release);
                    metrics.next_address = NEXT_REGION.load(Ordering::Acquire);
                    log(&format!(
                        "stats-cache-region-rescan-recovered snapshot={snapshot_id} base=0x{:x}",
                        cached.base
                    ));
                    return (Some(parsed.values), metrics);
                }
                if metrics.reject_reason.is_empty() {
                    metrics.reject_reason = "cached-region-has-no-validated-table";
                    metrics.reject_address = cached.base;
                }
                log(&format!(
                    "stats-cache-region-rescan-failed snapshot={snapshot_id} base=0x{:x} reason={} action=bounded-full-search",
                    cached.base,
                    metrics.reject_reason
                ));
                *cached_table = None;
                *scanned_cache_region = Some((cached.base, cached.size));
                *cache_recovery_pending = true;
                metrics.scan_path = "full-search-after-cache-rejection";
                // NEXT_REGION may point past the moved table. A rejection invalidates that
                // continuation too, so restart at the beginning and do not miss lower regions.
                NEXT_REGION.store(0, Ordering::Release);
                PASS_READ_FAILURES.store(0, Ordering::Release);
            } else {
                log(&format!(
                    "stats-cache-hint-invalidated snapshot={snapshot_id} base=0x{:x} reason=region-missing-or-changed action=restart-full-search",
                    cached.base
                ));
                *cached_table = None;
                *cache_recovery_pending = true;
                metrics.scan_path = "full-search-after-cache-hint-invalidated";
                // The old cursor is unrelated to the new region layout; a full pass must begin
                // at the lowest eligible region to avoid skipping a relocated table.
                NEXT_REGION.store(0, Ordering::Release);
                PASS_READ_FAILURES.store(0, Ordering::Release);
            }
        }

        // Full virtual-address enumeration is needed only for a new/invalid hint. A validated
        // cached table can be read with one VirtualQuery and must not enumerate the whole process.
        let stage = Instant::now();
        regions(&mut scratch.regions);
        metrics.region_enumeration_us = stage.elapsed().as_micros() as u64;
        metrics.regions_total = scratch.regions.len();
        if scratch.regions.is_empty() {
            metrics.stop_reason = "no-eligible-regions";
            return (None, metrics);
        }

        let cursor = NEXT_REGION.load(Ordering::Acquire);
        let start_index = cursor_region_index(&scratch.regions, cursor);
        if metrics.scan_path.is_empty() {
            metrics.scan_path = if *cache_recovery_pending {
                if cursor == 0 {
                    "full-search-after-cache-rejection"
                } else {
                    "full-search-resume-after-cache-rejection"
                }
            } else if cursor == 0 {
                "full-search"
            } else {
                "full-search-resume"
            };
        } else if cursor != 0 {
            metrics.scan_path = "full-search-resume-after-cache-rejection";
        }
        metrics.start_address = scratch.regions[start_index].0;
        metrics.last_address = 0;
        metrics.next_address = scratch.regions[start_index].0;
        // Do not wrap during one request. A later F1 begins the next address-space cycle only
        // after this tail has been exhausted, avoiding a second read of the earlier prefix.
        for index in start_index..scratch.regions.len() {
            let (base, size) = scratch.regions[index];
            if skip_scanned_cache_region(scanned_cache_region, (base, size)) {
                continue;
            }
            if cancel_on_close && !COMPLETION_ACTIVE.load(Ordering::Acquire) {
                metrics.stop_reason = "cancelled";
                metrics.next_address = base;
                NEXT_REGION.store(base, Ordering::Release);
                return (None, metrics);
            }
            if !eligible_at(base, size) {
                metrics.read_failures += 1;
                continue;
            }
            let Some(next_total) = budget_used.checked_add(size) else {
                metrics.stop_reason = "budget";
                metrics.next_address = base;
                NEXT_REGION.store(base, Ordering::Release);
                PASS_READ_FAILURES.fetch_add(metrics.read_failures, Ordering::AcqRel);
                return (None, metrics);
            };
            if next_total > MAX_TOTAL_SCAN {
                metrics.stop_reason = "budget";
                metrics.next_address = base;
                NEXT_REGION.store(base, Ordering::Release);
                PASS_READ_FAILURES.fetch_add(metrics.read_failures, Ordering::AcqRel);
                return (None, metrics);
            }
            budget_used = next_total;
            record_region(&mut metrics, base);
            let stage = Instant::now();
            let parsed = scan_region(base, size, scratch, &mut metrics, cancel_on_close);
            metrics.region_scan_us += stage.elapsed().as_micros() as u64;
            if metrics.stop_reason == "cancelled" {
                return (None, metrics);
            }
            if let Some(parsed) = parsed {
                *cached_table = Some(CachedRegion {
                    base,
                    size,
                    table: parsed.location,
                });
                metrics.completed = true;
                metrics.stop_reason = "found";
                if metrics.scan_path == "full-search" {
                    metrics.scan_path = "full-search-found";
                } else if metrics.scan_path == "full-search-resume" {
                    metrics.scan_path = "full-search-resume-found";
                }
                PASS_READ_FAILURES.store(0, Ordering::Release);
                metrics.next_address = next_region_address(&scratch.regions, index);
                NEXT_REGION.store(metrics.next_address, Ordering::Release);
                return (Some(parsed.values), metrics);
            }
        }

        // A full address-ordered cycle may span several requests. Reaching here means this
        // request finished the current cycle without a table; only now clear the continuation.
        NEXT_REGION.store(0, Ordering::Release);
        metrics.next_address = 0;
        let total_read_failures = PASS_READ_FAILURES
            .swap(0, Ordering::AcqRel)
            .saturating_add(metrics.read_failures);
        metrics.stop_reason = if total_read_failures == 0 {
            "full-pass-no-match"
        } else {
            "full-pass-read-errors"
        };
        metrics.completed = total_read_failures == 0;
        (None, metrics)
    }

    fn eligible_at(base: usize, size: usize) -> bool {
        let mut info = MEMORY_BASIC_INFORMATION::default();
        unsafe {
            VirtualQuery(
                base as *const c_void,
                &mut info,
                std::mem::size_of::<MEMORY_BASIC_INFORMATION>(),
            ) != 0
                && info.base == base
                && info.region_size == size
                && eligible(&info)
        }
    }

    #[cfg(all(test, feature = "diagnostics"))]
    mod diagnostic_tests {
        use super::*;

        fn block(off: usize) -> Block {
            Block {
                off,
                data: off + 16,
                header_size: 16,
                size: Some(16),
                n: 2,
            }
        }

        fn typed_block(off: usize, payload_bytes: usize) -> Block {
            Block {
                off,
                data: off + 16,
                header_size: payload_bytes + 8,
                size: Some(payload_bytes + 8),
                n: payload_bytes / 4,
            }
        }

        #[test]
        fn finds_multiple_aligned_shared_groups_without_overlapping() {
            let blocks = [
                block(0x100),
                block(0x120),
                block(0x140),
                block(0x160),
                block(0x300),
                block(0x320),
                block(0x340),
                block(0x360),
            ];
            let groups = diagnostic_group_headers(&blocks);
            assert_eq!(groups.len(), 2);
            assert_eq!(
                groups[0].blocks.map(|block| block.off),
                [0x100, 0x120, 0x140, 0x160]
            );
            assert_eq!(
                groups[1].blocks.map(|block| block.off),
                [0x300, 0x320, 0x340, 0x360]
            );
            assert!(!groups[0].overlaps && !groups[1].overlaps);
        }

        #[test]
        fn marks_overlapping_four_block_windows_as_ambiguous_candidates() {
            let blocks = [0x100, 0x120, 0x140, 0x160, 0x180].map(block);
            let groups = diagnostic_group_headers(&blocks);
            assert_eq!(groups.len(), 5);
            assert!(groups.iter().all(|group| group.overlaps));
        }

        #[test]
        fn detects_eight_byte_values_after_three_u32_index_arrays() {
            let blocks = [
                typed_block(0x100, 8),
                typed_block(0x120, 8),
                typed_block(0x140, 8),
                typed_block(0x160, 16),
            ];
            let groups = diagnostic_group_headers(&blocks);
            assert_eq!(groups.len(), 1);
            assert_eq!(groups[0].row_count, 2);
            assert_eq!(groups[0].value_width_bytes, 8);
            assert!(!groups[0].overlaps);
        }

        #[test]
        fn detects_all_supported_value_widths_after_three_u32_index_arrays() {
            for width_bytes in [1, 2, 4, 8] {
                let blocks = [
                    typed_block(0x100, 16),
                    typed_block(0x120, 16),
                    typed_block(0x140, 16),
                    typed_block(0x160, 4 * width_bytes),
                ];
                let groups = diagnostic_group_headers(&blocks);
                assert_eq!(groups.len(), 1, "width={width_bytes}");
                assert_eq!(groups[0].row_count, 4, "width={width_bytes}");
                assert_eq!(groups[0].value_width_bytes, width_bytes);
            }
        }

        #[test]
        fn reads_supported_value_widths_as_little_endian_raw_bits() {
            let base = 0x2_5500_0000u64;
            let expected = [0x7fu64, 0x1234, 0x89ab_cdef, 0x1122_3344_5566_7788];
            for width_bytes in [1, 2, 4, 8] {
                let block = typed_block(0x100, expected.len() * width_bytes);
                let byte_len = expected.len() * width_bytes;
                let mut memory = vec![0; block.data + byte_len];
                for (index, value) in expected.iter().enumerate() {
                    let offset = block.data + index * width_bytes;
                    for byte in 0..width_bytes {
                        memory[offset + byte] = (value >> (byte * 8)) as u8;
                    }
                }
                let mut raw = Vec::new();
                let mut values = Vec::new();
                read_diagnostic_values(
                    base,
                    memory.len(),
                    block,
                    expected.len(),
                    width_bytes,
                    &mut |address, out| {
                        let Some(offset) = address
                            .checked_sub(base)
                            .and_then(|value| usize::try_from(value).ok())
                        else {
                            return false;
                        };
                        let Some(source) = memory.get(offset..offset.saturating_add(out.len()))
                        else {
                            return false;
                        };
                        out.copy_from_slice(source);
                        true
                    },
                    &mut raw,
                    &mut values,
                )
                .unwrap();
                let mask = if width_bytes == 8 {
                    u64::MAX
                } else {
                    (1u64 << (width_bytes * 8)) - 1
                };
                assert_eq!(
                    values,
                    expected
                        .iter()
                        .map(|value| value & mask)
                        .collect::<Vec<_>>(),
                    "width={width_bytes}"
                );
            }
        }

        #[test]
        fn reads_eight_byte_values_without_truncating_the_high_word() {
            let base = 0x2_5500_0000u64;
            let block = typed_block(0x100, 16);
            let expected = [0x1122_3344_5566_7788u64, 0x8877_6655_4433_2211u64];
            let mut memory = vec![0; block.data + 16];
            for (index, value) in expected.iter().enumerate() {
                let offset = block.data + index * 8;
                memory[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
            }
            let mut raw = Vec::new();
            let mut values = Vec::new();
            read_diagnostic_values(
                base,
                memory.len(),
                block,
                2,
                8,
                &mut |address, out| {
                    let Some(offset) = address
                        .checked_sub(base)
                        .and_then(|v| usize::try_from(v).ok())
                    else {
                        return false;
                    };
                    let Some(source) = memory.get(offset..offset.saturating_add(out.len())) else {
                        return false;
                    };
                    out.copy_from_slice(source);
                    true
                },
                &mut raw,
                &mut values,
            )
            .unwrap();
            assert_eq!(values, expected);
        }

        #[test]
        fn group_fingerprint_ignores_values_but_tracks_raw_indexes() {
            let before = [vec![1, 2], vec![3, 4], vec![0, 0]];
            let changed_indexes = [vec![1, 9], vec![3, 4], vec![0, 0]];
            assert_eq!(
                diagnostic_group_fingerprint(&before[0], &before[1], &before[2], 4),
                diagnostic_group_fingerprint(&before[0], &before[1], &before[2], 4)
            );
            assert_ne!(
                diagnostic_group_fingerprint(&before[0], &before[1], &before[2], 4),
                diagnostic_group_fingerprint(
                    &changed_indexes[0],
                    &changed_indexes[1],
                    &changed_indexes[2],
                    4
                )
            );
            assert_ne!(
                diagnostic_group_fingerprint(&before[0], &before[1], &before[2], 4),
                diagnostic_group_fingerprint(&before[0], &before[1], &before[2], 8)
            );
        }

        #[test]
        fn group_binding_uses_full_catalog_and_screen_labels_without_dropping_unknown_words() {
            let (base, qualifier, owner) = hash_db_catalog::SCREEN_LABEL_TRIPLES[0];
            let wrong_qualifier = hash_db_catalog::STAT_QUALIFIER_HASHES
                .iter()
                .copied()
                .find(|value| {
                    *value != qualifier && !diagnostic_screen_label_hit(base, *value, owner)
                })
                .unwrap();
            let candidate = |off: usize, words: &[u32]| DictionaryCandidate {
                block: block(off),
                fingerprint: diagnostic_dictionary_fingerprint(words),
                entry_count: words.len(),
                values: words.to_vec(),
                stat_hits: diagnostic_candidate_hits(words, "stat"),
                qualifier_hits: diagnostic_candidate_hits(words, "qualifier"),
                owner_hits: diagnostic_candidate_hits(words, "owner"),
            };
            let unknown_base = 0xdead_beefu32;
            let candidates = [
                candidate(0x100, &[base, unknown_base]),
                candidate(0x200, &[qualifier]),
                candidate(0x300, &[wrong_qualifier]),
                candidate(0x400, &[owner]),
                candidate(0x500, &[owner]),
            ];
            let (bindings, label_rows, label_distinct) =
                diagnostic_bindings([&[0, 1], &[0, 0], &[0, 0]], &candidates);
            assert_eq!(
                bindings[0].status,
                "unique-screen-label-supported-candidate"
            );
            assert_eq!(bindings[1].fingerprint, Some(candidates[1].fingerprint));
            assert_eq!(bindings[2].fingerprint, Some(candidates[3].fingerprint));
            assert_eq!(
                bindings[2].status,
                "unique-screen-label-supported-candidate"
            );
            assert_eq!(bindings[0].hits, 1);
            assert_eq!((label_rows, label_distinct), (1, 1));
            assert!(!diagnostic_known_hit(unknown_base, "stat"));
            assert_eq!(
                candidates[0].values[1], unknown_base,
                "unrecognized dictionary words remain available for row mapping and offline review"
            );
        }

        #[test]
        fn recovers_hash_to_index_pair_dictionaries() {
            let first = hash_db_catalog::STAT_QUALIFIER_HASHES[3];
            let second = hash_db_catalog::STAT_QUALIFIER_HASHES[7];
            let dictionary = [first, 1, second, 2];
            let mapping = diagnostic_sparse_index_map(&dictionary, "qualifier", 2).unwrap();
            assert_eq!(mapping, [None, Some(first), Some(second)]);
        }

        #[test]
        fn equivalent_dictionary_copies_resolve_to_the_same_observed_mapping() {
            let (base, qualifier, owner) = hash_db_catalog::SCREEN_LABEL_TRIPLES[0];
            let candidate = |off: usize, words: &[u32]| DictionaryCandidate {
                block: block(off),
                fingerprint: diagnostic_dictionary_fingerprint(words),
                entry_count: words.len(),
                values: words.to_vec(),
                stat_hits: diagnostic_candidate_hits(words, "stat"),
                qualifier_hits: diagnostic_candidate_hits(words, "qualifier"),
                owner_hits: diagnostic_candidate_hits(words, "owner"),
            };
            let candidates = [
                candidate(0x100, &[base]),
                candidate(0x200, &[qualifier, 0xaaaa_aaaa]),
                candidate(0x300, &[qualifier, 0xbbbb_bbbb]),
                candidate(0x400, &[owner]),
            ];

            let (bindings, label_rows, label_distinct) =
                diagnostic_bindings([&[0, 0], &[0, 0], &[0, 0]], &candidates);

            assert_eq!(label_rows, 2);
            assert_eq!(label_distinct, 1);
            assert!(bindings[1].fingerprint.is_some());
            assert_eq!(
                bindings[1].status,
                "equivalent-screen-label-supported-candidates"
            );
            assert_eq!(bindings[1].index_values[0], Some(qualifier));
        }

        #[test]
        fn tied_hash_candidates_remain_ambiguous_without_label_support() {
            let qualifier = hash_db_catalog::STAT_QUALIFIER_HASHES[0];
            let owner = hash_db_catalog::STAT_OWNER_HASHES[0];
            let bases: Vec<_> = hash_db_catalog::STAT_BASE_HASHES
                .iter()
                .copied()
                .filter(|base| !diagnostic_screen_label_hit(*base, qualifier, owner))
                .take(2)
                .collect();
            let [base_a, base_b] = bases.as_slice() else {
                panic!("the catalog fixture needs two bases without this label tuple");
            };
            let candidate = |off: usize, words: &[u32]| DictionaryCandidate {
                block: block(off),
                fingerprint: diagnostic_dictionary_fingerprint(words),
                entry_count: words.len(),
                values: words.to_vec(),
                stat_hits: diagnostic_candidate_hits(words, "stat"),
                qualifier_hits: diagnostic_candidate_hits(words, "qualifier"),
                owner_hits: diagnostic_candidate_hits(words, "owner"),
            };
            let candidates = [
                candidate(0x100, &[*base_a]),
                candidate(0x200, &[*base_b]),
                candidate(0x300, &[qualifier]),
                candidate(0x400, &[owner]),
            ];
            let (bindings, label_rows, _) = diagnostic_bindings([&[0], &[0], &[0]], &candidates);
            assert_eq!(bindings[0].status, "ambiguous-known-hash-candidates");
            assert_eq!(bindings[0].fingerprint, None);
            assert_eq!(
                diagnostic_row_mapping_status(&bindings[0], None, "stat"),
                "ambiguous-known-hash-candidates"
            );
            assert_eq!(label_rows, 0);
        }

        #[test]
        fn diagnostic_resume_is_bounded_to_one_continuation() {
            assert!(diagnostic_auto_resume(true, "budget", 0));
            assert!(!diagnostic_auto_resume(true, "budget", 1));
            assert!(!diagnostic_auto_resume(true, "found", 0));
            assert!(!diagnostic_auto_resume(false, "budget", 0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(m: &mut Vec<u8>, base: u64, at: usize, words: &[u32]) {
        let end = at + 16 + words.len() * 4;
        if m.len() < end + 16 {
            m.resize(end + 16, 0);
        }
        m[at..at + 4].copy_from_slice(&((base + at as u64) as u32).to_le_bytes());
        m[at + 4..at + 8].copy_from_slice(&((words.len() * 4 + 8) as u32).to_le_bytes());
        for (i, w) in words.iter().enumerate() {
            m[at + 16 + i * 4..at + 20 + i * 4].copy_from_slice(&w.to_le_bytes());
        }
    }

    fn fixture(base: u64) -> (Vec<u8>, u32, u32) {
        let (stunts, animals, optional_tasks) =
            (0x0a1a_8fe7, 0xe759_c3f0, OPTIONAL_TASKS_QUALIFIER);
        let mut m = vec![];
        put(
            &mut m,
            base,
            0x100,
            &[0xdead_beef, TOTAL_PROGRESS, 0x1111_1111],
        );
        put(&mut m, base, 0x200, &[0, stunts, animals, optional_tasks]);
        let rows = 4;
        let col = 0x300;
        let stride = (16 + rows * 4 + 0xf) & !0xf;
        put(&mut m, base, col, &[1, 1, 1, 1]);
        put(&mut m, base, col + stride, &[0, 1, 3, 2]);
        put(&mut m, base, col + 2 * stride, &[0, 0, 0, 0]);
        put(
            &mut m,
            base,
            col + 3 * stride,
            &[
                34.0f32.to_bits(),
                2.0f32.to_bits(),
                100.0f32.to_bits(),
                8.0f32.to_bits(),
            ],
        );
        (m, stunts, animals)
    }

    fn read_fixture(m: &[u8], base: u64, addr: u64, out: &mut [u8]) -> bool {
        let Some(offset) = addr.checked_sub(base).and_then(|v| usize::try_from(v).ok()) else {
            return false;
        };
        let Some(src) = m.get(offset..offset.saturating_add(out.len())) else {
            return false;
        };
        out.copy_from_slice(src);
        true
    }

    #[test]
    fn reads_total_and_matching_checklist_qualifiers() {
        let base = 0x2_5500_0000u64;
        let (m, stunts, animals) = fixture(base);
        let parsed = parse_region(&m, base, &[stunts, animals]).unwrap();
        assert_eq!(parsed.get(&0), Some(&34.0));
        assert_eq!(parsed.get(&stunts), Some(&2.0));
        assert_eq!(parsed.get(&animals), Some(&8.0));
        assert_eq!(parsed.len(), 3);
        assert!(parse_region(&m, base + 0x10, &[stunts, animals]).is_none());
    }

    #[test]
    fn shared_stats_poc_extracts_every_row_with_raw_value_bits() {
        let base = 0x2_5500_0000u64;
        let (m, stunts, animals) = fixture(base);
        let entries = parse_shared_stats_region(&m, base, &[stunts, animals]).unwrap();
        assert_eq!(entries.len(), 4);
        assert_eq!(entries[0].stat_name, TOTAL_PROGRESS);
        assert_eq!(entries[0].qualifier, 0);
        assert_eq!(entries[0].owner_index, 0);
        assert_eq!(entries[0].value_bits, 34.0f32.to_bits());
        assert_eq!(entries[1].qualifier, stunts);
        assert_eq!(entries[1].value_bits, 2.0f32.to_bits());
        assert_eq!(entries[2].qualifier, OPTIONAL_TASKS_QUALIFIER);
        assert_eq!(entries[2].value_bits, 100.0f32.to_bits());
        assert_eq!(entries[3].qualifier, animals);
        assert_eq!(entries[3].value_bits, 8.0f32.to_bits());
    }

    #[test]
    fn optional_tasks_raw_value_is_preserved_but_invalid_values_are_omitted() {
        let base = 0x2_5500_0000u64;
        let (mut m, stunts, animals) = fixture(base);
        let known = [stunts, animals, OPTIONAL_TASKS_QUALIFIER];
        let parsed = parse_region(&m, base, &known).unwrap();
        assert_eq!(parsed.get(&OPTIONAL_TASKS_QUALIFIER), Some(&100.0));

        let value_off = 0x300 + ((16 + 4 * 4 + 0xf) & !0xf) * 3 + 16 + 2 * 4;
        for invalid in [-1.0f32, f32::NAN, f32::INFINITY, 100.6] {
            m[value_off..value_off + 4].copy_from_slice(&invalid.to_bits().to_le_bytes());
            let parsed = parse_region(&m, base, &known).unwrap();
            assert!(!parsed.contains_key(&OPTIONAL_TASKS_QUALIFIER));
        }
    }

    #[test]
    fn rejects_missing_total_or_ambiguous_qualifier_tables() {
        let base = 0x2_5500_0000u64;
        let (m, stunts, animals) = fixture(base);
        assert!(parse_region(&m, base, &[stunts, animals]).is_some());

        let mut ambiguous = m.clone();
        put(
            &mut ambiguous,
            base,
            0x280,
            &[0, stunts, animals, 0x1234_5678],
        );
        assert!(parse_region(&ambiguous, base, &[stunts, animals]).is_none());

        let mut no_total = m;
        let total = TOTAL_PROGRESS.to_le_bytes();
        let idx = no_total.windows(4).position(|w| w == total).unwrap();
        no_total[idx..idx + 4].copy_from_slice(&0xaaaa_aaaa_u32.to_le_bytes());
        assert!(parse_region(&no_total, base, &[stunts, animals]).is_none());
    }

    #[test]
    fn cached_table_rereads_only_validated_headers_and_arrays() {
        let base = 0x2_5500_0000u64;
        let (mut m, stunts, animals) = fixture(base);
        let known = [stunts, animals];
        let parsed = {
            let bs = blocks(&m, base);
            parse_blocks(
                &bs,
                base,
                &known,
                &mut |addr, out| read_fixture(&m, base, addr, out),
                &mut ParseScratch::default(),
            )
            .unwrap()
        };
        let mut scratch = ParseScratch::default();
        let mut profile = ReadProfile::default();
        let mut bytes_read = 0usize;
        let refreshed = read_cached_table(
            base,
            m.len(),
            parsed.location,
            &known,
            &mut |addr, out| {
                bytes_read += out.len();
                read_fixture(&m, base, addr, out)
            },
            &mut scratch,
            &mut profile,
        )
        .unwrap();
        assert_eq!(refreshed, parsed.values);
        assert!(bytes_read < m.len());

        let value_off = parsed.location.rows[3].data + 4;
        m[value_off..value_off + 4].copy_from_slice(&3.5f32.to_bits().to_le_bytes());
        let updated = read_cached_table(
            base,
            m.len(),
            parsed.location,
            &known,
            &mut |addr, out| read_fixture(&m, base, addr, out),
            &mut scratch,
            &mut profile,
        )
        .unwrap();
        assert_eq!(updated.get(&stunts), Some(&3.5));

        let names_off = parsed.location.rows[0].data + 2 * 4;
        m[names_off..names_off + 4]
            .copy_from_slice(&(parsed.location.total_index as u32).to_le_bytes());
        let qualifier_off = parsed.location.rows[1].data + 2 * 4;
        m[qualifier_off..qualifier_off + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        let still_valid = read_cached_table(
            base,
            m.len(),
            parsed.location,
            &known,
            &mut |addr, out| read_fixture(&m, base, addr, out),
            &mut scratch,
            &mut profile,
        )
        .unwrap();
        assert_eq!(still_valid.get(&stunts), Some(&3.5));

        let header_off = parsed.location.rows[1].off + 4;
        m[header_off..header_off + 4]
            .copy_from_slice(&(parsed.location.rows[1].header_size as u32 + 4).to_le_bytes());
        assert_eq!(
            read_cached_table(
                base,
                m.len(),
                parsed.location,
                &known,
                &mut |addr, out| read_fixture(&m, base, addr, out),
                &mut scratch,
                &mut profile,
            ),
            Err(CacheReject::HeaderChanged)
        );
    }

    #[test]
    fn cached_refresh_reads_only_referenced_entries_from_large_qualifier_table() {
        let base = 0x2_5500_0000u64;
        let (m, stunts, animals) = fixture(base);
        let known = [stunts, animals];
        let mut table = {
            let bs = blocks(&m, base);
            parse_blocks(
                &bs,
                base,
                &known,
                &mut |addr, out| read_fixture(&m, base, addr, out),
                &mut ParseScratch::default(),
            )
            .unwrap()
            .location
        };
        table.qualifier_names.n = 5_000_000;
        table.qualifier_names.header_size = table.qualifier_names.n * 4 + 8;
        let qualifier_block = table.qualifier_names;
        let region_size = qualifier_block.data + qualifier_block.n * 4 + 16;
        let mut scratch = ParseScratch::default();
        let mut profile = ReadProfile::default();
        let mut bytes_read = 0usize;
        let refreshed = read_cached_table(
            base,
            region_size,
            table,
            &known,
            &mut |addr, out| {
                bytes_read += out.len();
                if addr == base + qualifier_block.off as u64 && out.len() == 8 {
                    out[..4].copy_from_slice(&((addr as u32).to_le_bytes()));
                    out[4..].copy_from_slice(&(qualifier_block.header_size as u32).to_le_bytes());
                    return true;
                }
                read_fixture(&m, base, addr, out)
            },
            &mut scratch,
            &mut profile,
        )
        .unwrap();

        assert_eq!(refreshed.get(&0), Some(&34.0));
        assert_eq!(refreshed.get(&stunts), Some(&2.0));
        assert_eq!(refreshed.get(&animals), Some(&8.0));
        assert!(bytes_read < 2048, "read {bytes_read} bytes");
        assert!(scratch.raw.capacity() < 2048);
        assert!(scratch.qualifier_entries.capacity() < MAX_RELEVANT_QUALIFIERS);
    }

    #[test]
    fn cache_rejects_lost_structure_and_refreshes_after_table_relocation() {
        let base = 0x2_5500_0000u64;
        let (m, stunts, animals) = fixture(base);
        let known = [stunts, animals];
        let old_table = {
            let bs = blocks(&m, base);
            parse_blocks(
                &bs,
                base,
                &known,
                &mut |addr, out| read_fixture(&m, base, addr, out),
                &mut ParseScratch::default(),
            )
            .unwrap()
            .location
        };

        let shift = 0x1000;
        let mut moved = vec![0; m.len() + shift];
        moved[shift..shift + m.len()].copy_from_slice(&m);
        for old in blocks(&m, base) {
            let moved_off = old.off + shift;
            moved[moved_off..moved_off + 4]
                .copy_from_slice(&((base + moved_off as u64) as u32).to_le_bytes());
        }
        let error = read_cached_table(
            base,
            moved.len(),
            old_table,
            &known,
            &mut |addr, out| read_fixture(&moved, base, addr, out),
            &mut ParseScratch::default(),
            &mut ReadProfile::default(),
        )
        .unwrap_err();
        assert_eq!(error, CacheReject::HeaderChanged);

        let refreshed = parse_region(&moved, base, &known).unwrap();
        assert_eq!(refreshed.get(&stunts), Some(&2.0));
        assert_eq!(refreshed.get(&animals), Some(&8.0));
    }

    #[test]
    fn cached_refresh_reports_array_read_failure_without_returning_old_values() {
        let base = 0x2_5500_0000u64;
        let (m, stunts, animals) = fixture(base);
        let known = [stunts, animals];
        let table = {
            let bs = blocks(&m, base);
            parse_blocks(
                &bs,
                base,
                &known,
                &mut |addr, out| read_fixture(&m, base, addr, out),
                &mut ParseScratch::default(),
            )
            .unwrap()
            .location
        };
        let result = read_cached_table(
            base,
            m.len(),
            table,
            &known,
            &mut |addr, out| {
                if addr == base + table.rows[3].data as u64 {
                    false
                } else {
                    read_fixture(&m, base, addr, out)
                }
            },
            &mut ParseScratch::default(),
            &mut ReadProfile::default(),
        );
        assert_eq!(result, Err(CacheReject::ArrayRead));
    }

    #[test]
    fn category_ids_are_unique_and_cover_the_known_candidates() {
        let ids: std::collections::HashSet<_> = CATEGORIES.iter().map(|(id, _)| id).collect();
        assert_eq!(ids.len(), CATEGORIES.len());
        assert_eq!(CATEGORIES_PL.len(), CATEGORIES.len());
        assert_eq!(CHECKLIST.len(), 35);
        assert!(CATEGORIES
            .iter()
            .all(|(id, _)| category_label(*id, true).is_some()));
        assert!(CATEGORIES.iter().any(|(_, name)| *name == "Stunts"));
        assert!(CATEGORIES
            .iter()
            .any(|(_, name)| *name == "Unique races won"));
        assert_eq!(group_weight(0), 77);
        assert_eq!(group_weight(1), 20);
        assert_eq!(group_weight(2), 3);
        assert_eq!(group_weight(0) + group_weight(1) + group_weight(2), 100);
        assert_eq!(CHECKLIST[17].target, 15);
        assert_eq!(CHECKLIST[29].target, 300);
        assert!(CHECKLIST[7].dollars);
    }

    #[test]
    fn count_estimates_keep_source_precision_and_do_not_linearize_story() {
        assert_eq!(
            estimate_count(&CHECKLIST[17], Some(26.667)),
            CountEstimate::Approximate(4)
        );
        assert_eq!(
            estimate_count(&CHECKLIST[17], Some(0.0)),
            CountEstimate::Exact(0)
        );
        assert_eq!(
            estimate_count(&CHECKLIST[17], Some(100.0)),
            CountEstimate::Exact(15)
        );
        assert_eq!(
            estimate_count(&CHECKLIST[0], Some(41.5)),
            CountEstimate::Unknown
        );
        assert_eq!(
            estimate_count(&CHECKLIST[0], Some(100.0)),
            CountEstimate::Exact(5)
        );
        assert_eq!(
            estimate_count(&CHECKLIST[17], Some(99.999)),
            CountEstimate::Approximate(14)
        );
        assert_eq!(estimate_count(&CHECKLIST[1], None), CountEstimate::Unknown);
        assert_eq!(
            estimate_count(&CHECKLIST[1], Some(f32::NAN)),
            CountEstimate::Unknown
        );
    }

    #[test]
    fn optional_tasks_target_matches_the_extracted_record_menu() {
        assert_eq!(CHECKLIST[1].qualifier, OPTIONAL_TASKS_QUALIFIER);
        assert_eq!(CHECKLIST[1].target, 100);
        assert_eq!(CHECKLIST[1].count_policy, CountPolicy::DirectPercent);
        assert_eq!(
            estimate_count(&CHECKLIST[1], Some(56.0)),
            CountEstimate::Unknown
        );
        assert_eq!(
            estimate_count(&CHECKLIST[1], Some(100.0)),
            CountEstimate::Unknown
        );
    }

    #[test]
    fn weighted_group_progress_requires_all_real_checklist_values() {
        let mut values = HashMap::new();
        for item in CHECKLIST.iter().filter(|item| item.group == 1) {
            values.insert(item.qualifier, 50.0);
        }
        assert_eq!(weighted_group_progress(1, &values), Some(50.0));
        for item in CHECKLIST.iter().filter(|item| item.group == 0) {
            values.insert(item.qualifier, 50.0);
        }
        assert!(weighted_group_progress(0, &values).is_some());
        values.remove(&CHECKLIST[12].qualifier);
        assert_eq!(weighted_group_progress(1, &values), None);
        assert_eq!(weighted_group_progress(2, &values), None);
    }

    #[test]
    fn scan_cursor_resumes_at_or_after_address_and_wraps_only_at_end() {
        let regions = [(0x1000, 0x1000), (0x3000, 0x1000), (0x5000, 0x1000)];
        assert_eq!(cursor_region_index(&regions, 0), 0);
        assert_eq!(cursor_region_index(&regions, 0x3000), 1);
        assert_eq!(cursor_region_index(&regions, 0x3001), 1);
        assert_eq!(cursor_region_index(&regions, 0x4000), 2);
        assert_eq!(cursor_region_index(&regions, 0x6000), 0);
        assert_eq!(cursor_region_index(&[], 0x1000), 0);
    }

    #[test]
    fn rejected_cache_fallback_restarts_at_beginning_and_does_not_rescan_cached_region() {
        let regions = [(0x1000, 0x1000), (0x3000, 0x1000), (0x5000, 0x1000)];
        let old_cursor = 0x5000;
        assert_eq!(cursor_region_index(&regions, old_cursor), 2);

        let mut already_scanned = Some(regions[2]);
        let start = cursor_region_index(&regions, 0);
        let attempted: Vec<_> = regions[start..]
            .iter()
            .copied()
            .filter(|region| !skip_scanned_cache_region(&mut already_scanned, *region))
            .collect();

        assert_eq!(attempted, regions[..2]);
        assert_eq!(already_scanned, None);
        assert!(!skip_scanned_cache_region(&mut already_scanned, regions[0]));
    }

    #[test]
    fn rejected_cached_table_fallback_finds_a_table_moved_to_an_earlier_region() {
        let moved_base = 0x2_5500_0000u64;
        let other_base = moved_base + 0x10_0000;
        let cached_base = moved_base + 0x20_0000;
        let (old_memory, stunts, animals) = fixture(cached_base);
        let known = [stunts, animals];
        let old_location = {
            let candidates = blocks(&old_memory, cached_base);
            parse_blocks(
                &candidates,
                cached_base,
                &known,
                &mut |addr, out| read_fixture(&old_memory, cached_base, addr, out),
                &mut ParseScratch::default(),
            )
            .unwrap()
            .location
        };
        let empty_cached_region = vec![0; old_memory.len()];
        assert_eq!(
            read_cached_table(
                cached_base,
                empty_cached_region.len(),
                old_location,
                &known,
                &mut |addr, out| read_fixture(&empty_cached_region, cached_base, addr, out),
                &mut ParseScratch::default(),
                &mut ReadProfile::default(),
            ),
            Err(CacheReject::HeaderChanged)
        );
        assert!(parse_region(&empty_cached_region, cached_base, &known).is_none());

        let (moved_memory, _, _) = fixture(moved_base);
        let regions = [
            (moved_base as usize, moved_memory.len()),
            (other_base as usize, 0x1000),
            (cached_base as usize, empty_cached_region.len()),
        ];
        let old_cursor = cached_base as usize;
        assert_eq!(cursor_region_index(&regions, old_cursor), 2);

        let mut scanned_cache_region = Some((cached_base as usize, empty_cached_region.len()));
        let restart = cursor_region_index(&regions, 0);
        let recovered = regions[restart..]
            .iter()
            .copied()
            .filter(|region| !skip_scanned_cache_region(&mut scanned_cache_region, *region))
            .find_map(|(base, _)| {
                (base == moved_base as usize)
                    .then(|| parse_region(&moved_memory, moved_base, &known))
                    .flatten()
            })
            .unwrap();

        assert_eq!(recovered.get(&0), Some(&34.0));
        assert_eq!(recovered.get(&stunts), Some(&2.0));
    }
}
