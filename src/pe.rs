//! Just enough of the PE format to find a module's import slots and a DLL's exports by name.
//!
//! The same code reads a file on disk and a module mapped in memory: the caller hands over a
//! reader from RVA to bytes. This is how the mod finds the two libHttpClient imports in any
//! build of the game, instead of addresses written for one build.

/// Reads `len` bytes at `rva`, or `None` when they are not there.
pub type Reader<'a> = dyn Fn(u32, usize) -> Option<Vec<u8>> + 'a;

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}
fn u64_at(b: &[u8], at: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(at..at + 8)?.try_into().ok()?))
}

struct Headers {
    pe64: bool,
    /// (rva, size) of the export and import directories
    export: (u32, u32),
    import: (u32, u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageId {
    pub timestamp: u32,
    pub size: u32,
}

fn headers(read: &Reader) -> Option<Headers> {
    let dos = read(0, 64)?;
    if dos.get(..2)? != b"MZ" {
        return None;
    }
    let pe = u32_at(&dos, 0x3c)?;
    let nt = read(pe, 24 + 240)?;
    if nt.get(..4)? != b"PE\0\0" {
        return None;
    }
    let opt = 24usize;
    let (pe64, dirs) = match u16_at(&nt, opt)? {
        0x20b => (true, opt + 112),
        0x10b => (false, opt + 96),
        _ => return None,
    };
    let count = u32_at(&nt, dirs - 4)?;
    let dir = |i: u32| -> Option<(u32, u32)> {
        if i >= count {
            return Some((0, 0));
        }
        let at = dirs + i as usize * 8;
        Some((u32_at(&nt, at)?, u32_at(&nt, at + 4)?))
    };
    Some(Headers {
        pe64,
        export: dir(0)?,
        import: dir(1)?,
    })
}

/// A compact PE identity used to compare an original file with a loaded image.
pub fn image_id(read: &Reader) -> Option<ImageId> {
    let dos = read(0, 64)?;
    if dos.get(..2)? != b"MZ" {
        return None;
    }
    let pe = u32_at(&dos, 0x3c)?;
    let nt = read(pe, 24 + 240)?;
    if nt.get(..4)? != b"PE\0\0" || u16_at(&nt, 24)? != 0x20b {
        return None;
    }
    Some(ImageId {
        timestamp: u32_at(&nt, 8)?,
        size: u32_at(&nt, 24 + 56)?,
    })
}

fn cstr(read: &Reader, rva: u32) -> Option<String> {
    // most names fit one read; near the end of mapped memory fall back to a byte at a time
    if let Some(chunk) = read(rva, 64) {
        if let Some(end) = chunk.iter().position(|b| *b == 0) {
            return String::from_utf8(chunk[..end].to_vec()).ok();
        }
    }
    let mut out = Vec::new();
    for i in 0..256u32 {
        let b = *read(rva.checked_add(i)?, 1)?.first()?;
        if b == 0 {
            return String::from_utf8(out).ok();
        }
        out.push(b);
    }
    None
}

/// The RVA of the import slot (IAT entry) of each of `names` imported from `dll` (case is
/// ignored for the DLL), `None` for one that is not imported by name.
pub fn import_slots(read: &Reader, dll: &str, names: &[&str]) -> Option<Vec<Option<u32>>> {
    let h = headers(read)?;
    let (rva, size) = h.import;
    if rva == 0 || size == 0 {
        return None;
    }
    let width = if h.pe64 { 8 } else { 4 };
    let mut found = vec![None; names.len()];
    let mut any = false;
    for i in 0..4096u32 {
        let d = read(rva.checked_add(i * 20)?, 20)?;
        let (lookup, name, iat) = (u32_at(&d, 0)?, u32_at(&d, 12)?, u32_at(&d, 16)?);
        if name == 0 && iat == 0 {
            break;
        }
        if !cstr(read, name).is_some_and(|n| n.eq_ignore_ascii_case(dll)) {
            continue;
        }
        any = true;
        // names come from the lookup table; a module without one keeps them in the IAT until bound
        let table = if lookup != 0 { lookup } else { iat };
        for k in 0..65536u32 {
            let t = read(table.checked_add(k * width)?, width as usize)?;
            let v = if h.pe64 {
                u64_at(&t, 0)?
            } else {
                u32_at(&t, 0)? as u64
            };
            if v == 0 {
                break;
            }
            let by_ordinal = if h.pe64 { v >> 63 == 1 } else { v >> 31 == 1 };
            if by_ordinal {
                continue;
            }
            let Some(fname) = cstr(read, (v as u32).checked_add(2)?) else {
                continue;
            };
            if let Some(j) = names.iter().position(|n| *n == fname) {
                found[j] = Some(iat + k * width);
            }
        }
    }
    any.then_some(found)
}

/// The RVA of the export `name` (`None` when absent or forwarded elsewhere).
pub fn export_rva(read: &Reader, name: &str) -> Option<u32> {
    let h = headers(read)?;
    let (rva, size) = h.export;
    if rva == 0 {
        return None;
    }
    let d = read(rva, 40)?;
    let (funcs, names, ords) = (u32_at(&d, 28)?, u32_at(&d, 32)?, u32_at(&d, 36)?);
    let count = u32_at(&d, 24)?.min(65536);
    for i in 0..count {
        let n = u32_at(&read(names + i * 4, 4)?, 0)?;
        if cstr(read, n).as_deref() != Some(name) {
            continue;
        }
        let ord = u16_at(&read(ords + i * 2, 2)?, 0)? as u32;
        let f = u32_at(&read(funcs + ord * 4, 4)?, 0)?;
        // an RVA inside the export directory is a forwarder string, not code
        return (f != 0 && !(rva..rva.saturating_add(size)).contains(&f)).then_some(f);
    }
    None
}

/// A reader over a PE file's bytes: RVAs are mapped through the section table.
pub fn file_reader(bytes: &[u8]) -> impl Fn(u32, usize) -> Option<Vec<u8>> + '_ {
    let sections: Vec<(u32, u32, u32, u32)> = (|| {
        let pe = u32_at(bytes, 0x3c)? as usize;
        let n = u16_at(bytes, pe + 6)? as usize;
        let opt_size = u16_at(bytes, pe + 20)? as usize;
        let table = pe + 24 + opt_size;
        Some(
            (0..n.min(96))
                .filter_map(|i| {
                    let s = table + i * 40;
                    // virtual size, virtual address, raw size, raw pointer
                    Some((
                        u32_at(bytes, s + 8)?,
                        u32_at(bytes, s + 12)?,
                        u32_at(bytes, s + 16)?,
                        u32_at(bytes, s + 20)?,
                    ))
                })
                .collect(),
        )
    })()
    .unwrap_or_default();
    let headers_end = sections
        .iter()
        .map(|s| s.3)
        .filter(|p| *p > 0)
        .min()
        .unwrap_or(0x400) as usize;
    move |rva: u32, len: usize| {
        let rva = rva as usize;
        if rva + len <= headers_end {
            return bytes.get(rva..rva + len).map(<[u8]>::to_vec);
        }
        for &(vsize, va, raw_size, raw) in &sections {
            let (va, span) = (va as usize, vsize.max(raw_size) as usize);
            if rva >= va && rva + len <= va + span {
                let off = rva - va;
                let mut out = vec![0u8; len];
                // past the raw data a section is zero-filled
                let have = (raw_size as usize).saturating_sub(off).min(len);
                let start = raw as usize + off;
                out[..have].copy_from_slice(bytes.get(start..start + have)?);
                return Some(out);
            }
        }
        None
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A PE32+ DLL with one section at RVA 0x1000 (file offset 0x200) holding an import table
    /// for `dll` (`imports`, plus one by ordinal) and exports `exports`.
    pub fn build(
        dll: &str,
        imports: &[&str],
        exports: &[(&str, u32)],
        with_lookup: bool,
    ) -> Vec<u8> {
        let mut sec = vec![0u8; 0x1000];
        let base = 0x1000u32;
        let mut at = 0usize;
        let mut put = |sec: &mut Vec<u8>, data: &[u8], align: usize| -> u32 {
            at = at.div_ceil(align) * align;
            sec[at..at + data.len()].copy_from_slice(data);
            let rva = base + at as u32;
            at += data.len();
            rva
        };
        // names
        let dll_name = put(&mut sec, format!("{dll}\0").as_bytes(), 2);
        let mut hints = Vec::new();
        for n in imports {
            let mut b = vec![0u8, 0u8];
            b.extend_from_slice(n.as_bytes());
            b.push(0);
            hints.push(put(&mut sec, &b, 2) as u64);
        }
        hints.push(1u64 << 63 | 7); // by ordinal
        let thunks: Vec<u8> = hints
            .iter()
            .chain([0u64].iter())
            .flat_map(|v| v.to_le_bytes())
            .collect();
        let lookup = put(&mut sec, &thunks, 8);
        let iat = put(&mut sec, &thunks, 8);
        let mut other = [0u8; 20];
        let other_name = put(&mut sec, b"other.dll\0", 2);
        other[12..16].copy_from_slice(&other_name.to_le_bytes());
        other[16..20].copy_from_slice(&iat.to_le_bytes());
        let mut desc = [0u8; 20];
        desc[0..4].copy_from_slice(&(if with_lookup { lookup } else { 0 }).to_le_bytes());
        desc[12..16].copy_from_slice(&dll_name.to_le_bytes());
        desc[16..20].copy_from_slice(&iat.to_le_bytes());
        let mut table = other.to_vec();
        table.extend_from_slice(&desc);
        table.extend_from_slice(&[0u8; 20]);
        let imp = put(&mut sec, &table, 4);
        // exports
        let fnames: Vec<u32> = exports
            .iter()
            .map(|(n, _)| put(&mut sec, format!("{n}\0").as_bytes(), 2))
            .collect();
        let funcs: Vec<u8> = exports.iter().flat_map(|(_, r)| r.to_le_bytes()).collect();
        let funcs = put(&mut sec, &funcs, 4);
        let names: Vec<u8> = fnames.iter().flat_map(|r| r.to_le_bytes()).collect();
        let names = put(&mut sec, &names, 4);
        let ords: Vec<u8> = (0..exports.len() as u16)
            .flat_map(|i| i.to_le_bytes())
            .collect();
        let ords = put(&mut sec, &ords, 2);
        let mut ed = [0u8; 40];
        ed[20..24].copy_from_slice(&(exports.len() as u32).to_le_bytes());
        ed[24..28].copy_from_slice(&(exports.len() as u32).to_le_bytes());
        ed[28..32].copy_from_slice(&funcs.to_le_bytes());
        ed[32..36].copy_from_slice(&names.to_le_bytes());
        ed[36..40].copy_from_slice(&ords.to_le_bytes());
        let exp = put(&mut sec, &ed, 4);

        let mut f = vec![0u8; 0x200];
        f[0..2].copy_from_slice(b"MZ");
        f[0x3c..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        let pe = 0x80;
        f[pe..pe + 4].copy_from_slice(b"PE\0\0");
        f[pe + 4..pe + 6].copy_from_slice(&0x8664u16.to_le_bytes());
        f[pe + 8..pe + 12].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        f[pe + 6..pe + 8].copy_from_slice(&1u16.to_le_bytes());
        f[pe + 20..pe + 22].copy_from_slice(&240u16.to_le_bytes());
        let opt = pe + 24;
        f[opt..opt + 2].copy_from_slice(&0x20bu16.to_le_bytes());
        f[opt + 56..opt + 60].copy_from_slice(&0x2000u32.to_le_bytes());
        f[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());
        f[opt + 112..opt + 116].copy_from_slice(&exp.to_le_bytes());
        f[opt + 116..opt + 120].copy_from_slice(&40u32.to_le_bytes());
        f[opt + 120..opt + 124].copy_from_slice(&imp.to_le_bytes());
        f[opt + 124..opt + 128].copy_from_slice(&60u32.to_le_bytes());
        let s = opt + 240;
        f[s..s + 5].copy_from_slice(b".data");
        f[s + 8..s + 12].copy_from_slice(&0x1000u32.to_le_bytes());
        f[s + 12..s + 16].copy_from_slice(&base.to_le_bytes());
        f[s + 16..s + 20].copy_from_slice(&0x1000u32.to_le_bytes());
        f[s + 20..s + 24].copy_from_slice(&0x200u32.to_le_bytes());
        f.extend_from_slice(&sec);
        f
    }

    /// The same image as the loader maps it: headers at 0, the section at its RVA.
    fn mapped(file: &[u8]) -> Vec<u8> {
        let mut m = vec![0u8; 0x2000];
        m[..0x200].copy_from_slice(&file[..0x200]);
        m[0x1000..0x2000].copy_from_slice(&file[0x200..0x1200]);
        m
    }

    const NAMES: [&str; 2] = [
        "HCHttpCallRequestSetRequestBodyBytes",
        "HCHttpCallRequestSetRequestBodyString",
    ];

    #[test]
    fn finds_import_slots_in_a_file_and_in_memory() {
        let f = build(
            "libHttpClient.GDK.dll",
            &["HCInitialize", NAMES[1], NAMES[0]],
            &[],
            true,
        );
        let id = image_id(&file_reader(&f)).unwrap();
        assert_eq!(
            id,
            ImageId {
                timestamp: 0x1234_5678,
                size: 0x2000
            }
        );
        let from_file = import_slots(&file_reader(&f), "libhttpclient.gdk.dll", &NAMES).unwrap();
        let m = mapped(&f);
        let mem =
            |rva: u32, len: usize| m.get(rva as usize..rva as usize + len).map(<[u8]>::to_vec);
        let from_memory = import_slots(&mem, "libHttpClient.GDK.dll", &NAMES).unwrap();
        assert_eq!(from_file, from_memory);
        let (a, b) = (from_file[0].unwrap(), from_file[1].unwrap());
        assert_eq!(a, b + 8, "slots follow the import order");
        assert_eq!(
            import_slots(&mem, "libHttpClient.GDK.dll", &["Missing"]),
            Some(vec![None])
        );
        assert_eq!(import_slots(&mem, "nothere.dll", &NAMES), None);
    }

    #[test]
    fn names_from_the_iat_when_there_is_no_lookup_table() {
        let f = build("libHttpClient.GDK.dll", &[NAMES[0], NAMES[1]], &[], false);
        let s = import_slots(&file_reader(&f), "libHttpClient.GDK.dll", &NAMES).unwrap();
        assert!(s[0].is_some() && s[1].is_some());
    }

    #[test]
    fn finds_exports() {
        let f = build(
            "x.dll",
            &[],
            &[(NAMES[0], 0x2d10), (NAMES[1], 0x5c00), ("Fwd", 0)],
            true,
        );
        let r = file_reader(&f);
        assert_eq!(export_rva(&r, NAMES[0]), Some(0x2d10));
        assert_eq!(export_rva(&r, NAMES[1]), Some(0x5c00));
        assert_eq!(export_rva(&r, "Fwd"), None);
        assert_eq!(export_rva(&r, "Nope"), None);
    }

    #[test]
    fn rejects_what_is_not_a_pe() {
        let junk = vec![0u8; 4096];
        assert!(import_slots(&file_reader(&junk), "a.dll", &["b"]).is_none());
        assert!(export_rva(&file_reader(b"MZ"), "b").is_none());
    }

    /// Checks the reader on a real Windows file: ACH_TEST_PE=<a .dll or .exe built with mingw>.
    #[test]
    fn a_real_windows_file() {
        let Ok(path) = std::env::var("ACH_TEST_PE") else {
            return;
        };
        let bytes = std::fs::read(path).unwrap();
        let slots = import_slots(
            &file_reader(&bytes),
            "KERNEL32.dll",
            &["GetProcAddress", "LoadLibraryW"],
        )
        .unwrap();
        assert!(slots.iter().all(Option::is_some), "{slots:?}");
    }
}
