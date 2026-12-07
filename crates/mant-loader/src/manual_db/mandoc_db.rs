//! Pure-Rust, read-only `mandoc.db(5)` binary database parser.
//!
//! Format specification: `crates/libmandoc-rs/vendor/mandoc-cvs-20261013T025419Z/mandoc.db.5`.
//! Uses big-endian 32-bit integers, NUL-terminated strings, and double-NUL
//! terminated string lists, with strict bounds and zero `unsafe` code.

use std::{
    collections::BTreeMap,
    fs::File,
    io::{self, Read},
    path::{Component, Path, PathBuf},
};

use super::ManualDbEntry;

const MANDOC_DB_MAGIC: u32 = 0x3a7d_0cdb;
const MANDOC_DB_VERSION: u32 = 1;
const FORM_SRC: u8 = 0x01;
const MAX_MANDOC_DB_BYTES: u64 = 64 * 1024 * 1024;
const MAX_MANDOC_DB_PAGES: usize = 200_000;
const MAX_ENTRIES_PER_PAGE: usize = 256;

/// Load `mandoc.db` from `root` (and localized `<root>/<locale>/mandoc.db`
/// when `locale` is set).
pub(super) fn load_mandoc_db_root(root: &Path, locale: Option<&str>) -> Option<Vec<ManualDbEntry>> {
    let mut locale_prefixes: Vec<Option<String>> = Vec::new();
    if let Some(locale) = locale {
        let language = locale.split('_').next().unwrap_or(locale);
        locale_prefixes.push(Some(locale.to_owned()));
        if language != locale {
            locale_prefixes.push(Some(language.to_owned()));
        }
    }
    locale_prefixes.push(None);

    let mut merged = BTreeMap::<(String, String), ManualDbEntry>::new();
    let mut loaded_any = false;
    for prefix in locale_prefixes {
        let base = match &prefix {
            Some(loc) => root.join(loc),
            None => root.to_path_buf(),
        };
        let db_path = base.join("mandoc.db");
        if !db_path.is_file() {
            continue;
        }
        let Ok(bytes) = read_bounded_file(&db_path, MAX_MANDOC_DB_BYTES) else {
            continue;
        };
        let Some(entries) = parse_mandoc_db_bytes(root, &base, &bytes) else {
            continue;
        };
        loaded_any = true;
        for entry in entries {
            merged
                .entry((entry.name.clone(), entry.section.clone()))
                .or_insert(entry);
        }
    }
    loaded_any.then(|| merged.into_values().collect())
}

/// Parse all source-form manual entries from in-memory `mandoc.db(5)` bytes.
pub(super) fn parse_mandoc_db_bytes(
    root: &Path,
    base_dir: &Path,
    data: &[u8],
) -> Option<Vec<ManualDbEntry>> {
    if data.len() < 24 {
        return None;
    }
    if read_u32_be(data, 0)? != MANDOC_DB_MAGIC || read_u32_be(data, 4)? != MANDOC_DB_VERSION {
        return None;
    }
    let _macros_ptr = read_ptr(data, 8)?;
    let final_magic_ptr = read_ptr(data, 12)?;
    if read_u32_be(data, final_magic_ptr)? != MANDOC_DB_MAGIC {
        return None;
    }

    let page_count = usize::try_from(read_u32_be(data, 16)?).ok()?;
    if page_count > MAX_MANDOC_DB_PAGES {
        return None;
    }
    let pages_start = 20usize;
    let pages_end = pages_start.checked_add(page_count.checked_mul(20)?)?;
    if pages_end > data.len() {
        return None;
    }

    let mut entries = Vec::new();
    for page_index in 0..page_count {
        let record = pages_start + page_index * 20;
        parse_mandoc_db_page(root, base_dir, data, record, &mut entries)?;
    }
    Some(entries)
}

