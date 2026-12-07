//! Source-neutral semantic entry index derived from document definitions.

#[cfg(feature = "schema")]
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, Serialize};

use crate::{LinkTarget, NameCase, NodeId};

/// Semantic category used for outline filtering and nested presentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum EntryKind {
    /// Executable command, builtin, subcommand, or verb.
    Command,
    /// Command input whose exact behavior is described by [`ParameterKind`].
    Parameter {
        /// Parameter syntax family.
        parameter_kind: ParameterKind,
    },
    /// Named key accepted by a configuration language or parameter.
    ConfigurationKey,
    /// Process environment variable.
    EnvironmentVariable,
    /// Shell, language, or application variable.
    Variable,
    /// One value accepted by a parent entry.
    Value,
    /// Addressable definition without a more specific reliable category.
    Term,
}

#[derive(Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum ClosedEntryKind {
    Command {},
    Parameter {
        #[serde(deserialize_with = "deserialize_parameter_kind")]
        parameter_kind: ParameterKind,
    },
    ConfigurationKey {},
    EnvironmentVariable {},
    Variable {},
    Value {},
    Term {},
}

fn deserialize_parameter_kind<'de, D>(deserializer: D) -> Result<ParameterKind, D::Error>
where
    D: Deserializer<'de>,
{
    use serde::de::IntoDeserializer as _;

    let tag = String::deserialize(deserializer)?;
    ParameterKind::deserialize(tag.into_deserializer())
}

impl<'de> Deserialize<'de> for EntryKind {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct EntryKindObject;

        impl<'de> serde::de::Visitor<'de> for EntryKindObject {
            type Value = ClosedEntryKind;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a tagged entry kind object")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                ClosedEntryKind::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }

        // An internally tagged enum can also accept positional sequences.
        // Require a map before delegating variant and field validation.
        Ok(match deserializer.deserialize_map(EntryKindObject)? {
            ClosedEntryKind::Command {} => Self::Command,
            ClosedEntryKind::Parameter { parameter_kind } => Self::Parameter { parameter_kind },
            ClosedEntryKind::ConfigurationKey {} => Self::ConfigurationKey,
            ClosedEntryKind::EnvironmentVariable {} => Self::EnvironmentVariable,
            ClosedEntryKind::Variable {} => Self::Variable,
            ClosedEntryKind::Value {} => Self::Value,
            ClosedEntryKind::Term {} => Self::Term,
        })
    }
}

/// Semantic behavior of one command parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "kebab-case")]
pub enum ParameterKind {
    /// Named option or switch such as `-L`, `/?`, or `+r`.
    Option,
    /// Parser-control marker such as `--` or PowerShell's `--%`.
    Marker,
    /// Positional or special operand such as a documented stdin `-`.
    Operand,
}

/// Logical value space accepted by one semantic entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase"
)]
pub enum ValueDomain {
    /// Values represented by child [`SemanticEntry`] nodes.
    Choices {
        /// True when the listed choices are known to be exhaustive.
        exhaustive: bool,
    },
    /// Entries owned by another logical document form the value space.
    EntrySet {
        /// Source-neutral reference to the document that owns the entries.
        reference: DocumentReference,
        /// Accepted semantic categories in the referenced document.
        #[cfg_attr(feature = "schema", schemars(length(min = 1, max = 9)))]
        entry_kinds: Vec<EntryKind>,
        /// Source position of the relationship declaration, when available.
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<crate::SourceSpan>,
    },
}

/// A source-neutral reference to another locally addressable document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum DocumentReference {
    /// A relative Markdown document in the current registered namespace.
    Document {
        /// Extension-free relative document path.
        #[cfg_attr(feature = "schema", schemars(length(min = 1)))]
        name: String,
        /// Optional document-local fragment.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(length(min = 1)))]
        fragment: Option<String>,
    },
    /// A typed native manual reference.
    Manual {
        /// Manual topic without a section suffix.
        #[cfg_attr(feature = "schema", schemars(length(min = 1)))]
        name: String,
        /// Native manual category, when source-specified.
        #[serde(skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "schema", schemars(length(min = 1)))]
        manual_section: Option<String>,
    },
}

