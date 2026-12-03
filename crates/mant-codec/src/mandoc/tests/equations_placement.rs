//! Formula ownership follows executed origin before presentation begins.
use super::*;

#[test]
fn line_initial_inline_equations_share_their_surrounding_paragraph() {
    // Exact sources ran through pinned tree/HTML/UTF-8. roff_eqndelim
    // creates inline EQ nodes even when roff_EQ separately sets NODE_LINE.
    let body =
        ".EQ\ndelim $$\n.EN\nBefore $a$ and\n$b$ after.\n.EQ\nx over y\n.EN\nThen\n$c$ done.\n";
    for header in [
        ".TH MATH 1\n.SH DESCRIPTION\n",
        ".Dd November 9, 2026\n.Dt MATH 1\n.Os\n.Sh DESCRIPTION\n",
    ] {
        let source = format!("{header}{body}");
        let document =
            parse_manual_bytes(std::path::Path::new("placement.1"), source.as_bytes()).unwrap();
        let [
            Block::Paragraph {
                children: first, ..
            },
            Block::Equation { display: true, .. },
            Block::Paragraph { children: last, .. },
        ] = document.sections[0].blocks.as_slice()
        else {
            panic!(
                "complete paragraph and explicit display ownership: {:?}",
                document.sections[0].blocks
            );
        };
        // Compare the filled word stream while retaining protected blanks
        // in the IR. Paragraph and formula ownership are asserted separately.
        assert_eq!(
            mant_ir::inline_plain_text(first)
                .split_whitespace()
                .collect::<Vec<_>>(),
            ["Before", "a", "and", "b", "after."]
        );
        assert_eq!(
            mant_ir::inline_plain_text(last)
                .split_whitespace()
                .collect::<Vec<_>>(),
            ["Then", "c", "done."]
        );
        assert_eq!(
            first
                .iter()
                .filter(|n| matches!(n, Inline::Equation { .. }))
                .count(),
            2
        );
        let query = crate::ResolvedContent {
            label: "math".into(),
            address: None,
            document: Some(document),
            tldr: None,
        };
        let markdown = crate::encode::render_markdown(&query);
        let events: Vec<_> =
            pulldown_cmark::Parser::new_ext(&markdown, pulldown_cmark::Options::ENABLE_MATH)
                .filter_map(|event| match event {
                    pulldown_cmark::Event::InlineMath(_) => Some(false),
                    pulldown_cmark::Event::DisplayMath(_) => Some(true),
                    _ => None,
                })
                .collect();
        assert_eq!(events, [false, false, true, false]);
    }
}

#[test]
fn no_fill_inline_equations_keep_their_literal_owner() {
    // Pinned man_term.c's NODE_NOFILL/NODE_LINE gate still preserves hard
    // source rows. The exact input ran through tree/HTML/UTF-8 first.
    let source = b".TH MATH 1\n.SH DESCRIPTION\n.EQ\ndelim $$\n.EN\n.nf\nBefore\n$a$ after\n.fi\n";
    let document = parse_manual_bytes(std::path::Path::new("literal.1"), source).unwrap();
    assert!(
        document.sections[0]
            .blocks
            .iter()
            .all(|b| !matches!(b, Block::Equation { .. }))
    );
    let [Block::Preformatted { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("literal owner");
    };
    assert_eq!(mant_ir::inline_plain_text(children), "Before\na after");
}

#[test]
fn standalone_equation_does_not_leak_a_separator_into_following_prose() {
    // The fixed device keeps the equation on the same physical row. A |0n
    // motion overwrites the first glyph of Before, positive motion advances
    // after the ordinary separator, and -1n consumes the separator. ManT
    // projects the standalone equation as its own semantic block, without
    // copying that earlier row's separator to the fresh prose root.
    for (suffix, expected) in [
        ("After", "After"),
        (r"\h'|0n'Z", "Z"),
        (r"\h'1n'Z", "Z"),
        (r"\h'2n'Z", "Z"),
        (r"\h'1n' Z", " Z"),
        (r"Z\h'1n'Q", "Z Q"),
        (r"\&\h'1n'Z", "Z"),
        (r"\h'-1n'Z", "Z"),
    ] {
        let source =
            format!(".TH MATH 1\n.SH DESCRIPTION\nBefore\n.EQ\nx = a + b\n.EN\n{suffix}\n");
        let document =
            parse_manual_bytes(std::path::Path::new("eqn-spacing.1"), source.as_bytes()).unwrap();
        let [
            Block::Paragraph { .. },
            Block::Equation { display: true, .. },
            Block::Paragraph { children, .. },
        ] = document.sections[0].blocks.as_slice()
        else {
            panic!("standalone equation retains its own block: {suffix}");
        };
        assert_eq!(mant_ir::inline_plain_text(children), expected, "{suffix}");
    }
}

#[test]
fn detached_equation_keeps_the_fresh_paragraph_word_contract() {
    // Exact sources ran on pinned ASCII and UTF-8. eqn_term.c::term_eqn
    // leaves the device row open; the prose still owns a separate IR block.
    // Compare it with the existing fresh-paragraph reading contract, including
    // invisible words, authored blanks, and a pending zero-advance glyph.
    for body in [
        r"\h'1n'Z",
        r"\h'1n' Z",
        r"\zA\h'1n'B",
        "\\&\n\\h'1n'Z",
        "\\h'1n'\n\\h'1n'Z",
    ] {
        let parse = |formula: &str| {
            let source = format!(".TH P 1\n.SH TEST\n{formula}{body}\n.br\nTAIL\n");
            let document =
                parse_manual_bytes(std::path::Path::new("motion.1"), source.as_bytes()).unwrap();
            let Some(Block::Paragraph { children, .. }) = document.sections[0].blocks.last() else {
                panic!("missing paragraph: {source}");
            };
            mant_ir::inline_plain_text(children)
        };
        assert_eq!(parse(".EQ\nx = a + b\n.EN\n"), parse(""), "{body}");
    }
}

#[test]
fn empty_equation_keeps_prose_in_its_existing_owner() {
    // Pinned ASCII and UTF-8 show that both sources keep Before and Z in
    // the same device row; an empty/configuration equation creates no block.
    for formula in [".EQ\n.EN\n", ".EQ\ndelim $$\n.EN\n"] {
        let source = format!(".TH MATH 1\n.SH DESCRIPTION\nBefore\n{formula}\\h'1n'Z\n");
        let document =
            parse_manual_bytes(std::path::Path::new("empty-eqn.1"), source.as_bytes()).unwrap();
        let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
            panic!("empty equation must not split prose: {source}");
        };
        assert_eq!(
            mant_ir::inline_plain_text(children),
            "Before  Z",
            "{source}"
        );
    }
}

#[test]
fn adjacent_plain_words_keep_their_real_separator() {
    let document = parse_manual_bytes(
        std::path::Path::new("ordinary-spacing.1"),
        b".TH MATH 1\n.SH DESCRIPTION\nBefore\nAfter\n",
    )
    .unwrap();
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("ordinary words share one paragraph");
    };
    assert_eq!(mant_ir::inline_plain_text(children), "Before After");
}
