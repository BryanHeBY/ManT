//! Bounded native request decoding; no query execution or output policy.
use crate::{arguments::QuerySource, error::Failure, json_boundary};
use mant_protocol::{QueryRequest, RequestSchema, ScopeQueryRequest, ScopeRequestSchema};
use std::io::Read;
pub(super) const MAX_REQUEST_BYTES: u64 = 64 * 1024;

pub(super) fn read_query_request(
    source: QuerySource,
    input: &mut dyn Read,
) -> Result<QueryRequest, Failure> {
    match source {
        QuerySource::Arguments(request) => return Ok(request),
        QuerySource::StdinJson => {}
        QuerySource::InputStdin { .. } => {
            unreachable!("direct stdin input is consumed before protocol request decoding");
        }
        QuerySource::ScopeArguments { .. } => {
            unreachable!("scope requests are consumed before single-document decoding");
        }
    }

    let request = read_utf8_input(input, MAX_REQUEST_BYTES, "request JSON")?;
    serde_json::from_str(&request)
        .map_err(|error| Failure::usage(format!("invalid query request JSON: {error}")))
}

pub(super) enum NativeRequest {
    Query(QueryRequest),
    Scope(ScopeQueryRequest),
}

pub(super) fn read_native_request(input: &mut dyn Read) -> Result<NativeRequest, Failure> {
    let request = read_utf8_input(input, MAX_REQUEST_BYTES, "request JSON")?;
    let value = match serde_json::from_str::<serde_json::Value>(&request) {
        Ok(value) => value,
        Err(error) if error.to_string().contains("recursion limit exceeded") => {
            if let Some(schema) = json_boundary::top_level_string(request.as_bytes(), "schema")
                && !matches!(schema.as_str(), RequestSchema::ID | ScopeRequestSchema::ID)
            {
                return Err(unsupported_request_schema(&schema));
            }
            return Err(Failure::usage(format!("invalid request JSON: {error}")));
        }
        Err(error) => return Err(Failure::usage(format!("invalid request JSON: {error}"))),
    };
    // Inspect the discriminator without passing the buffered object to the
    // typed decoder: Value has already collapsed any duplicate member names.
    match value.get("schema").and_then(serde_json::Value::as_str) {
        Some(RequestSchema::ID) => serde_json::from_str(&request)
            .map(NativeRequest::Query)
            .map_err(|error| Failure::usage(format!("invalid query request JSON: {error}"))),
        Some(ScopeRequestSchema::ID) => serde_json::from_str(&request)
            .map(NativeRequest::Scope)
            .map_err(|error| Failure::usage(format!("invalid scope request JSON: {error}"))),
        Some(schema) => Err(unsupported_request_schema(schema)),
        None => Err(Failure::usage(
            "request JSON requires a schema discriminator",
        )),
    }
}

fn unsupported_request_schema(schema: &str) -> Failure {
    Failure::usage(format!(
        "unsupported request schema '{schema}'; expected '{}' or '{}'",
        RequestSchema::ID,
        ScopeRequestSchema::ID
    ))
}

pub(super) fn read_utf8_input(
    input: &mut dyn Read,
    limit: u64,
    label: &str,
) -> Result<String, Failure> {
    let bytes = read_input_bytes(input, limit, label)?;
    String::from_utf8(bytes).map_err(|_| Failure::usage(format!("{label} must be UTF-8")))
}

pub(super) fn read_input_bytes(
    input: &mut dyn Read,
    limit: u64,
    label: &str,
) -> Result<Vec<u8>, Failure> {
    let mut bytes = Vec::new();
    input
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| Failure::usage(format!("cannot read {label}: {error}")))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(Failure::usage(format!(
            "{label} exceeds the {limit}-byte limit"
        )));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::{NativeRequest, read_native_request};

    #[test]
    fn native_json_dispatch_rejects_duplicate_members_before_queries_run() {
        for request in [
            r#"{"schema":"mant.request/v0.14","input":{"kind":"file","path":false,"path":"local.md","format":"markdown"},"view":{"kind":"full"}}"#,
            r#"{"schema":"mant.request/v0.14","input":{"kind":"file","path":"local.md","pa\u0074h":"local.md","format":"markdown"},"view":{"kind":"full"}}"#,
            r#"{"schema":"mant.request/v0.14","schema":"mant.request/v0.14","input":{"kind":"file","path":"local.md","format":"markdown"},"view":{"kind":"full"}}"#,
            r#"{"schema":"mant.scope-request/v0.14","scope":{"documents":[{"selector":"local","selector":"local"}]},"view":{"kind":"search","pattern":"word"}}"#,
        ] {
            assert!(
                read_native_request(&mut request.as_bytes()).is_err(),
                "duplicate members accepted: {request}"
            );
        }
    }

    #[test]
    fn native_json_dispatch_applies_the_protocol_wire_shapes() {
        for request in [
            r#"{"schema":"mant.request/v0.14","input":{"kind":"file","path":"local.md","format":{"markdown":null}},"view":{"kind":"full"}}"#,
            r#"{"schema":"mant.scope-request/v0.14","scope":{"documents":[["local",null,null]]},"view":{"kind":"search","pattern":"word"}}"#,
        ] {
            assert!(read_native_request(&mut request.as_bytes()).is_err());
        }
        let query = r#"{"schema":"mant.request/v0.14","input":{"kind":"file","path":"local.md","format":"markdown"},"view":{"kind":"outline","root":null}}"#;
        assert!(matches!(
            read_native_request(&mut query.as_bytes()),
            Ok(NativeRequest::Query(_))
        ));
        let scope = r#"{"schema":"mant.scope-request/v0.14","scope":{"documents":[{"selector":"local"}]},"view":{"kind":"search","pattern":"word"}}"#;
        assert!(matches!(
            read_native_request(&mut scope.as_bytes()),
            Ok(NativeRequest::Scope(_))
        ));
    }
}
