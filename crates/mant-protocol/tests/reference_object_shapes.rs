use mant_protocol::{
    QueryOutline, ReferenceCount, ReferenceCoverage, ReferenceCoverageStatus, ReferenceInventory,
    ReferencePage, ReferenceProjection,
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
fn reference_values_follow_published_object_shapes() {
    #[cfg(feature = "schema")]
    for schema in [
        schemars::schema_for!(ReferenceProjection),
        schemars::schema_for!(ReferenceInventory),
        schemars::schema_for!(ReferenceCoverage),
        schemars::schema_for!(ReferencePage),
    ] {
        assert_eq!(serde_json::to_value(schema).unwrap()["type"], "object");
    }
    let valid: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/rooted-outline-v0.14.json"
    ))
    .unwrap();
    let inventory = &valid["references"];
    check::<ReferenceProjection>(
        &inventory["policy"],
        &json!(["summary", ["document", "manual"], 0, 100]),
    );
    check::<ReferenceCoverageStatus>(&inventory["coverage"]["status"], &json!(["not-scanned"]));
    check::<ReferenceCoverage>(&inventory["coverage"], &json!([0,0,{"kind":"not-scanned"}]));
    check::<ReferenceCount>(
        &inventory["occurrences"],
        &json!(["unknown", "not-scanned"]),
    );
    check::<ReferencePage>(&inventory["page"], &json!([0, 0, null, null]));
    check::<ReferenceInventory>(
        inventory,
        &json!([
            inventory["policy"],
            inventory["coverage"],
            null,
            inventory["occurrences"],
            inventory["targets"],
            inventory["page"],
            []
        ]),
    );
    let default_policy = json!({});
    check::<ReferenceProjection>(&default_policy, &json!([]));
}

#[test]
fn rooted_outline_rejects_each_positional_reference_value() {
    let valid: Value = serde_json::from_str(include_str!(
        "../../../tests/contracts/rooted-outline-v0.14.json"
    ))
    .unwrap();
    for (field, invalid) in [
        ("policy", json!(["summary", ["document", "manual"], 0, 100])),
        ("coverage", json!([0,0,{"kind":"not-scanned"}])),
        ("occurrences", json!(["unknown", "not-scanned"])),
        ("page", json!([0, 0, null, null])),
    ] {
        let mut mutated = valid.clone();
        mutated["references"][field] = invalid;
        check::<QueryOutline>(&valid, &mutated);
    }
}
