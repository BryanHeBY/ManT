//! Discovers and resolves local manual sources without invoking a man program.

mod ordering;
#[cfg(any(not(feature = "manual-scan"), feature = "host-manual-db", test))]
pub(crate) mod probe;
mod scan;
#[cfg(test)]
mod tests;

use std::{collections::BTreeMap, env, fmt, path::PathBuf};

#[cfg(any(feature = "manual-scan", feature = "host-manual-db"))]
use ordering::compare_manual_sections;
use ordering::{
    default_manual_section_order, manual_name_key, manual_names_equal, parse_manual_section_order,
};
#[cfg(not(feature = "manual-scan"))]
use probe::{probe_available_sections, probe_manual_page};
use scan::current_locale;
pub(crate) use scan::deduplicate_paths;
#[cfg(test)]
use scan::normalize_locale;
#[cfg(feature = "manual-scan")]
use scan::scan_manual_root;

/// Whether a native category selects an exact page or an unresolved query.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ManualLookupMode {
    /// Require the supplied category, including a bare major category, exactly.
    #[default]
    Exact,
    /// Prefer an exact category, then allow alphabetic extensions of a bare
    /// single-digit major category. Suffixed and letter categories stay exact.
    Compatible,
}

/// One validated manual lookup independent from CLI token syntax.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManualRequest {
    /// Manual topic without its category suffix.
    pub name: String,
    /// Optional native category such as `1` or `3p`.
    pub manual_section: Option<String>,
    /// Whether the category denotes an exact page identity or a query.
    pub lookup_mode: ManualLookupMode,
}

impl ManualRequest {
    /// Construct an exact lookup request without performing I/O.
    #[must_use]
    pub fn new(name: impl Into<String>, manual_section: Option<String>) -> Self {
        Self {
            name: name.into(),
            manual_section,
            lookup_mode: ManualLookupMode::Exact,
        }
    }

    /// Construct an unresolved query or reference with major-category fallback.
    #[must_use]
    pub fn query(name: impl Into<String>, manual_section: Option<String>) -> Self {
        Self {
            name: name.into(),
            manual_section,
            lookup_mode: ManualLookupMode::Compatible,
        }
    }
}

/// One effective local manual page after path and locale precedence.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ManualPage {
    /// Indexed manual topic.
    pub name: String,
    /// Native manual category derived from the containing `man<section>` tree.
    pub section: String,
    /// Physical source path, possibly compressed.
    pub path: PathBuf,
    /// Approved hierarchy root used to resolve this page's `.so` redirects.
    ///
    /// The indexed leaf itself may be a file symlink whose target is outside
    /// this root. Redirect targets must still remain inside it.
    pub manual_root: PathBuf,
}

/// Immutable index shared by discovery, queries and exact manual lookup.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(feature = "manual-scan", derive(Default))]
pub struct ManualIndex {
    roots: Vec<PathBuf>,
    pages: Vec<ManualPage>,
    descriptions: BTreeMap<(String, String), String>,
    database_roots: Vec<PathBuf>,
    #[cfg(not(feature = "manual-scan"))]
    locale: Option<String>,
    #[cfg(not(feature = "manual-scan"))]
    section_order: Vec<String>,
}

#[cfg(not(feature = "manual-scan"))]
impl Default for ManualIndex {
    fn default() -> Self {
        Self {
            roots: Vec::new(),
            pages: Vec::new(),
            descriptions: BTreeMap::new(),
            database_roots: Vec::new(),
            locale: None,
            section_order: default_manual_section_order(),
        }
    }
}

impl ManualIndex {
    /// Scan explicit roots in precedence order.
    #[must_use]
    pub fn from_roots(roots: Vec<PathBuf>) -> Self {
        let locale = current_locale();
        let section_order = current_manual_section_order();
        Self::from_roots_with_locale_and_sections(roots, locale.as_deref(), &section_order)
    }

    #[cfg(test)]
    fn from_roots_with_locale(roots: Vec<PathBuf>, locale: Option<&str>) -> Self {
        Self::from_roots_with_locale_and_sections(roots, locale, &default_manual_section_order())
    }

