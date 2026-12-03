#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod address;
mod content_location;
mod declaration;
mod document;
mod entry;
pub mod geometry;
mod heading;
mod identity;
mod index;
mod inline_layout;
mod inline_text;
mod link_layout;
mod link_uri;
mod outline;
mod references;
mod resolved;
mod table;
mod text_coordinates;
mod tldr;
mod validation;
pub mod visit;

// These published enum values have a string shape, including in nested IR.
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

string_enum!(SourceFormat, {"man" => SourceFormat::Man, "mdoc" => SourceFormat::Mdoc, "markdown" => SourceFormat::Markdown});
string_enum!(NameCase, {"sensitive" => NameCase::Sensitive, "insensitive" => NameCase::Insensitive});
string_enum!(EntryNameEvidence, {"native-markup" => EntryNameEvidence::NativeMarkup, "lexical" => EntryNameEvidence::Lexical, "declared" => EntryNameEvidence::Declared});

pub use address::*;
pub use content_location::*;
pub use declaration::*;
pub use document::*;
pub use entry::*;
pub use heading::*;
pub use identity::*;
pub use index::*;
pub use inline_layout::*;
pub use inline_text::*;
pub use link_layout::*;
pub use link_uri::{is_valid_document_reference, markdown_document_reference};
pub use outline::*;
pub use references::*;
pub use resolved::*;
pub use table::*;
pub use text_coordinates::*;
pub use tldr::*;
pub use validation::*;
