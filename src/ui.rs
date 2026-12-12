//! What the player sees: the unlock toast and the achievements list, drawn onto a canvas.
//! Everything here is plain drawing, so it renders the same in the game and in previews.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::hash::{Hash, Hasher};

// The mod's own look: night violet panels, gold for what is earned.
const PANEL_TOP: Rgba = Rgba::hex(0x1d1b26);
const PANEL_BOTTOM: Rgba = Rgba::hex(0x121118);
const CARD_TOP: Rgba = Rgba::hex(0x26232f);
const CARD_BOTTOM: Rgba = Rgba::hex(0x1e1c26);
const CARD_DONE_TOP: Rgba = Rgba::hex(0x2e2a26);
const LINE: Rgba = Rgba(1.0, 1.0, 1.0, 0.07);
const GOLD: Rgba = Rgba::hex(0xf4c25b);
const GOLD_DEEP: Rgba = Rgba::hex(0xd9822b);
const VIOLET: Rgba = Rgba::hex(0x8b5cf6);
const WHITE: Rgba = Rgba::hex(0xf5f3fa);
const GREY: Rgba = Rgba::hex(0xa6a2b5);
const DIM: Rgba = Rgba::hex(0x6d697c);
const TRACK: Rgba = Rgba::hex(0x3a3746);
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
    c.circle(cx, cy + s * 0.12, s * 0.07, Rgba::hex(0x1e1c26));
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
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FilterCounts {
    pub all: usize,
    pub unlocked: usize,
    pub locked: usize,
    /// Currently locked achievements whose original catalog flag is secret.
    pub hidden: usize,
}

pub fn filter_counts(p: &Progress, pack: &Pack) -> FilterCounts {
    let ids = pack.all_ids(p.items.keys().copied());
    let unlocked = ids.iter().filter(|&&id| pack.is_unlocked(p, id)).count();
    let hidden = ids
        .iter()
        .filter(|&&id| pack.is_hidden(id) && !pack.is_unlocked(p, id))
        .count();
    FilterCounts {
        all: ids.len(),
        unlocked,
        locked: ids.len().saturating_sub(unlocked),
        hidden,
    }
}

impl Filter {
    pub fn next(self) -> Filter {
        match self {
            Filter::All => Filter::Unlocked,
            Filter::Unlocked => Filter::Locked,
            Filter::Locked => Filter::Hidden,
            Filter::Hidden => Filter::All,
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
            Filter::Hidden => pack.is_hidden(*id) && !pack.is_unlocked(p, *id),
        })
        .collect()
}

