use mant_protocol::{
    EntryProjection, OutlineNodeReference, OutlineReference, OutlineTrail, QueryExplanation,
    QueryOutline,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn check<T: DeserializeOwned>(valid: &Value, invalid: &Value) {
    for (value, expected) in [(valid, true), (invalid, false)] {
        assert_eq!(
            serde_json::from_str::<T>(&value.to_string()).is_ok(),
            expected,
            "{value}"
        );
        assert_eq!(
            serde_json::from_value::<T>(value.clone()).is_ok(),
            expected,
            "{value}"
        );
    }
}

#[test]
fn outline_types_require_published_objects() {
    for schema in [
        schemars::schema_for!(OutlineTrail),
        schemars::schema_for!(OutlineReference),
    ] {
        assert_eq!(serde_json::to_value(schema).unwrap()["type"], "object");
    }
    let node = json!({"kind":"document-section","path":"2","id":"options","title":"OPTIONS"});
    let ancestor = json!({"path":"2","id":"options","title":"OPTIONS"});
    let trail = json!({"ancestors":[ancestor], "node":node});
    check::<EntryProjection>(&json!({"kind":"all"}), &json!(["all"]));
    check::<OutlineReference>(&ancestor, &json!(["2", "options", "OPTIONS"]));
    check::<OutlineNodeReference>(
        &node,
        &json!(["document-section", "2", "options", "OPTIONS"]),
    );
    check::<OutlineTrail>(&trail, &json!([[ancestor], node]));
}

#[test]
fn outline_and_explanation_reject_positional_nodes() {
    let outline: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/rooted-outline-v0.14.json"
    ))
    .unwrap();
    let mut invalid = outline.clone();
    invalid["entries"] = json!(["kinds",[{"kind":"parameter","parameterKind":"option"}]]);
    check::<QueryOutline>(&outline, &invalid);
    let explanation: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/explanation-v0.15.json"
    ))
    .unwrap();
    let mut invalid = explanation.clone();
    let node = explanation["evidence"][1]["outline"]["node"].clone();
    invalid["evidence"][1]["outline"] = json!([[], node]);
    check::<QueryExplanation>(&explanation, &invalid);
    invalid = explanation.clone();
    invalid["evidence"][1]["outline"]["node"] =
        json!(["document-root", "root", "document-overview", "Overview"]);
    check::<QueryExplanation>(&explanation, &invalid);
}
