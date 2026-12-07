#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod catalog;
mod content_selector;
mod coverage;
mod doctor;
mod document;
mod explanation;
mod kind_labels;
mod labels;
mod navigation;
mod outline;
mod query;
mod references;
mod request_wire;
#[cfg(feature = "schema")]
mod schema;
mod scope;
mod search;
mod selector;
mod update;

macro_rules! string_enum {
    ($type:ty, {$($name:literal => $variant:path),+ $(,)?}) => {
        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <String as serde::Deserialize>::deserialize(deserializer)?;
                match value.as_str() {
                    $($name => Ok($variant),)+
                    _ => Err(serde::de::Error::unknown_variant(&value, &[$($name),+])),
                }
            }
        }
    };
}
string_enum!(update::TldrCacheAction, {"cloned" => update::TldrCacheAction::Cloned, "updated" => update::TldrCacheAction::Updated});
string_enum!(doctor::DoctorOutcome, {"healthy" => doctor::DoctorOutcome::Healthy, "warning" => doctor::DoctorOutcome::Warning, "error" => doctor::DoctorOutcome::Error});
string_enum!(doctor::DoctorCheckStatus, {"ok" => doctor::DoctorCheckStatus::Ok, "info" => doctor::DoctorCheckStatus::Info, "warning" => doctor::DoctorCheckStatus::Warning, "error" => doctor::DoctorCheckStatus::Error});
string_enum!(search::SearchSyntax, {"literal" => search::SearchSyntax::Literal, "regex" => search::SearchSyntax::Regex});
string_enum!(search::SearchCase, {"insensitive" => search::SearchCase::Insensitive, "sensitive" => search::SearchCase::Sensitive, "smart" => search::SearchCase::Smart});
string_enum!(search::SearchScope, {"visible" => search::SearchScope::Visible, "markdown" => search::SearchScope::Markdown});
string_enum!(search::SearchRenderMath, {"readable" => search::SearchRenderMath::Readable});
string_enum!(search::SearchRenderFormat, {"markdown" => search::SearchRenderFormat::Markdown});
string_enum!(search::SearchRenderScope, {"full" => search::SearchRenderScope::Full});
string_enum!(explanation::ExplanationOutcome, {"evidence" => explanation::ExplanationOutcome::Evidence, "no-evidence" => explanation::ExplanationOutcome::NoEvidence});
string_enum!(explanation::EvidenceClass, {"direct-entry" => explanation::EvidenceClass::DirectEntry, "related-entry" => explanation::EvidenceClass::RelatedEntry, "entry-mention" => explanation::EvidenceClass::EntryMention, "context-mention" => explanation::EvidenceClass::ContextMention});
string_enum!(explanation::EvidenceOrder, {"class-then-source" => explanation::EvidenceOrder::ClassThenSource});

// Serde's default unit-enum decoder also accepts an externally tagged map.
// These wire identifiers are strings in all published response schemas.
macro_rules! schema_marker {
    ($type:ty, $variant:path, $id:literal) => {
        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                let value = <String as serde::Deserialize>::deserialize(deserializer)?;
                if value == $id {
                    Ok($variant)
                } else {
                    Err(serde::de::Error::unknown_variant(&value, &[$id]))
                }
            }
        }
    };
}

