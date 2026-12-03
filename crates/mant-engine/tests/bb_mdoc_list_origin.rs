#[test]
fn page_offset_executes_at_marker_and_body_entry() {
    // mdoc_term.c::termp_it_pre uses the live offset on both node entries.
    // Fixed ASCII and UTF-8 agree for these complete sources at width 78.
    for (kind, marker, width_delta) in [("enum", "1.", 1), ("dash", "-", 0), ("bullet", "•", 0)] {
        for (where_, offset, indent, gap, tail) in [
            ("before-it", "+3n", 8, 3, 12),
            ("inside", "+3n", 5, 6, 12),
            ("before-it", "-3n", 2, 3, 6),
        ] {
            let request = format!(".po {offset}\n");
            let before = if where_ == "before-it" {
                request.as_str()
            } else {
                ""
            };
            let inside = if where_ == "inside" {
                request.as_str()
            } else {
                ""
            };
            let source = format!(
                ".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh NAME\n.Nm P\n.Nd pagination review\n.Sh TEST\n.Bl -{kind} -offset 5n -compact\n{before}.It\n{inside}BODY\n.br\nTAIL\n.El\n.Sh NEXT\nAFTEREND\n"
            );
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let wire = serde_json::to_string(&mant_protocol::QueryBundle::from(&content)).unwrap();
            let restored: mant_ir::ResolvedContent =
                serde_json::from_str::<mant_protocol::QueryBundle>(&wire)
                    .unwrap()
                    .into();
            for document in [&content, &restored] {
                let rendered = mant_render::render_query_man_at_width(document, 73);
                let expected = format!("{}{marker}{}BODY", " ".repeat(indent), " ".repeat(gap));
                assert!(
                    rendered.lines().any(|line| line == expected),
                    "{source}: {rendered:?}"
                );
                let tail = format!("{}TAIL", " ".repeat(tail + width_delta));
                assert!(
                    rendered.lines().any(|line| line == tail),
                    "{source}: {rendered:?}"
                );
                let markdown = mant_codec::encode::render_markdown(document);
                assert!(
                    markdown.contains("BODY") && markdown.contains("TAIL"),
                    "{source}: {markdown:?}"
                );
                for label in ["BODY", "TAIL"] {
                    for scope in [
                        mant_protocol::SearchScope::Visible,
                        mant_protocol::SearchScope::Markdown,
                    ] {
                        let result = mant_query::search_query(
                            document,
                            &mant_protocol::SearchQuery {
                                pattern: label.into(),
                                scope,
                                syntax: mant_protocol::SearchSyntax::Literal,
                                case: mant_protocol::SearchCase::Sensitive,
                                word: false,
                                context_lines: 0,
                                limit: 20,
                                offset: 0,
                            },
                        )
                        .unwrap();
                        assert_eq!(result.total, 1, "{source}: {label}/{scope:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn page_offset_before_first_item_applies_to_following_markers() {
    // CVS restores the enclosing list offset after each It. ASCII and UTF-8
    // agree for both complete inputs.
    for (request, indent, tail) in [("+3n", 8, 13), ("-3n", 2, 7)] {
        let source = format!(
            ".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh NAME\n.Nm P\n.Nd pagination review\n.Sh TEST\n.Bl -enum -offset 5n -compact\n.po {request}\n.It\nONE\n.It\nTWO\n.br\nTAIL\n.El\n.Sh NEXT\nAFTEREND\n"
        );
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        for (marker, body) in [("1.", "ONE"), ("2.", "TWO")] {
            let expected = format!("{}{marker}   {body}", " ".repeat(indent));
            assert!(
                rendered.lines().any(|line| line == expected),
                "{source}: {rendered:?}"
            );
        }
        let expected = format!("{}TAIL", " ".repeat(tail));
        assert!(
            rendered.lines().any(|line| line == expected),
            "{source}: {rendered:?}"
        );
    }
}

#[test]
fn page_offset_in_item_does_not_move_later_markers() {
    // mdoc_term.c::termp_it_pre establishes each marker before processing its
    // body. Fixed CVS ASCII and UTF-8 agree on all four complete inputs.
    for (kind, markers, tail) in [
        ("enum", ["1.", "2.", "3."], 10),
        ("bullet", ["•", "•", "•"], 9),
        ("dash", ["-", "-", "-"], 9),
        ("hyphen", ["-", "-", "-"], 9),
    ] {
        let source = format!(
            ".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh NAME\n.Nm P\n.Nd pagination review\n.Sh TEST\n.Bl -{kind} -offset 5n -compact\n.It\nONE\n.br\n.po +3n\n.It\nTWO\n.br\n.po -3n\n.It\nTHREE\n.br\nTAIL\n.El\n.Sh NEXT\nAFTEREND\n"
        );
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        for (marker, body) in markers.into_iter().zip(["ONE", "TWO", "THREE"]) {
            let expected = format!("     {marker}   {body}");
            assert!(
                rendered.lines().any(|line| line == expected),
                "{source}: {rendered:?}"
            );
        }
        let expected = format!("{}TAIL", " ".repeat(tail));
        assert!(
            rendered.lines().any(|line| line == expected),
            "{source}: {rendered:?}"
        );
    }
}
#[test]
fn old_item_layouts_inherit_the_list_origin() {
    for old in ["{}", r#"{"spacingBeforeLines":0}"#] {
        let layout: mant_ir::ListItemLayout = serde_json::from_str(old).unwrap();
        assert_eq!(layout.marker_offset_columns, None);
        let serialized = serde_json::to_value(layout).unwrap();
        assert!(serialized.get("markerOffsetColumns").is_none());
    }
    let layout: mant_ir::ListItemLayout =
        serde_json::from_str(r#"{"markerOffsetColumns":-3}"#).unwrap();
    assert_eq!(layout.marker_offset_columns, Some(-3));
    assert_eq!(
        serde_json::to_value(layout).unwrap()["markerOffsetColumns"],
        -3
    );
}
