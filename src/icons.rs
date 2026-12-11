//! Decoding icon files. In the game, Windows Imaging Component reads PNG, JPEG, WebP and BMP;
//! off Windows (previews) PNG is read with the png crate.
use crate::gfx::Image;
use std::path::Path;
use std::sync::OnceLock;

/// Decoded once from the indexed, transparent PNG by the build script.
pub fn project_logo() -> Option<&'static Image> {
    static LOGO: OnceLock<Option<Image>> = OnceLock::new();
    LOGO.get_or_init(|| {
        let rgba = include_bytes!(concat!(env!("OUT_DIR"), "/project-logo.rgba"));
        if rgba.len() != 256 * 256 * 4 {
            return None;
        }
        let px = rgba
            .chunks_exact(4)
            .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
            .collect();
        Some(Image { w: 256, h: 256, px })
    })
    .as_ref()
}

/// Optional private PNGs decoded by the build script and embedded as raw RGBA in the DLL.
/// The corresponding source files are local-only and should not be committed or redistributed.
pub fn embedded(id: u32) -> Option<Image> {
    static ICONS: &[(u32, usize, usize, &[u8])] =
        include!(concat!(env!("OUT_DIR"), "/private_icons.rs"));
    let (_, w, h, rgba) = ICONS.iter().find(|(icon_id, _, _, _)| *icon_id == id)?;
    if rgba.len() != w.checked_mul(*h)?.checked_mul(4)? {
        return None;
    }
    let px = rgba
        .chunks_exact(4)
        .map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]])
        .collect();
    Some(Image { w: *w, h: *h, px })
}

#[cfg(windows)]
mod imp {
    use crate::gfx::Image;
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const CLSID_WIC_FACTORY: Guid = Guid(
        0xcacaf262,
        0x9370,
        0x4615,
        [0xa1, 0x3b, 0x9f, 0x55, 0x39, 0xda, 0x4c, 0x0a],
    );
    const IID_WIC_FACTORY: Guid = Guid(
        0xec5ec8a9,
        0xc395,
        0x4314,
        [0x9c, 0x77, 0x54, 0xd7, 0xa9, 0x35, 0xff, 0x70],
    );
    const FMT_32BPP_BGRA: Guid = Guid(
        0x6fddc324,
        0x4e03,
        0x4bfe,
        [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0f],
    );

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(r: *mut c_void, flags: u32) -> i32;
        fn CoCreateInstance(
            clsid: *const Guid,
            outer: *mut c_void,
            ctx: u32,
            iid: *const Guid,
            out: *mut *mut c_void,
        ) -> i32;
    }

    /// Method `i` of a COM object's vtable.
    unsafe fn m<F: Copy>(obj: *mut c_void, i: usize) -> F {
        let vt = *(obj as *const *const usize);
        std::mem::transmute_copy(&*vt.add(i))
    }
    unsafe fn release(obj: *mut c_void) {
        if !obj.is_null() {
            m::<unsafe extern "system" fn(*mut c_void) -> u32>(obj, 2)(obj);
        }
    }

    pub fn load(path: &std::path::Path) -> Option<Image> {
        unsafe {
            CoInitializeEx(std::ptr::null_mut(), 0x2);
            let mut factory = std::ptr::null_mut();
            if CoCreateInstance(
                &CLSID_WIC_FACTORY,
                std::ptr::null_mut(),
                1,
                &IID_WIC_FACTORY,
                &mut factory,
            ) < 0
            {
                return None;
            }
            let wpath = crate::win::wide(&path.to_string_lossy());
            let mut dec = std::ptr::null_mut();
            let create: unsafe extern "system" fn(
                *mut c_void,
                *const u16,
                *const Guid,
                u32,
                u32,
                *mut *mut c_void,
            ) -> i32 = m(factory, 3);
            let out = if create(
                factory,
                wpath.as_ptr(),
                std::ptr::null(),
                0x8000_0000,
                0,
                &mut dec,
            ) >= 0
            {
                decode(factory, dec)
            } else {
                None
            };
            release(factory);
            out
        }
    }

    /// Frame 0 of a decoder as straight RGBA (the decoder is released).
    unsafe fn decode(factory: *mut c_void, dec: *mut c_void) -> Option<Image> {
        let mut frame = std::ptr::null_mut();
        let get_frame: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            m(dec, 13);
        let mut conv = std::ptr::null_mut();
        let mut out = None;
        if get_frame(dec, 0, &mut frame) >= 0 {
            let new_conv: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                m(factory, 10);
            if new_conv(factory, &mut conv) >= 0 {
                let init: unsafe extern "system" fn(
                    *mut c_void,
                    *mut c_void,
                    *const Guid,
                    u32,
                    *mut c_void,
                    f64,
                    u32,
                ) -> i32 = m(conv, 8);
                let (mut w, mut h) = (0u32, 0u32);
                let size: unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32 =
                    m(conv, 3);
                if init(
                    conv,
                    frame,
                    &FMT_32BPP_BGRA,
                    0,
                    std::ptr::null_mut(),
                    0.0,
                    0,
                ) >= 0
                    && size(conv, &mut w, &mut h) >= 0
                    && w > 0
                    && h > 0
                    && w <= 4096
                    && h <= 4096
                {
                    let mut px = vec![[0u8; 4]; (w * h) as usize];
                    let copy: unsafe extern "system" fn(
                        *mut c_void,
                        *const c_void,
                        u32,
                        u32,
                        *mut u8,
                    ) -> i32 = m(conv, 7);
                    if copy(
                        conv,
                        std::ptr::null(),
                        w * 4,
                        w * h * 4,
                        px.as_mut_ptr() as *mut u8,
                    ) >= 0
                    {
                        for p in &mut px {
                            p.swap(0, 2); // BGRA -> RGBA
                        }
                        out = Some(Image {
                            w: w as usize,
                            h: h as usize,
                            px,
                        });
                    }
                }
            }
        }
        release(conv);
        release(frame);
        release(dec);
        out
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::gfx::Image;

    pub fn load(path: &std::path::Path) -> Option<Image> {
        let file = std::fs::File::open(path).ok()?;
        let mut d = png::Decoder::new(std::io::BufReader::new(file));
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).ok()?;
        let (w, h) = (info.width as usize, info.height as usize);
        let ch = info.color_type.samples();
        let px = buf[..w * h * ch]
            .chunks(ch)
            .map(|c| match ch {
                4 => [c[0], c[1], c[2], c[3]],
                3 => [c[0], c[1], c[2], 255],
                2 => [c[0], c[0], c[0], c[1]],
                _ => [c[0], c[0], c[0], 255],
            })
            .collect();
        Some(Image { w, h, px })
    }
}