schema_marker!(
    catalog::CatalogSchema,
    catalog::CatalogSchema::V0Dot14,
    "mant.catalog/v0.14"
);
schema_marker!(
    doctor::DoctorSchema,
    doctor::DoctorSchema::V1,
    "mant.doctor/v1"
);
schema_marker!(
    document::DocumentSchema,
    document::DocumentSchema::V0Dot15,
    "mant.document/v0.15"
);
schema_marker!(
    explanation::ExplanationSchema,
    explanation::ExplanationSchema::V0Dot15,
    "mant.explanation/v0.15"
);
schema_marker!(
    outline::OutlineSchema,
    outline::OutlineSchema::V0Dot14,
    "mant.outline/v0.14"
);
schema_marker!(
    outline::ExcerptSchema,
    outline::ExcerptSchema::V0Dot15,
    "mant.excerpt/v0.15"
);
schema_marker!(
    query::QuerySchema,
    query::QuerySchema::V0Dot15,
    "mant.query/v0.15"
);
schema_marker!(
    query::RequestSchema,
    query::RequestSchema::V0Dot14,
    "mant.request/v0.14"
);
schema_marker!(
    scope::ScopeRequestSchema,
    scope::ScopeRequestSchema::V0Dot14,
    "mant.scope-request/v0.14"
);
schema_marker!(
    scope::ScopeQuerySchema,
    scope::ScopeQuerySchema::V0Dot15,
    "mant.scope-query/v0.15"
);
schema_marker!(
    search::SearchSchema,
    search::SearchSchema::V0Dot14,
    "mant.search/v0.14"
);
schema_marker!(
    search::MarkdownSchema,
    search::MarkdownSchema::V2,
    "mant.markdown/v2"
);
schema_marker!(
    update::TldrCacheUpdateSchema,
    update::TldrCacheUpdateSchema::V1,
    "mant.tldr-update/v1"
);

pub use catalog::*;
pub use content_selector::*;
pub use doctor::*;
pub use document::*;
pub use explanation::*;
pub use kind_labels::entry_kind_label;
pub use labels::{EntryLabelMode, entry_label};
pub use navigation::DocumentOpenTarget;
pub use outline::*;
pub use query::*;
pub use references::*;
#[cfg(feature = "schema")]
pub use schema::*;
pub use scope::*;
pub use search::*;
pub use selector::*;
pub use update::*;

/// Pre-stable native API release line shared by the query protocol family.
pub const NATIVE_API_VERSION: &str = "0.15";

/// Exact process protocol reported by the native CLI boundary.
pub const CLI_PROTOCOL_VERSION: &str = "mant.cli/v0.14";

#[cfg(test)]
mod tests {
    use super::{
        CLI_PROTOCOL_VERSION, CatalogSchema, DocumentSchema, ExcerptSchema, NATIVE_API_VERSION,
        OutlineSchema, QuerySchema, RequestSchema, ScopeQuerySchema, ScopeRequestSchema,
        SearchSchema, TldrCacheUpdateSchema,
    };

    #[test]
    fn native_api_version_is_explicit() {
        assert_eq!(NATIVE_API_VERSION, "0.15");
        assert_eq!(CLI_PROTOCOL_VERSION, "mant.cli/v0.14");
    }

    #[test]
    fn advertised_schema_ids_match_their_serialized_markers() {
        for (value, expected) in [
            (
                serde_json::to_value(RequestSchema::V0Dot14),
                RequestSchema::ID,
            ),
            (serde_json::to_value(QuerySchema::V0Dot15), QuerySchema::ID),
            (
                serde_json::to_value(DocumentSchema::V0Dot15),
                DocumentSchema::ID,
            ),
            (
                serde_json::to_value(OutlineSchema::V0Dot14),
                OutlineSchema::ID,
            ),
            (
                serde_json::to_value(ExcerptSchema::V0Dot15),
                ExcerptSchema::ID,
            ),
            (
                serde_json::to_value(SearchSchema::V0Dot14),
                SearchSchema::ID,
            ),
            (
                serde_json::to_value(ScopeRequestSchema::V0Dot14),
                ScopeRequestSchema::ID,
            ),
            (
                serde_json::to_value(ScopeQuerySchema::V0Dot15),
                ScopeQuerySchema::ID,
            ),
            (
                serde_json::to_value(CatalogSchema::V0Dot14),
                CatalogSchema::ID,
            ),
            (
                serde_json::to_value(TldrCacheUpdateSchema::V1),
                TldrCacheUpdateSchema::ID,
            ),
        ] {
            assert_eq!(value.expect("serialize schema marker"), expected);
        }
    }
}

#[cfg(test)]
mod inline_contract_tests;

#[cfg(test)]
mod inline_layout_contract_tests;

#[cfg(test)]
mod definition_contract_tests;

#[cfg(test)]
mod column_preferences_contract_tests;

#[cfg(test)]
mod table_borders_contract_tests;
#[cfg(test)]
mod table_boundaries_contract_tests;
#[cfg(test)]
mod table_placement_contract_tests;
