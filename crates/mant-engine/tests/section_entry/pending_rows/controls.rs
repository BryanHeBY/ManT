//! Negative controls at other positions on the same physical rows.

use super::*;

#[test]
fn tab_before_heading_shares_the_native_row() {
    // term.c::term_field delays TAB padding until a visible glyph is printed.
    let source = format!("{HEADER}.nf\nLEFT\n\t\n.SS NEXT\nAFTERMARK\n{FOOTER}");
    assert_heading_rows(&source, &["LEFT", "NEXT", BODY]);
}

#[test]
fn detached_literal_row_is_not_closed_twice_by_the_heading() {
    // CVS man_term.c::pre_SS and term.c::term_flushln close the
    // advance/marker row once when the heading consumes the live field.
    let source = format!("{HEADER}.nf\nLEFT\n\\h'|1n'\\p\n.SS NEXT\nAFTERMARK\n{FOOTER}");
    assert_heading_rows(&source, &["LEFT", "", "NEXT", BODY]);
}

fn assert_heading_rows(source: &str, rows: &[&str]) {
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
    let roundtrip =
        mant_loader::ResolvedContent::from(serde_json::from_str::<QueryBundle>(&json).unwrap());
    for current in [&content, &roundtrip] {
        let text = mant_render::render_query_man(current);
        let actual = interval(&text);
        assert!(
            actual.iter().any(|row| row.trim() == "NEXT"),
            "{source}\n{text}"
        );
        assert_eq!(
            actual.iter().map(|row| row.trim()).collect::<Vec<_>>(),
            rows,
            "{source}\n{text}"
        );
        let section = &current.document.as_ref().unwrap().sections[1].children[0];
        assert_eq!(section.heading.plain_text().trim(), "NEXT", "{source}");
        assert_eq!(body_text(section), [BODY], "{source}");
        let excerpt = mant_query::select_excerpt(current, &[ContentSelector::path("2.1")]).unwrap();
        assert!(
            mant_render::render_excerpt_text(&excerpt).contains(BODY),
            "{source}"
        );
    }
}

#[test]
fn rejected_word_in_new_paragraph_never_reaches_reading_output() {
    // CVS man_term.c::pre_PP/post_HP and term.c::term_flushln reject
    // the leading empty marker pass before NEXT can be accepted.
    for request in [".PP", ".P", ".LP"] {
        let source =
            format!("{HEADER}.nf\nLEFT\n\\h'0n'\n{request}\n\\p NEXT\nAFTERMARK\n{FOOTER}");
        assert_rejected_word(&source);
    }
}

fn assert_rejected_word(source: &str) {
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
    let roundtrip =
        mant_loader::ResolvedContent::from(serde_json::from_str::<QueryBundle>(&json).unwrap());
    for current in [&content, &roundtrip] {
        let text = mant_render::render_query_man(current);
        assert_eq!(interval(&text), ["LEFT", "", BODY], "{source}\n{text}");
        assert!(!text.contains("NEXT"), "{source}\n{text}");
        let search = mant_query::search_query(
            current,
            &mant_protocol::SearchQuery {
                pattern: "NEXT".into(),
                syntax: mant_protocol::SearchSyntax::default(),
                case: mant_protocol::SearchCase::default(),
                scope: mant_protocol::SearchScope::default(),
                word: false,
                context_lines: 0,
                limit: 10,
                offset: 0,
            },
        )
        .unwrap();
        assert!(search.matches.is_empty(), "{source}");
        let excerpt = mant_query::select_excerpt(current, &[ContentSelector::path("2")]).unwrap();
        assert!(
            !mant_render::render_excerpt_text(&excerpt).contains("NEXT"),
            "{source}"
        );
    }
    for preserve_anchors in [false, true] {
        let mut loaded = content.clone();
        for _ in 0..2 {
            let markdown = mant_codec::encode::render_addressable_markdown_with_options(
                &loaded,
                mant_codec::encode::MarkdownOptions {
                    preserve_anchors,
                    ..Default::default()
                },
            )
            .into_text();
            assert!(!markdown.contains("NEXT"), "{source}\n{markdown}");
            loaded = mant_loader::load_markdown_text(&markdown, None).unwrap();
            assert!(
                !mant_render::render_query_man(&loaded).contains("NEXT"),
                "{source}"
            );
        }
    }
}

