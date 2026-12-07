use mant_ir::{EntryKindCount, EntrySummary};
use mant_protocol::{
    EntryProjection, ExcerptSelection, OutlineNodeReference, OutlineReference, OutlineTrail,
    QueryExcerpt, QueryExplanation, QueryOutline,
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
fn excerpt_and_entry_summary_require_object_shapes() {
    let outline =
        json!({"node":{"kind":"document-section","path":"2","id":"options","title":"OPTIONS"}});
    let section = json!({"id":"options","heading":{"content":[{"type":"text","value":"OPTIONS"}]},"blocks":[],"children":[]});
    let selection = json!({"kind":"document-section","outline":outline,"section":section});
    let bad_selection = json!(["document-section", outline, section]);
    check::<ExcerptSelection>(&selection, &bad_selection);
    let excerpt = json!({"schema":"mant.excerpt/v0.15","label":"probe","selections":[selection]});
    let mut bad_excerpt = excerpt.clone();
    bad_excerpt["selections"][0] = bad_selection;
    check::<QueryExcerpt>(&excerpt, &bad_excerpt);
    let count = json!({"kind":{"kind":"parameter","parameterKind":"option"},"count":1});
    let summary = json!({"direct":1,"descendants":0,"forms":1,"byKind":[count]});
    check::<EntryKindCount>(
        &count,
        &json!([{"kind":"parameter","parameterKind":"option"},1]),
    );
    check::<EntrySummary>(&summary, &json!([1, 0, 1, [count]]));
    let mut outline: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/rooted-outline-v0.14.json"
    ))
    .unwrap();
    outline["nodes"][0]["entrySummary"] = summary;
    let mut invalid = outline.clone();
    invalid["nodes"][0]["entrySummary"] = json!([1, 0, 1, [count]]);
    check::<QueryOutline>(&outline, &invalid);
}

#[test]
fn entry_summary_arrays_are_rejected() {
    let count = json!({"kind":{"kind":"parameter","parameterKind":"option"},"count":1});
    check::<EntryKindCount>(
        &count,
        &json!([{"kind":"parameter","parameterKind":"option"},1]),
    );
    check::<EntrySummary>(
        &json!({"direct":1,"descendants":0,"forms":1,"byKind":[count]}),
        &json!([1, 0, 1, [count]]),
    );
}

#[test]
fn outline_types_require_published_objects() {
    #[cfg(feature = "schema")]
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
