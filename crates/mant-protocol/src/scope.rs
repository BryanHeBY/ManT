//! Stable contracts for bounded queries over a linked set of documents.

use crate::coverage::{content_is_complete, default_content_complete};
#[cfg(feature = "schema")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    DocumentAddress, SearchCase, SearchHit, SearchQuery, SearchRender, SearchScope, SearchSyntax,
    coverage::validate_coverage_summary, default_search_limit,
};

/// Maximum number of initial documents accepted by the native scope contract.
pub const MAX_SCOPE_DOCUMENTS: usize = 16;
/// Default maximum number of link edges followed from an initial document.
pub const DEFAULT_SCOPE_DEPTH: u16 = 8;
/// Hard maximum number of link edges accepted by the native scope contract.
pub const MAX_SCOPE_DEPTH: u16 = 32;
/// Default maximum number of distinct documents in one resolved scope.
pub const DEFAULT_SCOPE_DOCUMENT_LIMIT: u32 = 64;
/// Hard maximum number of distinct documents in one resolved scope.
pub const MAX_SCOPE_DOCUMENT_LIMIT: u32 = 256;
/// Maximum aggregate normalized-document payload retained by one scope.
///
/// Scope resolution keeps each parsed document in memory so later search,
/// explanation, and interactive navigation observe one consistent graph. This
/// independent guard prevents a small number of individually valid documents
/// from creating an unbounded aggregate allocation.
pub const MAX_SCOPE_CONTENT_BYTES: u64 = 64 * 1024 * 1024;
/// Maximum Unicode scalar length of one logical document selector.
pub const MAX_DOCUMENT_SELECTOR_CHARS: usize = 1024;
/// Maximum Unicode scalar length of one semantic-entry selector.
pub const MAX_SEMANTIC_ENTRY_CHARS: usize = 512;
/// Maximum Unicode scalar length of one search pattern.
pub const MAX_SEARCH_PATTERN_CHARS: usize = 4096;
/// Maximum Unicode scalar length of one configured Markdown source selector.
pub const MAX_SOURCE_SELECTOR_CHARS: usize = 128;
/// Maximum Unicode scalar length of one native manual section selector.
pub const MAX_MANUAL_SECTION_CHARS: usize = 32;

/// One violated runtime constraint shared by scope-query request adapters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeTextError {
    /// The value was empty after trimming surrounding whitespace.
    Empty,
    /// The value contained a terminal or structural control character.
    ControlCharacter,
    /// The Unicode scalar length exceeded the declared maximum.
    TooLong {
        /// Inclusive maximum accepted Unicode scalar length.
        maximum: usize,
    },
}

/// Validate one bounded logical selector at the native request boundary.
///
/// JSON Schema advertises the same limits, but native `--request-json` callers
/// do not pass through a schema validator, so the runtime contract must check
/// them independently.
///
/// # Errors
///
/// Returns the precise empty, control-character, or scalar-length violation.
pub fn validate_scope_text(value: &str, maximum: usize) -> Result<(), ScopeTextError> {
    if value.trim().is_empty() {
        return Err(ScopeTextError::Empty);
    }
    if value.chars().any(char::is_control) {
        return Err(ScopeTextError::ControlCharacter);
    }
    if value.chars().count() > maximum {
        return Err(ScopeTextError::TooLong { maximum });
    }
    Ok(())
}

/// One logical document selector before catalog resolution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentSelector {
    /// Unqualified name or complete catalog path.
    #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_DOCUMENT_SELECTOR_CHARS)))]
    pub selector: String,
    /// Optional configured Markdown source for an unqualified selector.
    #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_SOURCE_SELECTOR_CHARS)))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Optional exact-first native category query for an unqualified selector;
    /// an absent single-digit main category permits alphabetic extensions.
    #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_MANUAL_SECTION_CHARS)))]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manual_section: Option<String>,
}

/// Bounded traversal applied after resolving the initial documents.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentTraversal {
    /// Follow typed links to other registered documents.
    #[serde(default)]
    pub follow_links: bool,
    /// Optional maximum number of link edges from an initial document.
    ///
    /// Omission selects [`DEFAULT_SCOPE_DEPTH`] when [`Self::follow_links`] is
    /// true. The field is invalid when link traversal is disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(max = 32)))]
    pub max_depth: Option<u16>,
    /// Optional maximum number of distinct documents, including roots.
    ///
    /// Omission selects [`DEFAULT_SCOPE_DOCUMENT_LIMIT`] when
    /// [`Self::follow_links`] is true. The field is invalid when link traversal
    /// is disabled.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 256)))]
    pub max_documents: Option<u32>,
}

