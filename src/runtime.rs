//! In the game: paths, settings, the hook, larp's own record, and the windows over the game.
#![cfg_attr(feature = "diagnostics", allow(dead_code))]
use crate::config::{self, Config};
use crate::gfx::Image;
use crate::i18n::{self, Lang};
use crate::pack::{self, Pack};
use crate::progress::{self, Progress};
use crate::ui::{self, Filter, ListState};
use crate::win::*;
use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
static TX: OnceLock<Mutex<Sender<(u32, u32)>>> = OnceLock::new();

pub fn log(line: &str) {
    if let Ok(mut g) = LOG.lock() {
        if let Some(f) = g.as_mut() {
            let _ = writeln!(f, "[{}] {line}", now());
        }
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn local() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()))
}

/// A path variable read the way larp reads `LARP_DATA_DIR`: spaces, then quotes, then spaces trimmed;
/// empty means unset; a relative path is kept as it is.
fn env_path(v: Option<&str>) -> Option<PathBuf> {
    let v = v?.trim().trim_matches('"').trim();
    (!v.is_empty()).then(|| PathBuf::from(v))
}

/// Where the data lives and why: `ACH_DIR` (tests), else beside larp's own saves in `LARP_DATA_DIR`,
/// else `%LOCALAPPDATA%\larp\achievements` (where larp itself falls back to when it is unset).
fn pick_dir(ach: Option<&str>, larp_data: Option<&str>, local: &Path) -> (PathBuf, &'static str) {
    if let Some(d) = ach {
        return (PathBuf::from(d), "ACH_DIR");
    }
    match env_path(larp_data) {
        Some(d) => (d.join("achievements"), "LARP_DATA_DIR"),
        None => (
            local.join("larp").join("achievements"),
            "LARP_DATA_DIR not set",
        ),
    }
}

pub fn data_dir() -> PathBuf {
    let var = |k| std::env::var(k).ok();
    pick_dir(
        var("ACH_DIR").as_deref(),
        var("LARP_DATA_DIR").as_deref(),
        &local(),
    )
    .0
}

/// Moves data over once into a folder that has no progress yet, from the first older folder that has:
/// 2.0's `%LOCALAPPDATA%\larp\achievements`, then v1's `%LOCALAPPDATA%\victory\Achievements`.
/// Copies `progress.txt`, `config.ini` and own icons; the old folder stays as it was.
fn migrate(dir: &Path, local: &Path) -> Option<PathBuf> {
    if dir.join("progress.txt").exists() {
        return None;
    }
    let olds = [
        local.join("larp").join("achievements"),
        local.join("victory").join("Achievements"),
    ];
    let old = olds
        .into_iter()
        .find(|o| o != dir && o.join("progress.txt").exists())?;
    let _ = std::fs::create_dir_all(dir.join("icons"));
    for f in ["config.ini", "progress.txt"] {
        if old.join(f).exists() && !dir.join(f).exists() {
            let _ = std::fs::copy(old.join(f), dir.join(f));
        }
    }
    for e in std::fs::read_dir(old.join("icons"))
        .into_iter()
        .flatten()
        .flatten()
    {
        let _ = std::fs::copy(e.path(), dir.join("icons").join(e.file_name()));
    }
    Some(old)
}

fn read_text(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    if b.starts_with(&[0xff, 0xfe]) {
        let u: Vec<u16> = b[2..]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|c| u16::from_le_bytes(*c))
            .collect();
        return String::from_utf16(&u).ok();
    }
    Some(String::from_utf8_lossy(&b).into_owned())
}

fn language(cfg: &Config) -> Lang {
    i18n::choose(Some(&cfg.language), &ui_languages())
}

// ---- windows over the game ----

static mut OURS: [usize; 2] = [0; 2];

unsafe extern "system" fn wndproc(h: HANDLE, m: u32, w: usize, l: isize) -> isize {
    DefWindowProcW(h, m, w, l)
}

unsafe extern "system" fn pick(h: HANDLE, best: isize) -> i32 {
    let best = &mut *(best as *mut (HANDLE, i64));
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid != GetCurrentProcessId()
        || IsWindowVisible(h) == 0
        || (*std::ptr::addr_of!(OURS)).contains(&(h as usize))
    {
        return 1;
    }
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
    if area > best.1 {
        *best = (h, area);
    }
    1
}

fn game_window() -> HANDLE {
    let mut best: (HANDLE, i64) = (std::ptr::null_mut(), 0);
    unsafe { EnumWindows(pick, &mut best as *mut _ as isize) };
    best.0
}

