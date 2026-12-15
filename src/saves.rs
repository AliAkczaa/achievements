//! Read-only discovery of the most recently written valid save header.
//!
//! The directory layout and `ASAV` header checks are adapted from
//! SumoNoir-Achievements 3.1.1 (`src/saves.rs`, MIT). This is only a disk label for the UI; it is
//! never used as the source of live completion statistics.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

const HEADER_SIZE: usize = 0x170;
const CHECKSUM_OFFSET: usize = 0x160;
const TITLE_START: usize = 0x28;
const TITLE_END: usize = 0x128;
const GAME_SAVE_ID: &str = "7952987A";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LatestSave {
    pub title: String,
    pub modified_unix: u64,
}

fn checksum(header: &[u8]) -> Option<u32> {
    if header.len() < HEADER_SIZE {
        return None;
    }
    let mut value = 0x4bf6_72edu32;
    for (index, byte) in header[..HEADER_SIZE].iter().enumerate() {
        let byte = if (CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4).contains(&index) {
            0
        } else {
            *byte as i8 as i32 as u32
        };
        value = value.wrapping_add(byte);
        value = value.wrapping_add(value << 10);
        value ^= value >> 6;
    }
    value = value.wrapping_add(value << 3);
    value ^= value >> 11;
    Some(value.wrapping_add(value << 15))
}

/// Returns the sanitized title only when the header marker, checksum, and completion value pass.
pub fn read_header_title(header: &[u8]) -> Option<String> {
    if header.len() < HEADER_SIZE || &header[..4] != b"ASAV" {
        return None;
    }
    let recorded = u32::from_le_bytes(
        header[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4]
            .try_into()
            .ok()?,
    );
    if Some(recorded) != checksum(header) {
        return None;
    }
    let percent = f32::from_le_bytes(header[0x158..0x15c].try_into().ok()?);
    if !percent.is_finite() || !(0.0..=100.0).contains(&percent) {
        return None;
    }
    let words = header[TITLE_START..TITLE_END]
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .take_while(|word| *word != 0);
    let title: String = String::from_utf16_lossy(&words.collect::<Vec<_>>())
        .chars()
        .filter(|character| !character.is_control())
        .take(32)
        .collect();
    let title = title.trim().to_owned();
    (!title.is_empty()).then_some(title)
}

fn directories(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

fn version_number(path: &Path) -> Option<u64> {
    path.file_name()?.to_str()?.strip_prefix('v')?.parse().ok()
}

/// Searches the known runtime save roots without opening save payloads or changing any files.
/// It reports the newest candidate only if that candidate has a valid header; it never substitutes
/// an older save when the newest file is unreadable or invalid.
pub fn newest_in_roots(roots: &[PathBuf]) -> Option<LatestSave> {
    let mut candidates = Vec::new();
    for root in roots {
        for user in directories(root) {
            for title_id in directories(&user) {
                for slot in directories(&title_id) {
                    if !slot
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with("SARC"))
                    {
                        continue;
                    }
                    let Some(version) = directories(&slot)
                        .into_iter()
                        .filter_map(|path| version_number(&path).map(|version| (version, path)))
                        .max_by_key(|(version, _)| *version)
                        .map(|(_, path)| path)
                    else {
                        continue;
                    };
                    let file = version.join("0");
                    let Ok(metadata) = fs::metadata(&file) else {
                        continue;
                    };
                    let Ok(modified) = metadata.modified() else {
                        continue;
                    };
                    candidates.push((modified, file));
                }
            }
        }
    }
    candidates.sort_unstable_by(|left, right| right.0.cmp(&left.0));

    let (modified, path) = candidates.into_iter().next()?;
    let modified_unix = modified.duration_since(UNIX_EPOCH).ok()?.as_secs();
    let mut header = [0u8; HEADER_SIZE];
    File::open(path).ok()?.read_exact(&mut header).ok()?;
    Some(LatestSave {
        title: read_header_title(&header)?,
        modified_unix,
    })
}

fn is_network_path(path: &Path) -> bool {
    let value = path.to_string_lossy();
    value.starts_with("\\\\") || value.starts_with("//")
}

