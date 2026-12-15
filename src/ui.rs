//! What the player sees: the unlock toast and the achievements list, drawn onto a canvas.
//! Everything here is plain drawing, so it renders the same in the game and in previews.
mod criminal_profile;
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::hash::{Hash, Hasher};

// The mod's own look: night violet panels, gold for what is earned.
const PANEL_TOP: Rgba = Rgba::hex(0x191b24);
const PANEL_BOTTOM: Rgba = Rgba::hex(0x0e1017);
const CARD_TOP: Rgba = Rgba::hex(0x252935);
const CARD_BOTTOM: Rgba = Rgba::hex(0x1b1e29);
const CARD_DONE_TOP: Rgba = Rgba::hex(0x342e25);
const LINE: Rgba = Rgba(1.0, 1.0, 1.0, 0.07);
const GOLD: Rgba = Rgba::hex(0xf6cb72);
const GOLD_DEEP: Rgba = Rgba::hex(0xe59a40);
const VIOLET: Rgba = Rgba::hex(0x8b5cf6);
const WHITE: Rgba = Rgba::hex(0xf5f3fa);
const GREY: Rgba = Rgba::hex(0xb8becd);
const DIM: Rgba = Rgba::hex(0x9199ac);
const ZERO_PROGRESS: Rgba = Rgba::hex(0x9ba3b4);
const TRACK: Rgba = Rgba::hex(0x393f50);
const SHADOW: Rgba = Rgba(0.0, 0.0, 0.0, 0.55);

fn gold(x0: f32, y0: f32, x1: f32, y1: f32) -> Paint {
    Paint::Linear(GOLD, GOLD_DEEP, x0, y0, x1, y1)
}

/// The mod's emblem: a gold medal with a star. Also stands in for an achievement without an icon.
pub fn emblem(c: &mut Canvas, cx: f32, cy: f32, r: f32, lit: bool) {
    let (ring, star) = if lit {
        (
            gold(cx - r, cy - r, cx + r, cy + r),
            gold(cx, cy - r, cx, cy + r),
        )
    } else {
        (TRACK.into(), DIM.into())
    };
    c.circle(cx, cy, r, ring);
    c.circle(
        cx,
        cy,
        r * 0.82,
        Paint::Linear(
            Rgba::hex(0x2c2838),
            Rgba::hex(0x17151e),
            cx,
            cy - r,
            cx,
            cy + r,
        ),
    );
    star_shape(c, cx, cy + r * 0.03, r * 0.5, star);
}

fn star_shape(c: &mut Canvas, cx: f32, cy: f32, r: f32, paint: Paint) {
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            (cx + rr * a.sin(), cy - rr * a.cos())
        })
        .collect();
    polygon(c, &pts, paint);
}

/// A filled polygon, 4x4 supersampled.
fn polygon(c: &mut Canvas, pts: &[(f32, f32)], paint: Paint) {
    let inside = |x: f32, y: f32| {
        let mut odd = false;
        let mut j = pts.len() - 1;
        for i in 0..pts.len() {
            let (xi, yi) = pts[i];
            let (xj, yj) = pts[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                odd = !odd;
            }
            j = i;
        }
        odd
    };
    let x0 = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let x1 = pts.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let y0 = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let y1 = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    c.fill(x0, y0, x1, y1, paint, |px, py| {
        let mut n = 0;
        for sy in 0..4 {
            for sx in 0..4 {
                if inside(
                    px - 0.5 + (sx as f32 + 0.5) / 4.0,
                    py - 0.5 + (sy as f32 + 0.5) / 4.0,
                ) {
                    n += 1;
                }
            }
        }
        n as f32 / 16.0
    });
}

/// A padlock, for a hidden achievement that is still locked.
fn lock(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgba) {
    c.arc(cx, cy - s * 0.12, s * 0.3, s * 0.09, 1.0, col);
    c.rrect(
        cx - s * 0.36,
        cy - s * 0.1,
        s * 0.72,
        s * 0.52,
        s * 0.08,
        col,
    );
    c.circle(cx, cy + s * 0.12, s * 0.07, Rgba::hex(0x1b1e29));
}

fn check(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba) {
    let t = r * 0.26;
    c.line(
        cx - r * 0.42,
        cy + r * 0.02,
        cx - r * 0.1,
        cy + r * 0.34,
        t,
        col,
    );
    c.line(
        cx - r * 0.1,
        cy + r * 0.34,
        cx + r * 0.45,
        cy - r * 0.3,
        t,
        col,
    );
}

fn upper(s: &str) -> String {
    s.to_uppercase()
}

fn wrap_lines(text: &str, px: f32, weight: u16, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if line.is_empty() || crate::text::width(&candidate, px, weight) <= max_width {
                line = candidate;
            } else {
                lines.push(std::mem::take(&mut line));
                line = word.to_string();
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
    }
    lines
}

fn wrap_two_lines(text: &str, px: f32, weight: u16, max_width: f32) -> (String, Option<String>) {
    let lines = wrap_lines(text, px, weight, max_width);
    (
        lines.first().cloned().unwrap_or_default(),
        (lines.len() > 1).then(|| lines[1..].join(" ")),
    )
}

fn fitted_font_size(text: &str, max_width: f32, preferred: f32, minimum: f32, weight: u16) -> f32 {
    let mut size = preferred;
    while size > minimum && crate::text::width(text, size, weight) > max_width {
        size = (size - 0.5).max(minimum);
    }
    size
}

/// The unlock toast.
pub fn toast(
    w: &Words,
    name: &str,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    s: f32,
) -> Canvas {
    toast_with_score(w, name, icon, got, total, None, s)
}

/// Toast with the score for this achievement, when the pack supplies one.
pub fn toast_with_score(
    w: &Words,
    name: &str,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    score: Option<u16>,
    s: f32,
) -> Canvas {
    toast_with_details(w, name, None, icon, got, total, score, s)
}

/// Toast with the achievement description as well as its title and score.
pub fn toast_with_details(
    w: &Words,
    name: &str,
    description: Option<&str>,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    score: Option<u16>,
    s: f32,
) -> Canvas {
    toast_with_stats(w, name, description, icon, got, total, score, None, s)
}

pub fn toast_for_snapshot(
    w: &Words,
    name: &str,
    description: &str,
    icon: Option<&Image>,
    snapshot: ToastSnapshot,
    s: f32,
) -> Canvas {
    toast_with_stats(
        w,
        name,
        Some(description),
        icon,
        snapshot.unlocked,
        snapshot.total,
        snapshot.achievement_score,
        snapshot.total_score,
        s,
    )
}

