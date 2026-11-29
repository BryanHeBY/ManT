use super::*;

#[test]
fn zero_advance_crosses_alternating_man_macro_arguments() {
    let document = parse_manual_bytes(
        std::path::Path::new("zero-advance-man-font-scope.1"),
        b".TH ZERO-ADVANCE 1\n.SH DESCRIPTION\n.BR A\\zX B\n",
    )
    .expect("parse alternating man font scope");
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one paragraph");
    };

    // `\\zX` writes X without advancing. CVS term.c later writes B at that
    // same position even though the operands are separate `term_word()`
    // calls, so the semantic projection must be AB rather than AXB.
    assert_eq!(inline_text(children), "AB");
}

#[test]
fn zero_advance_projects_implicit_words_and_generated_op_brackets_in_output_order() {
    let document = parse_manual_bytes(
        std::path::Path::new("zero-advance-output-order.1"),
        b".TH ZERO-ADVANCE 1\n.SH DESCRIPTION\nA\\zX\nB\n.OP A\\zX B\n.OP A\\zX\n",
    )
    .expect("parse zero-advance formatter boundaries");
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one paragraph: {:#?}", document.sections[0].blocks);
    };

    // CVS term.c inserts the filled-word blank before the next glyph, which
    // preserves X without making the blank visible. man_term.c emits `.OP`
    // brackets through term_word(), so B and ] respectively overprint or
    // preserve the pending glyph according to their actual output order.
    assert_eq!(inline_text(children), "AXB [AXB] [A]");
}

#[test]
fn zero_advance_crosses_leading_scopes_generated_prefixes_and_link_labels() {
    let cases = [
        (
            "leading-word",
            b".TH ZERO-ADVANCE 1\n.SH DESCRIPTION\n\\zX\nB\n".as_slice(),
            "XB",
        ),
        (
            "man-font-scope",
            b".TH ZERO-ADVANCE 1\n.SH DESCRIPTION\nA\\zX\n.B B\n".as_slice(),
            "AXB",
        ),
        (
            "optional-arguments",
            b".TH ZERO-ADVANCE 1\n.SH DESCRIPTION\nA\\zX\n.OP B C\n".as_slice(),
            "AX[B C]",
        ),
        (
            "mdoc-prefix",
            b".Dd September 12, 2026\n.Dt ZERO-ADVANCE 1\n.Os\n.Sh DESCRIPTION\n.No A\\zX Fl b\n".as_slice(),
            "AX-b",
        ),
        (
            "link-label",
            b".Dd September 12, 2026\n.Dt ZERO-ADVANCE 1\n.Os\n.Sh DESCRIPTION\n.No A\\zX Lk https://example.org B\n".as_slice(),
            "AXB: https://example.org",
        ),
    ];
    for (label, source, expected) in cases {
        let document = parse_manual_bytes(
            std::path::Path::new(&format!("zero-advance-{label}.1")),
            source,
        )
        .expect("parse cross-scope zero-advance fixture");
        let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
            panic!(
                "{label}: expected one paragraph: {:#?}",
                document.sections[0].blocks
            );
        };
        assert_eq!(inline_text(children), expected, "{label}: {children:?}");
        if label == "link-label" {
            assert!(
                matches!(children.as_slice(), [Inline::Text { value: prefix }, Inline::Text { value: glyph }, Inline::Link { .. }, suffix @ ..]
                    if prefix == "A" && glyph == "X" && inline_text(suffix) == ": https://example.org"),
                "the pending glyph precedes the label; the native colon and URI execute after it: {children:?}"
            );
        }
    }
}