    fn from_roots_with_locale_and_sections(
        roots: Vec<PathBuf>,
        locale: Option<&str>,
        section_order: &[String],
    ) -> Self {
        let roots = deduplicate_paths(roots);
        #[cfg(feature = "host-manual-db")]
        let mut descriptions = BTreeMap::<(String, String), String>::new();
        #[cfg(not(feature = "host-manual-db"))]
        let descriptions = BTreeMap::<(String, String), String>::new();
        #[cfg(feature = "host-manual-db")]
        let mut database_roots = Vec::new();
        #[cfg(not(feature = "host-manual-db"))]
        let database_roots = Vec::new();
        #[cfg(any(feature = "manual-scan", feature = "host-manual-db"))]
        let pages = {
            #[cfg(feature = "host-manual-db")]
            let db_context = crate::manual_db::HostDbContext::from_system();
            let mut effective = BTreeMap::<(String, String), ManualPage>::new();
            for root in &roots {
                #[cfg(feature = "host-manual-db")]
                if let Some(entries) = db_context.load_root(root, locale) {
                    database_roots.push(root.clone());
                    for entry in entries {
                        let key = (manual_name_key(&entry.name), entry.section.clone());
                        if let Some(description) = entry.description {
                            descriptions.entry(key.clone()).or_insert(description);
                        }
                        effective.entry(key).or_insert(ManualPage {
                            name: entry.name,
                            section: entry.section,
                            path: entry.path,
                            manual_root: entry.manual_root,
                        });
                    }
                    #[cfg(feature = "manual-scan")]
                    continue;
                }
                #[cfg(feature = "manual-scan")]
                for page in scan_manual_root(root, locale) {
                    effective
                        .entry((manual_name_key(&page.name), page.section.clone()))
                        .or_insert(page);
                }
            }
            let mut pages = effective.into_values().collect::<Vec<_>>();
            pages.sort_by(|left, right| {
                manual_name_key(&left.name)
                    .cmp(&manual_name_key(&right.name))
                    .then_with(|| {
                        compare_manual_sections(&left.section, &right.section, section_order)
                    })
            });
            pages
        };
        #[cfg(not(any(feature = "manual-scan", feature = "host-manual-db")))]
        let pages = Vec::new();
        Self {
            roots,
            pages,
            descriptions,
            database_roots,
            #[cfg(not(feature = "manual-scan"))]
            locale: locale.map(ToOwned::to_owned),
            #[cfg(not(feature = "manual-scan"))]
            section_order: section_order.to_vec(),
        }
    }

    /// Roots searched by this index, in precedence order.
    #[must_use]
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }

    /// Roots whose entries were loaded from a host manual database.
    #[must_use]
    pub fn database_roots(&self) -> &[PathBuf] {
        &self.database_roots
    }

    /// Effective pages sorted by name and section.
    #[must_use]
    pub fn pages(&self) -> &[ManualPage] {
        &self.pages
    }

    /// Optional one-line `whatis` description associated with `(name, section)`
    /// when loaded from a host manual database.
    #[must_use]
    pub fn description(&self, name: &str, section: &str) -> Option<&str> {
        self.descriptions
            .get(&(manual_name_key(name), section.to_owned()))
            .map(String::as_str)
    }

    /// Resolve one page using an optional exact manual category.
    #[must_use]
    pub fn find(&self, name: &str, section: Option<&str>) -> Option<&ManualPage> {
        let name = name.trim();
        let section = section.map(str::trim);
        self.pages.iter().find(|page| {
            manual_names_equal(&page.name, name)
                && section.is_none_or(|section| page.section == section)
        })
    }

    /// Resolve a query, preferring the exact category across all roots before
    /// trying same-major alphabetic extensions in this index's section order.
    /// No file is opened and no different major category can satisfy a request.
    #[must_use]
    pub fn find_query(&self, name: &str, section: Option<&str>) -> Option<&ManualPage> {
        if let Some(page) = self.find(name, section) {
            return Some(page);
        }
        let section = section?.trim();
        if section.len() != 1 || !section.as_bytes()[0].is_ascii_digit() {
            return None;
        }
        let name = name.trim();
        self.pages.iter().find(|page| {
            manual_names_equal(&page.name, name)
                && page.section.strip_prefix(section).is_some_and(|suffix| {
                    !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_alphabetic())
                })
        })
    }

    /// Exact manual categories available for one logical page name.
    #[must_use]
    pub fn available_manual_sections(&self, name: &str) -> Vec<String> {
        let name = name.trim();
        self.pages
            .iter()
            .filter(|page| manual_names_equal(&page.name, name))
            .map(|page| page.section.clone())
            .collect()
    }
}

