//! Reading what the game reports: the two libHttpClient calls that set a request's body pass
//! through the mod on their way to libHttpClient, unchanged.
//!
//! The slots are found by name in the verified target executable's import table. LARP maps its
//! image under a known content name and clears that table, so the executable hash is checked
//! before using its RVAs. If another hook owns either slot, capture stays off.
#![cfg_attr(feature = "diagnostics", allow(dead_code))]
use crate::pe;
use crate::progress::parse_update;
use crate::win::*;
use std::ffi::{c_char, c_void};
use std::collections::HashSet;
use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

pub const DLL: &str = "libHttpClient.GDK.dll";
pub const NAMES: [&str; 2] = ["HCHttpCallRequestSetRequestBodyBytes", "HCHttpCallRequestSetRequestBodyString"];
const TITLE_IMAGE: &str = "larp-image-b99f876b74d4a77f.dll";
const PROVIDER_IMAGE: &str = "larp-image-45d7eba75627fecc.dll";
const GAME_EXE: &str = "game_scarlett_master.exe";
const ORIGINAL_HTTP_SHA256: [u8; 32] = [
    0x14, 0xd9, 0x7b, 0x3d, 0x07, 0x1e, 0x0c, 0xe4, 0x61, 0xe7, 0x58, 0xdb, 0xcf, 0x15, 0x11, 0x94,
    0x1a, 0xe5, 0xc0, 0xbd, 0xd6, 0xe3, 0x2e, 0xd3, 0x3c, 0xb8, 0x7a, 0xaa, 0xe0, 0x41, 0x4d, 0x3a,
];
const PREPARED_HTTP_SHA256: [u8; 32] = [
    0x1b, 0xa7, 0xba, 0xf9, 0x38, 0xd9, 0xf3, 0x0e, 0xbf, 0xf9, 0xe2, 0x3c, 0x4e, 0xa1, 0x4b, 0x08,
    0x07, 0x8a, 0x21, 0xe4, 0xa5, 0x5f, 0x8e, 0x10, 0x93, 0x0d, 0xad, 0xa0, 0x9b, 0xdc, 0x30, 0x00,
];
const GAME_SHA256: [u8; 32] = [
    0xe9, 0x50, 0x20, 0xb2, 0xfa, 0x4a, 0x72, 0x1d, 0xb3, 0xdf, 0x59, 0xfd, 0xec, 0xf7, 0x56, 0x21,
    0x73, 0x0a, 0xc5, 0x59, 0xd8, 0x83, 0x52, 0x52, 0xf6, 0xc3, 0xb6, 0x58, 0xd5, 0xa0, 0x89, 0x93,
];
const MAX_BODY: usize = 64 * 1024;

static NEXT_BYTES: AtomicUsize = AtomicUsize::new(0);
static NEXT_STRING: AtomicUsize = AtomicUsize::new(0);
static ACTIVE: AtomicBool = AtomicBool::new(false);
static SINK: OnceLock<Mutex<Sender<(u32, u32)>>> = OnceLock::new();

fn observe(body: &[u8]) {
    if body.len() > MAX_BODY || !body.windows(14).any(|w| w == b"progressUpdate") {
        return;
    }
    if ACTIVE.load(Ordering::Acquire) {
        if let Some(tx) = SINK.get() {
            if let Ok(tx) = tx.lock() {
                for u in parse_update(body) {
                    let _ = tx.send(u);
                }
            }
        }
    }
}

unsafe extern "system" fn set_body_bytes(call: *mut c_void, body: *const u8, size: u32) -> i32 {
    let copy = (!body.is_null() && size > 0 && size as usize <= MAX_BODY).then(|| read_memory(body as usize, size as usize)).flatten();
    let next: unsafe extern "system" fn(*mut c_void, *const u8, u32) -> i32 = std::mem::transmute(NEXT_BYTES.load(Ordering::Acquire));
    let result = next(call, body, size);
    if result >= 0 {
        if let Some(copy) = copy {
            observe(&copy);
        }
    }
    result
}

unsafe extern "system" fn set_body_string(call: *mut c_void, body: *const c_char) -> i32 {
    let copy = (!body.is_null()).then(|| read_c_string(body as usize, MAX_BODY)).flatten();
    let next: unsafe extern "system" fn(*mut c_void, *const c_char) -> i32 = std::mem::transmute(NEXT_STRING.load(Ordering::Acquire));
    let result = next(call, body);
    if result >= 0 {
        if let Some(copy) = copy {
            observe(&copy);
        }
    }
    result
}

