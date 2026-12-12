use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::io::Cursor;
use std::path::Path;

fn main() {
    let source = Path::new("pack/private-icons");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_PRIVATE_ART");
    let include_private_art = std::env::var_os("CARGO_FEATURE_PRIVATE_ART").is_some();
    let mut files = if include_private_art {
        println!("cargo:rerun-if-changed={}", source.display());
        fs::read_dir(source)
            .map(|entries| {
                entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    files.sort();

    let out = std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR");
    let out = Path::new(&out);
    let logo_path = Path::new("docs/achievements-logo.png");
    println!("cargo:rerun-if-changed={}", logo_path.display());
    let logo_encoded = fs::read(logo_path).unwrap_or_else(|error| {
        panic!("cannot read project logo {}: {error}", logo_path.display())
    });
    let (logo_width, logo_height, logo_rgba) = decode_png(&logo_encoded, logo_path);
    assert_eq!(
        (logo_width, logo_height),
        (256, 256),
        "project logo must be 256x256"
    );
    assert!(
        logo_rgba.iter().any(|pixel| pixel[3] == 0),
        "project logo must keep transparent pixels"
    );
    assert!(
        logo_rgba.iter().any(|pixel| pixel[3] > 0),
        "project logo cannot be fully transparent"
    );
    fs::write(
        out.join("project-logo.rgba"),
        logo_rgba.into_iter().flatten().collect::<Vec<_>>(),
    )
    .expect("embed decoded project logo");

    let mut generated = String::from("{\n");
    let mut entries = String::from("&[\n");
    let mut ids = BTreeSet::new();
    let mut total_bytes = 0usize;
    for path in files {
        let Some(extension) = path.extension().and_then(|ext| ext.to_str()) else {
            continue;
        };
        if !matches!(
            extension.to_ascii_lowercase().as_str(),
            "png" | "jpg" | "jpeg"
        ) {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
        let Some(id) = path
            .file_stem()
            .and_then(|name| name.to_str())
            .and_then(|name| name.parse::<u32>().ok())
        else {
            panic!(
                "private achievement icon must be named <catalog-row>.png: {}",
                path.display()
            );
        };
        assert!(
            (1..=55).contains(&id),
            "private icon ID must be a catalog row (1..55): {}",
            path.display()
        );
        assert!(ids.insert(id), "duplicate private icon ID {id}");
        let encoded = fs::read(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        assert!(
            encoded.len() <= 4 * 1024 * 1024,
            "private icon is larger than 4 MiB: {}",
            path.display()
        );
        let (width, height, rgba) = if extension.eq_ignore_ascii_case("png") {
            decode_png(&encoded, &path)
        } else {
            decode_jpeg(&encoded, &path)
        };
        assert!(
            width > 0 && height > 0 && width <= 1024 && height <= 1024,
            "private icon dimensions must be between 1 and 1024 pixels: {}",
            path.display()
        );
        assert_eq!(
            rgba.len(),
            width as usize * height as usize,
            "unexpected decoded pixel count: {}",
            path.display()
        );
        total_bytes = total_bytes
            .checked_add(rgba.len() * 4)
            .expect("private icon total size overflow");
        assert!(
            total_bytes <= 32 * 1024 * 1024,
            "embedded private icons exceed 32 MiB total"
        );
        let embedded_id = if id == 55 { u32::MAX } else { id };
        let mut pixels = Vec::with_capacity(rgba.len() * 4);
        for pixel in rgba {
            pixels.extend_from_slice(&pixel);
        }
        fs::write(out.join(format!("private-icon-{id}.rgba")), pixels)
            .unwrap_or_else(|error| panic!("cannot stage {}: {error}", path.display()));
        writeln!(
            &mut generated,
            "static PRIVATE_ICON_{id}: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/private-icon-{id}.rgba\"));"
        ).unwrap();
        writeln!(
            &mut entries,
            "    ({embedded_id}, {width}, {height}, PRIVATE_ICON_{id}),"
        )
        .unwrap();
    }
    entries.push_str("]");
    generated.push_str(&entries);
    generated.push_str("\n}");
    fs::write(out.join("private_icons.rs"), generated).expect("write embedded icons");
}

fn decode_png(encoded: &[u8], path: &Path) -> (u32, u32, Vec<[u8; 4]>) {
    let mut decoder = png::Decoder::new(Cursor::new(encoded));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder
        .read_info()
        .unwrap_or_else(|error| panic!("invalid PNG {}: {error}", path.display()));
    let (width, height) = (reader.info().width, reader.info().height);
    let mut decoded = vec![0; reader.output_buffer_size()];
    let info = reader
        .next_frame(&mut decoded)
        .unwrap_or_else(|error| panic!("cannot decode {}: {error}", path.display()));
    assert_eq!((info.width, info.height), (width, height));
    let channels = info.color_type.samples();
    let rgba = decoded[..info.buffer_size()]
        .chunks_exact(channels)
        .map(|p| match channels {
            4 => [p[0], p[1], p[2], p[3]],
            3 => [p[0], p[1], p[2], 255],
            2 => [p[0], p[0], p[0], p[1]],
            _ => [p[0], p[0], p[0], 255],
        })
        .collect();
    (width, height, rgba)
}

fn decode_jpeg(encoded: &[u8], path: &Path) -> (u32, u32, Vec<[u8; 4]>) {
    let mut decoder = jpeg_decoder::Decoder::new(Cursor::new(encoded));
    let decoded = decoder
        .decode()
        .unwrap_or_else(|error| panic!("invalid JPEG {}: {error}", path.display()));
    let info = decoder
        .info()
        .expect("JPEG decoder returned image data without metadata");
    let (width, height) = (u32::from(info.width), u32::from(info.height));
    let rgba = match info.pixel_format {
        jpeg_decoder::PixelFormat::L8 => decoded.iter().map(|&v| [v, v, v, 255]).collect(),
        jpeg_decoder::PixelFormat::RGB24 => decoded
            .chunks_exact(3)
            .map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        other => panic!(
            "unsupported JPEG pixel format {other:?} in {}",
            path.display()
        ),
    };
    (width, height, rgba)
}
