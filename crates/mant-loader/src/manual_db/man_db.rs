//! Read-only Linux `man-db` (`index.db`) record parser over pure-Rust GDBM.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use super::{ManualDbEntry, gdbm, is_safe_component};

/// Load a `man-db` GDBM database for `root`, checking localized databases in
/// precedence order when `locale` is set.
pub(super) fn load_man_db_root(
    root: &Path,
    cache_dir: Option<&Path>,
    locale: Option<&str>,
) -> Option<Vec<ManualDbEntry>> {
    let candidates = database_candidates(root, cache_dir, locale);
    let mut merged = BTreeMap::<(String, String), ManualDbEntry>::new();
    let mut loaded_any = false;

    for (locale_subdir, db_path) in candidates {
        let Some(raw_entries) = gdbm::read_gdbm_file(&db_path) else {
            continue;
        };
        let Some(parsed) = parse_man_db_entries(root, locale_subdir.as_deref(), &raw_entries)
        else {
            continue;
        };
        loaded_any = true;
        for entry in parsed {
            merged
                .entry((entry.name.clone(), entry.section.clone()))
                .or_insert(entry);
        }
    }

    loaded_any.then(|| merged.into_values().collect())
}

fn database_candidates(
    root: &Path,
    cache_dir: Option<&Path>,
    locale: Option<&str>,
) -> Vec<(Option<String>, PathBuf)> {
    let mut bases = Vec::new();
    if let Some(cache) = cache_dir {
        bases.push(cache.to_path_buf());
    }
    if cache_dir.is_none_or(|cache| cache != root) {
        bases.push(root.to_path_buf());
    }

    let mut locale_prefixes: Vec<Option<String>> = Vec::new();
    if let Some(locale) = locale {
        let language = locale.split('_').next().unwrap_or(locale);
        locale_prefixes.push(Some(locale.to_owned()));
        if language != locale {
            locale_prefixes.push(Some(language.to_owned()));
        }
    }
    locale_prefixes.push(None);

    let mut out = Vec::new();
    for locale_prefix in locale_prefixes {
        for base in &bases {
            let db_path = match &locale_prefix {
                Some(loc) => base.join(loc).join("index.db"),
                None => base.join("index.db"),
            };
            if db_path.is_file() {
                out.push((locale_prefix.clone(), db_path));
                break;
            }
        }
    }
    out
}

pub(super) fn parse_man_db_entries(
    root: &Path,
    locale_subdir: Option<&str>,
    raw_entries: &[(Vec<u8>, Vec<u8>)],
) -> Option<Vec<ManualDbEntry>> {
    let mut version_ok = false;
    for (key, value) in raw_entries {
        if strip_nul(key) == b"$version$" {
            let version = std::str::from_utf8(strip_nul(value)).ok()?;
            version_ok = version.starts_with("2.5.") || version.starts_with("2.4.");
            break;
        }
    }
    if !version_ok {
        return None;
    }

    let base_dir = match locale_subdir {
        Some(loc) if is_safe_component(loc) => root.join(loc),
        Some(_) => return None,
        None => root.to_path_buf(),
    };

    let mut entries = Vec::new();
    for (raw_key, raw_value) in raw_entries {
        let key_bytes = strip_nul(raw_key);
        let value_bytes = strip_nul(raw_value);
        if key_bytes.is_empty() || key_bytes.starts_with(b"$") || value_bytes.starts_with(b"\t") {
            continue;
        }
        let Ok(key_str) = std::str::from_utf8(key_bytes) else {
            continue;
        };
        let Ok(value_str) = std::str::from_utf8(value_bytes) else {
            continue;
        };
        let Some(entry) = parse_man_db_record(root, &base_dir, key_str, value_str) else {
            continue;
        };
        entries.push(entry);
    }
    Some(entries)
}

fn parse_man_db_record(
    root: &Path,
    base_dir: &Path,
    key: &str,
    value: &str,
) -> Option<ManualDbEntry> {
    let fields: Vec<&str> = value.splitn(10, '\t').collect();
    if fields.len() < 10 {
        return None;
    }
    let id = fields[5];
    // Accept only source manual records:
    //   A = ULT_MAN (primary roff source)
    //   B = SO_MAN  (.so redirect roff source)
    //   C = WHATIS_MAN (whatis alias pointing to a roff source)
    // Skip preformatted cat pages (D/E/F/G).
    if !matches!(id, "A" | "B" | "C") {
        return None;
    }

    let key_name = key.split('\t').next().unwrap_or(key).trim();
    let real_name = if fields[0] == "-" {
        key_name
    } else {
        fields[0].trim()
    };
    let ext = fields[1].trim();
    let sec = fields[2].trim();
    let pointer = fields[6].trim();
    let comp = fields[8].trim();
    let whatis = fields[9].trim();

    if !is_safe_component(real_name)
        || !is_safe_component(ext)
        || !is_safe_component(sec)
        || (pointer != "-" && !is_safe_component(pointer))
    {
        return None;
    }

    let suffix = match comp {
        "-" | "" => "",
        "gz" => ".gz",
        "zst" => ".zst",
        _ => return None,
    };

    let stem = if id == "C" && pointer != "-" {
        pointer
    } else {
        real_name
    };
    let path = base_dir
        .join(format!("man{sec}"))
        .join(format!("{stem}.{ext}{suffix}"));

    Some(ManualDbEntry {
        name: real_name.to_owned(),
        section: ext.to_owned(),
        path,
        manual_root: root.to_path_buf(),
        description: (!whatis.is_empty()).then(|| whatis.to_owned()),
    })
}

