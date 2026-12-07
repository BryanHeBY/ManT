//! Bounded O(1) direct single-page path probing without recursive directory scans.
//!
//! Used when `manual-scan` is disabled (for example in slim Unix builds where
//! system trees are indexed through host manual databases while un-indexed roots
//! such as `~/.local/share/man`, Homebrew prefixes, or `MANT_MANPATH` still need
//! single-page resolution).

use std::{
    fs,
    path::{Path, PathBuf},
};

#[cfg(any(not(feature = "manual-scan"), test))]
use super::{ManualLookupMode, ManualPage};

const PROBE_COMPRESSION_SUFFIXES: [&str; 3] = ["", ".gz", ".zst"];

/// Probe a single manual page directly across `roots` in section, root, and
/// locale precedence order using bounded `stat` calls.
#[cfg(any(not(feature = "manual-scan"), test))]
pub(super) fn probe_manual_page(
    roots: &[PathBuf],
    locale: Option<&str>,
    section_order: &[String],
    name: &str,
    section: Option<&str>,
    mode: ManualLookupMode,
) -> Option<ManualPage> {
    if !is_safe_manual_name(name) {
        return None;
    }
    let sections = candidate_sections(section, mode, section_order);
    let locales = locale_prefixes(locale);
    for candidate_section in sections {
        for root in roots {
            if let Some(path) = probe_in_root(root, &locales, name, &candidate_section) {
                return Some(ManualPage {
                    name: name.to_owned(),
                    section: candidate_section,
                    path,
                    manual_root: root.clone(),
                });
            }
        }
    }
    None
}

/// Probe which sections in `section_order` contain a file for `name`.
#[cfg(any(not(feature = "manual-scan"), test))]
pub(super) fn probe_available_sections(
    roots: &[PathBuf],
    locale: Option<&str>,
    section_order: &[String],
    name: &str,
) -> Vec<String> {
    if !is_safe_manual_name(name) {
        return Vec::new();
    }
    let locales = locale_prefixes(locale);
    let mut found = Vec::new();
    for section in section_order {
        if roots
            .iter()
            .any(|root| probe_in_root(root, &locales, name, section).is_some())
        {
            found.push(section.clone());
        }
    }
    found
}

fn is_safe_manual_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

#[cfg(any(not(feature = "manual-scan"), test))]
fn candidate_sections(
    requested: Option<&str>,
    mode: ManualLookupMode,
    section_order: &[String],
) -> Vec<String> {
    let Some(requested) = requested else {
        return section_order.to_vec();
    };
    let mut sections = vec![requested.to_owned()];
    if mode == ManualLookupMode::Compatible
        && requested.len() == 1
        && requested.as_bytes()[0].is_ascii_digit()
    {
        for candidate in section_order {
            if candidate != requested
                && candidate.strip_prefix(requested).is_some_and(|suffix| {
                    !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_alphabetic())
                })
            {
                sections.push(candidate.clone());
            }
        }
    }
    sections
}

fn locale_prefixes(locale: Option<&str>) -> Vec<Option<&str>> {
    let Some(locale) = locale else {
        return vec![None];
    };
    let language = locale.split('_').next().unwrap_or(locale);
    if language == locale {
        vec![Some(locale), None]
    } else {
        vec![Some(locale), Some(language), None]
    }
}

#[cfg(feature = "host-manual-db")]
pub(crate) fn probe_in_root_default(
    root: &Path,
    locale: Option<&str>,
    name: &str,
    section: &str,
) -> Option<PathBuf> {
    if !is_safe_manual_name(name) {
        return None;
    }
    let locales = locale_prefixes(locale);
    probe_in_root(root, &locales, name, section)
}

