use super::*;

const HEADER: &str =
    ".Dd September 28, 2026\n.Dt TEST 1\n.Os\n.Sh NAME\n.Nm test\n.Nd probe\n.Sh DESCRIPTION\n";
const FOOTER: &str = ".Sh NEXT\n.No END\n";
const URI: &str = "https://example.com";

fn source(payload: &str) -> String {
    format!("{HEADER}{payload}{FOOTER}")
}

fn parse(source: &str) -> mant_ir::Document {
    parse_manual_bytes(
        std::path::Path::new("lk-accepted-presentation.1"),
        source.as_bytes(),
    )
    .expect("parse exact Lk acceptance fixture")
}

fn paragraph(document: &mant_ir::Document) -> &[Inline] {
    let [Block::Paragraph { children, .. } | Block::Preformatted { children, .. }] =
        document.sections[1].blocks.as_slice()
    else {
        panic!("one native content owner expected: {document:#?}");
    };
    children
}

fn links(children: &[Inline]) -> Vec<(String, String)> {
    struct Links(Vec<(String, String)>);
    impl<'ir> Visit<'ir> for Links {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            if let Inline::Link {
                target: mant_ir::LinkTarget::External { uri },
                children,
                ..
            } = inline
            {
                self.0.push((uri.clone(), inline_text(children)));
            }
            visit::walk_inline(self, inline);
        }
    }
    let mut visitor = Links(Vec::new());
    for child in children {
        visitor.visit_inline(child);
    }
    visitor.0
}

fn assert_no_private_metadata(document: &mant_ir::Document) {
    let json = serde_json::to_string(document).expect("serialize final IR");
    assert!(!json.contains(r"\u0000mant:"), "{json}");
    let decoded: mant_ir::Document = serde_json::from_str(&json).expect("actual JSON round trip");
    assert_eq!(&decoded, document);
}

#[test]
fn absent_accepted_descriptions_bind_only_the_accepted_uri() {
    // Exact complete sources were run with pristine ASCII/UTF-8/HTML/lint
    // before these assertions. termp_lk_pre() always prints colon + URI when
    // description operands exist, including empty TEXT, NBRZW, and BACKBEFORE.
    // Activation needs a surviving description, rather than merely the
    // topology used by mdoc_lk_pre() to select its original HTML anchor.
    for label in [r#""""#, r"\&", r"\zX", r"\fB", r"\z"] {
        for no_fill in [false, true] {
            let control = if no_fill { ".nf\n" } else { "" };
            let end = if no_fill { ".fi\n" } else { "" };
            let source = source(&format!("{control}.Lk {URI} {label}\n.No AFTER\n{end}"));
            let document = parse(&source);
            let children = paragraph(&document);
            let separator = if label == r"\z" { "" } else { " " };
            let after = if no_fill { "\n" } else { " " };
            assert_eq!(
                inline_text(children),
                format!(":{separator}{URI}{after}AFTER"),
                "{source}"
            );
            assert_eq!(
                links(children),
                [(URI.to_owned(), URI.to_owned())],
                "{source}"
            );
            #[cfg_attr(not(feature = "markdown"), allow(unused_variables))]
            let markdown = crate::encode::render_inline_fragment(
                children,
                crate::encode::MarkdownFragmentOptions::default(),
            );
            let markdown_after = if no_fill { "  \n" } else { " " };
            // The existing default encoder uses an angle autolink when its
            // typed label exactly equals its URI; literal colons are escaped.
            assert_eq!(
                markdown,
                format!("\\:{separator}<{URI}>{markdown_after}AFTER"),
                "{source}"
            );
            assert_no_private_metadata(&document);
        }
    }
}