pub fn load(path: &Path) -> Option<Image> {
    imp::load(path)
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "private-art")]
    #[test]
    fn optional_build_import_decodes_its_embedded_rgba() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pack/private-icons");
        for row in 1..=55 {
            let present = ["png", "jpg", "jpeg"]
                .into_iter()
                .any(|ext| dir.join(format!("{row}.{ext}")).is_file());
            if present {
                let id = if row == 55 {
                    crate::pack::AGGREGATE_ID
                } else {
                    row
                };
                let image = super::embedded(id).expect("build-time image should be embedded");
                assert!(image.w > 0 && image.h > 0);
                assert_eq!(image.px.len(), image.w * image.h);
            }
        }
    }

    #[cfg(not(feature = "private-art"))]
    #[test]
    fn public_default_omits_local_art_even_when_present() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("pack/private-icons");
        for row in 1..=55 {
            let present = ["png", "jpg", "jpeg"]
                .into_iter()
                .any(|ext| dir.join(format!("{row}.{ext}")).is_file());
            if present {
                let id = if row == 55 {
                    crate::pack::AGGREGATE_ID
                } else {
                    row
                };
                assert!(super::embedded(id).is_none());
            }
        }
    }

    #[test]
    fn project_logo_is_embedded_once_with_alpha() {
        let image = super::project_logo().expect("build-time logo should be embedded");
        assert_eq!((image.w, image.h), (256, 256));
        assert_eq!(image.px.len(), 256 * 256);
        assert!(image.px.iter().any(|pixel| pixel[3] == 0));
        assert!(image.px.iter().any(|pixel| pixel[3] == 255));
        assert!(std::ptr::eq(image, super::project_logo().unwrap()));
    }
}