fn current_manual_section_order() -> Vec<String> {
    env::var("MANSECT")
        .ok()
        .and_then(|value| parse_manual_section_order(&value))
        .unwrap_or_else(default_manual_section_order)
}

/// Expected source-discovery failures suitable for a user-facing CLI error.
#[derive(Debug, Clone, Eq, PartialEq)]
pub enum LocateError {
    /// The requested manual name was empty.
    EmptyName,
    /// An explicitly requested manual category was malformed.
    InvalidManualSection,
    /// No indexed page satisfied the request.
    NotFound {
        /// Requested manual topic.
        name: String,
        /// Requested native category, when supplied.
        requested_manual_section: Option<String>,
        /// Other indexed categories available for the same topic.
        available_manual_sections: Vec<String>,
    },
}

impl LocateError {
    /// Render this error as detail nested below an already identified topic.
    pub(crate) fn load_detail(&self) -> String {
        match self {
            Self::NotFound {
                requested_manual_section: Some(requested),
                available_manual_sections,
                ..
            } if !available_manual_sections.is_empty() => format!(
                "manual section '{requested}' is unavailable; available sections: {}",
                available_manual_sections.join(", ")
            ),
            Self::NotFound {
                requested_manual_section: Some(requested),
                ..
            } => format!("no source was found in manual section '{requested}'"),
            Self::NotFound { .. } => "no local manual source was found".to_owned(),
            Self::EmptyName | Self::InvalidManualSection => self.to_string(),
        }
    }
}

impl fmt::Display for LocateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => formatter.write_str("manual page name must not be empty"),
            Self::InvalidManualSection => formatter.write_str(
                "manual section must be a conventional number or the single letter 'l' or 'n'",
            ),
            Self::NotFound {
                name,
                requested_manual_section: Some(requested),
                available_manual_sections,
            } if !available_manual_sections.is_empty() => write!(
                formatter,
                "requested manual section '{requested}' is unavailable for '{name}'; available manual sections: {}",
                available_manual_sections.join(", ")
            ),
            Self::NotFound {
                name,
                requested_manual_section: Some(requested),
                ..
            } => write!(
                formatter,
                "no local manual source was found for '{name}' in manual section '{requested}'"
            ),
            Self::NotFound { name, .. } => {
                write!(formatter, "no local manual source was found for '{name}'")
            }
        }
    }
}

impl std::error::Error for LocateError {}

/// Locate a manual in an explicit immutable index.
///
/// # Errors
///
/// Returns [`LocateError`] for invalid requests and missing local sources.
pub fn locate_manual_source_in(
    request: &ManualRequest,
    index: &ManualIndex,
) -> Result<ManualPage, LocateError> {
    let name = request.name.trim();
    if name.is_empty() {
        return Err(LocateError::EmptyName);
    }
    let section = request.manual_section.as_deref().map(str::trim);
    if section.is_some_and(|section| !crate::is_manual_section(section)) {
        return Err(LocateError::InvalidManualSection);
    }
    let page = match request.lookup_mode {
        ManualLookupMode::Exact => index.find(name, section),
        ManualLookupMode::Compatible => index.find_query(name, section),
    }
    .cloned();
    #[cfg(not(feature = "manual-scan"))]
    let page = page.or_else(|| {
        probe_manual_page(
            &index.roots,
            index.locale.as_deref(),
            &index.section_order,
            name,
            section,
            request.lookup_mode,
        )
    });
    page.ok_or_else(|| {
        let indexed = index.available_manual_sections(name);
        #[cfg(not(feature = "manual-scan"))]
        let available_manual_sections = if indexed.is_empty() {
            probe_available_sections(
                &index.roots,
                index.locale.as_deref(),
                &index.section_order,
                name,
            )
        } else {
            indexed
        };
        #[cfg(feature = "manual-scan")]
        let available_manual_sections = indexed;
        LocateError::NotFound {
            name: name.to_owned(),
            requested_manual_section: section.map(ToOwned::to_owned),
            available_manual_sections,
        }
    })
}