#[test]
fn rejected_word_in_literal_hanging_paragraph_keeps_its_empty_row() {
    // man_term.c::post_HP closes the literal BODY after the rejected
    // native pass. The rejected word never reaches that owner.
    let source = format!("{HEADER}.nf\nLEFT\n\\h'0n'\n.HP 8n\n\\p NEXT\nAFTERMARK\n{FOOTER}");
    assert_rejected_word(&source);
}

#[test]
fn new_body_runs_its_leading_break_marker_after_the_heading_flush() {
    // Pinned post_SH(HEAD) ends its input; the BODY's own term_fill may
    // reject the first pass or accept it when it contains ASCII_NBRZW.
    for mode in ["", ".nf\n"] {
        for (control, accepts) in [("\\p", false), ("\\&\\p", true)] {
            let source = format!("{HEADER}{mode}ALPHA\\p\n.SS NEXT\n{control} AFTERMARK\n{FOOTER}");
            let input = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let rendered = mant_render::render_query_man(&input);
            let mut rows = vec!["ALPHA", "NEXT", ""];
            if accepts {
                rows.push(BODY);
            }
            assert_eq!(interval(&rendered), rows, "{source}");
            let first = &input.document.as_ref().unwrap().sections[1];
            let next = &first.children[0];
            assert_eq!(body_text(first), ["ALPHA"], "{source}");
            assert_eq!(
                next.heading.plain_text().trim_start_matches(' '),
                "NEXT",
                "{source}"
            );
            if accepts {
                assert!(
                    matches!(next.blocks.as_slice(), [Block::Paragraph { children, .. }]
                    if inline_plain_text(children) == "\nAFTERMARK"),
                    "{source}"
                );
            } else {
                assert!(
                    matches!(
                        next.blocks.as_slice(),
                        [Block::VerticalSpace { lines: 1, .. }]
                    ),
                    "{source}"
                );
            }
        }
    }
}

#[test]
fn retained_break_and_vertical_space_finish_in_the_old_owner() {
    // roff_term.c::roff_term_pre_br -> term_newln commits the blank.
    // The \& successor keeps .br in the AST, unlike the preceding control.
    let input = "\\p BETA\n.br\n\\&\n.SS NEXT\nAFTERMARK\n";
    assert_case(Case {
        input,
        id: "next",
        title: "NEXT",
        old_rows: &[],
        body: BODY,
        rows: &["", "NEXT", BODY],
    });
    let source = format!("{HEADER}{input}{FOOTER}");
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let first = &content.document.as_ref().unwrap().sections[1];
    assert!(
        matches!(
            first.blocks.as_slice(),
            [Block::VerticalSpace { lines: 1, .. }]
        ),
        "{:#?}",
        first.blocks,
    );
    assert_eq!(first.children[0].spacing_before_lines, 0);

    // No section action: the same completed blank survives exactly once.
    let source = format!("{HEADER}\\p BETA\n.br\n\\&\nAFTERMARK\n{FOOTER}");
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    assert_eq!(
        interval(&mant_render::render_query_man(&content)),
        ["", BODY]
    );

    // Unlike the trailing marker, .sp commits an additional real row.
    assert_case(Case {
        input: ".nf\nALPHA\\p\n.sp 1\n.SS NEXT\nAFTERMARK\n",
        id: "next",
        title: "NEXT",
        old_rows: &["ALPHA"],
        body: BODY,
        rows: &["ALPHA", "", "NEXT", BODY],
    });
    assert_case(Case {
        input: ".nf\n\\p\\&\n\\p\\&\n.SS NEXT\nAFTERMARK\n",
        id: "next",
        title: "\nNEXT",
        old_rows: &[],
        body: BODY,
        rows: &["", "", "NEXT", BODY],
    });
}

