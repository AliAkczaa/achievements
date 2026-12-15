//! Text as a coverage mask. On Windows, GDI draws it with the system's UI font (font linking
//! covers Chinese); elsewhere (tests and previews) fontdue does, with a font from the system.
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex, OnceLock};

/// A line of text: `w` x `h` coverage values, 0 to 255.
pub struct Mask {
    pub w: usize,
    pub h: usize,
    pub a: Vec<u8>,
}

struct CacheEntry<V> {
    text: String,
    px: u32,
    weight: u16,
    value: V,
}

struct TextCache<V> {
    items: HashMap<u64, Vec<CacheEntry<V>>>,
    len: usize,
}

impl<V> Default for TextCache<V> {
    fn default() -> Self {
        Self {
            items: HashMap::new(),
            len: 0,
        }
    }
}

fn cache_hash(text: &str, px: f32, weight: u16) -> (u64, u32) {
    let px = px.to_bits();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut hasher);
    px.hash(&mut hasher);
    weight.hash(&mut hasher);
    (hasher.finish(), px)
}

fn cache_get<V: Clone>(cache: &Mutex<TextCache<V>>, text: &str, px: f32, weight: u16) -> Option<V> {
    let (hash, px) = cache_hash(text, px, weight);
    let cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    cache
        .items
        .get(&hash)?
        .iter()
        .find(|entry| entry.px == px && entry.weight == weight && entry.text == text)
        .map(|entry| entry.value.clone())
}

fn cache_insert<V>(cache: &Mutex<TextCache<V>>, text: &str, px: f32, weight: u16, value: V) {
    let (hash, px) = cache_hash(text, px, weight);
    let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(entry) = cache.items.get_mut(&hash).and_then(|items| {
        items
            .iter_mut()
            .find(|entry| entry.px == px && entry.weight == weight && entry.text == text)
    }) {
        entry.value = value;
        return;
    }
    // Pack text and generated labels are finite in normal play. The cap bounds memory if a
    // custom pack or external caller supplies an unbounded stream of strings.
    if cache.len >= 8192 {
        cache.items.clear();
        cache.len = 0;
    }
    cache.items.entry(hash).or_default().push(CacheEntry {
        text: text.to_owned(),
        px,
        weight,
        value,
    });
    cache.len += 1;
}

static WIDTH_CACHE: OnceLock<Mutex<TextCache<f32>>> = OnceLock::new();
static MASK_CACHE: OnceLock<Mutex<TextCache<Arc<Mask>>>> = OnceLock::new();

#[cfg(windows)]
mod imp {
    use super::Mask;
    use crate::win::*;
    use std::ffi::c_void;

    const DT_CALCRECT: u32 = 0x400;
    const DT_SINGLELINE: u32 = 0x20;
    const DT_NOPREFIX: u32 = 0x800;