#[test]
fn quote_enclosure_angle_marks_follow_the_sole_mt_child_topology() {
    // mdoc_term.c::termp_quote_pre/post (1600-1603, 1658-1661) print the
    // ASCII pair only when the enclosure's child list is exactly one `.Mt`
    // element (`n->child != NULL && n->child->next == NULL &&
    // n->child->tok == MDOC_Mt`); every other child shape takes the \(la
    // and \(ra catalog glyphs. The decision rides the parsed child
    // topology, never a "@" substring test: `.Mt` swallows the remaining
    // arguments on its line, so extra words stay inside the single `.Mt`
    // child. Expected marks verified with the pristine reference binary
    // (-Tutf8 -Owidth=78).
    let cases = [
        ("plain-word", ".Aq Word", "⟨Word⟩"),
        ("word-with-at", ".Aq a@b", "⟨a@b⟩"),
        ("single-mt", ".Aq Mt test@example.com", "<test@example.com>"),
        ("mt-without-at", ".Aq Mt ab", "<ab>"),
        ("multiple-mt", ".Aq Mt a@b Mt c@d", "⟨a@b c@d⟩"),
        ("mt-then-no", ".Aq Mt a@b No plain", "⟨a@b plain⟩"),
        ("explicit-ao-sole-mt", ".Ao Mt a@b\n.Ac", "<a@b>"),
        ("explicit-ao-mt-then-no", ".Ao Mt a@b No x\n.Ac", "⟨a@b x⟩"),
    ];
    for (label, body, expected) in cases {
        let source = format!(".Dd September 28, 2026\n.Dt QUOTE 1\n.Os\n.Sh DESCRIPTION\n{body}\n");
        let document = parse_manual_bytes(
            std::path::Path::new(&format!("quote-{label}.1")),
            source.as_bytes(),
        )
        .expect("parse quote enclosure fixture");
        let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
            panic!(
                "{label}: expected one paragraph: {:#?}",
                document.sections[0].blocks
            );
        };
        assert_eq!(inline_text(children), expected, "{label}: {children:?}");
    }
}