/// Entries for the list. Unlocked secrets are ordinary achievements. In All/Locked, only
/// still-locked secrets are grouped at the end; Hidden shows those records directly.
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
            Filter::Hidden => secret,
        };
        if !matches {
            continue;
        }
        if secret && matches && matches!(filter, Filter::All | Filter::Locked) {
            locked_secrets.push(id);
        } else if matches {
            out.push(ListEntry::Achievement(id));
        }
    }
    if matches!(filter, Filter::All | Filter::Locked) && !locked_secrets.is_empty() {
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

/// Advances the four achievement views and the separate About page in tab order.
pub fn advance_tab(st: &mut ListState) {
    if st.credits {
        st.credits = false;
        st.filter = Filter::All;
    } else if st.filter == Filter::Hidden {
        st.credits = true;
    } else {
        st.filter = st.filter.next();
    }
    st.credits_legal = false;
    st.credits_scroll = 0;
    st.scroll_row = 0;
    st.scroll_position = 0.0;
    st.selected = 0;
}

/// Moves from About back to Hidden, or one filter toward All.
pub fn retreat_tab(st: &mut ListState) {
    if st.credits {
        st.credits = false;
        st.filter = Filter::Hidden;
    } else {
        st.filter = match st.filter {
            Filter::All => Filter::Hidden,
            Filter::Unlocked => Filter::All,
            Filter::Locked => Filter::Unlocked,
            Filter::Hidden => Filter::Locked,
        };
    }
    st.credits_legal = false;
    st.credits_scroll = 0;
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
    let status = detail_status(d, unlocked, percent, secret && !reveal && !unlocked);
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
    c.text(
        &format!("{}: {percent}%", d.progress),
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
        .map(|line| wrap_lines(line, 12.0 * s, 400, text_w).len().max(1))
        .sum();
    49.0 * s + line_count as f32 * 16.0 * s + lines.len() as f32 * 4.0 * s
}

fn about_card(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, title: &str, lines: &[&str], s: f32) {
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
    let line_h = 16.0 * s;
    c.clip_rect(text_x, y + 38.0 * s, text_w, (h - 44.0 * s).max(0.0));
    let mut cy = y + 39.0 * s;
    for (index, paragraph) in lines.iter().enumerate() {
        let wrapped = wrap_lines(paragraph, 12.0 * s, 400, text_w);
        let color = if paragraph.starts_with("https://") {
            GOLD.a(0.88)
        } else if index == 0 {
            Rgba::hex(0xe4e0ea)
        } else {
            Rgba::hex(0xc8c4ce)
        };
        for line in wrapped {
            c.text(
                &line,
                text_x,
                cy,
                text_w,
                line_h,
                12.0 * s,
                400,
                color,
                Align::Left,
            );
            cy += line_h;
        }
        cy += 4.0 * s;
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

fn credits_page(c: &mut Canvas, lang: Lang, x: f32, y: f32, w: f32, h: f32, s: f32) {
    let t = crate::project::credits(lang == Lang::Pl);
    let version = format!("{} · {}", t.version, crate::project::VERSION);
    let github = crate::project::PROJECT_GITHUB_URL;
    let hero_h = 106.0 * s;
    let gap = 12.0 * s;
    let half = (w - gap) / 2.0;
    let based_h = about_card_height(t.based_lines, half, s);
    let thanks_h = about_card_height(t.thanks_lines, half, s);
    let row_h = based_h.max(thanks_h);
    let footer_h = 66.0 * s;
    let content_h = hero_h + 12.0 * s + row_h + gap + footer_h;
    let hero_y = y + ((h - content_h) / 2.0).max(10.0 * s);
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
    let logo_y = hero_y + 24.0 * s;
    if let Some(logo) = crate::icons::project_logo() {
        c.image(logo, logo_x, logo_y, 58.0 * s, 0.0, false);
    } else {
        emblem(c, logo_x + 29.0 * s, logo_y + 29.0 * s, 27.0 * s, true);
    }
    let title_x = x + 88.0 * s;
    let title_w = w * 0.54;
    c.text(
        t.project,
        title_x,
        hero_y + 12.0 * s,
        title_w,
        32.0 * s,
        23.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    c.text(
        t.developer,
        title_x,
        hero_y + 48.0 * s,
        title_w,
        20.0 * s,
        13.0 * s,
        600,
        GOLD,
        Align::Left,
    );
    c.text(
        t.subtitle,
        title_x,
        hero_y + 72.0 * s,
        title_w,
        18.0 * s,
        12.0 * s,
        400,
        GREY,
        Align::Left,
    );
    c.text(
        &version,
        x + w * 0.57,
        hero_y + 13.0 * s,
        w * 0.40,
        20.0 * s,
        12.0 * s,
        600,
        Rgba::hex(0xe4e0ea),
        Align::Right,
    );
    c.text(
        github,
        x + w * 0.57,
        hero_y + 70.0 * s,
        w * 0.40,
        20.0 * s,
        11.5 * s,
        500,
        GOLD.a(0.9),
        Align::Right,
    );

    let row_y = hero_y + 118.0 * s;
    about_card(c, x, row_y, half, based_h, t.based_title, t.based_lines, s);
    about_card(
        c,
        x + half + gap,
        row_y,
        half,
        thanks_h,
        t.thanks_title,
        t.thanks_lines,
        s,
    );
    let footer_y = row_y + row_h + gap;
    c.rrect(
        x,
        footer_y,
        w,
        footer_h,
        12.0 * s,
        Rgba(0.0, 0.0, 0.0, 0.18),
    );
    c.text(
        t.fan_message,
        x + 14.0 * s,
        footer_y + 5.0 * s,
        w - 28.0 * s,
        16.0 * s,
        11.0 * s,
        600,
        Rgba::hex(0xe4e0ea),
        Align::Center,
    );
    c.text(
        t.disclaimer,
        x + 14.0 * s,
        footer_y + 24.0 * s,
        w - 28.0 * s,
        18.0 * s,
        10.5 * s,
        400,
        GREY,
        Align::Center,
    );
    c.text(
        t.license_label,
        x + 14.0 * s,
        footer_y + 45.0 * s,
        w - 28.0 * s,
        16.0 * s,
        10.5 * s,
        600,
        GOLD.a(0.9),
        Align::Center,
    );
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
    let t = crate::project::credits(lang == Lang::Pl);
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

/// The list.
pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    list_impl(lang, pack, p, icons, st, s, true, true)
}

fn list_impl<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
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
        w.title,
        hx + 68.0 * s,
        y0 + 22.0 * s,
        600.0 * s,
        40.0 * s,
        31.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    let mut sub = i18n::fill(w.n_of_m, got, total);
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
    // a line under the header, gold into violet
    let ly = y0 + head - 6.0 * s;
    c.rrect(
        hx,
        ly,
        bw - pad * 2.0,
        2.0 * s,
        1.0 * s,
        Paint::Linear(GOLD.a(0.8), VIOLET.a(0.0), hx, ly, hx + bw - pad * 2.0, ly),
    );

    // filter tabs
    let counts = filter_counts(p, pack);
    let tabs_with_counts = [
        (Filter::All, w.all, counts.all),
        (Filter::Unlocked, w.unlocked, counts.unlocked),
        (Filter::Locked, w.locked, counts.locked),
        (Filter::Hidden, w.hidden_filter, counts.hidden),
    ];
    let mut tx = hx;
    let ty = y0 + head + 6.0 * s;
    for (f, name, n) in tabs_with_counts {
        let label = format!("{name}  {n}");
        let tw = crate::text::width(&label, 15.0 * s, 600) + 30.0 * s;
        let on = !st.credits && st.filter == f;
        if on {
            c.rrect(tx, ty, tw, 32.0 * s, 16.0 * s, gold(tx, ty, tx + tw, ty));
        } else {
            c.rrect_line(
                tx,
                ty,
                tw,
                32.0 * s,
                16.0 * s,
                1.2 * s,
                Rgba(1.0, 1.0, 1.0, 0.14),
            );
        }
        c.text(
            &label,
            tx,
            ty,
            tw,
            32.0 * s,
            15.0 * s,
            600,
            if on { Rgba::hex(0x1a1720) } else { GREY },
            Align::Center,
        );
        tx += tw + 10.0 * s;
    }
    let credits_label = crate::project::credits(lang == Lang::Pl).about_tab;
    let credits_width = crate::text::width(credits_label, 15.0 * s, 600) + 30.0 * s;
    if st.credits {
        c.rrect(
            tx,
            ty,
            credits_width,
            32.0 * s,
            16.0 * s,
            gold(tx, ty, tx + credits_width, ty),
        );
    } else {
        c.rrect_line(
            tx,
            ty,
            credits_width,
            32.0 * s,
            16.0 * s,
            1.2 * s,
            Rgba(1.0, 1.0, 1.0, 0.14),
        );
    }
    c.text(
        credits_label,
        tx,
        ty,
        credits_width,
        32.0 * s,
        15.0 * s,
        600,
        if st.credits {
            Rgba::hex(0x1a1720)
        } else {
            GREY
        },
        Align::Center,
    );

    let gy = y0 + head + tabs;
    let rows = entries(p, pack, st.filter, st.expand_hidden);
    let list_max_scroll = rows.len().div_ceil(2).saturating_sub(PER_COLUMN);
    let mut credits_max_scroll = 0;
    if st.credits {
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
                let (id, name, desc, secret, done, percent, score, unlocked_at) = match rows[index]
                {
                    ListEntry::Achievement(id) => {
                        let e = p.get(id);
                        let done = pack.is_unlocked(p, id);
                        let percent = pack.percent(p, id);
                        let reveal = is_revealed(st, id) || pack.is_unlocked(p, id);
                        let (name, desc, secret) = label(w, pack, p, id, reveal);
                        (
                            Some(id),
                            name,
                            desc,
                            secret,
                            done,
                            percent,
                            pack.score(id),
                            e.unlocked_at,
                        )
                    }
                    ListEntry::HiddenGroup { remaining } => (
                        None,
                        format!("{} ({remaining})", w.hidden_group),
                        w.hidden_group_desc.to_string(),
                        true,
                        false,
                        0,
                        None,
                        0,
                    ),
                };
                let col = index % 2;
                let row = index / 2;
                let x = x0 + pad + col as f32 * (cw + gap);
                let y = gy + (row as f32 - scroll) * (ch + gap);
                let top = if done { CARD_DONE_TOP } else { CARD_TOP };
                c.rrect(
                    x,
                    y,
                    cw,
                    ch,
                    14.0 * s,
                    Paint::Linear(top, CARD_BOTTOM, x, y, x, y + ch),
                );
                let border = if index == st.selected {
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
                    if index == st.selected {
                        2.0 * s
                    } else {
                        1.0 * s
                    },
                    border,
                );

                let isz = 56.0 * s;
                let (ix, iy) = (x + 11.0 * s, y + (ch - isz) / 2.0);
                let (icx, icy) = (ix + isz / 2.0, iy + isz / 2.0);
                if secret {
                    c.rrect(ix, iy, isz, isz, 12.0 * s, TRACK);
                    lock(&mut c, icx, icy, isz * 0.62, DIM);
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
                    emblem(&mut c, icx, icy, isz / 2.0, done);
                }
                if done {
                    let (bx, by, br) = (ix + isz - 3.0 * s, iy + isz - 3.0 * s, 10.0 * s);
                    c.circle(bx, by, br + 2.5 * s, CARD_BOTTOM);
                    c.circle(bx, by, br, gold(bx - br, by - br, bx + br, by + br));
                    check(&mut c, bx, by, br, Rgba::hex(0x1a1720));
                }

                let tx = ix + isz + 14.0 * s;
                let right = 132.0 * s;
                let score = if secret { None } else { score };
                let has_bar = !done && percent > 0 && !secret;
                // without a description the name sits in the middle (or above the bar)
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
                    c.text(
                        &format!("{percent}%"),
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
    let toggle_hint = if st.pad {
        controller_toggle_hint(st)
    } else {
        String::new()
    };
    let toggle_key = if st.pad {
        toggle_hint.as_str()
    } else {
        st.key.as_str()
    };
    let mut hints = Vec::new();
    if st.credits && st.credits_legal {
        let t = crate::project::credits(lang == Lang::Pl);
        hints.push((
            if st.pad {
                if st.pad_ps {
                    "Circle"
                } else {
                    "B"
                }
            } else {
                "Backspace"
            },
            t.back,
        ));
        if !st.pad || st.controller_toggle != 0 {
            hints.push((toggle_key, d.action_toggle_overlay));
        }
        if credits_max_scroll > 0 {
            hints.push((
                if st.pad {
                    "D-pad ↑ / ↓"
                } else {
                    "PgUp / Dn"
                },
                t.scroll,
            ));
        }
    } else if st.credits {
        let t = crate::project::credits(lang == Lang::Pl);
        hints.push((
            if st.pad {
                if st.pad_ps {
                    "Cross"
                } else {
                    "A"
                }
            } else {
                "Enter"
            },
            t.licenses,
        ));
        hints.push((
            if st.pad {
                if st.pad_ps {
                    "Circle"
                } else {
                    "B"
                }
            } else {
                "Backspace"
            },
            d.action_close_overlay,
        ));
        if !st.pad || st.controller_toggle != 0 {
            hints.push((toggle_key, d.action_toggle_overlay));
        }
        if st.pad {
            hints.push((
                if st.pad_ps { "L1 / R1" } else { "LB / RB" },
                d.action_filter,
            ));
        } else {
            hints.push(("Tab / Shift+Tab", d.action_filter));
        }
    } else if let Some(id) = st.detail_id {
        hints.push((
            if st.pad {
                if st.pad_ps {
                    "Circle"
                } else {
                    "B"
                }
            } else {
                "Backspace"
            },
            d.action_back,
        ));
        if !st.pad || st.controller_toggle != 0 {
            hints.push((toggle_key, d.action_toggle_overlay));
        }
        if can_hide_spoiler(st, pack, p, id) {
            hints.push((
                if st.pad {
                    if st.pad_ps {
                        "Square"
                    } else {
                        "X"
                    }
                } else {
                    "Delete"
                },
                d.action_hide_spoiler,
            ));
        }
        let reveal = is_revealed(st, id) || pack.is_unlocked(p, id);
        if detail_scroll_max(lang, pack, p, id, reveal) > 0 {
            hints.push((if st.pad { "D-pad" } else { "↑ / ↓" }, d.action_scroll));
        }
    } else {
        let action = match selected_entry {
            Some(ListEntry::HiddenGroup { .. }) if st.expand_hidden => d.action_collapse,
            Some(ListEntry::HiddenGroup { .. }) => d.action_expand,
            Some(ListEntry::Achievement(id))
                if pack.is_hidden(id) && !pack.is_unlocked(p, id) && !is_revealed(st, id) =>
            {
                d.action_reveal
            }
            Some(ListEntry::Achievement(_)) => d.action_details,
            None => d.action_details,
        };
        hints.push((
            if st.pad {
                if st.pad_ps {
                    "Cross"
                } else {
                    "A"
                }
            } else {
                "Enter"
            },
            action,
        ));
        if let Some(ListEntry::Achievement(id)) = selected_entry {
            if can_hide_spoiler(st, pack, p, id) {
                hints.push((
                    if st.pad {
                        if st.pad_ps {
                            "Square"
                        } else {
                            "X"
                        }
                    } else {
                        "Delete"
                    },
                    d.action_hide_spoiler,
                ));
            }
        }
        hints.push((
            if st.pad {
                if st.pad_ps {
                    "Circle"
                } else {
                    "B"
                }
            } else {
                "Backspace"
            },
            d.action_close_overlay,
        ));
        if !st.pad || st.controller_toggle != 0 {
            hints.push((toggle_key, d.action_toggle_overlay));
        }
        if list_max_scroll > 0 {
            hints.push((if st.pad { "D-pad" } else { "PgUp / Dn" }, d.action_scroll));
        }
        if st.pad {
            hints.push((
                if st.pad_ps { "L1 / R1" } else { "LB / RB" },
                d.action_filter,
            ));
        } else {
            hints.push(("Tab / Shift+Tab", d.action_filter));
        }
    }
    let mut kx = hx;
    for (key, what) in hints {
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
    if draw_range && !st.credits && st.detail_id.is_none() {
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
            w.hidden_group_desc.to_string(),
            true,
            false,
            0,
            None,
            0,
        ),
    };
    let top = if done { CARD_DONE_TOP } else { CARD_TOP };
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
        c.text(
            &format!("{percent}%"),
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
        if selected { 2.0 * s } else { 1.0 * s },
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
        // Credits and detail pages are event-driven and do not animate the achievement list.
        if st.credits || st.detail_id.is_some() {
            self.frame = Some(list(lang, pack, p, icons, st, s));
            return self.frame.as_ref().unwrap();
        }

        let base_key = retained_signature(lang, p, st, s, true);
        let tile_signature = retained_signature(lang, p, st, s, false);
        if self.base_key != Some(base_key) {
            self.base = Some(list_impl(lang, pack, p, icons, st, s, false, false));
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
        state.filter = Filter::Hidden;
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
    fn revealed_secret_uses_its_real_progress_status() {
        let d = i18n::detail_words(Lang::Pl);
        assert_eq!(detail_status(d, false, 0, true), d.secret);
        assert_eq!(detail_status(d, false, 37, false), d.in_progress);
        assert_eq!(detail_status(d, false, 0, false), d.locked);
        assert_eq!(detail_status(d, true, 100, false), d.unlocked);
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
    fn credits_and_embedded_license_pages_render_in_polish_and_english() {
        let pck = pack();
        let progress = Progress::new();
        for lang in [Lang::Pl, Lang::En] {
            let mut state = ListState {
                credits: true,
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
            };
            let page = list(lang, &pck, &progress, &|_| None, &state, 0.9);
            state.credits_legal = true;
            let legal = list(lang, &pck, &progress, &|_| None, &state, 0.9);
            assert_eq!((page.w, page.h), (legal.w, legal.h));
            assert!(license_scroll_max(lang, 948.6, 611.1, 0.9) > 0);

            state.credits = false;
            state.credits_legal = false;
            state.filter = Filter::All;
            for expected in [Filter::Unlocked, Filter::Locked, Filter::Hidden] {
                advance_tab(&mut state);
                assert_eq!(state.filter, expected);
                assert!(!state.credits);
            }
            advance_tab(&mut state);
            assert!(state.credits);
            retreat_tab(&mut state);
            assert!(!state.credits);
            assert_eq!(state.filter, Filter::Hidden);
            retreat_tab(&mut state);
            assert_eq!(state.filter, Filter::Locked);
            retreat_tab(&mut state);
            assert_eq!(state.filter, Filter::Unlocked);
            retreat_tab(&mut state);
            assert_eq!(state.filter, Filter::All);
            advance_tab(&mut state);
            assert!(!state.credits);
            assert_eq!(state.filter, Filter::Unlocked);
        }
        assert!(crate::project::MIT_LICENSE.contains("Permission is hereby granted"));
        assert!(crate::project::THIRD_PARTY_NOTICES.contains("serde_json 1.0.157"));
        assert_eq!(crate::project::VERSION, "v2.0.0");
        assert_eq!(crate::project::UPSTREAM_VERSION, "2.1.0");
        assert_eq!(
            crate::project::PROJECT_GITHUB_URL,
            "https://github.com/AliAkczaa/achievements"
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
        assert_eq!(visible(&p, &pack(), Filter::Hidden), vec![2]);
        assert_eq!(
            filter_counts(&p, &pack()),
            FilterCounts {
                all: 4,
                unlocked: 1,
                locked: 3,
                hidden: 1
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
            entries(&p, &pack(), Filter::Hidden, true),
            vec![ListEntry::Achievement(2)]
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
        assert_eq!(
            entries(&p, &pack(), Filter::Hidden, false),
            vec![ListEntry::Achievement(2)]
        );
        assert_eq!(Filter::Locked.next(), Filter::Hidden);
        assert_eq!(Filter::Hidden.next(), Filter::All);
        assert_eq!(crate::progress::rounded_percent(8, 55), 15);
        assert_eq!(crate::progress::rounded_percent(18, 55), 33);
        assert_eq!(crate::progress::rounded_percent(0, 0), 0);

        p.apply(2, 100, 2);
        assert_eq!(filter_counts(&p, &pack()).hidden, 0);
        assert_eq!(visible(&p, &pack(), Filter::Hidden), Vec::<u32>::new());
        assert_eq!(filter_counts(&p, &pack()).unlocked, 2);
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
                locked: 47,
                hidden: 23
            }
        );
        let hidden_rows = entries(&p, &pck, Filter::Hidden, false);
        assert_eq!(hidden_rows.len(), 23);
        assert!(hidden_rows
            .iter()
            .all(|row| matches!(row, ListEntry::Achievement(id) if pck.is_hidden(*id) && !pck.is_unlocked(&p, *id))));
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
        let mut p = p;
        p.apply(hidden[0], 100, 123);
        assert_eq!(filter_counts(&p, &pck).hidden, 23);
        // Unlock state is monotonic; the already-complete secret was not a new unlock.
        let next_secret = *pck
            .hidden
            .iter()
            .find(|id| !p.get(**id).unlocked())
            .unwrap();
        p.apply(next_secret, 100, 123);
        assert_eq!(filter_counts(&p, &pck).hidden, 22);
        assert_eq!(filter_counts(&p, &pck).unlocked, 9);
        assert_eq!(filter_counts(&p, &pck).locked, 46);
        assert_eq!(entries(&p, &pck, Filter::Hidden, false).len(), 22);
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
        let rows = entries(&p, &pck, Filter::Hidden, false);
        let mut st = ListState {
            credits: false,
            credits_legal: false,
            credits_scroll: 0,
            filter: Filter::Hidden,
            reveal_hidden: false,
            expand_hidden: false,
            revealed_hidden: BTreeSet::new(),
            concealed_hidden: BTreeSet::new(),
            selected: 0,
            detail_id: None,
            detail_scroll_lines: 0,
            scroll_row: 2,
            scroll_position: 2.0,
            key: "F4".into(),
            pad: false,
            pad_ps: false,
            controller_toggle: 0x0302,
        };
        assert_eq!(
            activate_selected(&mut st, &rows, &pck, &p),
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
            activate_selected(&mut st, &rows, &pck, &p),
            SelectionEffect::OpenedDetails(2)
        );
        st.detail_scroll_lines = 2;
        assert!(close_details(&mut st, &rows));
        assert_eq!(st.selected, 0);
        assert_eq!(st.scroll_row, 2);
        assert_eq!(st.detail_scroll_lines, 0);
        assert!(hide_spoiler(&mut st, &pck, &p, 2));
        assert!(!st.revealed_hidden.contains(&2));
        assert!(!hide_spoiler(&mut st, &pck, &p, 2));
        p.apply(2, 100, 12);
        assert!(entries(&p, &pck, Filter::Hidden, false).is_empty());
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