pub fn toast_with_stats(
    w: &Words,
    name: &str,
    description: Option<&str>,
    icon: Option<&Image>,
    got: usize,
    total: usize,
    score: Option<u16>,
    total_score: Option<(u32, u32)>,
    s: f32,
) -> Canvas {
    let pad = 18.0 * s;
    let bw = 540.0 * s;
    let text_x_offset = 110.0 * s;
    let right = 88.0 * s;
    let tw = bw - text_x_offset - right;
    let title_px = 18.0 * s;
    let title_line_h = 20.0 * s;
    let title_lines = wrap_lines(name, title_px, 600, tw);
    let heading_h = 16.0 * s;
    let title_gap = 4.0 * s;
    let desc_lines = description
        .map(|description| wrap_lines(description, 10.5 * s, 400, tw))
        .unwrap_or_default();
    let desc_gap = if desc_lines.is_empty() { 0.0 } else { 4.0 * s };
    let desc_line_h = 13.5 * s;
    // Let long names/descriptions grow the toast instead of clipping or overlapping text.
    let content_h = 9.0 * s
        + heading_h
        + title_gap
        + title_lines.len().max(1) as f32 * title_line_h
        + desc_gap
        + desc_lines.len() as f32 * desc_line_h
        + 10.0 * s;
    let bh = content_h.max(104.0 * s);
    let mut c = Canvas::new(
        (bw + pad * 2.0).ceil() as usize,
        (bh + pad * 2.0).ceil() as usize,
    );
    let (x, y) = (pad, pad);
    c.shadow(x, y + 4.0 * s, bw, bh, bh / 2.0, 14.0 * s, SHADOW);
    c.rrect(
        x,
        y,
        bw,
        bh,
        bh / 2.0,
        Paint::Linear(PANEL_TOP.a(0.97), PANEL_BOTTOM.a(0.97), x, y, x, y + bh),
    );
    c.rrect_line(x, y, bw, bh, bh / 2.0, 1.2 * s, LINE);
    // Keep the square illustration intact; the old circular crop removed its corners.
    let icon_size = 78.0 * s;
    let (ix, iy) = (x + 14.0 * s, y + (bh - icon_size) / 2.0);
    let (icx, icy, ir) = (ix + icon_size / 2.0, iy + icon_size / 2.0, icon_size / 2.0);
    c.rrect(
        ix - 3.0 * s,
        iy - 3.0 * s,
        icon_size + 6.0 * s,
        icon_size + 6.0 * s,
        14.0 * s,
        gold(ix, iy, ix + icon_size, iy + icon_size),
    );
    match icon {
        Some(img) => {
            c.rrect(ix, iy, icon_size, icon_size, 11.0 * s, PANEL_BOTTOM);
            c.image(img, ix, iy, icon_size, 11.0 * s, false);
        }
        None => emblem(&mut c, icx, icy, ir, true),
    }
    let tx = x + text_x_offset;
    let heading = match score {
        Some(score) => format!("{}  ·  {score} G", upper(w.unlocked_toast)),
        None => upper(w.unlocked_toast),
    };
    c.text(
        &heading,
        tx,
        y + 9.0 * s,
        tw,
        18.0 * s,
        12.5 * s,
        700,
        GOLD,
        Align::Left,
    );
    let title_y = y + 9.0 * s + heading_h + title_gap;
    for (i, line) in title_lines.iter().enumerate() {
        c.text(
            line,
            tx,
            title_y + i as f32 * title_line_h,
            tw,
            title_line_h,
            title_px,
            600,
            WHITE,
            Align::Left,
        );
    }
    if !desc_lines.is_empty() {
        let desc_y = title_y + title_lines.len().max(1) as f32 * title_line_h + desc_gap;
        for (i, line) in desc_lines.iter().enumerate() {
            c.text(
                line,
                tx,
                desc_y + i as f32 * desc_line_h,
                tw,
                desc_line_h,
                10.5 * s,
                400,
                Rgba::hex(0xb9b5c2),
                Align::Left,
            );
        }
    }
    if total > 0 {
        let cx = x + bw - right / 2.0 - 14.0 * s;
        let cy = y + bh / 2.0;
        let r = 27.0 * s;
        c.arc(cx, cy, r, 4.0 * s, 1.0, TRACK);
        c.arc(
            cx,
            cy,
            r,
            4.0 * s,
            got as f32 / total as f32,
            gold(cx - r, cy, cx + r, cy),
        );
        c.text(
            &format!("{got}"),
            cx - r,
            cy - 15.0 * s,
            r * 2.0,
            20.0 * s,
            15.5 * s,
            700,
            WHITE,
            Align::Center,
        );
        c.text(
            &format!("/{total}"),
            cx - r,
            cy + 1.0 * s,
            r * 2.0,
            14.0 * s,
            11.0 * s,
            600,
            GREY,
            Align::Center,
        );
        if let Some((score, maximum)) = total_score {
            c.text(
                &format!("{score}/{maximum} G"),
                cx - right / 2.0,
                y + bh - 22.0 * s,
                right,
                12.0 * s,
                9.5 * s,
                600,
                GREY,
                Align::Center,
            );
        }
    }
    c
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Filter {
    All,
    Unlocked,
    Locked,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilterCounts {
    pub all: usize,
    pub unlocked: usize,
    pub locked: usize,
}

pub fn filter_counts(p: &Progress, pack: &Pack) -> FilterCounts {
    let ids = pack.all_ids(p.items.keys().copied());
    let unlocked = ids.iter().filter(|&&id| pack.is_unlocked(p, id)).count();
    FilterCounts {
        all: ids.len(),
        unlocked,
        locked: ids.len().saturating_sub(unlocked),
    }
}

impl Filter {
    pub fn next(self) -> Filter {
        match self {
            Filter::All => Filter::Unlocked,
            Filter::Unlocked => Filter::Locked,
            Filter::Locked => Filter::All,
        }
    }
}

pub const PER_COLUMN: usize = 8;
/// Maximum list-canvas height, including its shadow margin, at scale 1.0.
pub const LIST_HEIGHT_AT_1X: f32 = 1014.0;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ListEntry {
    Achievement(u32),
    HiddenGroup { remaining: usize },
}

/// The ids the list shows under `filter`: unlocked first by unlock time is not what a
/// checklist wants, so the pack's order is kept.
pub fn visible(p: &Progress, pack: &Pack, filter: Filter) -> Vec<u32> {
    pack.all_ids(p.items.keys().copied())
        .into_iter()
        .filter(|id| match filter {
            Filter::All => true,
            Filter::Unlocked => pack.is_unlocked(p, *id),
            Filter::Locked => !pack.is_unlocked(p, *id),
        })
        .collect()
}

/// Entries for the list. Unlocked secrets are ordinary achievements. In All/Locked, still-locked
/// secrets appear only inside the collapsed group at the end of the list.
pub fn entries(p: &Progress, pack: &Pack, filter: Filter, expand_hidden: bool) -> Vec<ListEntry> {
    let ids = pack.all_ids(p.items.keys().copied());
    let mut out = Vec::with_capacity(ids.len());
    let mut locked_secrets = Vec::new();
    for id in ids {
        let unlocked = pack.is_unlocked(p, id);
        let secret = pack.is_hidden(id) && !unlocked;
        let matches = match filter {
            Filter::All => true,
            Filter::Unlocked => unlocked,
            Filter::Locked => !unlocked,
        };
        if !matches {
            continue;
        }
        if secret {
            locked_secrets.push(id);
        } else if matches {
            out.push(ListEntry::Achievement(id));
        }
    }
    if !locked_secrets.is_empty() {
        out.push(ListEntry::HiddenGroup {
            remaining: locked_secrets.len(),
        });
        if expand_hidden {
            out.extend(locked_secrets.into_iter().map(ListEntry::Achievement));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionEffect {
    None,
    Expanded,
    Collapsed,
    Revealed(u32),
    OpenedDetails(u32),
}

/// Immutable summary captured when a genuine unlock is accepted, so a FIFO toast queue shows
/// the count and score after each event rather than the final state of an entire drained batch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToastSnapshot {
    pub id: u32,
    pub unlocked: usize,
    pub total: usize,
    pub achievement_score: Option<u16>,
    pub total_score: Option<(u32, u32)>,
}

pub fn toast_snapshot(pack: &Pack, progress: &Progress, id: u32) -> ToastSnapshot {
    let ids = pack.all_ids(progress.items.keys().copied());
    let has_complete_scores = !ids.is_empty() && ids.iter().all(|&id| pack.score(id).is_some());
    ToastSnapshot {
        id,
        unlocked: pack.unlocked_among(&ids, progress),
        total: ids.len(),
        achievement_score: pack.score(id),
        total_score: has_complete_scores
            .then(|| (pack.score_unlocked(&ids, progress), pack.score_total(&ids))),
    }
}

pub fn activate_selected(
    st: &mut ListState,
    rows: &[ListEntry],
    pack: &Pack,
    progress: &Progress,
) -> SelectionEffect {
    match rows.get(st.selected).copied() {
        Some(ListEntry::HiddenGroup { .. }) => {
            st.expand_hidden = !st.expand_hidden;
            if st.expand_hidden {
                SelectionEffect::Expanded
            } else {
                SelectionEffect::Collapsed
            }
        }
        Some(ListEntry::Achievement(id)) => {
            let masked =
                pack.is_hidden(id) && !pack.is_unlocked(progress, id) && !is_revealed(st, id);
            if masked {
                st.concealed_hidden.remove(&id);
                st.revealed_hidden.insert(id);
                SelectionEffect::Revealed(id)
            } else {
                st.detail_id = Some(id);
                st.detail_scroll_lines = 0;
                SelectionEffect::OpenedDetails(id)
            }
        }
        None => SelectionEffect::None,
    }
}

pub fn is_revealed(st: &ListState, id: u32) -> bool {
    st.revealed_hidden.contains(&id) || (st.reveal_hidden && !st.concealed_hidden.contains(&id))
}

pub fn can_hide_spoiler(st: &ListState, pack: &Pack, progress: &Progress, id: u32) -> bool {
    is_revealed(st, id) && pack.is_hidden(id) && !pack.is_unlocked(progress, id)
}

pub fn hide_spoiler(st: &mut ListState, pack: &Pack, progress: &Progress, id: u32) -> bool {
    if !can_hide_spoiler(st, pack, progress, id) {
        return false;
    }
    if st.reveal_hidden {
        st.concealed_hidden.insert(id);
    } else {
        st.revealed_hidden.remove(&id);
    }
    if st.detail_id == Some(id) {
        st.detail_id = None;
        st.detail_scroll_lines = 0;
    }
    true
}

pub fn close_details(st: &mut ListState, rows: &[ListEntry]) -> bool {
    let Some(id) = st.detail_id.take() else {
        return false;
    };
    st.detail_scroll_lines = 0;
    if let Some(index) = rows
        .iter()
        .position(|entry| *entry == ListEntry::Achievement(id))
    {
        st.selected = index;
    } else {
        st.selected = st.selected.min(rows.len().saturating_sub(1));
    }
    true
}

pub struct ListState {
    pub filter: Filter,
    /// The About page is a view, not an achievement filter.
    pub credits: bool,
    /// Live 100% checklist page, separate from achievement filters.
    pub completion: bool,
    /// Player-facing save statistics page.
    pub statistics: bool,
    pub statistics_owner: crate::game_stats::Owner,
    pub statistics_category: crate::game_stats::Category,
    pub statistics_scroll: usize,
    pub save_statistics: Option<std::sync::Arc<crate::game_stats::Snapshot>>,
    pub game_stats: crate::stats::Snapshot,
    pub credits_legal: bool,
    pub credits_scroll: usize,
    pub reveal_hidden: bool,
    pub expand_hidden: bool,
    pub revealed_hidden: BTreeSet<u32>,
    pub concealed_hidden: BTreeSet<u32>,
    /// Focused item index in the filtered list.
    pub selected: usize,
    /// The selected achievement shown in the modal detail view.
    pub detail_id: Option<u32>,
    /// First wrapped description line shown in the detail modal.
    pub detail_scroll_lines: usize,
    /// Top row target and interpolated position for one-row scrolling.
    pub scroll_row: usize,
    pub scroll_position: f32,
    /// Name of the key that closes the list, for the hint.
    pub key: String,
    /// The gamepad was used last: the footer shows its buttons.
    pub pad: bool,
    /// Explicit PlayStation glyph preference; `auto` falls back to Xbox under XInput.
    pub pad_ps: bool,
    /// Configured controller shortcut shown in the footer.
    pub controller_toggle: u16,
    /// Most recently modified valid save file on disk; never used as live game statistics.
    pub latest_save: Option<crate::saves::LatestSave>,
    /// A one-shot background lookup is active for the selected Game Completion page.
    pub latest_save_pending: bool,
    /// At least one on-demand save lookup has completed this session.
    pub latest_save_checked: bool,
}

fn controller_toggle_hint(st: &ListState) -> String {
    crate::config::controller_chord_name(st.controller_toggle)
        .split(" + ")
        .map(|name| match (st.pad_ps, name) {
            (true, "LB") => "L1",
            (true, "RB") => "R1",
            (true, "View") => "Share",
            (true, "Start") => "Options",
            (true, "A") => "Cross",
            (true, "B") => "Circle",
            (true, "X") => "Square",
            (true, "Y") => "Triangle",
            (_, "D-pad Up") => "↑",
            (_, "D-pad Down") => "↓",
            (_, "D-pad Left") => "←",
            (_, "D-pad Right") => "→",
            (_, other) => other,
        })
        .collect::<Vec<_>>()
        .join(" + ")
}

fn hidden_group_description(lang: Lang, pad: bool, pad_ps: bool, expanded: bool) -> String {
    let d = i18n::detail_words(lang);
    let key = if !pad {
        "Enter"
    } else if pad_ps {
        "Cross"
    } else {
        "A"
    };
    let action = if expanded {
        d.action_collapse
    } else {
        d.action_expand
    };
    format!("{key} — {action}")
}

/// Exponential scroll easing based on elapsed time, so slower render frames do not slow the
/// animation and faster frames do not accelerate it.
pub fn scroll_step(current: f32, target: f32, elapsed_seconds: f32) -> f32 {
    let remaining = target - current;
    let factor = 1.0 - (-20.5 * elapsed_seconds.max(0.0)).exp();
    let next = current + remaining * factor;
    if (target - next).abs() < 0.04 {
        target
    } else {
        next
    }
}

pub fn cycle_filter(st: &mut ListState) {
    st.filter = st.filter.next();
    st.scroll_row = 0;
    st.scroll_position = 0.0;
    st.selected = 0;
}

pub fn advance_tab(st: &mut ListState) {
    change_tab(st, 1);
}

pub fn retreat_tab(st: &mut ListState) {
    change_tab(st, 3);
}

fn change_tab(st: &mut ListState, step: usize) {
    let current = if st.statistics {
        1
    } else if st.completion {
        2
    } else if st.credits {
        3
    } else {
        0
    };
    let next = (current + step) % 4;
    st.statistics = next == 1;
    st.completion = next == 2;
    st.credits = next == 3;
    st.credits_legal = false;
    st.credits_scroll = 0;
    st.statistics_scroll = 0;
    st.scroll_row = 0;
    st.scroll_position = 0.0;
    st.selected = 0;
}

/// The name and description shown for `id`, keeping hidden ones secret while locked.
pub fn label(
    w: &Words,
    pack: &Pack,
    p: &Progress,
    id: u32,
    reveal: bool,
) -> (String, String, bool) {
    let secret = pack.is_hidden(id) && !pack.is_unlocked(p, id) && !reveal;
    if secret {
        return (w.hidden_name.into(), w.hidden_desc.into(), true);
    }
    let name = pack
        .name(id)
        .map(str::to_string)
        .unwrap_or_else(|| i18n::fill(w.numbered, id, ""));
    (name, pack.description(id).unwrap_or("").to_string(), false)
}

fn detail_description(
    lang: Lang,
    pack: &Pack,
    progress: &Progress,
    id: u32,
    reveal: bool,
) -> String {
    let (_, mut description, _) = label(i18n::words(lang), pack, progress, id, reveal);
    if id == crate::pack::AGGREGATE_ID {
        if let Some(aggregate) = &pack.aggregate {
            if !aggregate.condition_note.is_empty() {
                description.push_str("\n\n");
                description.push_str(&aggregate.condition_note);
            }
        }
    }
    description
}

struct DetailGeometry {
    mw: f32,
    mh: f32,
    mx: f32,
    my: f32,
    icon_size: f32,
    ix: f32,
    iy: f32,
    text_x: f32,
    text_w: f32,
    name_lines: Vec<String>,
    name_y: f32,
    info_y: f32,
    progress_y: f32,
    bar_y: f32,
    condition_y: f32,
    desc_top: f32,
    desc_lines: Vec<String>,
    line_h: f32,
    visible_lines: usize,
    date_y: f32,
    secret_y: f32,
}

fn detail_geometry(
    lang: Lang,
    pack: &Pack,
    progress: &Progress,
    id: u32,
    reveal: bool,
    x0: f32,
    y0: f32,
    bw: f32,
    bh: f32,
    s: f32,
) -> DetailGeometry {
    let mw = bw * 0.62;
    let max_mh = (bh - 120.0 * s).min(640.0 * s);
    let mx = x0 + (bw - mw) / 2.0;
    let icon_size = 130.0 * s;
    let ix = mx + 24.0 * s;
    let iy = y0 + 20.0 * s + 64.0 * s;
    let text_x = ix + icon_size + 22.0 * s;
    let text_w = (mx + mw - 24.0 * s - text_x).max(1.0);
    let name = label(i18n::words(lang), pack, progress, id, reveal).0;
    let description = detail_description(lang, pack, progress, id, reveal);
    let name_lines = wrap_lines(&name, 20.0 * s, 650, text_w)
        .into_iter()
        .take(6)
        .collect::<Vec<_>>();
    let name_lines = if name_lines.is_empty() {
        vec![String::new()]
    } else {
        name_lines
    };
    let name_y = y0 + 20.0 * s + 62.0 * s;
    let info_y = name_y + name_lines.len() as f32 * 24.0 * s + 7.0 * s;
    let progress_y = info_y + 25.0 * s;
    let bar_y = progress_y + 20.0 * s;
    let condition_y = bar_y + 17.0 * s;
    let desc_top = condition_y + 20.0 * s;
    let line_h = 18.0 * s;
    let desc_lines = wrap_lines(&description, 14.0 * s, 400, text_w);
    let unlocked = pack.is_unlocked(progress, id);
    let entry = progress.get(id);
    let date_h = if unlocked {
        if entry.unlocked_at > 0 {
            48.0 * s
        } else {
            18.0 * s
        }
    } else {
        0.0
    };
    let secret_h = if pack.is_hidden(id) { 17.0 * s } else { 0.0 };
    let date_gap = if date_h > 0.0 { 8.0 * s } else { 0.0 };
    let secret_gap = if secret_h > 0.0 { 7.0 * s } else { 0.0 };
    let bottom_pad = 18.0 * s;
    let fixed_after_desc = date_gap + date_h + secret_gap + secret_h + bottom_pad;
    let max_visible = ((max_mh - (desc_top - y0) - fixed_after_desc) / line_h)
        .floor()
        .max(1.0) as usize;
    let visible_lines = desc_lines.len().max(1).min(max_visible);
    let desc_bottom = desc_top + visible_lines as f32 * line_h;
    let date_y = desc_bottom + date_gap;
    let secret_y = date_y + date_h + secret_gap;
    let content_bottom = secret_y + secret_h + bottom_pad;
    let icon_bottom = iy - (y0 + 20.0 * s) + icon_size + bottom_pad;
    let mh = (content_bottom - y0)
        .max(icon_bottom)
        .max(236.0 * s)
        .min(max_mh);
    let my = y0 + (bh - mh) / 2.0;
    // Positions below are relative to the modal's top, then translated here.
    let delta = my - (y0 + 20.0 * s);
    DetailGeometry {
        mw,
        mh,
        mx,
        my,
        icon_size,
        ix,
        iy: iy + delta,
        text_x,
        text_w,
        name_lines,
        name_y: name_y + delta,
        info_y: info_y + delta,
        progress_y: progress_y + delta,
        bar_y: bar_y + delta,
        condition_y: condition_y + delta,
        desc_top: desc_top + delta,
        desc_lines,
        line_h,
        visible_lines,
        date_y: date_y + delta,
        secret_y: secret_y + delta,
    }
}

/// Maximum wrapped-description scroll offset for the compact modal at the normal UI scale.
pub fn detail_scroll_max(
    lang: Lang,
    pack: &Pack,
    progress: &Progress,
    id: u32,
    reveal: bool,
) -> usize {
    let g = detail_geometry(
        lang, pack, progress, id, reveal, 0.0, 0.0, 1134.0, 974.0, 1.0,
    );
    g.desc_lines.len().saturating_sub(g.visible_lines)
}

fn detail_status(
    words: &i18n::DetailWords,
    unlocked: bool,
    percent: u8,
    masked_secret: bool,
) -> &'static str {
    if unlocked {
        words.unlocked
    } else if masked_secret {
        words.secret
    } else if percent > 0 {
        words.in_progress
    } else {
        words.locked
    }
}

fn detail_panel(
    c: &mut Canvas,
    lang: Lang,
    pack: &Pack,
    progress: &Progress,
    id: u32,
    icon: Option<&Image>,
    reveal: bool,
    detail_scroll_lines: usize,
    x0: f32,
    y0: f32,
    bw: f32,
    bh: f32,
    s: f32,
) {
    let d = i18n::detail_words(lang);
    let veil = Rgba(0.012, 0.012, 0.02, 0.46);
    c.rrect(
        x0 + 2.0 * s,
        y0 + 2.0 * s,
        bw - 4.0 * s,
        bh - 4.0 * s,
        20.0 * s,
        veil,
    );
    let g = detail_geometry(lang, pack, progress, id, reveal, x0, y0, bw, bh, s);
    let mw = g.mw;
    let mh = g.mh;
    let (mx, my) = (g.mx, g.my);
    c.shadow(mx, my + 5.0 * s, mw, mh, 18.0 * s, 16.0 * s, SHADOW);
    c.rrect(
        mx,
        my,
        mw,
        mh,
        18.0 * s,
        Paint::Linear(PANEL_TOP, PANEL_BOTTOM, mx, my, mx, my + mh),
    );
    c.rrect_line(mx, my, mw, mh, 18.0 * s, 1.4 * s, GOLD.a(0.55));
    c.text(
        d.details_title,
        mx + 24.0 * s,
        my + 13.0 * s,
        mw - 48.0 * s,
        26.0 * s,
        17.0 * s,
        700,
        GOLD,
        Align::Left,
    );
    c.rrect(
        mx + 24.0 * s,
        my + 45.0 * s,
        mw - 48.0 * s,
        1.0 * s,
        0.5 * s,
        LINE,
    );

    let icon_size = g.icon_size;
    let (ix, iy) = (g.ix, g.iy);
    if let Some(img) = icon {
        c.rrect(
            ix - 3.0 * s,
            iy - 3.0 * s,
            icon_size + 6.0 * s,
            icon_size + 6.0 * s,
            18.0 * s,
            gold(ix, iy, ix + icon_size, iy + icon_size),
        );
        c.image(img, ix, iy, icon_size, 15.0 * s, false);
    } else {
        emblem(
            c,
            ix + icon_size / 2.0,
            iy + icon_size / 2.0,
            icon_size / 2.0,
            pack.is_unlocked(progress, id),
        );
    }

    let text_x = g.text_x;
    let text_w = g.text_w;
    for (i, line) in g.name_lines.iter().enumerate() {
        c.text(
            line,
            text_x,
            g.name_y + i as f32 * 24.0 * s,
            text_w,
            24.0 * s,
            20.0 * s,
            650,
            WHITE,
            Align::Left,
        );
    }

    let unlocked = pack.is_unlocked(progress, id);
    let percent = pack.percent(progress, id).min(100);
    let secret = pack.is_hidden(id);
    let status = detail_status(&d, unlocked, percent, secret && !reveal && !unlocked);
    let info_y = g.info_y;
    c.text(
        &format!("{}: {status}", d.status),
        text_x,
        info_y,
        text_w * 0.58,
        22.0 * s,
        14.0 * s,
        600,
        if unlocked { GOLD } else { Rgba::hex(0xe4e0ea) },
        Align::Left,
    );
    let score = pack.score(id);
    if let Some(score) = score {
        c.text(
            &format!("{}: {score} G", d.score),
            text_x + text_w * 0.6,
            info_y,
            text_w * 0.4,
            22.0 * s,
            14.0 * s,
            600,
            GOLD.a(0.92),
            Align::Right,
        );
    }
    let progress_y = g.progress_y;
    let progress_text = achievement_progress_text(id, percent, lang).map_or_else(
        || format!("{}: {percent}%", d.progress),
        |count| format!("{}: {percent}% · {count}", d.progress),
    );
    c.text(
        &progress_text,
        text_x,
        progress_y,
        text_w,
        19.0 * s,
        13.0 * s,
        500,
        Rgba::hex(0xd0ccd5),
        Align::Left,
    );
    let bar_y = g.bar_y;
    c.rrect(text_x, bar_y, text_w, 6.0 * s, 3.0 * s, TRACK);
    if percent > 0 {
        let fill = (text_w * percent as f32 / 100.0).max(4.0 * s);
        c.rrect(
            text_x,
            bar_y,
            fill,
            6.0 * s,
            3.0 * s,
            gold(text_x, bar_y, text_x + text_w, bar_y),
        );
    }

    let desc_y = g.condition_y;
    c.text(
        d.unlock_condition,
        text_x,
        desc_y,
        text_w,
        20.0 * s,
        13.0 * s,
        650,
        GOLD.a(0.85),
        Align::Left,
    );
    let desc_top = g.desc_top;
    let first_line = detail_scroll_lines.min(g.desc_lines.len().saturating_sub(g.visible_lines));
    c.clip_rect(text_x, desc_top, text_w, g.visible_lines as f32 * g.line_h);
    for (i, line) in g
        .desc_lines
        .iter()
        .skip(first_line)
        .take(g.visible_lines)
        .enumerate()
    {
        c.text(
            line,
            text_x,
            desc_top + i as f32 * g.line_h,
            text_w,
            g.line_h,
            14.0 * s,
            400,
            Rgba::hex(0xc8c4ce),
            Align::Left,
        );
    }
    c.clear_clip();
    let max_scroll = g.desc_lines.len().saturating_sub(g.visible_lines);
    if max_scroll > 0 {
        let range = format!(
            "{}–{} / {}",
            first_line + 1,
            (first_line + g.visible_lines).min(g.desc_lines.len()),
            g.desc_lines.len()
        );
        c.text(
            &range,
            mx + mw - 98.0 * s,
            desc_y,
            74.0 * s,
            20.0 * s,
            10.5 * s,
            500,
            DIM,
            Align::Right,
        );
    }

    let entry = progress.get(id);
    if unlocked {
        if entry.unlocked_at > 0 {
            c.text(
                d.first_detected,
                text_x,
                g.date_y,
                text_w,
                18.0 * s,
                12.0 * s,
                600,
                Rgba::hex(0xd7d1dc),
                Align::Left,
            );
            c.text(
                &i18n::date_time_local(lang, entry.unlocked_at),
                text_x,
                g.date_y + 16.0 * s,
                text_w,
                17.0 * s,
                11.5 * s,
                400,
                GREY,
                Align::Left,
            );
            c.text(
                d.detected_time_note,
                text_x,
                g.date_y + 32.0 * s,
                text_w,
                17.0 * s,
                10.5 * s,
                400,
                DIM,
                Align::Left,
            );
        } else {
            c.text(
                d.date_unknown,
                text_x,
                g.date_y,
                text_w,
                20.0 * s,
                12.0 * s,
                500,
                GREY,
                Align::Left,
            );
        }
    }
    if secret {
        c.rrect(
            text_x,
            g.secret_y + 2.0 * s,
            3.0 * s,
            10.0 * s,
            1.5 * s,
            GOLD,
        );
        c.text(
            d.originally_secret,
            text_x + 9.0 * s,
            g.secret_y - 1.0 * s,
            text_w - 9.0 * s,
            18.0 * s,
            11.5 * s,
            600,
            GOLD.a(0.88),
            Align::Left,
        );
    }
}

fn about_card_height(lines: &[&str], w: f32, s: f32) -> f32 {
    let text_w = w - 34.0 * s;
    let line_count: usize = lines
        .iter()
        .map(|line| wrap_lines(line, 15.0 * s, 400, text_w).len().max(1))
        .sum();
    56.0 * s + line_count as f32 * 23.0 * s + lines.len() as f32 * 7.0 * s
}

fn about_card(
    c: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    title: &str,
    lines: &[&str],
    emphasize_first: bool,
    s: f32,
) {
    c.rrect(
        x,
        y,
        w,
        h,
        14.0 * s,
        Paint::Linear(CARD_TOP, CARD_BOTTOM, x, y, x, y + h),
    );
    c.rrect_line(x, y, w, h, 14.0 * s, 1.0 * s, LINE);
    c.rrect(x + 16.0 * s, y + 15.0 * s, 3.0 * s, 15.0 * s, 1.5 * s, GOLD);
    c.text(
        title,
        x + 27.0 * s,
        y + 10.0 * s,
        w - 42.0 * s,
        25.0 * s,
        15.0 * s,
        700,
        GOLD,
        Align::Left,
    );
    let text_x = x + 17.0 * s;
    let text_w = w - 34.0 * s;
    c.clip_rect(text_x, y + 38.0 * s, text_w, (h - 41.0 * s).max(0.0));
    let mut cy = y + 39.0 * s;
    for (index, paragraph) in lines.iter().enumerate() {
        let highlight = emphasize_first && index == 0;
        let font_size = if highlight { 17.0 } else { 15.0 } * s;
        let line_height = if highlight { 24.0 } else { 22.0 } * s;
        let wrapped = wrap_lines(paragraph, font_size, 400, text_w);
        let color = if highlight {
            WHITE
        } else {
            Rgba::hex(0xd2ced8)
        };
        for line in wrapped {
            c.text(
                &line,
                text_x,
                cy,
                text_w,
                line_height,
                font_size,
                if highlight { 700 } else { 400 },
                color,
                Align::Left,
            );
            cy += line_height;
        }
        cy += 5.0 * s;
    }
    c.clear_clip();
}

fn license_text() -> String {
    format!(
        "{}\n\n{}",
        crate::project::MIT_LICENSE,
        crate::project::THIRD_PARTY_NOTICES
    )
}

fn license_lines(width: f32, s: f32) -> Vec<String> {
    wrap_lines(&license_text(), 11.5 * s, 400, width)
}

pub fn license_scroll_max(_lang: Lang, width: f32, height: f32, s: f32) -> usize {
    let lines = license_lines(width, s);
    let visible = (height / (15.0 * s)).floor().max(1.0) as usize;
    lines.len().saturating_sub(visible)
}

fn credits_page(c: &mut Canvas, lang: Lang, x: f32, y: f32, w: f32, _h: f32, s: f32) {
    let t = crate::project::credits(lang);
    let version = format!(
        "{} {}",
        t.version,
        crate::project::VERSION.trim_start_matches('v')
    );
    let hero_h = 108.0 * s;
    let gap = 10.0 * s;
    let half = (w - gap) / 2.0;
    let developer_h = about_card_height(&t.developer_lines, half, s);
    let original_h = about_card_height(&[t.original_line], half, s);
    let first_row_h = developer_h.max(original_h);
    let sources_h = about_card_height(&t.sources_lines, w, s);
    let footer_h = 64.0 * s;
    let hero_y = y;

    c.rrect(
        x,
        hero_y,
        w,
        hero_h,
        15.0 * s,
        Paint::Linear(
            CARD_DONE_TOP,
            CARD_BOTTOM,
            x,
            hero_y,
            x + w,
            hero_y + hero_h,
        ),
    );
    c.rrect_line(x, hero_y, w, hero_h, 15.0 * s, 1.0 * s, GOLD.a(0.28));
    let logo_x = x + 17.0 * s;
    let logo_y = hero_y + 21.0 * s;
    if let Some(logo) = crate::icons::project_logo() {
        c.image(logo, logo_x, logo_y, 66.0 * s, 0.0, false);
    } else {
        emblem(c, logo_x + 33.0 * s, logo_y + 33.0 * s, 30.0 * s, true);
    }

    let title_x = x + 96.0 * s;
    c.text(
        t.project,
        title_x,
        hero_y + 8.0 * s,
        w - (title_x - x) - 145.0 * s,
        30.0 * s,
        21.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    c.text(
        t.slogan,
        title_x,
        hero_y + 39.0 * s,
        w - (title_x - x) - 24.0 * s,
        19.0 * s,
        14.0 * s,
        600,
        GOLD,
        Align::Left,
    );
    c.text(
        t.subtitle,
        title_x,
        hero_y + 63.0 * s,
        w - (title_x - x) - 24.0 * s,
        18.0 * s,
        12.5 * s,
        400,
        GREY,
        Align::Left,
    );
    let version_w = crate::text::width(&version, 12.0 * s, 600) + 22.0 * s;
    c.rrect(
        x + w - version_w - 16.0 * s,
        hero_y + 10.0 * s,
        version_w,
        25.0 * s,
        12.5 * s,
        GOLD.a(0.16),
    );
    c.text(
        &version,
        x + w - version_w - 16.0 * s,
        hero_y + 10.0 * s,
        version_w,
        25.0 * s,
        12.0 * s,
        600,
        GOLD,
        Align::Center,
    );

    let row_y = hero_y + hero_h + gap;
    about_card(
        c,
        x,
        row_y,
        half,
        first_row_h,
        t.developer_title,
        &t.developer_lines,
        true,
        s,
    );
    about_card(
        c,
        x + half + gap,
        row_y,
        half,
        first_row_h,
        t.original_title,
        &[t.original_line],
        false,
        s,
    );

    let sources_y = row_y + first_row_h + gap;
    about_card(
        c,
        x,
        sources_y,
        w,
        sources_h,
        t.sources_title,
        &t.sources_lines,
        false,
        s,
    );

    let footer_y = sources_y + sources_h + gap;
    c.rrect(
        x,
        footer_y,
        w,
        footer_h,
        12.0 * s,
        Rgba(0.0, 0.0, 0.0, 0.18),
    );
    c.rrect_line(x, footer_y, w, footer_h, 12.0 * s, 1.0 * s, LINE);
    for (offset, line, color, weight) in [
        (3.0, t.extra_info, GREY, 400),
        (22.0, t.disclaimer, GREY, 400),
        (42.0, t.license_label, GOLD.a(0.9), 600),
    ] {
        c.text(
            line,
            x + 14.0 * s,
            footer_y + offset * s,
            w - 28.0 * s,
            18.0 * s,
            10.5 * s,
            weight,
            color,
            Align::Center,
        );
    }
}

fn licenses_page(
    c: &mut Canvas,
    lang: Lang,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    scroll: usize,
    s: f32,
) -> usize {
    let t = crate::project::credits(lang);
    c.rrect(x, y, w, h, 14.0 * s, CARD_BOTTOM);
    c.rrect_line(x, y, w, h, 14.0 * s, 1.0 * s, LINE);
    c.text(
        t.licenses_title,
        x + 18.0 * s,
        y + 9.0 * s,
        w - 36.0 * s,
        26.0 * s,
        16.0 * s,
        700,
        GOLD,
        Align::Left,
    );
    let text_x = x + 18.0 * s;
    let text_y = y + 40.0 * s;
    let text_w = w - 36.0 * s;
    let text_h = h - 49.0 * s;
    let lines = license_lines(text_w, s);
    let line_h = 15.0 * s;
    let visible = (text_h / line_h).floor().max(1.0) as usize;
    let max_scroll = lines.len().saturating_sub(visible);
    c.clip_rect(text_x, text_y, text_w, text_h);
    for (i, line) in lines
        .iter()
        .skip(scroll.min(max_scroll))
        .take(visible)
        .enumerate()
    {
        c.text(
            line,
            text_x,
            text_y + i as f32 * line_h,
            text_w,
            line_h,
            11.5 * s,
            400,
            Rgba::hex(0xc8c4ce),
            Align::Left,
        );
    }
    c.clear_clip();
    max_scroll
}

fn keycap(c: &mut Canvas, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = 13.0 * s;
    let tw = crate::text::width(label, px, 700) + 14.0 * s;
    c.rrect(x, y, tw, 24.0 * s, 6.0 * s, TRACK);
    c.rrect_line(x, y, tw, 24.0 * s, 6.0 * s, 1.0 * s, LINE);
    c.text(label, x, y, tw, 24.0 * s, px, 700, WHITE, Align::Center);
    tw
}

struct CompletionWords {
    tab: &'static str,
    total: &'static str,
    unavailable: &'static str,
    scanning: &'static str,
    stale: &'static str,
    unknown: &'static str,
    incomplete: &'static str,
    legend: &'static str,
    visible_count: &'static str,
    latest_save: &'static str,
    checking_saves: &'static str,
    no_valid_save: &'static str,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct CompletionLayout {
    max_scroll: usize,
    visible_count: usize,
    total: usize,
}

#[derive(Clone, Debug)]
struct CompletionRowView {
    label: String,
    value: String,
    percent: Option<f32>,
    complete: bool,
}

#[derive(Clone, Debug)]
struct CompletionGroupView {
    label: &'static str,
    weighted_progress: Option<f32>,
    total: usize,
    start: usize,
}

#[derive(Clone, Debug)]
struct CompletionModel {
    total: Option<f32>,
    total_text: String,
    save_total: Option<String>,
    stale: bool,
    status_text: &'static str,
    status_color: Rgba,
    legend: &'static str,
    latest_save: Option<String>,
    save_source_note: Option<String>,
    save_status: &'static str,
    rows: Vec<CompletionRowView>,
    groups: [CompletionGroupView; 3],
}

struct CompletionCache {
    lang: Lang,
    snapshot: crate::stats::Snapshot,
    latest_save: Option<crate::saves::LatestSave>,
    save_statistics: Option<crate::game_stats::Snapshot>,
    latest_save_pending: bool,
    latest_save_checked: bool,
    model: CompletionModel,
}

#[derive(Clone, Debug)]
struct StatisticsRowView {
    key: &'static str,
    label: String,
    value: String,
    bar: Option<f32>,
    item_index: Option<u16>,
    ratio: Option<(u32, u32)>,
}

#[derive(Clone, Debug)]
struct DevelopmentComparisonRow {
    key: &'static str,
    label: String,
    jason: Option<String>,
    lucia: Option<String>,
    jason_bar: Option<f32>,
    lucia_bar: Option<f32>,
    jason_ratio: Option<(u32, u32)>,
    lucia_ratio: Option<(u32, u32)>,
}

#[derive(Clone, Debug)]
struct StatisticsModel {
    profile: criminal_profile::Profile,
    relationship_detail: Option<String>,
    global_only: bool,
    category: &'static str,
    source: String,
    source_note: String,
    stale: bool,
    rows: Vec<StatisticsRowView>,
    development_comparison: Vec<DevelopmentComparisonRow>,
    overview_progress: Vec<StatisticsRowView>,
    finance_summary: Vec<StatisticsRowView>,
    finance_overlap_note: Option<String>,
}

struct StatisticsCache {
    lang: Lang,
    generation: Option<u64>,
    slot: Option<String>,
    title: Option<String>,
    source: Option<String>,
    saved_at_unix: Option<u64>,
    stale: bool,
    live_completion_bits: Option<u32>,
    owner: crate::game_stats::Owner,
    category: crate::game_stats::Category,
    model: StatisticsModel,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct StatisticsLayout {
    max_scroll: usize,
}

const COMPLETE_GREEN: Rgba = Rgba::hex(0x74c88a);

fn completion_percent(value: f32, lang: Lang) -> String {
    localized_percent(value, lang, 1)
}

// Two decimals for overall progress preserve the distinction between e.g. 41.98 and 42.
fn localized_percent(value: f32, lang: Lang, precision: usize) -> String {
    if !value.is_finite() {
        return "—".into();
    }
    let factor = 10u32.pow(precision as u32);
    let mut units = (value.clamp(0.0, 100.0) * factor as f32).round() as u32;
    if value < 100.0 {
        units = units.min(100 * factor - 1);
    }
    let formatted = format!("{}.{:0precision$}", units / factor, units % factor);
    let number = formatted.trim_end_matches('0').trim_end_matches('.');
    let number = if matches!(
        lang,
        Lang::Pl
            | Lang::Ru
            | Lang::Uk
            | Lang::De
            | Lang::Fr
            | Lang::Es
            | Lang::It
            | Lang::PtBr
            | Lang::Tr
    ) {
        number.replace('.', ",")
    } else {
        number.to_owned()
    };
    format!("{number}%")
}

fn completion_done(value: Option<f32>) -> bool {
    value.is_some_and(|value| value.is_finite() && value >= 100.0)
}

fn completion_fill(value: Option<f32>) -> Option<f32> {
    value
        .filter(|value| value.is_finite() && *value > 0.0)
        .map(|value| (value / 100.0).clamp(0.0, 1.0))
}

fn completion_value_color(row: &CompletionRowView) -> Rgba {
    if row.complete {
        COMPLETE_GREEN
    } else if row.percent.is_some_and(|percent| percent > 0.0) {
        GOLD
    } else if row.percent.is_some() {
        ZERO_PROGRESS
    } else {
        DIM
    }
}

fn completion_label_color(row: &CompletionRowView) -> Rgba {
    if row.complete {
        COMPLETE_GREEN
    } else if row.percent.is_some_and(|percent| percent > 0.0) {
        WHITE
    } else if row.percent.is_some() {
        ZERO_PROGRESS
    } else {
        DIM
    }
}

fn completion_activity_fill(row: &CompletionRowView) -> Option<f32> {
    row.percent
        .filter(|percent| percent.is_finite() && *percent > 0.0)
        .map(|percent| (percent / 100.0).clamp(0.0, 1.0))
}

fn completion_range_visible(layout: CompletionLayout) -> bool {
    layout.max_scroll > 0
}

const COMPLETION_CONTENT_TOP: f32 = 120.0;
const COMPLETION_GROUP_HEADER: f32 = 26.0;
const COMPLETION_ROW_PITCH: f32 = 28.0;

fn completion_visible_rows(list_h: f32, s: f32) -> usize {
    if !s.is_finite() || s <= 0.0 {
        return 1;
    }
    ((list_h / s - COMPLETION_GROUP_HEADER) / COMPLETION_ROW_PITCH)
        .floor()
        .max(1.0) as usize
}

fn completion_scroll_max_for_height(h: f32, s: f32) -> usize {
    if !s.is_finite() || s <= 0.0 {
        return 0;
    }
    let rows = completion_visible_rows((h - COMPLETION_CONTENT_TOP * s).max(0.0), s);
    let longest = crate::stats::CHECKLIST_GROUPS
        .iter()
        .map(|(group, _, _)| {
            crate::stats::CHECKLIST
                .iter()
                .filter(|item| item.group == *group)
                .count()
        })
        .max()
        .unwrap_or(0);
    longest.saturating_sub(rows)
}

pub fn completion_scroll_max(s: f32) -> usize {
    let h = ((84.0 + 10.0) * PER_COLUMN as f32 - 10.0 - 14.0) * s;
    completion_scroll_max_for_height(h, s)
}

fn completion_visible_count(first_row: usize, visible_rows: usize) -> usize {
    crate::stats::CHECKLIST_GROUPS
        .iter()
        .map(|(group, _, _)| {
            let count = crate::stats::CHECKLIST
                .iter()
                .filter(|item| item.group == *group)
                .count();
            count.saturating_sub(first_row).min(visible_rows)
        })
        .sum()
}

fn completion_words(lang: Lang) -> CompletionWords {
    match lang {
        Lang::Pl => CompletionWords {
            tab: "100%",
            total: "Ukończenie gry",
            unavailable: "Statystyki niedostępne",
            scanning: "Odczyt statystyk gry…",
            stale: "Poprzedni odczyt — może być nieaktualny",
            unknown: "—",
            incomplete: "Niepełne dane",
            legend:
                "≈ Wartość przybliżona · — Brak danych · Do 100% potrzeba 100 zadań opcjonalnych",
            visible_count: "Widoczne: {count} z {total} aktywności",
            latest_save: "Ostatni zapis na dysku",
            checking_saves: "Sprawdzanie…",
            no_valid_save: "Brak poprawnego zapisu",
        },
        Lang::En => CompletionWords {
            tab: "100%",
            total: "Game completion",
            unavailable: "Game stats unavailable",
            scanning: "Reading game stats…",
            stale: "Previous reading — may be outdated",
            unknown: "—",
            incomplete: "Incomplete data",
            legend: "≈ Approximate · — No data · 100 optional tasks count toward 100%",
            visible_count: "Visible: {count} of {total} activities",
            latest_save: "Latest save on disk",
            checking_saves: "Checking…",
            no_valid_save: "No valid save found",
        },
        Lang::Ru => CompletionWords {
            tab: "100%",
            total: "Завершение игры",
            unavailable: "Статистика игры недоступна",
            scanning: "Чтение статистики игры…",
            stale: "Предыдущие данные могут быть устаревшими",
            unknown: "—",
            incomplete: "Не все данные доступны",
            legend: "≈ Примерно · — Нет данных · Для 100% нужны 100 дополнительных заданий",
            visible_count: "Показано: {count} из {total} занятий",
            latest_save: "Последнее сохранение на диске",
            checking_saves: "Проверка…",
            no_valid_save: "Нет подходящего сохранения",
        },
        Lang::Uk => CompletionWords {
            tab: "100%",
            total: "Завершення гри",
            unavailable: "Статистика гри недоступна",
            scanning: "Читання статистики гри…",
            stale: "Попередні дані можуть бути застарілими",
            unknown: "—",
            incomplete: "Не всі дані доступні",
            legend: "≈ Приблизно · — Немає даних · Для 100% потрібно 100 додаткових завдань",
            visible_count: "Показано: {count} із {total} активностей",
            latest_save: "Останнє збереження на диску",
            checking_saves: "Перевірка…",
            no_valid_save: "Коректних збережень немає",
        },
        Lang::De => CompletionWords {
            tab: "100%",
            total: "Spielabschluss",
            unavailable: "Spielstatistiken nicht verfügbar",
            scanning: "Spielstatistiken werden gelesen…",
            stale: "Vorherige Daten sind möglicherweise veraltet",
            unknown: "—",
            incomplete: "Unvollständig",
            legend: "≈ Näherung · — Keine Daten · Für 100 % zählen 100 optionale Aufgaben",
            visible_count: "Sichtbar: {count} von {total} Aktivitäten",
            latest_save: "Letzter Spielstand auf dem Datenträger",
            checking_saves: "Wird gesucht…",
            no_valid_save: "Kein gültiger Spielstand gefunden",
        },
        Lang::Fr => CompletionWords {
            tab: "100%",
            total: "Progression du jeu",
            unavailable: "Statistiques du jeu indisponibles",
            scanning: "Lecture des statistiques…",
            stale: "Les données précédentes peuvent être obsolètes",
            unknown: "—",
            incomplete: "Données incomplètes",
            legend:
                "≈ Approximatif · — Aucune donnée · 100 tâches facultatives comptent pour les 100 %",
            visible_count: "Visibles : {count} sur {total} activités",
            latest_save: "Dernière sauvegarde sur le disque",
            checking_saves: "Recherche…",
            no_valid_save: "Aucune sauvegarde valide",
        },
        Lang::Es => CompletionWords {
            tab: "100%",
            total: "Progreso del juego",
            unavailable: "Estadísticas del juego no disponibles",
            scanning: "Leyendo estadísticas…",
            stale: "Los datos anteriores podrían estar desactualizados",
            unknown: "—",
            incomplete: "Datos incompletos",
            legend: "≈ Aproximado · — Sin datos · 100 tareas opcionales cuentan para el 100 %",
            visible_count: "Visibles: {count} de {total} actividades",
            latest_save: "Última partida guardada en disco",
            checking_saves: "Buscando…",
            no_valid_save: "No se encontró una partida válida",
        },
        Lang::It => CompletionWords {
            tab: "100%",
            total: "Completamento del gioco",
            unavailable: "Statistiche di gioco non disponibili",
            scanning: "Lettura statistiche…",
            stale: "I dati precedenti potrebbero non essere aggiornati",
            unknown: "—",
            incomplete: "Dati incompleti",
            legend:
                "≈ Approssimativo · — Nessun dato · 100 attività facoltative valgono per il 100%",
            visible_count: "Visibili: {count} su {total} attività",
            latest_save: "Ultimo salvataggio su disco",
            checking_saves: "Ricerca…",
            no_valid_save: "Nessun salvataggio valido",
        },
        Lang::PtBr => CompletionWords {
            tab: "100%",
            total: "Conclusão do jogo",
            unavailable: "Estatísticas do jogo indisponíveis",
            scanning: "Lendo estatísticas…",
            stale: "Os dados anteriores podem estar desatualizados",
            unknown: "—",
            incomplete: "Dados incompletos",
            legend: "≈ Aproximado · — Sem dados · 100 tarefas opcionais contam para os 100%",
            visible_count: "Visíveis: {count} de {total} atividades",
            latest_save: "Último salvamento no disco",
            checking_saves: "Buscando…",
            no_valid_save: "Nenhum salvamento válido",
        },
        Lang::Tr => CompletionWords {
            tab: "100%",
            total: "Oyun tamamlama",
            unavailable: "Oyun istatistikleri kullanılamıyor",
            scanning: "Oyun istatistikleri okunuyor…",
            stale: "Önceki veriler güncel olmayabilir",
            unknown: "—",
            incomplete: "Eksik veri",
            legend: "≈ Yaklaşık · — Veri yok · %100 için 100 isteğe bağlı görev gerekir",
            visible_count: "Görünen: {count} / {total} etkinlik",
            latest_save: "Diskteki son kayıt",
            checking_saves: "Aranıyor…",
            no_valid_save: "Geçerli kayıt bulunamadı",
        },
        Lang::ZhCn => CompletionWords {
            tab: "100%",
            total: "游戏完成度",
            unavailable: "游戏统计数据不可用",
            scanning: "正在读取游戏统计…",
            stale: "先前数据可能已过期",
            unknown: "—",
            incomplete: "数据不完整",
            legend: "≈ 估算 · — 无数据 · 达成100%需完成100项可选任务",
            visible_count: "显示：{count} / {total} 项活动",
            latest_save: "磁盘上的最新存档",
            checking_saves: "正在查找…",
            no_valid_save: "未找到有效存档",
        },
        Lang::ZhTw => CompletionWords {
            tab: "100%",
            total: "遊戲完成度",
            unavailable: "遊戲統計資料無法使用",
            scanning: "正在讀取遊戲統計…",
            stale: "先前資料可能已過期",
            unknown: "—",
            incomplete: "資料不完整",
            legend: "≈ 估計 · — 無資料 · 達成100%需完成100項選做任務",
            visible_count: "顯示：{count} / {total} 項活動",
            latest_save: "磁碟上的最新存檔",
            checking_saves: "正在搜尋…",
            no_valid_save: "找不到有效存檔",
        },
    }
}

fn completion_group_name(group: u8, lang: Lang) -> &'static str {
    const LABELS: [[&str; 3]; 12] = [
        ["Story & Tasks", "Exploration & Activities", "Discovery"],
        ["Сюжет и задания", "Исследование и занятия", "Открытия"],
        ["Сюжет і завдання", "Дослідження та активності", "Відкриття"],
        [
            "Story und Aufgaben",
            "Erkundung und Aktivitäten",
            "Entdeckungen",
        ],
        [
            "Histoire et missions",
            "Exploration et activités",
            "Découvertes",
        ],
        [
            "Historia y tareas",
            "Exploración y actividades",
            "Descubrimientos",
        ],
        ["Storia e incarichi", "Esplorazione e attività", "Scoperte"],
        ["Fabuła i zadania", "Eksploracja i aktywności", "Odkrycia"],
        [
            "História e tarefas",
            "Exploração e atividades",
            "Descobertas",
        ],
        ["Hikâye ve görevler", "Keşif ve etkinlikler", "Keşifler"],
        ["剧情与任务", "探索与活动", "发现"],
        ["劇情與任務", "探索與活動", "發現"],
    ];
    let index = match lang {
        Lang::En => 0,
        Lang::Ru => 1,
        Lang::Uk => 2,
        Lang::De => 3,
        Lang::Fr => 4,
        Lang::Es => 5,
        Lang::It => 6,
        Lang::Pl => 7,
        Lang::PtBr => 8,
        Lang::Tr => 9,
        Lang::ZhCn => 10,
        Lang::ZhTw => 11,
    };
    LABELS[index][group.min(2) as usize]
}

fn checklist_label(item: &crate::stats::ChecklistItem, lang: Lang) -> String {
    let index = crate::stats::CHECKLIST
        .iter()
        .position(|candidate| candidate.qualifier == item.qualifier);
    index
        .and_then(|index| i18n::activity_label(lang, index))
        .unwrap_or(item.label_en)
        .to_string()
}

fn grouped_number(value: u32, lang: Lang) -> String {
    let digits = value.to_string();
    let separator = if matches!(lang, Lang::En | Lang::ZhCn | Lang::ZhTw) {
        ','
    } else {
        ' '
    };
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(separator);
        }
        out.push(ch);
    }
    out
}

fn checklist_number(value: u32, dollars: bool, lang: Lang) -> String {
    let number = grouped_number(value, lang);
    if dollars {
        format!("${number}")
    } else {
        number
    }
}

fn achievement_progress_text(id: u32, percent: u8, lang: Lang) -> Option<String> {
    use crate::stats::CountEstimate;
    let estimate = crate::stats::estimate_achievement_count(id, percent)?;
    let count = match estimate {
        CountEstimate::Exact(value) => checklist_number(value, false, lang),
        CountEstimate::Approximate(value) => format!("≈ {}", checklist_number(value, false, lang)),
        CountEstimate::Unknown => return None,
    };
    Some(format!("{count} / {}", checklist_number(18, false, lang)))
}

fn checklist_value_width(value: &str, s: f32) -> f32 {
    (crate::text::width(value, 12.5 * s, 500) + 4.0 * s).max(100.0 * s)
}

fn checklist_value_text(
    item: &crate::stats::ChecklistItem,
    percent: Option<f32>,
    lang: Lang,
) -> String {
    use crate::stats::CountEstimate;
    let Some(percent) = percent.filter(|value| value.is_finite() && (0.0..=100.5).contains(value))
    else {
        return "—".into();
    };
    if item.dollars
        || item.count_policy == crate::stats::CountPolicy::NonLinear
        || item.count_policy == crate::stats::CountPolicy::DirectPercent
    {
        return completion_percent(percent, lang);
    }
    let count = match crate::stats::estimate_count(item, Some(percent)) {
        CountEstimate::Exact(value) => checklist_number(value, item.dollars, lang),
        CountEstimate::Approximate(value) => {
            format!("≈ {}", checklist_number(value, item.dollars, lang))
        }
        CountEstimate::Unknown => return completion_percent(percent, lang),
    };
    let target = checklist_number(item.target, item.dollars, lang);
    format!("{count} / {target}")
}

fn stat_text(lang: Lang, key: &str) -> &'static str {
    crate::game_stats::label(lang, key)
}

fn statistics_model(
    lang: Lang,
    snapshot: Option<&crate::game_stats::Snapshot>,
    owner: crate::game_stats::Owner,
    category: crate::game_stats::Category,
) -> StatisticsModel {
    statistics_model_with_live(lang, snapshot, owner, category, None)
}

// Scope follows the actual projected rows. Some saves include character-specific
// values even for categories normally populated only at story level.
pub fn global_statistics_only(
    snapshot: Option<&crate::game_stats::Snapshot>,
    category: crate::game_stats::Category,
) -> bool {
    use crate::game_stats::{Category, Owner};
    let Some(snapshot) = snapshot else {
        return false;
    };
    let mut general = category == Category::Overview;
    for value in &snapshot.values {
        let finance_total = category == Category::Finances && value.key == "stats.total_earned";
        if finance_total
            || (player_facing_stat(value.key) && statistic_belongs_to(value, category, value.owner))
        {
            if value.owner != Owner::General {
                return false;
            }
            general = true;
        }
    }
    general
}

fn statistics_model_with_live(
    lang: Lang,
    snapshot: Option<&crate::game_stats::Snapshot>,
    owner: crate::game_stats::Owner,
    category: crate::game_stats::Category,
    live_completion: Option<f32>,
) -> StatisticsModel {
    let global_only = global_statistics_only(snapshot, category);
    let owner = if global_only {
        crate::game_stats::Owner::General
    } else {
        owner
    };
    let mut model = StatisticsModel {
        profile: Default::default(),
        relationship_detail: None,
        global_only,
        category: stat_text(lang, category.key()),
        source: stat_text(lang, "stats.no_save").to_string(),
        source_note: String::new(),
        stale: false,
        rows: Vec::new(),
        development_comparison: Vec::new(),
        overview_progress: Vec::new(),
        finance_summary: Vec::new(),
        finance_overlap_note: None,
    };
    let Some(snapshot) = snapshot else {
        return model;
    };
    model.relationship_detail = snapshot
        .values
        .iter()
        .find(|value| value.key == "stats.relationship.level")
        .and_then(|level| level.exact.parse::<u32>().ok())
        .zip(
            snapshot
                .values
                .iter()
                .find(|value| value.key == "stats.relationship.range")
                .map(|range| range.exact.as_str()),
        )
        .and_then(|(level, range)| {
            let (min, max) = range.split_once('-')?;
            Some(
                stat_text(lang, "stats.relationship.detail")
                    .replace("{level}", &level.to_string())
                    .replace("{min}", min)
                    .replace("{max}", max),
            )
        });
    model.stale = snapshot.stale;
    let date = crate::i18n::date_time_local(lang, snapshot.saved_at_unix);
    let source_label = stat_text(lang, "stats.save_source")
        .replace("{slot}", &snapshot.slot)
        .replace("{date}", &date)
        .replace(
            "{source}",
            if snapshot.source.contains("LARP") {
                stat_text(lang, "stats.source_larp")
            } else {
                stat_text(lang, "stats.source_game_save")
            },
        );
    let active_note = stat_text(lang, "stats.save_not_active");
    let stale_note = if snapshot.stale {
        format!(" · {}", stat_text(lang, "stats.stale"))
    } else {
        String::new()
    };
    model.source = format!("{source_label}{stale_note}");
    model.source_note = active_note.to_string();

    if category == crate::game_stats::Category::Development
        && owner == crate::game_stats::Owner::General
    {
        for key in [
            "stats.strength_level",
            "stats.cardio_level",
            "stats.focus_level",
            "stats.special_meter",
        ] {
            let find_character_value = |character| {
                snapshot
                    .values
                    .iter()
                    .find(|value| {
                        value.key == key && value.category == category && value.owner == character
                    })
                    .map(|value| {
                        display_stat_value(
                            &training_level_exact(value.key, &value.exact),
                            value.unit,
                            lang,
                        )
                    })
            };
            let find_character_bar = |character| {
                snapshot
                    .values
                    .iter()
                    .find(|value| {
                        value.key == key && value.category == category && value.owner == character
                    })
                    .and_then(|value| ratio_bar_for_key(value.key, &value.exact))
            };
            let find_character_ratio = |character| {
                snapshot
                    .values
                    .iter()
                    .find(|value| {
                        value.key == key && value.category == category && value.owner == character
                    })
                    .and_then(|value| ratio_parts_for_key(value.key, &value.exact))
            };
            let jason = find_character_value(crate::game_stats::Owner::Jason);
            let lucia = find_character_value(crate::game_stats::Owner::Lucia);
            if jason.is_some() || lucia.is_some() {
                model.development_comparison.push(DevelopmentComparisonRow {
                    key,
                    label: stat_text(lang, key).to_string(),
                    jason_bar: find_character_bar(crate::game_stats::Owner::Jason),
                    lucia_bar: find_character_bar(crate::game_stats::Owner::Lucia),
                    jason_ratio: find_character_ratio(crate::game_stats::Owner::Jason),
                    lucia_ratio: find_character_ratio(crate::game_stats::Owner::Lucia),
                    jason,
                    lucia,
                });
            }
        }
    }

    for value in snapshot
        .values
        .iter()
        .filter(|value| value.owner == owner && statistic_belongs_to(value, category, owner))
    {
        if !player_facing_stat(value.key)
            || (category == crate::game_stats::Category::Finances
                && matches!(
                    value.key,
                    "stats.total_funds" | "stats.bank_balance" | "stats.pocket_money"
                ))
        {
            continue;
        }
        if category == crate::game_stats::Category::Development && model.profile.consume(value) {
            continue;
        }
        model.rows.push(statistics_row(lang, value, value.key));
    }
    model
        .rows
        .sort_by_key(|row| stat_display_order(category, row.key));
    if category == crate::game_stats::Category::Records {
        let mut favorite_values = HashSet::new();
        model.rows.retain(|row| {
            !matches!(
                row.key,
                "stats.favorite_weapon"
                    | "stats.favorite_vehicle"
                    | "stats.favorite_land_vehicle"
                    | "stats.favorite_watercraft"
                    | "stats.favorite_aircraft"
            ) || favorite_values.insert(row.value.clone())
        });
    }

    if category == crate::game_stats::Category::Overview {
        if owner == crate::game_stats::Owner::General {
            if let Some(value) =
                live_completion.filter(|value| value.is_finite() && (0.0..=100.5).contains(value))
            {
                model.overview_progress.push(progress_row(
                    lang,
                    "stats.progress.last_completion",
                    localized_percent(value, lang, 2),
                    value,
                ));
            }
            if let Some(value) = snapshot.overall_completion_percent {
                model.overview_progress.push(progress_row(
                    lang,
                    "stats.progress.save_completion",
                    localized_percent(value, lang, 2),
                    value,
                ));
            }
            model.overview_progress.push(progress_row(
                lang,
                "stats.progress.story",
                completion_percent(snapshot.story_progress_percent, lang),
                snapshot.story_progress_percent,
            ));
            if let Some(value) = snapshot
                .values
                .iter()
                .find(|value| value.key == "stats.map_regions_revealed")
            {
                model.overview_progress.push(statistics_row(
                    lang,
                    value,
                    "stats.progress.map_regions",
                ));
            }
        }
    }

    if category == crate::game_stats::Category::Finances {
        if let Some(earned) = snapshot
            .values
            .iter()
            .find(|value| value.key == "stats.total_earned" && value.owner == owner)
        {
            model
                .finance_summary
                .push(statistics_row(lang, earned, "stats.total_earned"));
        }
        if let Some(value) = snapshot
            .values
            .iter()
            .find(|value| value.key == "stats.savings_deposits" && value.owner == owner)
        {
            model
                .finance_summary
                .push(statistics_row(lang, value, value.key));
        }
        for (key, label_key) in [
            ("stats.total_funds", "stats.total_funds"),
            ("stats.bank_balance", "stats.finance.bank_both"),
            ("stats.pocket_money", "stats.finance.cash_both"),
        ] {
            if owner == crate::game_stats::Owner::General {
                if let Some(value) = snapshot
                    .values
                    .iter()
                    .find(|value| value.key == key && value.owner == owner)
                {
                    model.finance_summary.push(statistics_row(lang, value, key));
                    continue;
                }
                let values = [
                    crate::game_stats::Owner::Jason,
                    crate::game_stats::Owner::Lucia,
                ]
                .map(|character| {
                    snapshot
                        .values
                        .iter()
                        .find(|value| value.key == key && value.owner == character)
                });
                if let [Some(a), Some(b)] = values {
                    if let (Ok(a), Ok(b)) = (a.exact.parse::<i128>(), b.exact.parse::<i128>()) {
                        if let Some(total) = a.checked_add(b) {
                            model.finance_summary.push(StatisticsRowView {
                                key,
                                label: stat_text(lang, label_key).to_string(),
                                value: display_stat_value(
                                    &total.to_string(),
                                    crate::game_stats::Unit::Dollars,
                                    lang,
                                ),
                                bar: None,
                                item_index: None,
                                ratio: None,
                            });
                        }
                    }
                }
            } else if let Some(value) = snapshot
                .values
                .iter()
                .find(|value| value.key == key && value.owner == owner)
            {
                model.finance_summary.push(statistics_row(lang, value, key));
            }
        }
        if model
            .rows
            .iter()
            .filter(|row| row.key.starts_with("stats.earned_"))
            .count()
            > 1
        {
            model.finance_overlap_note =
                Some(stat_text(lang, "stats.finance.categories_may_overlap").to_string());
        }
    }
    model
}

fn statistics_row(
    lang: Lang,
    value: &crate::game_stats::Value,
    label_key: &'static str,
) -> StatisticsRowView {
    let mut label = stat_text(lang, label_key).to_string();
    if let Some(index) = value.item_index {
        label = label.replace("{n}", &index.to_string());
    }
    StatisticsRowView {
        key: value.key,
        label,
        value: display_stat_value(
            &training_level_exact(value.key, &value.exact),
            value.unit,
            lang,
        ),
        bar: ratio_bar_for_key(value.key, &value.exact),
        item_index: value.item_index,
        ratio: ratio_parts_for_key(value.key, &value.exact),
    }
}

fn progress_row(
    lang: Lang,
    label_key: &'static str,
    value: String,
    percent: f32,
) -> StatisticsRowView {
    StatisticsRowView {
        key: label_key,
        label: stat_text(lang, label_key).to_string(),
        value,
        bar: Some((percent / 100.0).clamp(0.0, 1.0)),
        item_index: None,
        ratio: None,
    }
}

fn is_training_level(key: &str) -> bool {
    matches!(
        key,
        "stats.strength_level" | "stats.cardio_level" | "stats.focus_level"
    )
}

fn training_level_exact(key: &str, exact: &str) -> String {
    if !is_training_level(key) {
        return exact.to_string();
    }
    ratio_parts(exact)
        .map(|(level, maximum)| format!("{}/{}", level + 1, maximum + 1))
        .unwrap_or_else(|| exact.to_string())
}

fn ratio_parts_for_key(key: &str, exact: &str) -> Option<(u32, u32)> {
    if is_training_level(key) {
        ratio_parts(&training_level_exact(key, exact))
    } else {
        ratio_parts(exact)
    }
}

fn ratio_bar_for_key(key: &str, exact: &str) -> Option<f32> {
    ratio_parts_for_key(key, exact).map(|(current, total)| current as f32 / total as f32)
}

fn ratio_parts(exact: &str) -> Option<(u32, u32)> {
    let (current, total) = exact.split_once('/')?;
    let current = current.trim().parse::<u32>().ok()?;
    let total = total.trim().parse::<u32>().ok()?;
    (total > 0).then_some((current.min(total), total))
}

fn statistic_belongs_to(
    value: &crate::game_stats::Value,
    category: crate::game_stats::Category,
    owner: crate::game_stats::Owner,
) -> bool {
    use crate::game_stats::Category;
    match category {
        Category::Overview => match value.key {
            "stats.play_time" | "stats.total_earned" | "stats.kills_total" => {
                value.category == Category::Overview
            }
            "stats.distance_total" => owner == crate::game_stats::Owner::General,
            "stats.distance_vehicles" => owner != crate::game_stats::Owner::General,
            "stats.stolen_vehicles" | "stats.deaths" => true,
            _ => false,
        },
        Category::Development => {
            if owner == crate::game_stats::Owner::General {
                value.key == "stats.relationship"
            } else {
                value.category == Category::Development
                    || matches!(
                        value.key,
                        "stats.criminal_profile_score" | "stats.criminal_profile_level"
                    )
            }
        }
        Category::Combat => {
            value.category == Category::Combat
                || matches!(value.key, "stats.kills_total" | "stats.deaths")
        }
        Category::Travel => {
            value.category == Category::Travel
                && !(value.key == "stats.distance_total"
                    && owner != crate::game_stats::Owner::General)
        }
        _ => value.category == category,
    }
}

fn display_stat_value(exact: &str, unit: crate::game_stats::Unit, lang: Lang) -> String {
    use crate::game_stats::Unit;
    let formatted = if unit == Unit::Score {
        exact
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite())
            .map(|value| {
                crate::game_stats::format_exact(
                    &format!("{:.2}", (value * 100.0).round() / 100.0),
                    unit,
                    lang,
                )
            })
            .unwrap_or_else(|| crate::game_stats::format_exact(exact, unit, lang))
    } else {
        crate::game_stats::format_exact(exact, unit, lang)
    };
    match unit {
        Unit::Dollars => format!("${formatted}"),
        _ => formatted,
    }
}

