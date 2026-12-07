//! Parses a conservative Markdown subset into the shared document contract.
//!
//! Supported syntax becomes semantic IR nodes. Recognized extensions outside
//! the subset remain visible as safe source reading fragments with a diagnostic.

mod bindings;
mod blocks;
mod container;
mod decoded;
mod directives;
mod entries;
mod events;
mod headings;
mod inline;
mod layout;
mod metadata;
mod source;
mod structure;

#[cfg(test)]
mod tests;

pub use container::TldrDirectiveError;
pub(crate) use entries::export_attached_policy;
pub(crate) use metadata::export_entry_metadata;

use std::{error::Error, fmt};

#[cfg(feature = "tldr")]
use mant_ir::TldrOrigin;
use mant_ir::{
    Diagnostic, DiagnosticLevel, Document, DocumentMeta, DocumentSource, ParserInfo, Section,
    SourceFormat, TldrDocument, validate_document,
};

use self::{
    container::split_markdown,
    directives::PreparedMarkdown,
    entries::normalize_entry_lists,
    events::{EventCursor, SpannedEvent, markdown_options},
    headings::{extract_document_title, nest_sections},
    layout::normalize_markdown_layout,
    source::MarkdownSource,
    structure::{ParsedDocumentStructure, lower_document_structure},
};
use crate::text_safety::mask_terminal_controls;
#[cfg(feature = "tldr")]
use crate::tldr::{TldrPageLocation, TldrParseError, parse_tldr_page};

/// Complete result of parsing one `ManT`-flavoured Markdown input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedMarkdown {
    /// Authoritative normalized Markdown document.
    pub document: Document,
    /// Optional document-owned quick reference.
    pub tldr: Option<TldrDocument>,
}

/// Invalid structure in `ManT`'s optional top-level Markdown extension.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownParseError {
    /// The top-level `ManT` tldr container is malformed.
    TldrDirective(TldrDirectiveError),
    /// Embedded tldr Markdown is structurally invalid.
    #[cfg(feature = "tldr")]
    TldrPage(TldrParseError),
}

impl fmt::Display for MarkdownParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TldrDirective(error) => error.fmt(formatter),
            #[cfg(feature = "tldr")]
            Self::TldrPage(error) => write!(formatter, "invalid embedded tldr page: {error}"),
        }
    }
}

impl Error for MarkdownParseError {}

/// Split `ManT`'s optional leading tldr preface from the Markdown document.
///
/// Invisible HTML comments delimit the preface so `CommonMark` renderers can
/// present the enclosed tldr-pages Markdown without leaking extension syntax.
/// It must be the first non-empty construct. The remaining source is parsed
/// independently, so its first H1 remains document-heading content rather than part
/// of the preface.
///
/// # Errors
///
/// Returns [`MarkdownParseError`] for an unterminated preface or malformed
/// embedded tldr page.
pub fn parse_markdown(
    source_text: &str,
    source_path: Option<String>,
) -> Result<ParsedMarkdown, MarkdownParseError> {
    let original_source = source_text;
    let line_endings = source::LineEndings::new(source_text);
    let source_text = line_endings.text.as_ref();
    let mut sanitize_diagnostics = Vec::new();
    let sanitized = sanitize_source(source_text, &mut sanitize_diagnostics);
    let unrecovered = source_text;
    let source_text = sanitized.as_deref().unwrap_or(source_text);
    let parts = split_markdown(source_text).map_err(MarkdownParseError::TldrDirective)?;
    let recovery_source = sanitized
        .as_ref()
        .map(|_| parts.source_for_target_checks(unrecovered));
    let recovery = recovery_source.as_deref().map(source::Recovery::new);
    #[cfg(feature = "tldr")]
    let tldr = parts
        .tldr
        .map(|source| {
            parse_tldr_page(
                source,
                TldrPageLocation {
                    platform: "embedded".to_owned(),
                    language: "und".to_owned(),
                    source_path: source_path.clone().unwrap_or_else(|| "<stdin>".to_owned()),
                },
            )
            .map(|mut page| {
                page.origin = TldrOrigin::Embedded;
                page
            })
            .map_err(MarkdownParseError::TldrPage)
        })
        .transpose()?;
    #[cfg(not(feature = "tldr"))]
    let tldr: Option<TldrDocument> = {
        if parts.tldr.is_some() {
            sanitize_diagnostics.push(Diagnostic {
                impact: mant_ir::DiagnosticImpact::None,
                level: DiagnosticLevel::Warning,
                code: Some("markdown.tldr-disabled".to_owned()),
                message:
                    "embedded tldr quick reference skipped because the 'tldr' feature is disabled"
                        .to_owned(),
                source: None,
            });
        }
        None
    };
    let mut entry_diagnostics = Vec::new();
    let prepared = PreparedMarkdown::new(parts.document.as_ref(), &mut entry_diagnostics);
    let mut document = parse_document_with_entries(
        prepared,
        source_path,
        &mut entry_diagnostics,
        recovery.as_ref(),
    );
    if !entry_diagnostics.is_empty() {
        entry_diagnostics.extend(std::mem::take(&mut document.diagnostics));
        document.diagnostics = entry_diagnostics;
    }
    if !sanitize_diagnostics.is_empty() {
        sanitize_diagnostics.extend(std::mem::take(&mut document.diagnostics));
        document.diagnostics = sanitize_diagnostics;
    }
    line_endings.restore_sources(&mut document, original_source);
    Ok(ParsedMarkdown { document, tldr })
}

