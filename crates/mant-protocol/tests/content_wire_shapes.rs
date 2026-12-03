use mant_ir::{ContentBlockStep, ContentReveal};
use mant_protocol::{
    ExplanationContent, QueryExplanation, QueryOutline, TldrCacheAction, TldrCacheUpdate,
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
fn content_coordinates_and_explanation_body_are_tagged_objects() {
    let outline: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/rooted-outline-v0.14.json"
    ))
    .unwrap();
    let owner = &outline["nodes"][0]["children"][0]["owner"];
    check::<ContentReveal>(owner, &json!(["owner",[1],[{"kind":"block","index":0}],0]));
    check::<ContentBlockStep>(&owner["blocks"][0], &json!(["block", 0]));
    let mut invalid = outline.clone();
    invalid["nodes"][0]["children"][0]["owner"] =
        json!(["owner",[1],[{"kind":"block","index":0}],0]);
    check::<QueryOutline>(&outline, &invalid);
    invalid = outline.clone();
    invalid["nodes"][0]["children"][0]["owner"]["blocks"][0] = json!(["block", 0]);
    check::<QueryOutline>(&outline, &invalid);
    let explanation: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/explanation-v0.15.json"
    ))
    .unwrap();
    let content = &explanation["evidence"][1]["content"];
    check::<ExplanationContent>(content, &json!(["block", content["block"]]));
    let mut invalid = explanation.clone();
    invalid["evidence"][1]["content"] = json!(["block", content["block"]]);
    check::<QueryExplanation>(&explanation, &invalid);
}

#[test]
fn cache_action_is_a_string_in_the_update_result() {
    check::<TldrCacheAction>(&json!("cloned"), &json!({"cloned":null}));
    let valid = json!({"schema":"mant.tldr-update/v1","action":"cloned"});
    let mut invalid = valid.clone();
    invalid["action"] = json!({"cloned":null});
    check::<TldrCacheUpdate>(&valid, &invalid);
}
