//! Shape restrictions at the native request boundary, not semantic validation.

use std::{fmt, marker::PhantomData};

use serde::{
    Deserialize, Deserializer,
    de::{self, Visitor, value},
};

pub(crate) fn object<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    // Use a map-only visitor, including when a buffered deserializer implements
    // deserialize_map by forwarding to deserialize_any.
    struct Object<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for Object<T> {
        type Value = T;
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a request object")
        }
        fn visit_map<M: de::MapAccess<'de>>(self, map: M) -> Result<T, M::Error> {
            T::deserialize(value::MapAccessDeserializer::new(map))
        }
    }
    deserializer.deserialize_map(Object(PhantomData))
}

pub(crate) fn string<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    struct StringTag<T>(PhantomData<T>);
    impl<'de, T: Deserialize<'de>> Visitor<'de> for StringTag<T> {
        type Value = T;
        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a request enum string")
        }
        fn visit_str<E: de::Error>(self, tag: &str) -> Result<T, E> {
            T::deserialize(value::StrDeserializer::new(tag))
        }
    }
    deserializer.deserialize_str(StringTag(PhantomData))
}

#[derive(Deserialize)]
#[serde(transparent)]
struct ObjectItem<T>(
    #[serde(
        deserialize_with = "object",
        bound(deserialize = "T: Deserialize<'de>")
    )]
    T,
);

#[derive(Deserialize)]
#[serde(transparent)]
struct StringItem<T>(
    #[serde(
        deserialize_with = "string",
        bound(deserialize = "T: Deserialize<'de>")
    )]
    T,
);

pub(crate) fn optional_object<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Option<T>, D::Error> {
    Ok(Option::<ObjectItem<T>>::deserialize(deserializer)?.map(|item| item.0))
}

pub(crate) fn objects<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<ObjectItem<T>>::deserialize(deserializer)?
        .into_iter()
        .map(|item| item.0)
        .collect())
}

pub(crate) fn strings<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> Result<Vec<T>, D::Error> {
    Ok(Vec::<StringItem<T>>::deserialize(deserializer)?
        .into_iter()
        .map(|item| item.0)
        .collect())
}

// Both public envelopes have the same three-field wire policy. Keep the wire
// field names/types provided by the declaration site, while rejecting sequence
// forms before the regular derived field, default, and unknown-key handling.
macro_rules! request_object {
    ($request:ident, $schema:ty, $body:ident : $body_type:ty, $view:ty) => {
        impl<'de> serde::Deserialize<'de> for $request {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[derive(serde::Deserialize)]
                #[serde(rename_all = "camelCase", deny_unknown_fields)]
                struct Wire {
                    #[serde(deserialize_with = "crate::request_wire::string")]
                    schema: $schema,
                    #[serde(deserialize_with = "crate::request_wire::object")]
                    $body: $body_type,
                    #[serde(deserialize_with = "crate::request_wire::object")]
                    view: $view,
                }
                let wire: Wire = crate::request_wire::object(deserializer)?;
                Ok(Self {
                    schema: wire.schema,
                    $body: wire.$body,
                    view: wire.view,
                })
            }
        }
    };
}
pub(crate) use request_object;