/// Mask a leading BOM and terminal-unsafe control characters with spaces.
///
/// A BOM would hide the tldr opening marker and demote the first heading, while
/// raw control characters would pass escape sequences through to terminals.
/// Replacements keep every byte offset valid for source coordinates.
fn sanitize_source(source_text: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<String> {
    let bom = source_text.starts_with('\u{feff}');
    let rest = if bom {
        &source_text['\u{feff}'.len_utf8()..]
    } else {
        source_text
    };
    let (masked, controls) = mask_terminal_controls(rest);
    if !bom && masked.is_none() {
        return None;
    }

    let mut sanitized = String::with_capacity(source_text.len());
    if bom {
        sanitized.push_str("   ");
    }
    sanitized.push_str(masked.as_deref().unwrap_or(rest));

    if bom {
        diagnostics.push(Diagnostic {
            impact: mant_ir::DiagnosticImpact::None,
            level: DiagnosticLevel::Warning,
            code: Some("markdown.byte-order-mark".to_owned()),
            message: "masked a leading byte-order mark".to_owned(),
            source: None,
        });
    }
    if controls > 0 {
        let first = source_text
            .char_indices()
            .find(|(_, character)| !crate::text_safety::is_safe_source_character(*character))
            .map_or(0, |(offset, _)| offset);
        let end = source_text
            .char_indices()
            .rfind(|(_, character)| !crate::text_safety::is_safe_source_character(*character))
            .map_or(first, |(offset, character)| offset + character.len_utf8());
        diagnostics.push(Diagnostic {
            impact: mant_ir::DiagnosticImpact::None,
            level: DiagnosticLevel::Warning,
            code: Some("markdown.control-characters".to_owned()),
            message: format!("masked {controls} terminal-unsafe control character(s)"),
            source: Some(MarkdownSource::new(source_text).span(&(first..end))),
        });
    }
    Some(sanitized)
}

/// Lower the ordinary document portion after extension extraction.
#[cfg(test)]
fn parse_document(source_text: &str, source_path: Option<String>) -> Document {
    let original_source = source_text;
    let line_endings = source::LineEndings::new(source_text);
    let source_text = line_endings.text.as_ref();
    let mut diagnostics = Vec::new();
    let (events, metadata_origins) =
        crate::canonical_br::prepare_events(source_text, markdown_options());
    let mut document = parse_document_with_entries(
        PreparedMarkdown {
            source: source_text,
            display_source: source_text.to_owned(),
            events,
            metadata_origins,
            declarations: directives::SemanticDeclarations::default(),
        },
        source_path,
        &mut diagnostics,
        None,
    );
    line_endings.restore_sources(&mut document, original_source);
    document
}

fn parse_document_with_entries(
    prepared: PreparedMarkdown<'_>,
    source_path: Option<String>,
    entry_diagnostics: &mut Vec<Diagnostic>,
    recovery: Option<&source::Recovery<'_>>,
) -> Document {
    let PreparedMarkdown {
        source: source_text,
        display_source,
        events,
        metadata_origins,
        mut declarations,
    } = prepared;
    let source = MarkdownSource::with_recovery(&display_source, recovery);
    let ParsedDocumentStructure {
        mut diagnostics,
        mut root_blocks,
        flat_sections,
        document_title_id,
    } = lower_document_structure(events, metadata_origins, &source);
    let mut sections = nest_sections(flat_sections);
    let extracted_title = extract_document_title(
        &mut root_blocks,
        &mut sections,
        document_title_id.as_deref(),
    );
    let mut document_fragment_aliases = Vec::new();
    let heading = extracted_title.map(|(heading, fragment_aliases)| {
        document_fragment_aliases = fragment_aliases;
        heading
    });
    normalize_markdown_layout(
        &MarkdownSource::new(source_text),
        &mut root_blocks,
        &mut sections,
    );
    normalize_entry_lists(&mut root_blocks, &mut declarations, entry_diagnostics);
    normalize_section_entries(&mut sections, &mut declarations, entry_diagnostics);
    declarations.report_unattached(entry_diagnostics);
    let reserved = headings::reserved_section_ids(&sections);
    let identification = crate::definitions::identify_definitions(
        &mut root_blocks,
        &mut sections,
        // Link aliases are selectors, not physical anchors. Reserve only the
        // final section destinations so an unrelated heading alias cannot
        // perturb a semantic entry's inferred ID.
        &reserved,
        source_path.as_deref(),
    );
    diagnostics.extend(identification.diagnostics);
    let mut document = Document {
        parser: Some(markdown_parser()),
        source: DocumentSource {
            format: SourceFormat::Markdown,
            path: source_path,
        },
        meta: DocumentMeta::default(),
        heading,
        fragment_aliases: document_fragment_aliases,
        diagnostics,
        blocks: root_blocks,
        sections,
    };
    metadata::apply(&mut document, declarations.bindings);
    entry_diagnostics.extend(crate::producer_identity::outline_identity_diagnostics(
        &document.blocks,
        &document.sections,
        "markdown",
    ));
    headings::resolve_local_links(&mut document);
    document.diagnostics.extend(validate_document(&document));
    document
}

fn markdown_parser() -> ParserInfo {
    ParserInfo {
        name: "pulldown-cmark".to_owned(),
        version: "0.13".to_owned(),
    }
}

fn normalize_section_entries(
    sections: &mut [Section],
    declarations: &mut directives::SemanticDeclarations,
    diagnostics: &mut Vec<Diagnostic>,
) {
    for section in sections {
        normalize_entry_lists(&mut section.blocks, declarations, diagnostics);
        normalize_section_entries(&mut section.children, declarations, diagnostics);
    }
}
