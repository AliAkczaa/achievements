//! Achievement progress: what the game reported, kept per id, and the files it lives in.
//!
//! The game reports progress itself, in the body of each `progressUpdate` request it sends to
//! the achievements service: `{"action":"progressUpdate",...,"achievements":[{"id":"7","percentComplete":100}]}`.
//! Progress only goes up; an achievement is unlocked the first time it reaches 100 %.
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::time::{Duration, Instant};

/// The highest id kept; a title has tens of achievements.
pub const MAX_ID: u32 = 4096;

/// Nearest whole-percent display for aggregate completion counts.
pub fn rounded_percent(part: usize, total: usize) -> u8 {
    if total == 0 {
        0
    } else {
        ((part as u128 * 100 + total as u128 / 2) / total as u128).min(100) as u8
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Entry {
    pub pct: u8,
    /// Unix seconds when the first 100% report was observed, or 0 when unknown/not unlocked.
    /// This is not proof of the exact time the game condition was completed.
    pub unlocked_at: u64,
}

impl Entry {
    pub fn unlocked(&self) -> bool {
        self.pct >= 100
    }
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Progress {
    pub items: BTreeMap<u32, Entry>,
}

/// The result shared by runtime handling and the offline simulator. A report can be a new unlock
/// without producing a toast (for example, while old progress is being recovered on first run).
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ReportEffect {
    pub changed: bool,
    pub newly_unlocked: bool,
    pub notify: bool,
}

/// A short, event-driven window for the game's initial progress replay. The first report starts
/// the window, and each following report extends it; unlike a startup timeout, an idle game does
/// not consume the window before save data is actually reported.
pub const INITIAL_IMPORT_IDLE: Duration = Duration::from_secs(8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadyReport {
    pub id: u32,
    pub pct: u32,
    pub detected_at: u64,
    pub initial_import: bool,
}

#[derive(Clone, Copy, Debug)]
struct PendingReport {
    id: u32,
    pct: u32,
    detected_at: u64,
}

#[derive(Debug)]
pub struct InitialImport {
    pending: bool,
    last_report: Option<Instant>,
    reports: Vec<PendingReport>,
}

impl InitialImport {
    pub fn new(pending: bool) -> Self {
        Self {
            pending,
            last_report: None,
            reports: Vec::new(),
        }
    }

    pub fn pending(&self) -> bool {
        self.pending
    }

    fn finish_if_idle(&mut self, now: Instant) -> Option<Vec<ReadyReport>> {
        if self.pending
            && self
                .last_report
                .is_some_and(|last| now.saturating_duration_since(last) >= INITIAL_IMPORT_IDLE)
        {
            self.pending = false;
            let is_recovery = self.reports.len() > 1;
            return Some(
                self.reports
                    .drain(..)
                    .map(|report| ReadyReport {
                        id: report.id,
                        pct: report.pct,
                        detected_at: report.detected_at,
                        initial_import: is_recovery,
                    })
                    .collect(),
            );
        }
        None
    }

    /// Buffers the startup replay for a short idle window. A cluster with multiple IDs is treated
    /// as the initial game-state replay. An isolated report is released as a real unlock, so a
    /// new-game award is delayed briefly but not silently swallowed.
    pub fn observe(
        &mut self,
        id: u32,
        pct: u32,
        detected_at: u64,
        now: Instant,
    ) -> Vec<ReadyReport> {
        let mut ready = self.finish_if_idle(now).unwrap_or_default();
        if self.pending {
            self.last_report = Some(now);
            if let Some(existing) = self.reports.iter_mut().find(|r| r.id == id) {
                if pct > existing.pct {
                    existing.pct = pct;
                    if pct >= 100 {
                        existing.detected_at = detected_at;
                    }
                }
            } else {
                self.reports.push(PendingReport {
                    id,
                    pct,
                    detected_at,
                });
            }
        } else {
            ready.push(ReadyReport {
                id,
                pct,
                detected_at,
                initial_import: false,
            });
        }
        ready
    }

    pub fn flush_if_idle(&mut self, now: Instant) -> Option<Vec<ReadyReport>> {
        self.finish_if_idle(now)
    }
}

/// Applies a game report and decides whether it should enqueue a notification.
/// `notify_allowed` is false during quiet import/recovery; `now == 0` keeps its date unknown.
pub fn record_report(
    progress: &mut Progress,
    id: u32,
    pct: u32,
    now: u64,
    notify_allowed: bool,
) -> ReportEffect {
    let before = progress.get(id);
    let newly_unlocked = progress.apply(id, pct, now);
    ReportEffect {
        changed: progress.get(id) != before,
        newly_unlocked,
        notify: newly_unlocked && notify_allowed,
    }
}

impl Progress {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, id: u32) -> Entry {
        self.items.get(&id).copied().unwrap_or_default()
    }

    /// Merge monotonic progress from another process while retaining an already known unlock date.
    pub fn merge_from(&mut self, other: &Progress) {
        for (&id, incoming) in &other.items {
            let current = self.items.entry(id).or_default();
            if incoming.pct > current.pct {
                current.pct = incoming.pct;
            }
            if current.unlocked_at == 0 && incoming.unlocked_at != 0 {
                current.unlocked_at = incoming.unlocked_at;
            }
        }
    }

    /// Applies one report; true when it reaches 100% for the first time. A zero timestamp
    /// intentionally means that no report detection time is known.
    pub fn apply(&mut self, id: u32, pct: u32, now: u64) -> bool {
        if id == 0 || id > MAX_ID {
            return false;
        }
        let pct = pct.min(100) as u8;
        let e = self.items.entry(id).or_default();
        let was_unlocked = e.unlocked();
        if pct > e.pct {
            e.pct = pct;
        }
        if !was_unlocked && e.unlocked() {
            if now > 0 {
                e.unlocked_at = now;
            }
            return true;
        }
        false
    }

    /// Unlocked count among `ids` (or among all kept ids when `ids` is empty).
    pub fn unlocked_among(&self, ids: &[u32]) -> usize {
        if ids.is_empty() {
            self.items.values().filter(|e| e.unlocked()).count()
        } else {
            ids.iter().filter(|id| self.get(**id).unlocked()).count()
        }
    }

    /// `id percent unlocked_unix`, one line per achievement with any progress.
    pub fn to_text(&self) -> String {
        let mut s = String::from(
            "# achievements-progress-v3\n# id percent unlocked_unix (0 means unknown)\n",
        );
        for (id, e) in &self.items {
            if e.pct > 0 || e.unlocked() {
                s += &format!("{id} {} {}\n", e.pct, e.unlocked_at);
            }
        }
        s
    }

    /// Reads current and legacy formats. Legacy timestamps are discarded because older versions
    /// also stamped achievements recovered from an existing save with the installation time.
    pub fn from_text(t: &str) -> Self {
        let mut p = Progress::new();
        let v3 = t
            .lines()
            .any(|line| line.trim() == "# achievements-progress-v3");
        for line in t
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let (id, pct, at): (u64, u64, u64) = match fields.as_slice() {
                [id, pct, at] => {
                    let (Ok(id), Ok(pct), Ok(at)) = (id.parse(), pct.parse(), at.parse()) else {
                        continue;
                    };
                    (id, pct, at)
                }
                [id, pct] => {
                    let (Ok(id), Ok(pct)) = (id.parse(), pct.parse()) else {
                        continue;
                    };
                    (id, pct, 0)
                }
                _ => continue,
            };
            if id == 0 || id > MAX_ID as u64 {
                continue;
            }
            let pct = pct.min(100) as u8;
            let at = if v3 && pct == 100 { at } else { 0 };
            let entry = p.items.entry(id as u32).or_default();
            if pct > entry.pct {
                *entry = Entry {
                    pct,
                    unlocked_at: at,
                };
            } else if pct == entry.pct && at > 0 && entry.unlocked_at == 0 {
                entry.unlocked_at = at;
            }
        }
        p
    }

    /// Strict storage reader: unlike `from_text`, reject malformed or duplicate rows so runtime
    /// code never mistakes a damaged save for an empty one and overwrites it.
    pub fn try_from_text(t: &str) -> Result<Self, &'static str> {
        if t.len() > 1024 * 1024 {
            return Err("progress file exceeds 1 MiB");
        }
        let v3 = t
            .lines()
            .any(|line| line.trim() == "# achievements-progress-v3");
        let mut p = Progress::new();
        let mut rows = 0usize;
        for line in t
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let fields: Vec<&str> = line.split_whitespace().collect();
            let (id, pct, at) = match fields.as_slice() {
                [id, pct, at] => (
                    id.parse::<u64>().map_err(|_| "invalid achievement id")?,
                    pct.parse::<u64>().map_err(|_| "invalid percentage")?,
                    at.parse::<u64>().map_err(|_| "invalid timestamp")?,
                ),
                [id, pct] if !v3 => (
                    id.parse::<u64>().map_err(|_| "invalid achievement id")?,
                    pct.parse::<u64>().map_err(|_| "invalid percentage")?,
                    0,
                ),
                _ => return Err("invalid progress row"),
            };
            if id == 0 || id > MAX_ID as u64 || pct > 100 {
                return Err("progress row out of range");
            }
            if p.items.contains_key(&(id as u32)) {
                return Err("duplicate achievement id");
            }
            let timestamp = if v3 && pct == 100 { at } else { 0 };
            p.items.insert(
                id as u32,
                Entry {
                    pct: pct as u8,
                    unlocked_at: timestamp,
                },
            );
            rows += 1;
        }
        if rows == 0 && !v3 {
            return Err("missing progress format header");
        }
        Ok(p)
    }
}

