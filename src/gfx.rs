//! A small software canvas: antialiased shapes, gradients, soft shadows, images and text,
//! composited with straight "over". The result goes to a layered window as premultiplied BGRA.
#![allow(clippy::too_many_arguments)]
use crate::text;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgba(pub f32, pub f32, pub f32, pub f32);

impl Rgba {
    pub const fn hex(v: u32) -> Rgba {
        Rgba(
            ((v >> 16) & 255) as f32 / 255.0,
            ((v >> 8) & 255) as f32 / 255.0,
            (v & 255) as f32 / 255.0,
            1.0,
        )
    }
    pub const fn a(self, a: f32) -> Rgba {
        Rgba(self.0, self.1, self.2, a)
    }
    pub fn mix(self, o: Rgba, t: f32) -> Rgba {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Rgba(
            l(self.0, o.0),
            l(self.1, o.1),
            l(self.2, o.2),
            l(self.3, o.3),
        )
    }
}

#[derive(Clone, Copy)]
pub enum Paint {
    Solid(Rgba),
    /// From `0` at (x0, y0) to `1` at (x1, y1).
    Linear(Rgba, Rgba, f32, f32, f32, f32),
}

impl Paint {
    fn at(&self, x: f32, y: f32) -> Rgba {
        match *self {
            Paint::Solid(c) => c,
            Paint::Linear(a, b, x0, y0, x1, y1) => {
                let (dx, dy) = (x1 - x0, y1 - y0);
                let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(1e-6))
                    .clamp(0.0, 1.0);
                a.mix(b, t)
            }
        }
    }
}

impl From<Rgba> for Paint {
    fn from(c: Rgba) -> Paint {
        Paint::Solid(c)
    }
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// straight RGBA, 0 to 255
    pub px: Vec<[u8; 4]>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// Premultiplied BGRA packed in the native 32-bit format used by layered windows.
    px: Vec<u32>,
    clip: Option<(usize, usize, usize, usize)>,
    #[cfg(feature = "diagnostics")]
    text_occupancy: Option<Vec<u16>>,
    #[cfg(feature = "diagnostics")]
    text_draw_id: u16,
    #[cfg(feature = "diagnostics")]
    text_overlap_pixels: u64,
    #[cfg(feature = "diagnostics")]
    text_clipped_ink_pixels: u64,
    #[cfg(feature = "diagnostics")]
    pub shortened_text_calls: u32,
}

#[derive(Clone, Copy, Hash, PartialEq, Eq)]
struct ShadowKey {
    w: u32,
    h: u32,
    r: u32,
    blur: u32,
    frac_x: u32,
    frac_y: u32,
}

struct ShadowMask {
    w: usize,
    h: usize,
    alpha: Vec<u8>,
}

static SHADOW_CACHE: OnceLock<Mutex<HashMap<ShadowKey, Arc<ShadowMask>>>> = OnceLock::new();

#[cfg(feature = "perf-probe")]
mod profile {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::OnceLock;
    use std::time::Instant;

    #[derive(Default)]
    struct Counters {
        canvas_ns: AtomicU64,
        fill_ns: AtomicU64,
        shadow_ns: AtomicU64,
        image_ns: AtomicU64,
        text_ns: AtomicU64,
        blit_ns: AtomicU64,
        copy_ns: AtomicU64,
    }

    #[derive(Clone, Copy, Default)]
    pub struct Snapshot {
        pub canvas_us: u64,
        pub fill_us: u64,
        pub shadow_us: u64,
        pub image_us: u64,
        pub text_us: u64,
        pub blit_us: u64,
        pub copy_us: u64,
    }