impl DocumentReference {
    /// Return whether every component follows the source-neutral reference
    /// grammar shared by producers and IR validation.
    #[must_use]
    pub fn is_well_formed(&self) -> bool {
        match self {
            Self::Document { name, fragment } => {
                crate::is_valid_document_reference(name, fragment.as_deref())
            }
            Self::Manual {
                name,
                manual_section,
            } => {
                !name.is_empty()
                    && !name.contains(['/', '\\'])
                    && !name
                        .chars()
                        .any(|character| character.is_whitespace() || character.is_control())
                    && manual_section
                        .as_deref()
                        .is_none_or(crate::is_manual_section)
            }
        }
    }

    /// Retain a locally addressable document target and reject other links.
    #[must_use]
    pub fn from_link_target(target: &LinkTarget) -> Option<Self> {
        match target {
            LinkTarget::Document { name, fragment } => Some(Self::Document {
                name: name.clone(),
                fragment: fragment.clone(),
            }),
            LinkTarget::Manual {
                name,
                manual_section,
            } => Some(Self::Manual {
                name: name.clone(),
                manual_section: manual_section.clone(),
            }),
            LinkTarget::External { .. } | LinkTarget::Email { .. } | LinkTarget::Section { .. } => {
                None
            }
        }
    }

    /// Resolve this reference without catalog I/O in the referring namespace.
    ///
    /// A section-qualified manual yields its exact logical candidate, not proof
    /// that a manual query would select it. Exact entry-set domain paths can use
    /// that candidate directly; ordinary manual citations require the loader's
    /// query resolver before recording a selected page identity.
    ///
    /// An unqualified manual reference remains unresolved because selecting a
    /// section requires catalog precedence and ambiguity handling.
    #[must_use]
    pub fn resolve_from(&self, from: &crate::DocumentAddress) -> Option<crate::DocumentAddress> {
        match self {
            Self::Document { name, fragment }
                if crate::is_valid_document_reference(name, fragment.as_deref()) =>
            {
                from.resolve_document_reference(name)
            }
            Self::Manual {
                name,
                manual_section: Some(manual_section),
            } => Some(crate::DocumentAddress::Manual {
                name: name.clone(),
                manual_section: manual_section.clone(),
            }),
            Self::Document { .. }
            | Self::Manual {
                manual_section: None,
                ..
            } => None,
        }
    }
}

/// One explicit cross-document destination carried by an entry term.
///
/// The relationship is derived only from a link that wraps term content. A
/// link in the entry description remains ordinary reference material and does
/// not change where the semantic entry itself leads.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticDocumentTarget {
    /// Visible term text associated with this destination.
    pub label: String,
    /// Source-neutral logical destination.
    pub reference: DocumentReference,
}

/// One indexed content record backed by exactly one annotated content owner.
///
/// This value is derived from [`EntryFacts`](crate::EntryFacts)
/// facts in the document tree. It groups selection, presentation, and content
/// ownership metadata without replacing or merging authoritative content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SemanticEntry {
    /// Stable document-local semantic identity.
    pub id: NodeId,
    /// Semantic category used by outline filters and presentation.
    pub kind: EntryKind,
    /// Exact selectable spellings in source order, not proof of behavioral
    /// equivalence between the named subjects.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<String>,
    /// Explicit equivalence groups; shared selectable names alone imply none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alias_groups: Vec<Vec<String>>,
    /// Explicit same-document relationship, never inherited content or children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias_of: Option<NodeId>,
    /// Name case-matching policy.
    pub case: NameCase,
    /// Complete author-written input forms, distinct from selectable names.
    pub forms: Vec<String>,
    /// Explicit cross-document destinations carried by linked terms.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub document_targets: Vec<SemanticDocumentTarget>,
    /// Nested semantic entries owned by this content record.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<SemanticEntry>,
    /// Optional finite or cross-document value space.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_domain: Option<ValueDomain>,
}

impl SemanticEntry {
    /// Count this entry and every nested semantic entry.
    #[must_use]
    pub fn subtree_len(&self) -> usize {
        1 + self.children.iter().map(Self::subtree_len).sum::<usize>()
    }
}