/// The game window's client area in screen pixels.
fn client(h: HANDLE) -> Option<RECT> {
    unsafe {
        if h.is_null() || IsIconic(h) != 0 {
            return None;
        }
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        let mut p = POINT::default();
        ClientToScreen(h, &mut p);
        (r.bottom > 100).then(|| RECT {
            left: p.x,
            top: p.y,
            right: p.x + r.right,
            bottom: p.y + r.bottom,
        })
    }
}

/// A persistent DIB/DC for one layered window; only recreated when its size changes.
struct LayeredSurface {
    dc: HANDLE,
    bitmap: HANDLE,
    previous: HANDLE,
    bits: *mut c_void,
    size: (usize, usize),
    visible: bool,
}

impl Default for LayeredSurface {
    fn default() -> Self {
        Self {
            dc: std::ptr::null_mut(),
            bitmap: std::ptr::null_mut(),
            previous: std::ptr::null_mut(),
            bits: std::ptr::null_mut(),
            size: (0, 0),
            visible: false,
        }
    }
}

impl LayeredSurface {
    fn release(&mut self) {
        unsafe {
            if !self.dc.is_null() {
                if !self.previous.is_null() {
                    SelectObject(self.dc, self.previous);
                }
                if !self.bitmap.is_null() {
                    DeleteObject(self.bitmap);
                }
                DeleteDC(self.dc);
            }
        }
        self.dc = std::ptr::null_mut();
        self.bitmap = std::ptr::null_mut();
        self.previous = std::ptr::null_mut();
        self.bits = std::ptr::null_mut();
        self.size = (0, 0);
    }

    fn ensure(&mut self, cw: usize, ch: usize) -> bool {
        if self.size == (cw, ch) && !self.bits.is_null() {
            return true;
        }
        self.release();
        if cw == 0 || ch == 0 {
            return false;
        }
        let bi = BITMAPINFOHEADER {
            size: 40,
            width: cw as i32,
            height: -(ch as i32),
            planes: 1,
            bit_count: 32,
            compression: 0,
            size_image: 0,
            xppm: 0,
            yppm: 0,
            clr_used: 0,
            clr_important: 0,
        };
        unsafe {
            self.dc = CreateCompatibleDC(std::ptr::null_mut());
            if self.dc.is_null() {
                return false;
            }
            self.bitmap =
                CreateDIBSection(self.dc, &bi, 0, &mut self.bits, std::ptr::null_mut(), 0);
            if self.bitmap.is_null() || self.bits.is_null() {
                self.release();
                return false;
            }
            self.previous = SelectObject(self.dc, self.bitmap);
            if self.previous.is_null() || self.previous as isize == -1 {
                self.release();
                return false;
            }
        }
        self.size = (cw, ch);
        true
    }

    fn present(
        &mut self,
        win: HANDLE,
        pixels: &[u32],
        cw: usize,
        ch: usize,
        x: i32,
        y: i32,
        alpha: u8,
    ) {
        if pixels.len() < cw.saturating_mul(ch) || !self.ensure(cw, ch) {
            return;
        }
        unsafe {
            std::ptr::copy_nonoverlapping(pixels.as_ptr(), self.bits as *mut u32, cw * ch);
            let blend = BLENDFUNCTION {
                op: 0,
                flags: 0,
                alpha,
                format: 1,
            };
            let pos = POINT { x, y };
            let size = SIZE {
                cx: cw as i32,
                cy: ch as i32,
            };
            let src = POINT::default();
            if UpdateLayeredWindow(
                win,
                std::ptr::null_mut(),
                &pos,
                &size,
                self.dc,
                &src,
                0,
                &blend,
                2,
            ) != 0
                && !self.visible
            {
                SetWindowPos(win, -1isize as HANDLE, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40);
                self.visible = true;
            }
        }
    }

    fn hide(&mut self, win: HANDLE) {
        unsafe {
            ShowWindow(win, 0);
        }
        self.visible = false;
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        self.release();
    }
}

fn new_window(class: &[u16]) -> HANDLE {
    // layered | transparent (clicks pass through) | topmost | tool window | no activate
    unsafe {
        CreateWindowExW(
            0x80000 | 0x20 | 0x8 | 0x80 | 0x0800_0000,
            class.as_ptr(),
            class.as_ptr(),
            0x8000_0000,
            0,
            0,
            1,
            1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            GetModuleHandleW(std::ptr::null()),
            std::ptr::null_mut(),
        )
    }
}

