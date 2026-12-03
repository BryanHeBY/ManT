use mant_protocol::{
    CatalogSchema, DoctorSchema, DocumentSchema, Engine, ExcerptSchema, ExplanationSchema,
    MarkdownSchema, OutlineSchema, Producer, QuerySchema, RequestSchema, ScopeQuerySchema,
    ScopeRequestSchema, SearchSchema, TldrCacheUpdateSchema,
};
use serde::de::DeserializeOwned;
use serde_json::json;

fn check_marker<T: DeserializeOwned>(id: &str) {
    let valid = json!(id);
    let invalid = json!({id: null});
    assert!(serde_json::from_str::<T>(&valid.to_string()).is_ok());
    assert!(serde_json::from_value::<T>(valid).is_ok());
    assert!(serde_json::from_str::<T>(&invalid.to_string()).is_err());
    assert!(serde_json::from_value::<T>(invalid).is_err());
}

#[test]
fn producer_and_engine_require_objects() {
    for value in [json!(["test", "1"]), json!(["test", "1", null])] {
        assert!(serde_json::from_str::<Producer>(&value.to_string()).is_err());
        assert!(serde_json::from_value::<Producer>(value).is_err());
    }
    let value = json!(["parser", "1"]);
    assert!(serde_json::from_str::<Engine>(&value.to_string()).is_err());
    assert!(serde_json::from_value::<Engine>(value).is_err());
    let valid = json!({"name":"test", "version":"1", "engine":{"name":"parser", "version":"1"}});
    assert!(serde_json::from_str::<Producer>(&valid.to_string()).is_ok());
    assert!(serde_json::from_value::<Producer>(valid).is_ok());
}

#[test]
fn response_schema_markers_require_strings() {
    check_marker::<CatalogSchema>("mant.catalog/v0.14");
    check_marker::<DoctorSchema>("mant.doctor/v1");
    check_marker::<DocumentSchema>("mant.document/v0.15");
    check_marker::<ExcerptSchema>("mant.excerpt/v0.15");
    check_marker::<ExplanationSchema>("mant.explanation/v0.15");
    check_marker::<MarkdownSchema>("mant.markdown/v2");
    check_marker::<OutlineSchema>("mant.outline/v0.14");
    check_marker::<QuerySchema>("mant.query/v0.15");
    check_marker::<ScopeQuerySchema>("mant.scope-query/v0.15");
    check_marker::<SearchSchema>("mant.search/v0.14");
    check_marker::<TldrCacheUpdateSchema>("mant.tldr-update/v1");
}

#[test]
fn request_schema_markers_require_strings() {
    check_marker::<RequestSchema>("mant.request/v0.14");
    check_marker::<ScopeRequestSchema>("mant.scope-request/v0.14");
}

#[test]
fn query_and_embedded_document_enforce_wire_shapes() {
    let valid = json!({
        "schema": "mant.query/v0.15", "label": "example",
        "document": {
            "schema": "mant.document/v0.15",
            "producer": {"name": "test", "version": "0"},
            "source": {"format": "mdoc"}, "meta": {}, "sections": [],
            "blocks": [{"type": "list", "kind": {"kind": "ordered"},
                "items": [{"layout": {"markerBodyGapColumns": 3}, "blocks": []}]}]
        }
    });
    let check = |value: &serde_json::Value, accept: bool| {
        assert_eq!(
            serde_json::from_str::<mant_protocol::QueryBundle>(&value.to_string()).is_ok(),
            accept
        );
        assert_eq!(
            serde_json::from_value::<mant_protocol::QueryBundle>(value.clone()).is_ok(),
            accept
        );
    };
    check(&valid, true);
    for path in ["query", "document", "layout"] {
        let mut invalid = valid.clone();
        match path {
            "query" => invalid["schema"] = json!({"mant.query/v0.15": null}),
            "document" => invalid["document"]["schema"] = json!({"mant.document/v0.15": null}),
            _ => invalid["document"]["blocks"][0]["items"][0]["layout"] = json!([null, 3]),
        }
        check(&invalid, false);
    }
}