impl DocumentTraversal {
    /// Effective edge limit after applying the native default.
    #[must_use]
    pub fn effective_max_depth(self) -> u16 {
        self.max_depth.unwrap_or(DEFAULT_SCOPE_DEPTH)
    }

    /// Effective document budget after applying the native default.
    #[must_use]
    pub fn effective_max_documents(self) -> u32 {
        self.max_documents.unwrap_or(DEFAULT_SCOPE_DOCUMENT_LIMIT)
    }
}

/// Return [`DEFAULT_SCOPE_DEPTH`].
#[must_use]
pub const fn default_scope_depth() -> u16 {
    DEFAULT_SCOPE_DEPTH
}

/// Return [`DEFAULT_SCOPE_DOCUMENT_LIMIT`].
#[must_use]
pub const fn default_scope_document_limit() -> u32 {
    DEFAULT_SCOPE_DOCUMENT_LIMIT
}

/// Initial documents and the link policy used to expand them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DocumentScope {
    /// Ordered initial documents. The first one is the initial TUI page.
    #[cfg_attr(feature = "schema", schemars(length(min = 1, max = 16)))]
    #[serde(deserialize_with = "crate::request_wire::objects")]
    pub documents: Vec<DocumentSelector>,
    /// Deterministic outbound-link traversal policy.
    #[serde(default)]
    #[serde(deserialize_with = "crate::request_wire::object")]
    pub traversal: DocumentTraversal,
}

/// Exact schema marker for a scope-query request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub enum ScopeRequestSchema {
    /// Version 0.14 of the pre-stable scope-query request.
    #[serde(rename = "mant.scope-request/v0.14")]
    V0Dot14,
}

impl ScopeRequestSchema {
    /// Serialized identifier of the current request contract.
    pub const ID: &'static str = "mant.scope-request/v0.14";
}

/// Query projection supported over a document set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum ScopeQueryView {
    /// Collect independent evidence across loaded documents.
    Explain {
        /// Documented name, full form, exact entry ID/path, or bounded literal.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_SEMANTIC_ENTRY_CHARS)))]
        entry: String,
        /// Global result pagination and copied-content budget.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::object")]
        options: crate::ExplanationOptions,
    },
    /// Search visible or generated-Markdown text over the complete scope.
    Search {
        /// Literal or regular-expression search pattern.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_SEARCH_PATTERN_CHARS)))]
        pattern: String,
        /// Pattern language.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::string")]
        syntax: SearchSyntax,
        /// Case-matching policy.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::string")]
        case: SearchCase,
        /// Semantic representation searched.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::string")]
        scope: SearchScope,
        /// Require Unicode-aware word boundaries.
        #[serde(default)]
        word: bool,
        /// Neighboring rendered lines included around a match.
        #[serde(default)]
        #[cfg_attr(feature = "schema", schemars(range(max = 100)))]
        context_lines: u16,
        /// Global maximum number of matching line groups returned.
        #[serde(default = "default_search_limit")]
        #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 10000)))]
        limit: u32,
        /// Global number of matching line groups skipped.
        #[serde(default)]
        offset: u32,
    },
}

/// Native request for a bounded multi-document query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(extend("$id" = "urn:mant:scope-request:v0.14")))]
pub struct ScopeQueryRequest {
    /// Exact request schema discriminator.
    pub schema: ScopeRequestSchema,
    /// Initial documents and traversal limits.
    pub scope: DocumentScope,
    /// Projection applied independently to resolved documents.
    pub view: ScopeQueryView,
}

crate::request_wire::request_object!(ScopeQueryRequest, ScopeRequestSchema, scope: DocumentScope, ScopeQueryView);

/// Exact schema marker for a resolved scope query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub enum ScopeQuerySchema {
    /// Version 0.14 of the pre-stable scope-query result.
    #[serde(rename = "mant.scope-query/v0.15")]
    V0Dot15,
}

impl ScopeQuerySchema {
    /// Serialized identifier of the current result contract.
    pub const ID: &'static str = "mant.scope-query/v0.15";
}

/// Typed cross-document edge retained in a resolved scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum DocumentEdgeKind {
    /// A relative Markdown link inside one registered namespace.
    Document,
    /// A semantic native-manual reference.
    Manual,
}

/// Traversal bound that excluded an outbound logical link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum TraversalLimit {
    /// The maximum number of followed link edges was reached.
    MaxDepth,
    /// The maximum number of distinct loaded documents was reached.
    MaxDocuments,
    /// Retaining another normalized document would exceed the aggregate
    /// semantic-content budget.
    MaxContentBytes,
}

