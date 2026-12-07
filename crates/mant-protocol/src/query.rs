//! Query envelope combining one structured input with optional tldr content.

#[cfg(feature = "schema")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use mant_ir::{ResolvedContent, TldrDocument};

use crate::{
    ContentSelector, DocumentAddress, DocumentResponse, EntryProjection, SearchCase, SearchScope,
    SearchSyntax, default_search_limit,
};
#[cfg(feature = "schema")]
use crate::{
    MAX_DOCUMENT_SELECTOR_CHARS, MAX_MANUAL_SECTION_CHARS, MAX_SEMANTIC_ENTRY_CHARS,
    MAX_SOURCE_SELECTOR_CHARS,
};

/// Maximum outline selectors accepted by one focused read request.
pub const MAX_NODE_SELECTORS: usize = 16;

/// Exact schema marker for a complete `ManT` query result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub enum QuerySchema {
    /// Query envelope built around `mant.document/v0.15`.
    #[serde(rename = "mant.query/v0.15")]
    V0Dot15,
}

impl QuerySchema {
    /// Serialized identifier of the current query response contract.
    pub const ID: &'static str = "mant.query/v0.15";
}

/// Exact schema marker for a native query request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
pub enum RequestSchema {
    /// Query and projection request accepted through `--request-json`.
    #[serde(rename = "mant.request/v0.14")]
    V0Dot14,
}

impl RequestSchema {
    /// Serialized identifier of the current request contract.
    pub const ID: &'static str = "mant.request/v0.14";
}

/// Source selected by one public query request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum QueryInput {
    /// Resolve personal Markdown first, then configured sources around the
    /// priority-zero native-manual baseline.
    Document {
        /// Hierarchical catalog path or unqualified component-suffix selector.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_DOCUMENT_SELECTOR_CHARS)))]
        selector: String,
        /// Optional configured Markdown source. It bypasses root documents and manuals.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_SOURCE_SELECTOR_CHARS)))]
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        /// Optional exact-first native category query. An absent single-digit
        /// main category can select an alphabetic extension; suffixes stay exact.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_MANUAL_SECTION_CHARS)))]
        #[serde(skip_serializing_if = "Option::is_none")]
        manual_section: Option<String>,
    },
    /// Read and parse one explicit local Markdown or roff file.
    File {
        /// Physical path supplied by the caller.
        path: String,
        /// Parser-selection policy for the file.
        #[serde(deserialize_with = "crate::request_wire::string")]
        format: InputFormat,
    },
}

/// Parser selected for an explicit physical input.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum InputFormat {
    /// Infer the parser from extension and content conventions.
    #[default]
    Auto,
    /// Parse the input as Markdown.
    Markdown,
    /// Parse the input as roff with libmandoc.
    Roff,
}

/// Projection requested after loading one complete structured document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum QueryView {
    /// Return the complete structured query bundle.
    Full {},
    /// Return a navigable structural projection.
    Outline {
        /// Semantic entry material included beneath structural nodes.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::object")]
        entries: EntryProjection,
        /// Optional section or entry used as the outline root.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[serde(default, deserialize_with = "crate::request_wire::optional_object")]
        root: Option<ContentSelector>,
        /// Independent bounded inventory of real inline link occurrences.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::object")]
        references: crate::ReferenceProjection,
    },
    /// Return content selected by one or more explicit local node paths or IDs.
    Excerpt {
        /// Ordered selectors resolved by the engine.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_NODE_SELECTORS)))]
        #[serde(deserialize_with = "crate::request_wire::objects")]
        selectors: Vec<ContentSelector>,
    },
    /// Collect independent semantic and bounded literal evidence.
    Explain {
        /// Documented name, full authored form, exact entry ID/path, or literal support.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = MAX_SEMANTIC_ENTRY_CHARS)))]
        entry: String,
        /// Semantic result and original-content budgets.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::object")]
        options: crate::ExplanationOptions,
    },
    /// Search visible document content with bounded pagination.
    Search {
        /// Literal or regular-expression search pattern.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = 4096)))]
        pattern: String,
        /// Pattern language.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::string")]
        syntax: SearchSyntax,
        /// Case-matching policy.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::string")]
        case: SearchCase,
        /// Semantic content included in the search.
        #[serde(default)]
        #[serde(deserialize_with = "crate::request_wire::string")]
        scope: SearchScope,
        /// Require matches to be bounded by word boundaries.
        #[serde(default)]
        word: bool,
        /// Neighboring rendered lines included around each match.
        #[serde(default)]
        #[cfg_attr(feature = "schema", schemars(range(max = 100)))]
        context_lines: u16,
        /// Maximum number of matches returned.
        #[serde(default = "default_search_limit")]
        #[cfg_attr(feature = "schema", schemars(range(min = 1, max = 10000)))]
        limit: u32,
        /// Number of matching results skipped before collection.
        #[serde(default)]
        offset: u32,
    },
}

/// Native use-case input. The engine validates semantic constraints before I/O.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(extend("$id" = "urn:mant:request:v0.14")))]
pub struct QueryRequest {
    /// Exact request schema discriminator.
    pub schema: RequestSchema,
    /// Document source to resolve.
    pub input: QueryInput,
    /// Projection applied after the document is loaded.
    pub view: QueryView,
}

crate::request_wire::request_object!(QueryRequest, RequestSchema, input: QueryInput, QueryView);

/// Versioned full-query result emitted at CLI and request JSON boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[cfg_attr(feature = "schema", schemars(extend("$id" = "urn:mant:query:v0.15")))]
pub struct QueryBundle {
    /// Exact response schema discriminator.
    pub schema: QuerySchema,
    /// Human-readable selected-document label.
    pub label: String,
    /// Exact registered address selected for this query. Direct input paths
    /// and standard input do not belong to the registered catalog.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub address: Option<DocumentAddress>,
    /// Authoritative structured document, when found.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<DocumentResponse>,
    /// Optional quick-reference page resolved alongside the document.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tldr: Option<TldrDocument>,
}

impl From<&ResolvedContent> for QueryBundle {
    fn from(content: &ResolvedContent) -> Self {
        Self {
            schema: QuerySchema::V0Dot15,
            label: content.label.clone(),
            address: content.address.clone(),
            document: content.document.as_ref().map(Into::into),
            tldr: content.tldr.clone(),
        }
    }
}

impl From<QueryBundle> for ResolvedContent {
    fn from(bundle: QueryBundle) -> Self {
        Self {
            label: bundle.label,
            address: bundle.address,
            document: bundle.document.map(Into::into),
            tldr: bundle.tldr,
        }
    }
}