/// Copies a bounded NUL-terminated string through ReadProcessMemory. If a pointer crosses
/// unreadable memory or has no terminator within the limit, observation is skipped.
fn read_c_string(addr: usize, max: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    while out.len() <= max {
        let current = addr.checked_add(out.len())?;
        let area = region(current)?;
        let end = area.base.checked_add(area.region_size)?;
        let len = end.saturating_sub(current).min(max + 1 - out.len()).min(4096);
        if len == 0 {
            return None;
        }
        let chunk = read_memory(current, len)?;
        if let Some(nul) = chunk.iter().position(|b| *b == 0) {
            out.extend_from_slice(&chunk[..nul]);
            return Some(out);
        }
        out.extend_from_slice(&chunk);
    }
    None
}

#[derive(Clone)]
struct Module {
    base: usize,
    name: String,
}

#[derive(Clone, Copy)]
struct ProviderIdentity {
    base: usize,
    image: pe::ImageId,
    exports: [u32; 2],
}

fn game_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(d) = std::env::var_os("LARP_GAME_DIR") {
        dirs.push(PathBuf::from(d));
    }
    for arg in std::env::args_os() {
        let path = PathBuf::from(arg);
        if path.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(GAME_EXE)) {
            if let Some(parent) = path.parent() {
                dirs.push(parent.to_path_buf());
            }
        }
    }
    if let Ok(d) = std::env::current_dir() {
        dirs.push(d);
    }
    let mut seen = HashSet::new();
    dirs.into_iter().filter(|d| seen.insert(d.clone())).collect()
}

fn modules() -> Vec<Module> {
    let mut handles = vec![std::ptr::null_mut::<c_void>(); 2048];
    let mut needed = 0u32;
    let mut out = Vec::new();
    unsafe {
        let me = GetCurrentProcess();
        if K32EnumProcessModules(me, handles.as_mut_ptr(), (handles.len() * 8) as u32, &mut needed) == 0 {
            return out;
        }
        for &h in &handles[..(needed as usize / 8).min(handles.len())] {
            let mut name = [0u16; 260];
            let n = K32GetModuleBaseNameW(me, h, name.as_mut_ptr(), 260) as usize;
            out.push(Module {
                base: h as usize,
                name: String::from_utf16_lossy(&name[..n]),
            });
        }
    }
    out
}

fn module_path(base: usize) -> Option<PathBuf> {
    let mut path = vec![0u16; 32768];
    let len = unsafe { GetModuleFileNameW(base as HANDLE, path.as_mut_ptr(), path.len() as u32) } as usize;
    if len == 0 || len >= path.len() {
        return None;
    }
    Some(PathBuf::from(OsString::from_wide(&path[..len])))
}

