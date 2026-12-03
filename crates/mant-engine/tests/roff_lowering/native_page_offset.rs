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
#[test]
fn page_offset_moves_table_and_equation_with_the_following_text() {
    fn column(output: &str, marker: &str) -> usize {
        let line = output
            .lines()
            .find(|line| line.contains(marker))
            .expect("visible source marker");
        line.len() - line.trim_start_matches(' ').len()
    }

    for (kind, block, marker) in [
        ("table", ".TS\nl.\nCELL\n.TE\n", "CELL"),
        ("equation", ".EQ\nXYZ\n.EN\n", "XYZ"),
    ] {
        let content = |offset| format!(".TH P 1\n.SH TEST\n{offset}{block}.br\nTAIL\n");
        let baseline = content("");
        let shifted = content(".po +3n\n");
        for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
            let native = |source: &str| {
                Renderer::new(format)
                    .with_width(WIDTH)
                    .render_bytes("page-offset.1", source.as_bytes())
                    .unwrap()
                    .output
            };
            let old = native(&baseline);
            let new = native(&shifted);
            // Native equations can use backspaces to underline their glyphs.
            let native_marker = if kind == "equation" { "X" } else { marker };
            assert_eq!(
                column(&new, native_marker),
                column(&old, native_marker) + 3,
                "{kind}/{format:?}"
            );
            assert_eq!(
                column(&new, "TAIL"),
                column(&old, "TAIL") + 3,
                "{kind}/{format:?}"
            );
        }

        let product = |source: &str| {
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            mant_render::render_query_man_at_width(&content, WIDTH - BODY_GUTTER)
        };
        let old = product(&baseline);
        let new = product(&shifted);
        assert_eq!(column(&new, marker), column(&old, marker) + 3, "{kind}");
        assert_eq!(column(&new, "TAIL"), column(&old, "TAIL") + 3, "{kind}");
    }
}

#[test]
fn left_page_offset_inside_tp_keeps_the_term_and_body_on_one_row() {
    let source = b".TH P 1\n.SH TEST\n.RS 4n\n.TP 7n\n.po -2n\nABCDE FG\nBODY\n.br\nTAIL\n.RE\n";
    for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
        let native = Renderer::new(format)
            .with_width(WIDTH)
            .render_bytes("page-offset.1", source)
            .unwrap();
        assert!(
            native
                .output
                .lines()
                .any(|row| row.contains("ABCDE FG") && row.contains("BODY")),
            "{format:?}: {:?}",
            native.output
        );
    }
    let content = mant_loader::load_roff_bytes(source).unwrap();
    let rendered = mant_render::render_query_man_at_width(&content, WIDTH - BODY_GUTTER);
    assert!(
        rendered
            .lines()
            .any(|row| row.contains("ABCDE FG") && row.contains("BODY")),
        "{rendered:?}"
    );
}

#[test]
fn relative_indent_uses_the_live_origin_until_the_device_retires_temporary_indent() {
    // Pinned pristine mandoc ASCII and UTF-8 agree: man_term.c::pre_in adds
    // to the live offset after term_newln; term_ascii.c consumes ti only
    // when a device endline really occurs. Canceling page offsets is inert.
    for (control, expected) in [
        (".ti +3n\n.in +1n", [8, 5]),
        (".po +2n\n.po\n.ti +3n\n.in +1n", [8, 5]),
        (".ti +3n\nBEFORE\n.br\n.in +1n", [5, 5]),
        (".ti +3n\n.in nope", [7, 4]),
        (".ti +3n\n.in 12n", [7, 4]),
        (".in +1n", [5, 5]),
        (".po +2n\n.ti +3n\n.in +1n", [10, 7]),
    ] {
        let source = format!(".TH P 1\n.SH TEST\n.in 9n\n{control}\nMARK\n.br\nTAIL\n");
        let columns = |output: &str, gutter| {
            ["MARK", "TAIL"].map(|marker| {
                let row = output.lines().find(|line| line.trim() == marker).unwrap();
                (row.len() - row.trim_start().len()) - gutter
            })
        };
        for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
            let native = Renderer::new(format)
                .with_width(WIDTH)
                .render_bytes("temporary-indent.1", source.as_bytes())
                .unwrap();
            assert_eq!(columns(&native.output, BODY_GUTTER), expected, "{control}");
        }
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, WIDTH - BODY_GUTTER);
        assert_eq!(columns(&rendered, 0), expected, "{control}");
    }
}