#[test]
fn native_mdoc_generated_sentences_have_own_row_boundaries() {
    let document = parse_manual_bytes(
        std::path::Path::new("generated-mdoc-rows.1"),
        b".Dd November 29, 2026\n.Dt EXAMPLE 1\n.Os\n.Sh DESCRIPTION\nBefore\n.No \"A\\zX\"\n.Ex -std example\n.No \"B\\zY\"\n.Rv -std example\nAfter\n.Lb libc\nNEXT\n.Sh LIBRARY\n.Lb libc\n.Lb libm\nAFTER\n",
    )
    .unwrap();
    let description = document.sections[0]
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { children, .. } => Some(mant_ir::inline_plain_text(children)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    let library = document.sections[1]
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { children, .. } => Some(mant_ir::inline_plain_text(children)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(description.starts_with("Before AX\n"), "{description:?}");
    assert!(
        description
            .lines()
            .nth(1)
            .unwrap()
            .starts_with("The example utility"),
        "{description:?}"
    );
    assert!(
        description.lines().nth(1).unwrap().ends_with("BY"),
        "{description:?}"
    );
    assert!(description.ends_with("(libc, -lc) NEXT"), "{description:?}");
    assert!(
        description
            .lines()
            .nth(2)
            .is_some_and(|line| line.starts_with("The example() function")),
        "{description:?}",
    );
    assert_eq!(
        library.replace('\u{a0}', " ").lines().collect::<Vec<_>>(),
        [
            "Standard C Library (libc, -lc)",
            "Math Library (libm, -lm)",
            "AFTER"
        ]
    );
}

#[test]
fn first_bibliography_in_nested_bullet_does_not_inherit_a_gap() {
    let document = parse_manual_bytes(
        std::path::Path::new("nested-reference.1"),
        b".Dd November 29, 2026\n.Dt EXAMPLE 1\n.Os\n.Sh SEE ALSO\n.Bl -bullet -compact\n.It\n.Rs\n.%A Author\n.%T Title\n.Re\n.El\n",
    )
    .unwrap();
    let [Block::List { items, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("reference list: {:?}", document.sections[0].blocks);
    };
    assert!(matches!(
        items[0].blocks.first(),
        Some(Block::Paragraph { children, .. }) if mant_ir::inline_plain_text(children).contains("Author")
    ));
}

#[test]
fn noncompact_diagnostic_items_only_skip_gap_after_an_empty_body() {
    let document = parse_manual_bytes(
        std::path::Path::new("diag-spacing.1"),
        b".Dd November 29, 2026\n.Dt EXAMPLE 1\n.Os\n.Sh DIAGNOSTICS\n.Bl -diag\n.It A\nbody a\n.It B\n.It C\nbody c\n.El\n",
    )
    .unwrap();
    let [
        Block::DefinitionList {
            items,
            compact: false,
            ..
        },
    ] = document.sections[0].blocks.as_slice()
    else {
        panic!("three diagnostic definitions");
    };
    assert_eq!(items.len(), 3);
    assert_ne!(items[1].layout.spacing_before_lines, Some(0));
    assert_eq!(items[2].layout.spacing_before_lines, Some(0));
}

#[test]
fn centered_mdoc_display_keeps_aligned_rows_and_clears_alignment_at_post() {
    let document = parse_manual_bytes(
        std::path::Path::new("centered-display.1"),
        b".Dd November 29, 2026\n.Dt EXAMPLE 1\n.Os\n.Sh DESCRIPTION\nbefore\n.Bd -centered -compact\nFIRST\nSECOND\n.br\nTHIRD\n.Ed\nafter\n",
    )
    .unwrap();
    let alignments = document.sections[0]
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { inline_layout, .. } | Block::Preformatted { inline_layout, .. } => {
                Some(inline_layout.row_hints.iter().map(|hint| hint.alignment))
            }
            _ => None,
        })
        .flatten()
        .filter(|&alignment| alignment == mant_ir::TextAlignment::Center)
        .count();
    assert_eq!(alignments, 2, "{:?}", document.sections[0].blocks);
    let Some(Block::Paragraph {
        inline_layout,
        children,
        ..
    }) = document.sections[0].blocks.last()
    else {
        panic!("display must return to ordinary prose");
    };
    assert_eq!(mant_ir::inline_plain_text(children), "after");
    assert!(
        inline_layout
            .row_hints
            .iter()
            .all(|hint| hint.alignment == mant_ir::TextAlignment::Left)
    );
}

#[test]
fn nested_mdoc_display_clears_center_only_when_its_own_mode_is_centered() {
    use mant_ir::TextAlignment::{Center, Left};
    for (inner_kind, after_inner) in [("centered", Left), ("filled", Center), ("literal", Center)] {
        // Nested centered Bd clears the shared device CENTER bit at its post.
        // Filled/literal do not set or clear it; their outer Bd still owns it.
        let source = format!(
            ".Dd November 29, 2026\n.Dt EXAMPLE 1\n.Os\n.Sh DESCRIPTION\n.Bd -centered -compact\nOUTER ONE\n.Bd -{inner_kind} -compact\nINNER\n.Ed\nOUTER TWO\n.Ed\nOUTSIDE\n"
        );
        let document = parse_manual_bytes(
            std::path::Path::new("nested-centered-display.1"),
            source.as_bytes(),
        )
        .unwrap();
        let alignment_of = |needle: &str| {
            document.sections[0].blocks.iter().find_map(|block| {
                let (children, inline_layout) = match block {
                    Block::Paragraph {
                        children,
                        inline_layout,
                        ..
                    }
                    | Block::Preformatted {
                        children,
                        inline_layout,
                        ..
                    } => (children, inline_layout),
                    _ => return None,
                };
                let text = mant_ir::inline_plain_text(children);
                let row = text.lines().position(|line| line.contains(needle))?;
                Some(
                    inline_layout
                        .row_hints
                        .iter()
                        .find(|h| usize::try_from(h.row) == Ok(row))
                        .map_or(Left, |h| h.alignment),
                )
            })
        };
        assert_eq!(alignment_of("OUTER ONE"), Some(Center), "{inner_kind}");
        assert_eq!(alignment_of("INNER"), Some(Center), "{inner_kind}");
        assert_eq!(alignment_of("OUTER TWO"), Some(after_inner), "{inner_kind}");
        assert_eq!(alignment_of("OUTSIDE"), Some(Left), "{inner_kind}");
    }
}

#[test]
fn mdoc_exit_sentence_pre_settles_an_absolute_rewind() {
    let document = parse_manual_bytes(
        std::path::Path::new("exit-rewind.1"),
        b".Dd November 29, 2026\n.Dt EXAMPLE 1\n.Os\n.Sh DESCRIPTION\nABCD\n.No \"\\h'|0n'R\"\n.Ex -std example\n",
    )
    .unwrap();
    let text = document.sections[0]
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { children, .. } => Some(mant_ir::inline_plain_text(children)),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(text.starts_with("RBCD\nThe example utility"), "{text:?}");
}