/// Compact coverage metadata for one document scope.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntrySummary {
    /// Entries directly owned by the scope.
    pub direct: u32,
    /// Entries nested under direct entries.
    pub descendants: u32,
    /// Author-written input forms across direct and nested entries.
    pub forms: u32,
    /// Recursive entry totals grouped by semantic category.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub by_kind: Vec<EntryKindCount>,
}

/// Number of entries belonging to one semantic category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EntryKindCount {
    /// Semantic category being counted.
    pub kind: EntryKind,
    /// Recursive number of matching entries.
    pub count: u32,
}

#[derive(Deserialize)]
#[serde(remote = "EntrySummary", rename_all = "camelCase")]
struct EntrySummaryWire {
    direct: u32,
    descendants: u32,
    forms: u32,
    #[serde(default)]
    by_kind: Vec<EntryKindCount>,
}

#[derive(Deserialize)]
#[serde(remote = "EntryKindCount", rename_all = "camelCase")]
struct EntryKindCountWire {
    kind: EntryKind,
    count: u32,
}

macro_rules! object_wire {
    ($type:ty, $wire:ty) => {
        impl<'de> Deserialize<'de> for $type {
            fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                struct ObjectVisitor;
                impl<'de> serde::de::Visitor<'de> for ObjectVisitor {
                    type Value = $type;
                    fn expecting(
                        &self,
                        formatter: &mut std::fmt::Formatter<'_>,
                    ) -> std::fmt::Result {
                        formatter.write_str("an entry summary object")
                    }
                    fn visit_map<M: serde::de::MapAccess<'de>>(
                        self,
                        map: M,
                    ) -> Result<Self::Value, M::Error> {
                        <$wire>::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                deserializer.deserialize_map(ObjectVisitor)
            }
        }
    };
}
object_wire!(EntrySummary, EntrySummaryWire);
object_wire!(EntryKindCount, EntryKindCountWire);

impl EntrySummary {
    /// Summarize one source-ordered entry slice.
    #[must_use]
    pub fn for_entries(entries: &[SemanticEntry]) -> Self {
        let mut summary = Self {
            direct: u32::try_from(entries.len()).unwrap_or(u32::MAX),
            ..Self::default()
        };
        for entry in entries {
            summarize_entry(entry, &mut summary, true);
        }
        summary
    }

    /// Return true when the scope contains no entries or forms.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.direct == 0 && self.descendants == 0 && self.forms == 0
    }
}

fn summarize_entry(entry: &SemanticEntry, summary: &mut EntrySummary, direct: bool) {
    if !direct {
        summary.descendants = summary.descendants.saturating_add(1);
    }
    summary.forms = summary
        .forms
        .saturating_add(u32::try_from(entry.forms.len()).unwrap_or(u32::MAX));
    if let Some(count) = summary
        .by_kind
        .iter_mut()
        .find(|count| count.kind == entry.kind)
    {
        count.count = count.count.saturating_add(1);
    } else {
        summary.by_kind.push(EntryKindCount {
            kind: entry.kind,
            count: 1,
        });
        summary.by_kind.sort_by_key(|count| count.kind);
    }
    for child in &entry.children {
        summarize_entry(child, summary, false);
    }
}

#[cfg(test)]
mod entry_kind_wire_tests {
    use super::{EntryKind, ParameterKind};

    #[test]
    fn entry_kind_requires_a_tagged_object_on_both_json_paths() {
        let valid = r#"{"kind":"parameter","parameterKind":"option"}"#;
        let option = EntryKind::Parameter {
            parameter_kind: ParameterKind::Option,
        };
        assert_eq!(serde_json::from_str::<EntryKind>(valid).unwrap(), option);
        assert_eq!(
            serde_json::from_value::<EntryKind>(serde_json::from_str(valid).unwrap()).unwrap(),
            option
        );
        for invalid in [
            r#"["parameter","option"]"#,
            r#"["command"]"#,
            r#"{"kind":"command","parameterKind":"option"}"#,
            r#"{"kind":"parameter","parameterKind":{"option":null}}"#,
        ] {
            assert!(
                serde_json::from_str::<EntryKind>(invalid).is_err(),
                "{invalid}"
            );
            assert!(
                serde_json::from_value::<EntryKind>(serde_json::from_str(invalid).unwrap())
                    .is_err(),
                "{invalid}"
            );
        }
    }
}