/// Roots used by SumoNoir 3.1.1 across LARP-derived runtimes. Network paths are skipped so the
/// optional lookup never performs network I/O; no runtime save root is modified.
pub fn known_roots() -> Vec<PathBuf> {
    let mut data_dirs: Vec<PathBuf> = [
        "LARP_DATA_DIR",
        "BOGDY_DATA_DIR",
        "DARNER_DATA_DIR",
        "VICTORY_DATA_DIR",
    ]
    .into_iter()
    .filter_map(|key| std::env::var(key).ok())
    .map(|value| PathBuf::from(value.trim().trim_matches('"').trim()))
    .filter(|path| !path.as_os_str().is_empty() && !is_network_path(path))
    .collect();

    let local = PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()));
    data_dirs.extend([
        local.join("larp").join("data"),
        local.join("bogdy").join("data"),
        local.join("JustCity").join("data"),
        local.join("victory"),
    ]);
    data_dirs.sort();
    data_dirs.dedup();
    data_dirs
        .into_iter()
        .filter(|path| !is_network_path(path))
        .map(|path| path.join(GAME_SAVE_ID).join("saves"))
        .collect()
}

pub fn newest_known_save() -> Option<LatestSave> {
    newest_in_roots(&known_roots())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{self, OpenOptions};
    use std::io::Write;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::SystemTime;

    static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

    fn fixture_header(title: &str, percent: f32) -> Vec<u8> {
        let mut header = vec![0u8; HEADER_SIZE];
        header[..4].copy_from_slice(b"ASAV");
        for (index, word) in title
            .encode_utf16()
            .take((TITLE_END - TITLE_START) / 2 - 1)
            .enumerate()
        {
            let offset = TITLE_START + index * 2;
            header[offset..offset + 2].copy_from_slice(&word.to_le_bytes());
        }
        header[0x158..0x15c].copy_from_slice(&percent.to_le_bytes());
        let sum = checksum(&header).unwrap();
        header[CHECKSUM_OFFSET..CHECKSUM_OFFSET + 4].copy_from_slice(&sum.to_le_bytes());
        header
    }

    fn write_save(root: &Path, slot: &str, title: &str, percent: f32, modified: SystemTime) {
        let file = root
            .join("user")
            .join("7952987A")
            .join(format!("SARC0~{slot}"))
            .join("v1")
            .join("0");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        let mut handle = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&file)
            .unwrap();
        handle.write_all(&fixture_header(title, percent)).unwrap();
        handle
            .set_times(fs::FileTimes::new().set_modified(modified))
            .unwrap();
    }

    #[test]
    fn validates_header_checksum_and_sanitizes_title() {
        let mut header = fixture_header("Autosave\nName", 41.5);
        assert_eq!(read_header_title(&header).as_deref(), Some("AutosaveName"));
        header[0x158..0x15c].copy_from_slice(&101.0f32.to_le_bytes());
        assert!(read_header_title(&header).is_none());
        let mut header = fixture_header("Autosave", 41.5);
        header[0x28] ^= 0x10;
        assert!(read_header_title(&header).is_none());
    }

    #[test]
    fn newest_save_is_selected_but_invalid_newest_header_is_not_hidden_by_older_data() {
        let path = std::env::temp_dir().join(format!(
            "gta-achievement-saves-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        let root = path.join("saves");
        let old_time = UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_000);
        let new_time = UNIX_EPOCH + std::time::Duration::from_secs(1_800_000_100);
        write_save(&root, "older", "Story Save", 41.5, old_time);
        write_save(&root, "newer", "Autosave", 53.5, new_time);

        let latest = newest_in_roots(std::slice::from_ref(&root)).unwrap();
        assert_eq!(latest.title, "Autosave");
        assert_eq!(latest.modified_unix, 1_800_000_100);

        let invalid = root.join("user/7952987A/SARC0~newer/v1/0");
        let mut bytes = fs::read(&invalid).unwrap();
        bytes[0] = b'X';
        fs::write(&invalid, bytes).unwrap();
        OpenOptions::new()
            .write(true)
            .open(&invalid)
            .unwrap()
            .set_times(fs::FileTimes::new().set_modified(new_time))
            .unwrap();

        assert!(newest_in_roots(std::slice::from_ref(&root)).is_none());
        fs::remove_dir_all(path).unwrap();
    }
}