/// The (id, percent) pairs of a `progressUpdate` body; empty for any other body.
pub fn parse_update(body: &[u8]) -> Vec<(u32, u32)> {
    let Ok(value) = serde_json::from_slice::<Value>(body.strip_suffix(b"\0").unwrap_or(body))
    else {
        return Vec::new();
    };
    if value.get("action").and_then(Value::as_str) != Some("progressUpdate") {
        return Vec::new();
    }
    let mut out = Vec::new();
    let Some(items) = value.get("achievements").and_then(Value::as_array) else {
        return out;
    };
    for item in items {
        let Some(id) = item.get("id").and_then(json_u32) else {
            continue;
        };
        let Some(pct) = item.get("percentComplete").and_then(json_u32) else {
            continue;
        };
        if (1..=MAX_ID).contains(&id) {
            out.push((id, pct.min(100)));
        }
    }
    out
}

fn json_u32(value: &Value) -> Option<u32> {
    match value {
        Value::String(s) => s.parse().ok(),
        Value::Number(n) => n.as_u64()?.try_into().ok(),
        _ => None,
    }
}

/// Writes beside, then renames over, so a crash never leaves half a file.
pub fn save(path: &Path, p: &Progress) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if path.exists() {
        let current = std::fs::read_to_string(path)?;
        Progress::try_from_text(&current)
            .map_err(|why| std::io::Error::new(std::io::ErrorKind::InvalidData, why))?;
        let backup = path.with_extension("txt.bak");
        let backup_tmp = path.with_extension("txt.bak.tmp");
        std::fs::copy(path, &backup_tmp)?;
        std::fs::rename(backup_tmp, backup)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, p.to_text())?;
    std::fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_body_the_game_sends() {
        let b = br#"{"action":"progressUpdate","serviceConfigId":"x","titleId":1,"userId":"2","achievements":[{"id":"34","percentComplete":74}]}"#;
        assert_eq!(parse_update(b), vec![(34, 74)]);
        let two = br#"{"action":"progressUpdate","achievements":[{"id":"1","percentComplete":100},{"percentComplete": 3, "id": 50}]}"#;
        assert_eq!(parse_update(two), vec![(1, 100), (50, 3)]);
        assert_eq!(parse_update(b"{\"action\":\"progressUpdate\",\"achievements\":[{\"id\":\"2\",\"percentComplete\":250}]}\0"), vec![(2, 100)]);
    }

    #[test]
    fn ignores_other_bodies() {
        assert!(parse_update(br#"{"id":"1","percentComplete":100}"#).is_empty());
        assert!(parse_update(
            br#"{"action":"other","achievements":[{"id":"1","percentComplete":100}]}"#
        )
        .is_empty());
        assert!(parse_update(&[0xff, 0xfe, 0x00]).is_empty());
        assert!(parse_update(br#"{"action":"progressUpdate","achievements":[{"id":"0","percentComplete":100},{"id":"x"}]}"#).is_empty());
    }

    #[test]
    fn parses_only_direct_fields_from_each_json_record() {
        let body = br#"{"action":"progressUpdate","achievements":[{"id":"7","details":{"percentComplete":100}},{"id":8,"percentComplete":"23"},{"id":9,"percentComplete":101}]}"#;
        assert_eq!(parse_update(body), vec![(8, 23), (9, 100)]);
    }

    #[test]
    fn unlocks_once_and_keeps_the_highest() {
        let mut p = Progress::new();
        assert!(!p.apply(34, 73, 5));
        assert!(!p.apply(34, 10, 6));
        assert_eq!(p.get(34).pct, 73);
        assert!(p.apply(50, 100, 7));
        assert!(!p.apply(50, 100, 8));
        assert_eq!(p.get(50).unlocked_at, 7);
        assert!(!p.apply(0, 100, 8));
        assert_eq!(p.unlocked_among(&[]), 1);
        assert_eq!(p.unlocked_among(&[34, 50, 51]), 1);
    }

    #[test]
    fn file_round_trip_and_v1_files() {
        let mut p = Progress::new();
        p.apply(3, 40, 1);
        p.apply(9, 100, 1_765_000_000);
        assert_eq!(Progress::from_text(&p.to_text()), p);
        // v1 wrote the same three columns; a hand-written line with two still reads
        let v1 = "# id percent unlocked_unix\n1 100 1765000000\n13 27 0\n\nrubbish\n7 100\n";
        let q = Progress::from_text(v1);
        assert_eq!(
            q.get(1),
            Entry {
                pct: 100,
                unlocked_at: 0
            }
        );
        assert_eq!(q.get(13).pct, 27);
        assert!(q.get(7).unlocked());
        assert_eq!(q.get(7).unlocked_at, 0);
    }

    #[test]
    fn strict_store_reader_rejects_damage_and_duplicate_ids() {
        assert_eq!(
            Progress::try_from_text("# achievements-progress-v3\n2 100 0\n")
                .unwrap()
                .get(2)
                .pct,
            100
        );
        assert!(Progress::try_from_text("garbled").is_err());
        assert!(Progress::try_from_text("# achievements-progress-v3\n2 10 0\n2 50 0\n").is_err());
        assert!(Progress::try_from_text("# achievements-progress-v3\n2 101 0\n").is_err());
    }

    #[test]
    fn merge_keeps_highest_progress_and_existing_date() {
        let mut current = Progress::new();
        current.apply(5, 100, 1000);
        let mut other = Progress::new();
        other.apply(5, 100, 2000);
        other.apply(7, 45, 0);
        current.merge_from(&other);
        assert_eq!(current.get(5).unlocked_at, 1000);
        assert_eq!(current.get(7).pct, 45);
    }

    #[test]
    fn recovered_unlock_can_have_an_unknown_date() {
        let mut p = Progress::new();
        assert!(p.apply(7, 100, 0));
        assert!(p.get(7).unlocked());
        assert_eq!(p.get(7).unlocked_at, 0);
        assert!(!p.apply(7, 100, 1_765_000_000));
        assert_eq!(p.get(7).unlocked_at, 0);
        assert_eq!(Progress::from_text(&p.to_text()), p);
    }

    #[test]
    fn file_reader_rejects_malformed_rows_and_keeps_max_progress() {
        let text = "# achievements-progress-v3\n1 x 100\n2 40 0\n2 75 0\n2 60 0\n";
        let p = Progress::from_text(text);
        assert_eq!(p.get(1), Entry::default());
        assert_eq!(p.get(2).pct, 75);
    }

    #[test]
    fn recovery_restart_and_new_unlock_have_expected_notification_effects() {
        let mut p = Progress::new();

        // Existing-save replay: an earned achievement is recovered quietly with no known date.
        let old_unlock = record_report(&mut p, 7, 100, 0, false);
        assert_eq!(
            old_unlock,
            ReportEffect {
                changed: true,
                newly_unlocked: true,
                notify: false
            }
        );
        assert_eq!(p.get(7).unlocked_at, 0);
        let old_partial = record_report(&mut p, 13, 37, 0, false);
        assert_eq!(
            old_partial,
            ReportEffect {
                changed: true,
                newly_unlocked: false,
                notify: false
            }
        );

        // Persist/reload, then replay exactly the same save reports after a restart.
        let p = Progress::from_text(&p.to_text());
        let mut p = p;
        assert_eq!(
            record_report(&mut p, 7, 100, 0, false),
            ReportEffect::default()
        );
        assert_eq!(
            record_report(&mut p, 13, 37, 0, false),
            ReportEffect::default()
        );
        assert_eq!(p.get(7).unlocked_at, 0);

        // A later game event completes the previous partial record and queues one toast.
        let unlock_time = 1_796_999_999;
        assert_eq!(
            record_report(&mut p, 13, 100, unlock_time, true),
            ReportEffect {
                changed: true,
                newly_unlocked: true,
                notify: true,
            }
        );
        assert_eq!(p.get(13).unlocked_at, unlock_time);

        // Duplicate completion cannot enqueue another toast or overwrite the known date.
        assert_eq!(
            record_report(&mut p, 13, 100, unlock_time + 1, true),
            ReportEffect::default()
        );
        assert_eq!(p.get(13).unlocked_at, unlock_time);
    }

    #[test]
    fn empty_migrated_store_imports_initial_reports_silently_then_notifies_new_unlocks() {
        // A valid progress file created by an earlier, non-working build is still uninitialized.
        let empty = Progress::try_from_text(
            "# achievements-progress-v3\n# id percent unlocked_unix (0 means unknown)\n",
        )
        .unwrap();
        assert!(empty.items.is_empty());

        let base = Instant::now();
        let reports = [
            (1, 0),
            (2, 1),
            (3, 2),
            (7, 3),
            (19, 9),
            (32, 13),
            (34, 15),
            (45, 17),
        ];
        let mut import = InitialImport::new(empty.items.is_empty());
        let mut progress = empty;

        for (id, second) in reports {
            assert!(import
                .observe(
                    id,
                    100,
                    1_700_000_000 + second,
                    base + Duration::from_secs(second)
                )
                .is_empty());
        }
        for (id, pct, second) in [(13, 20, 18), (14, 2, 19), (13, 38, 20)] {
            assert!(import
                .observe(
                    id,
                    pct,
                    1_700_000_000 + second,
                    base + Duration::from_secs(second)
                )
                .is_empty());
        }

        let recovered = import
            .flush_if_idle(base + Duration::from_secs(28))
            .expect("initial report burst should settle");
        assert_eq!(recovered.len(), 10);
        for report in recovered {
            assert!(report.initial_import);
            let effect = record_report(&mut progress, report.id, report.pct, 0, false);
            assert!(!effect.notify);
            assert_eq!(progress.get(report.id).unlocked_at, 0);
            if report.pct == 100 {
                assert!(effect.newly_unlocked);
            } else {
                assert!(effect.changed);
            }
        }
        assert_eq!(progress.get(13).pct, 38);
        assert_eq!(progress.get(14).pct, 2);
        assert!(!import.pending());

        let ready = import.observe(46, 100, 1_800_000_000, base + Duration::from_secs(29));
        assert_eq!(ready.len(), 1);
        assert!(!ready[0].initial_import);
        let live = record_report(&mut progress, 46, 100, ready[0].detected_at, true);
        assert!(live.newly_unlocked && live.notify);
        assert_eq!(progress.get(46).unlocked_at, 1_800_000_000);
    }

    #[test]
    fn one_report_on_a_new_store_is_delayed_then_notified() {
        let base = Instant::now();
        let mut import = InitialImport::new(true);
        assert!(import.observe(7, 100, 1_800_000_000, base).is_empty());
        let ready = import
            .flush_if_idle(base + INITIAL_IMPORT_IDLE)
            .expect("isolated report should be released after the short settle window");
        assert_eq!(ready.len(), 1);
        assert!(!ready[0].initial_import);
        let mut progress = Progress::new();
        let effect = record_report(
            &mut progress,
            ready[0].id,
            ready[0].pct,
            ready[0].detected_at,
            true,
        );
        assert!(effect.newly_unlocked && effect.notify);
        assert_eq!(progress.get(7).unlocked_at, 1_800_000_000);
    }

    #[test]
    fn nonempty_store_does_not_start_initial_import_and_dates_are_preserved() {
        let mut progress = Progress::new();
        assert!(progress.apply(1, 100, 1_700_000_000));
        let mut import = InitialImport::new(progress.items.is_empty());
        let ready = import.observe(1, 100, 1_800_000_000, Instant::now());
        assert_eq!(ready.len(), 1);
        assert!(!ready[0].initial_import);
        assert!(!record_report(&mut progress, 1, 100, 1_800_000_000, true).changed);
        assert_eq!(progress.get(1).unlocked_at, 1_700_000_000);
    }

    #[test]
    fn saves_atomically() {
        let dir = std::env::temp_dir().join(format!("ach-save-{}", std::process::id()));
        let path = dir.join("progress.txt");
        let mut p = Progress::new();
        p.apply(5, 100, 42);
        save(&path, &p).unwrap();
        assert_eq!(
            Progress::from_text(&std::fs::read_to_string(&path).unwrap()),
            p
        );
        assert!(!path.with_extension("tmp").exists());
        let mut newer = Progress::new();
        newer.apply(5, 100, 43);
        save(&path, &newer).unwrap();
        let backup = std::fs::read_to_string(path.with_extension("txt.bak")).unwrap();
        assert_eq!(Progress::try_from_text(&backup).unwrap(), p);
        std::fs::write(&path, "damaged").unwrap();
        assert!(save(&path, &Progress::new()).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "damaged");
        let _ = std::fs::remove_dir_all(dir);
    }
}