/// Keep save-object flags and per-level records out of the default player view. The underlying
/// snapshot remains intact.
fn player_facing_stat(key: &str) -> bool {
    !matches!(key, "stats.hoop_location")
}

fn stat_display_order(category: crate::game_stats::Category, key: &str) -> u8 {
    use crate::game_stats::Category;
    let common = match key {
        "stats.play_time"
        | "stats.total_earned"
        | "stats.bank_balance"
        | "stats.kills_total"
        | "stats.distance_total" => 0,
        "stats.pocket_money"
        | "stats.kills_enemies"
        | "stats.distance_vehicles"
        | "stats.collectibles" => 1,
        _ => 10,
    };
    match category {
        Category::Overview => match key {
            "stats.play_time" => 0,
            "stats.total_earned" => 1,
            "stats.distance_total" | "stats.distance_vehicles" => 2,
            "stats.kills_total" => 3,
            "stats.stolen_vehicles" => 4,
            "stats.deaths" => 5,
            _ => 10,
        },
        Category::Development => common,
        Category::Finances => match key {
            "stats.bank_balance" => 0,
            "stats.pocket_money" => 1,
            "stats.total_earned" => 2,
            _ => 10,
        },
        Category::Combat => match key {
            "stats.kills_total" => 0,
            "stats.kills_enemies" => 1,
            _ => 10,
        },
        Category::Travel => match key {
            "stats.distance_total" => 0,
            "stats.distance_vehicles" => 1,
            _ => 10,
        },
        Category::Activities => common,
        Category::Collections => match key {
            "stats.collectibles" => 0,
            _ => 10,
        },
        Category::Records => 0,
    }
}

pub fn statistics_scroll_max(
    snapshot: Option<&crate::game_stats::Snapshot>,
    owner: crate::game_stats::Owner,
    category: crate::game_stats::Category,
    height: f32,
    scale: f32,
) -> usize {
    let content_h = (height - 91.0 * scale).max(0.0);
    let model = statistics_model(Lang::En, snapshot, owner, category);
    let owner = if model.global_only {
        crate::game_stats::Owner::General
    } else {
        owner
    };
    let count = |keys: &[&str]| {
        model
            .rows
            .iter()
            .filter(|row| row_matches(row, keys))
            .count()
    };
    let grid = |n: usize| {
        if n == 0 {
            0.0
        } else {
            22.0 + n.div_ceil(2) as f32 * 33.0 + 3.0
        }
    };
    let list = |n: usize| {
        if n == 0 {
            0.0
        } else {
            22.0 + n as f32 * 30.0 + 4.0
        }
    };
    let finance_list = |n: usize| {
        if n == 0 {
            0.0
        } else {
            27.0 + n as f32 * 30.0 + 4.0
        }
    };
    let mut extent = match category {
        crate::game_stats::Category::Overview => {
            let mut height = model.rows.len().div_ceil(2) as f32 * 96.0 + 4.0;
            if owner == crate::game_stats::Owner::General && !model.overview_progress.is_empty() {
                height += 23.0 + model.overview_progress.len() as f32 * 36.0;
            }
            height
        }
        crate::game_stats::Category::Development if owner == crate::game_stats::Owner::General => {
            let relationship =
                usize::from(row_for(&model.rows, "stats.relationship").is_some()) * 94;
            relationship as f32 + 30.0 + model.development_comparison.len() as f32 * 50.0
        }
        crate::game_stats::Category::Development => {
            let dev = count(&[
                "stats.strength_level",
                "stats.cardio_level",
                "stats.focus_level",
                "stats.special_meter",
            ]);
            let abilities = count(&[
                "stats.overpowers_health",
                "stats.overpowers_stamina",
                "stats.overpowers_focus",
            ]);
            let boosts = count(&[
                "stats.buffs_health",
                "stats.buffs_stamina",
                "stats.buffs_focus",
            ]);
            let ability_cols = if abilities + boosts == 0 {
                0.0
            } else {
                24.0 + abilities.max(boosts) as f32 * 30.0 + 8.0
            };
            (if dev == 0 {
                0.0
            } else {
                29.0 + dev as f32 * 48.0
            }) + (if model.profile.present() {
                criminal_profile::HEIGHT
            } else {
                0.0
            }) + ability_cols
        }
        crate::game_stats::Category::Finances => {
            let income = model
                .rows
                .iter()
                .filter(|row| row.key.starts_with("stats.earned_"))
                .count();
            let expenses = model
                .rows
                .iter()
                .filter(|row| row.key.starts_with("stats.spent_"))
                .count();
            model.finance_summary.len().div_ceil(2) as f32 * 68.0
                + if model.finance_overlap_note.is_some() {
                    23.0
                } else {
                    0.0
                }
                + finance_list(income).max(finance_list(expenses))
        }
        crate::game_stats::Category::Combat => {
            let combat = count(&[
                "stats.kills_total",
                "stats.deaths",
                "stats.shots_fired",
                "stats.headshots",
                "stats.kills_enemies",
                "stats.kills_law",
                "stats.kills_civilians",
                "stats.kills_animals",
                "stats.incapacitated_law",
                "stats.incapacitated_enemies",
                "stats.stealth_takedowns",
                "stats.kills_armed",
                "stats.kills_driveby",
                "stats.kills_runover",
                "stats.kills_vehicle_weapon",
                "stats.time_stealth",
                "stats.time_cover",
            ]);
            let crime = count(&[
                "stats.holdups",
                "stats.vaults_robbed",
                "stats.safe_robberies",
                "stats.vaults_unique",
                "stats.heat_areas",
                "stats.arrests",
            ]);
            let police = count(&[
                "stats.wanted_reached_any",
                "stats.wanted_evaded_any",
                "stats.wanted_time_any",
            ]);
            let table = model.rows.iter().any(|row| {
                matches!(
                    row.key,
                    "stats.wanted_reached_level"
                        | "stats.wanted_evaded_level"
                        | "stats.wanted_time_level"
                )
            });
            grid(combat)
                + 3.0
                + grid(crime)
                + 3.0
                + grid(police)
                + if table {
                    20.0 + 27.0 + 6.0 * 28.0 + 2.0
                } else {
                    0.0
                }
        }
        crate::game_stats::Category::Travel => {
            let distances = count(&[
                "stats.distance_total",
                "stats.distance_vehicles",
                "stats.distance_foot",
                "stats.distance_walking",
                "stats.distance_running",
                "stats.distance_land",
                "stats.distance_air",
                "stats.distance_water",
                "stats.distance_swimming",
                "stats.distance_underwater",
            ]);
            let times = count(&[
                "stats.time_on_foot",
                "stats.time_in_vehicles",
                "stats.time_walking",
                "stats.time_jogging",
                "stats.time_running",
                "stats.time_sprinting",
                "stats.time_swimming",
                "stats.time_underwater",
                "stats.time_aircraft",
                "stats.time_watercraft",
                "stats.time_parachute",
            ]);
            let vehicles = count(&[
                "stats.stolen_vehicles",
                "stats.stolen_by_slimjim",
                "stats.stolen_by_window",
            ]);
            19.0 + grid(distances) + grid(times) + grid(vehicles)
        }
        crate::game_stats::Category::Activities => {
            let sport = count(&[
                "stats.workouts",
                "stats.races_won",
                "stats.race_medals",
                "stats.shooting_medals",
                "stats.pool_opponents",
                "stats.minigolf",
                "stats.video_games",
            ]);
            let stunts = count(&[
                "stats.challenges",
                "stats.stunts",
                "stats.stunt_jumps",
                "stats.under_bridges",
                "stats.knife_flights",
                "stats.base_jumps",
                "stats.drone_routes",
            ]);
            let fishing = count(&["stats.fish_caught", "stats.fish_species", "stats.fish_lost"]);
            let lifestyle = count(&[
                "stats.meditations",
                "stats.cigarettes",
                "stats.drinks_consumed",
                "stats.food_consumed",
                "stats.dancing",
            ]);
            (list(sport)
                + if fishing > 0 {
                    3.0 + list(fishing)
                } else {
                    0.0
                })
            .max(
                list(stunts)
                    + if lifestyle > 0 {
                        3.0 + list(lifestyle)
                    } else {
                        0.0
                    },
            )
        }
        crate::game_stats::Category::Collections => {
            let maps = count(&[
                "stats.map_regions_revealed",
                "stats.map_named_regions_visited",
            ]);
            let exploration = count(&[
                "stats.discoverables",
                "stats.animals_photographed",
                "stats.vehicles_studied",
                "stats.weapons_studied",
                "stats.animals_studied",
            ]);
            let collections = count(&[
                "stats.collectibles",
                "stats.collectible_cards",
                "stats.collectible_sets",
                "stats.hoops_found",
            ]);
            let equipment = count(&[
                "stats.binoculars",
                "stats.flashlight",
                "stats.headphones",
                "stats.masks",
                "stats.metal_detector",
            ]);
            (if maps == 0 { 0.0 } else { 78.0 })
                + list(exploration).max(list(collections))
                + if equipment > 0 {
                    23.0 + equipment as f32 * 34.0
                } else {
                    0.0
                }
        }
        crate::game_stats::Category::Records => {
            let favorites = count(&[
                "stats.favorite_weapon",
                "stats.favorite_vehicle",
                "stats.favorite_land_vehicle",
                "stats.favorite_watercraft",
                "stats.favorite_aircraft",
            ]);
            let personal = count(&["stats.fish_largest_species"]);
            (if favorites == 0 {
                0.0
            } else {
                24.0 + favorites.div_ceil(2) as f32 * 66.0 + 3.0
            }) + grid(personal)
        }
    };
    if model.rows.is_empty()
        && !model.profile.present()
        && model.development_comparison.is_empty()
        && model.overview_progress.is_empty()
        && model.finance_summary.is_empty()
    {
        extent = 40.0;
    }
    let step = STAT_SCROLL_STEP * scale.max(0.01);
    ((extent * scale - content_h).max(0.0) / step).ceil() as usize
}

fn statistics_page(
    c: &mut Canvas,
    lang: Lang,
    model: &StatisticsModel,
    owner: crate::game_stats::Owner,
    category: crate::game_stats::Category,
    scroll_row: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
) -> StatisticsLayout {
    let owner_names = [
        "stats.owner.general",
        "stats.owner.jason",
        "stats.owner.lucia",
    ];
    let owner = if model.global_only {
        crate::game_stats::Owner::General
    } else {
        owner
    };
    let owners = crate::game_stats::Owner::ALL;
    let nav_w = (178.0 * s).min(w * 0.26);
    let content_x = x + nav_w + 14.0 * s;
    let content_w = (w - nav_w - 14.0 * s).max(0.0);
    let nav_row_h = ((h - 12.0 * s) / crate::game_stats::Category::ALL.len() as f32).min(50.0 * s);
    let nav_h = nav_row_h * crate::game_stats::Category::ALL.len() as f32 + 8.0 * s;
    let nav_y = y + 4.0 * s;
    c.rrect(
        x,
        nav_y,
        nav_w - 5.0 * s,
        nav_h,
        12.0 * s,
        Rgba(0.0, 0.0, 0.0, 0.16),
    );
    c.rrect_line(
        x,
        nav_y,
        nav_w - 5.0 * s,
        nav_h,
        12.0 * s,
        0.8 * s,
        LINE.a(0.06),
    );
    for (index, candidate) in crate::game_stats::Category::ALL.into_iter().enumerate() {
        let ny = nav_y + 5.0 * s + index as f32 * nav_row_h;
        let selected = candidate == category;
        if selected {
            c.rrect(
                x + 5.0 * s,
                ny,
                nav_w - 15.0 * s,
                nav_row_h - 3.0 * s,
                8.0 * s,
                GOLD.a(0.13),
            );
            c.rrect(
                x + 5.0 * s,
                ny + 7.0 * s,
                3.0 * s,
                nav_row_h - 17.0 * s,
                1.5 * s,
                GOLD,
            );
        }
        c.text(
            stat_text(lang, candidate.key()),
            x + 14.0 * s,
            ny,
            nav_w - 28.0 * s,
            nav_row_h - 3.0 * s,
            fitted_font_size(
                stat_text(lang, candidate.key()),
                nav_w - 30.0 * s,
                12.5 * s,
                8.0 * s,
                600,
            ),
            600,
            if selected { GOLD } else { GREY },
            Align::Left,
        );
    }

    let owner_y = y + 3.0 * s;
    let owner_h = 29.0 * s;
    let owner_count = if model.global_only { 1 } else { owners.len() };
    let owner_w = (content_w + 6.0 * s) / owner_count as f32;
    for (index, candidate) in owners.into_iter().take(owner_count).enumerate() {
        let ox = content_x + index as f32 * owner_w;
        let selected = candidate == owner;
        if model.global_only {
            c.rrect(ox, owner_y, owner_w - 6.0 * s, owner_h, 8.0 * s, CARD_TOP);
        } else if selected {
            c.rrect(ox, owner_y, owner_w - 6.0 * s, owner_h, 8.0 * s, GOLD);
        } else {
            c.rrect_line(
                ox,
                owner_y,
                owner_w - 6.0 * s,
                owner_h,
                8.0 * s,
                1.0 * s,
                LINE,
            );
        }
        c.text(
            stat_text(lang, owner_names[index]),
            ox,
            owner_y,
            owner_w - 6.0 * s,
            owner_h,
            12.5 * s,
            650,
            if model.global_only {
                GREY
            } else if selected {
                Rgba::hex(0x1a1720)
            } else {
                GREY
            },
            Align::Center,
        );
    }

    let category_y = owner_y + owner_h + 7.0 * s;
    c.text(
        model.category,
        content_x + 12.0 * s,
        category_y,
        content_w - 174.0 * s,
        21.0 * s,
        15.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    if !model.source_note.is_empty() {
        c.text(
            model.source.as_str(),
            content_x + 12.0 * s,
            category_y + 22.0 * s,
            content_w - 24.0 * s,
            14.0 * s,
            fitted_font_size(
                model.source.as_str(),
                content_w - 24.0 * s,
                11.5 * s,
                7.0 * s,
                500,
            ),
            500,
            if model.stale { GOLD_DEEP } else { DIM },
            Align::Left,
        );

        c.text(
            model.source_note.as_str(),
            content_x + 12.0 * s,
            category_y + 37.0 * s,
            content_w - 24.0 * s,
            12.0 * s,
            fitted_font_size(
                model.source_note.as_str(),
                content_w - 24.0 * s,
                10.5 * s,
                7.0 * s,
                400,
            ),
            400,
            DIM,
            Align::Left,
        );
    }
    let list_y = category_y + 52.0 * s;
    let list_h = (h - (list_y - y)).max(0.0);
    let col_gap = 12.0 * s;
    let col_w = (content_w - col_gap) / 2.0;
    let layout = statistics_content_page(
        c, lang, model, owner, category, scroll_row, content_x, list_y, content_w, list_h, col_w,
        col_gap, s,
    );
    if layout.max_scroll > 0 {
        // A scroll step is a distance, not a row count. Show position without inventing a range.
        let rail_x = content_x + content_w + 7.0 * s;
        let thumb = list_h * list_h / (list_h + layout.max_scroll as f32 * STAT_SCROLL_STEP * s);
        let fraction = scroll_row.min(layout.max_scroll) as f32 / layout.max_scroll as f32;
        c.rrect(rail_x, list_y, 3.0 * s, list_h, 1.5 * s, TRACK);
        c.rrect(
            rail_x,
            list_y + (list_h - thumb) * fraction,
            3.0 * s,
            thumb,
            1.5 * s,
            GOLD,
        );
    }
    layout
}

const STAT_SCROLL_STEP: f32 = 34.0;

fn row_for<'a>(rows: &'a [StatisticsRowView], key: &str) -> Option<&'a StatisticsRowView> {
    rows.iter().find(|row| row.key == key)
}

