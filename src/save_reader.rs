//! Read-only ASAV story-save reader used by the Hybrid runtime cache.
//!
//! The file/container and stat-table layouts follow documented Save Garage research and the
//! MIT-licensed Noamb15 ASAV implementation. This module is independent of either application:
//! it runs on its own worker, reads only known save roots, and never writes into a save directory.

use aes::Aes256;
use ctr::cipher::{KeyIvInit, StreamCipher};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap};
#[cfg(feature = "diagnostics")]
use std::fs::OpenOptions;
use std::fs::{self, File};
#[cfg(all(test, feature = "diagnostics"))]
use std::io::{BufRead, BufReader};
#[cfg(feature = "diagnostics")]
use std::io::{BufWriter, Write};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::sync::{Arc, OnceLock, RwLock};
#[cfg(any(feature = "diagnostics", test))]
use std::time::SystemTime;
use std::time::{Duration, Instant, UNIX_EPOCH};

#[path = "save_reader_key.rs"]
mod key_material;

const HEADER_SIZE: usize = 0x170;
const TAG_SIZE: usize = 32;
const MAX_FILE_SIZE: u64 = 32 * 1024 * 1024;
const MAX_JSAV_SIZE: usize = 64 * 1024 * 1024;
const MAX_JSAV_BLOCKS: usize = 4096;
const TITLE_ID: &str = "7952987A";
const BODY_MAGIC: &[u8] = b"{\"CodeSaveBlocks\":[";
const POLL_INTERVAL: Duration = Duration::from_secs(60);
#[cfg(feature = "diagnostics")]
const MANIFEST_HEADER: &str = "session_id\tcapture_id\tactive_slot\tsource\tslot\theader_slot\tversion_dir\tfile_path\tfile_size\tsaved_at_unix\ttitle\theader_percent\tcache_status\tread_status\tgroup_count\trow_count\tread_us\tparse_us\twrite_us\tstats_file\terror";
#[cfg(feature = "diagnostics")]
const STATS_HEADER: &str = "slot\tsaved_at_unix\theader_percent\tactive_slot\tgroup_id\tvalue_type\trow_index\tbase_index\tbase_hash\tbase_name\tbase_confidence\tqualifier_index\tqualifier_hash\tqualifier_name\tqualifier_confidence\towner_index\towner_hash\towner_name\towner_confidence\towner_scope\tscreen_label\tvalue_exact\tvalue_f32_bits";

static REQUEST: OnceLock<SyncSender<()>> = OnceLock::new();
static SNAPSHOTS: OnceLock<RwLock<BTreeMap<String, Arc<SaveSnapshot>>>> = OnceLock::new();
static SNAPSHOT_REVISION: AtomicU64 = AtomicU64::new(0);
#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GetCurrentThread() -> *mut std::ffi::c_void;
    fn SetThreadPriority(thread: *mut std::ffi::c_void, priority: i32) -> i32;
}

type AesCtr = ctr::Ctr128BE<Aes256>;

