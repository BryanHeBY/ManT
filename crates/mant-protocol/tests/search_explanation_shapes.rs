use mant_protocol::{
    EvidenceClass, EvidenceOrder, ExplanationFormMatch, ExplanationFormRange,
    ExplanationNameBinding, ExplanationNameMatch, ExplanationOccurrence, ExplanationOptions,
    ExplanationOutcome, ExplanationQuery, ExplanationTruncation, SearchCase, SearchContextLine,
    SearchHit, SearchLineRange, SearchMarkdownRange, SearchOccurrence, SearchQuery, SearchRender,
    SearchRenderFormat, SearchRenderMath, SearchRenderScope, SearchScope, SearchSyntax,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

fn shape<T: DeserializeOwned>(object: Value, sequence: Value) {
    for valid in [true, false] {
        let value = if valid { &object } else { &sequence };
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
}

#[test]
fn search_and_explanation_enums_are_strings() {
    shape::<SearchSyntax>(json!("literal"), json!({"literal":null}));
    shape::<SearchCase>(json!("insensitive"), json!({"insensitive":null}));
    shape::<SearchScope>(json!("visible"), json!({"visible":null}));
    shape::<SearchRenderMath>(json!("readable"), json!({"readable":null}));
    shape::<SearchRenderFormat>(json!("markdown"), json!({"markdown":null}));
    shape::<SearchRenderScope>(json!("full"), json!({"full":null}));
    shape::<ExplanationOutcome>(json!("evidence"), json!({"evidence":null}));
    shape::<EvidenceClass>(json!("direct-entry"), json!({"direct-entry":null}));
    shape::<EvidenceOrder>(
        json!("class-then-source"),
        json!({"class-then-source":null}),
    );
}

#[test]
fn search_fields_are_objects() {
    shape::<SearchQuery>(json!({"pattern":"x"}), json!(["x"]));
    shape::<SearchRender>(
        json!({"math":"readable","schema":"mant.markdown/v2","format":"markdown","scope":"full","lineBase":1,"columnBase":1,"lineCount":1}),
        json!(["readable", "mant.markdown/v2", "markdown", "full", 1, 1, 1]),
    );
    shape::<SearchLineRange>(
        json!({"line":1,"startByte":0,"endByte":1}),
        json!([1, 0, 1]),
    );
    shape::<SearchMarkdownRange>(
        json!({"startByte":0,"endByte":1,"startLine":1,"startColumn":1,"endLine":1,"endColumn":2}),
        json!([0, 1, 1, 1, 1, 2]),
    );
    shape::<SearchOccurrence>(
        json!({"matchedText":"x","markdown":{"startByte":0,"endByte":1,"startLine":1,"startColumn":1,"endLine":1,"endColumn":2},"lineRanges":[]}),
        json!(["x",{"startByte":0,"endByte":1,"startLine":1,"startColumn":1,"endLine":1,"endColumn":2},[]]),
    );
}

#[test]
fn search_hit_and_context_require_objects_through_search_response() {
    let outline =
        json!({"node":{"kind":"document-section","path":"2","id":"options","title":"OPTIONS"}});
    let occurrence = json!({"matchedText":"ANCHORBB","markdown":{"startByte":190,"endByte":198,"startLine":14,"startColumn":6,"endLine":14,"endColumn":14},"lineRanges":[{"line":14,"startByte":5,"endByte":13}]});
    let context = json!({"line":14,"text":"  1. ANCHORBB","matched":true});
    let hit = json!({"ordinal":1,"outline":outline,"occurrences":[occurrence],"occurrenceCount":1,"occurrencesTruncated":false,"nodeSource":{"line":9,"column":2},"preview":"  1. ANCHORBB","context":[context]});
    let response = json!({
        "schema":"mant.search/v0.14","label":"bbwire",
        "query":{"pattern":"ANCHORBB"},
        "render":{"math":"readable","schema":"mant.markdown/v2","format":"markdown","scope":"full","lineBase":1,"columnBase":1,"lineCount":15},
        "total":1,"returned":1,"offset":0,"truncated":false,"matches":[hit]
    });
    for (value, valid) in [
        (response.clone(), true),
        (
            {
                let mut v = response.clone();
                v["matches"][0] = json!([1,outline,[occurrence],1,false,{"line":9,"column":2},"  1. ANCHORBB",[context]]);
                v
            },
            false,
        ),
        (
            {
                let mut v = response.clone();
                v["matches"][0]["context"][0] = json!([14, "  1. ANCHORBB", true]);
                v
            },
            false,
        ),
    ] {
        assert_eq!(
            serde_json::from_str::<mant_protocol::QuerySearch>(&value.to_string()).is_ok(),
            valid
        );
        assert_eq!(
            serde_json::from_value::<mant_protocol::QuerySearch>(value).is_ok(),
            valid
        );
    }
    shape::<SearchHit>(
        hit.clone(),
        json!([1,outline,[occurrence],1,false,{"line":9,"column":2},"  1. ANCHORBB",[context]]),
    );
    shape::<SearchContextLine>(context.clone(), json!([14, "  1. ANCHORBB", true]));
    for (field, bad) in [
        ("ordinal", json!([])),
        ("outline", json!(null)),
        ("occurrences", json!({})),
        ("occurrenceCount", json!([])),
        ("occurrencesTruncated", json!([])),
        ("nodeSource", json!("invalid")),
        ("preview", json!([])),
        ("context", json!({})),
    ] {
        let mut invalid = hit.clone();
        invalid[field] = bad;
        assert!(
            serde_json::from_str::<SearchHit>(&invalid.to_string()).is_err(),
            "{field}"
        );
        assert!(
            serde_json::from_value::<SearchHit>(invalid).is_err(),
            "{field}"
        );
    }
    for (field, bad) in [
        ("line", json!([])),
        ("text", json!([])),
        ("matched", json!([])),
    ] {
        let mut invalid = context.clone();
        invalid[field] = bad;
        assert!(
            serde_json::from_str::<SearchContextLine>(&invalid.to_string()).is_err(),
            "{field}"
        );
        assert!(
            serde_json::from_value::<SearchContextLine>(invalid).is_err(),
            "{field}"
        );
    }
}

#[test]
fn explanation_fields_are_objects() {
    shape::<ExplanationOptions>(json!({}), json!([]));
    shape::<ExplanationQuery>(json!({"entry":"x"}), json!(["x", {}]));
    shape::<ExplanationTruncation>(
        json!({"candidates":false,"relations":false,"content":false}),
        json!([false, false, false]),
    );
    shape::<ExplanationOccurrence>(
        json!({"sourceOccurrenceIndex":0,"forms":[],"content":[]}),
        json!([0, [], []]),
    );
    shape::<ExplanationFormRange>(
        json!({"formIndex":0,"startChar":0,"endChar":1}),
        json!([0, 0, 1]),
    );
    shape::<ExplanationNameMatch>(json!({"name":"x","occurrences":[]}), json!(["x", []]));
    shape::<ExplanationFormMatch>(
        json!({"sourceFormIndex":0,"text":"x","occurrences":[]}),
        json!([0, "x", []]),
    );
    shape::<ExplanationNameBinding>(json!({"nameIndex":0,"occurrences":[]}), json!([0, []]));
}