fn parse_mandoc_db_page(
    root: &Path,
    base_dir: &Path,
    data: &[u8],
    record: usize,
    entries: &mut Vec<ManualDbEntry>,
) -> Option<()> {
    let names_ptr = read_ptr(data, record)?;
    let sections_ptr = read_ptr(data, record + 4)?;
    let _arch_ptr = read_u32_be(data, record + 8)?;
    let desc_ptr = read_ptr(data, record + 12)?;
    let files_ptr = read_ptr(data, record + 16)?;

    let Some(files) = read_string_list(data, files_ptr) else {
        return Some(());
    };
    let Some(first_file) = files.first() else {
        return Some(());
    };
    // First filename is preceded by a 1-byte form tag (FORM_SRC = 0x01, FORM_CAT = 0x02).
    if first_file.first().copied() != Some(FORM_SRC) {
        return Some(());
    }
    let Ok(rel_file) = std::str::from_utf8(&first_file[1..]) else {
        return Some(());
    };
    let Some(source_path) = resolve_safe_relative(base_dir, rel_file) else {
        return Some(());
    };

    let Some(raw_names) = read_string_list(data, names_ptr) else {
        return Some(());
    };
    let Some(raw_sections) = read_string_list(data, sections_ptr) else {
        return Some(());
    };
    let description = read_c_string(data, desc_ptr)
        .and_then(|bytes| std::str::from_utf8(bytes).ok())
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(ToOwned::to_owned);

    let sections: Vec<&str> = raw_sections
        .iter()
        .filter_map(|bytes| std::str::from_utf8(bytes).ok())
        .map(str::trim)
        .filter(|section| !section.is_empty())
        .collect();
    if sections.is_empty() {
        return Some(());
    }

    for raw_name in raw_names {
        // Each name is preceded by a 1-byte source bitmask.
        if raw_name.len() < 2 {
            continue;
        }
        let Ok(name) = std::str::from_utf8(&raw_name[1..]) else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }
        for &section in &sections {
            entries.push(ManualDbEntry {
                name: name.to_owned(),
                section: section.to_owned(),
                path: source_path.clone(),
                manual_root: root.to_path_buf(),
                description: description.clone(),
            });
        }
    }
    Some(())
}

fn resolve_safe_relative(base_dir: &Path, relative: &str) -> Option<PathBuf> {
    if relative.is_empty() {
        return None;
    }
    let rel_path = Path::new(relative);
    if rel_path.is_absolute() {
        return None;
    }
    for component in rel_path.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    // Reject unsupported compression suffixes (keep uncompressed, .gz, .zst).
    if rel_path
        .extension()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|ext| matches!(ext.to_ascii_lowercase().as_str(), "xz" | "bz2" | "lz4"))
    {
        return None;
    }
    Some(base_dir.join(rel_path))
}

fn read_u32_be(data: &[u8], offset: usize) -> Option<u32> {
    let slice: [u8; 4] = data.get(offset..offset.checked_add(4)?)?.try_into().ok()?;
    Some(u32::from_be_bytes(slice))
}

fn read_ptr(data: &[u8], offset: usize) -> Option<usize> {
    let raw = read_u32_be(data, offset)?;
    let ptr = usize::try_from(raw).ok()?;
    (ptr < data.len()).then_some(ptr)
}

fn read_c_string(data: &[u8], start: usize) -> Option<&[u8]> {
    let tail = data.get(start..)?;
    let end = tail.iter().position(|&byte| byte == 0)?;
    Some(&tail[..end])
}

fn read_string_list(data: &[u8], mut cursor: usize) -> Option<Vec<&[u8]>> {
    let mut items = Vec::new();
    while cursor < data.len() {
        if data[cursor] == 0 {
            return Some(items);
        }
        let item = read_c_string(data, cursor)?;
        if items.len() >= MAX_ENTRIES_PER_PAGE {
            return None;
        }
        items.push(item);
        cursor = cursor.checked_add(item.len())?.checked_add(1)?;
    }
    None
}

