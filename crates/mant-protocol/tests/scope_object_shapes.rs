use mant_protocol::{
    DocumentScope, ResolvedDocumentScope, ScopeQueryResponse, ScopeQueryResult, ScopedDocument,
    ScopedExplanationEvidence,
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
fn scoped_explanation_evidence_requires_an_object() {
    let explanation: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/explanation-v0.15.json"
    ))
    .unwrap();
    let evidence = &explanation["evidence"][0];
    check::<ScopedExplanationEvidence>(
        &json!({"documentIndex":0,"evidence":evidence}),
        &json!([0, evidence]),
    );
}

#[test]
fn scope_graph_and_response_require_objects() {
    #[cfg(feature = "schema")]
    for schema in [
        schemars::schema_for!(DocumentScope),
        schemars::schema_for!(ScopedDocument),
        schemars::schema_for!(ResolvedDocumentScope),
        schemars::schema_for!(ScopeQueryResponse),
    ] {
        assert_eq!(serde_json::to_value(schema).unwrap()["type"], "object");
    }
    let valid: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/scope-search-v0.15.json"
    ))
    .unwrap();
    let scope = &valid["scope"];
    let query = &scope["query"];
    let document = &scope["documents"][0];
    let result = &valid["result"];
    let bad_query = json!([query["documents"], query["traversal"]]);
    let bad_document = json!([document["address"], 0, [0]]);
    let bad_scope = json!([query, scope["documents"], []]);
    let bad_result = json!(["search", result["search"]]);
    check::<DocumentScope>(query, &bad_query);
    check::<ScopedDocument>(document, &bad_document);
    check::<ResolvedDocumentScope>(scope, &bad_scope);
    check::<ScopeQueryResult>(result, &bad_result);
    check::<ScopeQueryResponse>(&valid, &json!([valid["schema"], scope, result]));
    for (path, replacement) in [
        ("query", bad_query),
        ("document", bad_document),
        ("scope", bad_scope),
        ("result", bad_result),
    ] {
        let mut invalid = valid.clone();
        match path {
            "query" => invalid["scope"]["query"] = replacement,
            "document" => invalid["scope"]["documents"][0] = replacement,
            "scope" => invalid["scope"] = replacement,
            _ => invalid["result"] = replacement,
        }
        check::<ScopeQueryResponse>(&valid, &invalid);
    }
}
