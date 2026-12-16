//! Pure-Rust, read-only host manual database readers (`host-manual-db`).
//!
//! Reads existing host-generated manual indices without spawning external
//! programs or linking against GPL libraries:
//! - Linux `man-db` (`MANDB_MAP` + GDBM `index.db`)
//! - BSD / mandoc (`mandoc.db(5)`)
//! - macOS / classic BSD plain-text `whatis`

mod gdbm;
mod man_db;
mod mandoc_db;
mod whatis;

use std::path::{Path, PathBuf};

use crate::manual_paths::{ManDbConfig, load_active_man_db_config, man_db_cache_dir_for_root};

/// One manual entry decoded from a host manual database.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ManualDbEntry {
    pub(crate) name: String,
    pub(crate) section: String,
    pub(crate) path: PathBuf,
    pub(crate) manual_root: PathBuf,
    pub(crate) description: Option<String>,
}

/// Active host database lookup context shared across all roots of one index.
pub(crate) struct HostDbContext {
    man_db_config: Option<ManDbConfig>,
}

impl HostDbContext {
    pub(crate) fn from_system() -> Self {
        Self {
            man_db_config: load_active_man_db_config(),
        }
    }

    /// Load the first host database with usable entries. A database that lists
    /// no installed pages must not prevent fallback for this tree.
    pub(crate) fn load_root(
        &self,
        root: &Path,
        locale: Option<&str>,
    ) -> Option<Vec<ManualDbEntry>> {
        let cache_dir = self
            .man_db_config
            .as_ref()
            .and_then(|config| man_db_cache_dir_for_root(root, config));
        man_db::load_man_db_root(root, cache_dir.as_deref(), locale)
            .filter(|entries| !entries.is_empty())
            .or_else(|| {
                mandoc_db::load_mandoc_db_root(root, locale).filter(|entries| !entries.is_empty())
            })
            .or_else(|| {
                whatis::load_whatis_root(root, locale).filter(|entries| !entries.is_empty())
            })
    }
}

pub(super) fn is_safe_component(value: &str) -> bool {
    !value.is_empty() && value != "." && value != ".." && !value.contains(['/', '\\', '\0'])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ManualIndex;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    #[test]
    fn manual_index_loads_whatis_database_and_exposes_descriptions_without_scan() {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!("mant-db-idx-{}-{id}", std::process::id()));
        fs::create_dir_all(root.join("man1")).unwrap();
        fs::write(root.join("man1/tar.1"), ".TH TAR 1\n").unwrap();
        fs::write(root.join("whatis"), "tar(1) - manipulate tape archives\n").unwrap();

        let index = ManualIndex::from_roots(vec![root.clone()]);
        assert_eq!(index.database_roots(), std::slice::from_ref(&root));
        assert_eq!(index.pages().len(), 1);
        assert_eq!(
            index.description("tar", "1"),
            Some("manipulate tape archives")
        );

        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(feature = "manual-scan")]
    #[test]
    fn manual_index_scans_when_no_database_entries_are_usable() {
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("mant-db-fallback-{}-{id}", std::process::id()));
        fs::create_dir_all(root.join("man1")).unwrap();
        fs::write(root.join("man1/available.1"), "").unwrap();
        let missing = ManualIndex::from_roots(vec![root.clone()]);
        fs::write(root.join("mandoc.db"), b"invalid database").unwrap();
        fs::write(root.join("whatis"), "not a whatis record\n").unwrap();
        let malformed = ManualIndex::from_roots(vec![root.clone()]);
        fs::write(root.join("whatis"), "removed(1) - an uninstalled page\n").unwrap();
        let stale = ManualIndex::from_roots(vec![root.clone()]);
        fs::remove_dir_all(root).unwrap();

        for (case, index) in [
            ("missing", missing),
            ("malformed", malformed),
            ("stale", stale),
        ] {
            assert!(index.database_roots().is_empty(), "{case}");
            assert_eq!(index.pages().len(), 1, "{case}");
            assert_eq!(index.pages()[0].name, "available", "{case}");
        }
    }

    #[test]
    fn manual_index_reads_live_host_man_db_if_present() {
        let usr_share_man = Path::new("/usr/share/man");
        let cache_db = Path::new("/var/cache/man/index.db");
        if !usr_share_man.is_dir() || !cache_db.is_file() {
            return;
        }
        let entries =
            man_db::load_man_db_root(usr_share_man, Some(Path::new("/var/cache/man")), None)
                .expect("host /var/cache/man/index.db must parse cleanly");
        assert!(!entries.is_empty(), "host man-db should yield entries");
        assert!(
            entries.iter().any(|entry| entry.description.is_some()),
            "host man-db should provide whatis descriptions"
        );
    }
}
