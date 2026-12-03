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
    ExternalLinkContinuation {
        target: LinkTarget,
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
        if matches!(
            &inline,
            Inline::ExternalLinkContinuation { target, .. }
                if !matches!(target, LinkTarget::External { .. })
        ) {
            return Err(serde::de::Error::custom(
                "a link continuation must target an external URI",
            ));
        }
        Ok(inline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn continuation_wire_is_external_only_and_round_trips() {
        let source = serde_json::json!({
            "type": "external-link-continuation",
            "target": {"kind": "external", "uri": "https://example.test/spec"},
            "children": [{"type": "text", "value": "123"}]
        });
        let inline: Inline = serde_json::from_value(source.clone()).unwrap();
        assert_eq!(serde_json::to_value(inline).unwrap(), source);
        let mut invalid = source;
        invalid["target"] = serde_json::json!({"kind": "section", "id": "local"});
        assert!(serde_json::from_value::<Inline>(invalid).is_err());
    }
}