/// One typed outbound link excluded by a traversal bound.
///
/// A frontier retains the logical selector rather than requiring a resolved
/// address: resolving a target may itself exceed the requested bound.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DocumentFrontier {
    /// Address containing the excluded link.
    pub from: DocumentAddress,
    /// Logical target that would be resolved if traversal continued.
    pub target: DocumentSelector,
    /// Semantic link family.
    pub kind: DocumentEdgeKind,
    /// Bound that prevented traversal of this link.
    pub limit: TraversalLimit,
}

/// One resolved edge in source order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DocumentEdge {
    /// Address containing the link.
    pub from: DocumentAddress,
    /// Resolved linked address.
    pub to: DocumentAddress,
    /// Semantic link family.
    pub kind: DocumentEdgeKind,
}

/// One distinct document in breadth-first traversal order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ScopedDocument {
    /// Stable logical document identity.
    pub address: DocumentAddress,
    /// Minimum outbound-link distance from any initial document.
    pub depth: u16,
    /// Initial document positions that resolve to this address.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub root_indices: Vec<u16>,
    /// Distinct documents whose links reached this address.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reached_from: Vec<DocumentAddress>,
}

/// A seed or typed link that could not be resolved.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct UnresolvedDocument {
    /// Referring document, omitted for an initial selector.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<DocumentAddress>,
    /// Original logical selector or link target.
    pub selector: DocumentSelector,
    /// Stable, concise resolution diagnostic.
    pub reason: String,
}

/// Logical graph produced before applying a projection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ResolvedDocumentScope {
    /// Original normalized scope request.
    pub query: DocumentScope,
    /// Distinct documents in deterministic breadth-first order.
    pub documents: Vec<ScopedDocument>,
    /// Successfully resolved typed edges in source order.
    pub edges: Vec<DocumentEdge>,
    /// Typed outbound links excluded by depth, document, or content limits.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub frontier: Vec<DocumentFrontier>,
    /// Seeds and edges that could not resolve to a readable document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unresolved: Vec<UnresolvedDocument>,
    /// Documents whose outbound reference scan was incomplete. Missing edges
    /// are unknown, not proof that these documents have no further links.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub reference_limits: Vec<ScopeReferenceLimit>,
}

/// A bounded outbound scan that could not establish the complete edge set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScopeReferenceLimit {
    /// Loaded logical source document, never a host filesystem path.
    pub document: DocumentAddress,
    /// Shared traversal accounting and first stop condition.
    pub coverage: crate::ReferenceCoverage,
    /// Distinct reference retention cap, when it caused the stop.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retention_limit: Option<crate::ReferencePageLimit>,
}

/// One document's search hits inside a globally paginated scope result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScopedSearchDocument {
    /// Stable logical document identity.
    pub address: DocumentAddress,
    /// Distance retained from the resolved scope.
    pub depth: u16,
    /// Canonical Markdown coordinate space for this document's hits.
    pub render: SearchRender,
    /// Recoverable producer and shared invariant findings for this document.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub diagnostics: Vec<mant_ir::Diagnostic>,
    /// False when this document is known to have lost visible content.
    #[serde(
        default = "default_content_complete",
        skip_serializing_if = "content_is_complete"
    )]
    pub content_complete: bool,
    /// Matching line groups retained from the globally paginated result set.
    /// Their ordinals are global across all documents in the scope.
    pub matches: Vec<SearchHit>,
}

#[derive(Deserialize)]
#[serde(
    remote = "ScopedSearchDocument",
    rename_all = "camelCase",
    deny_unknown_fields
)]
struct ScopedSearchDocumentWire {
    address: DocumentAddress,
    depth: u16,
    render: SearchRender,
    #[serde(default)]
    diagnostics: Vec<mant_ir::Diagnostic>,
    #[serde(default = "default_content_complete")]
    content_complete: bool,
    matches: Vec<SearchHit>,
}

impl<'de> Deserialize<'de> for ScopedSearchDocument {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = ScopedSearchDocumentWire::deserialize(deserializer)?;
        validate_coverage_summary(value.content_complete, None, &value.diagnostics)
            .map_err(serde::de::Error::custom)?;
        Ok(value)
    }
}