    static COUNTERS: OnceLock<Counters> = OnceLock::new();
    fn counters() -> &'static Counters {
        COUNTERS.get_or_init(Counters::default)
    }
    fn add(counter: &AtomicU64, start: Instant) {
        counter.fetch_add(start.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }

    pub fn reset() {
        let c = counters();
        c.canvas_ns.store(0, Ordering::Relaxed);
        c.fill_ns.store(0, Ordering::Relaxed);
        c.shadow_ns.store(0, Ordering::Relaxed);
        c.image_ns.store(0, Ordering::Relaxed);
        c.text_ns.store(0, Ordering::Relaxed);
        c.blit_ns.store(0, Ordering::Relaxed);
        c.copy_ns.store(0, Ordering::Relaxed);
    }
    pub fn canvas(start: Instant) {
        add(&counters().canvas_ns, start);
    }
    pub fn fill(start: Instant) {
        add(&counters().fill_ns, start);
    }
    pub fn shadow(start: Instant) {
        add(&counters().shadow_ns, start);
    }
    pub fn image(start: Instant) {
        add(&counters().image_ns, start);
    }
    pub fn text(start: Instant) {
        add(&counters().text_ns, start);
    }
    pub fn blit(start: Instant) {
        add(&counters().blit_ns, start);
    }
    pub fn copy(start: Instant) {
        add(&counters().copy_ns, start);
    }
    pub fn snapshot() -> Snapshot {
        let c = counters();
        Snapshot {
            canvas_us: c.canvas_ns.load(Ordering::Relaxed) / 1000,
            fill_us: c.fill_ns.load(Ordering::Relaxed) / 1000,
            shadow_us: c.shadow_ns.load(Ordering::Relaxed) / 1000,
            image_us: c.image_ns.load(Ordering::Relaxed) / 1000,
            text_us: c.text_ns.load(Ordering::Relaxed) / 1000,
            blit_us: c.blit_ns.load(Ordering::Relaxed) / 1000,
            copy_us: c.copy_ns.load(Ordering::Relaxed) / 1000,
        }
    }
}

#[cfg(feature = "perf-probe")]
pub fn reset_profile() {
    profile::reset();
}

#[cfg(feature = "perf-probe")]
pub fn profile_snapshot() -> profile::Snapshot {
    profile::snapshot()
}

