//! Achievement progress: what the game reported, kept per id, and the files it lives in.
//!
//! The game reports progress itself, in the body of each `progressUpdate` request it sends to
//! the achievements service: `{"action":"progressUpdate",...,"achievements":[{"id":"7","percentComplete":100}]}`.
//! Progress only goes up; an achievement is unlocked the first time it reaches 100 %.
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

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
        let _ = std::fs::remove_dir_all(dir);
    }
}
