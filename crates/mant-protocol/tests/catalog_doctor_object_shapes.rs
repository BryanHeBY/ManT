use mant_ir::{DocumentAddress, MarkdownOrigin};
use mant_protocol::{
    CatalogCoverage, DoctorCheckStatus, DoctorEnvironment, DoctorOutcome, DoctorReport,
    DoctorSummary, DocumentCatalog, DocumentSummary,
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
fn catalog_objects_and_address_owners_match_wire_schema() {
    #[cfg(feature = "schema")]
    for schema in [
        schemars::schema_for!(CatalogCoverage),
        schemars::schema_for!(DocumentSummary),
    ] {
        assert_eq!(serde_json::to_value(schema).unwrap()["type"], "object");
    }
    let origin = json!({"kind":"documents"});
    let address = json!({"kind":"markdown","path":"bbwire","origin":origin});
    let row = json!({"address":address});
    let coverage = json!({"scopeTotal":2,"manualSections":["1"],"markdownSources":[],"personalDocuments":true});
    check::<MarkdownOrigin>(&origin, &json!(["documents"]));
    check::<DocumentAddress>(&address, &json!(["markdown", "bbwire", origin]));
    check::<DocumentSummary>(&row, &json!([address]));
    check::<CatalogCoverage>(&coverage, &json!([2, ["1"], [], true]));
    let catalog = json!({"schema":"mant.catalog/v0.14","query":{"pattern":"bbwire","syntax":"literal","case":"insensitive","limit":10000,"offset":0},"coverage":coverage,"total":1,"returned":1,"offset":0,"truncated":false,"documents":[row]});
    let mut invalid = catalog.clone();
    invalid["documents"][0]["address"] = json!(["markdown", "bbwire", origin]);
    check::<DocumentCatalog>(&catalog, &invalid);
    invalid = catalog.clone();
    invalid["coverage"] = json!([2, ["1"], [], true]);
    check::<DocumentCatalog>(&catalog, &invalid);
}

#[test]
fn doctor_values_follow_published_objects_and_strings() {
    let environment =
        json!({"os":"linux","arch":"x86_64","manualRoots":["/usr/share/man"],"tldrRoots":[]});
    let summary = json!({"ok":1,"info":0,"warnings":0,"errors":0});
    let report = json!({"schema":"mant.doctor/v1","producer":{"name":"mant","version":"0.14.1"},"outcome":"healthy","environment":environment,"checks":[{"code":"runtime.platform","status":"ok","message":"available"}],"summary":summary});
    check::<DoctorReport>(
        &report,
        &json!(["mant.doctor/v1",{"name":"mant","version":"0.14.1"},"healthy",environment,[{"code":"runtime.platform","status":"ok","message":"available"}],summary]),
    );
    check::<DoctorOutcome>(&json!("healthy"), &json!({"healthy":null}));
    check::<DoctorCheckStatus>(&json!("ok"), &json!({"ok":null}));
    check::<DoctorEnvironment>(
        &environment,
        &json!([
            "linux",
            "x86_64",
            null,
            null,
            null,
            null,
            ["/usr/share/man"],
            []
        ]),
    );
    check::<DoctorSummary>(&summary, &json!([1, 0, 0, 0]));
    let mut invalid = report.clone();
    invalid["environment"] = json!([
        "linux",
        "x86_64",
        null,
        null,
        null,
        null,
        ["/usr/share/man"],
        []
    ]);
    check::<DoctorReport>(&report, &invalid);
    invalid = report.clone();
    invalid["summary"] = json!([1, 0, 0, 0]);
    check::<DoctorReport>(&report, &invalid);
    invalid = report.clone();
    invalid["checks"][0]["status"] = json!({"ok":null});
    check::<DoctorReport>(&report, &invalid);
}