    struct Dc {
        dc: HANDLE,
        font: HANDLE,
        old: HANDLE,
    }
    impl Dc {
        fn new(px: f32, weight: u16) -> Dc {
            unsafe {
                let dc = CreateCompatibleDC(std::ptr::null_mut());
                let face = wide("Segoe UI");
                // ANTIALIASED_QUALITY: grey coverage that keeps its shape on any background
                let font = CreateFontW(
                    -(px.round() as i32),
                    0,
                    0,
                    0,
                    weight as i32,
                    0,
                    0,
                    0,
                    1,
                    0,
                    0,
                    4,
                    0,
                    face.as_ptr(),
                );
                let old = SelectObject(dc, font);
                Dc { dc, font, old }
            }
        }
        fn size(&self, s: &[u16]) -> (i32, i32) {
            let mut r = RECT::default();
            unsafe {
                DrawTextW(
                    self.dc,
                    s.as_ptr(),
                    s.len() as i32,
                    &mut r,
                    DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
                )
            };
            (r.right - r.left, r.bottom - r.top)
        }
    }
    impl Drop for Dc {
        fn drop(&mut self) {
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.font);
                DeleteDC(self.dc);
            }
        }
    }

    pub fn raw_width(s: &str, px: f32, weight: u16) -> f32 {
        let w: Vec<u16> = s.encode_utf16().collect();
        Dc::new(px, weight).size(&w).0 as f32
    }

    pub fn raw_render(s: &str, px: f32, weight: u16) -> Mask {
        let t: Vec<u16> = s.encode_utf16().collect();
        let d = Dc::new(px, weight);
        let (w, h) = d.size(&t);
        let (w, h) = (w.max(1) + 2, h.max(1));
        unsafe {
            let bi = BITMAPINFOHEADER {
                size: 40,
                width: w,
                height: -h,
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                xppm: 0,
                yppm: 0,
                clr_used: 0,
                clr_important: 0,
            };
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(d.dc, &bi, 0, &mut bits, std::ptr::null_mut(), 0);
            if bmp.is_null() || bits.is_null() {
                return Mask {
                    w: 1,
                    h: 1,
                    a: vec![0],
                };
            }
            let old = SelectObject(d.dc, bmp);
            std::ptr::write_bytes(bits as *mut u32, 0, (w * h) as usize);
            SetBkMode(d.dc, 1);
            SetTextColor(d.dc, 0x00ff_ffff);
            let mut r = RECT {
                left: 1,
                top: 0,
                right: w,
                bottom: h,
            };
            DrawTextW(
                d.dc,
                t.as_ptr(),
                t.len() as i32,
                &mut r,
                DT_SINGLELINE | DT_NOPREFIX,
            );
            GdiFlush();
            let px = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize);
            let a = px.iter().map(|p| ((p >> 8) & 255) as u8).collect();
            SelectObject(d.dc, old);
            DeleteObject(bmp);
            Mask {
                w: w as usize,
                h: h as usize,
                a,
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    use super::Mask;
    use std::sync::OnceLock;

    const REGULAR: [&str; 3] = [
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
    ];
    const BOLD: [&str; 3] = [
        "/usr/share/fonts/truetype/noto/NotoSans-SemiBold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf",
    ];

    fn load(env: &str, list: &[&str]) -> Option<fontdue::Font> {
        let paths = std::env::var(env)
            .ok()
            .into_iter()
            .chain(list.iter().map(|s| s.to_string()));
        for p in paths {
            if let Ok(b) = std::fs::read(&p) {
                if let Ok(f) = fontdue::Font::from_bytes(b, fontdue::FontSettings::default()) {
                    return Some(f);
                }
            }
        }
        None
    }

    fn font(bold: bool) -> Option<&'static fontdue::Font> {
        static R: OnceLock<Option<fontdue::Font>> = OnceLock::new();
        static B: OnceLock<Option<fontdue::Font>> = OnceLock::new();
        if bold {
            B.get_or_init(|| load("ACH_FONT_BOLD", &BOLD).or_else(|| load("ACH_FONT", &REGULAR)))
                .as_ref()
        } else {
            R.get_or_init(|| load("ACH_FONT", &REGULAR)).as_ref()
        }
    }

    pub fn raw_width(s: &str, px: f32, weight: u16) -> f32 {
        let Some(f) = font(weight >= 600) else {
            return s.chars().count() as f32 * px * 0.55;
        };
        s.chars().map(|c| f.metrics(c, px).advance_width).sum()
    }

    pub fn raw_render(s: &str, px: f32, weight: u16) -> Mask {
        let Some(f) = font(weight >= 600) else {
            return Mask {
                w: 1,
                h: 1,
                a: vec![0],
            };
        };
        let lm = f.horizontal_line_metrics(px).unwrap();
        let h = (lm.ascent - lm.descent).ceil().max(1.0) as usize;
        let w = raw_width(s, px, weight).ceil() as usize + 2;
        let mut a = vec![0u8; w * h];
        let mut x = 1.0f32;
        for c in s.chars() {
            let (m, bmp) = f.rasterize(c, px);
            let gx = (x + m.xmin as f32).round() as i32;
            let gy = (lm.ascent - m.height as f32 - m.ymin as f32).round() as i32;
            for yy in 0..m.height {
                for xx in 0..m.width {
                    let (tx, ty) = (gx + xx as i32, gy + yy as i32);
                    if tx >= 0 && ty >= 0 && (tx as usize) < w && (ty as usize) < h {
                        let i = ty as usize * w + tx as usize;
                        a[i] = a[i].max(bmp[yy * m.width + xx]);
                    }
                }
            }
            x += m.advance_width;
        }
        Mask { w, h, a }
    }
}

pub fn width(s: &str, px: f32, weight: u16) -> f32 {
    let cache = WIDTH_CACHE.get_or_init(|| Mutex::new(TextCache::default()));
    if let Some(width) = cache_get(cache, s, px, weight) {
        return width;
    }
    let width = imp::raw_width(s, px, weight);
    cache_insert(cache, s, px, weight, width);
    width
}

pub fn render(s: &str, px: f32, weight: u16) -> Arc<Mask> {
    let cache = MASK_CACHE.get_or_init(|| Mutex::new(TextCache::default()));
    if let Some(mask) = cache_get(cache, s, px, weight) {
        return mask;
    }
    let mask = Arc::new(imp::raw_render(s, px, weight));
    cache_insert(cache, s, px, weight, Arc::clone(&mask));
    mask
}

/// `s` cut to fit `max` pixels, with an ellipsis when cut.
pub fn fit(s: &str, px: f32, weight: u16, max: f32) -> String {
    if width(s, px, weight) <= max {
        return s.to_string();
    }
    let chars: Vec<char> = s.chars().collect();
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let t: String = chars[..mid]
            .iter()
            .collect::<String>()
            .trim_end()
            .to_string()
            + "…";
        if width(&t, px, weight) <= max {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    chars[..lo]
        .iter()
        .collect::<String>()
        .trim_end()
        .to_string()
        + "…"
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn windows_font_linking_renders_cjk_and_cyrillic_samples() {
        for sample in [
            "汉字",
            "漢字",
            "Українська",
            "Русский",
            "Français très long",
        ] {
            let mask = render(sample, 18.0, 400);
            assert!(mask.a.iter().any(|coverage| *coverage != 0), "{sample}");
        }
        assert_ne!(render("汉", 18.0, 400).a, render("字", 18.0, 400).a);
        assert_ne!(render("漢", 18.0, 400).a, render("字", 18.0, 400).a);
    }
}