fn row_matches(row: &StatisticsRowView, keys: &[&str]) -> bool {
    keys.contains(&row.key)
}

fn section_title(c: &mut Canvas, lang: Lang, key: &str, x: f32, y: f32, w: f32, s: f32) {
    c.text(
        stat_text(lang, key),
        x + 2.0 * s,
        y,
        w - 4.0 * s,
        19.0 * s,
        13.5 * s,
        700,
        GOLD,
        Align::Left,
    );
}

fn compact_stat_row(c: &mut Canvas, row: &StatisticsRowView, x: f32, y: f32, w: f32, s: f32) {
    c.rrect(x, y + 1.0 * s, w, 27.0 * s, 6.0 * s, CARD_TOP.a(0.72));
    let label_w = w * 0.67;
    c.text(
        &row.label,
        x + 9.0 * s,
        y + 1.0 * s,
        label_w - 12.0 * s,
        26.0 * s,
        fitted_font_size(&row.label, label_w - 12.0 * s, 12.5 * s, 7.6 * s, 500),
        500,
        GREY,
        Align::Left,
    );
    c.text(
        &row.value,
        x + label_w,
        y + 1.0 * s,
        w - label_w - 8.0 * s,
        26.0 * s,
        fitted_font_size(&row.value, w - label_w - 10.0 * s, 13.0 * s, 9.0 * s, 650),
        650,
        GOLD,
        Align::Right,
    );
}

fn draw_grid_group(
    c: &mut Canvas,
    lang: Lang,
    rows: &[StatisticsRowView],
    title: &str,
    keys: &[&str],
    x: f32,
    y: f32,
    w: f32,
    gap: f32,
    s: f32,
) -> f32 {
    let count = rows.iter().filter(|row| row_matches(row, keys)).count();
    if count == 0 {
        return y;
    }
    section_title(c, lang, title, x, y, w, s);
    let mut cursor_y = y + 22.0 * s;
    let col_w = (w - gap) / 2.0;
    let mut column = 0;
    for (index, row) in rows.iter().filter(|row| row_matches(row, keys)).enumerate() {
        let cx = x + column as f32 * (col_w + gap);
        let width = if column == 0 && index + 1 == count {
            w
        } else {
            col_w
        };
        compact_stat_row(c, row, cx, cursor_y, width, s);
        column += 1;
        if column == 2 {
            column = 0;
            cursor_y += 33.0 * s;
        }
    }
    if column != 0 {
        cursor_y += 33.0 * s;
    }
    cursor_y + 3.0 * s
}

fn draw_single_group(
    c: &mut Canvas,
    lang: Lang,
    rows: &[StatisticsRowView],
    title: &str,
    keys: &[&str],
    x: f32,
    y: f32,
    w: f32,
    s: f32,
) -> f32 {
    if !rows.iter().any(|row| row_matches(row, keys)) {
        return y;
    }
    section_title(c, lang, title, x, y, w, s);
    let mut cursor_y = y + 22.0 * s;
    for row in rows.iter().filter(|row| row_matches(row, keys)) {
        compact_stat_row(c, row, x, cursor_y, w, s);
        cursor_y += 30.0 * s;
    }
    cursor_y + 4.0 * s
}

fn draw_finance_column(
    c: &mut Canvas,
    lang: Lang,
    rows: &[StatisticsRowView],
    title: &str,
    prefix: &str,
    x: f32,
    title_y: f32,
    row_scroll: f32,
    w: f32,
    s: f32,
) -> f32 {
    let count = rows
        .iter()
        .filter(|row| row.key.starts_with(prefix))
        .count();
    if count == 0 {
        return 0.0;
    }
    section_title(c, lang, title, x, title_y, w, s);
    let mut cursor_y = title_y + 27.0 * s - row_scroll;
    for row in rows.iter().filter(|row| row.key.starts_with(prefix)) {
        // Keep the sticky heading clear of partial rows in the independently clamped columns.
        if cursor_y >= title_y + 22.0 * s {
            compact_stat_row(c, row, x, cursor_y, w, s);
        }
        cursor_y += 30.0 * s;
    }
    27.0 * s + count as f32 * 30.0 * s + 4.0 * s
}

fn draw_feature_card(
    c: &mut Canvas,
    label: &str,
    value: &str,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
) {
    c.rrect(
        x,
        y,
        w,
        h,
        10.0 * s,
        Paint::Linear(CARD_TOP, CARD_BOTTOM, x, y, x + w, y + h),
    );
    c.rrect_line(x, y, w, h, 10.0 * s, 0.85 * s, LINE.a(0.06));
    c.text(
        label,
        x + 12.0 * s,
        y + 7.0 * s,
        w - 24.0 * s,
        20.0 * s,
        fitted_font_size(label, w - 24.0 * s, 12.0 * s, 7.8 * s, 500),
        500,
        GREY,
        Align::Left,
    );
    c.text(
        value,
        x + 12.0 * s,
        y + 29.0 * s,
        w - 24.0 * s,
        h - 34.0 * s,
        fitted_font_size(value, w - 26.0 * s, 19.0 * s, 12.0 * s, 700),
        700,
        GOLD,
        Align::Left,
    );
}

fn draw_progress_row(c: &mut Canvas, row: &StatisticsRowView, x: f32, y: f32, w: f32, s: f32) {
    c.text(
        &row.label,
        x + 2.0 * s,
        y,
        w * 0.7,
        18.0 * s,
        12.5 * s,
        500,
        GREY,
        Align::Left,
    );
    c.text(
        &row.value,
        x + w * 0.7,
        y,
        w * 0.29,
        18.0 * s,
        12.5 * s,
        650,
        GOLD,
        Align::Right,
    );
    let bar_y = y + 22.0 * s;
    c.rrect(
        x + 2.0 * s,
        bar_y,
        w - 4.0 * s,
        5.0 * s,
        2.5 * s,
        LINE.a(0.06),
    );
    if let Some(fill) = row.bar {
        c.rrect(
            x + 2.0 * s,
            bar_y,
            (w - 4.0 * s) * fill,
            5.0 * s,
            2.5 * s,
            GOLD,
        );
    }
}

fn draw_level_bar(
    c: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    fill: f32,
    s: f32,
    segments: Option<u32>,
) {
    c.rrect(x, y, w, 5.0 * s, 2.5 * s, LINE.a(0.06));
    if let Some(count) = segments.filter(|count| (2..=10).contains(count)) {
        let segment_gap = 2.0 * s;
        let segment_w = (w - segment_gap * (count - 1) as f32) / count as f32;
        let filled = (fill.clamp(0.0, 1.0) * count as f32).round() as u32;
        for index in 0..count {
            let sx = x + index as f32 * (segment_w + segment_gap);
            c.rrect(
                sx,
                y,
                segment_w,
                5.0 * s,
                (2.5 * s).min(segment_w / 2.0),
                if index < filled { GOLD } else { LINE.a(0.06) },
            );
        }
    } else {
        c.rrect(x, y, w * fill.clamp(0.0, 1.0), 5.0 * s, 2.5 * s, GOLD);
    }
}

fn draw_level_row(c: &mut Canvas, row: &StatisticsRowView, x: f32, y: f32, w: f32, s: f32) {
    c.text(
        &row.label,
        x + 2.0 * s,
        y,
        w * 0.64,
        18.0 * s,
        fitted_font_size(&row.label, w * 0.64, 12.5 * s, 8.0 * s, 500),
        500,
        GREY,
        Align::Left,
    );
    c.text(
        &row.value,
        x + w * 0.66,
        y,
        w * 0.33,
        18.0 * s,
        12.5 * s,
        650,
        GOLD,
        Align::Right,
    );
    draw_level_bar(
        c,
        x + 2.0 * s,
        y + 22.0 * s,
        w - 4.0 * s,
        row.bar.unwrap_or(0.0),
        s,
        if row.key == "stats.special_meter" {
            None
        } else {
            row.ratio.map(|(_, total)| total)
        },
    );
}

fn draw_development_comparison(
    c: &mut Canvas,
    lang: Lang,
    model: &StatisticsModel,
    x: f32,
    mut y: f32,
    w: f32,
    gap: f32,
    s: f32,
) -> f32 {
    if let Some(relationship) = row_for(&model.rows, "stats.relationship") {
        c.rrect(
            x,
            y,
            w,
            82.0 * s,
            11.0 * s,
            Paint::Linear(CARD_DONE_TOP, CARD_BOTTOM, x, y, x + w, y + 82.0 * s),
        );
        c.rrect_line(x, y, w, 82.0 * s, 11.0 * s, 1.0 * s, GOLD.a(0.34));
        c.text(
            &relationship.label,
            x + 13.0 * s,
            y + 7.0 * s,
            w * 0.7,
            20.0 * s,
            11.0 * s,
            600,
            GREY,
            Align::Left,
        );
        c.text(
            &relationship.value,
            x + w * 0.72,
            y + 7.0 * s,
            w * 0.25,
            20.0 * s,
            12.0 * s,
            700,
            GOLD,
            Align::Right,
        );
        if let Some(detail) = model.relationship_detail.as_deref() {
            c.text(
                detail,
                x + 13.0 * s,
                y + 28.0 * s,
                w - 26.0 * s,
                16.0 * s,
                fitted_font_size(detail, w - 30.0 * s, 9.5 * s, 7.0 * s, 500),
                500,
                DIM,
                Align::Left,
            );
        }
        draw_level_bar(
            c,
            x + 13.0 * s,
            y + 58.0 * s,
            w - 26.0 * s,
            relationship.bar.unwrap_or(0.0),
            s,
            None,
        );
        y += 94.0 * s;
    }
    let panel_w = (w - gap) / 2.0;
    for (column, (owner_key, value_index)) in
        [("stats.owner.jason", 0usize), ("stats.owner.lucia", 1usize)]
            .into_iter()
            .enumerate()
    {
        let px = x + column as f32 * (panel_w + gap);
        c.rrect(
            px,
            y,
            panel_w,
            30.0 * s + model.development_comparison.len() as f32 * 50.0 * s,
            10.0 * s,
            Rgba(0.12, 0.11, 0.15, 0.9),
        );
        c.rrect_line(
            px,
            y,
            panel_w,
            30.0 * s + model.development_comparison.len() as f32 * 50.0 * s,
            10.0 * s,
            0.85 * s,
            LINE.a(0.06),
        );
        c.text(
            stat_text(lang, owner_key),
            px + 11.0 * s,
            y + 5.0 * s,
            panel_w - 22.0 * s,
            20.0 * s,
            12.0 * s,
            700,
            WHITE,
            Align::Left,
        );
        let mut row_y = y + 31.0 * s;
        for row in &model.development_comparison {
            let (value, fill, ratio) = if value_index == 0 {
                (row.jason.as_deref(), row.jason_bar, row.jason_ratio)
            } else {
                (row.lucia.as_deref(), row.lucia_bar, row.lucia_ratio)
            };
            c.text(
                &row.label,
                px + 11.0 * s,
                row_y,
                panel_w * 0.62,
                17.0 * s,
                fitted_font_size(&row.label, panel_w * 0.62, 10.0 * s, 7.6 * s, 500),
                500,
                GREY,
                Align::Left,
            );
            c.text(
                value.unwrap_or("—"),
                px + panel_w * 0.65,
                row_y,
                panel_w * 0.31 - 10.0 * s,
                17.0 * s,
                12.5 * s,
                650,
                GOLD,
                Align::Right,
            );
            draw_level_bar(
                c,
                px + 11.0 * s,
                row_y + 22.0 * s,
                panel_w - 22.0 * s,
                fill.unwrap_or(0.0),
                s,
                if row.key == "stats.special_meter" {
                    None
                } else {
                    ratio.map(|(_, total)| total)
                },
            );
            row_y += 50.0 * s;
        }
    }
    y + 30.0 * s + model.development_comparison.len() as f32 * 50.0 * s
}

fn draw_finance_summary(
    c: &mut Canvas,
    rows: &[StatisticsRowView],
    x: f32,
    y: f32,
    w: f32,
    gap: f32,
    s: f32,
) -> f32 {
    let col_w = (w - gap) / 2.0;
    for (index, row) in rows.iter().enumerate() {
        let column = index % 2;
        let row_index = index / 2;
        let col_w = if column == 0 && index + 1 == rows.len() {
            w
        } else {
            col_w
        };
        draw_feature_card(
            c,
            &row.label,
            &row.value,
            x + column as f32 * (col_w + gap),
            y + row_index as f32 * 68.0 * s,
            col_w,
            60.0 * s,
            s,
        );
    }
    y + rows.len().div_ceil(2) as f32 * 68.0 * s
}

fn wanted_row_value<'a>(rows: &'a [StatisticsRowView], key: &str, level: u16) -> Option<&'a str> {
    rows.iter()
        .find(|row| row.key == key && row.item_index == Some(level))
        .map(|row| row.value.as_str())
}

fn draw_wanted_table(
    c: &mut Canvas,
    lang: Lang,
    rows: &[StatisticsRowView],
    x: f32,
    y: f32,
    w: f32,
    s: f32,
) -> f32 {
    let col_widths = [0.14, 0.27, 0.22, 0.37];
    let headers = [
        "stats.wanted.level",
        "stats.wanted.times",
        "stats.wanted.escapes",
        "stats.wanted.time_cumulative",
    ];
    let mut cx = x;
    for (index, key) in headers.into_iter().enumerate() {
        let cw = w * col_widths[index];
        c.text(
            stat_text(lang, key),
            cx + 3.0 * s,
            y,
            cw - 6.0 * s,
            25.0 * s,
            fitted_font_size(stat_text(lang, key), cw - 8.0 * s, 9.0 * s, 6.8 * s, 600),
            600,
            GREY,
            if index == 0 {
                Align::Left
            } else {
                Align::Center
            },
        );
        cx += cw;
    }
    let mut cy = y + 27.0 * s;
    for level in 1..=6u16 {
        c.rrect(x, cy, w, 25.0 * s, 5.0 * s, Rgba(0.10, 0.095, 0.12, 0.5));
        let values = [
            format!("{level} ★"),
            wanted_row_value(rows, "stats.wanted_reached_level", level)
                .unwrap_or("—")
                .to_string(),
            wanted_row_value(rows, "stats.wanted_evaded_level", level)
                .unwrap_or("—")
                .to_string(),
            wanted_row_value(rows, "stats.wanted_time_level", level)
                .unwrap_or("—")
                .to_string(),
        ];
        let mut cx = x;
        for (index, value) in values.iter().enumerate() {
            let cw = w * col_widths[index];
            c.text(
                value,
                cx + 3.0 * s,
                cy,
                cw - 6.0 * s,
                25.0 * s,
                fitted_font_size(value, cw - 8.0 * s, 9.5 * s, 7.0 * s, 500),
                500,
                if value == "—" { DIM } else { GOLD },
                if index == 0 {
                    Align::Left
                } else {
                    Align::Center
                },
            );
            cx += cw;
        }
        cy += 28.0 * s;
    }
    cy + 2.0 * s
}

fn draw_equipment_row(
    c: &mut Canvas,
    lang: Lang,
    row: &StatisticsRowView,
    x: f32,
    y: f32,
    w: f32,
    s: f32,
) {
    let acquired = row.value == stat_text(lang, "stats.yes");
    c.rrect(x, y, w, 30.0 * s, 7.0 * s, CARD_TOP.a(0.72));
    c.text(
        &row.label,
        x + 10.0 * s,
        y,
        w * 0.72,
        30.0 * s,
        fitted_font_size(&row.label, w * 0.7, 12.5 * s, 9.0 * s, 500),
        500,
        GREY,
        Align::Left,
    );
    c.text(
        stat_text(
            lang,
            if acquired {
                "stats.equipment.acquired"
            } else {
                "stats.equipment.not_acquired"
            },
        ),
        x + w * 0.72,
        y,
        w * 0.28 - 30.0 * s,
        30.0 * s,
        12.0 * s,
        600,
        if acquired { COMPLETE_GREEN } else { DIM },
        Align::Right,
    );
    if acquired {
        check(c, x + w - 15.0 * s, y + 15.0 * s, 5.0 * s, COMPLETE_GREEN);
    }
}