/// The mod's own unlock sound: two rising bell-like notes, synthesised, as an in-memory WAV.
fn chime(volume: f32) -> Vec<u16> {
    let rate = 44100u32;
    let n = (rate as f32 * 1.2) as usize;
    let mut pcm = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let note = |start: f32, f: f32| {
            if t < start {
                return 0.0;
            }
            let u = t - start;
            let env = (u / 0.005).min(1.0) * (-u / 0.32).exp();
            let tau = std::f32::consts::TAU;
            env * ((tau * f * u).sin()
                + 0.35 * (tau * 2.0 * f * u).sin()
                + 0.12 * (tau * 3.01 * f * u).sin())
        };
        let v = volume.clamp(0.0, 1.0)
            * 0.17
            * (note(0.0, 784.0) + note(0.13, 1174.66) + 0.45 * note(0.28, 1568.0));
        pcm.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    for v in [1u16, 1u16] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    for v in [2u16, 16u16] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(&pcm);
    w.chunks(2)
        .map(|c| u16::from_le_bytes([c[0], *c.get(1).unwrap_or(&0)]))
        .collect()
}

struct Pad(Option<unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32>);

impl Pad {
    fn new() -> Pad {
        unsafe {
            let m = LoadLibraryW(wide("xinput1_4.dll").as_ptr());
            let f = if m.is_null() {
                std::ptr::null_mut()
            } else {
                GetProcAddress(m, c"XInputGetState".as_ptr().cast())
            };
            Pad((!f.is_null()).then(|| std::mem::transmute(f)))
        }
    }
    fn buttons(&self) -> u16 {
        let Some(get) = self.0 else { return 0 };
        let mut all = 0;
        for i in 0..4 {
            let mut s = XINPUT_STATE::default();
            if unsafe { get(i, &mut s) } == 0 {
                all |= s.buttons;
            }
        }
        all
    }
}

const PAD_UP: u16 = 0x1;
const PAD_DOWN: u16 = 0x2;
const PAD_LEFT: u16 = 0x4;
const PAD_RIGHT: u16 = 0x8;
const PAD_LB: u16 = 0x100;
const PAD_RB: u16 = 0x200;
const PAD_A: u16 = 0x1000;
const PAD_X: u16 = 0x4000;
const PAD_B: u16 = 0x2000;
const PAD_Y: u16 = 0x8000;
const TOAST_IN: f32 = 0.3;
const TOAST_OUT: f32 = 0.45;

struct Icons {
    own: PathBuf,
    cache: HashMap<u32, Option<Image>>,
}

impl Icons {
    fn get(&mut self, pack: &Pack, id: u32) -> Option<&Image> {
        if !self.cache.contains_key(&id) {
            let img = crate::icons::embedded(id).or_else(|| {
                pack.icon_path(&self.own, id)
                    .and_then(|p| crate::icons::load(&p))
            });
            self.cache.insert(id, img);
        }
        self.cache.get(&id).and_then(Option::as_ref)
    }
}

