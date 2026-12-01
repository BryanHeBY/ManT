//! Character-device page offsets projected as reading row geometry.
use libmandoc_rs::{RenderFormat, Renderer};
use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;
use serde::Deserialize;

const WIDTH: usize = 78;
const BODY_GUTTER: usize = 5;

#[derive(Deserialize)]
struct Case {
    id: String,
    source: String,
    native_rows: Vec<String>,
}

#[test]
fn page_offset_preserves_native_rows_and_query_roundtrip() {
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("native_page_offset/cases.json")).unwrap();
    super::case_failures::verify_cases(
        cases,
        |case| &case.id,
        |case| {
            // The pinned native device includes its five-cell base margin.
            // The reading viewport excludes that furniture, not source offsets.
            for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
                let native = Renderer::new(format)
                    .with_width(WIDTH)
                    .render_bytes("page-offset.1", case.source.as_bytes())
                    .unwrap();
                let (_, tail) = native
                    .output
                    .split_once("T\x08TE\x08ES\x08ST\x08T\n")
                    .unwrap();
                let rows: Vec<_> = tail.lines().collect();
                let [body @ .., "", _footer] = rows.as_slice() else {
                    panic!("missing native footer boundary: {:?}", native.output);
                };
                assert_eq!(*body, case.native_rows, "{format:?}");
            }
            let content = mant_loader::load_roff_bytes(case.source.as_bytes()).unwrap();
            let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
            let restored: ResolvedContent =
                serde_json::from_str::<QueryBundle>(&json).unwrap().into();
            assert_eq!(content, restored);
            let expected: Vec<_> = case
                .native_rows
                .iter()
                .map(|row| {
                    let indent = row.bytes().take_while(|byte| *byte == b' ').count();
                    &row[indent.min(BODY_GUTTER)..]
                })
                .collect();
            for content in [&content, &restored] {
                let rendered = mant_render::render_query_man_at_width(content, WIDTH - BODY_GUTTER);
                let (_, body) = rendered.split_once("TEST\n").unwrap();
                assert_eq!(body.lines().collect::<Vec<_>>(), expected);
            }
        },
    );
}