fn statistics_content_page(
    c: &mut Canvas,
    lang: Lang,
    model: &StatisticsModel,
    owner: crate::game_stats::Owner,
    category: crate::game_stats::Category,
    scroll_row: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    half_w: f32,
    gap: f32,
    s: f32,
) -> StatisticsLayout {
    if model.rows.is_empty()
        && !model.profile.present()
        && model.development_comparison.is_empty()
        && model.overview_progress.is_empty()
        && model.finance_summary.is_empty()
    {
        let empty_w = (w * 0.85).min(680.0 * s);
        let empty_h = 76.0 * s;
        let empty_x = x + (w - empty_w) * 0.5;
        let empty_y = y + (h - empty_h) * 0.5;
        c.rrect(
            empty_x,
            empty_y,
            empty_w,
            empty_h,
            12.0 * s,
            Paint::Linear(
                CARD_TOP,
                CARD_BOTTOM,
                empty_x,
                empty_y,
                empty_x,
                empty_y + empty_h,
            ),
        );
        c.rrect_line(
            empty_x,
            empty_y,
            empty_w,
            empty_h,
            12.0 * s,
            0.9 * s,
            LINE.a(0.06),
        );
        let message = if model.source_note.is_empty() {
            stat_text(lang, "stats.no_save")
        } else {
            stat_text(lang, "stats.no_values")
        };
        c.text(
            message,
            empty_x + 16.0 * s,
            empty_y + 12.0 * s,
            empty_w - 32.0 * s,
            empty_h - 24.0 * s,
            fitted_font_size(message, empty_w - 36.0 * s, 15.0 * s, 9.0 * s, 500),
            500,
            GREY,
            Align::Center,
        );
        return StatisticsLayout::default();
    }
    let virtual_bottom;
    match category {
        crate::game_stats::Category::Overview => {
            let count = model.rows.len();
            let cols = 2;
            let card_w = (w - gap) / 2.0;
            let pitch = 96.0 * s;
            let card_h = 86.0 * s;
            let max_rows = count.div_ceil(cols);
            let cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            for index in 0..count {
                let row = &model.rows[index];
                let col = index % cols;
                let line = index / cols;
                let cx = x + col as f32 * (card_w + gap);
                let cy = cursor_y + line as f32 * pitch;
                let card_w = if col == 0 && index + 1 == count {
                    w
                } else {
                    card_w
                };
                c.rrect(
                    cx,
                    cy,
                    card_w,
                    card_h,
                    11.0 * s,
                    Paint::Linear(CARD_TOP, CARD_BOTTOM, cx, cy, cx + card_w, cy + card_h),
                );
                c.rrect_line(cx, cy, card_w, card_h, 11.0 * s, 0.85 * s, LINE.a(0.06));
                c.text(
                    &row.label,
                    cx + 13.0 * s,
                    cy + 8.0 * s,
                    card_w - 26.0 * s,
                    20.0 * s,
                    fitted_font_size(&row.label, card_w - 28.0 * s, 12.5 * s, 8.0 * s, 500),
                    500,
                    GREY,
                    Align::Left,
                );
                c.text(
                    &row.value,
                    cx + 13.0 * s,
                    cy + 37.0 * s,
                    card_w - 26.0 * s,
                    31.0 * s,
                    fitted_font_size(&row.value, card_w - 28.0 * s, 22.0 * s, 12.5 * s, 700),
                    700,
                    if model.stale { GOLD_DEEP } else { GOLD },
                    Align::Left,
                );
            }
            let mut cursor_y = cursor_y + max_rows as f32 * pitch + 4.0 * s;
            if owner == crate::game_stats::Owner::General && !model.overview_progress.is_empty() {
                section_title(c, lang, "stats.section.progress", x, cursor_y, w, s);
                cursor_y += 23.0 * s;
                for row in &model.overview_progress {
                    draw_progress_row(c, row, x + 3.0 * s, cursor_y, w - 6.0 * s, s);
                    cursor_y += 36.0 * s;
                }
            }
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
        crate::game_stats::Category::Development => {
            let mut cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            if owner == crate::game_stats::Owner::General {
                cursor_y = draw_development_comparison(c, lang, model, x, cursor_y, w, gap, s);
            } else {
                let development_keys = [
                    "stats.strength_level",
                    "stats.cardio_level",
                    "stats.focus_level",
                    "stats.special_meter",
                ];
                let count = model
                    .rows
                    .iter()
                    .filter(|row| row_matches(row, &development_keys))
                    .count();
                if count > 0 {
                    section_title(c, lang, "stats.section.development", x, cursor_y, w, s);
                    cursor_y += 24.0 * s;
                    for row in model
                        .rows
                        .iter()
                        .filter(|row| row_matches(row, &development_keys))
                    {
                        draw_level_row(c, row, x + 4.0 * s, cursor_y, w - 8.0 * s, s);
                        cursor_y += 48.0 * s;
                    }
                    cursor_y += 5.0 * s;
                }
                if model.profile.present() {
                    model.profile.draw(c, lang, x, cursor_y, w, s);
                    cursor_y += criminal_profile::HEIGHT * s;
                }
                let ability_keys = [
                    "stats.overpowers_health",
                    "stats.overpowers_stamina",
                    "stats.overpowers_focus",
                ];
                let boost_keys = [
                    "stats.buffs_health",
                    "stats.buffs_stamina",
                    "stats.buffs_focus",
                ];
                let ability_count = model
                    .rows
                    .iter()
                    .filter(|row| row_matches(row, &ability_keys))
                    .count();
                let boost_count = model
                    .rows
                    .iter()
                    .filter(|row| row_matches(row, &boost_keys))
                    .count();
                let row_h = 30.0 * s;
                let panel_h = 24.0 * s + row_h * ability_count.max(boost_count) as f32 + 8.0 * s;
                for (column, (title, keys)) in [
                    ("stats.section.abilities", &ability_keys[..]),
                    ("stats.section.boosts", &boost_keys[..]),
                ]
                .into_iter()
                .enumerate()
                {
                    if (column == 0 && ability_count == 0) || (column == 1 && boost_count == 0) {
                        continue;
                    }
                    let px = x + column as f32 * (half_w + gap);
                    section_title(c, lang, title, px, cursor_y, half_w, s);
                    let mut py = cursor_y + 22.0 * s;
                    for row in model.rows.iter().filter(|row| row_matches(row, keys)) {
                        compact_stat_row(c, row, px, py, half_w, s);
                        py += row_h;
                    }
                }
                cursor_y += panel_h;
            }
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
        crate::game_stats::Category::Finances => {
            let scroll_px = scroll_row as f32 * STAT_SCROLL_STEP * s;
            let summary_h = model.finance_summary.len().div_ceil(2) as f32 * 68.0 * s;
            let note_h = if model.finance_overlap_note.is_some() {
                23.0 * s
            } else {
                0.0
            };
            let columns_y = y + summary_h + note_h;
            let heading_y = (columns_y - scroll_px).max(y);
            let row_scroll = (scroll_px - summary_h - note_h).max(0.0);
            c.clip_rect(x, y, w, h);
            draw_finance_summary(c, &model.finance_summary, x, y - scroll_px, w, gap, s);
            if let Some(note) = model.finance_overlap_note.as_deref() {
                c.text(
                    note,
                    x + 2.0 * s,
                    y + summary_h - scroll_px,
                    w - 4.0 * s,
                    20.0 * s,
                    fitted_font_size(note, w - 8.0 * s, 11.5 * s, 7.0 * s, 400),
                    400,
                    DIM,
                    Align::Left,
                );
            }
            let income_count = model
                .rows
                .iter()
                .filter(|row| row.key.starts_with("stats.earned_"))
                .count();
            let expense_count = model
                .rows
                .iter()
                .filter(|row| row.key.starts_with("stats.spent_"))
                .count();
            let body_height = (h - 27.0 * s).max(0.0);
            let income_scroll =
                row_scroll.min((income_count as f32 * 30.0 * s + 4.0 * s - body_height).max(0.0));
            let expense_scroll =
                row_scroll.min((expense_count as f32 * 30.0 * s + 4.0 * s - body_height).max(0.0));
            let half_w = if income_count == 0 || expense_count == 0 {
                w
            } else {
                half_w
            };
            let income_height = draw_finance_column(
                c,
                lang,
                &model.rows,
                "stats.section.income",
                "stats.earned_",
                x,
                heading_y,
                income_scroll,
                half_w,
                s,
            );
            let expense_height = draw_finance_column(
                c,
                lang,
                &model.rows,
                "stats.section.expenses",
                "stats.spent_",
                x + w - half_w,
                heading_y,
                expense_scroll,
                half_w,
                s,
            );
            let columns_height = income_height.max(expense_height);
            c.clear_clip();
            virtual_bottom = columns_y + columns_height;
        }
        crate::game_stats::Category::Combat => {
            let mut cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.combat",
                &[
                    "stats.kills_total",
                    "stats.deaths",
                    "stats.shots_fired",
                    "stats.headshots",
                    "stats.kills_enemies",
                    "stats.kills_law",
                    "stats.kills_civilians",
                    "stats.kills_animals",
                    "stats.incapacitated_law",
                    "stats.incapacitated_enemies",
                    "stats.stealth_takedowns",
                    "stats.kills_armed",
                    "stats.kills_driveby",
                    "stats.kills_runover",
                    "stats.kills_vehicle_weapon",
                    "stats.time_stealth",
                    "stats.time_cover",
                ],
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            cursor_y += 3.0 * s;
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.crime",
                &[
                    "stats.holdups",
                    "stats.vaults_robbed",
                    "stats.safe_robberies",
                    "stats.vaults_unique",
                    "stats.heat_areas",
                    "stats.arrests",
                ],
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            cursor_y += 3.0 * s;
            let police_keys = [
                "stats.wanted_reached_any",
                "stats.wanted_evaded_any",
                "stats.wanted_time_any",
            ];
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.police",
                &police_keys,
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            let wanted_rows = model.rows.iter().any(|row| {
                matches!(
                    row.key,
                    "stats.wanted_reached_level"
                        | "stats.wanted_evaded_level"
                        | "stats.wanted_time_level"
                )
            });
            if wanted_rows {
                c.text(
                    stat_text(lang, "stats.wanted.time_note"),
                    x + 2.0 * s,
                    cursor_y,
                    w - 4.0 * s,
                    18.0 * s,
                    fitted_font_size(
                        stat_text(lang, "stats.wanted.time_note"),
                        w - 8.0 * s,
                        8.5 * s,
                        7.0 * s,
                        400,
                    ),
                    400,
                    DIM,
                    Align::Left,
                );
                cursor_y += 20.0 * s;
                cursor_y = draw_wanted_table(c, lang, &model.rows, x, cursor_y, w, s);
            }
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
        crate::game_stats::Category::Travel => {
            let mut cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            let overlap_note = stat_text(lang, "stats.travel.overlap_note");
            c.text(
                overlap_note,
                x + 2.0 * s,
                cursor_y,
                w - 4.0 * s,
                17.0 * s,
                fitted_font_size(overlap_note, w - 8.0 * s, 11.5 * s, 7.0 * s, 400),
                400,
                DIM,
                Align::Left,
            );
            cursor_y += 19.0 * s;
            let distances = [
                "stats.distance_total",
                "stats.distance_vehicles",
                "stats.distance_foot",
                "stats.distance_walking",
                "stats.distance_running",
                "stats.distance_land",
                "stats.distance_air",
                "stats.distance_water",
                "stats.distance_swimming",
                "stats.distance_underwater",
            ];
            let times = [
                "stats.time_on_foot",
                "stats.time_in_vehicles",
                "stats.time_walking",
                "stats.time_jogging",
                "stats.time_running",
                "stats.time_sprinting",
                "stats.time_swimming",
                "stats.time_underwater",
                "stats.time_aircraft",
                "stats.time_watercraft",
                "stats.time_parachute",
            ];
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.distance",
                &distances,
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.travel_time",
                &times,
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.vehicles",
                &[
                    "stats.stolen_vehicles",
                    "stats.stolen_by_slimjim",
                    "stats.stolen_by_window",
                ],
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
        crate::game_stats::Category::Activities => {
            let mut cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            let left_x = x;
            let right_x = x + half_w + gap;
            let sport = [
                "stats.workouts",
                "stats.races_won",
                "stats.race_medals",
                "stats.shooting_medals",
                "stats.pool_opponents",
                "stats.minigolf",
                "stats.video_games",
            ];
            let stunts = [
                "stats.challenges",
                "stats.stunts",
                "stats.stunt_jumps",
                "stats.under_bridges",
                "stats.knife_flights",
                "stats.base_jumps",
                "stats.drone_routes",
            ];
            let fishing = ["stats.fish_caught", "stats.fish_species", "stats.fish_lost"];
            let lifestyle = [
                "stats.meditations",
                "stats.cigarettes",
                "stats.drinks_consumed",
                "stats.food_consumed",
                "stats.dancing",
            ];
            let left_y = draw_single_group(
                c,
                lang,
                &model.rows,
                "stats.section.sport",
                &sport,
                left_x,
                cursor_y,
                half_w,
                s,
            );
            let right_y = draw_single_group(
                c,
                lang,
                &model.rows,
                "stats.section.stunts",
                &stunts,
                right_x,
                cursor_y,
                half_w,
                s,
            );
            let left_y = draw_single_group(
                c,
                lang,
                &model.rows,
                "stats.section.fishing",
                &fishing,
                left_x,
                left_y + 3.0 * s,
                half_w,
                s,
            );
            let right_y = draw_single_group(
                c,
                lang,
                &model.rows,
                "stats.section.lifestyle",
                &lifestyle,
                right_x,
                right_y + 3.0 * s,
                half_w,
                s,
            );
            cursor_y = left_y.max(right_y);
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
        crate::game_stats::Category::Collections => {
            let mut cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            let map_rows = [
                "stats.map_regions_revealed",
                "stats.map_named_regions_visited",
            ];
            let mut column = 0;
            for key in map_rows {
                if let Some(row) = row_for(&model.rows, key) {
                    let cx = x + column as f32 * (half_w + gap);
                    c.rrect(
                        cx,
                        cursor_y,
                        half_w,
                        66.0 * s,
                        10.0 * s,
                        Paint::Linear(
                            CARD_DONE_TOP,
                            CARD_BOTTOM,
                            cx,
                            cursor_y,
                            cx + half_w,
                            cursor_y + 66.0 * s,
                        ),
                    );
                    c.rrect_line(
                        cx,
                        cursor_y,
                        half_w,
                        66.0 * s,
                        10.0 * s,
                        0.9 * s,
                        GOLD.a(0.28),
                    );
                    c.text(
                        &row.label,
                        cx + 11.0 * s,
                        cursor_y + 6.0 * s,
                        half_w - 22.0 * s,
                        18.0 * s,
                        fitted_font_size(&row.label, half_w - 24.0 * s, 10.0 * s, 7.6 * s, 500),
                        500,
                        GREY,
                        Align::Left,
                    );
                    c.text(
                        &row.value,
                        cx + 11.0 * s,
                        cursor_y + 26.0 * s,
                        half_w - 22.0 * s,
                        18.0 * s,
                        11.0 * s,
                        650,
                        GOLD,
                        Align::Right,
                    );
                    draw_level_bar(
                        c,
                        cx + 11.0 * s,
                        cursor_y + 51.0 * s,
                        half_w - 22.0 * s,
                        row.bar.unwrap_or(0.0),
                        s,
                        None,
                    );
                    column += 1;
                }
            }
            if column > 0 {
                cursor_y += 78.0 * s;
            }
            let exploration = [
                "stats.discoverables",
                "stats.animals_photographed",
                "stats.vehicles_studied",
                "stats.weapons_studied",
                "stats.animals_studied",
            ];
            let collections = [
                "stats.collectibles",
                "stats.collectible_cards",
                "stats.collectible_sets",
                "stats.hoops_found",
            ];
            let has_left = model.rows.iter().any(|row| row_matches(row, &exploration));
            let has_right = model.rows.iter().any(|row| row_matches(row, &collections));
            let group_w = if has_left && has_right { half_w } else { w };
            let left_y = draw_single_group(
                c,
                lang,
                &model.rows,
                "stats.section.exploration",
                &exploration,
                x,
                cursor_y,
                group_w,
                s,
            );
            let right_y = draw_single_group(
                c,
                lang,
                &model.rows,
                "stats.section.collections",
                &collections,
                x + w - group_w,
                cursor_y,
                group_w,
                s,
            );
            cursor_y = left_y.max(right_y) + 3.0 * s;
            let equipment = [
                "stats.binoculars",
                "stats.flashlight",
                "stats.headphones",
                "stats.masks",
                "stats.metal_detector",
            ];
            let equipment_count = model
                .rows
                .iter()
                .filter(|row| row_matches(row, &equipment))
                .count();
            if equipment_count > 0 {
                section_title(c, lang, "stats.section.equipment", x, cursor_y, w, s);
                cursor_y += 23.0 * s;
                for row in model.rows.iter().filter(|row| row_matches(row, &equipment)) {
                    draw_equipment_row(c, lang, row, x, cursor_y, w, s);
                    cursor_y += 34.0 * s;
                }
            }
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
        crate::game_stats::Category::Records => {
            let mut cursor_y = y - scroll_row as f32 * STAT_SCROLL_STEP * s;
            c.clip_rect(x, y, w, h);
            let favorites = [
                "stats.favorite_weapon",
                "stats.favorite_vehicle",
                "stats.favorite_land_vehicle",
                "stats.favorite_watercraft",
                "stats.favorite_aircraft",
            ];
            let favorite_count = model
                .rows
                .iter()
                .filter(|row| row_matches(row, &favorites))
                .count();
            if favorite_count > 0 {
                section_title(c, lang, "stats.section.favorites", x, cursor_y, w, s);
                cursor_y += 24.0 * s;
                for (index, row) in model
                    .rows
                    .iter()
                    .filter(|row| row_matches(row, &favorites))
                    .enumerate()
                {
                    let col = index % 2;
                    let line = index / 2;
                    let cx = x + col as f32 * (half_w + gap);
                    let cy = cursor_y + line as f32 * 66.0 * s;
                    let width = if col == 0 && index + 1 == favorite_count {
                        w
                    } else {
                        half_w
                    };
                    draw_feature_card(c, &row.label, &row.value, cx, cy, width, 58.0 * s, s);
                }
                cursor_y += favorite_count.div_ceil(2) as f32 * 66.0 * s + 3.0 * s;
            }
            cursor_y = draw_grid_group(
                c,
                lang,
                &model.rows,
                "stats.section.personal_records",
                &["stats.fish_largest_species"],
                x,
                cursor_y,
                w,
                gap,
                s,
            );
            c.clear_clip();
            virtual_bottom = cursor_y;
        }
    }
    let scroll_offset = if category == crate::game_stats::Category::Finances {
        0.0
    } else {
        scroll_row as f32 * STAT_SCROLL_STEP * s
    };
    let content_h = (virtual_bottom + scroll_offset - y).max(0.0);
    let max_scroll = ((content_h - h).max(0.0) / (STAT_SCROLL_STEP * s)).ceil() as usize;
    // The input handler clamps the next scroll movement to this layout's maximum.
    StatisticsLayout { max_scroll }
}

#[cfg(test)]
fn completion_model(snapshot: &crate::stats::Snapshot, lang: Lang) -> CompletionModel {
    completion_model_with_save(snapshot, lang, None, None, false, false)
}

fn completion_model_with_save(
    snapshot: &crate::stats::Snapshot,
    lang: Lang,
    latest_save: Option<&crate::saves::LatestSave>,
    save_statistics: Option<&crate::game_stats::Snapshot>,
    latest_save_pending: bool,
    latest_save_checked: bool,
) -> CompletionModel {
    let words = completion_words(lang);
    let valid_percent = |value: &f32| value.is_finite() && (0.0..=100.5).contains(value);
    let total = snapshot
        .values
        .get(&crate::stats::TOTAL_PROGRESS)
        .or_else(|| snapshot.values.get(&0))
        .copied()
        .filter(valid_percent);
    let (status_text, status_color) = match snapshot.status {
        crate::stats::SnapshotStatus::Current => ("", DIM),
        crate::stats::SnapshotStatus::Scanning => (words.scanning, VIOLET),
        crate::stats::SnapshotStatus::Stale => (words.stale, GOLD_DEEP),
        crate::stats::SnapshotStatus::Unknown => (words.unavailable, DIM),
    };
    let rows: Vec<_> = crate::stats::CHECKLIST
        .iter()
        .map(|item| {
            let raw_percent = snapshot
                .values
                .get(&item.qualifier)
                .copied()
                .filter(valid_percent);
            let percent = raw_percent;
            let exact = save_statistics
                .filter(|_| item.qualifier != crate::stats::OPTIONAL_TASKS_QUALIFIER)
                .and_then(|save| {
                    save.completion_counters
                        .iter()
                        .find(|counter| counter.qualifier == item.qualifier)
                })
                .and_then(|counter| counter.exact.parse::<i128>().ok())
                .map(|count| count.max(0).min(item.target as i128) as u32);
            let value = exact.map_or_else(
                || checklist_value_text(item, percent, lang),
                |count| {
                    format!(
                        "{} / {}",
                        checklist_number(count, item.dollars, lang),
                        checklist_number(item.target, item.dollars, lang)
                    )
                },
            );
            CompletionRowView {
                label: checklist_label(item, lang),
                value,
                percent,
                // A stale snapshot still describes the last known state; the page dims it and
                // labels it stale rather than discarding completed-state markers.
                complete: completion_done(percent),
            }
        })
        .collect();
    let groups = std::array::from_fn(|index| {
        let (id, _, _) = crate::stats::CHECKLIST_GROUPS[index];
        let start = crate::stats::CHECKLIST
            .iter()
            .position(|item| item.group == id)
            .unwrap_or(0);
        let end = crate::stats::CHECKLIST
            .iter()
            .rposition(|item| item.group == id)
            .map_or(start, |last| last + 1);
        let total = end.saturating_sub(start);
        CompletionGroupView {
            label: completion_group_name(id, lang),
            weighted_progress: crate::stats::weighted_group_progress(id, &snapshot.values),
            total,
            start,
        }
    });
    let latest_save = latest_save
        .map(|save| {
            format!(
                "{} · {}",
                save.title,
                i18n::date_time_local(lang, save.modified_unix)
            )
        })
        .or_else(|| {
            save_statistics.map(|save| {
                format!(
                    "{} · {}",
                    save.slot,
                    i18n::date_time_local(lang, save.saved_at_unix)
                )
            })
        });
    let save_source_note = save_statistics.map(|save| {
        let source = if save.source.contains("LARP") {
            stat_text(lang, "stats.source_larp")
        } else {
            stat_text(lang, "stats.source_game_save")
        };
        let stale = if save.stale {
            format!(" · {}", stat_text(lang, "stats.stale"))
        } else {
            String::new()
        };
        format!(
            "{} · {source} · {}{stale}",
            save.slot,
            stat_text(lang, "stats.save_not_active")
        )
    });
    let save_status = if latest_save_pending {
        words.checking_saves
    } else if latest_save_checked && latest_save.is_none() {
        words.no_valid_save
    } else {
        ""
    };
    CompletionModel {
        total,
        total_text: total.map_or_else(
            || words.unknown.to_string(),
            |v| localized_percent(v, lang, 2),
        ),
        save_total: save_statistics
            .and_then(|save| save.overall_completion_percent)
            .filter(valid_percent)
            .map(|v| localized_percent(v, lang, 2)),
        stale: snapshot.status == crate::stats::SnapshotStatus::Stale,
        status_text,
        status_color,
        legend: words.legend,
        latest_save,
        save_source_note,
        save_status,
        rows,
        groups,
    }
}

fn completion_page(
    c: &mut Canvas,
    lang: Lang,
    model: &CompletionModel,
    scroll_row: usize,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    s: f32,
) -> CompletionLayout {
    let words = completion_words(lang);
    let hero_h = 112.0 * s;
    c.rrect(
        x,
        y,
        w,
        hero_h,
        13.0 * s,
        Paint::Linear(CARD_TOP, CARD_BOTTOM, x, y, x, y + hero_h),
    );
    c.rrect_line(x, y, w, hero_h, 13.0 * s, 1.0 * s, LINE);
    let live_label = if model.stale {
        words.total
    } else {
        stat_text(lang, "stats.progress.live_completion")
    };
    c.text(
        live_label,
        x + 16.0 * s,
        y + 5.0 * s,
        w * 0.29,
        19.0 * s,
        fitted_font_size(live_label, w * 0.29, 13.0 * s, 9.0 * s, 600),
        600,
        WHITE,
        Align::Left,
    );
    c.text(
        &model.total_text,
        x + 16.0 * s,
        y + 20.0 * s,
        w * 0.38,
        42.0 * s,
        fitted_font_size(&model.total_text, w * 0.38, 36.4 * s, 22.0 * s, 700),
        700,
        if model.total.is_some() {
            if model.stale {
                GOLD.a(0.58)
            } else {
                GOLD
            }
        } else {
            DIM
        },
        Align::Left,
    );
    if let Some(save_total) = model.save_total.as_deref() {
        let label = stat_text(lang, "stats.progress.save_completion");
        let sx = x + w * 0.32;
        let sw = w * 0.24;
        c.text(
            label,
            sx,
            y + 5.0 * s,
            sw,
            19.0 * s,
            fitted_font_size(label, sw, 13.0 * s, 9.0 * s, 600),
            600,
            GREY,
            Align::Left,
        );
        c.text(
            save_total,
            sx,
            y + 20.0 * s,
            sw,
            42.0 * s,
            25.0 * s,
            700,
            WHITE,
            Align::Left,
        );
    }
    if !model.status_text.is_empty() {
        let state_font = fitted_font_size(model.status_text, w * 0.38, 11.0 * s, 8.0 * s, 600);
        let state_w =
            (crate::text::width(model.status_text, state_font, 600) + 22.0 * s).min(w * 0.42);
        c.rrect(
            x + w - state_w - 12.0 * s,
            y + 6.0 * s,
            state_w,
            22.0 * s,
            13.0 * s,
            model.status_color.a(0.16),
        );
        c.text(
            model.status_text,
            x + w - state_w - 12.0 * s,
            y + 6.0 * s,
            state_w,
            22.0 * s,
            state_font,
            600,
            model.status_color,
            Align::Center,
        );
    }
    let bar_x = x + 16.0 * s;
    let info_x = x + w * 0.58;
    let info_w = w * 0.42 - 16.0 * s;
    c.text(
        words.latest_save,
        info_x,
        y + 30.0 * s,
        info_w,
        14.0 * s,
        fitted_font_size(words.latest_save, info_w, 10.0 * s, 8.0 * s, 500),
        500,
        DIM,
        Align::Right,
    );
    let save_detail = model.latest_save.as_deref().unwrap_or(model.save_status);
    if !save_detail.is_empty() {
        let detail_font = fitted_font_size(save_detail, info_w, 11.0 * s, 7.5 * s, 500);
        c.text(
            save_detail,
            info_x,
            y + 44.0 * s,
            info_w,
            16.0 * s,
            detail_font,
            500,
            GREY,
            Align::Right,
        );
    }
    if let Some(source_note) = model.save_source_note.as_deref() {
        let source_w = w * 0.65;
        let source_font = fitted_font_size(source_note, source_w, 10.5 * s, 8.0 * s, 500);
        c.text(
            source_note,
            x + w * 0.32,
            y + 60.0 * s,
            source_w,
            15.0 * s,
            source_font,
            500,
            GREY,
            Align::Left,
        );
    }
    let bar_y = y + 80.0 * s;
    let bar_w = w - 32.0 * s;
    c.rrect(
        bar_x,
        bar_y,
        bar_w,
        5.0 * s,
        2.5 * s,
        if model.stale { TRACK.a(0.65) } else { TRACK },
    );
    if let Some(fill) = completion_fill(model.total) {
        c.rrect(
            bar_x,
            bar_y,
            bar_w * fill,
            5.0 * s,
            2.5 * s,
            if model.stale {
                Paint::Linear(
                    GOLD.a(0.55),
                    GOLD_DEEP.a(0.55),
                    bar_x,
                    bar_y,
                    bar_x + bar_w,
                    bar_y,
                )
            } else {
                gold(bar_x, bar_y, bar_x + bar_w, bar_y)
            },
        );
    }
    c.text(
        model.legend,
        x + 16.0 * s,
        y + 89.0 * s,
        w - 32.0 * s,
        18.0 * s,
        11.0 * s,
        400,
        GREY,
        Align::Left,
    );

    let gap_x = 12.0 * s;
    let list_y = y + COMPLETION_CONTENT_TOP * s;
    let list_h = (h - COMPLETION_CONTENT_TOP * s).max(0.0);
    let visible_rows = completion_visible_rows(list_h, s);
    let max_scroll = completion_scroll_max_for_height(h, s);
    let first_row = scroll_row.min(max_scroll);
    // The two shorter groups share the left column. Keep the 20-row group intact.
    let column_w = if max_scroll == 0 {
        (w - gap_x) / 2.0
    } else {
        (w - gap_x * 2.0) / 3.0
    };
    let left_rows = model.groups[0].total + model.groups[2].total;
    let left_pitch = ((list_h - gap_x - (2.0 * COMPLETION_GROUP_HEADER + 16.0) * s)
        / left_rows.max(1) as f32)
        .max(COMPLETION_ROW_PITCH * s);
    let first_h = (COMPLETION_GROUP_HEADER + 8.0) * s + model.groups[0].total as f32 * left_pitch;
    c.clip_rect(x, list_y, w, list_h);
    for (column, group) in model.groups.iter().enumerate() {
        let cx = x + (if max_scroll > 0 { column } else { column % 2 }) as f32 * (column_w + gap_x);
        let (list_y, list_h, pitch) = match column {
            _ if max_scroll > 0 => (list_y, list_h, COMPLETION_ROW_PITCH * s),
            0 => (list_y, first_h, left_pitch),
            1 => (list_y, list_h, COMPLETION_ROW_PITCH * s),
            _ => (
                list_y + first_h + gap_x,
                list_h - first_h - gap_x,
                left_pitch,
            ),
        };
        if list_h <= 0.0 {
            continue;
        }
        c.rrect(
            cx,
            list_y,
            column_w,
            list_h,
            10.0 * s,
            Paint::Linear(CARD_TOP, CARD_BOTTOM, cx, list_y, cx, list_y + list_h),
        );
        c.rrect_line(cx, list_y, column_w, list_h, 10.0 * s, s, LINE);
        let progress_label = group
            .weighted_progress
            .map(|value| completion_percent(value, lang))
            .unwrap_or_else(|| words.incomplete.to_string());
        c.text(
            group.label,
            cx + 10.0 * s,
            list_y + 3.0 * s,
            column_w * 0.58,
            18.0 * s,
            14.0 * s,
            600,
            WHITE,
            Align::Left,
        );
        c.text(
            &progress_label,
            cx + column_w * 0.58,
            list_y + 3.0 * s,
            column_w * 0.38 - 9.0 * s,
            18.0 * s,
            12.5 * s,
            600,
            if group.weighted_progress.is_some() {
                if model.stale {
                    GOLD_DEEP.a(0.58)
                } else {
                    GOLD_DEEP
                }
            } else {
                DIM
            },
            Align::Right,
        );
        c.line(
            cx + 9.0 * s,
            list_y + COMPLETION_GROUP_HEADER * s,
            cx + column_w - 9.0 * s,
            list_y + COMPLETION_GROUP_HEADER * s,
            1.0 * s,
            LINE,
        );

        for row in first_row..(first_row + visible_rows).min(group.total) {
            let index = group.start + row;
            let Some(item) = model.rows.get(index) else {
                continue;
            };
            let row_y = list_y + COMPLETION_GROUP_HEADER * s + (row - first_row) as f32 * pitch;
            let label_x = cx + 10.0 * s;
            // Reserve a small gap for the completion checkmark at the far right.
            let value_w = checklist_value_width(&item.value, s);
            let value_x = cx + column_w - 24.0 * s - value_w;
            let label_w = (value_x - label_x - 8.0 * s).max(0.0);
            c.text(
                &item.label,
                label_x,
                row_y + pitch * 0.5 - 10.0 * s,
                label_w,
                18.0 * s,
                fitted_font_size(&item.label, label_w, 13.0 * s, 9.0 * s, 500),
                500,
                if model.stale {
                    completion_label_color(item).a(0.62)
                } else {
                    completion_label_color(item)
                },
                Align::Left,
            );
            c.text(
                &item.value,
                value_x,
                row_y + pitch * 0.5 - 10.0 * s,
                value_w,
                18.0 * s,
                12.5 * s,
                500,
                if model.stale {
                    completion_value_color(item).a(0.62)
                } else {
                    completion_value_color(item)
                },
                Align::Right,
            );
            if item.complete {
                check(
                    c,
                    cx + column_w - 12.0 * s,
                    row_y + pitch * 0.5,
                    4.75 * s,
                    if model.stale {
                        COMPLETE_GREEN.a(0.62)
                    } else {
                        COMPLETE_GREEN
                    },
                );
            }
            if let Some(fill) = completion_activity_fill(item) {
                let bar_x = cx + 10.0 * s;
                let bar_y = row_y + pitch - 4.5 * s;
                let bar_w = column_w - 20.0 * s;
                let bar_h = 3.5 * s;
                c.rrect(
                    bar_x,
                    bar_y,
                    bar_w,
                    bar_h,
                    bar_h / 2.0,
                    if model.stale { TRACK.a(0.60) } else { TRACK },
                );
                let bar_color = if item.complete {
                    if model.stale {
                        COMPLETE_GREEN.a(0.62)
                    } else {
                        COMPLETE_GREEN
                    }
                } else if model.stale {
                    GOLD.a(0.52)
                } else {
                    GOLD
                };
                if fill > 0.0 {
                    c.rrect(
                        bar_x,
                        bar_y,
                        bar_w * fill,
                        bar_h,
                        bar_h / 2.0,
                        if item.complete {
                            Paint::Solid(bar_color)
                        } else if model.stale {
                            Paint::Linear(
                                GOLD.a(0.52),
                                GOLD_DEEP.a(0.52),
                                bar_x,
                                bar_y,
                                bar_x + bar_w,
                                bar_y,
                            )
                        } else {
                            gold(bar_x, bar_y, bar_x + bar_w, bar_y)
                        },
                    );
                }
            } else {
                let separator_y = row_y + pitch;
                c.line(
                    cx + 10.0 * s,
                    separator_y,
                    cx + column_w - 10.0 * s,
                    separator_y,
                    0.5 * s,
                    LINE.a(0.20),
                );
            }
        }
    }
    c.clear_clip();
    CompletionLayout {
        max_scroll,
        visible_count: completion_visible_count(first_row, visible_rows),
        total: model.rows.len(),
    }
}

/// The list.
pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    let completion = st.completion.then(|| {
        completion_model_with_save(
            &st.game_stats,
            lang,
            st.latest_save.as_ref(),
            st.save_statistics.as_deref(),
            st.latest_save_pending,
            st.latest_save_checked,
        )
    });
    let statistics = st.statistics.then(|| {
        let live_completion = (st.game_stats.status == crate::stats::SnapshotStatus::Current)
            .then(|| {
                st.game_stats
                    .values
                    .get(&crate::stats::TOTAL_PROGRESS)
                    .or_else(|| st.game_stats.values.get(&0))
                    .copied()
            })
            .flatten();
        statistics_model_with_live(
            lang,
            st.save_statistics.as_deref(),
            st.statistics_owner,
            st.statistics_category,
            live_completion,
        )
    });
    list_impl(
        lang,
        pack,
        p,
        icons,
        st,
        s,
        completion.as_ref(),
        statistics.as_ref(),
        true,
        true,
    )
}

fn list_impl<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
    completion: Option<&CompletionModel>,
    statistics: Option<&StatisticsModel>,
    draw_cards: bool,
    draw_range: bool,
) -> Canvas {
    let w = i18n::words(lang);
    let pad = 22.0 * s;
    let (cw, ch, gap) = (540.0 * s, 84.0 * s, 10.0 * s);
    let head = 104.0 * s;
    let tabs = 50.0 * s;
    let foot = 56.0 * s;
    let bw = pad * 2.0 + cw * 2.0 + gap;
    let bh = head + tabs + (ch + gap) * PER_COLUMN as f32 - gap + foot + pad;
    let m = 20.0 * s; // room for the shadow
    let mut c = Canvas::new(
        (bw + m * 2.0).ceil() as usize,
        (bh + m * 2.0).ceil() as usize,
    );
    let (x0, y0) = (m, m);
    c.shadow(x0, y0 + 6.0 * s, bw, bh, 22.0 * s, 18.0 * s, SHADOW);
    c.rrect(
        x0,
        y0,
        bw,
        bh,
        22.0 * s,
        Paint::Linear(PANEL_TOP.a(0.97), PANEL_BOTTOM.a(0.97), x0, y0, x0, y0 + bh),
    );
    c.rrect_line(x0, y0, bw, bh, 22.0 * s, 1.2 * s, LINE);

    let all = pack.all_ids(p.items.keys().copied());
    let total = all.len();
    let got = pack.unlocked_among(&all, p);
    let frac = if total > 0 {
        got as f32 / total as f32
    } else {
        0.0
    };

    // header
    let hx = x0 + pad;
    if let Some(logo) = crate::icons::project_logo() {
        c.image(logo, hx + 2.0 * s, y0 + 23.0 * s, 52.0 * s, 0.0, false);
    } else {
        emblem(&mut c, hx + 28.0 * s, y0 + 50.0 * s, 26.0 * s, true);
    }
    c.text(
        crate::project::credits(lang).project,
        hx + 68.0 * s,
        y0 + 22.0 * s,
        600.0 * s,
        40.0 * s,
        31.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    let mut sub = format!("{}   {}", w.title, i18n::fill(w.n_of_m, got, total));
    // A partial score map cannot establish the maximum for the displayed list.
    if !all.is_empty() && all.iter().all(|id| pack.score(*id).is_some()) {
        sub.push_str(&format!(
            "  ·  {} / {} G",
            pack.score_unlocked(&all, p),
            pack.score_total(&all)
        ));
    } else if pack.names.is_empty() {
        sub.push_str(&format!("  ·  {}", w.no_pack));
    } else if !pack.label.is_empty() {
        sub.push_str(&format!("  ·  {}", pack.label));
    }
    c.text(
        &sub,
        hx + 68.0 * s,
        y0 + 60.0 * s,
        700.0 * s,
        26.0 * s,
        16.0 * s,
        400,
        GREY,
        Align::Left,
    );
    // completion ring
    let (rx, ry, rr) = (x0 + bw - pad - 36.0 * s, y0 + 50.0 * s, 34.0 * s);
    c.arc(rx, ry, rr, 6.0 * s, 1.0, TRACK);
    c.arc(
        rx,
        ry,
        rr,
        6.0 * s,
        frac,
        gold(rx - rr, ry - rr, rx + rr, ry + rr),
    );
    c.text(
        &format!("{}%", crate::progress::rounded_percent(got, total)),
        rx - rr,
        ry - 14.0 * s,
        rr * 2.0,
        28.0 * s,
        17.0 * s,
        700,
        WHITE,
        Align::Center,
    );
    let ty = y0 + head;
    let end = x0 + bw - pad;
    let catalog = !st.credits && !st.completion && !st.statistics;
    c.line(hx, ty - 6.0 * s, end, ty - 6.0 * s, s, LINE);
    let mut tx = hx;
    for (name, active) in [
        (w.title, catalog),
        (stat_text(lang, "stats.tab"), st.statistics),
        (completion_words(lang).tab, st.completion),
        (crate::project::credits(lang).about_tab, st.credits),
    ] {
        let tw = crate::text::width(name, 17.0 * s, 700) + 10.0 * s;
        c.text(
            name,
            tx,
            ty,
            tw,
            34.0 * s,
            17.0 * s,
            700,
            if active { GOLD } else { GREY },
            Align::Center,
        );
        if active {
            c.rrect(tx, ty + 36.0 * s, tw, 3.0 * s, 1.5 * s, GOLD);
        }
        tx += tw + 22.0 * s;
    }
    if catalog {
        let counts = filter_counts(p, pack);
        let mut right = end;
        for (f, name, n) in [
            (Filter::Locked, w.locked, counts.locked),
            (Filter::Unlocked, w.unlocked, counts.unlocked),
            (Filter::All, w.all, counts.all),
        ] {
            let label = format!("{name}  {n}");
            let tw = crate::text::width(&label, 14.0 * s, 600) + 22.0 * s;
            right -= tw;
            let active = st.filter == f;
            c.rrect(
                right,
                ty + 2.0 * s,
                tw,
                32.0 * s,
                8.0 * s,
                if active { GOLD } else { CARD_TOP },
            );
            c.text(
                &label,
                right,
                ty + 2.0 * s,
                tw,
                32.0 * s,
                14.0 * s,
                600,
                if active { PANEL_BOTTOM } else { GREY },
                Align::Center,
            );
            right -= 6.0 * s;
        }
        let key = if !st.pad {
            "Space"
        } else if st.pad_ps {
            "Triangle"
        } else {
            "Y"
        };
        let kw = crate::text::width(key, 13.0 * s, 700) + 14.0 * s;
        debug_assert!(
            right - kw - 6.0 * s >= tx - 22.0 * s,
            "navigation overflow {}",
            lang.tag()
        );
        keycap(&mut c, right - kw - 6.0 * s, ty + 6.0 * s, key, s);
    }

    let gy = y0 + head + tabs;
    let rows = entries(p, pack, st.filter, st.expand_hidden);
    let list_max_scroll = rows.len().div_ceil(2).saturating_sub(PER_COLUMN);
    let mut credits_max_scroll = 0;
    let mut completion_layout = CompletionLayout::default();
    let mut statistics_layout = StatisticsLayout::default();
    if st.statistics {
        let content_x = x0 + pad;
        let content_y = gy + 8.0 * s;
        let content_w = bw - pad * 2.0;
        let content_h = (ch + gap) * PER_COLUMN as f32 - gap - 14.0 * s;
        statistics_layout = statistics_page(
            &mut c,
            lang,
            statistics.expect("statistics model prepared"),
            st.statistics_owner,
            st.statistics_category,
            st.statistics_scroll,
            content_x,
            content_y,
            content_w,
            content_h,
            s,
        );
    } else if st.completion {
        let content_x = x0 + pad;
        let content_y = gy + 8.0 * s;
        let content_w = bw - pad * 2.0;
        let content_h = (ch + gap) * PER_COLUMN as f32 - gap - 14.0 * s;
        completion_layout = completion_page(
            &mut c,
            lang,
            completion.expect("completion model is prepared for the completion page"),
            st.scroll_row,
            content_x,
            content_y,
            content_w,
            content_h,
            s,
        );
    } else if st.credits {
        let content_x = x0 + pad;
        let content_y = gy + 8.0 * s;
        let content_w = bw - pad * 2.0;
        let content_h = (ch + gap) * PER_COLUMN as f32 - gap - 14.0 * s;
        if st.credits_legal {
            credits_max_scroll = licenses_page(
                &mut c,
                lang,
                content_x,
                content_y,
                content_w,
                content_h,
                st.credits_scroll,
                s,
            );
        } else {
            credits_page(&mut c, lang, content_x, content_y, content_w, content_h, s);
        }
    } else {
        // Achievement cards.
        if rows.is_empty() {
            c.text(
                w.empty,
                x0,
                gy,
                bw,
                (ch + gap) * PER_COLUMN as f32,
                20.0 * s,
                400,
                DIM,
                Align::Center,
            );
        }
        if draw_cards {
            let scroll = st.scroll_position.clamp(0.0, list_max_scroll as f32);
            let first_row = scroll.floor() as usize;
            let last_row = (scroll.ceil() as usize + PER_COLUMN + 1).min(rows.len().div_ceil(2));
            let first_index = (first_row * 2).min(rows.len());
            let last_index = (last_row * 2).min(rows.len());
            c.clip_rect(
                x0 + pad,
                gy,
                bw - pad * 2.0,
                (ch + gap) * PER_COLUMN as f32 - gap,
            );
            for index in first_index..last_index {
                let x = x0 + pad + (index % 2) as f32 * (cw + gap);
                let y = gy + ((index / 2) as f32 - scroll) * (ch + gap);
                draw_cached_card(
                    &mut c,
                    lang,
                    pack,
                    p,
                    icons,
                    st,
                    rows[index],
                    index == st.selected,
                    x,
                    y,
                    cw,
                    ch,
                    s,
                );
            }
            c.clear_clip();
        }
    }

    if !st.credits {
        if let Some(id) = st.detail_id {
            let reveal = is_revealed(st, id) || pack.is_unlocked(p, id);
            detail_panel(
                &mut c,
                lang,
                pack,
                p,
                id,
                icons(id),
                reveal,
                st.detail_scroll_lines,
                x0,
                y0,
                bw,
                bh,
                s,
            );
        }
    }

    // Context-sensitive footer: show only actions available for the selected item/state.
    let fy = y0 + bh - pad - 30.0 * s;
    let d = i18n::detail_words(lang);
    let selected_entry = rows.get(st.selected).copied();
    let accept = if !st.pad {
        "Enter"
    } else if st.pad_ps {
        "Cross"
    } else {
        "A"
    };
    let back = if !st.pad {
        "Backspace"
    } else if st.pad_ps {
        "Circle"
    } else {
        "B"
    };
    let conceal = if !st.pad {
        "Delete"
    } else if st.pad_ps {
        "Square"
    } else {
        "X"
    };
    let tabs_key = if !st.pad {
        "Tab / Shift+Tab"
    } else if st.pad_ps {
        "L1 / R1"
    } else {
        "LB / RB"
    };
    let toggle_hint;
    let mut hints = Vec::new();
    if let Some(id) = st.detail_id {
        hints.push((back, d.action_back));
        if !st.pad || st.controller_toggle != 0 {
            toggle_hint = if st.pad {
                controller_toggle_hint(st)
            } else {
                st.key.clone()
            };
            hints.push((toggle_hint.as_str(), d.action_toggle_overlay));
        }
        if can_hide_spoiler(st, pack, p, id) {
            hints.push((conceal, d.action_hide_spoiler));
        }
        if detail_scroll_max(
            lang,
            pack,
            p,
            id,
            is_revealed(st, id) || pack.is_unlocked(p, id),
        ) > 0
        {
            hints.push(("↑ ↓", d.action_scroll));
        }
    } else {
        hints.push((tabs_key, d.action_filter));
        if st.credits {
            let t = crate::project::credits(lang);
            if !st.credits_legal {
                hints.push((accept, t.licenses));
            } else if credits_max_scroll > 0 {
                hints.push(("↑ ↓", t.scroll));
            }
        } else if st.statistics {
            hints.push(("← →", stat_text(lang, "stats.nav.category")));
            if !statistics.is_some_and(|model| model.global_only) {
                hints.push((
                    if !st.pad {
                        "Space"
                    } else if st.pad_ps {
                        "Triangle"
                    } else {
                        "Y"
                    },
                    stat_text(lang, "stats.nav.character"),
                ));
            }
            if statistics_layout.max_scroll > 0 {
                hints.push(("↑ ↓", d.action_scroll));
            }
        } else if st.completion {
            if completion_layout.max_scroll > 0 {
                hints.push(("↑ ↓", d.action_scroll));
            }
        } else if let Some(entry) = selected_entry {
            hints.push((if st.pad { "D-pad" } else { "← ↑ ↓ →" }, d.action_scroll));
            let action = match entry {
                ListEntry::HiddenGroup { .. } if st.expand_hidden => d.action_collapse,
                ListEntry::HiddenGroup { .. } => d.action_expand,
                ListEntry::Achievement(id)
                    if pack.is_hidden(id) && !pack.is_unlocked(p, id) && !is_revealed(st, id) =>
                {
                    d.action_reveal
                }
                ListEntry::Achievement(id) => {
                    if can_hide_spoiler(st, pack, p, id) {
                        hints.push((conceal, d.action_hide_spoiler));
                    }
                    d.action_details
                }
            };
            hints.push((accept, action));
        }
        hints.push((
            back,
            if st.credits_legal {
                d.action_back
            } else {
                d.action_close_overlay
            },
        ));
    }
    c.line(hx, fy - 12.0 * s, end, fy - 12.0 * s, s, LINE);
    let available = end
        - hx
        - if catalog && st.detail_id.is_none() {
            240.0 * s
        } else {
            0.0
        };
    let hint_width: f32 = hints
        .iter()
        .map(|(key, what)| {
            crate::text::width(key, 13.0 * s, 700)
                + crate::text::width(what, 12.5 * s, 500)
                + 35.0 * s
        })
        .sum();
    let hint_scale = s * (available / hint_width).min(1.0);
    let mut kx = hx;
    for (key, what) in hints {
        let s = hint_scale;
        kx += keycap(&mut c, kx, fy + 3.0 * s, key, s) + 6.0 * s;
        let tw = crate::text::width(what, 12.5 * s, 500);
        c.text(
            what,
            kx,
            fy,
            tw + 3.0 * s,
            30.0 * s,
            12.5 * s,
            500,
            Rgba::hex(0xc8c4ce),
            Align::Left,
        );
        kx += tw + 15.0 * s;
    }
    if draw_range && st.completion && completion_range_visible(completion_layout) {
        let words = completion_words(lang);
        let range = words
            .visible_count
            .replace("{count}", &completion_layout.visible_count.to_string())
            .replace("{total}", &completion_layout.total.to_string());
        c.text(
            &range,
            x0 + bw - pad - 240.0 * s,
            fy,
            240.0 * s,
            30.0 * s,
            13.0 * s,
            600,
            Rgba::hex(0xc8c4ce),
            Align::Right,
        );
    } else if draw_range
        && !st.credits
        && !st.completion
        && !st.statistics
        && st.detail_id.is_none()
    {
        let first_row = st.scroll_position.floor().max(0.0) as usize;
        let first_index = (first_row * 2).min(rows.len());
        let range_end = ((first_row + PER_COLUMN) * 2).min(rows.len());
        let range = if rows.is_empty() {
            d.visible_positions
                .replace("{start}", "0")
                .replace("{end}", "0")
                .replace("{total}", "0")
        } else {
            d.visible_positions
                .replace("{start}", &(first_index + 1).to_string())
                .replace("{end}", &range_end.to_string())
                .replace("{total}", &rows.len().to_string())
        };
        c.text(
            &range,
            x0 + bw - pad - 240.0 * s,
            fy,
            240.0 * s,
            30.0 * s,
            13.0 * s,
            600,
            Rgba::hex(0xc8c4ce),
            Align::Right,
        );
    }
    c
}

fn draw_cached_card<'a>(
    c: &mut Canvas,
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    entry: ListEntry,
    selected: bool,
    x: f32,
    y: f32,
    cw: f32,
    ch: f32,
    s: f32,
) {
    let w = i18n::words(lang);
    let (id, name, desc, secret, done, percent, score, unlocked_at) = match entry {
        ListEntry::Achievement(id) => {
            let e = p.get(id);
            let done = pack.is_unlocked(p, id);
            let reveal = is_revealed(st, id) || done;
            let (name, desc, secret) = label(w, pack, p, id, reveal);
            (
                Some(id),
                name,
                desc,
                secret,
                done,
                pack.percent(p, id),
                pack.score(id),
                e.unlocked_at,
            )
        }
        ListEntry::HiddenGroup { remaining } => (
            None,
            format!("{} ({remaining})", w.hidden_group),
            hidden_group_description(lang, st.pad, st.pad_ps, st.expand_hidden),
            true,
            false,
            0,
            None,
            0,
        ),
    };
    let top = if selected {
        Rgba::hex(0x433929)
    } else if done {
        CARD_DONE_TOP
    } else {
        CARD_TOP
    };
    c.rrect(
        x,
        y,
        cw,
        ch,
        14.0 * s,
        Paint::Linear(top, CARD_BOTTOM, x, y, x, y + ch),
    );
    let isz = 56.0 * s;
    let (ix, iy) = (x + 11.0 * s, y + (ch - isz) / 2.0);
    let (icx, icy) = (ix + isz / 2.0, iy + isz / 2.0);
    if secret {
        c.rrect(ix, iy, isz, isz, 12.0 * s, TRACK);
        lock(c, icx, icy, isz * 0.62, DIM);
    } else if let Some(img) = id.and_then(icons) {
        if done {
            c.rrect(
                ix - 2.5 * s,
                iy - 2.5 * s,
                isz + 5.0 * s,
                isz + 5.0 * s,
                14.0 * s,
                gold(ix, iy, ix + isz, iy + isz),
            );
        }
        c.image(img, ix, iy, isz, 12.0 * s, !done);
    } else {
        emblem(c, icx, icy, isz / 2.0, done);
    }
    if done {
        let (bx, by, br) = (ix + isz - 3.0 * s, iy + isz - 3.0 * s, 10.0 * s);
        c.circle(bx, by, br + 2.5 * s, CARD_BOTTOM);
        c.circle(bx, by, br, gold(bx - br, by - br, bx + br, by + br));
        check(c, bx, by, br, Rgba::hex(0x1a1720));
    }
    let tx = ix + isz + 14.0 * s;
    let right = 132.0 * s;
    let score = if secret { None } else { score };
    let has_bar = !done && percent > 0 && !secret;
    let ny = if desc.is_empty() {
        y + (ch - 26.0 * s) / 2.0 - if has_bar { 6.0 * s } else { 0.0 }
    } else {
        y + 12.0 * s
    };
    c.text(
        &name,
        tx,
        ny,
        cw - (tx - x) - right,
        26.0 * s,
        18.0 * s,
        600,
        if secret { GREY } else { WHITE },
        Align::Left,
    );
    let desc_right = if score.is_some() { 90.0 } else { 14.0 } * s;
    let desc_width = (cw - (tx - x) - desc_right).max(0.0);
    let (desc_first, desc_second) = wrap_two_lines(&desc, 13.0 * s, 400, desc_width);
    c.text(
        &desc_first,
        tx,
        y + 37.0 * s,
        desc_width,
        16.0 * s,
        13.0 * s,
        400,
        if secret { DIM } else { Rgba::hex(0xc8c4ce) },
        Align::Left,
    );
    if let Some(line) = desc_second {
        c.text(
            &line,
            tx,
            y + 52.0 * s,
            desc_width,
            16.0 * s,
            12.5 * s,
            400,
            if secret { DIM } else { Rgba::hex(0xc8c4ce) },
            Align::Left,
        );
    }
    let rx = x + cw - right - 12.0 * s;
    if let Some(score) = score {
        c.text(
            &format!("{score} G"),
            rx,
            y + 38.0 * s,
            right,
            22.0 * s,
            13.5 * s,
            600,
            if done { GOLD.a(0.9) } else { GREY },
            Align::Right,
        );
    }
    if done {
        if unlocked_at > 0 {
            c.text(
                &i18n::date_local(lang, unlocked_at),
                rx,
                ny,
                right,
                26.0 * s,
                11.5 * s,
                600,
                GOLD.a(0.9),
                Align::Right,
            );
        }
    } else if percent > 0 && !secret {
        let progress_text = id
            .and_then(|id| achievement_progress_text(id, percent, lang))
            .unwrap_or_else(|| format!("{percent}%"));
        c.text(
            &progress_text,
            rx,
            ny,
            right,
            26.0 * s,
            15.0 * s,
            700,
            GREY,
            Align::Right,
        );
        let (bx, by, bwid) = (tx, y + ch - 12.0 * s, cw - (tx - x) - 16.0 * s);
        c.rrect(bx, by, bwid, 4.0 * s, 2.0 * s, TRACK);
        let fw = (bwid * percent as f32 / 100.0).max(4.0 * s);
        c.rrect(bx, by, fw, 4.0 * s, 2.0 * s, gold(bx, by, bx + bwid, by));
    }
    let border = if selected {
        GOLD.a(0.9)
    } else if done {
        GOLD.a(0.22)
    } else {
        LINE
    };
    c.rrect_line(
        x,
        y,
        cw,
        ch,
        14.0 * s,
        if selected { 2.5 * s } else { 1.0 * s },
        border,
    );
}

const RETAINED_TILE_LIMIT: usize = 20;

/// Persistent UI buffers used by the game runtime while the main list scrolls. The static panel
/// and visible achievement cards are rasterized on cache misses, then composed by clipped blits.
#[derive(Default)]
pub struct RetainedList {
    base_key: Option<u64>,
    base: Option<Canvas>,
    frame: Option<Canvas>,
    tiles: HashMap<u64, Canvas>,
    tile_lru: VecDeque<u64>,
    completion_cache: Option<CompletionCache>,
    statistics_cache: Option<StatisticsCache>,
    statistics_frame_signature: Option<u64>,
}

fn retained_signature(
    lang: Lang,
    p: &Progress,
    st: &ListState,
    s: f32,
    include_controls: bool,
) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    lang.tag().hash(&mut h);
    s.to_bits().hash(&mut h);
    st.filter.hash(&mut h);
    st.expand_hidden.hash(&mut h);
    st.reveal_hidden.hash(&mut h);
    st.revealed_hidden.hash(&mut h);
    st.concealed_hidden.hash(&mut h);
    for (id, item) in &p.items {
        id.hash(&mut h);
        item.pct.hash(&mut h);
        item.unlocked_at.hash(&mut h);
    }
    if include_controls {
        st.selected.hash(&mut h);
        st.credits.hash(&mut h);
        st.credits_legal.hash(&mut h);
        st.credits_scroll.hash(&mut h);
        st.detail_id.hash(&mut h);
        st.detail_scroll_lines.hash(&mut h);
        st.pad.hash(&mut h);
        st.pad_ps.hash(&mut h);
        st.controller_toggle.hash(&mut h);
        st.key.hash(&mut h);
    }
    h.finish()
}

fn statistics_frame_signature(lang: Lang, p: &Progress, st: &ListState, s: f32) -> u64 {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    retained_signature(lang, p, st, s, true).hash(&mut hasher);
    st.statistics_owner.hash(&mut hasher);
    st.statistics_category.hash(&mut hasher);
    st.statistics_scroll.hash(&mut hasher);
    (st.game_stats.status as u8).hash(&mut hasher);
    st.game_stats
        .values
        .get(&crate::stats::TOTAL_PROGRESS)
        .or_else(|| st.game_stats.values.get(&0))
        .map(|value| value.to_bits())
        .hash(&mut hasher);
    if let Some(snapshot) = st.save_statistics.as_deref() {
        snapshot.generation.hash(&mut hasher);
        snapshot.slot.hash(&mut hasher);
        snapshot.title.hash(&mut hasher);
        snapshot.source.hash(&mut hasher);
        snapshot.saved_at_unix.hash(&mut hasher);
        snapshot.stale.hash(&mut hasher);
    }
    hasher.finish()
}

fn draw_visible_range(c: &mut Canvas, rows: &[ListEntry], st: &ListState, lang: Lang, s: f32) {
    let pad = 22.0 * s;
    let cw = 540.0 * s;
    let gap = 10.0 * s;
    let head = 104.0 * s;
    let tabs = 50.0 * s;
    let foot = 56.0 * s;
    let bw = pad * 2.0 + cw * 2.0 + gap;
    let bh = head + tabs + (84.0 * s + gap) * PER_COLUMN as f32 - gap + foot + pad;
    let (x0, y0) = (20.0 * s, 20.0 * s);
    let fy = y0 + bh - pad - 30.0 * s;
    let d = i18n::detail_words(lang);
    let first_row = st.scroll_position.floor().max(0.0) as usize;
    let first_index = (first_row * 2).min(rows.len());
    let range_end = ((first_row + PER_COLUMN) * 2).min(rows.len());
    let range = if rows.is_empty() {
        d.visible_positions
            .replace("{start}", "0")
            .replace("{end}", "0")
            .replace("{total}", "0")
    } else {
        d.visible_positions
            .replace("{start}", &(first_index + 1).to_string())
            .replace("{end}", &range_end.to_string())
            .replace("{total}", &rows.len().to_string())
    };
    c.text(
        &range,
        x0 + bw - pad - 240.0 * s,
        fy,
        240.0 * s,
        30.0 * s,
        13.0 * s,
        600,
        Rgba::hex(0xc8c4ce),
        Align::Right,
    );
}

impl RetainedList {
    pub fn render<'r, 'i>(
        &'r mut self,
        lang: Lang,
        pack: &Pack,
        p: &Progress,
        icons: &dyn Fn(u32) -> Option<&'i Image>,
        st: &ListState,
        s: f32,
    ) -> &'r Canvas {
        if !st.statistics {
            self.statistics_frame_signature = None;
        }
        // Non-list pages do not animate the achievement list. The completion model holds
        // localized strings and estimates, so rebuild it only when its input snapshot or
        // selected UI language changes.
        if st.credits || st.detail_id.is_some() {
            self.frame = Some(list(lang, pack, p, icons, st, s));
            return self.frame.as_ref().unwrap();
        }
        if st.statistics {
            let frame_signature = statistics_frame_signature(lang, p, st, s);
            let generation = st
                .save_statistics
                .as_ref()
                .map(|snapshot| snapshot.generation);
            let slot = st
                .save_statistics
                .as_ref()
                .map(|snapshot| snapshot.slot.clone());
            let title = st
                .save_statistics
                .as_ref()
                .map(|snapshot| snapshot.title.clone());
            let source = st
                .save_statistics
                .as_ref()
                .map(|snapshot| snapshot.source.clone());
            let saved_at_unix = st
                .save_statistics
                .as_ref()
                .map(|snapshot| snapshot.saved_at_unix);
            let stale = st
                .save_statistics
                .as_ref()
                .is_some_and(|snapshot| snapshot.stale);
            let live_completion = (st.game_stats.status == crate::stats::SnapshotStatus::Current)
                .then(|| {
                    st.game_stats
                        .values
                        .get(&crate::stats::TOTAL_PROGRESS)
                        .or_else(|| st.game_stats.values.get(&0))
                        .copied()
                })
                .flatten();
            let live_completion_bits = live_completion.map(f32::to_bits);
            let refresh = self.statistics_cache.as_ref().is_none_or(|cache| {
                cache.lang != lang
                    || cache.generation != generation
                    || cache.slot != slot
                    || cache.title != title
                    || cache.source != source
                    || cache.saved_at_unix != saved_at_unix
                    || cache.stale != stale
                    || cache.live_completion_bits != live_completion_bits
                    || cache.owner != st.statistics_owner
                    || cache.category != st.statistics_category
            });
            if refresh {
                self.statistics_cache = Some(StatisticsCache {
                    lang,
                    generation,
                    slot,
                    title,
                    source,
                    saved_at_unix,
                    stale,
                    live_completion_bits,
                    owner: st.statistics_owner,
                    category: st.statistics_category,
                    model: statistics_model_with_live(
                        lang,
                        st.save_statistics.as_deref(),
                        st.statistics_owner,
                        st.statistics_category,
                        live_completion,
                    ),
                });
            }
            if self.statistics_frame_signature != Some(frame_signature) {
                let model = &self.statistics_cache.as_ref().unwrap().model;
                self.frame = Some(list_impl(
                    lang,
                    pack,
                    p,
                    icons,
                    st,
                    s,
                    None,
                    Some(model),
                    true,
                    true,
                ));
                self.statistics_frame_signature = Some(frame_signature);
            }
            return self.frame.as_ref().unwrap();
        }
        if st.completion {
            let refresh = self.completion_cache.as_ref().is_none_or(|cache| {
                cache.lang != lang
                    || cache.snapshot != st.game_stats
                    || cache.latest_save != st.latest_save
                    || cache.save_statistics != st.save_statistics.as_deref().cloned()
                    || cache.latest_save_pending != st.latest_save_pending
                    || cache.latest_save_checked != st.latest_save_checked
            });
            if refresh {
                self.completion_cache = Some(CompletionCache {
                    lang,
                    snapshot: st.game_stats.clone(),
                    latest_save: st.latest_save.clone(),
                    save_statistics: st.save_statistics.as_deref().cloned(),
                    latest_save_pending: st.latest_save_pending,
                    latest_save_checked: st.latest_save_checked,
                    model: completion_model_with_save(
                        &st.game_stats,
                        lang,
                        st.latest_save.as_ref(),
                        st.save_statistics.as_deref(),
                        st.latest_save_pending,
                        st.latest_save_checked,
                    ),
                });
            }
            let model = &self.completion_cache.as_ref().unwrap().model;
            self.frame = Some(list_impl(
                lang,
                pack,
                p,
                icons,
                st,
                s,
                Some(model),
                None,
                true,
                true,
            ));
            return self.frame.as_ref().unwrap();
        }

        let base_key = retained_signature(lang, p, st, s, true);
        let tile_signature = retained_signature(lang, p, st, s, false);
        if self.base_key != Some(base_key) {
            self.base = Some(list_impl(
                lang, pack, p, icons, st, s, None, None, false, false,
            ));
            self.base_key = Some(base_key);
        }
        let base = self.base.as_ref().unwrap();
        if self
            .frame
            .as_ref()
            .is_none_or(|f| (f.w, f.h) != (base.w, base.h))
        {
            self.frame = Some(Canvas::new(base.w, base.h));
        }
        let frame = self.frame.as_mut().unwrap();
        frame.copy_from(base);

        let rows = entries(p, pack, st.filter, st.expand_hidden);
        let pad = 22.0 * s;
        let cw = 540.0 * s;
        let ch = 84.0 * s;
        let gap = 10.0 * s;
        let head = 104.0 * s;
        let tabs = 50.0 * s;
        let bw = pad * 2.0 + cw * 2.0 + gap;
        let (x0, y0) = (20.0 * s, 20.0 * s);
        let gy = y0 + head + tabs;
        let list_max_scroll = rows.len().div_ceil(2).saturating_sub(PER_COLUMN);
        let scroll = st.scroll_position.clamp(0.0, list_max_scroll as f32);
        let first_row = scroll.floor() as usize;
        let last_row = (scroll.ceil() as usize + PER_COLUMN + 1).min(rows.len().div_ceil(2));
        let first_index = (first_row * 2).min(rows.len());
        let last_index = (last_row * 2).min(rows.len());
        let view_h = (ch + gap) * PER_COLUMN as f32 - gap;
        frame.clip_rect(x0 + pad, gy, bw - pad * 2.0, view_h);

        for index in first_index..last_index {
            let entry = rows[index];
            let id = match entry {
                ListEntry::Achievement(id) => Some(id),
                ListEntry::HiddenGroup { .. } => None,
            };
            let image = id.and_then(icons);
            let mut key_hasher = std::collections::hash_map::DefaultHasher::new();
            tile_signature.hash(&mut key_hasher);
            entry.hash(&mut key_hasher);
            if let Some(img) = image {
                img.w.hash(&mut key_hasher);
                img.h.hash(&mut key_hasher);
                (img.px.as_ptr() as usize).hash(&mut key_hasher);
            }
            let selected = index == st.selected;
            selected.hash(&mut key_hasher);
            let key = key_hasher.finish();
            if !self.tiles.contains_key(&key) {
                let mut tile = Canvas::new(cw.ceil() as usize, ch.ceil() as usize);
                draw_cached_card(
                    &mut tile, lang, pack, p, icons, st, entry, selected, 0.0, 0.0, cw, ch, s,
                );
                self.tiles.insert(key, tile);
            }
            self.tile_lru.retain(|cached| *cached != key);
            self.tile_lru.push_back(key);
            while self.tile_lru.len() > RETAINED_TILE_LIMIT {
                if let Some(old) = self.tile_lru.pop_front() {
                    self.tiles.remove(&old);
                }
            }

            let col = index % 2;
            let row = index / 2;
            let x = x0 + pad + col as f32 * (cw + gap);
            let y = gy + (row as f32 - scroll) * (ch + gap);
            let tile = self.tiles.get(&key).unwrap();
            frame.blit(tile, x.round() as i32, y.round() as i32);
        }
        frame.clear_clip();
        draw_visible_range(frame, &rows, st, lang, s);
        frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use std::collections::{BTreeMap, BTreeSet};

    fn pack() -> Pack {
        let mut names = BTreeMap::new();
        names.insert(1, ("One".to_string(), "first".to_string()));
        names.insert(2, ("Two".to_string(), "second".to_string()));
        Pack {
            dir: None,
            ids: vec![1, 2, 3],
            hidden: BTreeSet::from([2]),
            names,
            gamerscore: BTreeMap::new(),
            label: String::new(),
            base_ids: Vec::new(),
            aggregate: None,
        }
    }

    #[test]
    fn retained_list_matches_full_render_and_invalidates_changed_state() {
        let mut names = BTreeMap::new();
        for id in 1..=25 {
            names.insert(
                id,
                (format!("Achievement {id}"), format!("Complete task {id}")),
            );
        }
        let pack = Pack {
            dir: None,
            ids: (1..=25).collect(),
            hidden: BTreeSet::from([2, 4, 6, 8]),
            names,
            gamerscore: BTreeMap::new(),
            label: String::new(),
            base_ids: Vec::new(),
            aggregate: None,
        };
        let mut progress = Progress::new();
        progress.apply(1, 100, 1_700_000_000);
        progress.apply(7, 42, 0);
        let no_icon = |_| None;
        let mut state = ListState {
            filter: Filter::All,
            credits: false,
            completion: false,
            statistics: false,
            statistics_owner: crate::game_stats::Owner::General,
            statistics_category: crate::game_stats::Category::Overview,
            statistics_scroll: 0,
            save_statistics: None,
            game_stats: Default::default(),
            credits_legal: false,
            credits_scroll: 0,
            reveal_hidden: false,
            expand_hidden: false,
            revealed_hidden: BTreeSet::new(),
            concealed_hidden: BTreeSet::new(),
            selected: 3,
            detail_id: None,
            detail_scroll_lines: 0,
            scroll_row: 0,
            scroll_position: 0.0,
            key: "F4".into(),
            pad: false,
            pad_ps: false,
            controller_toggle: 0x0302,
            latest_save: None,
            latest_save_pending: false,
            latest_save_checked: false,
        };
        assert_eq!(controller_toggle_hint(&state), "LB + RB + ↓");
        state.pad_ps = true;
        assert_eq!(controller_toggle_hint(&state), "L1 + R1 + ↓");
        state.pad_ps = false;
        let mut retained = RetainedList::default();
        for position in [0.0, 1.0, 2.0] {
            state.scroll_position = position;
            let full = list(Lang::En, &pack, &progress, &no_icon, &state, 1.0);
            let cached = retained.render(Lang::En, &pack, &progress, &no_icon, &state, 1.0);
            let a = full.bgra();
            let b = cached.bgra();
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                let delta = [0, 8, 16, 24]
                    .into_iter()
                    .map(|shift| (((a >> shift) & 255) as i32 - ((b >> shift) & 255) as i32).abs())
                    .max()
                    .unwrap();
                assert!(
                    delta <= 1,
                    "retained output differs by {delta} levels at position {position}, pixel {i}"
                );
            }
        }
        progress.apply(2, 100, 1_700_000_100);
        state.filter = Filter::Locked;
        state.selected = 0;
        state.scroll_position = 0.0;
        let full = list(Lang::Pl, &pack, &progress, &no_icon, &state, 1.0);
        let cached = retained.render(Lang::Pl, &pack, &progress, &no_icon, &state, 1.0);
        for (i, (a, b)) in full.bgra().iter().zip(cached.bgra()).enumerate() {
            let delta = [0, 8, 16, 24]
                .into_iter()
                .map(|shift| (((a >> shift) & 255) as i32 - ((b >> shift) & 255) as i32).abs())
                .max()
                .unwrap();
            assert!(
                delta <= 1,
                "changed state output differs by {delta} levels at pixel {i}"
            );
        }
        state.statistics = true;
        state.statistics_category = crate::game_stats::Category::Overview;
        state.save_statistics = Some(std::sync::Arc::new(crate::game_stats::Snapshot {
            slot: "SARC0001".into(),
            title: "Reference".into(),
            source: "fixture".into(),
            saved_at_unix: 1_765_152_000,
            story_progress_percent: 53.0,
            overall_completion_percent: None,
            stale: false,
            generation: 1,
            active_slot_confirmed: false,
            values: vec![crate::game_stats::Value {
                key: "stats.play_time",
                category: crate::game_stats::Category::Overview,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "90061000".into(),
                unit: crate::game_stats::Unit::Milliseconds,
                item_index: None,
            }],
            completion_counters: Vec::new(),
        }));
        let full = list(Lang::En, &pack, &progress, &no_icon, &state, 1.0);
        let expected = full.bgra().to_vec();
        let first_signature = {
            let frame = retained.render(Lang::En, &pack, &progress, &no_icon, &state, 1.0);
            assert_eq!(frame.bgra(), expected);
            frame as *const Canvas
        };
        let unchanged_signature = {
            let frame = retained.render(Lang::En, &pack, &progress, &no_icon, &state, 1.0);
            assert_eq!(frame.bgra(), expected);
            frame as *const Canvas
        };
        assert_eq!(
            first_signature, unchanged_signature,
            "an unchanged Statistics page should reuse its raster"
        );
        state.statistics_owner = crate::game_stats::Owner::Lucia;
        assert!(global_statistics_only(
            state.save_statistics.as_deref(),
            state.statistics_category
        ));
        let scoped = statistics_model(
            Lang::Pl,
            state.save_statistics.as_deref(),
            state.statistics_owner,
            state.statistics_category,
        );
        assert_eq!(scoped.rows[0].key, "stats.play_time");
        let full = list(Lang::Pl, &pack, &progress, &no_icon, &state, 1.0);
        let cached = retained.render(Lang::Pl, &pack, &progress, &no_icon, &state, 1.0);
        assert_eq!(
            full.bgra(),
            cached.bgra(),
            "owner/language changes must invalidate the statistics raster"
        );
        assert_eq!(state.statistics_owner, crate::game_stats::Owner::Lucia);
        assert!(retained.tiles.len() <= RETAINED_TILE_LIMIT);
    }

    #[test]
    fn hidden_stay_secret_until_unlocked() {
        let w = i18n::words(Lang::Ru);
        let mut p = Progress::new();
        let (n, d, secret) = label(w, &pack(), &p, 2, false);
        assert!(secret && n == w.hidden_name && d == w.hidden_desc);
        assert_eq!(label(w, &pack(), &p, 2, true).0, "Two");
        p.apply(2, 100, 5);
        assert_eq!(label(w, &pack(), &p, 2, false).0, "Two");
        assert_eq!(label(w, &pack(), &p, 3, false).0, "Достижение 3");
    }

    #[test]
    fn completion_percent_uses_localized_decimal_and_never_rounds_incomplete_to_done() {
        assert_eq!(completion_percent(41.5, Lang::Pl), "41,5%");
        assert_eq!(completion_percent(53.5, Lang::En), "53.5%");
        assert_eq!(completion_percent(0.0, Lang::Pl), "0%");
        assert_eq!(completion_percent(100.0, Lang::En), "100%");
        assert_eq!(completion_percent(99.96, Lang::En), "99.9%");
        assert!(!completion_done(Some(99.999)));
        assert!(completion_done(Some(100.0)));
        assert!(!completion_done(None));
        assert_eq!(completion_fill(Some(0.0)), None);
        assert!((completion_fill(Some(0.1)).unwrap() - 0.001).abs() < 0.00001);
    }

    #[test]
    fn completion_two_columns_fit_all_rows_and_scroll_count_is_accurate() {
        let content_h = 728.0;
        let visible_rows = completion_visible_rows(content_h - COMPLETION_CONTENT_TOP, 1.0);
        assert_eq!(visible_rows, 20);
        assert_eq!(completion_scroll_max(1.0), 0);
        assert_eq!(completion_scroll_max(1.333), 0);
        assert_eq!(completion_scroll_max(2.0), 0);
        assert_eq!(completion_visible_count(0, visible_rows), 35);
        assert_eq!(completion_visible_count(1, visible_rows), 32);

        let short_panel_h = 200.0;
        let short_rows = completion_visible_rows(short_panel_h, 1.0);
        assert_eq!(short_rows, 6);
        assert_eq!(
            completion_scroll_max_for_height(COMPLETION_CONTENT_TOP + short_panel_h, 1.0),
            14
        );
        assert_eq!(completion_visible_count(0, short_rows), 15);
        assert_eq!(completion_visible_count(14, short_rows), 6);
    }

    #[test]
    fn checklist_rows_show_one_primary_value_without_false_precision() {
        let meditation = &crate::stats::CHECKLIST[17];
        assert_eq!(
            checklist_value_text(meditation, Some(26.667), Lang::Pl),
            "≈ 4 / 15"
        );
        let money = &crate::stats::CHECKLIST[7];
        assert_eq!(checklist_value_text(money, Some(54.0), Lang::Pl), "54%");
        assert_eq!(checklist_value_text(money, Some(54.0), Lang::En), "54%");
        assert_eq!(
            checklist_value_text(&crate::stats::CHECKLIST[0], Some(41.5), Lang::En),
            "41.5%"
        );
        assert_eq!(
            checklist_value_text(meditation, Some(0.0), Lang::Pl),
            "0 / 15"
        );
        assert_eq!(
            checklist_value_text(meditation, Some(100.0), Lang::Pl),
            "15 / 15"
        );
        assert_eq!(checklist_value_text(meditation, None, Lang::Pl), "—");
        assert_eq!(
            checklist_value_text(&crate::stats::CHECKLIST[1], Some(56.0), Lang::En),
            "56%"
        );
    }

    #[test]
    fn achievement_count_reuses_only_the_runtime_correlated_mapping() {
        assert_eq!(
            achievement_progress_text(27, 22, Lang::En).as_deref(),
            Some("≈ 4 / 18")
        );
        assert_eq!(
            achievement_progress_text(27, 22, Lang::Pl).as_deref(),
            Some("≈ 4 / 18")
        );
        assert_eq!(achievement_progress_text(14, 26, Lang::En), None);
    }

    #[test]
    fn completion_summary_and_optional_task_explanation_cover_all_ui_languages() {
        for lang in i18n::ALL {
            let words = completion_words(lang);
            assert!(!words.total.is_empty());
            assert!(words.legend.contains('≈'));
            assert!(words.legend.contains('—'));
            assert!(words.legend.contains("100"));
            assert!(!words.incomplete.is_empty());
            assert!(!words.visible_count.is_empty());
            for group in 0..3 {
                assert!(!completion_group_name(group, lang).is_empty());
            }
            assert!(!checklist_label(&crate::stats::CHECKLIST[1], lang).is_empty());
        }
        assert_eq!(completion_words(Lang::Pl).total, "Ukończenie gry");
        assert_eq!(
            completion_words(Lang::En).unavailable,
            "Game stats unavailable"
        );
        assert_eq!(
            checklist_label(&crate::stats::CHECKLIST[1], Lang::De),
            "Optionale Aufgaben"
        );
        assert_eq!(
            checklist_label(&crate::stats::CHECKLIST[1], Lang::ZhTw),
            "達成 100% 所需的支線任務"
        );
        assert_eq!(completion_percent(53.5, Lang::Pl), "53,5%");
        assert_eq!(completion_percent(53.5, Lang::De), "53,5%");
        assert_eq!(completion_percent(53.5, Lang::En), "53.5%");
        assert_eq!(completion_percent(53.5, Lang::ZhCn), "53.5%");
    }

    #[test]
    fn completion_model_uses_only_live_stats_and_requires_full_group_data() {
        let mut snapshot = crate::stats::Snapshot {
            status: crate::stats::SnapshotStatus::Current,
            values: HashMap::from([(0, 41.596)]),
        };
        for item in &crate::stats::CHECKLIST {
            snapshot.values.insert(item.qualifier, 50.0);
        }
        snapshot
            .values
            .insert(crate::stats::OPTIONAL_TASKS_QUALIFIER, 100.0);
        snapshot
            .values
            .insert(crate::stats::CHECKLIST[17].qualifier, 26.667);
        let model = completion_model(&snapshot, Lang::Pl);
        assert!(model.status_text.is_empty());
        assert_eq!(model.total, Some(41.596));
        assert_eq!(model.rows.len(), 35);
        assert!(model.groups[0].weighted_progress.is_some());
        assert_eq!(completion_percent(77.449, Lang::Pl), "77,4%");
        assert_eq!(
            model.groups[1].weighted_progress,
            Some((19.0 * 50.0 + 26.667) / 20.0)
        );
        assert_eq!(model.rows[17].value, "≈ 4 / 15");
        assert_eq!(model.rows[1].value, "100%");
        assert_eq!(model.rows[1].percent, Some(100.0));
        assert!(model.rows[1].complete);
        assert!((model.groups[0].weighted_progress.unwrap() - 53.896_103).abs() < 0.001);

        let mut missing_optional = snapshot.clone();
        missing_optional
            .values
            .remove(&crate::stats::OPTIONAL_TASKS_QUALIFIER);
        let missing_model = completion_model(&missing_optional, Lang::En);
        assert_eq!(missing_model.rows[1].value, "—");
        assert!(!missing_model.rows[1].complete);
        assert_eq!(missing_model.groups[0].weighted_progress, None);

        let mut complete_snapshot = snapshot.clone();
        complete_snapshot
            .values
            .insert(crate::stats::CHECKLIST[0].qualifier, 100.0);
        let complete_model = completion_model(&complete_snapshot, Lang::Pl);
        assert!(complete_model.rows[0].complete);

        let mut stale_snapshot = complete_snapshot;
        stale_snapshot.status = crate::stats::SnapshotStatus::Stale;
        let stale_model = completion_model(&stale_snapshot, Lang::Pl);
        assert!(stale_model.status_text.contains("Poprzedni"));
        assert!(stale_model.stale);
        assert_eq!(stale_model.rows[0].percent, Some(100.0));
        assert!(stale_model.rows[0].complete);

        let mut unknown_snapshot = snapshot.clone();
        unknown_snapshot.status = crate::stats::SnapshotStatus::Unknown;
        let unknown_model = completion_model(&unknown_snapshot, Lang::Pl);
        assert_eq!(unknown_model.status_text, "Statystyki niedostępne");

        snapshot
            .values
            .remove(&crate::stats::CHECKLIST[0].qualifier);
        let partial = completion_model(&snapshot, Lang::En);
        assert_eq!(partial.groups[0].weighted_progress, None);
        assert_eq!(
            partial.groups[1].weighted_progress,
            model.groups[1].weighted_progress
        );
    }

    #[test]
    fn money_and_thresholds_fit_without_ellipsis_in_every_locale() {
        for lang in i18n::ALL {
            for s in [1.0, 1.333] {
                for item in &crate::stats::CHECKLIST {
                    let target = checklist_number(item.target, item.dollars, lang);
                    let value = format!("{target} / {target}");
                    let width = checklist_value_width(&value, s);
                    assert_eq!(crate::text::fit(&value, 12.5 * s, 500, width), value);
                    let label = checklist_label(item, lang);
                    let available = (539.0 - 42.0) * s - width;
                    let font = fitted_font_size(&label, available, 13.0 * s, 9.0 * s, 500);
                    assert_eq!(crate::text::fit(&label, font, 500, available), label);
                }
            }
        }
    }

    #[test]
    fn overall_precision_does_not_change_achievement_reports() {
        let mut progress = Progress::new();
        progress.apply(1, 41, 0);
        let live = crate::stats::Snapshot {
            status: crate::stats::SnapshotStatus::Current,
            values: HashMap::from([(0, 41.982204)]),
        };
        assert_eq!(completion_percent(41.982204, Lang::Pl), "42%");
        assert_eq!(completion_model(&live, Lang::Pl).total_text, "41,98%");
        assert_eq!(localized_percent(99.999, Lang::En, 2), "99.99%");
        assert_eq!(pack().percent(&progress, 1), 41);
    }

    #[test]
    fn completion_rows_cap_only_explicit_save_counters_and_keep_live_progress_separate() {
        let mut live = crate::stats::Snapshot::default();
        live.status = crate::stats::SnapshotStatus::Current;
        live.values
            .insert(crate::stats::CHECKLIST[3].qualifier, 50.0);
        let source = crate::game_stats::Snapshot {
            slot: "SARC".into(),
            title: "Reference".into(),
            source: "disk".into(),
            saved_at_unix: 1_765_152_000,
            story_progress_percent: 53.46,
            overall_completion_percent: Some(41.982204),
            stale: false,
            generation: 1,
            active_slot_confirmed: false,
            values: Vec::new(),
            completion_counters: vec![crate::game_stats::CompletionCounter {
                qualifier: crate::stats::CHECKLIST[3].qualifier,
                value_type: "int32",
                exact: "24".into(),
                unit: crate::game_stats::Unit::Count,
            }],
        };
        let model = completion_model_with_save(&live, Lang::En, None, Some(&source), false, false);
        let row = &model.rows[3];
        assert_eq!(model.save_total.as_deref(), Some("41.98%"));
        assert_eq!(model.total, None);
        assert_eq!(row.value, "22 / 22");
        assert_eq!(row.percent, Some(50.0));
        assert!(!row.complete);
        assert!(model.latest_save.as_deref().unwrap().contains("SARC"));
        assert!(model
            .save_source_note
            .as_deref()
            .unwrap()
            .contains(crate::game_stats::label(Lang::En, "stats.save_not_active")));

        let overview = statistics_model_with_live(
            Lang::Pl,
            Some(&source),
            crate::game_stats::Owner::General,
            crate::game_stats::Category::Overview,
            Some(41.596),
        );
        assert_eq!(overview.overview_progress[0].value, "41,6%");
        assert_eq!(overview.overview_progress[1].value, "41,98%");
        assert_eq!(
            overview.overview_progress[0].key,
            "stats.progress.last_completion"
        );
        let mut optional_only = source;
        optional_only.completion_counters[0].qualifier = crate::stats::OPTIONAL_TASKS_QUALIFIER;
        optional_only.completion_counters[0].exact = "109".into();
        let mut optional_live = live.clone();
        optional_live
            .values
            .insert(crate::stats::OPTIONAL_TASKS_QUALIFIER, 50.0);
        let model = completion_model_with_save(
            &optional_live,
            Lang::En,
            None,
            Some(&optional_only),
            false,
            false,
        );
        assert_eq!(model.rows[1].value, "50%");
    }

    #[test]
    fn latest_disk_save_is_presented_separately_from_live_completion() {
        let snapshot = crate::stats::Snapshot {
            status: crate::stats::SnapshotStatus::Current,
            values: HashMap::from([(crate::stats::TOTAL_PROGRESS, 41.596)]),
        };
        let saved = crate::saves::LatestSave {
            title: "Autosave".into(),
            modified_unix: 1_797_273_720,
        };
        let model =
            completion_model_with_save(&snapshot, Lang::Pl, Some(&saved), None, false, true);
        assert_eq!(model.total, Some(41.596));
        assert_eq!(
            model.latest_save.as_deref(),
            Some(
                format!(
                    "Autosave · {}",
                    i18n::date_time_local(Lang::Pl, saved.modified_unix)
                )
                .as_str()
            )
        );
        assert!(model.save_status.is_empty());

        let pending = completion_model_with_save(&snapshot, Lang::En, None, None, true, false);
        assert_eq!(pending.save_status, "Checking…");
        let missing = completion_model_with_save(&snapshot, Lang::En, None, None, false, true);
        assert_eq!(missing.save_status, "No valid save found");
    }

    #[test]
    fn completion_zero_values_are_dim_and_completed_rows_are_green() {
        let row = CompletionRowView {
            label: "test".into(),
            value: "0%".into(),
            percent: Some(0.0),
            complete: false,
        };
        assert_eq!(completion_value_color(&row), ZERO_PROGRESS);
        let row = CompletionRowView {
            value: "100%".into(),
            percent: Some(100.0),
            complete: true,
            ..row
        };
        assert_eq!(completion_value_color(&row), COMPLETE_GREEN);
    }

    #[test]
    fn completion_activity_labels_distinguish_unknown_zero_progress_and_done() {
        let row = CompletionRowView {
            label: "test".into(),
            value: "—".into(),
            percent: None,
            complete: false,
        };
        assert_eq!(completion_label_color(&row), DIM);
        let row = CompletionRowView {
            value: "0 / 15".into(),
            percent: Some(0.0),
            ..row
        };
        assert_eq!(completion_label_color(&row), ZERO_PROGRESS);
        let row = CompletionRowView {
            value: "≈ 3 / 15".into(),
            percent: Some(20.0),
            ..row
        };
        assert_eq!(completion_label_color(&row), WHITE);
        let row = CompletionRowView {
            value: "15 / 15".into(),
            percent: Some(100.0),
            complete: true,
            ..row
        };
        assert_eq!(completion_label_color(&row), COMPLETE_GREEN);
    }

    #[test]
    fn completion_bars_cover_started_and_completed_but_not_zero_or_unknown() {
        let row = CompletionRowView {
            label: "test".into(),
            value: "—".into(),
            percent: None,
            complete: false,
        };
        assert_eq!(completion_activity_fill(&row), None);
        let row = CompletionRowView {
            value: "0 / 15".into(),
            percent: Some(0.0),
            ..row
        };
        assert_eq!(completion_activity_fill(&row), None);
        let row = CompletionRowView {
            value: "≈ 3 / 15".into(),
            percent: Some(20.0),
            ..row
        };
        assert_eq!(completion_activity_fill(&row), Some(0.2));
        let row = CompletionRowView {
            value: "15 / 15".into(),
            percent: Some(100.0),
            complete: true,
            ..row
        };
        assert_eq!(completion_activity_fill(&row), Some(1.0));
    }

    #[test]
    fn completion_range_is_only_shown_when_content_scrolls() {
        assert!(!completion_range_visible(CompletionLayout {
            max_scroll: 0,
            visible_count: 35,
            total: 35,
        }));
        assert!(completion_range_visible(CompletionLayout {
            max_scroll: 1,
            visible_count: 32,
            total: 35,
        }));
    }

    #[test]
    fn hidden_group_hint_tracks_device_and_expanded_state() {
        assert_eq!(
            hidden_group_description(Lang::Pl, false, false, false),
            "Enter — Rozwiń"
        );
        assert_eq!(
            hidden_group_description(Lang::En, true, false, true),
            "A — Collapse"
        );
        assert_eq!(
            hidden_group_description(Lang::En, true, true, false),
            "Cross — Expand"
        );
    }

    #[test]
    fn revealed_secret_uses_its_real_progress_status() {
        let d = i18n::detail_words(Lang::Pl);
        assert_eq!(detail_status(&d, false, 0, true), d.secret);
        assert_eq!(detail_status(&d, false, 37, false), d.in_progress);
        assert_eq!(detail_status(&d, false, 0, false), d.locked);
        assert_eq!(detail_status(&d, true, 100, false), d.unlocked);
    }

    #[test]
    fn detail_modal_is_compact_and_about_sixty_two_percent_wide() {
        let pck = pack();
        let p = Progress::new();
        let g = detail_geometry(Lang::Pl, &pck, &p, 1, true, 20.0, 20.0, 1134.0, 974.0, 1.0);
        assert!((g.mw / 1134.0 - 0.62).abs() < 0.001);
        assert!(
            g.mh < 360.0,
            "short achievement details should not retain the old tall panel"
        );
        assert!((g.mx - (20.0 + (1134.0 - g.mw) / 2.0)).abs() < 0.01);
    }

    #[test]
    fn credits_and_embedded_license_pages_render_in_all_languages() {
        let progress = Progress::new();
        for lang in i18n::ALL {
            let pck = crate::pack::builtin(lang);
            let mut state = ListState {
                credits: true,
                completion: false,
                statistics: false,
                statistics_owner: crate::game_stats::Owner::General,
                statistics_category: crate::game_stats::Category::Overview,
                statistics_scroll: 0,
                save_statistics: None,
                game_stats: Default::default(),
                credits_legal: false,
                credits_scroll: 0,
                filter: Filter::All,
                reveal_hidden: false,
                expand_hidden: false,
                revealed_hidden: BTreeSet::new(),
                concealed_hidden: BTreeSet::new(),
                selected: 0,
                detail_id: None,
                detail_scroll_lines: 0,
                scroll_row: 0,
                scroll_position: 0.0,
                key: "F4".into(),
                pad: false,
                pad_ps: false,
                controller_toggle: 0x0302,
                latest_save: None,
                latest_save_pending: false,
                latest_save_checked: false,
            };
            let page = list(lang, &pck, &progress, &|_| None, &state, 0.9);
            state.credits_legal = true;
            let legal = list(lang, &pck, &progress, &|_| None, &state, 0.9);
            assert_eq!((page.w, page.h), (legal.w, legal.h));
            assert!(license_scroll_max(lang, 948.6, 611.1, 0.9) > 0);

            state.credits = false;
            state.credits_legal = false;
            state.filter = Filter::All;
            let catalog_page = list(lang, &pck, &progress, &|_| None, &state, 0.9);
            assert!(catalog_page.w > 900 && catalog_page.h > 700);
            state.detail_id = Some(14);
            let detail_page = list(lang, &pck, &progress, &|_| None, &state, 0.9);
            assert_eq!(
                (catalog_page.w, catalog_page.h),
                (detail_page.w, detail_page.h)
            );
            state.detail_id = None;
            for expected in [Filter::Unlocked, Filter::Locked] {
                cycle_filter(&mut state);
                assert_eq!(state.filter, expected);
                assert!(!state.credits);
                assert!(!state.completion);
                assert!(!state.statistics);
            }
            advance_tab(&mut state);
            assert!(state.statistics);
            assert!(!state.completion);
            advance_tab(&mut state);
            assert!(state.completion);
            assert!(!state.credits);
            advance_tab(&mut state);
            assert!(state.credits);
            retreat_tab(&mut state);
            assert!(!state.credits);
            assert!(state.completion);
            retreat_tab(&mut state);
            assert!(state.statistics);
            assert!(!state.completion);
            retreat_tab(&mut state);
            assert_eq!(state.filter, Filter::Locked);
            cycle_filter(&mut state);
            assert_eq!(state.filter, Filter::All);
            retreat_tab(&mut state);
            assert!(state.credits);
            advance_tab(&mut state);
            assert!(!state.credits);
            assert_eq!(state.filter, Filter::All);
        }
        assert!(crate::project::MIT_LICENSE.contains("Permission is hereby granted"));
        assert!(crate::project::THIRD_PARTY_NOTICES.contains("serde_json 1.0.157"));
        assert_eq!(crate::project::VERSION, "v3.0.0");
        assert_eq!(crate::project::UPSTREAM_VERSION, "2.1.0");
        assert_eq!(
            crate::project::PROJECT_GITHUB_URL,
            "https://github.com/AliAkczaa/gta-vi-achievements-enhanced"
        );
    }

    #[test]
    fn long_descriptions_keep_the_second_line() {
        let max_width = crate::text::width("A long first line", 12.0, 400);
        let (first, second) = wrap_two_lines(
            "A long first line with a useful ending",
            12.0,
            400,
            max_width,
        );
        assert_eq!(first, "A long first line");
        assert_eq!(second.as_deref(), Some("with a useful ending"));
    }

    #[test]
    fn scroll_easing_depends_on_elapsed_time_not_frame_count() {
        let advance = |frames: usize| {
            let dt = 1.0 / frames as f32;
            (0..frames).fold(0.0, |position, _| scroll_step(position, 4.0, dt))
        };
        let at_30_hz = advance(30);
        let at_60_hz = advance(60);
        let at_120_hz = advance(120);
        assert!((at_30_hz - at_60_hz).abs() < 0.0001);
        assert!((at_60_hz - at_120_hz).abs() < 0.0001);
        assert!(at_120_hz > 3.99);
    }

    #[test]
    fn long_detail_description_is_preserved_and_scrollable() {
        let mut pck = pack();
        let description = (0..180)
            .map(|n| format!("condition{n}"))
            .collect::<Vec<_>>()
            .join(" ");
        pck.names
            .insert(1, ("A long but complete title".into(), description.clone()));
        let mut p = Progress::new();
        p.apply(1, 37, 0);

        assert_eq!(detail_description(Lang::En, &pck, &p, 1, true), description);
        assert!(detail_scroll_max(Lang::En, &pck, &p, 1, true) > 0);

        let state = ListState {
            credits: false,
            completion: false,
            statistics: false,
            statistics_owner: crate::game_stats::Owner::General,
            statistics_category: crate::game_stats::Category::Overview,
            statistics_scroll: 0,
            save_statistics: None,
            game_stats: Default::default(),
            credits_legal: false,
            credits_scroll: 0,
            filter: Filter::All,
            reveal_hidden: false,
            expand_hidden: false,
            revealed_hidden: BTreeSet::new(),
            concealed_hidden: BTreeSet::new(),
            selected: 0,
            detail_id: Some(1),
            detail_scroll_lines: detail_scroll_max(Lang::En, &pck, &p, 1, true),
            scroll_row: 0,
            scroll_position: 0.0,
            key: "F4".into(),
            pad: false,
            pad_ps: false,
            controller_toggle: 0x0302,
            latest_save: None,
            latest_save_pending: false,
            latest_save_checked: false,
        };
        let canvas = list(Lang::En, &pck, &p, &|_| None, &state, 1.0);
        assert!(canvas.w > 1000 && canvas.h > 800);
    }

    #[test]
    fn long_toast_grows_instead_of_truncating_the_layout() {
        let w = i18n::words(Lang::En);
        let short = toast_with_stats(
            w,
            "Short name",
            Some("Short description"),
            None,
            1,
            55,
            Some(10),
            None,
            1.0,
        );
        let long_name =
            "A complete achievement title that wraps onto several lines without losing words";
        let long_description = (0..45)
            .map(|n| format!("description{n}"))
            .collect::<Vec<_>>()
            .join(" ");
        let long = toast_with_stats(
            w,
            long_name,
            Some(&long_description),
            None,
            9,
            55,
            Some(10),
            Some((165, 1000)),
            1.0,
        );
        assert!(long.h > short.h + 80);
    }

    #[test]
    fn filters_and_collapsed_hidden_group() {
        let mut p = Progress::new();
        p.apply(1, 100, 1);
        p.apply(9, 40, 1); // the pack does not know 9: shown after its own
        assert_eq!(visible(&p, &pack(), Filter::All), vec![1, 2, 3, 9]);
        assert_eq!(visible(&p, &pack(), Filter::Unlocked), vec![1]);
        assert_eq!(visible(&p, &pack(), Filter::Locked), vec![2, 3, 9]);
        assert_eq!(
            filter_counts(&p, &pack()),
            FilterCounts {
                all: 4,
                unlocked: 1,
                locked: 3
            }
        );
        assert_eq!(
            entries(&p, &pack(), Filter::All, false),
            vec![
                ListEntry::Achievement(1),
                ListEntry::Achievement(3),
                ListEntry::Achievement(9),
                ListEntry::HiddenGroup { remaining: 1 },
            ]
        );
        assert_eq!(
            entries(&p, &pack(), Filter::Locked, true),
            vec![
                ListEntry::Achievement(3),
                ListEntry::Achievement(9),
                ListEntry::HiddenGroup { remaining: 1 },
                ListEntry::Achievement(2),
            ]
        );
        assert_eq!(Filter::Locked.next(), Filter::All);
        assert_eq!(Filter::All.next(), Filter::Unlocked);
        assert_eq!(crate::progress::rounded_percent(8, 55), 15);
        assert_eq!(crate::progress::rounded_percent(18, 55), 33);
        assert_eq!(crate::progress::rounded_percent(0, 0), 0);

        p.apply(2, 100, 2);
        assert_eq!(filter_counts(&p, &pack()).unlocked, 2);
        assert_eq!(filter_counts(&p, &pack()).locked, 2);
        assert!(entries(&p, &pack(), Filter::All, false).contains(&ListEntry::Achievement(2)));
        assert!(entries(&p, &pack(), Filter::Unlocked, false).contains(&ListEntry::Achievement(2)));
        assert!(!entries(&p, &pack(), Filter::Locked, false)
            .iter()
            .any(|row| matches!(row, ListEntry::HiddenGroup { .. })));
    }

    #[test]
    fn current_eight_of_fifty_five_counts_and_secret_transition() {
        let pck = crate::pack::builtin(Lang::Pl);
        let mut p = Progress::new();
        let hidden: Vec<u32> = pck.hidden.iter().copied().take(5).collect();
        let ordinary: Vec<u32> = pck
            .ids
            .iter()
            .copied()
            .filter(|id| !pck.is_hidden(*id))
            .take(3)
            .collect();
        assert_eq!(hidden.len(), 5);
        assert_eq!(ordinary.len(), 3);
        for id in hidden.iter().chain(&ordinary) {
            p.apply(*id, 100, 0);
        }
        assert_eq!(
            filter_counts(&p, &pck),
            FilterCounts {
                all: 55,
                unlocked: 8,
                locked: 47
            }
        );
        let all_rows = entries(&p, &pck, Filter::All, false);
        assert!(matches!(
            all_rows.last(),
            Some(ListEntry::HiddenGroup { remaining: 23 })
        ));
        let unlocked_rows = entries(&p, &pck, Filter::Unlocked, false);
        assert_eq!(unlocked_rows.len(), 8);
        assert!(unlocked_rows
            .iter()
            .all(|row| matches!(row, ListEntry::Achievement(id) if pck.is_unlocked(&p, *id))));
        let locked_rows = entries(&p, &pck, Filter::Locked, false);
        assert!(matches!(
            locked_rows.last(),
            Some(ListEntry::HiddenGroup { remaining: 23 })
        ));
        assert!(locked_rows.iter().all(|row| !matches!(
            row,
            ListEntry::Achievement(id) if pck.is_hidden(*id) && !pck.is_unlocked(&p, *id)
        )));
        let mut p = p;
        p.apply(hidden[0], 100, 123);
        assert_eq!(filter_counts(&p, &pck).locked, 47);
        // Unlock state is monotonic; the already-complete secret was not a new unlock.
        let next_secret = *pck
            .hidden
            .iter()
            .find(|id| !p.get(**id).unlocked())
            .unwrap();
        p.apply(next_secret, 100, 123);
        assert_eq!(filter_counts(&p, &pck).unlocked, 9);
        assert_eq!(filter_counts(&p, &pck).locked, 46);
        assert!(matches!(
            entries(&p, &pck, Filter::Locked, false).last(),
            Some(ListEntry::HiddenGroup { remaining: 22 })
        ));
        let all_after_secret_unlock = entries(&p, &pck, Filter::All, false);
        let unlocked_secret_index = all_after_secret_unlock
            .iter()
            .position(|row| *row == ListEntry::Achievement(next_secret))
            .expect("an unlocked secret becomes a regular list entry");
        assert!(unlocked_secret_index < all_after_secret_unlock.len() - 1);
    }

    #[test]
    fn selection_reveals_then_opens_and_can_rehide_a_secret() {
        let pck = pack();
        let mut p = Progress::new();
        let rows = entries(&p, &pck, Filter::Locked, false);
        let group_index = rows.len() - 1;
        let mut st = ListState {
            credits: false,
            completion: false,
            statistics: false,
            statistics_owner: crate::game_stats::Owner::General,
            statistics_category: crate::game_stats::Category::Overview,
            statistics_scroll: 0,
            save_statistics: None,
            game_stats: Default::default(),
            credits_legal: false,
            credits_scroll: 0,
            filter: Filter::Locked,
            reveal_hidden: false,
            expand_hidden: false,
            revealed_hidden: BTreeSet::new(),
            concealed_hidden: BTreeSet::new(),
            selected: group_index,
            detail_id: None,
            detail_scroll_lines: 0,
            scroll_row: 2,
            scroll_position: 2.0,
            key: "F4".into(),
            pad: false,
            pad_ps: false,
            controller_toggle: 0x0302,
            latest_save: None,
            latest_save_pending: false,
            latest_save_checked: false,
        };
        assert_eq!(
            activate_selected(&mut st, &rows, &pck, &p),
            SelectionEffect::Expanded
        );
        let expanded_rows = entries(&p, &pck, Filter::Locked, true);
        st.selected = group_index + 1;
        assert_eq!(
            activate_selected(&mut st, &expanded_rows, &pck, &p),
            SelectionEffect::Revealed(2)
        );
        assert_eq!(
            label(
                i18n::words(Lang::Pl),
                &pck,
                &p,
                2,
                st.revealed_hidden.contains(&2)
            )
            .0,
            "Two"
        );
        assert_eq!(
            activate_selected(&mut st, &expanded_rows, &pck, &p),
            SelectionEffect::OpenedDetails(2)
        );
        st.detail_scroll_lines = 2;
        assert!(close_details(&mut st, &expanded_rows));
        assert_eq!(st.selected, group_index + 1);
        assert_eq!(st.scroll_row, 2);
        assert_eq!(st.detail_scroll_lines, 0);
        assert!(hide_spoiler(&mut st, &pck, &p, 2));
        assert!(!st.revealed_hidden.contains(&2));
        assert!(!hide_spoiler(&mut st, &pck, &p, 2));
        p.apply(2, 100, 12);
        assert!(!entries(&p, &pck, Filter::Locked, false)
            .iter()
            .any(|row| matches!(row, ListEntry::Achievement(2))));
        assert!(!can_hide_spoiler(&st, &pck, &p, 2));
    }

    #[test]
    fn toast_snapshots_keep_sequential_unlock_counts_and_gamerscore() {
        let pck = crate::pack::builtin(Lang::En);
        let mut p = Progress::new();
        let ids = &pck.ids[..2];
        let effect1 = crate::progress::record_report(&mut p, ids[0], 100, 100, true);
        assert!(effect1.notify);
        let first = toast_snapshot(&pck, &p, ids[0]);
        let effect2 = crate::progress::record_report(&mut p, ids[1], 100, 200, true);
        assert!(effect2.notify);
        let second = toast_snapshot(&pck, &p, ids[1]);
        assert_eq!(first.unlocked + 1, second.unlocked);
        assert_eq!(first.total, 55);
        assert_eq!(second.total, 55);
        assert!(first.total_score.unwrap().0 < second.total_score.unwrap().0);
        assert_eq!(first.achievement_score, pck.score(ids[0]));
        let mut recovered = Progress::new();
        let recovery = crate::progress::record_report(&mut recovered, pck.ids[2], 100, 0, false);
        assert!(recovery.newly_unlocked && !recovery.notify);
    }

    #[test]
    fn draws_without_a_pack_or_icons() {
        let p = Progress::new();
        let st = ListState {
            credits: false,
            completion: false,
            statistics: false,
            statistics_owner: crate::game_stats::Owner::General,
            statistics_category: crate::game_stats::Category::Overview,
            statistics_scroll: 0,
            save_statistics: None,
            game_stats: Default::default(),
            credits_legal: false,
            credits_scroll: 0,
            filter: Filter::All,
            reveal_hidden: false,
            expand_hidden: false,
            revealed_hidden: BTreeSet::new(),
            concealed_hidden: BTreeSet::new(),
            selected: 0,
            detail_id: None,
            detail_scroll_lines: 0,
            scroll_row: 3,
            scroll_position: 3.0,
            key: "F4".into(),
            pad: false,
            pad_ps: false,
            controller_toggle: 0x0302,
            latest_save: None,
            latest_save_pending: false,
            latest_save_checked: false,
        };
        let c = list(Lang::En, &Pack::default(), &p, &|_| None, &st, 0.6);
        assert!(c.w > 600 && c.h > 400);
        let t = toast(i18n::words(Lang::En), "Name", None, 0, 0, 1.0);
        assert!(t.w > 500);
        let scored = toast_with_score(i18n::words(Lang::Pl), "Nazwa", None, 1, 54, Some(5), 1.0);
        assert_eq!((scored.w, scored.h), (t.w, t.h));
        let builtin = crate::pack::builtin(Lang::Pl);
        let scored_list = list(Lang::Pl, &builtin, &p, &|_| None, &st, 0.6);
        assert_eq!((scored_list.w, scored_list.h), (c.w, c.h));
    }
}

#[test]
fn game_completion_page_renders_unknown_and_live_stats_in_all_languages() {
    let pck = Pack::default();
    let progress = Progress::new();
    for lang in i18n::ALL {
        let mut state = ListState {
            filter: Filter::All,
            credits: false,
            completion: true,
            statistics: false,
            statistics_owner: crate::game_stats::Owner::General,
            statistics_category: crate::game_stats::Category::Overview,
            statistics_scroll: 0,
            save_statistics: None,
            game_stats: Default::default(),
            credits_legal: false,
            credits_scroll: 0,
            reveal_hidden: false,
            expand_hidden: false,
            revealed_hidden: BTreeSet::new(),
            concealed_hidden: BTreeSet::new(),
            selected: 0,
            detail_id: None,
            detail_scroll_lines: 0,
            scroll_row: 0,
            scroll_position: 0.0,
            key: "F4".into(),
            pad: false,
            pad_ps: false,
            controller_toggle: 0x0302,
            latest_save: None,
            latest_save_pending: false,
            latest_save_checked: false,
        };
        let unknown = list(lang, &pck, &progress, &|_| None, &state, 0.9);
        assert!(unknown.w > 900 && unknown.h > 700);
        assert_eq!(completion_scroll_max(0.9), 0);

        state.game_stats.status = crate::stats::SnapshotStatus::Current;
        state.game_stats.values.insert(0, 41.596);
        state
            .game_stats
            .values
            .insert(crate::stats::CATEGORIES[17].0, 26.667);
        let live = list(lang, &pck, &progress, &|_| None, &state, 0.9);
        assert_eq!((unknown.w, unknown.h), (live.w, live.h));
        assert_ne!(unknown.bgra(), live.bgra());

        state.game_stats.status = crate::stats::SnapshotStatus::Stale;
        let stale = list(lang, &pck, &progress, &|_| None, &state, 0.9);
        assert_ne!(live.bgra(), stale.bgra());
    }
}

#[test]
fn statistics_categories_render_translated_save_values_for_every_language() {
    let snapshot = crate::game_stats::Snapshot {
        slot: "SARC0001".into(),
        title: "Reference".into(),
        source: "LARP".into(),
        saved_at_unix: 1_765_152_000,
        story_progress_percent: 53.46,
        overall_completion_percent: Some(41.982204),
        stale: false,
        generation: 4,
        active_slot_confirmed: false,
        values: vec![
            crate::game_stats::Value {
                key: "stats.play_time",
                category: crate::game_stats::Category::Overview,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "90061000".into(),
                unit: crate::game_stats::Unit::Milliseconds,
                item_index: None,
            },
            crate::game_stats::Value {
                key: "stats.total_earned",
                category: crate::game_stats::Category::Overview,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "9007199254740993".into(),
                unit: crate::game_stats::Unit::Dollars,
                item_index: None,
            },
            crate::game_stats::Value {
                key: "stats.bank_balance",
                category: crate::game_stats::Category::Finances,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "1234567890123".into(),
                unit: crate::game_stats::Unit::Dollars,
                item_index: None,
            },
            crate::game_stats::Value {
                key: "stats.pocket_money",
                category: crate::game_stats::Category::Finances,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "250".into(),
                unit: crate::game_stats::Unit::Dollars,
                item_index: None,
            },
            crate::game_stats::Value {
                key: "stats.earned_tasks",
                category: crate::game_stats::Category::Finances,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "700".into(),
                unit: crate::game_stats::Unit::Dollars,
                item_index: None,
            },
            crate::game_stats::Value {
                key: "stats.spent_garages",
                category: crate::game_stats::Category::Finances,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "400".into(),
                unit: crate::game_stats::Unit::Dollars,
                item_index: None,
            },
        ],
        completion_counters: Vec::new(),
    };
    for lang in crate::i18n::ALL {
        assert_eq!(
            crate::game_stats::Category::ALL,
            [
                crate::game_stats::Category::Overview,
                crate::game_stats::Category::Development,
                crate::game_stats::Category::Finances,
                crate::game_stats::Category::Combat,
                crate::game_stats::Category::Travel,
                crate::game_stats::Category::Activities,
                crate::game_stats::Category::Collections,
                crate::game_stats::Category::Records,
            ]
        );
        let model = statistics_model(
            lang,
            Some(&snapshot),
            crate::game_stats::Owner::General,
            crate::game_stats::Category::Overview,
        );
        assert_eq!(model.rows.len(), 2, "{}", lang.tag());
        assert_eq!(model.overview_progress.len(), 2, "{}", lang.tag());
        assert_eq!(
            model.overview_progress[0].label,
            crate::game_stats::label(lang, "stats.progress.save_completion")
        );
        assert_eq!(
            model.overview_progress[0].value,
            localized_percent(41.982204, lang, 2)
        );
        assert_eq!(
            model.overview_progress[1].label,
            crate::game_stats::label(lang, "stats.progress.story")
        );
        assert_eq!(
            model.overview_progress[1].value,
            completion_percent(53.46, lang)
        );
        assert!(
            model.rows[0].value.contains('1'),
            "{}: {:?}",
            lang.tag(),
            model.rows[0].value
        );
        let finance_model = statistics_model(
            lang,
            Some(&snapshot),
            crate::game_stats::Owner::General,
            crate::game_stats::Category::Finances,
        );
        assert_eq!(finance_model.rows.len(), 2, "{}", lang.tag());
        assert_eq!(finance_model.finance_summary.len(), 3, "{}", lang.tag());
        let money_digits: String = model.rows[1]
            .value
            .chars()
            .filter(char::is_ascii_digit)
            .collect();
        assert!(
            money_digits.ends_with("9007199254740993"),
            "{}: {:?}",
            lang.tag(),
            finance_model.finance_summary[0].value
        );
        assert!(model.source.contains("SARC0001"));
        assert!(model.source.contains("LARP"));
        assert!(model
            .source_note
            .contains(crate::game_stats::label(lang, "stats.save_not_active")));
    }

    let details = crate::game_stats::Snapshot {
        values: vec![
            crate::game_stats::Value {
                key: "stats.hoop_location",
                category: crate::game_stats::Category::Collections,
                owner: crate::game_stats::Owner::General,
                value_type: "bool",
                exact: "1".into(),
                unit: crate::game_stats::Unit::Flag,
                item_index: Some(1),
            },
            crate::game_stats::Value {
                key: "stats.hoops_found",
                category: crate::game_stats::Category::Collections,
                owner: crate::game_stats::Owner::General,
                value_type: "u32",
                exact: "38/100".into(),
                unit: crate::game_stats::Unit::Ratio,
                item_index: None,
            },
            crate::game_stats::Value {
                key: "stats.wanted_time_level",
                category: crate::game_stats::Category::Combat,
                owner: crate::game_stats::Owner::General,
                value_type: "int32",
                exact: "1000".into(),
                unit: crate::game_stats::Unit::Milliseconds,
                item_index: Some(1),
            },
            crate::game_stats::Value {
                key: "stats.wanted_time_level",
                category: crate::game_stats::Category::Combat,
                owner: crate::game_stats::Owner::General,
                value_type: "int64",
                exact: "7200000".into(),
                unit: crate::game_stats::Unit::Milliseconds,
                item_index: Some(6),
            },
        ],
        ..snapshot.clone()
    };
    assert_eq!(details.values.len(), 4, "raw snapshot data stays available");
    let collection_model = statistics_model(
        Lang::En,
        Some(&details),
        crate::game_stats::Owner::General,
        crate::game_stats::Category::Collections,
    );
    assert!(collection_model.global_only);
    let character_view = statistics_model(
        Lang::En,
        Some(&details),
        crate::game_stats::Owner::Jason,
        crate::game_stats::Category::Collections,
    );
    assert_eq!(character_view.rows[0].key, "stats.hoops_found");
    assert_eq!(collection_model.rows.len(), 1);
    assert_eq!(collection_model.rows[0].key, "stats.hoops_found");
    let combat_model = statistics_model(
        Lang::En,
        Some(&details),
        crate::game_stats::Owner::General,
        crate::game_stats::Category::Combat,
    );
    assert_eq!(combat_model.rows.len(), 2);
    assert_eq!(combat_model.rows[0].key, "stats.wanted_time_level");
    assert!(combat_model
        .rows
        .iter()
        .any(|row| row.item_index == Some(6)));
}

#[test]
fn fitness_levels_are_displayed_one_based_without_changing_saved_values() {
    use crate::game_stats::{Category, Owner, Unit, Value};
    for (key, raw, expected) in [
        ("stats.strength_level", "0/3", "1 / 4"),
        ("stats.strength_level", "3/3", "4 / 4"),
        ("stats.strength_level", "0/4", "1 / 5"),
        ("stats.strength_level", "4/4", "5 / 5"),
        ("stats.cardio_level", "2/3", "3 / 4"),
        ("stats.focus_level", "3/3", "4 / 4"),
    ] {
        let value = Value {
            key,
            category: Category::Development,
            owner: Owner::Jason,
            value_type: "int32",
            exact: raw.into(),
            unit: Unit::Ratio,
            item_index: None,
        };
        let row = statistics_row(Lang::Pl, &value, value.key);
        assert_eq!(row.value, expected);
        assert_eq!(
            value.exact, raw,
            "saved value must remain the zero-based index"
        );
        let (level, maximum) = row.ratio.unwrap();
        assert_eq!(row.bar, Some(level as f32 / maximum as f32));
    }
}

#[test]
fn finance_classification_and_overlap_warning_apply_to_each_owner() {
    use crate::game_stats::{Category, Owner, Snapshot, Unit, Value};
    let owners = [Owner::General, Owner::Jason, Owner::Lucia];
    let mut values = Vec::new();
    for owner in owners {
        for (key, exact) in [
            ("stats.total_earned", "500000"),
            ("stats.earned_buckme", "200000"),
            ("stats.earned_tasks", "140000"),
            ("stats.savings_deposits", "98000"),
            ("stats.earned_marked_bills", "41050"),
        ] {
            let category = if key == "stats.total_earned" {
                Category::Overview
            } else {
                Category::Finances
            };
            values.push(Value {
                key,
                category,
                owner,
                value_type: "int64",
                exact: exact.into(),
                unit: Unit::Dollars,
                item_index: None,
            });
        }
    }
    let snapshot = Snapshot {
        slot: "SARC0015".into(),
        title: "Reference".into(),
        source: "save".into(),
        saved_at_unix: 1,
        story_progress_percent: 53.46,
        overall_completion_percent: Some(41.982204),
        stale: false,
        generation: 1,
        active_slot_confirmed: false,
        values,
        completion_counters: Vec::new(),
    };

    for lang in crate::i18n::ALL {
        for owner in owners {
            let model = statistics_model(lang, Some(&snapshot), owner, Category::Finances);
            assert!(
                model.finance_overlap_note.is_some(),
                "{} {owner:?}",
                lang.tag()
            );
            let movement = model
                .finance_summary
                .iter()
                .find(|row| row.key == "stats.savings_deposits")
                .expect("savings movement is a separate summary card");
            assert!(!model.global_only);
            assert_eq!(
                movement.label,
                crate::game_stats::label(lang, "stats.savings_deposits")
            );
            assert!(model
                .rows
                .iter()
                .any(|row| row.key == "stats.earned_marked_bills"));
            assert!(!model
                .rows
                .iter()
                .any(|row| row.key == "stats.earned_deposits"));
        }
    }
}

#[test]
fn total_funds_summary_does_not_add_aggregate_to_bank_and_pocket_again() {
    use crate::game_stats::{Category, Owner, Snapshot, Unit, Value};
    let mut values = Vec::new();
    for (owner, total, bank, pocket) in [
        (Owner::Jason, "74028", "72769", "1259"),
        (Owner::Lucia, "15182", "15182", "0"),
    ] {
        for (key, exact) in [
            ("stats.total_funds", total),
            ("stats.bank_balance", bank),
            ("stats.pocket_money", pocket),
        ] {
            values.push(Value {
                key,
                category: Category::Finances,
                owner,
                value_type: "int64",
                exact: exact.into(),
                unit: Unit::Dollars,
                item_index: None,
            });
        }
    }
    let snapshot = Snapshot {
        slot: "fixture".into(),
        title: "Preview".into(),
        source: "save".into(),
        saved_at_unix: 1,
        story_progress_percent: 0.0,
        overall_completion_percent: None,
        stale: false,
        generation: 1,
        active_slot_confirmed: false,
        values,
        completion_counters: Vec::new(),
    };
    let model = statistics_model(
        Lang::Pl,
        Some(&snapshot),
        Owner::General,
        Category::Finances,
    );
    let total = model
        .finance_summary
        .iter()
        .find(|row| row.key == "stats.total_funds")
        .unwrap();
    let digits = total
        .value
        .chars()
        .filter(char::is_ascii_digit)
        .collect::<String>();
    assert_eq!(digits, "89210");
    assert!(!model.rows.iter().any(|row| row.key == "stats.total_funds"));
}

#[test]
fn general_development_compares_character_values_without_aggregating_them() {
    let values = [
        (
            "stats.relationship",
            crate::game_stats::Owner::General,
            "52/69",
            crate::game_stats::Unit::Ratio,
        ),
        (
            "stats.relationship.level",
            crate::game_stats::Owner::General,
            "2",
            crate::game_stats::Unit::Count,
        ),
        (
            "stats.relationship.range",
            crate::game_stats::Owner::General,
            "22-69",
            crate::game_stats::Unit::Text,
        ),
        (
            "stats.strength_level",
            crate::game_stats::Owner::Jason,
            "42/100",
            crate::game_stats::Unit::Ratio,
        ),
        (
            "stats.strength_level",
            crate::game_stats::Owner::Lucia,
            "37/100",
            crate::game_stats::Unit::Ratio,
        ),
        (
            "stats.cardio_level",
            crate::game_stats::Owner::Jason,
            "61/100",
            crate::game_stats::Unit::Ratio,
        ),
        (
            "stats.cardio_level",
            crate::game_stats::Owner::Lucia,
            "48/100",
            crate::game_stats::Unit::Ratio,
        ),
        (
            "stats.focus_level",
            crate::game_stats::Owner::Jason,
            "72/100",
            crate::game_stats::Unit::Ratio,
        ),
        (
            "stats.focus_level",
            crate::game_stats::Owner::Lucia,
            "66/100",
            crate::game_stats::Unit::Ratio,
        ),
    ];
    let snapshot = crate::game_stats::Snapshot {
        slot: "SARC0001".into(),
        title: "Reference".into(),
        source: "LARP".into(),
        saved_at_unix: 1_765_152_000,
        story_progress_percent: 53.46,
        overall_completion_percent: Some(41.982204),
        stale: false,
        generation: 1,
        active_slot_confirmed: false,
        values: values
            .into_iter()
            .map(|(key, owner, exact, unit)| crate::game_stats::Value {
                key,
                category: crate::game_stats::Category::Development,
                owner,
                value_type: "int32",
                exact: exact.into(),
                unit,
                item_index: None,
            })
            .collect(),
        completion_counters: Vec::new(),
    };

    for lang in crate::i18n::ALL {
        let model = statistics_model(
            lang,
            Some(&snapshot),
            crate::game_stats::Owner::General,
            crate::game_stats::Category::Development,
        );
        assert_eq!(model.rows.len(), 1, "{}", lang.tag());
        assert_eq!(model.rows[0].key, "stats.relationship");
        assert!(model.rows.iter().all(|row| row.key == "stats.relationship"));
        assert!(model.relationship_detail.as_deref().unwrap().contains("2"));
        assert_eq!(model.development_comparison.len(), 3, "{}", lang.tag());
        assert_eq!(
            model.development_comparison[0].jason.as_deref(),
            Some("43 / 101")
        );
        assert_eq!(
            model.development_comparison[0].lucia.as_deref(),
            Some("38 / 101")
        );
    }
}

#[test]
fn overview_keeps_general_distance_distinct_from_character_vehicle_distance() {
    use crate::game_stats::{Category, Owner, Snapshot, Unit, Value};
    let value = |key, category, owner, exact: &str, unit| Value {
        key,
        category,
        owner,
        value_type: "int64",
        exact: exact.to_owned(),
        unit,
        item_index: None,
    };
    let snapshot = Snapshot {
        slot: "SARC0015".into(),
        title: "Reference".into(),
        source: "save".into(),
        saved_at_unix: 1,
        story_progress_percent: 40.0,
        overall_completion_percent: None,
        stale: false,
        generation: 1,
        active_slot_confirmed: false,
        values: vec![
            value(
                "stats.distance_total",
                Category::Overview,
                Owner::General,
                "1063218",
                Unit::Metres,
            ),
            value(
                "stats.distance_total",
                Category::Overview,
                Owner::Jason,
                "89805",
                Unit::Metres,
            ),
            value(
                "stats.distance_vehicles",
                Category::Travel,
                Owner::Jason,
                "696057",
                Unit::Metres,
            ),
            value(
                "stats.distance_total",
                Category::Overview,
                Owner::Lucia,
                "54715",
                Unit::Metres,
            ),
            value(
                "stats.distance_vehicles",
                Category::Travel,
                Owner::Lucia,
                "241222",
                Unit::Metres,
            ),
        ],
        completion_counters: Vec::new(),
    };
    let general = statistics_model(
        Lang::Pl,
        Some(&snapshot),
        Owner::General,
        Category::Overview,
    );
    assert!(general
        .rows
        .iter()
        .any(|row| row.key == "stats.distance_total"));
    for (owner, expected_distance) in [(Owner::Jason, "696,1 km"), (Owner::Lucia, "241,2 km")] {
        let model = statistics_model(Lang::Pl, Some(&snapshot), owner, Category::Overview);
        assert_eq!(model.rows.len(), 1);
        assert_eq!(model.rows[0].key, "stats.distance_vehicles");
        assert_eq!(model.rows[0].value, expected_distance);
    }
}

#[test]
fn statistics_projection_is_valid_for_all_language_category_owner_combinations() {
    use crate::game_stats::{Category, Owner, Snapshot, Unit, Value};
    let mut values = Vec::new();
    for (owner, bit) in [(Owner::General, 1), (Owner::Jason, 2), (Owner::Lucia, 4)] {
        for definition in crate::game_stats::DEFINITIONS
            .iter()
            .filter(|definition| definition.owners & bit != 0)
        {
            let exact = match definition.unit {
                Unit::Milliseconds => "3723000",
                Unit::Metres => "12500",
                Unit::Dollars => "24500",
                Unit::Percent | Unit::Score => "72.5",
                Unit::Ratio if definition.key == "stats.hoops_found" => "15/100",
                Unit::Ratio => "3/4",
                Unit::Flag => "true",
                Unit::Text => "Jason",
                Unit::Count => "24",
            };
            values.push(Value {
                key: definition.key,
                category: definition.category,
                owner,
                value_type: "preview",
                exact: exact.into(),
                unit: definition.unit,
                item_index: None,
            });
        }
    }
    for (key, owner, exact, unit) in [
        ("stats.relationship", Owner::General, "85/100", Unit::Ratio),
        (
            "stats.map_regions_revealed",
            Owner::General,
            "591/889",
            Unit::Ratio,
        ),
        (
            "stats.map_named_regions_visited",
            Owner::General,
            "12/52",
            Unit::Ratio,
        ),
        ("stats.strength_level", Owner::Jason, "2/3", Unit::Ratio),
        ("stats.cardio_level", Owner::Jason, "2/3", Unit::Ratio),
        ("stats.focus_level", Owner::Jason, "1/3", Unit::Ratio),
        ("stats.special_meter", Owner::Jason, "67/100", Unit::Ratio),
        ("stats.strength_level", Owner::Lucia, "3/4", Unit::Ratio),
        ("stats.cardio_level", Owner::Lucia, "2/4", Unit::Ratio),
        ("stats.focus_level", Owner::Lucia, "3/4", Unit::Ratio),
        ("stats.special_meter", Owner::Lucia, "39/100", Unit::Ratio),
    ] {
        values.push(Value {
            key,
            category: if matches!(
                key,
                "stats.map_regions_revealed" | "stats.map_named_regions_visited"
            ) {
                Category::Collections
            } else {
                Category::Development
            },
            owner,
            value_type: "preview",
            exact: exact.into(),
            unit,
            item_index: None,
        });
    }
    let snapshot = Snapshot {
        slot: "demo".into(),
        title: "Preview".into(),
        source: "preview".into(),
        saved_at_unix: 1,
        story_progress_percent: 53.46,
        overall_completion_percent: Some(41.982204),
        stale: false,
        generation: 1,
        active_slot_confirmed: false,
        values,
        completion_counters: Vec::new(),
    };
    for scale in [1.0, 1.333] {
        let max = statistics_scroll_max(
            Some(&snapshot),
            Owner::General,
            Category::Finances,
            728.0 * scale,
            scale,
        );
        assert!(max > 0);
        let mut canvas = Canvas::new((1090.0 * scale) as usize, (728.0 * scale) as usize);
        let model = statistics_model(
            Lang::Pl,
            Some(&snapshot),
            Owner::General,
            Category::Finances,
        );
        let layout = statistics_page(
            &mut canvas,
            Lang::Pl,
            &model,
            Owner::General,
            Category::Finances,
            max,
            0.0,
            0.0,
            1090.0 * scale,
            728.0 * scale,
            scale,
        );
        assert_eq!(max, layout.max_scroll);
    }
    for lang in i18n::ALL {
        for category in Category::ALL {
            for owner in Owner::ALL {
                let model = statistics_model(lang, Some(&snapshot), owner, category);
                assert!(!model.category.is_empty(), "{}:{category:?}", lang.tag());
                assert!(!model.source.is_empty(), "{}:{category:?}", lang.tag());
                assert!(model
                    .rows
                    .iter()
                    .all(|row| !row.label.is_empty() && !row.value.is_empty()));
                assert!(model
                    .finance_summary
                    .iter()
                    .all(|row| !row.label.is_empty() && !row.value.is_empty()));
            }
        }
    }
}