fn ui(rx: Receiver<(u32, u32)>, dir: PathBuf) {
    let class = wide("LarpAchievements");
    let wc = WNDCLASSW {
        style: 0,
        wndproc,
        cls_extra: 0,
        wnd_extra: 0,
        instance: unsafe { GetModuleHandleW(std::ptr::null()) },
        icon: std::ptr::null_mut(),
        cursor: std::ptr::null_mut(),
        background: std::ptr::null_mut(),
        menu_name: std::ptr::null(),
        class_name: class.as_ptr(),
    };
    unsafe { RegisterClassW(&wc) };
    let toast_win = new_window(&class);
    let list_win = new_window(&class);
    let mut toast_surface = LayeredSurface::default();
    let mut list_surface = LayeredSurface::default();
    unsafe { OURS = [toast_win as usize, list_win as usize] };

    // settings
    let cfg_path = dir.join("config.ini");
    if !cfg_path.exists() {
        let _ = std::fs::write(&cfg_path, config::DEFAULT_TEXT);
    }
    let cfg = read_text(&cfg_path)
        .map(|t| config::parse(&t))
        .unwrap_or_default();
    let lang = language(&cfg);
    let pack_dirs: Vec<PathBuf> = own_dir()
        .map(|d| vec![d.join("achievements"), dir.join("pack")])
        .unwrap_or_else(|| vec![dir.join("pack")]);
    let pack_dir = pack::find(&pack_dirs);
    let pack = pack::load(pack_dir.as_deref(), lang);
    log(&format!(
        "language {}, pack {}",
        lang.tag(),
        pack_dir.as_ref().map_or("none".to_string(), |_| format!(
            "local ({} achievements)",
            pack.ids.len()
        ))
    ));
    let mut icons = Icons {
        own: dir.join("icons"),
        cache: HashMap::new(),
    };

    // progress
    let path = dir.join("progress.txt");
    let first_run = !path.exists();
    let mut progress = read_text(&path)
        .map(|t| Progress::from_text(&t))
        .unwrap_or_default();
    if first_run {
        if progress::save(&path, &progress).is_ok() {
            log("progress-store-created");
        } else {
            log("progress-store-create-failed");
        }
    }
    log(&format!(
        "{} of {} unlocked so far{}",
        pack.unlocked_among(&pack.ids, &progress),
        pack.ids.len(),
        if first_run {
            " (first run: importing quietly)"
        } else {
            ""
        }
    ));
    let mut quiet_until: Option<Instant> = None;
    let sound = chime(cfg.sound_volume);

    let pad = Pad::new();
    let mut game: HANDLE = std::ptr::null_mut();
    let mut last_find = Instant::now() - Duration::from_secs(10);
    let mut queue: VecDeque<ui::ToastSnapshot> = VecDeque::new();
    let mut toast: Option<(Vec<u32>, usize, usize, Instant, f32)> = None;
    let mut active_toast_id = None;
    let mut last_toast_present: Option<(u32, i32, i32, u8)> = None;
    let mut st = ListState {
        credits: false,
        credits_legal: false,
        credits_scroll: 0,
        filter: Filter::All,
        reveal_hidden: cfg.reveal_hidden,
        expand_hidden: false,
        revealed_hidden: Default::default(),
        concealed_hidden: Default::default(),
        selected: 0,
        detail_id: None,
        detail_scroll_lines: 0,
        scroll_row: 0,
        scroll_position: 0.0,
        key: crate::config::key_name(cfg.key),
        pad: false,
    };
    let mut list_open = false;
    let mut retained_list = ui::RetainedList::default();
    let mut dirty = false;
    let mut was_focused = false;
    let mut last_frame_time = Instant::now();
    let mut prev_keys = [false; 11];
    let mut prev_pad = 0u16;
    #[cfg(feature = "ui-test")]
    let mut ui_test_chord_was_down = false;

    loop {
        let frame_elapsed = last_frame_time.elapsed().as_secs_f32();
        last_frame_time = Instant::now();
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        if game.is_null() || last_find.elapsed() > Duration::from_secs(3) {
            game = game_window();
            last_find = Instant::now();
        }

        let mut changed = false;
        // what the game reported
        while let Ok((id, pct)) = rx.try_recv() {
            if first_run && quiet_until.is_none() {
                quiet_until = Some(Instant::now() + Duration::from_secs(90));
            }
            let quiet = quiet_until.is_some_and(|t| Instant::now() < t);
            let aggregate_was_unlocked = pack.is_unlocked(&progress, pack::AGGREGATE_ID);
            let effect = progress::record_report(
                &mut progress,
                id,
                pct,
                if quiet { 0 } else { now() },
                !quiet,
            );
            changed |= effect.changed;
            if effect.newly_unlocked {
                log(&format!(
                    "unlocked {id}{}",
                    if quiet { " (import)" } else { "" }
                ));
                if effect.notify {
                    queue.push_back(ui::toast_snapshot(&pack, &progress, id));
                }
            }
            if !quiet && !aggregate_was_unlocked && pack.is_unlocked(&progress, pack::AGGREGATE_ID)
            {
                // This is the local presentation of Xbox Mythic, not a title-owned report ID.
                queue.push_back(ui::toast_snapshot(&pack, &progress, pack::AGGREGATE_ID));
                log("system aggregate reached; queued local Mythic toast");
            }
        }
        if changed {
            if let Err(e) = progress::save(&path, &progress) {
                log(&format!("could not save progress: {e}"));
            }
            dirty = true;
        }

        let rect = client(game);
        let focused = !game.is_null() && unsafe { GetForegroundWindow() } == game;
        let regained_focus = focused && !was_focused;
        was_focused = focused;

        // XInput buttons include Xbox pads and PlayStation pads exposed through Steam Input.
        let key = |vk: i32| unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000 != 0;
        #[cfg(feature = "ui-test")]
        {
            let chord_down = focused && key(0x11) && key(0x10) && key(0x7b);
            if chord_down && !ui_test_chord_was_down {
                // Queue a toast directly. This path does not call record_report or save progress.
                queue.push_back(ui::toast_snapshot(&pack, &progress, 13));
                log("ui-test toast queued for ID 13; progress was not modified");
            }
            ui_test_chord_was_down = chord_down;
        }
        let keys = [
            focused && key(cfg.key as i32),
            focused && key(0x21),
            focused && key(0x22),
            focused && key(0x09),
            focused && key(0x26),
            focused && key(0x28),
            focused && key(0x25),
            focused && key(0x27),
            focused && key(0x0d),
            focused && key(0x08), // Backspace: Escape is intentionally left to the game.
            focused && key(0x2e), // Delete: hide a revealed spoiler.
        ];
        // Establish a fresh input baseline after Alt+Tab or a focus change. A key held while
        // returning to the game must not produce an unexpected navigation/toggle edge.
        let pressed = |i: usize| !regained_focus && keys[i] && !prev_keys[i];
        let shift = focused && (key(0x10) || key(0xa0) || key(0xa1));
        let b = if focused { pad.buttons() } else { 0 };
        let down = |mask: u16| !regained_focus && b & mask == mask && prev_pad & mask != mask;
        let was_open = list_open;
        let toggle_chord = down(PAD_DOWN | PAD_LB | PAD_RB);
        let filter_chord = down(PAD_UP | PAD_LB | PAD_RB);
        if pressed(0) || toggle_chord {
            list_open = !list_open;
            if !list_open {
                st.detail_id = None;
            }
            dirty = true;
        }
        if list_open {
            if st.detail_id.is_some() {
                if pressed(9) || down(PAD_B) {
                    let rows = ui::entries(&progress, &pack, st.filter, st.expand_hidden);
                    dirty |= ui::close_details(&mut st, &rows);
                } else if pressed(10) || down(PAD_X) {
                    if let Some(id) = st.detail_id {
                        dirty |= ui::hide_spoiler(&mut st, &pack, &progress, id);
                    }
                } else if let Some(id) = st.detail_id {
                    let delta = if pressed(4) || down(PAD_UP) {
                        Some(-1isize)
                    } else if pressed(5) || down(PAD_DOWN) {
                        Some(1isize)
                    } else {
                        None
                    };
                    if let Some(delta) = delta {
                        let reveal = ui::is_revealed(&st, id) || pack.is_unlocked(&progress, id);
                        let max = ui::detail_scroll_max(lang, &pack, &progress, id, reveal);
                        st.detail_scroll_lines = st.detail_scroll_lines.min(max);
                        let next = if delta < 0 {
                            st.detail_scroll_lines.saturating_sub(1)
                        } else {
                            (st.detail_scroll_lines + 1).min(max)
                        };
                        if next != st.detail_scroll_lines {
                            st.detail_scroll_lines = next;
                            dirty = true;
                        }
                    }
                }
            } else if st.credits {
                if st.credits_legal {
                    if pressed(9) || down(PAD_B) {
                        st.credits_legal = false;
                        st.credits_scroll = 0;
                        dirty = true;
                    } else if pressed(3) || down(PAD_Y) || down(PAD_LB) || down(PAD_RB) {
                        if down(PAD_LB) || (pressed(3) && shift) {
                            ui::retreat_tab(&mut st);
                        } else {
                            ui::advance_tab(&mut st);
                        }
                        dirty = true;
                    } else {
                        let scale = rect.map_or(1.0, |r| {
                            let height = (r.bottom - r.top) as f32;
                            (((height / 1080.0) * cfg.scale).clamp(0.6, 2.0))
                                .min(height * 0.96 / ui::LIST_HEIGHT_AT_1X)
                        });
                        let max =
                            ui::license_scroll_max(lang, 1054.0 * scale, 679.0 * scale, scale);
                        let delta = if pressed(1) {
                            Some(-16isize)
                        } else if pressed(2) {
                            Some(16)
                        } else if pressed(4) || down(PAD_UP) {
                            Some(-3)
                        } else if pressed(5) || down(PAD_DOWN) {
                            Some(3)
                        } else {
                            None
                        };
                        if let Some(delta) = delta {
                            let next = (st.credits_scroll as isize + delta).clamp(0, max as isize)
                                as usize;
                            if next != st.credits_scroll {
                                st.credits_scroll = next;
                                dirty = true;
                            }
                        }
                    }
                } else if pressed(8) || down(PAD_A) {
                    st.credits_legal = true;
                    st.credits_scroll = 0;
                    dirty = true;
                } else if pressed(3) || down(PAD_Y) || down(PAD_RB) || down(PAD_LB) {
                    if down(PAD_LB) || (pressed(3) && shift) {
                        ui::retreat_tab(&mut st);
                    } else {
                        ui::advance_tab(&mut st);
                    }
                    dirty = true;
                } else if pressed(9) || down(PAD_B) {
                    list_open = false;
                    st.credits_legal = false;
                    dirty = true;
                }
            } else {
                let mut rows = ui::entries(&progress, &pack, st.filter, st.expand_hidden);
                let next_tab = !toggle_chord
                    && !filter_chord
                    && (down(PAD_RB) || (pressed(3) && !shift) || down(PAD_Y));
                let previous_tab =
                    !toggle_chord && !filter_chord && (down(PAD_LB) || (pressed(3) && shift));
                if next_tab || previous_tab {
                    if previous_tab {
                        ui::retreat_tab(&mut st);
                    } else {
                        ui::advance_tab(&mut st);
                    }
                    rows = ui::entries(&progress, &pack, st.filter, st.expand_hidden);
                    dirty = true;
                }
                let count = rows.len();
                let max_scroll = count.div_ceil(2).saturating_sub(ui::PER_COLUMN);
                st.scroll_row = st.scroll_row.min(max_scroll);
                if !toggle_chord
                    && !filter_chord
                    && (pressed(1) || down(PAD_LB))
                    && !previous_tab
                    && !next_tab
                    && st.scroll_row > 0
                {
                    st.scroll_row -= 1;
                    dirty = true;
                }
                if !toggle_chord
                    && !filter_chord
                    && (pressed(2) || down(PAD_RB))
                    && !previous_tab
                    && !next_tab
                    && st.scroll_row < max_scroll
                {
                    st.scroll_row += 1;
                    dirty = true;
                }
                st.selected = if count == 0 {
                    0
                } else {
                    st.selected.min(count - 1)
                };
                let movement = if toggle_chord || filter_chord {
                    None
                } else if pressed(4) || down(PAD_UP) {
                    Some(-2isize)
                } else if pressed(5) || down(PAD_DOWN) {
                    Some(2)
                } else if pressed(6) || down(PAD_LEFT) {
                    Some(-1)
                } else if pressed(7) || down(PAD_RIGHT) {
                    Some(1)
                } else {
                    None
                };
                if let Some(delta) = movement {
                    if count > 0 {
                        st.selected =
                            (st.selected as isize + delta).clamp(0, count as isize - 1) as usize;
                        dirty = true;
                    }
                }
                if count > 0 {
                    let selected_row = st.selected / 2;
                    if selected_row < st.scroll_row {
                        st.scroll_row = selected_row;
                        dirty = true;
                    } else if selected_row >= st.scroll_row + ui::PER_COLUMN {
                        st.scroll_row = (selected_row + 1 - ui::PER_COLUMN).min(max_scroll);
                        dirty = true;
                    }
                }
                if pressed(10) || down(PAD_X) {
                    if let Some(ui::ListEntry::Achievement(id)) = rows.get(st.selected).copied() {
                        if ui::hide_spoiler(&mut st, &pack, &progress, id) {
                            dirty = true;
                        }
                    }
                }
                if pressed(8) || down(PAD_A) {
                    let effect = ui::activate_selected(&mut st, &rows, &pack, &progress);
                    dirty |= effect != ui::SelectionEffect::None;
                }
                if pressed(9) || down(PAD_B) {
                    list_open = false;
                    st.detail_id = None;
                    dirty = true;
                }
                let target = st.scroll_row as f32;
                let next_position = ui::scroll_step(st.scroll_position, target, frame_elapsed);
                if next_position != st.scroll_position {
                    st.scroll_position = next_position;
                    dirty = true;
                }
            }
        }
        // the footer follows the device used last
        let pad_now = if b & !prev_pad != 0 {
            true
        } else if (0..keys.len()).any(pressed) {
            false
        } else {
            st.pad
        };
        if pad_now != st.pad {
            st.pad = pad_now;
            dirty |= list_open;
        }
        prev_keys = keys;
        prev_pad = b;

        // list
        match (list_open && focused, rect) {
            (true, Some(r)) if dirty => {
                let chh = (r.bottom - r.top) as f32;
                let s = ((chh / 1080.0) * cfg.scale)
                    .clamp(0.6, 2.0)
                    .min(chh * 0.96 / ui::LIST_HEIGHT_AT_1X);
                // icons first: the drawing borrows them
                for id in pack.all_ids(progress.items.keys().copied()) {
                    icons.get(&pack, id);
                }
                let cache = &icons.cache;
                let c = retained_list.render(
                    lang,
                    &pack,
                    &progress,
                    &|id| cache.get(&id).and_then(Option::as_ref),
                    &st,
                    s,
                );
                let x = r.left + (r.right - r.left - c.w as i32) / 2;
                let y = r.top + (r.bottom - r.top - c.h as i32) / 2;
                list_surface.present(list_win, c.bgra(), c.w, c.h, x, y, 255);
                dirty = false;
            }
            (true, Some(_)) => {}
            _ => {
                if list_open && !focused {
                    list_open = false;
                    st.detail_id = None;
                }
                if was_open || list_open {
                    list_surface.hide(list_win);
                    dirty = true;
                }
            }
        }

        // toast
        if toast.is_none() {
            if let (Some(snapshot), Some(r)) = (queue.front().copied(), rect) {
                queue.pop_front();
                let id = snapshot.id;
                let s = ((((r.bottom - r.top) as f32 / 1080.0) * cfg.scale).clamp(0.6, 2.0)) * 0.88;
                let w = i18n::words(lang);
                let (name, description, _) = ui::label(w, &pack, &progress, id, true);
                let icon = icons.get(&pack, id);
                let c = ui::toast_for_snapshot(w, &name, &description, icon, snapshot, s);
                toast = Some((c.bgra_owned(), c.w, c.h, Instant::now(), s));
                active_toast_id = Some(id);
                last_toast_present = None;
                if cfg.sound && cfg.sound_volume > 0.0 {
                    unsafe { PlaySoundW(sound.as_ptr(), std::ptr::null_mut(), 0x4 | 0x1 | 0x2) };
                }
            }
        }
        if let Some((px, w, h, t0, s)) = &toast {
            let t = t0.elapsed().as_secs_f32();
            let hold = cfg.toast_seconds;
            let a = if t < TOAST_IN {
                t / TOAST_IN
            } else if t < TOAST_IN + hold {
                1.0
            } else {
                1.0 - (t - TOAST_IN - hold) / TOAST_OUT
            };
            match rect {
                Some(r) if a > 0.0 => {
                    // ease out while rising in
                    let e = 1.0 - (1.0 - a.min(1.0)).powi(3);
                    let rise = ((1.0 - e) * 26.0 * s) as i32;
                    let x = r.left + (r.right - r.left - *w as i32) / 2;
                    let y = r.bottom - *h as i32 - ((r.bottom - r.top) as f32 * 0.06) as i32 + rise;
                    let alpha = (a.clamp(0.0, 1.0) * 255.0) as u8;
                    let frame = (active_toast_id.unwrap_or(u32::MAX), x, y, alpha);
                    if last_toast_present != Some(frame) {
                        toast_surface.present(toast_win, px, *w, *h, x, y, alpha);
                        last_toast_present = Some(frame);
                    }
                }
                _ => {
                    toast_surface.hide(toast_win);
                    toast = None;
                    active_toast_id = None;
                    last_toast_present = None;
                }
            }
        }

        std::thread::sleep(Duration::from_millis(if list_open || toast.is_some() {
            16
        } else {
            40
        }));
    }
}