fn read_bounded_file(path: &Path, limit: u64) -> io::Result<Vec<u8>> {
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "database path is not a regular file",
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "database exceeds size limit",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestPage<'a> {
        names: &'a [&'a str],
        sections: &'a [&'a str],
        description: &'a str,
        form: u8,
        filename: &'a str,
    }

    #[allow(clippy::cast_possible_truncation)]
    fn build_mandoc_db(pages: &[TestPage<'_>]) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&MANDOC_DB_MAGIC.to_be_bytes());
        out.extend_from_slice(&MANDOC_DB_VERSION.to_be_bytes());
        out.extend_from_slice(&0u32.to_be_bytes()); // macros_ptr placeholder
        out.extend_from_slice(&0u32.to_be_bytes()); // final_magic_ptr placeholder
        out.extend_from_slice(&(pages.len() as u32).to_be_bytes());

        let table_start = out.len();
        out.resize(table_start + pages.len() * 20, 0);

        for (index, page) in pages.iter().enumerate() {
            let names_ptr = out.len() as u32;
            for name in page.names {
                out.push(0x1e);
                out.extend_from_slice(name.as_bytes());
                out.push(0);
            }
            out.push(0);

            let sections_ptr = out.len() as u32;
            for sec in page.sections {
                out.extend_from_slice(sec.as_bytes());
                out.push(0);
            }
            out.push(0);

            let desc_ptr = out.len() as u32;
            out.extend_from_slice(page.description.as_bytes());
            out.push(0);

            let files_ptr = out.len() as u32;
            out.push(page.form);
            out.extend_from_slice(page.filename.as_bytes());
            out.push(0);
            out.push(0);

            let row = table_start + index * 20;
            out[row..row + 4].copy_from_slice(&names_ptr.to_be_bytes());
            out[row + 4..row + 8].copy_from_slice(&sections_ptr.to_be_bytes());
            out[row + 8..row + 12].copy_from_slice(&0u32.to_be_bytes());
            out[row + 12..row + 16].copy_from_slice(&desc_ptr.to_be_bytes());
            out[row + 16..row + 20].copy_from_slice(&files_ptr.to_be_bytes());
        }

        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
        let macros_ptr = out.len() as u32;
        out.extend_from_slice(&0u32.to_be_bytes()); // 0 macros
        let final_magic_ptr = out.len() as u32;
        out.extend_from_slice(&MANDOC_DB_MAGIC.to_be_bytes());

        out[8..12].copy_from_slice(&macros_ptr.to_be_bytes());
        out[12..16].copy_from_slice(&final_magic_ptr.to_be_bytes());
        out
    }

    #[test]
    fn parses_mandoc_db_src_pages_and_skips_cat_pages_and_traversal() {
        let db = build_mandoc_db(&[
            TestPage {
                names: &["printf", "fprintf"],
                sections: &["3"],
                description: "formatted output conversion",
                form: FORM_SRC,
                filename: "man3/printf.3.gz",
            },
            TestPage {
                names: &["catonly"],
                sections: &["1"],
                description: "preformatted",
                form: 0x02,
                filename: "cat1/catonly.0",
            },
            TestPage {
                names: &["escape"],
                sections: &["1"],
                description: "traversal",
                form: FORM_SRC,
                filename: "../etc/passwd",
            },
        ]);

        let root = Path::new("/usr/share/man");
        let entries = parse_mandoc_db_bytes(root, root, &db).expect("valid mandoc.db");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "printf");
        assert_eq!(entries[0].section, "3");
        assert_eq!(entries[0].path, root.join("man3/printf.3.gz"));
        assert_eq!(
            entries[0].description.as_deref(),
            Some("formatted output conversion")
        );
        assert_eq!(entries[1].name, "fprintf");
        assert_eq!(entries[1].path, root.join("man3/printf.3.gz"));
    }

    #[test]
    fn rejects_invalid_magic_or_version_in_mandoc_db() {
        assert!(parse_mandoc_db_bytes(Path::new("/man"), Path::new("/man"), &[]).is_none());
        let mut db = build_mandoc_db(&[]);
        db[7] = 2; // version 2
        assert!(parse_mandoc_db_bytes(Path::new("/man"), Path::new("/man"), &db).is_none());
        let mut db = build_mandoc_db(&[]);
        let last = db.len() - 1;
        db[last] ^= 0xff; // corrupt trailing magic
        assert!(parse_mandoc_db_bytes(Path::new("/man"), Path::new("/man"), &db).is_none());
    }
}