/// Signed distance from (px, py) to a rounded rectangle; negative inside.
fn rrect_sd(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let qx = (px - (x + w / 2.0)).abs() - (w / 2.0 - r);
    let qy = (py - (y + h / 2.0)).abs() - (h / 2.0 - r);
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let canvas = Canvas {
            w,
            h,
            px: vec![0; w * h],
            clip: None,
            #[cfg(feature = "diagnostics")]
            text_occupancy: None,
            #[cfg(feature = "diagnostics")]
            text_draw_id: 0,
            #[cfg(feature = "diagnostics")]
            text_overlap_pixels: 0,
            #[cfg(feature = "diagnostics")]
            text_clipped_ink_pixels: 0,
            #[cfg(feature = "diagnostics")]
            shortened_text_calls: 0,
        };
        #[cfg(feature = "perf-probe")]
        profile::canvas(started);
        canvas
    }

    /// Restricts subsequent drawing to a rectangle in canvas coordinates.
    pub fn clip_rect(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let x0 = x.floor().max(0.0) as usize;
        let y0 = y.floor().max(0.0) as usize;
        let x1 = (x + w).ceil().max(0.0) as usize;
        let y1 = (y + h).ceil().max(0.0) as usize;
        self.clip = Some((
            x0.min(self.w),
            y0.min(self.h),
            x1.min(self.w),
            y1.min(self.h),
        ));
    }

    /// Removes a clip previously set with `clip_rect`.
    pub fn clear_clip(&mut self) {
        self.clip = None;
    }

    fn over(&mut self, x: usize, y: usize, c: Rgba, k: f32) {
        if self
            .clip
            .is_some_and(|(x0, y0, x1, y1)| x < x0 || y < y0 || x >= x1 || y >= y1)
        {
            return;
        }
        let a = (c.3 * k).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let src_a = (a * 255.0 + 0.5) as u32;
        let inv = 255 - src_a;
        let src_r = (c.0.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u32;
        let src_g = (c.1.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u32;
        let src_b = (c.2.clamp(0.0, 1.0) * a * 255.0 + 0.5) as u32;
        let p = &mut self.px[y * self.w + x];
        if src_a == 255 {
            *p = 255 << 24 | src_r << 16 | src_g << 8 | src_b;
        } else {
            let dst = *p;
            let blend = |src: u32, dst: u32| (src + (dst * inv + 127) / 255).min(255);
            let r = blend(src_r, (dst >> 16) & 255);
            let g = blend(src_g, (dst >> 8) & 255);
            let b = blend(src_b, dst & 255);
            let alpha = blend(src_a, dst >> 24);
            *p = alpha << 24 | r << 16 | g << 8 | b;
        }
    }

    /// Copies a retained surface into this canvas, clipping to its current clip rectangle.
    /// Fully opaque pixels are copied directly; fully transparent pixels are skipped.
    pub fn blit(&mut self, source: &Canvas, x: i32, y: i32) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let (mut dx0, mut dy0) = (x.max(0) as usize, y.max(0) as usize);
        let (mut dx1, mut dy1) = (
            (x + source.w as i32).max(0).min(self.w as i32) as usize,
            (y + source.h as i32).max(0).min(self.h as i32) as usize,
        );
        if let Some((cx0, cy0, cx1, cy1)) = self.clip {
            dx0 = dx0.max(cx0);
            dy0 = dy0.max(cy0);
            dx1 = dx1.min(cx1);
            dy1 = dy1.min(cy1);
        }
        if dx0 >= dx1 || dy0 >= dy1 {
            return;
        }
        let sx0 = (dx0 as i32 - x) as usize;
        let sy0 = (dy0 as i32 - y) as usize;
        for row in 0..(dy1 - dy0) {
            let src_start = (sy0 + row) * source.w + sx0;
            let dst_start = (dy0 + row) * self.w + dx0;
            let src = &source.px[src_start..src_start + (dx1 - dx0)];
            let dst = &mut self.px[dst_start..dst_start + (dx1 - dx0)];
            for (dst, src) in dst.iter_mut().zip(src) {
                let alpha = src >> 24;
                if alpha == 255 {
                    *dst = *src;
                } else if alpha != 0 {
                    let inv = 255 - alpha;
                    let blend =
                        |source: u32, dest: u32| (source + (dest * inv + 127) / 255).min(255);
                    let r = blend((src >> 16) & 255, (*dst >> 16) & 255);
                    let g = blend((src >> 8) & 255, (*dst >> 8) & 255);
                    let b = blend(src & 255, *dst & 255);
                    let a = blend(alpha, *dst >> 24);
                    *dst = a << 24 | r << 16 | g << 8 | b;
                }
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::blit(started);
    }

    pub fn copy_from(&mut self, source: &Canvas) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        assert_eq!((self.w, self.h), (source.w, source.h));
        self.px.copy_from_slice(&source.px);
        #[cfg(feature = "perf-probe")]
        profile::copy(started);
    }

    /// Paints `paint` with coverage `cov(x, y)` (pixel centres) over the box (x0, y0)-(x1, y1).
    pub fn fill(
        &mut self,
        x0: f32,
        y0: f32,
        x1: f32,
        y1: f32,
        paint: Paint,
        cov: impl Fn(f32, f32) -> f32,
    ) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let mut xs = x0.floor().max(0.0) as usize;
        let mut ys = y0.floor().max(0.0) as usize;
        let mut xe = (x1.ceil().max(0.0) as usize).min(self.w);
        let mut ye = (y1.ceil().max(0.0) as usize).min(self.h);
        if let Some((cx0, cy0, cx1, cy1)) = self.clip {
            xs = xs.max(cx0);
            ys = ys.max(cy0);
            xe = xe.min(cx1);
            ye = ye.min(cy1);
        }
        for y in ys..ye {
            for x in xs..xe {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let k = cov(fx, fy).clamp(0.0, 1.0);
                if k > 0.0 {
                    self.over(x, y, paint.at(fx, fy), k);
                }
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::fill(started);
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, paint: impl Into<Paint>) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let mut xs = (x - 1.0).floor().max(0.0) as usize;
        let mut ys = (y - 1.0).floor().max(0.0) as usize;
        let mut xe = ((x + w + 1.0).ceil().max(0.0) as usize).min(self.w);
        let mut ye = ((y + h + 1.0).ceil().max(0.0) as usize).min(self.h);
        if let Some((cx0, cy0, cx1, cy1)) = self.clip {
            xs = xs.max(cx0);
            ys = ys.max(cy0);
            xe = xe.min(cx1);
            ye = ye.min(cy1);
        }
        let paint = paint.into();
        let inner = r >= 0.5;
        for py in ys..ye {
            let fy = py as f32 + 0.5;
            let solid_row = inner && fy >= y + r && fy <= y + h - r;
            for px in xs..xe {
                let fx = px as f32 + 0.5;
                let solid = solid_row && fx >= x + r && fx <= x + w - r;
                let coverage = if solid {
                    1.0
                } else {
                    (0.5 - rrect_sd(fx, fy, x, y, w, h, r)).clamp(0.0, 1.0)
                };
                if coverage > 0.0 {
                    self.over(px, py, paint.at(fx, fy), coverage);
                }
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::fill(started);
    }

    /// A border of width `t` inside the rounded rectangle.
    pub fn rrect_line(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        t: f32,
        paint: impl Into<Paint>,
    ) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let mut xs = (x - 1.0).floor().max(0.0) as usize;
        let mut ys = (y - 1.0).floor().max(0.0) as usize;
        let mut xe = ((x + w + 1.0).ceil().max(0.0) as usize).min(self.w);
        let mut ye = ((y + h + 1.0).ceil().max(0.0) as usize).min(self.h);
        if let Some((cx0, cy0, cx1, cy1)) = self.clip {
            xs = xs.max(cx0);
            ys = ys.max(cy0);
            xe = xe.min(cx1);
            ye = ye.min(cy1);
        }
        let paint = paint.into();
        let inner_r = (r - t).max(0.0);
        let mut draw_range = |py: usize, start: usize, end: usize| {
            let fy = py as f32 + 0.5;
            for px in start..end {
                let fx = px as f32 + 0.5;
                let outer = rrect_sd(fx, fy, x, y, w, h, r);
                let inner = rrect_sd(fx, fy, x + t, y + t, w - 2.0 * t, h - 2.0 * t, inner_r);
                let coverage = (0.5 - outer).min(0.5 + inner).clamp(0.0, 1.0);
                if coverage > 0.0 {
                    self.over(px, py, paint.at(fx, fy), coverage);
                }
            }
        };
        for py in ys..ye {
            let fy = py as f32 + 0.5;
            if fy >= y + r && fy <= y + h - r {
                let left_end = ((x + t + 2.0).ceil().max(0.0) as usize).min(xe);
                let right_start = ((x + w - t - 2.0).floor().max(0.0) as usize)
                    .max(xs)
                    .min(xe);
                if left_end >= right_start {
                    draw_range(py, xs, xe);
                } else {
                    draw_range(py, xs, left_end);
                    draw_range(py, right_start, xe);
                }
            } else {
                draw_range(py, xs, xe);
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::fill(started);
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, paint: impl Into<Paint>) {
        self.fill(
            cx - r - 1.0,
            cy - r - 1.0,
            cx + r + 1.0,
            cy + r + 1.0,
            paint.into(),
            |px, py| r + 0.5 - ((px - cx).powi(2) + (py - cy).powi(2)).sqrt(),
        );
    }

    /// A ring of thickness `t`, from 12 o'clock clockwise over `frac` of the circle.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, t: f32, frac: f32, paint: impl Into<Paint>) {
        let frac = frac.clamp(0.0, 1.0);
        if frac <= 0.0 {
            return;
        }
        let end = frac * std::f32::consts::TAU;
        let rm = r - t / 2.0;
        let cap = |a: f32| (cx + rm * a.sin(), cy - rm * a.cos());
        let (sx, sy) = cap(0.0);
        let (ex, ey) = cap(end);
        self.fill(
            cx - r - 1.0,
            cy - r - 1.0,
            cx + r + 1.0,
            cy + r + 1.0,
            paint.into(),
            |px, py| {
                let (dx, dy) = (px - cx, py - cy);
                let d = (dx * dx + dy * dy).sqrt();
                let band = (0.5 - (d - rm).abs() + t / 2.0).clamp(0.0, 1.0);
                let mut ang = dx.atan2(-dy);
                if ang < 0.0 {
                    ang += std::f32::consts::TAU;
                }
                let inside = if frac >= 1.0 || ang <= end { band } else { 0.0 };
                // round caps
                let capk = |qx: f32, qy: f32| {
                    t / 2.0 + 0.5 - ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
                };
                inside.max(capk(sx, sy)).max(capk(ex, ey))
            },
        );
    }

    /// A thick line segment with round ends.
    pub fn line(&mut self, ax: f32, ay: f32, bx: f32, by: f32, t: f32, paint: impl Into<Paint>) {
        let h = t / 2.0;
        self.fill(
            ax.min(bx) - h - 1.0,
            ay.min(by) - h - 1.0,
            ax.max(bx) + h + 1.0,
            ay.max(by) + h + 1.0,
            paint.into(),
            |px, py| {
                let (dx, dy) = (bx - ax, by - ay);
                let k = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-6))
                    .clamp(0.0, 1.0);
                h + 0.5 - ((px - ax - k * dx).powi(2) + (py - ay - k * dy).powi(2)).sqrt()
            },
        );
    }

    /// A soft shadow of a rounded rectangle: its shape, blurred by `blur` pixels.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, blur: f32, c: Rgba) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let pad = (blur * 2.0).ceil();
        let (bx, by) = ((x - pad).floor(), (y - pad).floor());
        let (bw, bh) = (
            (w + pad * 2.0).ceil() as usize + 2,
            (h + pad * 2.0).ceil() as usize + 2,
        );
        let rel_x = x - bx;
        let rel_y = y - by;
        let key = ShadowKey {
            w: w.to_bits(),
            h: h.to_bits(),
            r: r.to_bits(),
            blur: blur.to_bits(),
            frac_x: rel_x.fract().to_bits(),
            frac_y: rel_y.fract().to_bits(),
        };
        let cache = SHADOW_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let mask = {
            let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(mask) = cache.get(&key) {
                Arc::clone(mask)
            } else {
                let mut m: Vec<f32> = (0..bw * bh)
                    .map(|i| {
                        let (px, py) = ((i % bw) as f32 + 0.5, (i / bw) as f32 + 0.5);
                        (0.5 - rrect_sd(px, py, rel_x, rel_y, w, h, r)).clamp(0.0, 1.0)
                    })
                    .collect();
                // Three box blurs make the same near-Gaussian shadow as before.
                let rad = ((blur / 2.0).round() as usize).max(1);
                for _ in 0..3 {
                    m = box_blur(&m, bw, bh, rad, true);
                    m = box_blur(&m, bw, bh, rad, false);
                }
                let mask = Arc::new(ShadowMask {
                    w: bw,
                    h: bh,
                    alpha: m
                        .into_iter()
                        .map(|a| (a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8)
                        .collect(),
                });
                if cache.len() >= 16 {
                    cache.clear();
                }
                cache.insert(key, Arc::clone(&mask));
                mask
            }
        };
        for j in 0..mask.h {
            for i in 0..mask.w {
                let (cx, cy) = (bx as i64 + i as i64, by as i64 + j as i64);
                if cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h {
                    self.over(
                        cx as usize,
                        cy as usize,
                        c,
                        mask.alpha[j * mask.w + i] as f32 / 255.0,
                    );
                }
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::shadow(started);
    }

    /// `img` scaled into a `size` square with corner radius `r` (area-averaged). `dim` turns
    /// it grey and dark, for what is still locked.
    pub fn image(&mut self, img: &Image, x: f32, y: f32, size: f32, r: f32, dim: bool) {
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let n = size.round().max(1.0) as usize;
        let (x0, y0) = (x.round(), y.round());
        // cover: crop the longer side
        let side = img.w.min(img.h);
        let (ox, oy) = ((img.w - side) / 2, (img.h - side) / 2);
        for ty in 0..n {
            for tx in 0..n {
                let sx0 = ox + tx * side / n;
                let sx1 = (ox + (tx + 1) * side / n).max(sx0 + 1);
                let sy0 = oy + ty * side / n;
                let sy1 = (oy + (ty + 1) * side / n).max(sy0 + 1);
                let mut acc = [0f32; 4];
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        let p = img.px[sy * img.w + sx];
                        let a = p[3] as f32 / 255.0;
                        for c in 0..3 {
                            acc[c] += p[c] as f32 / 255.0 * a;
                        }
                        acc[3] += a;
                    }
                }
                if acc[3] <= 0.0 {
                    continue;
                }
                let cnt = ((sx1 - sx0) * (sy1 - sy0)) as f32;
                let mut col = Rgba(
                    acc[0] / acc[3],
                    acc[1] / acc[3],
                    acc[2] / acc[3],
                    acc[3] / cnt,
                );
                if dim {
                    let l = (0.3 * col.0 + 0.59 * col.1 + 0.11 * col.2) * 0.42;
                    col = Rgba(l, l, l * 1.05, col.3);
                }
                let (px, py) = (x0 + tx as f32 + 0.5, y0 + ty as f32 + 0.5);
                let k = (0.5 - rrect_sd(px, py, x0, y0, n as f32, n as f32, r)).clamp(0.0, 1.0);
                if k > 0.0
                    && px >= 0.0
                    && py >= 0.0
                    && (px as usize) < self.w
                    && (py as usize) < self.h
                {
                    self.over(px as usize, py as usize, col, k);
                }
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::image(started);
    }

    /// One line of text in the box (x, y, w, h), vertically centred, cut with an ellipsis.
    #[allow(clippy::too_many_arguments)]
    pub fn text(
        &mut self,
        s: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        px: f32,
        weight: u16,
        c: Rgba,
        align: Align,
    ) -> f32 {
        if s.is_empty() || w <= 0.0 {
            return 0.0;
        }
        #[cfg(feature = "perf-probe")]
        let started = std::time::Instant::now();
        let fitted = text::fit(s, px, weight, w);
        #[cfg(feature = "diagnostics")]
        if fitted != s {
            self.shortened_text_calls += 1;
        }
        let s = fitted;
        let m = text::render(&s, px, weight);
        let tw = m.w as f32;
        let lx = match align {
            Align::Left => x,
            Align::Center => x + (w - tw) / 2.0,
            Align::Right => x + w - tw,
        };
        let ly = y + (h - m.h as f32) / 2.0;
        let (lx, ly) = (lx.round() as i64 - 1, ly.round() as i64);
        #[cfg(feature = "diagnostics")]
        {
            self.text_draw_id = self.text_draw_id.wrapping_add(1).max(1);
            if self.text_occupancy.is_none() {
                self.text_occupancy = Some(vec![0; self.w.saturating_mul(self.h)]);
            }
        }
        for j in 0..m.h {
            for i in 0..m.w {
                let a = m.a[j * m.w + i];
                let (cx, cy) = (lx + i as i64, ly + j as i64);
                #[cfg(feature = "diagnostics")]
                if a > 0 {
                    let in_bounds =
                        cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h;
                    let in_clip = self.clip.map_or(true, |(x0, y0, x1, y1)| {
                        in_bounds
                            && (cx as usize) >= x0
                            && (cy as usize) >= y0
                            && (cx as usize) < x1
                            && (cy as usize) < y1
                    });
                    if !in_bounds || !in_clip {
                        self.text_clipped_ink_pixels += 1;
                    } else if let Some(occupancy) = self.text_occupancy.as_mut() {
                        let index = cy as usize * self.w + cx as usize;
                        let previous = occupancy[index];
                        if previous != 0 && previous != self.text_draw_id {
                            self.text_overlap_pixels += 1;
                        }
                        occupancy[index] = self.text_draw_id;
                    }
                }
                if a > 0 && cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h {
                    self.over(cx as usize, cy as usize, c, a as f32 / 255.0);
                }
            }
        }
        #[cfg(feature = "perf-probe")]
        profile::text(started);
        tw
    }

    /// Premultiplied BGRA, as `UpdateLayeredWindow` takes it.
    pub fn bgra(&self) -> &[u32] {
        &self.px
    }

    /// Diagnostics-only pixel-level text collision and clipping totals for offline UI QA.
    #[cfg(feature = "diagnostics")]
    pub fn text_layout_diagnostics(&self) -> (u64, u64) {
        (self.text_overlap_pixels, self.text_clipped_ink_pixels)
    }

    /// Owns a copy for a toast that remains visible after this canvas is dropped.
    pub fn bgra_owned(&self) -> Vec<u32> {
        self.px.clone()
    }

    /// Straight RGBA bytes, for saving a preview.
    pub fn rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        for p in &self.px {
            let p = *p;
            let a = p >> 24;
            let un = |v: u32| {
                if a > 0 {
                    ((v * 255 + a / 2) / a).min(255) as u8
                } else {
                    0
                }
            };
            out.extend_from_slice(&[
                un((p >> 16) & 255),
                un((p >> 8) & 255),
                un(p & 255),
                a as u8,
            ]);
        }
        out
    }

    pub fn alpha_at(&self, x: usize, y: usize) -> f32 {
        ((self.px[y * self.w + x] >> 24) & 255) as f32 / 255.0
    }
}

fn box_blur(src: &[f32], w: usize, h: usize, r: usize, horizontal: bool) -> Vec<f32> {
    let mut out = vec![0.0; src.len()];
    let (outer, inner) = if horizontal { (h, w) } else { (w, h) };
    let idx = |o: usize, i: usize| if horizontal { o * w + i } else { i * w + o };
    let win = (2 * r + 1) as f32;
    for o in 0..outer {
        let mut sum = 0.0;
        for i in 0..=r.min(inner - 1) {
            sum += src[idx(o, i)];
        }
        for i in 0..inner {
            out[idx(o, i)] = sum / win;
            if i + r + 1 < inner {
                sum += src[idx(o, i + r + 1)];
            }
            if i >= r {
                sum -= src[idx(o, i - r)];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "diagnostics")]
    #[test]
    fn diagnostics_detect_overlapping_and_clipped_text_ink() {
        let mut c = Canvas::new(220, 48);
        c.text(
            "overlap",
            4.0,
            4.0,
            100.0,
            28.0,
            20.0,
            400,
            Rgba::hex(0xffffff),
            Align::Left,
        );
        c.text(
            "overlap",
            4.0,
            4.0,
            100.0,
            28.0,
            20.0,
            400,
            Rgba::hex(0xffffff),
            Align::Left,
        );
        c.clip_rect(0.0, 0.0, 20.0, 48.0);
        c.text(
            "clipped",
            4.0,
            4.0,
            100.0,
            28.0,
            20.0,
            400,
            Rgba::hex(0xffffff),
            Align::Left,
        );
        let (overlaps, clipped) = c.text_layout_diagnostics();
        assert!(overlaps > 0);
        assert!(clipped > 0);
        let before = c.shortened_text_calls;
        c.text(
            "long label",
            0.,
            0.,
            12.,
            24.,
            20.,
            400,
            Rgba::hex(0xffffff),
            Align::Left,
        );
        assert_eq!(c.shortened_text_calls, before + 1);
    }

    #[test]
    fn shapes_cover_what_they_should() {
        let mut c = Canvas::new(40, 40);
        c.rrect(10.0, 10.0, 20.0, 20.0, 4.0, Rgba::hex(0xffffff));
        assert_eq!(c.alpha_at(20, 20), 1.0);
        assert_eq!(c.alpha_at(2, 2), 0.0);
        assert!(c.alpha_at(10, 10) < 0.6, "corners are rounded");
        let mut s = Canvas::new(60, 60);
        s.shadow(20.0, 20.0, 20.0, 20.0, 4.0, 8.0, Rgba(0.0, 0.0, 0.0, 1.0));
        assert!(s.alpha_at(30, 30) > 0.8 && s.alpha_at(16, 30) > 0.05 && s.alpha_at(1, 1) < 0.01);
    }

    #[test]
    fn rounded_rect_fast_paths_match_the_reference_coverage() {
        let paint = Paint::Linear(
            Rgba::hex(0x302a41),
            Rgba::hex(0x16131e),
            5.3,
            6.2,
            57.7,
            37.8,
        );
        let mut fast = Canvas::new(72, 54);
        let mut reference = Canvas::new(72, 54);
        fast.rrect(5.3, 6.2, 52.4, 31.6, 8.2, paint);
        reference.fill(4.3, 5.2, 58.7, 38.8, paint, |px, py| {
            (0.5 - rrect_sd(px, py, 5.3, 6.2, 52.4, 31.6, 8.2)).clamp(0.0, 1.0)
        });
        assert_eq!(fast.bgra(), reference.bgra());

        let border = Rgba(0.8, 0.5, 0.2, 0.7);
        let mut fast = Canvas::new(72, 54);
        let mut reference = Canvas::new(72, 54);
        fast.rrect_line(5.3, 6.2, 52.4, 31.6, 8.2, 1.4, border);
        reference.fill(4.3, 5.2, 58.7, 38.8, Paint::Solid(border), |px, py| {
            let d = rrect_sd(px, py, 5.3, 6.2, 52.4, 31.6, 8.2);
            (0.5 - d).min(0.5 + d + 1.4).clamp(0.0, 1.0)
        });
        assert_eq!(fast.bgra(), reference.bgra());
    }

    #[test]
    fn premultiplied_output() {
        let mut c = Canvas::new(2, 1);
        c.rrect(-5.0, -5.0, 20.0, 20.0, 0.0, Rgba::hex(0xff0000).a(0.5));
        let p = c.bgra()[0];
        assert_eq!(p >> 24, 128);
        assert_eq!((p >> 16) & 255, 128);
        assert_eq!(&c.rgba()[..4], &[255, 0, 0, 128]);
    }

    #[test]
    fn clip_limits_drawing_to_the_list_viewport() {
        let mut c = Canvas::new(8, 8);
        c.clip_rect(2.0, 2.0, 2.0, 2.0);
        c.rrect(0.0, 0.0, 8.0, 8.0, 0.0, Rgba::hex(0xffffff));
        assert_eq!(c.alpha_at(2, 2), 1.0);
        assert_eq!(c.alpha_at(1, 2), 0.0);
        assert_eq!(c.alpha_at(2, 4), 0.0);
        c.clear_clip();
        c.circle(6.0, 6.0, 1.0, Rgba::hex(0xffffff));
        assert!(c.alpha_at(6, 6) > 0.5);
    }

    #[test]
    fn arc_covers_its_fraction() {
        let mut c = Canvas::new(41, 41);
        c.arc(20.5, 20.5, 20.0, 4.0, 0.25, Rgba::hex(0xffffff));
        assert!(c.alpha_at(38, 20) > 0.9, "3 o'clock is inside a quarter");
        assert!(c.alpha_at(2, 20) < 0.1, "9 o'clock is not");
    }
}
