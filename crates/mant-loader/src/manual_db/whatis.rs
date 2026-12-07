//! Pure-Rust, read-only plain-text `whatis` database parser (macOS / BSD).
//!
//! Reads `<root>/whatis` lines of the form:
//!   `name(sec), alias(sec) - one-line description`
//!   `name, alias(sec) - one-line description`
//! and resolves each entry's physical source file in `root` using O(1) probing.

use std::{
    fs::File,
    io::{self, Read},
    path::{Path, PathBuf},
};

use super::{ManualDbEntry, is_safe_component};
use crate::source::probe::probe_in_root_default;

const MAX_WHATIS_BYTES: u64 = 32 * 1024 * 1024;
const MAX_WHATIS_LINES: usize = 200_000;

/// Load plain-text `<root>/whatis` if present and valid.
pub(super) fn load_whatis_root(root: &Path, locale: Option<&str>) -> Option<Vec<ManualDbEntry>> {
    let whatis_path = root.join("whatis");
    if !whatis_path.is_file() {
        return None;
    }
    let text = read_bounded_utf8(&whatis_path, MAX_WHATIS_BYTES).ok()?;
    Some(parse_whatis_text(root, locale, &text))
}

pub(super) fn parse_whatis_text(
    root: &Path,
    locale: Option<&str>,
    text: &str,
) -> Vec<ManualDbEntry> {
    let mut entries = Vec::new();
    for line in text.lines().take(MAX_WHATIS_LINES) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((lhs, rhs)) = split_whatis_line(trimmed) else {
            continue;
        };
        let description = (!rhs.is_empty()).then(|| rhs.to_owned());
        let heads = parse_whatis_heads(lhs);
        if heads.is_empty() {
            continue;
        }
        // Resolve the primary file path for aliases on the same line that do
        // not have their own dedicated file on disk.
        let mut fallback_path: Option<PathBuf> = None;
        for (name, section) in &heads {
            if let Some(found) = probe_in_root_default(root, locale, name, section) {
                fallback_path = Some(found);
                break;
            }
        }
        for (name, section) in heads {
            let path = probe_in_root_default(root, locale, &name, &section)
                .or_else(|| fallback_path.clone());
            let Some(path) = path else {
                continue;
            };
            entries.push(ManualDbEntry {
                name,
                section,
                path,
                manual_root: root.to_path_buf(),
                description: description.clone(),
            });
        }
    }
    entries
}

fn split_whatis_line(line: &str) -> Option<(&str, &str)> {
    // Classic macOS/BSD whatis separates heads from description with ` - `
    // (or `\t-\t` / `  - `).
    if let Some((lhs, rhs)) = line.split_once(" - ") {
        return Some((lhs.trim(), rhs.trim()));
    }
    if let Some((lhs, rhs)) = line.split_once("\t- ") {
        return Some((lhs.trim(), rhs.trim()));
    }
    None
}

/// Parse `a(1), b(1)` and `a, b(3)` into `(name, section)` pairs.
fn parse_whatis_heads(lhs: &str) -> Vec<(String, String)> {
    let mut result = Vec::new();
    let mut pending_names: Vec<&str> = Vec::new();

    for raw_part in lhs.split(',') {
        let part = raw_part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((name_part, sec_rest)) = part.rsplit_once('(')
            && let Some(section) = sec_rest.strip_suffix(')')
        {
            let name = name_part.trim();
            let section = section.trim();
            if is_safe_component(section) {
                for pending in pending_names.drain(..) {
                    if is_safe_component(pending) {
                        result.push((pending.to_owned(), section.to_owned()));
                    }
                }
                if is_safe_component(name) {
                    result.push((name.to_owned(), section.to_owned()));
                }
            } else {
                pending_names.clear();
            }
        } else {
            pending_names.push(part);
        }
    }
    result
}

fn read_bounded_utf8(path: &Path, limit: u64) -> io::Result<String> {
    let file = File::open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "whatis path is not a regular file",
        ));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1).read_to_end(&mut bytes)?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "whatis exceeds size limit",
        ));
    }
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn parses_macos_whatis_lines_and_resolves_primary_and_alias_entries() {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("mant-whatis-{}-{id}", std::process::id()));
        fs::create_dir_all(root.join("man1")).unwrap();
        fs::create_dir_all(root.join("man3")).unwrap();
        fs::write(root.join("man1/ls.1"), ".TH LS 1\n").unwrap();
        fs::write(root.join("man3/printf.3.gz"), b"gz").unwrap();

        let whatis = "\
# comment line
ls(1) - list directory contents
printf, fprintf(3) - formatted output conversion
missing(8) - not installed on disk
../escape(1) - rejected traversal
";
        let entries = parse_whatis_text(&root, None, whatis);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].name, "ls");
        assert_eq!(entries[0].section, "1");
        assert_eq!(entries[0].path, root.join("man1/ls.1"));
        assert_eq!(
            entries[0].description.as_deref(),
            Some("list directory contents")
        );
        assert_eq!(entries[1].name, "printf");
        assert_eq!(entries[1].path, root.join("man3/printf.3.gz"));
        assert_eq!(entries[2].name, "fprintf");
        assert_eq!(entries[2].path, root.join("man3/printf.3.gz"));

        fs::remove_dir_all(root).unwrap();
    }
}