#[test]
fn section_handoff_does_not_cancel_live_zero_advance_or_continuation() {
    // Pinned term.c preserves BACKBEFORE and NONEWLINE until their real
    // consumers. The bare advance consumes N in NEXT, whereas a buffered
    // X is left before NEXT. Native XNEXT and ALPHANEXT share device rows;
    // structured reading continues to separate the two source owners.
    for (input, title, old_rows, rows) in [
        (
            ".nf\n\\z\n.SS NEXT\nAFTERMARK\n",
            "EXT",
            &[][..],
            &["EXT", BODY][..],
        ),
        (
            ".nf\n\\zX\n.SS NEXT\nAFTERMARK\n",
            "NEXT",
            &["X"][..],
            &["X", "NEXT", BODY][..],
        ),
        (
            ".nf\nALPHA\\c\n.SS NEXT\nAFTERMARK\n",
            "NEXT",
            &["ALPHA"][..],
            &["ALPHA", "NEXT", BODY][..],
        ),
    ] {
        assert_case(Case {
            input,
            id: "next",
            title,
            old_rows,
            body: BODY,
            rows,
        });
    }
}

#[test]
fn section_owner_does_not_expand_the_single_initial_literal_row_exception() {
    // All 24 full sources were checked with pinned CVS. mdoc_term.c's
    // NODE_LINE execution applies to TEXT, Lk and Nm alike. Native keeps
    // each initial row; the complete literal reading policy may omit
    // exactly one, with or without an intervening subsection heading.
    const MDOC: &str =
        ".Dd November 10, 2026\n.Dt CHECK 1\n.Os\n.Sh NAME\n.Nm check\n.Nd audit\n.Sh FIRST\n.nf\n";
    for heading in ["", ".Ss NEXT\n"] {
        for rows in 0..=3 {
            for (body, shown) in [
                ("AFTERMARK\n", BODY),
                (
                    ".Lk https://audit.test AFTERMARK\n",
                    "AFTERMARK: https://audit.test",
                ),
                (".Nm AFTERMARK\n", BODY),
            ] {
                let controls = "\\&\n".repeat(rows);
                let source = format!("{MDOC}{heading}{controls}{body}.Sh ENDTEST\n.No FINISH\n");
                let input = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
                let rendered = mant_render::render_query_man(&input);
                let mut expected = Vec::new();
                if !heading.is_empty() {
                    expected.extend(["", "NEXT"]);
                }
                if rows != 1 {
                    expected.extend(std::iter::repeat_n("", rows));
                }
                expected.extend([shown, ""]);
                assert_eq!(interval(&rendered), expected, "{source}");
            }
        }
    }
}

#[test]
fn an_accepted_empty_pass_is_distinct_from_closing_the_preceding_glyph_row() {
    // term_fill accepts ASCII_NBRZW as graph, even with zero column
    // width. But HEAD's initial marker closes the same old pass if BETA
    // has not yet ended; only a separate accepted pass is a blank row.
    for mode in ["", ".nf\n"] {
        for (body, id, title, old_rows, rows) in [
            (
                "ALPHA\\p \\p\\&\n.SS NEXT\nAFTERMARK\n",
                "next",
                "NEXT",
                &["ALPHA"][..],
                &["ALPHA", "", "NEXT", BODY][..],
            ),
            (
                "ALPHA\\p \\p\\&\n.SS \\p NEXT\nAFTERMARK\n",
                "p-next",
                "",
                &["ALPHA"][..],
                &["ALPHA", "", "", BODY][..],
            ),
            (
                "ALPHA\\p BETA\n.SS \\&\\p NEXT\nAFTERMARK\n",
                "p-next",
                "NEXT",
                &["ALPHA", "BETA"][..],
                &["ALPHA", "BETA", "NEXT", BODY][..],
            ),
        ] {
            assert_case(Case {
                input: &format!("{mode}{body}"),
                id,
                title,
                old_rows,
                body: BODY,
                rows,
            });
        }
    }
}