/// Feeds a fake report for the isolated UI-test build only.
#[cfg(feature = "ui-test")]
pub fn inject(id: u32, pct: u32) {
    if let Some(tx) = TX.get() {
        let _ = tx.lock().map(|t| t.send((id, pct)));
    }
}

#[cfg(feature = "diagnostics")]
fn diagnostic_sink(rx: Receiver<(u32, u32)>, dir: PathBuf) {
    let path = dir.join("progress.txt");
    let mut progress = read_text(&path)
        .map(|t| Progress::from_text(&t))
        .unwrap_or_default();
    if !path.exists() {
        match progress::save(&path, &progress) {
            Ok(()) => log("scratch-progress-created"),
            Err(_) => log("scratch-progress-create-failed"),
        }
    }
    let mut dirty = false;
    let mut retry_at = Instant::now();
    loop {
        while let Ok((id, pct)) = rx.try_recv() {
            log(&format!(
                "achievement-report id={id} percent={}",
                pct.min(100)
            ));
            let effect = progress::record_report(&mut progress, id, pct, 0, false);
            dirty |= effect.changed;
            if effect.newly_unlocked {
                log(&format!("achievement-unlocked id={id} date=unknown"));
            }
        }
        if dirty && Instant::now() >= retry_at {
            match progress::save(&path, &progress) {
                Ok(()) => {
                    dirty = false;
                    log("scratch-progress-saved");
                }
                Err(_) => {
                    retry_at = Instant::now() + Duration::from_secs(5);
                    log("scratch-progress-save-failed; retrying");
                }
            }
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Initializes the mod after loader lock has been released.
pub fn start(hook: bool) {
    let diagnostic = cfg!(feature = "diagnostics");
    let ui_test = cfg!(feature = "ui-test");
    let (dir, _why) = if diagnostic {
        (
            local().join("larp").join("achievements-diagnostics"),
            "isolated diagnostic data",
        )
    } else if ui_test {
        (
            local().join("larp").join("achievements-ui-test"),
            "isolated UI-test data",
        )
    } else {
        let var = |k| std::env::var(k).ok();
        pick_dir(
            var("ACH_DIR").as_deref(),
            var("LARP_DATA_DIR").as_deref(),
            &local(),
        )
    };
    let _ = if diagnostic {
        std::fs::create_dir_all(&dir)
    } else {
        std::fs::create_dir_all(dir.join("icons"))
    };
    let log_file = if diagnostic {
        "diagnostics.log"
    } else {
        "achievements.log"
    };
    *LOG.lock().unwrap() = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(log_file))
        .ok();
    log(&format!(
        "GTA VI Achievements Enhanced {} — based on larp-achievements v{} by SumoNoir",
        crate::project::VERSION,
        crate::project::UPSTREAM_VERSION
    ));
    log(if diagnostic {
        "mode=diagnostic; no UI, input, audio, or migration"
    } else if ui_test {
        "mode=ui-test; no game hook or progress migration; fake toast hotkey enabled"
    } else {
        "data-directory-selected"
    });
    if !diagnostic && !ui_test {
        if migrate(&dir, &local()).is_some() {
            log("legacy-progress-migration-completed");
        }
    }
    let (tx, rx) = channel();
    let _ = TX.set(Mutex::new(tx.clone()));
    if hook && !ui_test {
        std::thread::spawn(move || crate::hook::install(tx, &log));
    }
    #[cfg(feature = "diagnostics")]
    std::thread::spawn(move || diagnostic_sink(rx, dir));
    #[cfg(not(feature = "diagnostics"))]
    std::thread::spawn(move || ui(rx, dir));
}

unsafe extern "system" fn initialize_after_loader(_: *mut c_void) -> u32 {
    start(true);
    0
}

#[no_mangle]
extern "system" fn DllMain(_h: *mut c_void, reason: u32, _r: *mut c_void) -> i32 {
    if reason == 1 {
        // The Mod Loader keeps mod DLLs loaded for process lifetime. Do no Rust, file, UI,
        // or thread-pool work under the loader lock; the worker begins after DllMain returns.
        unsafe {
            let thread = CreateThread(
                std::ptr::null_mut(),
                0,
                Some(initialize_after_loader),
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
            );
            if !thread.is_null() {
                CloseHandle(thread);
            }
        }
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_larp_data_dir_like_larp() {
        assert_eq!(env_path(None), None);
        for empty in ["", "   ", "\"\"", "\"  \"", " \" \" "] {
            assert_eq!(env_path(Some(empty)), None, "{empty:?}");
        }
        assert_eq!(
            env_path(Some(r#" "D:\Larp\data" "#)),
            Some(PathBuf::from(r"D:\Larp\data"))
        );
        assert_eq!(env_path(Some(r"..\data")), Some(PathBuf::from(r"..\data")));
    }

    #[test]
    fn picks_the_folder() {
        let local = Path::new(r"C:\Users\u\AppData\Local");
        assert_eq!(
            pick_dir(Some(r"C:\t"), Some(r"D:\Larp\data"), local),
            (PathBuf::from(r"C:\t"), "ACH_DIR")
        );
        assert_eq!(
            pick_dir(None, Some(r"D:\Larp\data"), local),
            (PathBuf::from(r"D:\Larp\data\achievements"), "LARP_DATA_DIR")
        );
        assert_eq!(
            pick_dir(None, Some(" \" \" "), local),
            (local.join(r"larp\achievements"), "LARP_DATA_DIR not set")
        );
        assert_eq!(
            pick_dir(None, None, local),
            (local.join(r"larp\achievements"), "LARP_DATA_DIR not set")
        );
    }

    #[test]
    fn moves_data_over_once() {
        let root = std::env::temp_dir().join(format!("ach-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (app, v1, new) = (
            root.join(r"larp\achievements"),
            root.join(r"victory\Achievements"),
            root.join(r"Larp\data\achievements"),
        );
        let put = |d: &Path, f: &str, t: &str| {
            std::fs::create_dir_all(d.join("icons")).unwrap();
            std::fs::write(d.join(f), t).unwrap();
        };
        // v1 only: it moves into the new folder
        put(&v1, "progress.txt", "v1");
        assert_eq!(migrate(&new, &root), Some(v1.clone()));
        assert_eq!(
            std::fs::read_to_string(new.join("progress.txt")).unwrap(),
            "v1"
        );
        // the new folder has progress now: nothing moves again
        put(&app, "progress.txt", "2.0");
        assert_eq!(migrate(&new, &root), None);
        // 2.0's folder wins over v1, settings and icons come along, the old files stay
        std::fs::remove_dir_all(&new).unwrap();
        put(&app, "config.ini", "key = F11");
        put(&app, r"icons\5.png", "png");
        assert_eq!(migrate(&new, &root), Some(app.clone()));
        assert_eq!(
            std::fs::read_to_string(new.join("progress.txt")).unwrap(),
            "2.0"
        );
        assert!(new.join("config.ini").exists() && new.join(r"icons\5.png").exists());
        assert!(app.join("progress.txt").exists());
        // the AppData folder itself never moves into itself
        assert_eq!(migrate(&app, &root), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
