use mant_ir::{
    DocumentSource, EntryContentSlice, EntryForm, EntryNameBinding, EntryNameEvidence, Inline,
    LayoutHint, ListKind, NameCase, SourceFormat, TextRange,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn check<T: DeserializeOwned>(value: Value, valid: bool) {
    assert_eq!(
        serde_json::from_str::<T>(&value.to_string()).is_ok(),
        valid,
        "{value}"
    );
    assert_eq!(
        serde_json::from_value::<T>(value.clone()).is_ok(),
        valid,
        "{value}"
    );
}

#[test]
fn inline_and_list_kind_are_tagged_objects() {
    check::<Inline>(json!({"type":"text", "value":"NAME"}), true);
    check::<Inline>(json!(["text", "NAME"]), false);
    check::<ListKind>(json!({"kind":"ordered", "start":1}), true);
    check::<ListKind>(json!(["ordered", 1]), false);
}

#[test]
fn source_identity_and_ranges_require_objects() {
    check::<DocumentSource>(json!({"format":"mdoc", "path":null}), true);
    check::<DocumentSource>(json!(["mdoc", null]), false);
    check::<TextRange>(json!({"start":0,"end":1}), true);
    check::<TextRange>(json!([0, 1]), false);
}

#[test]
fn layout_hint_requires_an_object() {
    for value in [json!([]), json!([1]), json!([1, 2, 3])] {
        check::<LayoutHint>(value, false);
    }
    check::<LayoutHint>(json!({}), true);
    check::<LayoutHint>(json!({"indentColumns": -1}), true);
}

#[test]
fn source_and_name_policies_require_strings() {
    for (name, object) in [
        ("man", json!({"man": null})),
        ("mdoc", json!({"mdoc": null})),
        ("markdown", json!({"markdown": null})),
    ] {
        check::<SourceFormat>(json!(name), true);
        check::<SourceFormat>(object, false);
    }
    for name in ["sensitive", "insensitive"] {
        check::<NameCase>(json!(name), true);
        check::<NameCase>(json!({name: null}), false);
    }
    for name in ["native-markup", "lexical", "declared"] {
        check::<EntryNameEvidence>(json!(name), true);
        check::<EntryNameEvidence>(json!({name: null}), false);
    }
}

#[test]
fn semantic_name_owners_require_objects() {
    let root = json!({"kind":"term", "index":0});
    let slice = json!({"root":root, "path":[], "bytes":{"start":0,"end":1}});
    let form = json!({"parts":[slice]});
    let binding = json!({"name":0,"occurrences":[form],"evidence":"lexical"});
    check::<EntryContentSlice>(slice, true);
    check::<EntryForm>(form.clone(), true);
    check::<EntryNameBinding>(binding, true);
    check::<EntryContentSlice>(
        json!([{"kind":"term","index":0},[],{"start":0,"end":1}]),
        false,
    );
    check::<EntryForm>(
        json!([[{"root":{"kind":"term","index":0},"path":[]}]]),
        false,
    );
    check::<EntryNameBinding>(json!([0, [form], "lexical"]), false);
    check::<EntryContentSlice>(
        json!({"root":{"kind":"term","index":0},"path":[],"bytes":[0,1]}),
        false,
    );
    check::<EntryContentSlice>(json!({"root":["term",0],"path":[]}), false);
}
