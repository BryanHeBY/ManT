//! View-independent local source acquisition and its private precedence drivers.
#[cfg(feature = "tldr")]
use crate::read_cached_tldr_page;
use crate::{
    ManualIndex, ManualPage, ManualRequest, discover_manual_roots,
    executable::query_name_candidates, locate_manual_source_in,
};
#[cfg(feature = "roff")]
use crate::{parse_manual_bytes, parse_manual_page, parse_manual_source};
#[cfg(feature = "markdown")]
use mant_ir::MarkdownOrigin;
use mant_ir::{Document, DocumentAddress, ResolvedContent, TldrDocument};
use mant_protocol::{CatalogQuery, DocumentCatalog, InputFormat};
#[cfg(feature = "markdown")]
use mant_sources::{RegisteredDocumentIndex, RegisteredDocumentOrigin, SourceConfigError};
#[cfg(feature = "markdown")]
use std::fs;
use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::OnceLock,
};
mod error;
mod input;
mod named;
mod paired;
pub use paired::ResolvedWithLinkLayout;
mod resolver;
mod spec;
#[cfg(all(test, feature = "markdown", feature = "tldr"))]
mod tests;
pub use error::{LoadError, ManualLoadError};
#[cfg(feature = "markdown")]
pub use input::load_markdown_text;
use input::load_with;
#[cfg(feature = "roff")]
pub use input::{load_roff_bytes, load_roff_bytes_with_link_layout};
use named::query_named_document;
pub use resolver::DocumentLoader;
#[cfg(feature = "markdown")]
use spec::read_capped_utf8;
#[cfg(all(test, feature = "markdown", feature = "tldr"))]
use spec::read_capped_utf8_io;
use spec::{
    FullDocumentMode, LoadHost, LoadedManual, QuickReferenceMode, RegisteredLookupPhase,
    RegisteredSelection, RegisteredSelectionGroup,
};
pub use spec::{LoadPolicy, LoadSpec, MAX_MARKDOWN_BYTES, validate_load_spec};