fn probe_in_root(
    root: &Path,
    locales: &[Option<&str>],
    name: &str,
    section: &str,
) -> Option<PathBuf> {
    let mut section_dirs = Vec::with_capacity(2);
    if section.len() > 1 && section.as_bytes()[0].is_ascii_digit() {
        section_dirs.push(format!("man{}", &section[..1]));
    }
    section_dirs.push(format!("man{section}"));

    for locale_prefix in locales {
        let base = match locale_prefix {
            Some(prefix) => root.join(prefix),
            None => root.to_path_buf(),
        };
        for section_dir in &section_dirs {
            let directory = base.join(section_dir);
            for suffix in PROBE_COMPRESSION_SUFFIXES {
                let candidate = directory.join(format!("{name}.{section}{suffix}"));
                if fs::metadata(&candidate).is_ok_and(|metadata| metadata.is_file()) {
                    return Some(candidate);
                }
            }
        }
        if locale_prefix.is_none() && valid_flat_section(section) {
            for suffix in PROBE_COMPRESSION_SUFFIXES {
                let candidate = root.join(format!("{name}.{section}{suffix}"));
                if fs::metadata(&candidate).is_ok_and(|metadata| metadata.is_file()) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn valid_flat_section(section: &str) -> bool {
    let mut characters = section.chars();
    match characters.next() {
        Some('1'..='9') => characters.all(char::is_alphabetic),
        Some('l' | 'n') => characters.next().is_none(),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::ordering::default_manual_section_order;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    struct TempRoot(PathBuf);

    impl TempRoot {
        fn new(label: &str) -> Self {
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("mant-probe-{label}-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).expect("create temp probe root");
            Self(path)
        }

        fn write(&self, relative: &str) -> PathBuf {
            let path = self.0.join(relative);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent).expect("create parent dirs");
            }
            fs::write(&path, ".TH PROBE 1\n.SH NAME\nprobe \\- test\n").expect("write manual");
            path
        }
    }

    impl Drop for TempRoot {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn probes_section_root_locale_and_compression_precedence_in_o1() {
        let primary = TempRoot::new("primary");
        let secondary = TempRoot::new("secondary");
        let zh_cn = primary.write("zh_CN/man1/tool.1.gz");
        let _zh = primary.write("zh/man1/tool.1");
        let default_1 = primary.write("man1/tool.1");
        let _sec_1 = secondary.write("man1/tool.1");
        let posix_3p = secondary.write("man3/tool.3p.zst");
        let flat_n = secondary.write("flat.n");
        let roots = vec![primary.0.clone(), secondary.0.clone()];
        let order = default_manual_section_order();

        let page = probe_manual_page(
            &roots,
            Some("zh_CN"),
            &order,
            "tool",
            None,
            ManualLookupMode::Compatible,
        )
        .expect("localized primary page");
        assert_eq!(page.path, zh_cn);
        assert_eq!(page.section, "1");
        assert_eq!(page.manual_root, primary.0);

        let page = probe_manual_page(
            &roots,
            None,
            &order,
            "tool",
            None,
            ManualLookupMode::Compatible,
        )
        .expect("default locale primary page");
        assert_eq!(page.path, default_1);

        let page = probe_manual_page(
            &roots,
            None,
            &order,
            "tool",
            Some("3"),
            ManualLookupMode::Compatible,
        )
        .expect("compatible major section falls back to 3p");
        assert_eq!(page.path, posix_3p);
        assert_eq!(page.section, "3p");
        assert_eq!(page.manual_root, secondary.0);

        assert!(
            probe_manual_page(
                &roots,
                None,
                &order,
                "tool",
                Some("3"),
                ManualLookupMode::Exact
            )
            .is_none()
        );

        let flat = probe_manual_page(
            &roots,
            None,
            &order,
            "flat",
            None,
            ManualLookupMode::Compatible,
        )
        .expect("flat root page");
        assert_eq!(flat.path, flat_n);
        assert_eq!(flat.section, "n");

        assert_eq!(
            probe_available_sections(&roots, None, &order, "tool"),
            vec!["1".to_owned(), "3p".to_owned()]
        );
    }

    #[test]
    fn rejects_path_traversal_and_separators() {
        let root = TempRoot::new("unsafe");
        root.write("man1/tool.1");
        let roots = vec![root.0.clone()];
        let order = default_manual_section_order();
        for bad in ["", ".", "..", "../tool", "a/b", r"a\b", "tool\0x"] {
            assert!(
                probe_manual_page(
                    &roots,
                    None,
                    &order,
                    bad,
                    None,
                    ManualLookupMode::Compatible
                )
                .is_none(),
                "must reject {bad:?}"
            );
            assert_eq!(
                probe_available_sections(&roots, None, &order, bad),
                Vec::<String>::new()
            );
        }
    }
}
