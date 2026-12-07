use mant_protocol::{
    EvidenceBasis, EvidenceCount, EvidenceCounts, ExplanationContentRange, QueryExplanation,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn check<T: DeserializeOwned>(valid: &Value, invalid: &Value) {
    for (input, expected) in [(valid, true), (invalid, false)] {
        assert_eq!(
            serde_json::from_str::<T>(&input.to_string()).is_ok(),
            expected,
            "{input}"
        );
        assert_eq!(
            serde_json::from_value::<T>(input.clone()).is_ok(),
            expected,
            "{input}"
        );
    }
}

#[test]
fn evidence_types_follow_their_object_schemas() {
    #[cfg(feature = "schema")]
    for schema in [
        schemars::schema_for!(EvidenceCount),
        schemars::schema_for!(EvidenceCounts),
    ] {
        let schema = serde_json::to_value(schema).unwrap();
        assert_eq!(schema["type"], "object");
    }
    let count = json!({"total":1,"returned":1});
    let counts = json!({"directEntry":count,"relatedEntry":{"total":0,"returned":0},"entryMention":{"total":0,"returned":0},"contextMention":{"total":1,"returned":1}});
    check::<EvidenceCount>(&count, &json!([1, 1]));
    check::<EvidenceCounts>(
        &counts,
        &json!([count,{"total":0,"returned":0},{"total":0,"returned":0},{"total":1,"returned":1}]),
    );
    check::<EvidenceBasis>(&json!({"kind":"name","matches":[]}), &json!(["name", []]));
    check::<ExplanationContentRange>(
        &json!({"kind":"block-text","path":[],"startChar":4,"endChar":10}),
        &json!(["block-text", [], 4, 10]),
    );
    check::<ExplanationContentRange>(
        &json!({"kind":"definition-term","path":[],"itemIndex":0,"termIndex":0,"startChar":0,"endChar":1}),
        &json!(["definition-term", [], 0, 0, 0, 1]),
    );
}

#[test]
fn explanation_response_rejects_positional_evidence_objects() {
    let valid: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/explanation-v0.15.json"
    ))
    .unwrap();
    let mut invalid = valid.clone();
    invalid["counts"] = json!([{"total":1,"returned":1},{"total":0,"returned":0},{"total":0,"returned":0},{"total":1,"returned":1}]);
    check::<QueryExplanation>(&valid, &invalid);
    invalid = valid.clone();
    invalid["counts"]["directEntry"] = json!([1, 1]);
    check::<QueryExplanation>(&valid, &invalid);
    invalid = valid.clone();
    invalid["evidence"][0]["bases"][0] =
        json!(["name", valid["evidence"][0]["bases"][0]["matches"]]);
    check::<QueryExplanation>(&valid, &invalid);
    invalid = valid.clone();
    invalid["evidence"][1]["previews"][0]["contentRanges"][0] = json!(["block-text", [], 4, 10]);
    check::<QueryExplanation>(&valid, &invalid);
}