#[test]
fn mdoc_enum_continuations_keep_the_device_origin_of_their_list() {
    // Pinned mdoc_term.c::termp_it_pre sets HEAD and BODY origins from
    // the same live offset. Confirm both hard rows, then a sibling and
    // the first text after Bl's post/restore, in both character profiles.
    for (request, options, expected) in [
        ("", "", [0, 5, 0, 5, 0]),
        (".po +12u\n", "", [0, 5, 0, 5, 0]),
        (".po +3n\n", "", [3, 8, 3, 8, 3]),
        (".po +3n\n", " -offset 4n -width 5n", [7, 14, 7, 14, 3]),
    ] {
        let source = format!(
            ".Dd December 2, 2026\n.Dt P 1\n.Os\n.Sh DESCRIPTION\n{request}.Bl -enum -compact{options}\n.It\nBODY\n.br\nTAIL\n.It\nSECOND\n.br\nLAST\n.El\n.No AFTER\n"
        );
        let columns = |output: &str, gutter| {
            ["BODY", "TAIL", "SECOND", "LAST", "AFTER"].map(|marker| {
                let row = output.lines().find(|row| row.ends_with(marker)).unwrap();
                (row.len() - row.trim_start().len()) - gutter
            })
        };
        for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
            let native = Renderer::new(format)
                .with_width(WIDTH)
                .render_bytes("page-offset.1", source.as_bytes())
                .unwrap();
            assert_eq!(
                columns(&native.output, BODY_GUTTER),
                expected,
                "{request}{options}"
            );
        }
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, WIDTH - BODY_GUTTER);
        assert_eq!(
            columns(&rendered, 0),
            expected,
            "{request}{options}: {rendered:?}"
        );
    }
}

#[test]
fn mdoc_tag_and_hang_run_in_uses_the_live_body_offset() {
    // Both pinned pristine profiles agree: termp_it_pre(BODY) sets the
    // field origin, then roff_term_pre_po moves it. term_flushln respects
    // its own minimum gap on a shared row; an actual .br must still split.
    for (style, request, expected, tail) in [
        ("tag", ".po -3n\n", "     LABEL  BODY", "           TAIL"),
        ("hang", ".po -3n\n", "     LABEL BODY", "           TAIL"),
        (
            "tag",
            ".po -12u\n",
            "     LABEL   BODY",
            "             TAIL",
        ),
        (
            "hang",
            ".po -12u\n",
            "     LABEL   BODY",
            "             TAIL",
        ),
        ("tag", "", "     LABEL    BODY", "              TAIL"),
        ("hang", "", "     LABEL    BODY", "              TAIL"),
        (
            "tag",
            ".po +3n\n",
            "     LABEL       BODY",
            "                 TAIL",
        ),
        (
            "hang",
            ".po +3n\n",
            "     LABEL       BODY",
            "                 TAIL",
        ),
        (
            "tag",
            ".po -3n\n.br\n",
            "           BODY",
            "           TAIL",
        ),
        (
            "hang",
            ".po -3n\n.br\n",
            "           BODY",
            "           TAIL",
        ),
    ] {
        let source = format!(
            ".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh NAME\n.Nm P\n.Nd pagination review\n.Sh TEST\n.Bl -{style} -width 7n -offset 5n -compact\n.It LABEL\n{request}BODY\n.br\nTAIL\n.El\n.Sh NEXT\nAFTER\n"
        );
        let check = |output: &str, margin| {
            assert!(
                [expected, tail, "AFTER"]
                    .into_iter()
                    .all(|row| { output.lines().any(|line| line.get(margin..) == Some(row)) }),
                "{style} {request:?}: {output:?}"
            );
        };
        for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
            let native = Renderer::new(format)
                .with_width(WIDTH)
                .render_bytes("page-offset.1", source.as_bytes())
                .unwrap();
            check(&native.output, BODY_GUTTER);
        }
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let output = mant_render::render_query_man_at_width(&content, WIDTH - BODY_GUTTER);
        check(&output, 0);
    }
}

const ENUM_PAGE_OFFSET_CASES: [(&str, &str, &str, &str, &str); 10] = [
    (
        "0",
        "",
        "",
        "     1.   BODY\n          TAIL",
        "1.   BODY\n     TAIL",
    ),
    (
        "-12u",
        "",
        "",
        "    1.   BODY\n         TAIL",
        "1.   BODY\n    TAIL",
    ),
    (
        "-3n",
        "",
        "",
        "  1.   BODY\n       TAIL",
        "1.   BODY\n  TAIL",
    ),
    (
        "+3n",
        "",
        "",
        "        1.   BODY\n             TAIL",
        "   1.   BODY\n        TAIL",
    ),
    (
        "-3n",
        " -offset 5n",
        "",
        "       1.   BODY\n            TAIL",
        "  1.   BODY\n       TAIL",
    ),
    (
        "-3n",
        "",
        ".br\n",
        "  1.\n       BODY\n       TAIL",
        // The leading hard break closes the marker row once.
        "1.\n  BODY\n  TAIL",
    ),
    (
        "-3n",
        "",
        ".sp 0\n",
        "  1.\n       BODY\n       TAIL",
        "1.\n  BODY\n  TAIL",
    ),
    (
        "-3n",
        "",
        ".sp 1\n",
        "  1.\n\n       BODY\n       TAIL",
        "1.\n\n  BODY\n  TAIL",
    ),
    (
        "-3n",
        "",
        ".br\n.br\n",
        "  1.\n       BODY\n       TAIL",
        "1.\n  BODY\n  TAIL",
    ),
    (
        "0",
        "",
        ".br\n",
        "     1.\n          BODY\n          TAIL",
        "1.\n     BODY\n     TAIL",
    ),
];