fn strip_nul(bytes: &[u8]) -> &[u8] {
    bytes.strip_suffix(b"\0").unwrap_or(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manual_db::gdbm::test_writer;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn parses_ult_so_whatis_records_and_skips_cat_and_multikey_pointers() {
        let root = Path::new("/usr/share/man");
        let raw = vec![
            (b"$version$\0".to_vec(), b"2.5.0\0".to_vec()),
            (
                b"printf\0".to_vec(),
                b"-\t1\t1\t100\t0\tA\t-\t-\tgz\tformat and print data\0".to_vec(),
            ),
            (
                b"caca_key_end\0".to_vec(),
                b"CACA_KEY_END\t3caca\t3\t100\t0\tB\t-\t-\tgz\tlibcaca defs\0".to_vec(),
            ),
            (
                b"Config\t7\0".to_vec(),
                b"-\t7\t7\t100\t0\tC\tnpm-config\t-\tgz\tnpm settings\0".to_vec(),
            ),
            (b"git\0".to_vec(), b"\tGit\t3pm\tgit\t1\0".to_vec()),
            (
                b"stray\0".to_vec(),
                b"-\t1\t1\t100\t0\tG\t-\t-\t-\tcat page\0".to_vec(),
            ),
            (
                b"xzonly\0".to_vec(),
                b"-\t1\t1\t100\t0\tA\t-\t-\txz\tunsupported\0".to_vec(),
            ),
        ];

        let parsed = parse_man_db_entries(root, None, &raw).expect("valid man-db");
        assert_eq!(parsed.len(), 3);
        assert_eq!(parsed[0].name, "printf");
        assert_eq!(parsed[0].section, "1");
        assert_eq!(parsed[0].path, root.join("man1/printf.1.gz"));
        assert_eq!(
            parsed[0].description.as_deref(),
            Some("format and print data")
        );

        assert_eq!(parsed[1].name, "CACA_KEY_END");
        assert_eq!(parsed[1].section, "3caca");
        assert_eq!(parsed[1].path, root.join("man3/CACA_KEY_END.3caca.gz"));

        assert_eq!(parsed[2].name, "Config");
        assert_eq!(parsed[2].section, "7");
        assert_eq!(parsed[2].path, root.join("man7/npm-config.7.gz"));
    }

    #[test]
    fn rejects_missing_or_incompatible_man_db_version() {
        let root = Path::new("/usr/share/man");
        assert!(parse_man_db_entries(root, None, &[]).is_none());
        let bad = vec![(b"$version$\0".to_vec(), b"9.0.0\0".to_vec())];
        assert!(parse_man_db_entries(root, None, &bad).is_none());
    }

    #[test]
    fn loads_localized_man_db_ahead_of_default_cache() {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("mant-mandb-{}-{id}", std::process::id()));
        let man_root = dir.join("man");
        let cache = dir.join("cache");
        fs::create_dir_all(cache.join("zh_CN")).unwrap();

        let default_db = test_writer::build_gdbm64(&[
            (b"$version$\0", b"2.5.0\0"),
            (b"tool\0", b"-\t1\t1\t0\t0\tA\t-\t-\t-\tenglish desc\0"),
            (b"only_en\0", b"-\t1\t1\t0\t0\tA\t-\t-\t-\tonly english\0"),
        ]);
        let zh_db = test_writer::build_gdbm64(&[
            (b"$version$\0", b"2.5.0\0"),
            (b"tool\0", b"-\t1\t1\t0\t0\tA\t-\t-\tgz\tchinese desc\0"),
        ]);
        fs::write(cache.join("index.db"), default_db).unwrap();
        fs::write(cache.join("zh_CN/index.db"), zh_db).unwrap();

        let entries = load_man_db_root(&man_root, Some(&cache), Some("zh_CN")).expect("loaded");
        let tool = entries.iter().find(|e| e.name == "tool").expect("tool");
        assert_eq!(tool.path, man_root.join("zh_CN/man1/tool.1.gz"));
        assert_eq!(tool.description.as_deref(), Some("chinese desc"));
        assert!(entries.iter().any(|e| e.name == "only_en"));

        fs::remove_dir_all(dir).unwrap();
    }
}
