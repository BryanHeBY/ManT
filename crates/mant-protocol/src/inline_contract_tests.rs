//! One accepted inline body in the v0.14 contract.

use crate::QueryBundle;
use mant_ir::Inline;
use serde_json::json;

#[test]
fn retired_display_shapes_are_rejected_at_every_inline_depth() {
    for invalid in [
        json!({"type":"portable-display","display":"alias","children":[]}),
        json!({"type":"text","value":"accepted","display":"alias"}),
        json!({"type":"strong","display":"alias","children":[]}),
        json!({"type":"link","target":{"kind":"external","uri":"https://ex.org"},
               "display":"alias","children":[]}),
    ] {
        assert!(serde_json::from_str::<Inline>(&invalid.to_string()).is_err());
        for wrap in [
            invalid.clone(),
            json!({"type":"strong","children":[invalid.clone()]}),
            json!({"type":"link","target":{"kind":"external","uri":"https://ex.org"},
                   "children":[invalid.clone()]}),
        ] {
            let mut query: serde_json::Value = query_fixture();
            query["document"]["sections"][0]["blocks"][0]["children"] = json!([wrap]);
            assert!(serde_json::from_str::<QueryBundle>(&query.to_string()).is_err());
        }
    }
}

#[test]
fn accepted_styles_links_and_rows_round_trip_without_a_second_spelling() {
    let body = json!([
        {"type":"strong","children":[{"type":"text","value":"-alphaBSD"}]},
        {"type":"line-break"},
        {"type":"link","target":{"kind":"external","uri":"https://ex.org"},
         "children":[{"type":"emphasis","children":[{"type":"text","value":"label"}]}]},
        {"type":"text","value":": https://ex.org"}
    ]);
    let mut value: serde_json::Value = query_fixture();
    value["document"]["sections"][0]["blocks"][0]["children"] = body.clone();
    value["document"]["sections"][0]["blocks"][0]["inlineLayout"] =
        json!({"rowHints":[{"row":1,"indentColumns":6}]});
    let query: QueryBundle = serde_json::from_str(&value.to_string()).unwrap();
    let wire = serde_json::to_string(&query).unwrap();
    let restored: QueryBundle = serde_json::from_str(&wire).unwrap();
    assert_eq!(serde_json::to_value(restored).unwrap(), value);
    let children: Vec<Inline> = serde_json::from_str(&body.to_string()).unwrap();
    assert_eq!(
        mant_ir::inline_plain_text(&children),
        "-alphaBSD\nlabel: https://ex.org"
    );
    assert!(!wire.contains("portable-display"));
    assert!(!wire.contains("\"display\""));
}

// Package-local contract construction: no workspace-only include resource.
pub(super) fn query_fixture() -> serde_json::Value {
    json!({
        "schema": "mant.query/v0.15", "label": "test",
        "document": {
            "schema": "mant.document/v0.15",
            "producer": {"name": "mant-native", "version": "0.12.0",
                         "engine": {"name": "libmandoc", "version": "1.14.6"}},
            "source": {"format": "man", "path": "/test.1"},
            "meta": {"title": "TEST", "manualSection": "1", "names": ["test"]},
            "sections": [{"id": "section-0",
                          "heading": {"content": [{"type": "text", "value": "DESCRIPTION"}]},
                          "blocks": [{"type": "paragraph", "children": []}], "children": []}]
        }
    })
}

#[test]
fn query_link_targets_require_objects_at_each_inline_depth() {
    let uri = "https://example.test/spec";
    let target = json!({"kind":"external", "uri":uri});
    let primary =
        json!({"type":"link", "target":target, "children":[{"type":"text", "value":"RFC"}]});
    for kind in ["link", "external-link-continuation"] {
        for nested in [false, true] {
            for valid in [false, true] {
                let candidate_target = if valid {
                    target.clone()
                } else {
                    json!(["external", uri])
                };
                let inline = json!({
                    "type":kind, "target":candidate_target, "children":[{"type":"text", "value":"999"}],
                });
                let inline = if nested {
                    json!({"type":"emphasis", "children":[inline]})
                } else {
                    inline
                };
                let mut query = query_fixture();
                query["document"]["sections"][0]["blocks"][0]["children"] =
                    json!([primary, {"type":"text", "value":"-"}, inline]);

                let text = serde_json::from_str::<QueryBundle>(&query.to_string());
                let value = serde_json::from_value::<QueryBundle>(query.clone());
                assert_eq!(text.is_ok(), valid, "{query}");
                assert_eq!(value.is_ok(), valid, "{query}");
                if valid {
                    assert_eq!(serde_json::to_value(text.unwrap()).unwrap(), query);
                    assert_eq!(serde_json::to_value(value.unwrap()).unwrap(), query);
                }
            }
        }
    }
}