#[test]
fn enum_marker_body_preserves_native_row_boundaries_under_page_offsets() {
    for (offset, list_options, break_before_body, native_rows, reading_rows) in
        ENUM_PAGE_OFFSET_CASES
    {
        let source = format!(
            ".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh NAME\n.Nm P\n.Nd pagination review\n.Sh TEST\n.po {offset}\n.Bl -enum -compact{list_options}\n.It\n{break_before_body}BODY\n.br\nTAIL\n.El\n.Sh NEXT\nAFTER\n"
        );
        for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
            let native = Renderer::new(format)
                .with_width(WIDTH)
                .render_bytes("page-offset.1", source.as_bytes())
                .unwrap();
            assert!(
                native.output.contains(&format!("{native_rows}\n")),
                "{offset}{list_options} {break_before_body:?} {format:?}: {:?}",
                native.output
            );
        }
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
        let restored: ResolvedContent = serde_json::from_str::<QueryBundle>(&json).unwrap().into();
        assert_eq!(content, restored);
        let rows = [&content, &restored].map(|content| {
            let output = mant_render::render_query_man_at_width(content, WIDTH - BODY_GUTTER);
            let (_, body) = output.split_once("TEST\n").unwrap();
            let (rows, _) = body.split_once("\nNEXT\n").unwrap();
            rows.trim_end_matches('\n').to_owned()
        });
        assert_eq!(
            rows, [reading_rows; 2],
            "{offset}{list_options} {break_before_body:?}"
        );
    }
}

#[test]
fn empty_and_broken_ordered_siblings_do_not_inherit_native_body_evidence() {
    let source = b".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh TEST\n.po -3n\n.Bl -enum -compact\n.It\n.It\nBODY\n.br\nTAIL\n.It\n.br\nSECOND\n.El\n.Sh NEXT\nAFTER\n";
    for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
        let native = Renderer::new(format)
            .with_width(WIDTH)
            .render_bytes("page-offset.1", source)
            .unwrap();
        assert!(
            native
                .output
                .contains("  1.\n  2.   BODY\n       TAIL\n  3.\n       SECOND\n"),
            "{format:?}: {:?}",
            native.output
        );
    }
    let content = mant_loader::load_roff_bytes(source).unwrap();
    let doc = content.document.as_ref().unwrap();
    let items = doc
        .sections
        .iter()
        .flat_map(|section| &section.blocks)
        .find_map(|block| {
            if let mant_ir::Block::List { items, .. } = block {
                Some(items)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(
        items
            .iter()
            .map(|item| item
                .layout
                .marker_body_gap_columns
                .map(std::num::NonZeroU16::get))
            .collect::<Vec<_>>(),
        [None, Some(3), None],
    );
}

#[test]
fn clipped_definition_head_keeps_the_native_gap_without_moving_the_tail() {
    // The pinned ASCII/UTF-8 device leaves four blanks between the
    // two pieces of ink even when the reader clips the page's margin.
    for kind in ["tag", "hang"] {
        for (offset, lead, tail) in [("-3n", 0, 6), ("0", 0, 9), ("+3n", 3, 12)] {
            for after_bl in [false, true] {
                let request = format!(".po {offset}\n");
                let (outer, inner) = if after_bl {
                    ("", request.as_str())
                } else {
                    (request.as_str(), "")
                };
                let source = format!(
                    ".Dd December 3, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh TEST\n{outer}.Bl -{kind} -width 7n -compact\n{inner}.It LABEL\nBODY\n.br\nTAIL\n.El\n.Sh NEXT\nAFTER\n"
                );
                let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
                let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
                let restored: ResolvedContent =
                    serde_json::from_str::<QueryBundle>(&json).unwrap().into();
                let expected = format!(
                    "{}LABEL    BODY\n{}TAIL",
                    " ".repeat(lead),
                    " ".repeat(tail)
                );
                for content in [&content, &restored] {
                    let output =
                        mant_render::render_query_man_at_width(content, WIDTH - BODY_GUTTER);
                    let (_, body) = output.split_once("TEST\n").unwrap();
                    let (rows, _) = body.split_once("\nNEXT\n").unwrap();
                    assert_eq!(
                        rows.trim_end_matches('\n'),
                        expected,
                        "{kind} {offset} after_bl={after_bl}"
                    );
                }
            }
        }
    }
}