// Decode the published object shape while retaining the derived field policy.
macro_rules! response_object {
    ($type:ident, $remote:literal, [$($option:ident),*], {
        $($(#[$field_attr:meta])* $field:ident : $field_type:ty),* $(,)?
    }) => {
        impl<'de> serde::Deserialize<'de> for $type {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                #[derive(serde::Deserialize)]
                #[serde(remote = $remote, rename_all = "camelCase", $($option,)*)]
                struct Wire {
                    $($(#[$field_attr])* $field: $field_type,)*
                }
                struct ObjectVisitor;
                impl<'de> serde::de::Visitor<'de> for ObjectVisitor {
                    type Value = $type;
                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        formatter.write_str("an object")
                    }
                    fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
                        Wire::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    }
                }
                deserializer.deserialize_map(ObjectVisitor)
            }
        }
    };
}
pub(crate) use response_object;

#[cfg(test)]
mod tests {
    use crate::{QueryRequest, ScopeQueryRequest};
    use serde::de::DeserializeOwned;
    use serde_json::{Value, json};

    fn rejects<T: DeserializeOwned>(value: &Value) {
        assert!(
            serde_json::from_str::<T>(&value.to_string()).is_err(),
            "{value}"
        );
        assert!(
            serde_json::from_value::<T>(value.clone()).is_err(),
            "{value}"
        );
    }

    fn accepts<T: DeserializeOwned>(value: &Value) {
        assert!(
            serde_json::from_str::<T>(&value.to_string()).is_ok(),
            "{value}"
        );
        assert!(
            serde_json::from_value::<T>(value.clone()).is_ok(),
            "{value}"
        );
    }

    #[test]
    fn query_request_requires_objects_and_enum_strings_but_keeps_real_arrays_and_null() {
        let valid = json!({
            "schema": "mant.request/v0.14",
            "input": {"kind": "file", "path": "local.md", "format": "markdown"},
            "view": {"kind": "full"},
        });
        accepts::<QueryRequest>(&valid);
        rejects::<QueryRequest>(&json!([valid["schema"], valid["input"], valid["view"]]));

        for (pointer, invalid) in [
            ("/schema", json!({"mant.request/v0.14": null})),
            ("/input", json!(["file", "local.md", "markdown"])),
            ("/input/format", json!({"markdown": null})),
            ("/input/kind", json!({"file": null})),
            ("/view", json!(["full"])),
            ("/view", json!({"kind": "outline", "root": []})),
            (
                "/view",
                json!({"kind": "outline", "entries": {"all": null}}),
            ),
            ("/view", json!({"kind": "outline", "references": []})),
            (
                "/view",
                json!({"kind": "outline", "references": {"mode": {"summary": null}}}),
            ),
            (
                "/view",
                json!({"kind": "outline", "references": {"targetTypes": [{"document": null}]}}),
            ),
            (
                "/view",
                json!({"kind": "excerpt", "selectors": [["path", "root"]]}),
            ),
            (
                "/view",
                json!({"kind": "explain", "entry": "word", "options": [50, 0, 10]}),
            ),
            (
                "/view",
                json!({"kind": "search", "pattern": "word", "syntax": {"literal": null}}),
            ),
            (
                "/view",
                json!({"kind": "search", "pattern": "word", "case": {"insensitive": null}}),
            ),
            (
                "/view",
                json!({"kind": "search", "pattern": "word", "scope": {"visible": null}}),
            ),
            ("/view", json!({"kind": "full", "unknown": false})),
            (
                "/view",
                json!({"kind": "outline", "entries": {"kind": "kinds", "kinds": ["command"]}}),
            ),
            (
                "/view",
                json!({"kind": "outline", "entries": {"kind": "kinds", "kinds": [{"kind":"parameter","parameterKind":{"option":null}}]}}),
            ),
        ] {
            let mut request = valid.clone();
            *request.pointer_mut(pointer).unwrap() = invalid;
            rejects::<QueryRequest>(&request);
        }

        for view in [
            json!({"kind": "outline", "root": null, "references": {"targetTypes": []}}),
            json!({"kind": "outline", "entries": {"kind": "kinds", "kinds": [
                {"kind": "environment-variable"},
                {"kind": "parameter", "parameterKind": "option"}
            ]}}),
            json!({"kind": "outline", "root": {"kind": "path", "path": "root"}, "references": {"mode": "summary", "targetTypes": ["document", "manual"]}}),
            json!({"kind": "excerpt", "selectors": [{"kind": "path", "path": "root"}]}),
            json!({"kind": "explain", "entry": "word", "options": {}}),
            json!({"kind": "search", "pattern": "word", "syntax": "literal", "case": "insensitive", "scope": "visible"}),
        ] {
            let mut request = valid.clone();
            request["view"] = view;
            accepts::<QueryRequest>(&request);
        }
    }

    #[test]
    fn scope_request_keeps_nested_field_names_defaults_and_option_null() {
        let valid = json!({
            "schema": "mant.scope-request/v0.14",
            "scope": {"documents": [{"selector": "local", "source": null, "manualSection": null}],
                      "traversal": {"followLinks": true, "maxDepth": null}},
            "view": {"kind": "search", "pattern": "word"},
        });
        accepts::<ScopeQueryRequest>(&valid);
        rejects::<ScopeQueryRequest>(&json!([valid["schema"], valid["scope"], valid["view"]]));
        for (pointer, invalid) in [
            ("/schema", json!({"mant.scope-request/v0.14": null})),
            ("/scope", json!([[{"selector": "local"}]])),
            ("/scope/documents", json!(["local"])),
            ("/scope/documents/0", json!(["local", null, null])),
            ("/scope/traversal", json!([true, 8, 64])),
            ("/view", json!(["search", "word"])),
            (
                "/view",
                json!({"kind": "search", "pattern": "word", "syntax": {"literal": null}}),
            ),
            (
                "/view",
                json!({"kind": "search", "pattern": "word", "case": {"insensitive": null}}),
            ),
            (
                "/view",
                json!({"kind": "search", "pattern": "word", "scope": {"visible": null}}),
            ),
            (
                "/view",
                json!({"kind": "explain", "entry": "word", "options": [50, 0, 10]}),
            ),
        ] {
            let mut request = valid.clone();
            *request.pointer_mut(pointer).unwrap() = invalid;
            rejects::<ScopeQueryRequest>(&request);
        }
        let mut minimal = valid;
        minimal["scope"]
            .as_object_mut()
            .unwrap()
            .remove("traversal");
        minimal["view"] = json!({"kind": "explain", "entry": "word"});
        accepts::<ScopeQueryRequest>(&minimal);
    }
}