/// Globally paginated search over a resolved document scope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScopeSearch {
    /// Normalized search configuration.
    pub query: SearchQuery,
    /// False when any readable document in the searched scope lost content,
    /// including documents with no hits on this page.
    #[serde(
        default = "default_content_complete",
        skip_serializing_if = "content_is_complete"
    )]
    pub content_complete: bool,
    /// Matching line groups across all documents before pagination.
    pub total: u32,
    /// Matching line groups present in this response.
    pub returned: u32,
    /// Applied global zero-based offset.
    pub offset: u32,
    /// Whether additional matching line groups remain.
    pub truncated: bool,
    /// Global offset for the next page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<u32>,
    /// Non-empty document groups in scope order.
    pub documents: Vec<ScopedSearchDocument>,
}

#[derive(Deserialize)]
#[serde(remote = "ScopeSearch", rename_all = "camelCase", deny_unknown_fields)]
struct ScopeSearchWire {
    query: SearchQuery,
    #[serde(default = "default_content_complete")]
    content_complete: bool,
    total: u32,
    returned: u32,
    offset: u32,
    truncated: bool,
    next_offset: Option<u32>,
    documents: Vec<ScopedSearchDocument>,
}

impl<'de> Deserialize<'de> for ScopeSearch {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = ScopeSearchWire::deserialize(deserializer)?;
        if value.content_complete && value.documents.iter().any(|doc| !doc.content_complete) {
            return Err(serde::de::Error::custom(
                "scope search contentComplete contradicts an incomplete document",
            ));
        }
        Ok(value)
    }
}

/// One readable document's contribution to the evidence result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScopedExplanation {
    /// Declaration context pool for evidence with this document index.
    pub supports: Vec<crate::ExplanationSupport>,
    /// Stable logical document identity.
    pub address: DocumentAddress,
    /// Distance retained from the resolved scope.
    pub depth: u16,
    /// Selected source label, independent of catalog identity.
    pub label: String,
    /// Parser and process provenance when available.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub producer: Option<crate::Producer>,
    /// Recoverable producer and shared invariant findings.
    pub diagnostics: Vec<mant_ir::Diagnostic>,
    /// Semantic validation, not evidence recall.
    pub semantics_complete: bool,
    /// False when this source document is known to have lost visible content.
    #[serde(
        default = "default_content_complete",
        skip_serializing_if = "content_is_complete"
    )]
    pub content_complete: bool,
    /// Normal local evidence/no-evidence outcome before global pagination.
    pub outcome: crate::ExplanationOutcome,
    /// Local collected owners.
    pub total: u32,
    /// Local owners selected on the one global page.
    pub returned: u32,
    /// Local contributions to each global evidence category.
    pub counts: crate::EvidenceCounts,
    /// Local collection and copy truncation.
    pub truncation: crate::ExplanationTruncation,
}

#[derive(Deserialize)]
#[serde(
    remote = "ScopedExplanation",
    rename_all = "camelCase",
    deny_unknown_fields
)]
struct ScopedExplanationWire {
    supports: Vec<crate::ExplanationSupport>,
    address: DocumentAddress,
    depth: u16,
    label: String,
    producer: Option<crate::Producer>,
    diagnostics: Vec<mant_ir::Diagnostic>,
    semantics_complete: bool,
    #[serde(default = "default_content_complete")]
    content_complete: bool,
    outcome: crate::ExplanationOutcome,
    total: u32,
    returned: u32,
    counts: crate::EvidenceCounts,
    truncation: crate::ExplanationTruncation,
}

impl<'de> Deserialize<'de> for ScopedExplanation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = ScopedExplanationWire::deserialize(deserializer)?;
        validate_coverage_summary(
            value.content_complete,
            Some(value.semantics_complete),
            &value.diagnostics,
        )
        .map_err(serde::de::Error::custom)?;
        Ok(value)
    }
}

/// One global evidence record with an explicit source-report reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScopedExplanationEvidence {
    /// Zero-based index into this explanation's documents, not the scope graph.
    pub document_index: usize,
    /// The unique record; bodies are never duplicated in the document reports.
    pub evidence: crate::ExplanationEvidence,
}

/// One per-document projection failure that does not invalidate other results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ScopedQueryFailure {
    /// Stable logical document identity.
    pub address: DocumentAddress,
    /// Concise projection diagnostic.
    pub reason: String,
}

/// Projection result carried by a scope-query response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum ScopeQueryResult {
    /// Semantic entries found across the scope.
    Explain {
        /// Globally bounded evidence with coverage separate from the scope graph.
        explanation: ScopeExplanation,
    },
    /// Globally paginated text search.
    Search {
        /// Search result grouped by document.
        search: ScopeSearch,
    },
}

