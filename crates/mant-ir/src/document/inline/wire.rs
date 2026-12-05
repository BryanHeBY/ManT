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
        #[serde(default)]
        owner: Option<Box<crate::ContentLocation>>,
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
                if !matches!(target, LinkTarget::External { uri } if crate::is_valid_external_uri(uri))
        ) {
            return Err(serde::de::Error::custom(
                "a link continuation must target an external URI",
            ));
        }
        Ok(inline)
    }
}

#[derive(Deserialize)]
#[serde(
    remote = "LinkTarget",
    tag = "kind",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum LinkTargetWire {
    External {
        uri: String,
    },
    Email {
        address: String,
    },
    Document {
        name: String,
        fragment: Option<String>,
    },
    Manual {
        name: String,
        manual_section: Option<String>,
    },
    Section {
        id: NodeId,
    },
}

impl<'de> Deserialize<'de> for LinkTarget {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct TargetVisitor;
        impl<'de> serde::de::Visitor<'de> for TargetVisitor {
            type Value = LinkTarget;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a link target object")
            }

            fn visit_map<M: serde::de::MapAccess<'de>>(
                self,
                map: M,
            ) -> Result<Self::Value, M::Error> {
                LinkTargetWire::deserialize(serde::de::value::MapAccessDeserializer::new(map))
            }
        }

        // Serde's internally tagged representation also accepts a sequence
        // with positional fields; the public wire contract admits only maps.
        deserializer.deserialize_map(TargetVisitor)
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

#[cfg(test)]
mod link_target_object_tests {
    use super::*;

    #[test]
    fn inline_link_targets_require_an_object_in_text_and_value_decoders() {
        let target = serde_json::json!({"kind": "external", "uri": "https://example.test/spec"});
        for kind in ["link", "external-link-continuation"] {
            let canonical = serde_json::json!({
                "type": kind,
                "target": target,
                "children": [{"type": "text", "value": "999"}],
            });
            let decoded: Inline = serde_json::from_str(&canonical.to_string()).unwrap();
            assert_eq!(serde_json::to_value(decoded).unwrap(), canonical);
            assert!(serde_json::from_value::<Inline>(canonical.clone()).is_ok());
            for invalid in [
                serde_json::json!(["external", "https://example.test/spec"]),
                serde_json::json!("https://example.test/spec"),
                serde_json::json!({"kind": "external"}),
                serde_json::json!({"kind": "unrecognized", "uri": "https://example.test/spec"}),
                serde_json::json!({"kind": "external", "uri": "https://example.test/spec", "extra": 1}),
            ] {
                let mut source = canonical.clone();
                source["target"] = invalid;
                assert!(
                    serde_json::from_str::<Inline>(&source.to_string()).is_err(),
                    "{source}"
                );
                assert!(
                    serde_json::from_value::<Inline>(source.clone()).is_err(),
                    "{source}"
                );
            }
            let duplicate = format!(
                r#"{{"type":"{kind}","target":{{"kind":"external","uri":"https://example.test/one","uri":"https://example.test/two"}},"children":[]}}"#,
            );
            assert!(serde_json::from_str::<Inline>(&duplicate).is_err());
        }
    }
}