#[test]
fn zero_cell_descriptions_keep_native_content_and_a_readable_uri() {
    // These exact complete sources passed pristine ASCII/UTF-8/HTML/tree/lint
    // before assertions. term_word()/encode1()/term_fill() retain each Unicode
    // scalar as native graph even when locale_getwidth() returns zero. Only
    // the clickable range needs a readable, non-whitespace cell; isolated
    // accents/format scalars remain native content, not alternate wording.
    for (operand, text, readable) in [
        (r"\[u200B]", "\u{200b}", false),
        (r"\[u200D]", "\u{200d}", false),
        (r"\[u0301]", "\u{301}", false),
        (r"e\[u0301]", "e\u{301}", true),
        (r#"" \[u200B]""#, " \u{200b}", false),
        (r"\[u1F469]\[u200D]\[u1F4BB]", "👩\u{200d}💻", true),
        (r#""\[u200B]\[u200D]""#, "\u{200b}\u{200d}", false),
        (r"\[u2060]", "\u{2060}", false),
        (r"\[uFEFF]", "\u{feff}", false),
        (r"\[uFE0F]", "\u{fe0f}", false),
        (r#"" \[u0301]""#, " \u{301}", false),
        (r#""\~\[u200B]""#, "\u{a0}\u{200b}", false),
        (r#""\0\[u200D]""#, "\u{a0}\u{200d}", false),
        (r"X\[u200B]", "X\u{200b}", true),
        (r#"" ""#, " ", false),
    ] {
        let source = source(&format!(".Lk {URI} {operand}\n.No AFTER\n"));
        let document = parse(&source);
        let children = paragraph(&document);
        assert_eq!(
            inline_text(children),
            format!("{text}: {URI} AFTER"),
            "{source}\n{children:#?}"
        );
        let label = if readable { text } else { URI };
        assert_eq!(
            links(children),
            [(URI.to_owned(), label.to_owned())],
            "{source}\n{children:#?}"
        );
        #[cfg_attr(not(feature = "markdown"), allow(unused_variables))]
        let markdown = crate::encode::render_inline_fragment(
            children,
            crate::encode::MarkdownFragmentOptions::default(),
        );
        // Re-run pristine inputs before changing this assertion. The ordinary
        // Markdown policy now protects authored ASCII row-edge cells using
        // character references; termp_lk_pre/term_word already retained them.
        // Generated positioning hints remain separate from this source text.
        let portable_text = pulldown_cmark::Parser::new(&markdown)
            .filter_map(|event| match event {
                pulldown_cmark::Event::Text(text) | pulldown_cmark::Event::Code(text) => {
                    Some(text.into_string())
                }
                _ => None,
            })
            .collect::<String>();
        let expected_portable = format!("{text}: {URI} AFTER");
        assert_eq!(portable_text, expected_portable, "{source}\n{markdown:?}");
        assert!(markdown.contains("\\:"), "accepted colon: {markdown:?}");
        if !readable {
            assert!(
                markdown.contains(&format!("\\: <{URI}> AFTER")),
                "readable URI fallback: {markdown:?}"
            );
        }
        assert_no_private_metadata(&document);
    }
}

#[test]
fn previous_pending_glyphs_do_not_qualify_as_a_descriptive_label() {
    // term_word's automatic blank releases the caller's cached glyph before
    // the label/colon words. encode1() ownership is retained by the shared
    // pending-output receipt, even though the IR glyph appears inside Lk.
    for (prefix, label, expected, expected_label) in [
        (r"\zX", r#""""#, format!("X: {URI} AFTER"), URI.to_owned()),
        (
            r"PREFIX\zX",
            r#""""#,
            format!("PREFIXX: {URI} AFTER"),
            URI.to_owned(),
        ),
        (
            r"PREFIX\zX",
            "label",
            format!("PREFIXXlabel: {URI} AFTER"),
            "label".to_owned(),
        ),
        (
            r"PREFIX\p",
            r#""""#,
            format!("PREFIX\n: {URI} AFTER"),
            URI.to_owned(),
        ),
    ] {
        let source = source(&format!(".No {prefix}\n.Lk {URI} {label}\n.No AFTER\n"));
        let document = parse(&source);
        let children = paragraph(&document);
        assert_eq!(inline_text(children), expected, "{source}");
        assert_eq!(
            links(children),
            [(URI.to_owned(), expected_label)],
            "{source}"
        );
        assert_no_private_metadata(&document);
    }
}

#[test]
fn accepted_descriptive_labels_keep_one_anchor_and_all_native_words() {
    // Complete URI and suffix equality never shortcut native termp_lk_pre().
    // The one typed anchor annotates the description; every consumer receives
    // the same accepted colon and address instead of a compact replacement.
    for label in ["label", URI, "example.com", "first second"] {
        let source = source(&format!(".Lk {URI} {label}\n.No AFTER\n"));
        let document = parse(&source);
        let children = paragraph(&document);
        assert_eq!(
            inline_text(children),
            format!("{label}: {URI} AFTER"),
            "{source}"
        );
        assert_eq!(
            links(children),
            [(URI.to_owned(), label.to_owned())],
            "{source}"
        );
        #[cfg_attr(not(feature = "markdown"), allow(unused_variables))]
        let markdown = crate::encode::render_inline_fragment(
            children,
            crate::encode::MarkdownFragmentOptions::default(),
        );
        let visible = pulldown_cmark::Parser::new(&markdown)
            .filter_map(|event| match event {
                pulldown_cmark::Event::Text(text) | pulldown_cmark::Event::Code(text) => {
                    Some(text.into_string())
                }
                _ => None,
            })
            .collect::<String>();
        assert_eq!(visible, format!("{label}: {URI} AFTER"), "{markdown}");
        assert_no_private_metadata(&document);
    }
}

#[test]
fn field_rejection_decides_the_final_link_region() {
    // Exact TAG/HANG inputs were run first. term_fill() accepts X and Y but
    // refuses the later marker-led field before colon/URI; a preliminary
    // checkpoint cannot prove any of that future suffix remains accepted.
    for kind in ["hang", "tag"] {
        for (arguments, expected_terms, expected_label) in [
            (r#""X\p Y" "\p Z""#, "X\nY", Some("X\nY")),
            (r#""\p Z""#, "", Some("")),
        ] {
            let source = source(&format!(
                ".Bl -{kind} -width 4n\n.It Xo\n.Lk {URI} {arguments}\n.Xc\n.No BodyWord\n.El\n"
            ));
            let document = parse(&source);
            let [Block::DefinitionList { items, .. }] = document.sections[1].blocks.as_slice()
            else {
                panic!("expected definition owner: {document:#?}");
            };
            let [item] = items.as_slice() else {
                panic!("one item");
            };
            let term = item
                .terms
                .iter()
                .map(|children| inline_text(children))
                .collect::<String>();
            assert_eq!(
                term.trim_end_matches('\n'),
                expected_terms,
                "{source}\n{item:#?}"
            );
            let identities = item
                .terms
                .iter()
                .flat_map(|children| links(children))
                .collect::<Vec<_>>();
            let expected = expected_label
                .map(|label| (URI.to_owned(), label.to_owned()))
                .into_iter()
                .collect::<Vec<_>>();
            assert_eq!(identities, expected, "{source}\n{item:#?}");
            assert!(
                item.description.iter().any(|block| matches!(block,
                Block::Paragraph { children, .. } | Block::Preformatted { children, .. }
                    if inline_text(children) == "BodyWord")),
                "{source}\n{item:#?}"
            );
            assert_no_private_metadata(&document);
        }
    }
}

#[test]
fn rejected_links_keep_authored_identity_without_a_visible_range() {
    // Each complete source was rerun with pristine ASCII/UTF-8/HTML/tree/lint
    // before these assertions. term_fill() rejects the current HANG interval,
    // while mdoc_lk_pre() still derives href from each authored URI operand.
    // Empty decoded identities cannot invent a typed destination; repeated
    // equal addresses remain two occurrences with distinct source owners.
    for (link_source, count) in [
        (".Lk https://example.com visible", 1),
        (".Lk https://example.com", 1),
        (
            ".Lk https://example.com first\n.Lk https://example.com second",
            2,
        ),
        (r#".Lk "" visible"#, 0),
        (r".Lk \zX visible", 0),
    ] {
        let source = format!(
            "{HEADER}.Bl -hang -width 4n\n.It Xo X\n.br\n.No \\p\n{link_source}\n.br\n.Xc\n.No BODY\n.El\n"
        );
        let document = parse(&source);
        let [Block::DefinitionList { items, .. }] = document.sections[1].blocks.as_slice() else {
            panic!("expected definition owner: {document:#?}");
        };
        let [item] = items.as_slice() else {
            panic!("one item");
        };
        assert_eq!(
            item.terms
                .iter()
                .map(|term| inline_text(term))
                .collect::<String>(),
            // Rejected link fields print none of their deferred cells.
            // X's actual BODY gap remains layout (term_field:389-427),
            // rather than text owned by a rejected label's HEAD projection.
            "X",
            "{source}\n{item:#?}"
        );
        let identities = item
            .terms
            .iter()
            .flat_map(|term| links(term))
            .collect::<Vec<_>>();
        assert_eq!(
            identities,
            vec![(URI.to_owned(), String::new()); count],
            "{source}\n{item:#?}"
        );
        assert!(
            item.description.iter().any(|block| matches!(block,
                Block::Paragraph { children, .. } | Block::Preformatted { children, .. }
                    if inline_text(children) == "BODY")),
            "{source}\n{item:#?}"
        );
        assert_no_private_metadata(&document);
    }
}

#[test]
fn unusable_or_empty_targets_never_hide_accepted_native_text() {
    // print_encode(norecurse=1) supplies identity only. The native colon and
    // URI still follow termp_lk_pre(), even when central RFC 3986 validation
    // prevents an external destination from being activated or exported.
    // All six exact sources were rerun with fixed CVS ASCII/UTF-8/HTML/tree/
    // lint before changing this export assertion. Literal Markdown escaping
    // is syntax, so compare the actual reader rather than raw URI substrings.
    for (target, label, expected, readable_uri) in [
        (r#""""#, "label", "label:  AFTER", None),
        (r#""""#, r#""""#, ":  AFTER", None),
        (r"\zX", r#""""#, ": XAFTER", None),
        (
            r#""bad target""#,
            r#""""#,
            ": bad target AFTER",
            Some("bad target"),
        ),
        (
            r#""bad target""#,
            "label",
            "label: bad target AFTER",
            Some("bad target"),
        ),
        (
            "https://example.com/%xx",
            r#""""#,
            ": https://example.com/%xx AFTER",
            Some("https://example.com/%xx"),
        ),
    ] {
        let source = source(&format!(".Lk {target} {label}\n.No AFTER\n"));
        let document = parse(&source);
        let children = paragraph(&document);
        assert_eq!(inline_text(children), expected, "{source}\n{children:#?}");
        #[cfg_attr(not(feature = "markdown"), allow(unused_variables))]
        let markdown = crate::encode::render_inline_fragment(
            children,
            crate::encode::MarkdownFragmentOptions::default(),
        );
        if let Some(readable_uri) = readable_uri {
            assert!(inline_text(children).contains(readable_uri));
        } else {
            assert!(
                links(children).is_empty(),
                "no identity was decoded: {children:#?}"
            );
        }
        #[cfg(feature = "markdown")]
        {
            let restored = crate::parse_markdown(&markdown, None).unwrap().document;
            let [Block::Paragraph { children, .. }] = restored.blocks.as_slice() else {
                panic!("one literal export root: {markdown:?}");
            };
            assert_eq!(inline_text(children), expected, "{source}\n{markdown}");
            assert!(
                links(children).is_empty(),
                "no invalid target is reactivated"
            );
        }
        assert_no_private_metadata(&document);
    }
}

#[test]
fn link_acceptance_keeps_pending_prefix_ownership_across_styles_and_fields() {
    // Every complete TAG/HANG × No/Em/Sy/Li source ran pristine before these
    // assertions (i1/oracles styled-prefix). term.c::encode1() owns X before
    // Lk's first word; term_fill() accepts L/M and rejects the marker-led Q,
    // colon, URI and punctuation. The description owns only accepted L/M.
    for kind in ["hang", "tag"] {
        for style in ["No", "Em", "Sy", "Li"] {
            let source = source(&format!(
                ".Bl -{kind} -width 4n\n.It Xo\n.{style} BEFORE\\zX\n.Lk {URI} \"L\\p M\" \"\\p Q\" .\n.Xc\n.No BodyWord\n.El\n"
            ));
            let document = parse(&source);
            let [Block::DefinitionList { items, .. }] = document.sections[1].blocks.as_slice()
            else {
                panic!("definition owner: {source}\n{document:#?}");
            };
            let [item] = items.as_slice() else {
                panic!("one item: {source}");
            };
            let accepted = item
                .terms
                .iter()
                .map(|term| inline_text(term))
                .collect::<String>();
            assert_eq!(
                accepted.trim_end_matches('\n'),
                "BEFOREXL\nM",
                "{source}\n{item:#?}"
            );
            let identities = item
                .terms
                .iter()
                .flat_map(|term| links(term))
                .collect::<Vec<_>>();
            assert_eq!(
                identities,
                [(URI.to_owned(), "L\nM".to_owned())],
                "{source}\n{item:#?}"
            );
            assert_no_private_metadata(&document);
        }
    }
}

#[test]
fn accepted_label_final_glyph_keeps_its_owner_when_the_suffix_is_rejected() {
    // Exact pristine TAG/HANG sources (i1/oracles label-pending-owned) retain
    // LXM as one accepted line. encode1() releases label-owned X before the
    // in-word BREAK; rejected later fields cannot move it into URI identity.
    for kind in ["hang", "tag"] {
        let source = source(&format!(
            ".Bl -{kind} -width 4n\n.It Xo\n.Lk {URI} \"L\\zX\\p M\" \"\\p Q\" .\n.Xc\n.No BodyWord\n.El\n"
        ));
        let document = parse(&source);
        let [Block::DefinitionList { items, .. }] = document.sections[1].blocks.as_slice() else {
            panic!("definition owner: {source}\n{document:#?}");
        };
        let accepted = items[0]
            .terms
            .iter()
            .map(|term| inline_text(term))
            .collect::<String>();
        assert_eq!(
            accepted.trim_end_matches('\n'),
            "LXM",
            "{source}\n{items:#?}"
        );
        let identities = items[0]
            .terms
            .iter()
            .flat_map(|term| links(term))
            .collect::<Vec<_>>();
        assert_eq!(
            identities,
            [(URI.to_owned(), "LXM".to_owned())],
            "{source}\n{items:#?}"
        );
        assert_no_private_metadata(&document);
    }
}

#[test]
fn authored_owner_like_addresses_cannot_forge_private_output_metadata() {
    // These exact sources ran pristine in five profiles first. The first two
    // are legal authored URI spellings; raw NUL is a recovery source (lint 3).
    // CVS read.c masks it to '?'. Our existing input-safety policy replaces
    // unsafe source bytes with spaces before parsing; that exact transformed
    // source was also run pristine before this assertion. Neither run is a
    // claim that a NUL-prefixed authored target is a legal public IR value.
    for (target, expected) in [
        (
            "mant:lk-presentation:7:u:https://evil.example",
            "mant:lk-presentation:7:u:https://evil.example",
        ),
        ("mant:output-scope:lk:7:d", "mant:output-scope:lk:7:d"),
        (
            "\0mant:lk-presentation:7:u:https://evil.example",
            " mant:lk-presentation:7:u:https://evil.example",
        ),
    ] {
        let source = source(&format!(".Lk \"{target}\" LABEL\n.No AFTER\n"));
        let document = parse(&source);
        let children = paragraph(&document);
        assert_eq!(
            inline_text(children),
            format!("LABEL: {expected} AFTER"),
            "{source:?}"
        );
        assert_eq!(
            links(children),
            [(expected.to_owned(), "LABEL".to_owned())],
            "{source:?}"
        );
        assert_no_private_metadata(&document);
    }
}

#[test]
fn bsd_lifecycle_names_remain_authored_words_in_every_projection() {
    // Pristine term output and post_bx() retain the operand plus BSD, while
    // mdoc_html.c::mdoc_xx_pre() only wraps those normalized children in Ux.
    for lifecycle in ["alpha", "beta", "devel"] {
        let source = source(&format!(".Bx -{lifecycle}\n.No AFTER\n"));
        let document = parse(&source);
        let children = paragraph(&document);
        let expected = format!("-{lifecycle}BSD AFTER");
        assert_eq!(inline_text(children), expected, "{source}");
        #[cfg_attr(not(feature = "markdown"), allow(unused_variables))]
        let markdown = crate::encode::render_inline_fragment(
            children,
            crate::encode::MarkdownFragmentOptions::default(),
        );
        let visible = pulldown_cmark::Parser::new(&markdown)
            .filter_map(|event| match event {
                pulldown_cmark::Event::Text(text) | pulldown_cmark::Event::Code(text) => {
                    Some(text.into_string())
                }
                _ => None,
            })
            .collect::<String>();
        assert_eq!(visible, expected, "{source}\n{markdown}");
        assert_no_private_metadata(&document);
    }
}
