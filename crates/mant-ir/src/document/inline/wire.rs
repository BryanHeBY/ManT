//! Local inline decoding, including formula projection invariants in every DTO.
use super::{EquationExpression, Inline, LinkTarget, NodeId, SourceSpan};
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(
    remote = "Inline",
    tag = "type",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum InlineWire {
    Text {
        value: String,
    },
    Strong {
        children: Vec<Inline>,
    },
    Emphasis {
        children: Vec<Inline>,
    },
    Code {
        value: String,
    },
    Equation {
        value: String,
        expression: EquationExpression,
    },
    Link {
        target: LinkTarget,
        #[serde(skip_serializing_if = "Option::is_none")]
        title: Option<String>,
        children: Vec<Inline>,
    },
    Anchor {
        id: NodeId,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        fragment_aliases: Vec<crate::FragmentAlias>,
        #[serde(skip_serializing_if = "Option::is_none")]
        owner_source: Option<SourceSpan>,
    },
    LineBreak {},
}

impl<'de> Deserialize<'de> for Inline {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct InlineVisitor;
        impl<'de> serde::de::Visitor<'de> for InlineVisitor {
            type Value = Inline;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("an inline object")
            }
            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                InlineWire::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }
        let mut inline = deserializer.deserialize_map(InlineVisitor)?;
        if let Self::Equation { value, expression } = &mut inline {
            expression
                .normalize_readable_cache(value)
                .map_err(serde::de::Error::custom)?;
        }
        Ok(inline)
    }
}