#[test]
fn pd0_subsection_absorbs_only_the_last_motion_padding_row() {
    // Pinned CVS: the final nonprinting horizontal advance is shared with
    // SS at PD=0. Earlier motion rows, real source blanks and .sp stay.
    for (input, old_rows, rows) in [
        (
            ".nf\nLEFT\n\\h'|1n'\n.SS NEXT\nAFTERMARK\n",
            &["LEFT"][..],
            &["LEFT", "NEXT", BODY][..],
        ),
        (
            ".nf\nLEFT\n\\h'1n'\n.SS NEXT\nAFTERMARK\n",
            &["LEFT"][..],
            &["LEFT", "NEXT", BODY][..],
        ),
        (
            ".nf\nLEFT\n\\h'|1n'\n\\h'|1n'\n.SS NEXT\nAFTERMARK\n",
            &["LEFT"][..],
            &["LEFT", "", "NEXT", BODY][..],
        ),
        (
            ".nf\nLEFT\n\\h'|1n'\nRIGHT\n.SS NEXT\nAFTERMARK\n",
            &["LEFT", "RIGHT"][..],
            &["LEFT", "", "RIGHT", "NEXT", BODY][..],
        ),
        (
            ".nf\nLEFT\n\n.SS NEXT\nAFTERMARK\n",
            &["LEFT"][..],
            &["LEFT", "", "NEXT", BODY][..],
        ),
        (
            ".nf\nLEFT\n.sp 1\n.SS NEXT\nAFTERMARK\n",
            &["LEFT"][..],
            &["LEFT", "", "NEXT", BODY][..],
        ),
    ] {
        assert_case(Case {
            input,
            id: "next",
            title: "NEXT",
            old_rows,
            body: BODY,
            rows,
        });
    }
}

#[test]
fn pd0_top_level_section_keeps_the_motion_padding_row() {
    let source = format!("{HEADER}.nf\nLEFT\n\\h'|1n'\n.SH NEXT\nAFTERMARK\n{FOOTER}");
    let input = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let document = input.document.as_ref().unwrap();
    assert_eq!(mant_ir::validate_document(document), []);
    let [_, first, next, _] = document.sections.as_slice() else {
        panic!("FIRST and NEXT must remain top-level siblings: {source}");
    };
    assert_eq!(first.id.as_str(), "first");
    assert!(first.children.is_empty(), "{source}");
    assert_eq!(next.id.as_str(), "next");
    assert_eq!(next.heading.plain_text(), "NEXT", "{source}");
    assert_eq!(body_text(first), ["LEFT"], "{source}");
    assert_eq!(body_text(next), [BODY], "{source}");
    let rendered = mant_render::render_query_man(&input);
    assert_eq!(interval(&rendered), ["LEFT", "", "NEXT", BODY], "{source}");
}

#[test]
fn supplemental_subsection_motion_retains_authored_space_and_heading_column() {
    // The pinned CVS oracle retains exactly one real blank in each mixed
    // PD0 case. ManT adds one native-motion cell to its own two-cell
    // subsection margin; the nonzero PD case starts at the ordinary margin.
    let fixtures = [
        ("motion", "", "", 0, 3),
        ("blank then motion", "", "\n", 1, 3),
        ("sp then motion", "", ".sp 1\n", 1, 3),
        ("PD 1", ".PD 1\n", "", 2, 2),
    ];
    let expected: Vec<_> = fixtures
        .iter()
        .map(|(label, _, _, blanks, column)| (*label, *blanks, *column))
        .collect();
    let observed: Vec<_> = fixtures
        .into_iter()
        .map(|(label, distance, before_motion, _, _)| {
            let source = format!(
                "{HEADER}{distance}.nf\nLEFT\n{before_motion}\\h'|1n'\n.SS NEXT\n{BODY}\n{FOOTER}"
            );
            let input = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let rendered = mant_render::render_query_man(&input);
            let rows = rendered.lines().collect::<Vec<_>>();
            let left = rows.iter().position(|row| row.trim() == "LEFT").unwrap();
            let next = rows.iter().position(|row| row.trim() == "NEXT").unwrap();
            assert!(next > left, "{label}: {rendered:?}");
            assert!(rows[left + 1..next].iter().all(|row| row.trim().is_empty()));
            assert_eq!(rows[next + 1].trim(), BODY, "{label}: {rendered:?}");
            (label, next - left - 1, rows[next].len() - "NEXT".len())
        })
        .collect();
    assert_eq!(observed, expected);
}