#[derive(Clone, Debug, PartialEq)]
pub struct SaveHeader {
    pub version: u32,
    pub slot: String,
    pub title: String,
    pub saved_at_unix: u64,
    pub percent: f32,
    pub end: usize,
    pub clear_size: usize,
    pub decoded_size: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct StatRow {
    pub group_id: u32,
    pub value_type: &'static str,
    pub row_index: usize,
    pub base_index: u32,
    pub qualifier_index: u32,
    pub owner_index: u32,
    pub base_hash: u32,
    pub qualifier_hash: u32,
    pub owner_hash: u32,
    pub value_exact: String,
    pub value_f32_bits: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SaveExtensions {
    pub characters: Vec<CharacterExtension>,
    pub relationship: Option<RelationshipExtension>,
    pub map: Option<MapProgress>,
    pub named_regions_visited: Option<(u16, u16)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CharacterExtension {
    pub owner_hash: u32,
    /// Criminal profile score (points): negative is a lower profile, positive is better.
    pub criminal_profile: Option<String>,
    /// Independent condition. 0 uses the score, 3 overrides it, and 1/2 remain unverified.
    pub criminal_profile_level: Option<String>,
    pub special_meter: Option<String>,
    pub levels: Vec<(String, String, u8)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RelationshipExtension {
    pub value: u32,
    pub lower_cap: u32,
    pub cap: u32,
    pub level: u32,
    pub locked: bool,
    pub disabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MapProgress {
    pub regions: u16,
    pub named_regions: u16,
    pub cells: u16,
    pub total: u16,
}

#[derive(Clone, Debug)]
pub struct DecodedSave {
    pub header: SaveHeader,
    pub rows: Vec<StatRow>,
    pub group_count: usize,
    pub extensions: SaveExtensions,
}

/// Immutable, last-known-good save data for future F4 integration.
#[derive(Clone, Debug)]
pub struct SaveSnapshot {
    pub slot_key: String,
    pub source: String,
    pub path: PathBuf,
    pub stale: bool,
    pub generation: u64,
    pub data: Arc<DecodedSave>,
    /// Small, preselected player-facing values built on the save worker thread.
    pub statistics: Arc<crate::game_stats::Snapshot>,
}

/// Returns cloned Arcs so callers hold the read lock only while cloning the small index.
pub fn snapshots() -> Vec<Arc<SaveSnapshot>> {
    SNAPSHOTS
        .get()
        .and_then(|snapshots| snapshots.read().ok())
        .map(|snapshots| snapshots.values().cloned().collect())
        .unwrap_or_default()
}

/// Monotonic process-local revision; callers can cheaply detect save-cache changes.
pub fn snapshot_revision() -> u64 {
    SNAPSHOT_REVISION.load(Ordering::Acquire)
}

/// Latest known save by its header timestamp. This is a disk snapshot, not an active-slot claim.
pub fn latest_statistics() -> Option<Arc<crate::game_stats::Snapshot>> {
    SNAPSHOTS
        .get()
        .and_then(|snapshots| snapshots.read().ok())
        .and_then(|snapshots| {
            snapshots
                .values()
                .max_by_key(|snapshot| (snapshot.data.header.saved_at_unix, !snapshot.stale))
                .map(|snapshot| snapshot.statistics.clone())
        })
}

#[derive(Clone, Copy)]
struct AsavKeys {
    key: [u8; 32],
    counter: [u8; 16],
    inner: [u32; 8],
    outer: [u32; 8],
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct FileMarker {
    size: u64,
    modified_ns: u128,
    header: [u8; HEADER_SIZE],
    tag: [u8; TAG_SIZE],
}

#[derive(Clone, Debug)]
struct CachedExport {
    path: PathBuf,
    data_path: PathBuf,
    probe_marker: Option<FileMarker>,
    stale: bool,
    data: Arc<DecodedSave>,
    generation: u64,
    #[cfg(feature = "diagnostics")]
    stats_file: Option<PathBuf>,
}

#[derive(Clone, Debug)]
struct SaveCandidate {
    path: PathBuf,
    source: String,
    #[cfg(feature = "diagnostics")]
    slot_dir: String,
    slot_key: String,
    version_dir: String,
    fallback_versions: Vec<(String, PathBuf)>,
}

/// A read-only adapter for the offline UI harness. It uses the same embedded key and decoder as
/// the production cache, but is compiled only with the developer diagnostics feature.
#[cfg(feature = "diagnostics")]
pub fn preview_statistics_from_path(
    path: &Path,
    source: &str,
) -> Result<crate::game_stats::Snapshot, String> {
    let raw = fs::read(path).map_err(|error| format!("could not read save: {error}"))?;
    let keys = embedded_keys()?;
    let decoded = decode_save(&raw, &keys)?;
    Ok(crate::game_stats::Snapshot::from_save(
        &decoded, source, false, 1,
    ))
}

/// Resolve the newest candidate through the production loader-aware resolver. The result is a
/// disk candidate only; callers must not label it as the active slot.
#[cfg(feature = "diagnostics")]
pub fn latest_preview_save_path() -> Option<PathBuf> {
    let candidates = discover_slots(&save_roots());
    candidates
        .into_iter()
        .filter_map(|candidate| {
            let modified = fs::metadata(&candidate.path)
                .and_then(|metadata| metadata.modified())
                .ok()?
                .duration_since(UNIX_EPOCH)
                .ok()?
                .as_secs();
            Some((modified, candidate.path))
        })
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path)
}

#[derive(Clone, Debug)]
struct SlotResult {
    candidate: SaveCandidate,
    header: Option<SaveHeader>,
    status: String,
    cache_status: String,
    #[cfg(feature = "diagnostics")]
    stats_file: Option<PathBuf>,
    row_count: usize,
    group_count: usize,
    read_us: u64,
    parse_us: u64,
    #[cfg(feature = "diagnostics")]
    write_us: u64,
    file_size: u64,
    error: String,
}

fn log(message: &str) {
    #[cfg(windows)]
    crate::runtime::log(message);
    #[cfg(not(windows))]
    eprintln!("{message}");
}

fn embedded_keys() -> Result<AsavKeys, String> {
    let keys = AsavKeys {
        key: key_material::KEY,
        counter: key_material::COUNTER,
        inner: key_material::INNER_STATE,
        outer: key_material::OUTER_STATE,
    };
    let fingerprint = key_fingerprint(&keys);
    if fingerprint != "b988fa760a79070220eefecbf274a5fc549f49d4d983a1d54cb6ac878ec09ebb" {
        return Err("embedded ASAV key fingerprint mismatch".into());
    }
    Ok(keys)
}

fn key_fingerprint(keys: &AsavKeys) -> String {
    let mut digest = Sha256::new();
    digest.update(b"save-garage xbox keys v1\0");
    digest.update(keys.key);
    digest.update(keys.counter);
    for word in keys.inner.iter().chain(keys.outer.iter()) {
        digest.update(word.to_be_bytes());
    }
    format!("{:x}", digest.finalize())
}

/// Starts the low-priority save cache worker in every production build.
pub fn start() {
    let (tx, rx) = mpsc::sync_channel(1);
    if REQUEST.set(tx).is_err() {
        return;
    }
    if let Err(error) = std::thread::Builder::new()
        .name("achievement-save-reader".into())
        .spawn(move || worker(rx))
    {
        log(&format!("save-reader-worker-start-failed error={error}"));
    }
    #[cfg(feature = "diagnostics")]
    if let Ok(keys) = embedded_keys() {
        log(&format!(
            "save-reader-ready key_fingerprint={} trigger=automatic-poll,F3",
            key_fingerprint(&keys)
        ));
    } else if cfg!(feature = "diagnostics") {
        log("save-reader-ready key_status=invalid trigger=F3");
    }
}

/// Queues a single coalesced request; F3 never reads files itself.
pub fn request() {
    if let Some(tx) = REQUEST.get() {
        let _ = tx.try_send(());
    }
}

fn worker(rx: Receiver<()>) {
    #[cfg(windows)]
    unsafe {
        // Keep save discovery and decoding below the game's normal worker priority.
        let _ = SetThreadPriority(GetCurrentThread(), -1);
    }
    #[cfg(feature = "diagnostics")]
    let session = {
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default();
        format!("{}-{started:032x}", std::process::id())
    };
    let mut cache: HashMap<String, CachedExport> = HashMap::new();
    #[cfg(feature = "diagnostics")]
    let mut capture_id = 0u64;
    let mut run_now = true;
    loop {
        let requested = if run_now {
            false
        } else {
            match rx.recv_timeout(POLL_INTERVAL) {
                Ok(()) => {
                    // Give a save write time to settle; combine repeated diagnostic hotkeys.
                    std::thread::sleep(Duration::from_millis(450));
                    while rx.try_recv().is_ok() {}
                    true
                }
                Err(RecvTimeoutError::Timeout) => false,
                Err(RecvTimeoutError::Disconnected) => break,
            }
        };
        run_now = false;
        #[cfg(feature = "diagnostics")]
        {
            capture_id = capture_id.saturating_add(1);
            let started = Instant::now();
            let (results, metrics) = capture(&mut cache, requested);
            let manifest_ok = if requested {
                write_manifest(&session, capture_id, &results)
            } else {
                true
            };
            log(&format!(
                "save-reader-capture session_id={session} capture_id={capture_id} requested={} slots={} decoded={} cache_hits={} rows={} bytes_read={} read_us={} parse_us={} write_us={} elapsed_us={} manifest_ok={manifest_ok}",
                requested,
                results.len(),
                metrics.decoded,
                metrics.cache_hits,
                metrics.rows,
                metrics.bytes_read,
                metrics.read_us,
                metrics.parse_us,
                metrics.write_us,
                started.elapsed().as_micros(),
            ));
        }
        #[cfg(not(feature = "diagnostics"))]
        {
            let _ = requested;
            poll_automatic(&mut cache);
        }
    }
}

#[cfg(feature = "diagnostics")]
#[derive(Default)]
struct CaptureMetrics {
    decoded: usize,
    cache_hits: usize,
    rows: usize,
    bytes_read: u64,
    read_us: u64,
    parse_us: u64,
    write_us: u64,
}

#[cfg(feature = "diagnostics")]
fn capture(
    cache: &mut HashMap<String, CachedExport>,
    export_tsv: bool,
) -> (Vec<SlotResult>, CaptureMetrics) {
    #[cfg(feature = "diagnostics")]
    let started = Instant::now();
    let roots = save_roots();
    let candidates = discover_slots(&roots);
    #[cfg(feature = "diagnostics")]
    let output_dir = diagnostics_dir();
    #[cfg(not(feature = "diagnostics"))]
    let output_dir = PathBuf::new();
    #[cfg(feature = "diagnostics")]
    if let Err(error) = fs::create_dir_all(&output_dir) {
        log(&format!("save-reader-output-dir-failed error={error}"));
        return (Vec::new(), CaptureMetrics::default());
    }
    let keys = match embedded_keys() {
        Ok(keys) => keys,
        Err(error) => {
            #[cfg(feature = "diagnostics")]
            log(&format!("save-reader-key-error error={error}"));
            #[cfg(not(feature = "diagnostics"))]
            let _ = error;
            return (Vec::new(), CaptureMetrics::default());
        }
    };

    let mut results = Vec::with_capacity(candidates.len());
    let mut metrics = CaptureMetrics::default();
    for candidate in candidates {
        let (mut result, bytes_read) =
            process_candidate(&candidate, &output_dir, keys, cache, export_tsv);
        metrics.bytes_read = metrics.bytes_read.saturating_add(bytes_read);
        metrics.read_us = metrics.read_us.saturating_add(result.read_us);
        metrics.parse_us = metrics.parse_us.saturating_add(result.parse_us);
        metrics.write_us = metrics.write_us.saturating_add(result.write_us);
        if result.cache_status == "hit" {
            metrics.cache_hits += 1;
        }
        if result.cache_status == "miss" || result.cache_status == "recovered-older-version" {
            metrics.decoded += 1;
        }
        metrics.rows = metrics.rows.saturating_add(result.row_count);
        if result
            .stats_file
            .as_ref()
            .is_some_and(|path| !path.is_file())
        {
            result.status = "stats-export-missing".into();
            result.stats_file = None;
        }
        results.push(result);
    }
    mark_undiscovered_stale(cache, |key| {
        results
            .iter()
            .any(|result| result.candidate.slot_key == key)
    });
    #[cfg(feature = "diagnostics")]
    if export_tsv {
        log(&format!(
            "save-reader-discovery roots={} candidates={} elapsed_us={} output_dir={}",
            roots.len(),
            results.len(),
            started.elapsed().as_micros(),
            output_dir.display()
        ));
    }
    (results, metrics)
}

#[cfg(not(feature = "diagnostics"))]
fn poll_automatic(cache: &mut HashMap<String, CachedExport>) {
    let roots = save_roots();
    let candidates = discover_slots(&roots);
    poll_candidates(cache, &candidates);
}

#[cfg(any(not(feature = "diagnostics"), test))]
fn poll_candidates(cache: &mut HashMap<String, CachedExport>, candidates: &[SaveCandidate]) {
    let Ok(keys) = embedded_keys() else {
        return;
    };
    for candidate in candidates {
        let marker = quick_marker(&candidate.path).ok();
        if let Some(previous) = cache.get(&candidate.slot_key) {
            if previous.path == candidate.path {
                if marker.is_some() && previous.probe_marker.as_ref() == marker.as_ref() {
                    continue;
                }
                if marker.is_none() && previous.stale && previous.probe_marker.is_none() {
                    continue;
                }
            }
        }
        // Only changed, new, or incomplete candidates need the full decode path. Unchanged
        // candidates never allocate diagnostic SlotResult strings or construct row snapshots.
        let _ = process_candidate(candidate, Path::new(""), keys, cache, false);
    }
    mark_undiscovered_stale(cache, |key| {
        candidates.iter().any(|candidate| candidate.slot_key == key)
    });
}

fn mark_undiscovered_stale(
    cache: &mut HashMap<String, CachedExport>,
    mut is_observed: impl FnMut(&str) -> bool,
) {
    let mut stale_keys = Vec::new();
    for (key, entry) in cache.iter_mut() {
        if !is_observed(key) {
            entry.stale = true;
            // Force a new validation if this root/slot becomes visible again.
            entry.probe_marker = None;
            stale_keys.push(key.clone());
        }
    }
    if stale_keys.is_empty() {
        return;
    }
    let Some(snapshots) = SNAPSHOTS.get() else {
        return;
    };
    let Ok(mut snapshots) = snapshots.write() else {
        return;
    };
    for key in stale_keys {
        if let Some(snapshot) = snapshots.get(&key) {
            if snapshot.stale {
                continue;
            }
            let mut updated = (**snapshot).clone();
            updated.stale = true;
            let mut statistics = (*updated.statistics).clone();
            statistics.stale = true;
            updated.statistics = Arc::new(statistics);
            snapshots.insert(key, Arc::new(updated));
            SNAPSHOT_REVISION.fetch_add(1, Ordering::Release);
        }
    }
}

fn process_candidate(
    candidate: &SaveCandidate,
    _output_dir: &Path,
    keys: AsavKeys,
    cache: &mut HashMap<String, CachedExport>,
    export_tsv: bool,
) -> (SlotResult, u64) {
    let mut result = SlotResult {
        candidate: candidate.clone(),
        header: None,
        status: "unread".into(),
        cache_status: "miss".into(),
        #[cfg(feature = "diagnostics")]
        stats_file: None,
        row_count: 0,
        group_count: 0,
        read_us: 0,
        parse_us: 0,
        #[cfg(feature = "diagnostics")]
        write_us: 0,
        file_size: 0,
        error: String::new(),
    };

    let cache_key = candidate.slot_key.clone();
    let marker_started = Instant::now();
    let primary_marker = quick_marker(&candidate.path).ok();
    result.read_us = marker_started.elapsed().as_micros() as u64;
    if let Some(marker) = primary_marker.as_ref() {
        result.file_size = marker.size;
        if let Some(previous) = cache.get(&cache_key).cloned() {
            if previous.path == candidate.path && previous.probe_marker.as_ref() == Some(marker) {
                if previous.stale {
                    result.status = "stale-preserved".into();
                    result.cache_status = "stale".into();
                    result.error = "save has not changed since its last incomplete read".into();
                    result.header = Some(previous.data.header.clone());
                    result.row_count = previous.data.rows.len();
                    result.group_count = previous.data.group_count;
                    #[cfg(feature = "diagnostics")]
                    {
                        result.stats_file = previous.stats_file.clone();
                    }
                    publish_snapshot(
                        candidate,
                        previous.data.clone(),
                        true,
                        previous.generation,
                        previous.data_path.clone(),
                    );
                    return (result, (HEADER_SIZE + TAG_SIZE) as u64);
                }
                result.header = Some(previous.data.header.clone());
                result.status = "ok".into();
                result.cache_status = "hit".into();
                result.row_count = previous.data.rows.len();
                result.group_count = previous.data.group_count;
                #[cfg(feature = "diagnostics")]
                if export_tsv {
                    match export_stats(_output_dir, &previous.data, &previous.data_path, marker) {
                        Ok((path, write_us)) => {
                            result.stats_file = Some(path.clone());
                            result.write_us = write_us;
                            if let Some(entry) = cache.get_mut(&cache_key) {
                                entry.stats_file = Some(path);
                            }
                        }
                        Err(error) => {
                            result.status = "stats-export-failed".into();
                            result.error = error;
                        }
                    }
                }
                return (result, (HEADER_SIZE + TAG_SIZE) as u64);
            }
        }
    } else if let Some(previous) = cache.get(&cache_key).cloned() {
        if previous.path == candidate.path && previous.probe_marker.is_none() {
            result.status = "stale-preserved".into();
            result.cache_status = "stale".into();
            result.error = "save is absent or incomplete; retained last known-good snapshot".into();
            result.header = Some(previous.data.header.clone());
            result.row_count = previous.data.rows.len();
            result.group_count = previous.data.group_count;
            #[cfg(feature = "diagnostics")]
            {
                result.stats_file = previous.stats_file.clone();
            }
            publish_snapshot(
                candidate,
                previous.data.clone(),
                true,
                previous.generation,
                previous.data_path.clone(),
            );
            return (result, (HEADER_SIZE + TAG_SIZE) as u64);
        }
    }

    let mut versions = vec![(
        candidate.version_dir.clone(),
        candidate.path.clone(),
        4usize,
    )];
    versions.extend(
        candidate
            .fallback_versions
            .iter()
            .cloned()
            .map(|(version, path)| (version, path, 1)),
    );
    let mut selected: Option<(String, PathBuf, FileMarker, DecodedSave)> = None;
    let mut bytes_read = 0u64;
    let mut errors = Vec::new();
    for (version_dir, path, attempts) in versions {
        let (raw, marker, read_us) = match read_stable_with(&path, attempts) {
            Ok(found) => found,
            Err(error) => {
                errors.push(format!("{version_dir}: {error}"));
                continue;
            }
        };
        bytes_read = bytes_read.saturating_add(raw.len() as u64);
        result.read_us = result.read_us.saturating_add(read_us);
        result.file_size = marker.size;
        let parse_started = Instant::now();
        match decode_save(&raw, &keys) {
            Ok(decoded) => {
                result.parse_us = result
                    .parse_us
                    .saturating_add(parse_started.elapsed().as_micros() as u64);
                selected = Some((version_dir, path, marker, decoded));
                break;
            }
            Err(error) => {
                result.parse_us = result
                    .parse_us
                    .saturating_add(parse_started.elapsed().as_micros() as u64);
                errors.push(format!("{version_dir}: {error}"));
            }
        }
    }
    let Some((selected_version, selected_path, stable_marker, decoded)) = selected else {
        result.status = if primary_marker.is_some() {
            "decode-failed".into()
        } else {
            "unstable-or-incomplete".into()
        };
        result.cache_status = "stale".into();
        result.error = errors.join(" | ");
        if let Some(previous) = cache.get(&cache_key).cloned() {
            result.row_count = previous.data.rows.len();
            result.group_count = previous.data.group_count;
            result.header = Some(previous.data.header.clone());
            #[cfg(feature = "diagnostics")]
            {
                result.stats_file = previous.stats_file.clone();
            }
            publish_snapshot(
                candidate,
                previous.data.clone(),
                true,
                previous.generation,
                previous.data_path.clone(),
            );
            cache.insert(
                cache_key,
                CachedExport {
                    path: candidate.path.clone(),
                    data_path: previous.data_path.clone(),
                    probe_marker: primary_marker,
                    stale: true,
                    data: previous.data.clone(),
                    generation: previous.generation,
                    #[cfg(feature = "diagnostics")]
                    stats_file: previous.stats_file.clone(),
                },
            );
        }
        return (result, bytes_read);
    };

    // A fallback version may be used on cold start, but never downgrade a known-good snapshot
    // while the newest save is incomplete or corrupt.
    if selected_version != candidate.version_dir {
        if let Some(previous) = cache.get(&cache_key).cloned() {
            result.status = "incomplete-preserved".into();
            result.cache_status = "stale".into();
            result.error = "newest save version failed; retained last known-good snapshot".into();
            result.header = Some(previous.data.header.clone());
            result.row_count = previous.data.rows.len();
            result.group_count = previous.data.group_count;
            #[cfg(feature = "diagnostics")]
            {
                result.stats_file = previous.stats_file.clone();
            }
            publish_snapshot(
                candidate,
                previous.data.clone(),
                true,
                previous.generation,
                previous.data_path.clone(),
            );
            cache.insert(
                cache_key,
                CachedExport {
                    path: candidate.path.clone(),
                    data_path: previous.data_path.clone(),
                    probe_marker: primary_marker,
                    stale: true,
                    data: previous.data.clone(),
                    generation: previous.generation,
                    #[cfg(feature = "diagnostics")]
                    stats_file: previous.stats_file.clone(),
                },
            );
            return (result, bytes_read);
        }
    }

    result.candidate.path = selected_path.clone();
    result.candidate.version_dir = selected_version.clone();
    result.header = Some(decoded.header.clone());
    result.row_count = decoded.rows.len();
    result.group_count = decoded.group_count;
    result.status = "ok".into();
    result.cache_status = if selected_version != candidate.version_dir {
        "recovered-older-version".into()
    } else {
        "miss".into()
    };

    let previous_generation = cache
        .get(&cache_key)
        .map(|entry| entry.generation)
        .unwrap_or(0);
    let generation = previous_generation.saturating_add(1);
    let data = Arc::new(decoded);
    let stale = selected_version != candidate.version_dir;
    #[cfg(not(feature = "diagnostics"))]
    let _ = stable_marker;
    publish_snapshot(
        candidate,
        data.clone(),
        stale,
        generation,
        selected_path.clone(),
    );
    #[cfg(feature = "diagnostics")]
    let stats_file = if export_tsv {
        match export_stats(_output_dir, &data, &selected_path, &stable_marker) {
            Ok((path, write_us)) => {
                result.write_us = write_us;
                result.stats_file = Some(path.clone());
                Some(path)
            }
            Err(error) => {
                result.status = "stats-export-failed".into();
                result.error = error;
                None
            }
        }
    } else {
        None
    };
    #[cfg(not(feature = "diagnostics"))]
    let _ = export_tsv;
    cache.insert(
        cache_key,
        CachedExport {
            path: candidate.path.clone(),
            data_path: selected_path,
            probe_marker: primary_marker,
            stale,
            data,
            generation,
            #[cfg(feature = "diagnostics")]
            stats_file,
        },
    );
    (result, bytes_read)
}

fn publish_snapshot(
    candidate: &SaveCandidate,
    data: Arc<DecodedSave>,
    stale: bool,
    generation: u64,
    data_path: PathBuf,
) {
    let snapshots = SNAPSHOTS.get_or_init(|| RwLock::new(BTreeMap::new()));
    if let Ok(mut current) = snapshots.write() {
        if let Some(previous) = current.get(&candidate.slot_key) {
            if previous.generation == generation && previous.path == data_path {
                if previous.stale == stale {
                    return;
                }
                let mut updated = (**previous).clone();
                updated.stale = stale;
                let mut statistics = (*updated.statistics).clone();
                statistics.stale = stale;
                updated.statistics = Arc::new(statistics);
                current.insert(candidate.slot_key.clone(), Arc::new(updated));
                SNAPSHOT_REVISION.fetch_add(1, Ordering::Release);
                return;
            }
        }
    }
    let statistics = Arc::new(crate::game_stats::Snapshot::from_save(
        &data,
        &candidate.source,
        stale,
        generation,
    ));
    if let Ok(mut snapshots) = snapshots.write() {
        snapshots.insert(
            candidate.slot_key.clone(),
            Arc::new(SaveSnapshot {
                slot_key: candidate.slot_key.clone(),
                source: candidate.source.clone(),
                path: data_path,
                stale,
                generation,
                data,
                statistics,
            }),
        );
        SNAPSHOT_REVISION.fetch_add(1, Ordering::Release);
    }
}

#[cfg(feature = "diagnostics")]
fn write_manifest(session: &str, capture_id: u64, results: &[SlotResult]) -> bool {
    let dir = diagnostics_dir();
    if fs::create_dir_all(&dir).is_err() {
        return false;
    }
    let path = dir.join("save-reader-captures-v1.tsv");
    let Ok(file) = OpenOptions::new().create(true).append(true).open(path) else {
        return false;
    };
    let write_header = file
        .metadata()
        .map(|metadata| metadata.len() == 0)
        .unwrap_or(false);
    let mut output = BufWriter::with_capacity(64 * 1024, file);
    if write_header && writeln!(output, "{MANIFEST_HEADER}").is_err() {
        return false;
    }
    for result in results {
        let header = result.header.as_ref();
        let row = [
            session.to_owned(),
            capture_id.to_string(),
            "unknown".to_owned(),
            result.candidate.source.clone(),
            header
                .map(|value| value.slot.as_str())
                .unwrap_or_else(|| result.candidate.slot_dir.as_str())
                .to_owned(),
            header
                .map(|value| value.slot.as_str())
                .unwrap_or("")
                .to_owned(),
            result.candidate.version_dir.clone(),
            result.candidate.path.to_string_lossy().into_owned(),
            result.file_size.to_string(),
            header
                .map(|value| value.saved_at_unix.to_string())
                .unwrap_or_default(),
            header
                .map(|value| value.title.as_str())
                .unwrap_or("")
                .to_owned(),
            header
                .map(|value| format!("{:.8}", value.percent))
                .unwrap_or_default(),
            result.cache_status.clone(),
            result.status.clone(),
            result.group_count.to_string(),
            result.row_count.to_string(),
            result.read_us.to_string(),
            result.parse_us.to_string(),
            result.write_us.to_string(),
            result
                .stats_file
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            result.error.clone(),
        ];
        let line = row
            .iter()
            .map(|field| tsv_cell(field))
            .collect::<Vec<_>>()
            .join("\t");
        if writeln!(output, "{line}").is_err() {
            return false;
        }
    }
    output.flush().is_ok()
}

#[cfg(feature = "diagnostics")]
fn export_stats(
    output_dir: &Path,
    decoded: &DecodedSave,
    data_path: &Path,
    marker: &FileMarker,
) -> Result<(PathBuf, u64), String> {
    let signature = marker_hash(marker, data_path);
    let slot = safe_name(&decoded.header.slot);
    let path = output_dir.join(format!(
        "save-reader-stats-{}-{slot}-{signature:016x}.tsv",
        decoded.header.saved_at_unix
    ));
    if path.is_file() {
        return Ok((path, 0));
    }
    let started = Instant::now();
    write_stats_atomic(&path, decoded)?;
    Ok((path, started.elapsed().as_micros() as u64))
}

#[cfg(feature = "diagnostics")]
fn write_stats_atomic(path: &Path, decoded: &DecodedSave) -> Result<(), String> {
    let mut temporary = path.to_path_buf();
    temporary.set_extension("tsv.tmp");
    let file = File::create(&temporary).map_err(|error| error.to_string())?;
    let mut output = BufWriter::with_capacity(256 * 1024, file);
    writeln!(
        output,
        "# schema_version=1 active_slot=unknown slot={} title={} saved_at_unix={} header_percent={:.8} rows={} groups={}",
        tsv_cell(&decoded.header.slot),
        tsv_cell(&decoded.header.title),
        decoded.header.saved_at_unix,
        decoded.header.percent,
        decoded.rows.len(),
        decoded.group_count
    )
    .map_err(|error| error.to_string())?;
    writeln!(output, "{STATS_HEADER}").map_err(|error| error.to_string())?;
    for row in &decoded.rows {
        let (base_name, base_confidence) = catalog_entry(
            &crate::stats_hash_db_catalog::STAT_BASE_NAMES,
            row.base_hash,
        );
        let (qualifier_name, qualifier_confidence) = catalog_entry(
            &crate::stats_hash_db_catalog::STAT_QUALIFIER_NAMES,
            row.qualifier_hash,
        );
        let (owner_name, owner_confidence) = catalog_entry(
            &crate::stats_hash_db_catalog::STAT_OWNER_NAMES,
            row.owner_hash,
        );
        let owner_scope = match row.owner_hash {
            0x5b5e_effe => "general",
            0x2535_0e5c => "jason",
            0xb363_4b85 => "lucia",
            0x99b6_b6dc => "with_partner",
            _ => "other",
        };
        let screen_label = crate::stats_hash_db_catalog::SCREEN_LABELS
            .binary_search_by_key(
                &(row.base_hash, row.qualifier_hash, row.owner_hash),
                |entry| (entry.0, entry.1, entry.2),
            )
            .ok()
            .map(|index| crate::stats_hash_db_catalog::SCREEN_LABELS[index].3)
            .unwrap_or("");
        let fields = [
            decoded.header.slot.clone(),
            decoded.header.saved_at_unix.to_string(),
            format!("{:.8}", decoded.header.percent),
            "unknown".to_owned(),
            format!("0x{:08x}", row.group_id),
            row.value_type.to_owned(),
            row.row_index.to_string(),
            row.base_index.to_string(),
            format!("0x{:08x}", row.base_hash),
            base_name.unwrap_or("").to_owned(),
            confidence_name(base_confidence).to_owned(),
            row.qualifier_index.to_string(),
            format!("0x{:08x}", row.qualifier_hash),
            qualifier_name.unwrap_or("").to_owned(),
            confidence_name(qualifier_confidence).to_owned(),
            row.owner_index.to_string(),
            format!("0x{:08x}", row.owner_hash),
            owner_name.unwrap_or("").to_owned(),
            confidence_name(owner_confidence).to_owned(),
            owner_scope.to_owned(),
            screen_label.to_owned(),
            row.value_exact.clone(),
            row.value_f32_bits
                .map(|value| format!("0x{value:08x}"))
                .unwrap_or_default(),
        ];
        let line = fields
            .iter()
            .map(|field| tsv_cell(field))
            .collect::<Vec<_>>()
            .join("\t");
        if let Err(error) = writeln!(output, "{line}") {
            let _ = fs::remove_file(&temporary);
            return Err(error.to_string());
        }
    }
    output.flush().map_err(|error| error.to_string())?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| error.to_string())?;
    }
    fs::rename(&temporary, path).map_err(|error| error.to_string())
}

#[cfg(feature = "diagnostics")]
fn catalog_entry(entries: &[(u32, &'static str, u8)], hash: u32) -> (Option<&'static str>, u8) {
    match entries.binary_search_by_key(&hash, |entry| entry.0) {
        Ok(index) => (Some(entries[index].1), entries[index].2),
        Err(_) => (None, 0),
    }
}

#[cfg(feature = "diagnostics")]
fn confidence_name(confidence: u8) -> &'static str {
    match confidence {
        1 => "named",
        2 => "likely",
        3 => "inferred",
        4 => "confirmed",
        _ => "",
    }
}

#[cfg(feature = "diagnostics")]
fn tsv_cell(value: &str) -> String {
    if value.contains(['\t', '\r', '\n', '"']) {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn diagnostics_dir() -> PathBuf {
    let base = env_path("ACH_DIR")
        .or_else(|| env_path("LOCALAPPDATA").map(|path| path.join("GTA VI Achievements Enhanced")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("diagnostics")
}

fn config_file() -> PathBuf {
    diagnostics_dir()
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("save_reader.ini")
}

fn env_path(name: &str) -> Option<PathBuf> {
    let value = std::env::var(name).ok()?;
    expand_path(value.trim()).filter(|path| !path.as_os_str().is_empty())
}

fn save_roots() -> Vec<(PathBuf, String)> {
    let mut roots = Vec::new();
    if let Some(path) = env_path("ACH_SAVE_DIR") {
        roots.push((normalize_save_root(path), "manual:ACH_SAVE_DIR".to_owned()));
    }
    if let Ok(config) = fs::read_to_string(config_file()) {
        if let Some(value) = config.lines().find_map(|line| {
            let line = line.trim();
            let (key, value) = line.split_once('=')?;
            key.trim()
                .eq_ignore_ascii_case("save_root")
                .then(|| value.trim())
        }) {
            if let Some(path) = expand_path(value) {
                roots.push((
                    normalize_save_root(path),
                    "manual:save_reader.ini".to_owned(),
                ));
            }
        }
    }

    // The active loader's explicit data root wins over historical/default roots.
    for key in [
        "LARP_DATA_DIR",
        "BOGDY_DATA_DIR",
        "DARNER_DATA_DIR",
        "VICTORY_DATA_DIR",
        "VICTORYX_DATA_DIR",
        "LEONIDA_DATA_DIR",
        "JUSTCITY_DATA_DIR",
        "CNF_DATA_DIR",
        "VODKA_DATA_DIR",
        "CLANCY_DATA_DIR",
        "JAXE_DATA_DIR",
        "KN_DATA_DIR",
        "LEILA_DATA_DIR",
        "DATA_DIR",
    ] {
        if let Some(path) = env_path(key) {
            roots.push((normalize_save_root(path), format!("env:{key}")));
        }
    }
    for (home_key, data_key) in [
        ("DARNER_HOME", "DARNER_HOME/data"),
        ("VICTORY_HOME", "VICTORY_HOME/data"),
        ("VODKA_HOME", "VODKA_HOME/data"),
        ("LARP_HOME", "LARP_HOME/data"),
    ] {
        if let Some(path) = env_path(home_key) {
            roots.push((
                normalize_save_root(path.join("data")),
                format!("env:{data_key}"),
            ));
        }
    }

    roots.extend(darner_config_roots());
    roots.extend(
        crate::saves::known_roots()
            .into_iter()
            .map(|path| (path, "saves.rs-known-root".to_owned())),
    );

    if let Some(local) = env_path("LOCALAPPDATA") {
        for (relative, source) in [
            ("larp/data", "localappdata:larp"),
            ("bogdy/data", "localappdata:bogdy"),
            ("darner/data", "localappdata:darner"),
            ("victory/data", "localappdata:victory"),
            ("JustCity/data", "localappdata:JustCity"),
            ("CNF-Larp/data", "localappdata:CNF-Larp"),
            ("CNF-Larp-AMD/data", "localappdata:CNF-Larp-AMD"),
            ("CNF-Larp-Community/data", "localappdata:CNF-Larp-Community"),
            ("gimzzylarp/data", "localappdata:gimzzylarp"),
            ("VictoryX/game/data", "localappdata:VictoryX"),
            ("Leonida/d3d12/data", "localappdata:Leonida"),
            ("revictory/data", "localappdata:revictory"),
            ("clancy/data", "localappdata:clancy"),
            ("jaxe/data", "localappdata:jaxe"),
            ("kestrel-next/data", "localappdata:kestrel-next"),
            ("Leila/data", "localappdata:Leila"),
            ("VIctoryBogdy/data", "localappdata:VIctoryBogdy"),
        ] {
            roots.push((normalize_save_root(local.join(relative)), source.to_owned()));
        }
    }
    if let Some(roaming) = env_path("APPDATA") {
        for (relative, source) in [
            ("app.skuza.vodka/data", "appdata:VODKA"),
            ("app.vglalala.vodka-rdna/data", "appdata:VODKA-RDNA"),
            ("GimzzyLarp/data", "appdata:GimzzyLarp"),
        ] {
            roots.push((
                normalize_save_root(roaming.join(relative)),
                source.to_owned(),
            ));
        }
    }

    roots.extend(portable_roots());
    let mut seen = std::collections::HashSet::new();
    roots.retain(|(path, _)| !is_network_path(path) && seen.insert(path_key(path)));
    roots
}

fn path_key(path: &Path) -> String {
    path.to_string_lossy()
        .replace('/', "\\")
        .trim_end_matches('\\')
        .to_ascii_lowercase()
}

fn normalize_save_root(path: PathBuf) -> PathBuf {
    let last = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    if last.eq_ignore_ascii_case("saves") {
        return path;
    }
    if last.eq_ignore_ascii_case(TITLE_ID) {
        return path.join("saves");
    }
    path.join(TITLE_ID).join("saves")
}

fn expand_path(value: &str) -> Option<PathBuf> {
    let cleaned = value.trim().trim_matches('"').trim_matches('\'');
    if cleaned.is_empty() {
        return None;
    }
    let mut expanded = String::new();
    let mut rest = cleaned;
    while let Some(start) = rest.find('%') {
        expanded.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let Some(end) = after.find('%') else {
            expanded.push_str(&rest[start..]);
            rest = "";
            break;
        };
        let name = &after[..end];
        if let Ok(value) = std::env::var(name) {
            expanded.push_str(&value);
        } else {
            expanded.push_str(&rest[start..start + end + 2]);
        }
        rest = &after[end + 1..];
    }
    expanded.push_str(rest);
    Some(PathBuf::from(expanded))
}

fn darner_config_roots() -> Vec<(PathBuf, String)> {
    let mut config_paths = Vec::new();
    if let Some(config) = env_path("DARNER_CONFIG") {
        config_paths.push(config);
    }
    if let Some(home) = env_path("DARNER_HOME") {
        config_paths.push(home.join("darner.toml"));
    }
    if let Some(local) = env_path("LOCALAPPDATA") {
        config_paths.push(local.join("darner/darner.toml"));
    }
    config_paths.sort();
    config_paths.dedup();
    let mut roots = Vec::new();
    for path in config_paths {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let mut in_paths = false;
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.starts_with('[') && line.ends_with(']') {
                in_paths = line[1..line.len() - 1].trim().eq_ignore_ascii_case("paths");
                continue;
            }
            if !in_paths {
                continue;
            }
            if let Some(value) = line
                .strip_prefix("data")
                .and_then(|rest| rest.trim_start().strip_prefix('='))
            {
                if let Some(data) = expand_path(value.trim()) {
                    roots.push((normalize_save_root(data), "config:darner.toml".to_owned()));
                }
            }
        }
    }
    roots
}

fn portable_roots() -> Vec<(PathBuf, String)> {
    let mut roots = Vec::new();
    let Ok(executable) = std::env::current_exe() else {
        return roots;
    };
    let mut parent = executable.parent();
    for depth in 0..6 {
        let Some(directory) = parent else { break };
        roots.push((
            normalize_save_root(directory.join("data")),
            format!("portable:exe-parent-{depth}/data"),
        ));
        roots.push((
            normalize_save_root(directory.join("Larp/data")),
            format!("portable:exe-parent-{depth}/Larp/data"),
        ));
        parent = directory.parent();
    }
    roots
}

fn is_network_path(path: &Path) -> bool {
    let value = path.to_string_lossy();
    value.starts_with("\\\\") || value.starts_with("//")
}

fn discover_slots(roots: &[(PathBuf, String)]) -> Vec<SaveCandidate> {
    let mut candidates = BTreeMap::<String, SaveCandidate>::new();
    for (root, source) in roots {
        let Ok(users) = fs::read_dir(root) else {
            continue;
        };
        for user in users.flatten().filter(|entry| entry.path().is_dir()) {
            let Ok(titles) = fs::read_dir(user.path()) else {
                continue;
            };
            for title in titles.flatten().filter(|entry| entry.path().is_dir()) {
                let Ok(slots) = fs::read_dir(title.path()) else {
                    continue;
                };
                for slot in slots.flatten().filter(|entry| entry.path().is_dir()) {
                    let slot_dir = slot.file_name().to_string_lossy().into_owned();
                    if !slot_dir.starts_with("SARC") {
                        continue;
                    }
                    let Some(versions) = version_dirs(&slot.path()) else {
                        continue;
                    };
                    let Some((_, latest_dir)) = versions.first() else {
                        continue;
                    };
                    let path = latest_dir.join("0");
                    let fallback_versions = versions
                        .iter()
                        .skip(1)
                        .filter_map(|(number, directory)| {
                            let path = directory.join("0");
                            path.is_file().then(|| (format!("v{number}"), path))
                        })
                        .collect();
                    let candidate = SaveCandidate {
                        path: path.clone(),
                        source: source.clone(),
                        #[cfg(feature = "diagnostics")]
                        slot_dir: slot_dir.clone(),
                        slot_key: format!(
                            "{}/{}/{}",
                            user.file_name().to_string_lossy().to_ascii_lowercase(),
                            title.file_name().to_string_lossy().to_ascii_lowercase(),
                            slot_dir.to_ascii_lowercase()
                        ),
                        version_dir: latest_dir
                            .file_name()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .into_owned(),
                        fallback_versions,
                    };
                    candidates
                        .entry(candidate.slot_key.clone())
                        .or_insert(candidate);
                }
            }
        }
    }
    candidates.into_values().collect()
}

fn version_dirs(slot_dir: &Path) -> Option<Vec<(u64, PathBuf)>> {
    let mut versions = fs::read_dir(slot_dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            if !entry.path().is_dir() {
                return None;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let number = name.strip_prefix('v')?.parse::<u64>().ok()?;
            Some((number, entry.path()))
        })
        .collect::<Vec<_>>();
    versions.sort_by(|left, right| right.0.cmp(&left.0));
    (!versions.is_empty()).then_some(versions)
}

#[cfg(feature = "diagnostics")]
fn safe_name(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric() || *character == '-')
        .take(32)
        .collect::<String>()
}

fn modified_ns(metadata: &fs::Metadata) -> u128 {
    metadata
        .modified()
        .ok()
        .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or_default()
}

fn quick_marker(path: &Path) -> Result<FileMarker, String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let metadata = file.metadata().map_err(|error| error.to_string())?;
    if metadata.len() < (HEADER_SIZE + TAG_SIZE) as u64 || metadata.len() > MAX_FILE_SIZE {
        return Err(format!("unsupported file size {}", metadata.len()));
    }
    let mut header = [0u8; HEADER_SIZE];
    file.read_exact(&mut header)
        .map_err(|error| error.to_string())?;
    let logical_end = u32::from_le_bytes(header[0x168..0x16c].try_into().unwrap()) as u64;
    if logical_end < (HEADER_SIZE + TAG_SIZE) as u64 || logical_end > metadata.len() {
        return Err("invalid ASAV logical end".into());
    }
    let mut tag = [0u8; TAG_SIZE];
    file.seek(SeekFrom::Start(logical_end - TAG_SIZE as u64))
        .map_err(|error| error.to_string())?;
    file.read_exact(&mut tag)
        .map_err(|error| error.to_string())?;
    Ok(FileMarker {
        size: metadata.len(),
        modified_ns: modified_ns(&metadata),
        header,
        tag,
    })
}

fn read_stable_with(path: &Path, tries: usize) -> Result<(Vec<u8>, FileMarker, u64), String> {
    let started = Instant::now();
    let mut last_error = String::from("save changed while being read");
    for attempt in 0..tries.max(1) {
        let before = match quick_marker(path) {
            Ok(marker) => marker,
            Err(error) => {
                last_error = error;
                std::thread::sleep(Duration::from_millis(180));
                continue;
            }
        };
        let mut file = match File::open(path) {
            Ok(file) => file,
            Err(error) => {
                last_error = error.to_string();
                std::thread::sleep(Duration::from_millis(180));
                continue;
            }
        };
        let mut raw = Vec::with_capacity(before.size as usize);
        if let Err(error) = file.read_to_end(&mut raw) {
            last_error = error.to_string();
            std::thread::sleep(Duration::from_millis(180));
            continue;
        }
        let after = match quick_marker(path) {
            Ok(marker) => marker,
            Err(error) => {
                last_error = error;
                std::thread::sleep(Duration::from_millis(180));
                continue;
            }
        };
        if before == after && raw.len() as u64 == after.size {
            return Ok((raw, after, started.elapsed().as_micros() as u64));
        }
        last_error = format!("save changed during read attempt {}", attempt + 1);
        std::thread::sleep(Duration::from_millis(180));
    }
    Err(last_error)
}

#[cfg(feature = "diagnostics")]
fn marker_hash(marker: &FileMarker, path: &Path) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut feed = |bytes: &[u8]| {
        for byte in bytes {
            hash = (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    feed(path.to_string_lossy().as_bytes());
    feed(&marker.size.to_le_bytes());
    feed(&marker.modified_ns.to_le_bytes());
    feed(&marker.header);
    feed(&marker.tag);
    drop(feed);
    hash
}

fn header_checksum(header: &[u8]) -> u32 {
    let mut copy = header[..HEADER_SIZE].to_vec();
    copy[0x160..0x164].fill(0);
    joaat_signed(&copy, 0x4bf6_72ed)
}

fn joaat_signed(bytes: &[u8], seed: u32) -> u32 {
    let mut value = seed;
    for byte in bytes {
        value = value.wrapping_add(*byte as i8 as i32 as u32);
        value = value.wrapping_add(value << 10);
        value ^= value >> 6;
    }
    value = value.wrapping_add(value << 3);
    value ^= value >> 11;
    value.wrapping_add(value << 15)
}

fn parse_header(raw: &[u8]) -> Result<SaveHeader, String> {
    if raw.len() < HEADER_SIZE || &raw[..4] != b"ASAV" {
        return Err("missing ASAV header".into());
    }
    let read_u32 = |offset: usize| -> u32 {
        u32::from_le_bytes(raw[offset..offset + 4].try_into().expect("header range"))
    };
    if read_u32(0x14) as usize != HEADER_SIZE {
        return Err("unexpected ASAV header size".into());
    }
    let version = read_u32(0x04);
    let kind = read_u32(0x08);
    let mode = read_u32(0x0c);
    let flags = read_u32(0x10);
    if !matches!(version, 1 | 2) || kind != 1 || mode != 3 || flags != 0x180 {
        return Err(format!("unsupported ASAV story header version={version} kind={kind} mode={mode} flags=0x{flags:x}"));
    }
    if read_u32(0x160) != header_checksum(raw) {
        return Err("ASAV header checksum mismatch".into());
    }
    let end = read_u32(0x168) as usize;
    let clear_size = read_u32(0x18) as usize;
    let decoded_size = read_u32(0x1c) as usize;
    if end < HEADER_SIZE + 16 + TAG_SIZE || (end - HEADER_SIZE - TAG_SIZE) % 16 != 0 {
        return Err("invalid ASAV logical end".into());
    }
    if end > raw.len()
        || clear_size <= HEADER_SIZE
        || clear_size > end - TAG_SIZE
        || decoded_size <= HEADER_SIZE
        || decoded_size > HEADER_SIZE + MAX_JSAV_SIZE
    {
        return Err("ASAV sizes are outside supported limits".into());
    }
    let title_units = raw[0x28..0x128]
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|unit| *unit != 0);
    let title = String::from_utf16_lossy(&title_units.collect::<Vec<_>>())
        .chars()
        .filter(|character| !character.is_control())
        .collect::<String>();
    let slot_bytes = &raw[0x128..0x150];
    let slot_end = slot_bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(slot_bytes.len());
    let slot = String::from_utf8_lossy(&slot_bytes[..slot_end]).into_owned();
    let percent = f32::from_le_bytes(raw[0x158..0x15c].try_into().expect("header range"));
    if !percent.is_finite() || !(0.0..=100.0).contains(&percent) || !slot.starts_with("SARC") {
        return Err("invalid story save title, slot, or completion percentage".into());
    }
    let saved_at_unix = u64::from_le_bytes(raw[0x20..0x28].try_into().expect("header range"));
    Ok(SaveHeader {
        version,
        slot,
        title,
        saved_at_unix,
        percent,
        end,
        clear_size,
        decoded_size,
    })
}

fn sha256_resume(state: &[u32; 8], message: &[u8]) -> [u8; 32] {
    use sha2::digest::generic_array::GenericArray;
    use sha2::digest::typenum::U64;

    let mut state = *state;
    let total = 64u64 + message.len() as u64;
    let mut padded = Vec::with_capacity(message.len() + 72);
    padded.extend_from_slice(message);
    padded.push(0x80);
    let zero_count = (56 + 64 - ((total + 1) % 64) as usize) % 64;
    padded.resize(padded.len() + zero_count, 0);
    padded.extend_from_slice(&total.wrapping_mul(8).to_be_bytes());
    let blocks = padded
        .chunks_exact(64)
        .map(GenericArray::<u8, U64>::clone_from_slice)
        .collect::<Vec<_>>();
    sha2::compress256(&mut state, &blocks);
    let mut digest = [0u8; 32];
    for (index, word) in state.iter().enumerate() {
        digest[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    digest
}

fn save_tag(keys: &AsavKeys, covered: &[u8]) -> [u8; TAG_SIZE] {
    let inner = sha256_resume(&keys.inner, covered);
    sha256_resume(&keys.outer, &inner)
}

fn decode_save(raw: &[u8], keys: &AsavKeys) -> Result<DecodedSave, String> {
    if raw.len() as u64 > MAX_FILE_SIZE {
        return Err(format!("ASAV file exceeds {} bytes", MAX_FILE_SIZE));
    }
    let header = parse_header(raw)?;
    let encrypted_end = header.end - TAG_SIZE;
    let encrypted = &raw[HEADER_SIZE..encrypted_end];
    if encrypted.is_empty() || encrypted.len() % 16 != 0 {
        return Err("ASAV encrypted payload is not block aligned".into());
    }
    let tag = save_tag(keys, &raw[..encrypted_end]);
    if tag != raw[encrypted_end..header.end] {
        return Err("ASAV integrity trailer mismatch".into());
    }
    let mut decrypted = encrypted.to_vec();
    let mut cipher = AesCtr::new_from_slices(&keys.key, &keys.counter)
        .map_err(|_| "invalid AES key or counter")?;
    cipher.apply_keystream(&mut decrypted);
    let padding = *decrypted.last().ok_or("empty encrypted ASAV body")? as usize;
    if padding == 0
        || padding > 16
        || decrypted.len() < padding
        || decrypted[decrypted.len() - padding..]
            .iter()
            .any(|byte| *byte as usize != padding)
    {
        return Err("ASAV PKCS#7 padding mismatch".into());
    }
    decrypted.truncate(decrypted.len() - padding);
    if HEADER_SIZE + decrypted.len() != header.clear_size {
        return Err("ASAV compressed-size mismatch".into());
    }
    let expected_jsav_size = header.decoded_size - HEADER_SIZE;
    let jsav = lz4_flex::block::decompress(&decrypted, expected_jsav_size)
        .map_err(|error| format!("ASAV LZ4 decode failed: {error}"))?;
    if jsav.len() != expected_jsav_size {
        return Err("ASAV decoded-size mismatch".into());
    }
    let (rows, extensions) = parse_jsav_stats(&jsav)?;
    Ok(DecodedSave {
        header,
        group_count: rows
            .iter()
            .map(|row| row.group_id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        rows,
        extensions,
    })
}

fn parse_jsav_stats(jsav: &[u8]) -> Result<(Vec<StatRow>, SaveExtensions), String> {
    if jsav.len() < 16 || &jsav[..4] != b"JSAV" {
        return Err("decrypted payload is not JSAV".into());
    }
    if u32::from_le_bytes(jsav[4..8].try_into().unwrap()) != 3 {
        return Err("unsupported JSAV version".into());
    }
    let code_count = u32::from_le_bytes(jsav[8..12].try_into().unwrap()) as usize;
    let script_count = u32::from_le_bytes(jsav[12..16].try_into().unwrap()) as usize;
    let block_count = code_count
        .checked_add(script_count)
        .ok_or("JSAV block count overflow")?;
    if block_count == 0 || block_count > MAX_JSAV_BLOCKS || 16 + 20 * block_count > jsav.len() {
        return Err(format!("invalid JSAV block count {block_count}"));
    }
    for index in 0..block_count {
        let offset = 16 + index * 20;
        let hash = u32::from_le_bytes(jsav[offset..offset + 4].try_into().unwrap());
        let block_offset =
            u32::from_le_bytes(jsav[offset + 12..offset + 16].try_into().unwrap()) as usize;
        let block_len =
            u32::from_le_bytes(jsav[offset + 16..offset + 20].try_into().unwrap()) as usize;
        let block_end = block_offset
            .checked_add(block_len)
            .ok_or("JSAV section offset overflow")?;
        if block_offset < 16 + block_count * 20 || block_end > jsav.len() {
            return Err(format!("JSAV block {index} is outside the payload"));
        }
        let block: Value = serde_json::from_slice(&jsav[block_offset..block_end])
            .map_err(|error| format!("JSAV block {index} JSON invalid: {error}"))?;
        let Some(inner) = block.as_object().and_then(|object| object.values().next()) else {
            return Err(format!("JSAV block {index} wrapper invalid"));
        };
        let expected = format!("$0x{hash:08x}");
        if inner
            .as_object()
            .and_then(|object| object.keys().next())
            .map(String::as_str)
            != Some(expected.as_str())
        {
            return Err(format!("JSAV block {index} hash/index mismatch"));
        }
    }
    let body_start = jsav
        .windows(BODY_MAGIC.len())
        .position(|window| window == BODY_MAGIC)
        .ok_or("JSAV JSON body not found")?;
    let body_end = jsav
        .iter()
        .rposition(|byte| *byte != 0)
        .map(|index| index + 1)
        .unwrap_or(body_start);
    let body = &jsav[body_start..body_end];
    let body: Value =
        serde_json::from_slice(body).map_err(|error| format!("JSAV body invalid: {error}"))?;
    let code_blocks = body
        .get("CodeSaveBlocks")
        .and_then(Value::as_array)
        .ok_or("JSAV code blocks missing")?;
    let script_blocks = body
        .get("ScriptSaveBlocks")
        .and_then(Value::as_array)
        .ok_or("JSAV script blocks missing")?;
    if code_blocks.len() != code_count || script_blocks.len() != script_count {
        return Err("JSAV index/body block counts differ".into());
    }
    let stats_key = "$0x0635cbd9";
    let code_key = "$0x7a47cb05";
    let stats = code_blocks
        .iter()
        .filter_map(|block| block.get(code_key).and_then(|code| code.get(stats_key)))
        .next()
        .ok_or("Stats section 0x0635cbd9 not found")?;
    let rows = parse_stats_root(stats)?;
    let extensions = parse_save_extensions(code_blocks, script_blocks, &rows);
    Ok((rows, extensions))
}

fn parse_save_extensions(
    code_blocks: &[Value],
    script_blocks: &[Value],
    rows: &[StatRow],
) -> SaveExtensions {
    let player = unique_hash_value_in(code_blocks, 0x22a8_7829).and_then(parse_player_extension);
    let physique = unique_hash_value_in(script_blocks, 0x46f1_4889)
        .and_then(parse_physique_extension)
        .unwrap_or_default();
    let map_section = unique_hash_value_in(code_blocks, 0x6ac5_93ca)
        .or_else(|| unique_hash_value_in(script_blocks, 0x6ac5_93ca));
    let map = map_section.and_then(parse_map_progress);

    let mut extensions = player.unwrap_or_default();
    for (owner_hash, level_rows) in physique {
        if let Some(character) = extensions
            .characters
            .iter_mut()
            .find(|character| character.owner_hash == owner_hash)
        {
            character.levels = level_rows;
        } else {
            extensions.characters.push(CharacterExtension {
                owner_hash,
                levels: level_rows,
                ..CharacterExtension::default()
            });
        }
    }
    extensions.map = map;
    let visited = rows
        .iter()
        .filter(|row| {
            row.base_hash == 0x0f4a_0603
                && row.qualifier_hash != 0
                && row.owner_hash == 0x5b5e_effe
                && row.value_type == "bool"
                && crate::game_stats::base_type_matches(row)
        })
        .collect::<Vec<_>>();
    let visited_qualifiers = visited
        .iter()
        .map(|row| row.qualifier_hash)
        .collect::<std::collections::HashSet<_>>();
    if visited.len() == 52
        && visited_qualifiers.len() == 52
        && visited
            .iter()
            .all(|row| matches!(row.value_exact.as_str(), "true" | "false"))
    {
        let count = visited
            .iter()
            .filter(|row| row.value_exact == "true")
            .count() as u16;
        extensions.named_regions_visited = Some((count, 52));
    }
    extensions
}

fn unique_hash_value_in(roots: &[Value], target: u32) -> Option<&Value> {
    fn collect<'a>(value: &'a Value, target: u32, matches: &mut Vec<&'a Value>) {
        let Some(object) = value.as_object() else {
            if let Some(array) = value.as_array() {
                for child in array {
                    collect(child, target, matches);
                }
            }
            return;
        };
        for (key, child) in object {
            if parse_hash_key(key) == Some(target) {
                matches.push(child);
            }
            collect(child, target, matches);
        }
    }

    let mut matches = Vec::new();
    for root in roots {
        collect(root, target, &mut matches);
    }
    (matches.len() == 1).then(|| matches[0])
}

fn parse_player_extension(section: &Value) -> Option<SaveExtensions> {
    const SETS: &str = "$0xdad204f6";
    const SET_NAME: &str = "$0xacec22be";
    const ATTRIBUTES: &str = "$0x749dbb9e";
    const PROFILE: &str = "$0x177caa16";
    const PROFILE_LEVEL: &str = "$0x5a5b3473";
    let root = section.as_object()?;
    let mut characters = Vec::new();
    for set in root.get(SETS)?.as_array()? {
        let Some(record) = set.as_object() else {
            continue;
        };
        let Some(set_name_hash) = record.get(SET_NAME).and_then(parse_hash_json) else {
            continue;
        };
        let owner_hash = match set_name_hash {
            // JOAAT hashes of PlayerCharacter attribute-set names, distinct from stat owners.
            0x257e_5bac => 0x2535_0e5c, // jason -> charjason
            0x2fe5_af54 => 0xb363_4b85, // lucia -> charlucia
            _ => continue,
        };
        if !matches!(owner_hash, 0x2535_0e5c | 0xb363_4b85) {
            continue;
        }
        let attributes = record
            .get(ATTRIBUTES)
            .and_then(Value::as_object)
            .filter(|object| object.get("$content").and_then(Value::as_str) == Some("int_array"))
            .and_then(|object| object.get("$data"))
            .and_then(Value::as_array)?;
        if attributes.len() != 37 {
            continue;
        }
        let values = attributes
            .iter()
            .map(json_i32)
            .collect::<Option<Vec<_>>>()?;
        let criminal_profile = record
            .get(PROFILE)
            .and_then(Value::as_f64)
            .filter(|value| value.is_finite() && (-100.0..=10.0).contains(value))
            .map(|value| value.to_string());
        let criminal_profile_level = record
            .get(PROFILE_LEVEL)
            .and_then(Value::as_u64)
            .filter(|value| *value <= 3)
            .map(|value| value.to_string());
        let special_meter = values
            .get(24)
            .copied()
            .filter(|value| (0..=100).contains(value))
            .map(|value| value.to_string());
        characters.push(CharacterExtension {
            owner_hash,
            criminal_profile,
            criminal_profile_level,
            special_meter,
            levels: Vec::new(),
        });
    }
    if characters
        .iter()
        .filter(|character| character.owner_hash == 0x2535_0e5c)
        .count()
        != 1
        || characters
            .iter()
            .filter(|character| character.owner_hash == 0xb363_4b85)
            .count()
            != 1
    {
        return None;
    }
    let relationship = parse_relationship(root);
    Some(SaveExtensions {
        characters,
        relationship,
        ..SaveExtensions::default()
    })
}

fn parse_relationship(root: &serde_json::Map<String, Value>) -> Option<RelationshipExtension> {
    let number = |key: &str| {
        root.get(key)?
            .as_u64()
            .and_then(|value| u32::try_from(value).ok())
    };
    let value = number("$0xab1347a3")?;
    let lower_cap = number("$0xe32a3fbf")?;
    let cap = number("$0x41319109")?;
    let level = number("$0x650b110b")?;
    let locked = root.get("$0x5a51aa09")?.as_bool()?;
    let disabled = root.get("$0xa166f47a")?.as_bool()?;
    if lower_cap > value || value > cap || cap > 100 || level > 4 {
        return None;
    }
    Some(RelationshipExtension {
        value,
        lower_cap,
        cap,
        level,
        locked,
        disabled,
    })
}

fn parse_physique_extension(section: &Value) -> Option<Vec<(u32, Vec<(String, String, u8)>)>> {
    let records = section.get("$0x45a134ec")?.as_object()?;
    let owners = [(0x149f_1b42, 0xb363_4b85), (0x6e3c_5198, 0x2535_0e5c)];
    let mut result = Vec::new();
    for (record_hash, owner_hash) in owners {
        let values = records.get(&format!("$0x{record_hash:08x}"))?.as_object()?;
        // The saved strength cap differs by protagonist: Lucia 0..4, Jason 0..3.
        let fields = [
            (
                "strength",
                "$0x2c4379f2",
                if owner_hash == 0xb363_4b85 { 4u8 } else { 3u8 },
            ),
            ("cardio", "$0x381bd0ae", 3u8),
            ("focus", "$0xd3de8c6b", 3u8),
        ];
        let levels = fields
            .iter()
            .map(|(name, key, max)| {
                let value = values.get(*key).and_then(json_i32)?;
                if !(0..=i32::from(*max)).contains(&value) {
                    return None;
                }
                Some(((*name).to_owned(), value.to_string(), *max))
            })
            .collect::<Option<Vec<_>>>()?;
        result.push((owner_hash, levels));
    }
    Some(result)
}

fn parse_map_progress(section: &Value) -> Option<MapProgress> {
    if section.get("$0x3521b964")?.as_u64()? != 9 {
        return None;
    }
    let entries = read_array(section.get("$0x31bfd061")?)?;
    let mut ids = std::collections::HashSet::with_capacity(entries.len());
    let mut named = 0u16;
    let mut cells = 0u16;
    for entry in entries {
        let object = entry.as_object()?;
        if object.len() != 2 {
            return None;
        }
        let id = object
            .get("$0xbf2c8a79")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok())?;
        let kind = object.get("$0x9e96c714")?.as_u64()?;
        if !ids.insert(id) {
            return None;
        }
        match kind {
            1 => cells = cells.checked_add(1)?,
            2 => named = named.checked_add(1)?,
            _ => return None,
        }
    }
    let regions = named.checked_add(cells)?;
    if regions == 0 || regions > 889 || named > 52 || cells > 837 {
        return None;
    }
    Some(MapProgress {
        regions,
        named_regions: named,
        cells,
        total: 889,
    })
}

fn json_i32(value: &Value) -> Option<i32> {
    value
        .as_i64()
        .and_then(|value| i32::try_from(value).ok())
        .or_else(|| value.as_u64().and_then(|value| i32::try_from(value).ok()))
}

fn parse_hash_json(value: &Value) -> Option<u32> {
    value
        .get("$data")
        .unwrap_or(value)
        .as_u64()
        .and_then(|value| u32::try_from(value).ok())
        .or_else(|| {
            value
                .get("$data")
                .unwrap_or(value)
                .as_str()
                .and_then(|text| {
                    u32::from_str_radix(text.strip_prefix("0x").unwrap_or(text), 16).ok()
                })
        })
}

fn parse_stats_root(stats: &Value) -> Result<Vec<StatRow>, String> {
    const TABLE_BASE: &str = "$0x50983a95";
    const TABLE_QUALIFIER: &str = "$0x592f1d24";
    const TABLE_OWNER: &str = "$0xe93457ea";
    const ROW_BASE: &str = "$0x92f37a48";
    const ROW_QUALIFIER: &str = "$0x4d20ff5b";
    const ROW_OWNER: &str = "$0x46be9d78";
    const ROW_VALUE: &str = "$0x450ce2f0";

    let root = stats.as_object().ok_or("Stats section is not an object")?;
    let bases = read_hash_table(root.get(TABLE_BASE).ok_or("base hash table missing")?)?;
    let qualifiers = read_hash_table(
        root.get(TABLE_QUALIFIER)
            .ok_or("qualifier hash table missing")?,
    )?;
    let owners = read_hash_table(root.get(TABLE_OWNER).ok_or("owner hash table missing")?)?;
    let mut rows = Vec::new();
    let mut group_count = 0usize;
    for (key, group) in root {
        let Some(group_id) = parse_hash_key(key) else {
            continue;
        };
        if [0x5098_3a95, 0x592f_1d24, 0xe934_57ea].contains(&group_id) {
            continue;
        }
        let Some(group_obj) = group.as_object() else {
            continue;
        };
        let Some(base_values) = group_obj.get(ROW_BASE).and_then(read_array) else {
            continue;
        };
        let Some(qual_values) = group_obj.get(ROW_QUALIFIER).and_then(read_array) else {
            continue;
        };
        let Some(owner_values) = group_obj.get(ROW_OWNER).and_then(read_array) else {
            continue;
        };
        let Some(raw_values) = group_obj.get(ROW_VALUE).and_then(read_array) else {
            continue;
        };
        if base_values.len() != qual_values.len()
            || base_values.len() != owner_values.len()
            || base_values.len() != raw_values.len()
        {
            return Err(format!("typed group {key} has mismatched parallel arrays"));
        }
        group_count += 1;
        let value_type = group_type(group_id);
        for row_index in 0..raw_values.len() {
            let base_index = array_index(&base_values[row_index], "base")?;
            let qualifier_index = array_index(&qual_values[row_index], "qualifier")?;
            let owner_index = array_index(&owner_values[row_index], "owner")?;
            let base_hash = *bases
                .get(base_index as usize)
                .ok_or_else(|| format!("base index {base_index} out of range"))?;
            let qualifier_hash = *qualifiers
                .get(qualifier_index as usize)
                .ok_or_else(|| format!("qualifier index {qualifier_index} out of range"))?;
            let owner_hash = *owners
                .get(owner_index as usize)
                .ok_or_else(|| format!("owner index {owner_index} out of range"))?;
            let (value_exact, value_f32_bits) =
                parse_typed_value(value_type, &raw_values[row_index])?;
            rows.push(StatRow {
                group_id,
                value_type,
                row_index,
                base_index,
                qualifier_index,
                owner_index,
                base_hash,
                qualifier_hash,
                owner_hash,
                value_exact,
                value_f32_bits,
            });
        }
    }
    if group_count == 0 {
        return Err("Stats section has no parallel typed groups".into());
    }
    Ok(rows)
}

fn read_hash_table(value: &Value) -> Result<Vec<u32>, String> {
    let values = read_array(value).ok_or("hash table is not an array")?;
    values.iter().map(parse_hash_value).collect()
}

fn read_array(value: &Value) -> Option<&Vec<Value>> {
    match value {
        Value::Array(values) => Some(values),
        Value::Object(object) => object.get("$data").and_then(Value::as_array),
        _ => None,
    }
}

fn parse_hash_value(value: &Value) -> Result<u32, String> {
    if let Some(number) = value.as_u64() {
        return u32::try_from(number).map_err(|_| "hash value exceeds u32".into());
    }
    if let Some(text) = value.as_str() {
        let text = text
            .strip_prefix("$0x")
            .or_else(|| text.strip_prefix("0x"))
            .unwrap_or(text);
        return u32::from_str_radix(text, 16).map_err(|_| "invalid hash value".into());
    }
    Err("invalid hash-table value".into())
}

fn array_index(value: &Value, label: &str) -> Result<u32, String> {
    let Some(number) = value.as_u64() else {
        return Err(format!("{label} index is not unsigned integer"));
    };
    u32::try_from(number).map_err(|_| format!("{label} index exceeds u32"))
}

fn parse_hash_key(value: &str) -> Option<u32> {
    let hex = value.strip_prefix("$0x")?;
    u32::from_str_radix(hex, 16).ok()
}

fn group_type(group_id: u32) -> &'static str {
    match group_id {
        0x085e_e24c => "int32",
        0x0d49_085d => "float",
        0x7709_6582 | 0x21b2_7639 => "bool",
        0x456a_e73c => "u8",
        0xa17a_2c2b => "int16",
        0x40ee_3695 => "u32",
        0x9723_2209 | 0x35e4_daa8 => "int64",
        _ => "unknown",
    }
}

fn parse_typed_value(value_type: &str, value: &Value) -> Result<(String, Option<u32>), String> {
    match value_type {
        "bool" => value
            .as_bool()
            .map(|value| (value.to_string(), None))
            .ok_or_else(|| "boolean group contains non-boolean value".into()),
        "float" => {
            let number = value.as_f64().ok_or("float group contains non-number")?;
            if !number.is_finite() || number.abs() > f32::MAX as f64 {
                return Err("float value is outside finite f32 range".into());
            }
            let as_f32 = number as f32;
            if !as_f32.is_finite() {
                return Err("float value is outside finite f32 range".into());
            }
            Ok((
                value.as_number().unwrap().to_string(),
                Some(as_f32.to_bits()),
            ))
        }
        "int16" => signed_value(value, i16::MIN as i64, i16::MAX as i64),
        "int32" => signed_value(value, i32::MIN as i64, i32::MAX as i64),
        "int64" => signed_value(value, i64::MIN, i64::MAX),
        "u8" => unsigned_value(value, u8::MAX as u64),
        "u32" => unsigned_value(value, u32::MAX as u64),
        _ => Ok((value.to_string(), None)),
    }
}

fn signed_value(value: &Value, min: i64, max: i64) -> Result<(String, Option<u32>), String> {
    let number = value
        .as_i64()
        .ok_or("signed integer group contains non-integer")?;
    if !(min..=max).contains(&number) {
        return Err(format!("signed integer {number} is out of range"));
    }
    Ok((number.to_string(), None))
}

fn unsigned_value(value: &Value, max: u64) -> Result<(String, Option<u32>), String> {
    let number = value
        .as_u64()
        .ok_or("unsigned integer group contains non-integer")?;
    if number > max {
        return Err(format!("unsigned integer {number} is out of range"));
    }
    Ok((number.to_string(), None))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn profile_fields_are_independent_and_accept_the_engine_range() {
        for (score, condition, valid_score, valid_condition) in [
            (-100.0, 3, true, true),
            (10.0, 0, true, true),
            (10.01, 3, false, true),
            (-100.01, 0, false, true),
            (-31.225, 4, true, false),
        ] {
            let section = json!({"$0xdad204f6":[
                {"$0xacec22be":{"$data":"0x257e5bac"},"$0x749dbb9e":{"$content":"int_array","$data":vec![0;37]},"$0x177caa16":score,"$0x5a5b3473":condition},
                {"$0xacec22be":{"$data":"0x2fe5af54"},"$0x749dbb9e":{"$content":"int_array","$data":vec![0;37]}}
            ]});
            let parsed = parse_player_extension(&section).unwrap();
            let jason = &parsed.characters[0];
            assert_eq!(jason.criminal_profile.is_some(), valid_score);
            assert_eq!(jason.criminal_profile_level.is_some(), valid_condition);
            let lucia = &parsed.characters[1];
            assert_eq!(
                (
                    lucia.criminal_profile.as_ref(),
                    lucia.criminal_profile_level.as_ref()
                ),
                (None, None)
            );
        }
    }

    #[test]
    fn player_extension_reads_characters_and_story_relationship_without_editing() {
        let mut lucia = vec![50; 37];
        lucia[24] = 67;
        lucia[9] = 44;
        let mut jason = vec![50; 37];
        jason[24] = 32;
        jason[35] = 81;
        let section = json!({
            "$0xdad204f6": [
                { "$0xacec22be": {"$data":"0x2fe5af54"}, "$0x749dbb9e": {"$content":"int_array", "$data":lucia}, "$0x177caa16":-25.0, "$0x5a5b3473":0 },
                { "$0xacec22be": {"$data":"0x257e5bac"}, "$0x749dbb9e": {"$content":"int_array", "$data":jason}, "$0x177caa16":-60.0, "$0x5a5b3473":2 }
            ],
            "$0xab1347a3":52,
            "$0xe32a3fbf":22,
            "$0x41319109":69,
            "$0x650b110b":1,
            "$0x5a51aa09":false,
            "$0xa166f47a":false
        });
        let parsed = parse_player_extension(&section).unwrap();
        assert_eq!(parsed.characters.len(), 2);
        let lucia = parsed
            .characters
            .iter()
            .find(|character| character.owner_hash == 0xb363_4b85)
            .unwrap();
        assert_eq!(lucia.criminal_profile.as_deref(), Some("-25"));
        assert_eq!(lucia.criminal_profile_level.as_deref(), Some("0"));
        assert_eq!(lucia.special_meter.as_deref(), Some("67"));
        assert_eq!(parsed.relationship.unwrap().cap, 69);
        let physique = parse_physique_extension(&json!({"$0x45a134ec": {
            "$0x149f1b42": {"$0x2c4379f2":4,"$0x381bd0ae":2,"$0xd3de8c6b":3},
            "$0x6e3c5198": {"$0x2c4379f2":3,"$0x381bd0ae":1,"$0xd3de8c6b":2}
        }}))
        .unwrap();
        assert_eq!(physique[0].1[0].2, 4);
        assert_eq!(physique[1].1[0].2, 3);
    }

    #[test]
    fn physique_and_map_extensions_reject_ambiguous_or_malformed_data() {
        let physique = json!({
            "$0x45a134ec": {
                "$0x149f1b42": {"$0x2c4379f2":4,"$0x381bd0ae":2,"$0xd3de8c6b":3},
                "$0x6e3c5198": {"$0x2c4379f2":3,"$0x381bd0ae":1,"$0xd3de8c6b":2}
            }
        });
        let levels = parse_physique_extension(&physique).unwrap();
        assert_eq!(levels.len(), 2);
        assert_eq!(levels[0].1[0], ("strength".into(), "4".into(), 4));
        let bad_level = json!({"$0x45a134ec":{"$0x149f1b42":{"$0x2c4379f2":9}}});
        assert!(parse_physique_extension(&bad_level).is_none());

        let map = json!({
            "$0x3521b964":9,
            "$0x31bfd061":[
                {"$0xbf2c8a79":1,"$0x9e96c714":2},
                {"$0xbf2c8a79":2,"$0x9e96c714":1}
            ]
        });
        assert_eq!(
            parse_map_progress(&map).unwrap(),
            MapProgress {
                regions: 2,
                named_regions: 1,
                cells: 1,
                total: 889
            }
        );
        let duplicate = json!({
            "$0x3521b964":9,
            "$0x31bfd061":[
                {"$0xbf2c8a79":1,"$0x9e96c714":2},
                {"$0xbf2c8a79":1,"$0x9e96c714":1}
            ]
        });
        assert!(parse_map_progress(&duplicate).is_none());
    }

    #[test]
    fn named_region_aggregate_requires_52_distinct_boolean_rows() {
        let rows = (0..52)
            .map(|index| StatRow {
                group_id: 0,
                value_type: "bool",
                row_index: index,
                base_index: 0,
                qualifier_index: index as u32,
                owner_index: 0,
                base_hash: 0x0f4a_0603,
                qualifier_hash: index as u32 + 1,
                owner_hash: 0x5b5e_effe,
                value_exact: (index % 2 == 0).to_string(),
                value_f32_bits: None,
            })
            .collect::<Vec<_>>();
        let parsed = parse_save_extensions(&[], &[], &rows);
        assert_eq!(parsed.named_regions_visited, Some((26, 52)));

        let mut duplicate = rows;
        duplicate[51].qualifier_hash = duplicate[0].qualifier_hash;
        assert_eq!(
            parse_save_extensions(&[], &[], &duplicate).named_regions_visited,
            None
        );
    }

    fn synthetic_stats() -> Value {
        json!({
            "$0x50983a95": [0xd3526971u64, 0xfcf37417u64],
            "$0x592f1d24": [0u64],
            "$0xe93457ea": [0x5b5eeffeu64, 0x25350e5cu64, 0xb3634b85u64],
            "$0x085ee24c": {
                "$0x92f37a48": [0u64], "$0x4d20ff5b": [0u64], "$0x46be9d78": [0u64], "$0x450ce2f0": [109]
            },
            "$0x97232209": {
                "$0x92f37a48": [1u64, 1u64], "$0x4d20ff5b": [0u64, 0u64], "$0x46be9d78": [1u64, 2u64],
                "$0x450ce2f0": [9007199254740993i64, 9007199254740995i64]
            },
            "$0x0d49085d": {
                "$0x92f37a48": [0u64], "$0x4d20ff5b": [0u64], "$0x46be9d78": [0u64], "$0x450ce2f0": [41.807]
            }
        })
    }

    #[test]
    fn parses_all_three_owners_and_preserves_int64_precision() {
        let rows = parse_stats_root(&synthetic_stats()).unwrap();
        assert_eq!(rows.len(), 4);
        let integer = rows.iter().find(|row| row.group_id == 0x085e_e24c).unwrap();
        assert_eq!(integer.value_type, "int32");
        assert_eq!(integer.value_exact, "109");
        let int64 = rows
            .iter()
            .filter(|row| row.group_id == 0x9723_2209)
            .collect::<Vec<_>>();
        assert_eq!(int64[0].owner_hash, 0x2535_0e5c);
        assert_eq!(int64[0].value_exact, "9007199254740993");
        assert_eq!(int64[1].owner_hash, 0xb363_4b85);
        assert_eq!(int64[1].value_exact, "9007199254740995");
        let float = rows.iter().find(|row| row.value_type == "float").unwrap();
        assert!(float.value_f32_bits.is_some());
    }

    #[test]
    fn rejects_misaligned_parallel_arrays_and_integer_overflow() {
        let mut stats = synthetic_stats();
        stats["$0x085ee24c"]["$0x450ce2f0"] = json!([1, 2]);
        assert!(parse_stats_root(&stats).unwrap_err().contains("mismatched"));
        assert!(parse_typed_value("int64", &json!(18446744073709551615u64)).is_err());
        assert!(parse_typed_value("u8", &json!(256)).is_err());
    }

    #[test]
    fn key_fingerprint_matches_the_pinned_research_fingerprint() {
        assert_eq!(
            key_fingerprint(&embedded_keys().unwrap()),
            "b988fa760a79070220eefecbf274a5fc549f49d4d983a1d54cb6ac878ec09ebb"
        );
    }

    #[test]
    fn loader_path_normalization_and_percent_expansion_are_bounded() {
        let data = PathBuf::from("C:/portable/Larp/data");
        assert!(normalize_save_root(data).ends_with("7952987A/saves"));
        let saves = PathBuf::from("C:/portable/Larp/data/7952987A/saves");
        assert_eq!(
            normalize_save_root(saves),
            PathBuf::from("C:/portable/Larp/data/7952987A/saves")
        );
        assert_eq!(
            path_key(Path::new("C:/portable/Larp/data/")),
            path_key(Path::new("c:\\portable\\larp\\data"))
        );
    }

    #[test]
    fn active_loader_root_wins_and_duplicate_logical_slots_are_removed() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let temp = std::env::temp_dir().join(format!("save-reader-roots-{unique}"));
        let active = temp.join("active");
        let fallback = temp.join("fallback");
        for (root, slot, version) in [
            (&active, "SARC0000", "v2"),
            (&fallback, "SARC0000", "v8"),
            (&fallback, "SARC0001", "v1"),
        ] {
            fs::create_dir_all(root.join("user-a/title-a").join(slot).join(version)).unwrap();
        }
        let candidates = discover_slots(&[
            (active.clone(), "active-loader".into()),
            (fallback.clone(), "fallback-loader".into()),
        ]);
        assert_eq!(candidates.len(), 2);
        let preferred = candidates
            .iter()
            .find(|candidate| candidate.slot_key.ends_with("/sarc0000"))
            .unwrap();
        assert_eq!(preferred.source, "active-loader");
        assert_eq!(preferred.version_dir, "v2");
        assert!(candidates
            .iter()
            .any(|candidate| candidate.slot_key.ends_with("/sarc0001")));
        fs::remove_dir_all(temp).unwrap();
    }

    #[cfg(feature = "diagnostics")]
    #[test]
    #[ignore = "requires local saves and the reference export in environment variables"]
    fn local_asav_matches_save_garage_reference_export() {
        let save_root = PathBuf::from(std::env::var("ACH_ASAV_TEST_SAVE_ROOT").unwrap());
        let reference_path = PathBuf::from(std::env::var("ACH_ASAV_REFERENCE_TSV").unwrap());
        let mut reference = HashMap::new();
        let mut lines = BufReader::new(File::open(reference_path).unwrap()).lines();
        let header = lines.next().unwrap().unwrap();
        let columns = header
            .split('\t')
            .enumerate()
            .map(|(index, name)| (name.to_owned(), index))
            .collect::<HashMap<_, _>>();
        for line in lines.flatten() {
            let cells = line.split('\t').map(str::to_owned).collect::<Vec<_>>();
            let key = (
                cells[*columns.get("slot").unwrap()].clone(),
                cells[*columns.get("group_key").unwrap()].clone(),
                cells[*columns.get("row_index").unwrap()]
                    .parse::<usize>()
                    .unwrap(),
            );
            reference.insert(key, cells);
        }
        let candidates = discover_slots(&[(save_root, "test:manual-root".into())]);
        assert!(!candidates.is_empty(), "no saves found under test root");
        let temp = std::env::temp_dir().join(format!(
            "gta-save-reader-integration-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&temp).unwrap();
        let mut cache = HashMap::new();
        let mut rows_compared = 0usize;
        let mut read_us = 0u64;
        let mut parse_us = 0u64;
        let mut write_us = 0u64;
        let mut cache_us = 0u64;
        let mut bytes_read = 0u64;
        let mut slots = 0usize;
        let mut reference_value_drifts = Vec::new();
        for candidate in &candidates {
            let (first, bytes) =
                process_candidate(candidate, &temp, embedded_keys().unwrap(), &mut cache, true);
            assert_eq!(
                first.status,
                "ok",
                "{}: {}",
                candidate.path.display(),
                first.error
            );
            assert_eq!(first.cache_status, "miss");
            let file = first.stats_file.as_ref().unwrap();
            let mut rows = BufReader::new(File::open(file).unwrap()).lines();
            let _metadata_line = rows.next().unwrap().unwrap();
            let stats_header = rows.next().unwrap().unwrap();
            let stats_columns = stats_header
                .split('\t')
                .enumerate()
                .map(|(index, name)| (name.to_owned(), index))
                .collect::<HashMap<_, _>>();
            for line in rows.flatten() {
                let cells = line.split('\t').collect::<Vec<_>>();
                let key = (
                    cells[*stats_columns.get("slot").unwrap()].to_owned(),
                    cells[*stats_columns.get("group_id").unwrap()].replace("0x", "$0x"),
                    cells[*stats_columns.get("row_index").unwrap()]
                        .parse::<usize>()
                        .unwrap(),
                );
                let Some(expected) = reference.get(&key) else {
                    // This local save can contain slots created after the checked-in reference
                    // export. Keep the comparison exhaustive for every referenced row without
                    // requiring a historical oracle for new slots.
                    continue;
                };
                assert_eq!(
                    cells[*stats_columns.get("value_type").unwrap()],
                    expected[*columns.get("value_type").unwrap()]
                );
                for (actual_name, reference_name) in [
                    ("base_hash", "base_hash"),
                    ("qualifier_hash", "qualifier_hash"),
                    ("owner_hash", "owner_hash"),
                ] {
                    assert_eq!(
                        cells[*stats_columns.get(actual_name).unwrap()],
                        expected[*columns.get(reference_name).unwrap()]
                    );
                }
                let actual_value = cells[*stats_columns.get("value_exact").unwrap()];
                let expected_value = expected[*columns.get("value").unwrap()].as_str();
                if cells[*stats_columns.get("value_type").unwrap()] == "float" {
                    let actual = actual_value.parse::<f64>().unwrap();
                    let expected = expected_value.parse::<f64>().unwrap();
                    if (actual - expected).abs() > 0.000001 {
                        reference_value_drifts.push(format!(
                            "slot={} group={} row={} float={} expected={}",
                            key.0, key.1, key.2, actual_value, expected_value
                        ));
                    }
                } else if cells[*stats_columns.get("value_type").unwrap()] == "bool" {
                    if actual_value.to_ascii_lowercase() != expected_value.to_ascii_lowercase() {
                        reference_value_drifts.push(format!(
                            "slot={} group={} row={} bool={} expected={}",
                            key.0, key.1, key.2, actual_value, expected_value
                        ));
                    }
                } else if actual_value != expected_value {
                    reference_value_drifts.push(format!(
                        "slot={} group={} row={} type={} base={} qualifier={} owner={} actual={} reference={}",
                        key.0,
                        key.1,
                        key.2,
                        cells[*stats_columns.get("value_type").unwrap()],
                        cells[*stats_columns.get("base_hash").unwrap()],
                        cells[*stats_columns.get("qualifier_hash").unwrap()],
                        cells[*stats_columns.get("owner_hash").unwrap()],
                        actual_value,
                        expected_value,
                    ));
                }
                rows_compared += 1;
            }
            let (second, cached_bytes) =
                process_candidate(candidate, &temp, embedded_keys().unwrap(), &mut cache, true);
            assert_eq!(second.cache_status, "hit");
            assert_eq!(second.status, "ok");
            read_us = read_us.saturating_add(first.read_us);
            parse_us = parse_us.saturating_add(first.parse_us);
            write_us = write_us.saturating_add(first.write_us);
            cache_us = cache_us.saturating_add(second.read_us);
            bytes_read = bytes_read
                .saturating_add(bytes)
                .saturating_add(cached_bytes);
            slots += 1;
        }
        assert_eq!(rows_compared, reference.len());
        let decoded_payload_bytes = cache
            .values()
            .map(|entry| {
                std::mem::size_of::<StatRow>() * entry.data.rows.capacity()
                    + entry
                        .data
                        .rows
                        .iter()
                        .map(|row| row.value_exact.capacity())
                        .sum::<usize>()
                    + entry.data.header.slot.capacity()
                    + entry.data.header.title.capacity()
            })
            .sum::<usize>();

        // Exercise the production path against a private temporary copy: no TSV directory is
        // created, unchanged data hits cache, a partial write marks stale while keeping rows,
        // and a later complete replacement publishes a new generation.
        let source = &candidates[0];
        let auto_dir = temp.join("automatic-cache-test");
        fs::create_dir_all(&auto_dir).unwrap();
        let auto_path = auto_dir.join("0");
        fs::copy(&source.path, &auto_path).unwrap();
        let mut auto_candidate = source.clone();
        auto_candidate.path = auto_path.clone();
        auto_candidate.fallback_versions.clear();
        let no_export_dir = temp.join("no-production-tsv");
        let mut auto_cache = HashMap::new();
        let (initial, _) = process_candidate(
            &auto_candidate,
            &no_export_dir,
            embedded_keys().unwrap(),
            &mut auto_cache,
            false,
        );
        assert_eq!(initial.status, "ok");
        assert_eq!(initial.row_count, 23_760);
        assert!(!no_export_dir.exists());
        let initial_generation = auto_cache[&auto_candidate.slot_key].generation;
        let initial_decoded = auto_cache[&auto_candidate.slot_key].data.clone();
        poll_candidates(&mut auto_cache, std::slice::from_ref(&auto_candidate));
        assert_eq!(
            auto_cache[&auto_candidate.slot_key].generation,
            initial_generation
        );
        assert!(Arc::ptr_eq(
            &initial_decoded,
            &auto_cache[&auto_candidate.slot_key].data
        ));
        let repeated_decoded =
            decode_save(&fs::read(&auto_path).unwrap(), &embedded_keys().unwrap())
                .expect("complete temporary save must decode repeatedly");
        assert_eq!(initial_decoded.header, repeated_decoded.header);
        assert_eq!(initial_decoded.rows, repeated_decoded.rows);
        assert_eq!(initial_decoded.group_count, repeated_decoded.group_count);

        let (cached, _) = process_candidate(
            &auto_candidate,
            &no_export_dir,
            embedded_keys().unwrap(),
            &mut auto_cache,
            false,
        );
        assert_eq!(cached.cache_status, "hit");
        assert_eq!(
            auto_cache[&auto_candidate.slot_key].generation,
            initial_generation
        );

        fs::write(&auto_path, [0u8; 20]).unwrap();
        let (partial, _) = process_candidate(
            &auto_candidate,
            &no_export_dir,
            embedded_keys().unwrap(),
            &mut auto_cache,
            false,
        );
        assert_eq!(partial.cache_status, "stale");
        assert_eq!(partial.row_count, 23_760);
        assert!(!no_export_dir.exists());

        fs::copy(&source.path, &auto_path).unwrap();
        let (recovered, _) = process_candidate(
            &auto_candidate,
            &no_export_dir,
            embedded_keys().unwrap(),
            &mut auto_cache,
            false,
        );
        assert_eq!(recovered.status, "ok");
        assert!(auto_cache[&auto_candidate.slot_key].generation > initial_generation);
        assert!(!no_export_dir.exists());

        let recovered_generation = auto_cache[&auto_candidate.slot_key].generation;
        mark_undiscovered_stale(&mut auto_cache, |_| false);
        assert!(auto_cache[&auto_candidate.slot_key].stale);
        assert!(auto_cache[&auto_candidate.slot_key].probe_marker.is_none());
        let missing_snapshot = snapshots()
            .into_iter()
            .find(|snapshot| snapshot.slot_key == auto_candidate.slot_key)
            .unwrap();
        assert!(missing_snapshot.stale);
        assert_eq!(missing_snapshot.generation, recovered_generation);
        assert_eq!(missing_snapshot.data.rows.len(), 23_760);

        let (rediscovered, _) = process_candidate(
            &auto_candidate,
            &no_export_dir,
            embedded_keys().unwrap(),
            &mut auto_cache,
            false,
        );
        assert_eq!(rediscovered.status, "ok");
        assert!(!auto_cache[&auto_candidate.slot_key].stale);
        assert!(auto_cache[&auto_candidate.slot_key].generation > recovered_generation);
        assert!(!no_export_dir.exists());

        eprintln!(
            "save-reader-reference slots={slots} rows={rows_compared} decoded_payload_bytes={decoded_payload_bytes} historical_value_drifts={} first_drift={:?} disk_bytes_read={bytes_read} first_read_us={read_us} parse_us={parse_us} export_write_us={write_us} cache_probe_us={cache_us}",
            reference_value_drifts.len(),
            reference_value_drifts.first(),
        );
        fs::remove_dir_all(temp).unwrap();
    }
}