/// Global evidence page over a resolved scope. Source loading failures/frontier
/// remain in `ScopeQueryResponse.scope`, independently of this normal outcome.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScopeExplanation {
    /// Normative global category/BFS/source ordering.
    pub order: crate::EvidenceOrder,
    /// Global per-class totals and page counts.
    pub counts: crate::EvidenceCounts,
    /// Original global pagination/content request.
    pub query: crate::ExplanationQuery,
    /// Evidence/no-evidence before pagination, never uniqueness or recall proof.
    pub outcome: crate::ExplanationOutcome,
    /// Sum of collected owner counts (a lower bound when collection is truncated).
    pub total: u32,
    /// Owners present on this global page.
    pub returned: u32,
    /// Next global result offset when more collected evidence remains.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<u32>,
    /// Independent bounds, combined across readable sources.
    pub truncation: crate::ExplanationTruncation,
    /// Readable documents, including normal zero-evidence contributions.
    pub documents: Vec<ScopedExplanation>,
    /// The only materialized evidence list, in global classification order.
    pub evidence: Vec<ScopedExplanationEvidence>,
    /// Unexpected unreadable loaded content, never normal multiple/zero hits.
    pub failures: Vec<ScopedQueryFailure>,
}

/// Complete bounded multi-document response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(extend("$id" = "urn:mant:scope-query:v0.15")))]
pub struct ScopeQueryResponse {
    /// Exact response schema discriminator.
    pub schema: ScopeQuerySchema,
    /// Resolved logical graph, including missing links and truncation.
    pub scope: ResolvedDocumentScope,
    /// Requested projection over that graph.
    pub result: ScopeQueryResult,
}

crate::request_wire::response_object!(DocumentScope, "DocumentScope", [deny_unknown_fields], {
    #[serde(deserialize_with = "crate::request_wire::objects")] documents: Vec<DocumentSelector>,
    #[serde(default, deserialize_with = "crate::request_wire::object")] traversal: DocumentTraversal,
});
crate::request_wire::response_object!(ScopedDocument, "ScopedDocument", [], {
    address: DocumentAddress, depth: u16,
    #[serde(default)] root_indices: Vec<u16>,
    #[serde(default)] reached_from: Vec<DocumentAddress>,
});
crate::request_wire::response_object!(ResolvedDocumentScope, "ResolvedDocumentScope", [], {
    query: DocumentScope, documents: Vec<ScopedDocument>, edges: Vec<DocumentEdge>,
    #[serde(default)] frontier: Vec<DocumentFrontier>,
    #[serde(default)] unresolved: Vec<UnresolvedDocument>,
    #[serde(default)] reference_limits: Vec<ScopeReferenceLimit>,
});
crate::request_wire::response_object!(ScopedExplanationEvidence, "ScopedExplanationEvidence", [deny_unknown_fields], {
    document_index: usize, evidence: crate::ExplanationEvidence,
});
crate::request_wire::response_object!(ScopeQueryResponse, "ScopeQueryResponse", [deny_unknown_fields], {
    schema: ScopeQuerySchema, scope: ResolvedDocumentScope, result: ScopeQueryResult,
});

#[derive(Deserialize)]
#[serde(
    remote = "ScopeQueryResult",
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
enum ScopeQueryResultWire {
    Explain { explanation: ScopeExplanation },
    Search { search: ScopeSearch },
}

impl<'de> Deserialize<'de> for ScopeQueryResult {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;
        impl<'de> serde::de::Visitor<'de> for ObjectVisitor {
            type Value = ScopeQueryResult;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a scope query result object")
            }
            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                ScopeQueryResultWire::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }
        deserializer.deserialize_map(ObjectVisitor)
    }
}

// Remote derive keeps the public schema closed while validating cross-field
// references after structural decoding, without a JSON intermediate tree.
#[derive(Deserialize)]
#[serde(
    remote = "ScopeExplanation",
    rename_all = "camelCase",
    deny_unknown_fields
)]
struct ScopeExplanationWire {
    pub order: crate::EvidenceOrder,
    pub counts: crate::EvidenceCounts,
    pub query: crate::ExplanationQuery,
    pub outcome: crate::ExplanationOutcome,
    pub total: u32,
    pub returned: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<u32>,
    pub truncation: crate::ExplanationTruncation,
    pub documents: Vec<ScopedExplanation>,
    pub evidence: Vec<ScopedExplanationEvidence>,
    pub failures: Vec<ScopedQueryFailure>,
}
impl<'de> Deserialize<'de> for ScopeExplanation {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = ScopeExplanationWire::deserialize(deserializer)?;
        value
            .validate_references()
            .map_err(serde::de::Error::custom)?;
        Ok(value)
    }
}