/// LARP v1.3.0 uses 16 hex characters in prepared-image basenames and clears the title IAT.
/// Recover RVAs from the exact game EXE, and verify both the original and prepared provider files.
fn find_slots(log: &dyn Fn(&str), checked: &mut HashSet<PathBuf>) -> Option<(Module, [usize; 2], ProviderIdentity)> {
    let loaded = modules();
    let image = loaded.iter().find(|m| m.name.eq_ignore_ascii_case(TITLE_IMAGE))?;
    let provider = loaded.iter().find(|m| m.name.eq_ignore_ascii_case(PROVIDER_IMAGE))?;
    let provider_path = module_path(provider.base)?;
    if checked.contains(&provider_path) {
        return None;
    }
    let Ok(prepared_bytes) = std::fs::read(&provider_path) else {
        if checked.insert(provider_path) {
            log("prepared-provider-file-not-found; capture disabled");
        }
        return None;
    };
    if !hash_matches(&prepared_bytes, PREPARED_HTTP_SHA256) {
        if checked.insert(provider_path) {
            log("prepared-provider-hash-mismatch; capture disabled");
        }
        return None;
    }
    let prepared_reader = pe::file_reader(&prepared_bytes);
    let Some(provider_image_id) = pe::image_id(&prepared_reader) else {
        if checked.insert(provider_path.clone()) {
            log("prepared-provider-identity-invalid; capture disabled");
        }
        return None;
    };
    let Some(provider_exports) = NAMES.map(|name| pe::export_rva(&prepared_reader, name))
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .and_then(|v| <[u32; 2]>::try_from(v).ok())
    else {
        if checked.insert(provider_path.clone()) {
            log("prepared-provider-exports-missing; capture disabled");
        }
        return None;
    };
    let provider_identity = ProviderIdentity { base: provider.base, image: provider_image_id, exports: provider_exports };
    for dir in game_dirs() {
        let path = dir.join(GAME_EXE);
        if checked.contains(&path) {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else { continue };
        if !hash_matches(&bytes, GAME_SHA256) {
            checked.insert(path);
            log("target-exe-hash-mismatch; capture disabled");
            continue;
        }
        checked.insert(path.clone());
        let game_reader = pe::file_reader(&bytes);
        let Some(game_image_id) = pe::image_id(&game_reader) else {
            log("target-exe-identity-invalid; capture disabled");
            continue;
        };
        let loaded_game = |rva: u32, len: usize| read_memory(image.base.checked_add(rva as usize)?, len);
        if pe::image_id(&loaded_game) != Some(game_image_id) {
            log("loaded-title-image-mismatch; capture disabled");
            continue;
        }
        let Ok(http_bytes) = std::fs::read(dir.join(DLL)) else {
            checked.insert(path);
            log("http-library-not-found; capture disabled");
            continue;
        };
        if !hash_matches(&http_bytes, ORIGINAL_HTTP_SHA256) {
            checked.insert(path);
            log("http-library-hash-mismatch; capture disabled");
            continue;
        }
        let http_reader = pe::file_reader(&http_bytes);
        if !NAMES.iter().all(|name| pe::export_rva(&http_reader, name).is_some()) {
            checked.insert(path);
            log("http-library-exports-missing; capture disabled");
            continue;
        };
        let Some(slots) = pe::import_slots(&game_reader, DLL, &NAMES) else {
            log("target-import-table-invalid; capture disabled");
            continue;
        };
        let [Some(a), Some(b)] = slots.as_slice() else {
            log("required-imports-missing; capture disabled");
            continue;
        };
        let base = image.base;
        let (Some(a), Some(b)) = (base.checked_add(*a as usize), base.checked_add(*b as usize)) else {
            log("import-slot-address-overflow; capture disabled");
            continue;
        };
        log("target-exe-hash-match; import slots discovered");
        return Some((image.clone(), [a, b], provider_identity));
    }
    None
}

/// What a slot leads to: libHttpClient's own export, or something else (another mod).
fn hash_matches(bytes: &[u8], expected: [u8; 32]) -> bool {
    if bytes.len() > u32::MAX as usize {
        return false;
    }
    let mut algorithm = std::ptr::null_mut();
    let name: Vec<u16> = "SHA256\0".encode_utf16().collect();
    if unsafe { BCryptOpenAlgorithmProvider(&mut algorithm, name.as_ptr(), std::ptr::null(), 0) } != 0 {
        return false;
    }
    let mut hash = [0u8; 32];
    let result = unsafe {
        BCryptHash(
            algorithm,
            std::ptr::null(),
            0,
            bytes.as_ptr() as *mut u8,
            bytes.len() as u32,
            hash.as_mut_ptr(),
            hash.len() as u32,
        )
    };
    unsafe { BCryptCloseAlgorithmProvider(algorithm, 0) };
    result == 0 && hash == expected
}

fn target_is_export(addr: usize, name: &str, expected: ProviderIdentity, export_index: usize) -> Option<usize> {
    let Some(r) = region(addr) else { return None };
    let base = r.allocation_base;
    if base != expected.base || !modules().iter().any(|m| m.base == base) {
        return None;
    }
    let mem = move |rva: u32, len: usize| read_memory(base + rva as usize, len);
    if pe::image_id(&mem) != Some(expected.image) {
        return None;
    }
    let rva = pe::export_rva(&mem, name)?;
    (rva == expected.exports[export_index] && base.checked_add(rva as usize) == Some(addr)).then_some(base)
}

fn valid_slot(slot: usize, image_base: usize) -> bool {
    if slot % std::mem::align_of::<AtomicPtr<c_void>>() != 0 {
        return false;
    }
    let Some(page) = region(slot) else { return false };
    let readable_data_page = matches!(page.protect & 0xff, 0x02 | 0x04 | 0x08);
    let Some(end) = page.base.checked_add(page.region_size) else { return false };
    page.allocation_base == image_base
        && readable_data_page
        && page.protect & 0x100 == 0
        && slot.checked_add(std::mem::size_of::<usize>()).is_some_and(|slot_end| slot_end <= end)
}

unsafe fn replace_slot(slot: usize, image_base: usize, expected: usize, replacement: usize) -> Result<(), &'static str> {
    if !valid_slot(slot, image_base) {
        return Err("slot is not aligned readable image data");
    }
    let p = slot as *mut *mut c_void;
    let mut old = 0u32;
    if VirtualProtect(p.cast(), std::mem::size_of::<usize>(), 0x04, &mut old) == 0 {
        return Err("VirtualProtect could not make the import slot writable");
    }
    let atomic = &*p.cast::<AtomicPtr<c_void>>();
    let changed = atomic
        .compare_exchange(
            expected as *mut c_void,
            replacement as *mut c_void,
            Ordering::SeqCst,
            Ordering::SeqCst,
        )
        .is_ok();
    let mut ignored = 0u32;
    let restored = VirtualProtect(p.cast(), std::mem::size_of::<usize>(), old, &mut ignored) != 0;
    if !restored {
        let rolled_back = !changed
            || atomic
                .compare_exchange(
                    replacement as *mut c_void,
                    expected as *mut c_void,
                    Ordering::SeqCst,
                    Ordering::SeqCst,
                )
                .is_ok();
        let mut ignored = 0u32;
        let protection_restored = VirtualProtect(p.cast(), std::mem::size_of::<usize>(), old, &mut ignored) != 0;
        return Err(match (rolled_back, protection_restored) {
            (true, true) => "could not restore protection; slot rollback succeeded",
            (false, true) => "could not restore protection; slot rollback failed",
            (true, false) => "could not restore protection after slot rollback",
            (false, false) => "could not restore protection and slot rollback failed",
        });
    }
    if !changed {
        return Err("import slot changed after validation; another hook may be active");
    }
    Ok(())
}

