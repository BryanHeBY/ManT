//! Black-box checks for stdout, stderr, exit codes and process isolation.

mod support;

#[path = "process/support.rs"]
mod process_support;

#[path = "process/installation.rs"]
mod installation;

#[path = "process/command_surface.rs"]
mod command_surface;

#[path = "process/display_output.rs"]
mod display_output;

#[cfg(feature = "roff")]
#[path = "process/mathematical_markdown.rs"]
mod mathematical_markdown;

#[path = "process/markdown_links.rs"]
mod markdown_links;

#[path = "process/requests.rs"]
mod requests;

#[path = "process/provenance.rs"]
mod provenance;

#[path = "process/semantic_queries.rs"]
mod semantic_queries;

#[path = "process/document_resolution.rs"]
mod document_resolution;

#[cfg(feature = "roff")]
#[path = "process/manual_resolution.rs"]
mod manual_resolution;

#[path = "process/quick_references.rs"]
mod quick_references;

#[path = "process/document_scopes.rs"]
mod document_scopes;

#[cfg(feature = "roff")]
#[path = "process/declaration_scopes.rs"]
mod declaration_scopes;

#[cfg(feature = "markdown-update")]
#[path = "process/source_updates.rs"]
mod source_updates;

#[cfg(all(windows, any(feature = "markdown", feature = "manual-extended-paths")))]
#[path = "process/windows_resolution.rs"]
mod windows_resolution;

const PROTOCOL_REFERENCE: &str = include_str!("../../../docs/manuals/mant-protocol.md");

#[cfg(feature = "roff")]
#[path = "process/execution_scopes.rs"]
mod execution_scopes;

#[cfg(feature = "roff")]
#[path = "process/deferred_ownership.rs"]
mod deferred_ownership;
#[cfg(feature = "roff")]
#[path = "process/table_execution.rs"]
mod table_execution;

#[cfg(feature = "roff")]
#[path = "process/word_receipts/mod.rs"]
mod word_receipts;
