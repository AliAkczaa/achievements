// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License; see LICENSE.
// The checklist metadata below is adapted from SumoNoir-Achievements/src/saves.rs (which
// attributes checklist targets and weights to GTABase); the parser follows its stats.rs research.
//! Read-only parser for the game's `totalprogressmade` stat table.
//!
//! The production V3 Game Completion page reads process memory on demand. The worker is read-only.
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
/// reader for offline fixture tests.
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

    use crate::win::{
        GetCurrentProcess, ReadProcessMemory, VirtualQuery, MEMORY_BASIC_INFORMATION,
    };

    use std::ffi::c_void;

    use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
    use std::sync::mpsc::{self, Receiver, Sender};
    use std::sync::OnceLock;
    use std::time::Instant;

    const CHUNK_SIZE: usize = 1024 * 1024;
    const MAX_REGION: usize = 128 * 1024 * 1024;
    const MAX_TOTAL_SCAN: usize = 1024 * 1024 * 1024;

    static REQUEST: OnceLock<Sender<Request>> = OnceLock::new();
    /// Next unsearched address after a budget stop; zero starts a new address-space pass.
    static NEXT_REGION: AtomicUsize = AtomicUsize::new(0);
    /// Read errors carried across budget-limited requests until a full pass is completed.
    static PASS_READ_FAILURES: AtomicUsize = AtomicUsize::new(0);
    static SNAPSHOT_SEQ: AtomicU64 = AtomicU64::new(0);

    static COMPLETION_ACTIVE: AtomicBool = AtomicBool::new(false);
    static UI_UPDATE: std::sync::Mutex<Option<Snapshot>> = std::sync::Mutex::new(None);

    #[derive(Clone, Copy)]
    enum Request {
        Completion,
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

    fn log(s: &str) {
        crate::runtime::log(s);
    }

    pub fn start() {
        let (tx, rx) = mpsc::channel();
        let _ = REQUEST.set(tx);
        std::thread::spawn(move || worker(rx));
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

    fn worker(rx: Receiver<Request>) {
        let mut scratch = Scratch::default();
        let mut previous: Option<(u64, HashMap<u32, f32>)> = None;
        let mut cached_table: Option<CachedRegion> = None;
        let mut cache_recovery_pending = false;
        while let Ok(request) = rx.recv() {
            // A rejected cached region has already been scanned once. Preserve that fact only
            // while this on-demand full-search request resumes across budget-limited passes.
            let mut scanned_cache_region: Option<(usize, usize)> = None;

            let mut completion_request = matches!(request, Request::Completion);

            while let Ok(pending) = rx.try_recv() {
                match pending {
                    Request::Completion => completion_request = true,
                }
            }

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

                let (result, metrics) = scan(
                    &mut scratch,
                    id,
                    &mut cached_table,
                    &mut scanned_cache_region,
                    &mut cache_recovery_pending,
                    cancel_on_close,
                );

                match result {
                    Some(current) => {
                        cache_recovery_pending = false;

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

                        let keep_scanning = completion_request
                            && metrics.stop_reason == "budget"
                            && COMPLETION_ACTIVE.load(Ordering::Acquire);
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

                            break;
                        }
                        std::thread::yield_now();
                    }
                }
            }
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
        // Do not wrap during one request. A later request begins the next address-space cycle only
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