fn read_slot(slot: usize) -> Option<usize> {
    let bytes = read_memory(slot, std::mem::size_of::<usize>())?;
    Some(usize::from_ne_bytes(bytes.as_slice().try_into().ok()?))
}

/// Waits for the game to load and its imports to be bound, then takes the two slots.
pub fn install(tx: Sender<(u32, u32)>, log: &dyn Fn(&str)) {
    let _ = SINK.set(Mutex::new(tx));
    let started = Instant::now();
    let mut tried = 0u32;
    let mut checked = HashSet::new();
    let (module, slots, provider) = loop {
        if let Some(found) = find_slots(log, &mut checked) {
            break found;
        }
        tried += 1;
        if started.elapsed() > Duration::from_secs(if cfg!(feature = "diagnostics") { 90 } else { 600 }) {
            log("target-image-not-found; nothing changed");
            return;
        }
        std::thread::sleep(Duration::from_millis(if tried < 50 { 200 } else { 1000 }));
    };
    // Both slots must be readable data in the exact title image and lead to a module export.
    let bound = |a: usize| {
        valid_slot(a, module.base)
            && read_slot(a).is_some_and(|v| executable(v) && region(v).is_some_and(|r| r.allocation_base != module.base))
    };
    while !(bound(slots[0]) && bound(slots[1])) {
        if started.elapsed() > Duration::from_secs(if cfg!(feature = "diagnostics") { 90 } else { 600 }) {
            log("imports-not-bound; nothing changed");
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let Some(originals) = read_slot(slots[0]).zip(read_slot(slots[1])) else {
        log("could not safely read the import slots; nothing changed");
        return;
    };
    let originals = [originals.0, originals.1];
    let Some(base0) = target_is_export(originals[0], NAMES[0], provider, 0) else {
        log("import-slot-not-provider-export; capture disabled");
        return;
    };
    let Some(base1) = target_is_export(originals[1], NAMES[1], provider, 1) else {
        log("import-slot-not-provider-export; capture disabled");
        return;
    };
    if base0 != base1 {
        log("imports-resolve-to-different-providers; capture disabled");
        return;
    }
    let Some(provider_path) = module_path(base0) else {
        log("provider-module-path-unavailable; capture disabled");
        return;
    };
    let Ok(provider_bytes) = std::fs::read(provider_path) else {
        log("provider-module-file-unavailable; capture disabled");
        return;
    };
    if !hash_matches(&provider_bytes, PREPARED_HTTP_SHA256) {
        log("loaded-provider-file-hash-mismatch; capture disabled");
        return;
    }
    unsafe {
        let (a, b) = (set_body_bytes as *const () as usize, set_body_string as *const () as usize);
        // The next functions are in place before either hook can be reached.
        NEXT_BYTES.store(originals[0], Ordering::Release);
        NEXT_STRING.store(originals[1], Ordering::Release);
        match replace_slot(slots[0], module.base, originals[0], a) {
            Ok(()) => match replace_slot(slots[1], module.base, originals[1], b) {
                Ok(()) => {
                    ACTIVE.store(true, Ordering::Release);
                    log("both-import-hooks-installed");
                }
                Err(e) => {
                    let rollback = replace_slot(slots[0], module.base, a, originals[0]).is_ok();
                    log(&if rollback {
                        format!("second-hook-failed: {e}; first-hook-rollback-succeeded")
                    } else {
                        format!("second-hook-failed: {e}; first-hook-rollback-failed-forward-only")
                    });
                }
            },
            Err(e) => log(&format!("first-hook-install-failed: {e}; capture-disabled-forward-only")),
        }
    }
}
