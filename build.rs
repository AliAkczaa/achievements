use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::io::Cursor;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-env-changed=RC");
    println!("cargo:rerun-if-env-changed=WindowsSdkDir");
    println!("cargo:rerun-if-env-changed=WindowsSDKVersion");
    embed_windows_version_info();
    let source = Path::new("pack/achievement-icons");
    println!("cargo:rerun-if-changed={}", source.display());
    let mut files = fs::read_dir(source)
        .unwrap_or_else(|error| {
            panic!(
                "required achievement icon directory {} is unavailable: {error}",
                source.display()
            )
        })
        .map(|entry| {
            entry
                .unwrap_or_else(|error| {
                    panic!("cannot read an entry in {}: {error}", source.display())
                })
                .path()
        })
        .collect::<Vec<_>>();
    files.sort();

    let out = std::env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR");
    let out = Path::new(&out);
    let logo_path = Path::new("docs/assets/logo.png");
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
                "achievement icon must be named <catalog-row>.png: {}",
                path.display()
            );
        };
        assert!(
            (1..=55).contains(&id),
            "achievement icon ID must be a catalog row (1..55): {}",
            path.display()
        );
        assert!(ids.insert(id), "duplicate achievement icon ID {id}");
        let encoded = fs::read(&path)
            .unwrap_or_else(|error| panic!("cannot read {}: {error}", path.display()));
        assert!(
            encoded.len() <= 4 * 1024 * 1024,
            "achievement icon is larger than 4 MiB: {}",
            path.display()
        );
        let (width, height, rgba) = if extension.eq_ignore_ascii_case("png") {
            decode_png(&encoded, &path)
        } else {
            decode_jpeg(&encoded, &path)
        };
        assert!(
            width > 0 && height > 0 && width <= 1024 && height <= 1024,
            "achievement icon dimensions must be between 1 and 1024 pixels: {}",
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
            .expect("achievement icon total size overflow");
        assert!(
            total_bytes <= 32 * 1024 * 1024,
            "embedded achievement icons exceed 32 MiB total"
        );
        let embedded_id = if id == 55 { u32::MAX } else { id };
        let mut pixels = Vec::with_capacity(rgba.len() * 4);
        for pixel in rgba {
            pixels.extend_from_slice(&pixel);
        }
        fs::write(out.join(format!("achievement-icon-{id}.rgba")), pixels)
            .unwrap_or_else(|error| panic!("cannot stage {}: {error}", path.display()));
        writeln!(
            &mut generated,
            "static ACHIEVEMENT_ICON_{id}: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/achievement-icon-{id}.rgba\"));"
        ).unwrap();
        writeln!(
            &mut entries,
            "    ({embedded_id}, {width}, {height}, ACHIEVEMENT_ICON_{id}),"
        )
        .unwrap();
    }
    assert_eq!(
        ids.len(),
        55,
        "every build requires all 55 achievement icons; found {}",
        ids.len()
    );
    entries.push_str("]");
    generated.push_str(&entries);
    generated.push_str("\n}");
    fs::write(out.join("achievement_icons.rs"), generated).expect("write embedded icons");
}

fn embed_windows_version_info() {
    let target = env::var("TARGET").unwrap_or_default();
    let host = env::var("HOST").unwrap_or_default();
    if !target.ends_with("-pc-windows-msvc") || !host.contains("windows") {
        return;
    }

    let version = env::var("CARGO_PKG_VERSION").expect("Cargo package version");
    let numeric = version
        .split(['-', '+'])
        .next()
        .unwrap_or("0.0.0")
        .split('.')
        .map(|part| part.parse::<u16>().unwrap_or(0))
        .collect::<Vec<_>>();
    let (major, minor, patch) = (
        *numeric.first().unwrap_or(&0),
        *numeric.get(1).unwrap_or(&0),
        *numeric.get(2).unwrap_or(&0),
    );
    let out_dir = env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR");
    let out = Path::new(&out_dir);
    let rc_path = out.join("achievements-version.rc");
    let res_path = out.join("achievements-version.res");
    let resource = format!(
        r#"1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x00040004L
FILETYPE 0x00000002L
FILESUBTYPE 0
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "Comments", "More than just achievements.\\0"
      VALUE "ProjectURL", "https://github.com/AliAkczaa/gta-vi-achievements-enhanced\\0"
      VALUE "CompanyName", "MowMiAli\0"
      VALUE "FileDescription", "GTA VI Achievements Enhanced\0"
      VALUE "FileVersion", "{version}\0"
      VALUE "InternalName", "achievements\0"
      VALUE "LegalCopyright", "Copyright (c) MowMiAli; original core by Sumo1433 (MIT)\0"
      VALUE "OriginalFilename", "achievements.dll\0"
      VALUE "ProductName", "GTA VI Achievements Enhanced\0"
      VALUE "ProductVersion", "{version}\0"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x0409, 1200
  END
END
"#
    );
    fs::write(&rc_path, resource).expect("write Windows version resource");
    let rc = find_resource_compiler().unwrap_or_else(|| {
        panic!("Windows SDK rc.exe is required to embed VERSIONINFO in the MSVC DLL")
    });
    let status = Command::new(&rc)
        .arg("/nologo")
        .arg(format!("/fo{}", res_path.display()))
        .arg(&rc_path)
        .status()
        .unwrap_or_else(|error| panic!("cannot run {}: {error}", rc.display()));
    assert!(status.success(), "rc.exe failed to compile VERSIONINFO");
    println!("cargo:rustc-link-arg-cdylib={}", res_path.display());
}

fn find_resource_compiler() -> Option<std::path::PathBuf> {
    if let Some(rc) = env::var_os("RC") {
        let path = std::path::PathBuf::from(rc);
        if path.is_file() {
            return Some(path);
        }
    }
    let mut roots = Vec::new();
    if let Some(sdk) = env::var_os("WindowsSdkDir") {
        let version = env::var_os("WindowsSDKVersion").unwrap_or_default();
        roots.push(std::path::PathBuf::from(sdk).join("bin").join(version));
    }
    if let Some(program_files) = env::var_os("ProgramFiles(x86)") {
        let base = std::path::PathBuf::from(program_files).join("Windows Kits/10/bin");
        if let Ok(versions) = fs::read_dir(base) {
            let mut versions = versions
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .collect::<Vec<_>>();
            versions.sort();
            versions.reverse();
            roots.extend(versions);
        }
    }
    roots
        .into_iter()
        .map(|root| root.join("x64/rc.exe"))
        .find(|path| path.is_file())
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