#[test]
fn accepted_heading_word_keeps_its_owner_across_the_literal_seam() {
    for (head, rows, title) in [
        ("\\&\\p NEXT", &["LEFT", "", "NEXT", BODY][..], "NEXT"),
        ("\\p NEXT", &["LEFT", "", "", BODY][..], ""),
    ] {
        let source = format!("{HEADER}.nf\nLEFT\n\\h'|1n'\n.SS {head}\n{BODY}\n{FOOTER}");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        assert_eq!(
            interval(&mant_render::render_query_man(&content)),
            rows,
            "{source}"
        );
        let next = &content.document.as_ref().unwrap().sections[1].children[0];
        assert_eq!(next.heading.plain_text().trim(), title, "{source}");
        assert_eq!(next.id.as_str(), "p-next", "{source}");
        let verify_owner = |loaded: &mant_loader::ResolvedContent, expected_id: &str| {
            let outline = mant_query::build_outline(loaded).unwrap();
            let heading = outline
                .nodes
                .iter()
                .flat_map(mant_protocol::OutlineNode::children)
                .find(|node| node.path() == "2.1")
                .unwrap();
            assert_eq!(heading.id(), expected_id, "{source}");
            assert_eq!(heading.title().trim(), title, "{source}");
            let excerpt =
                mant_query::select_excerpt(loaded, &[ContentSelector::path("2.1")]).unwrap();
            let [ExcerptSelection::DocumentSection { section, .. }] = &excerpt.selections[..]
            else {
                panic!("section owner at 2.1: {source}");
            };
            assert_eq!(section.id.as_str(), expected_id, "{source}");
            assert_eq!(body_text(section), [BODY], "{source}");
        };
        verify_owner(&content, "p-next");
        if !title.is_empty() {
            let mut loaded = content;
            for _ in 0..2 {
                let markdown = mant_codec::encode::render_addressable_markdown_with_options(
                    &loaded,
                    mant_codec::encode::MarkdownOptions {
                        preserve_anchors: false,
                        ..Default::default()
                    },
                )
                .into_text();
                loaded = mant_loader::load_markdown_text(&markdown, None).unwrap();
                // Markdown's native ID comes from its visible heading, whereas
                // the roff document retains the original authored native ID.
                verify_owner(&loaded, "next");
            }
        }
    }
}

#[test]
fn physical_subsection_break_is_decided_after_native_head_passes() {
    for (motion, head, expected) in [
        (
            "\\h'|1n'",
            "\\h'|2n'\\p NEXT",
            &["LEFT", "", "NEXT", BODY][..],
        ),
        ("\\h'|1n'", "\\h'|2n' NEXT", &["LEFT", "NEXT", BODY][..]),
        ("\\h'|1n' \\h'1n'", "NEXT", &["LEFT", "NEXT", BODY][..]),
        ("\\h'|1n'\\&", "NEXT", &["LEFT", "NEXT", BODY][..]),
    ] {
        let source = format!("{HEADER}.nf\nLEFT\n{motion}\n.SS {head}\n{BODY}\n{FOOTER}");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        for width in [20, 78, 200] {
            assert_eq!(
                interval(&mant_render::render_query_man_at_width(&content, width)),
                expected,
                "width={width}: {source}"
            );
        }
    }
}
