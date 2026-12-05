//! Completed source rows survive definition owners and section/EOF drains.

use libmandoc_rs::{Node, NodeKind, Parser};
use mant_ir::ResolvedContent;

#[derive(serde::Deserialize)]
struct Case {
    name: String,
    source: String,
    rows: Vec<String>,
    native_rows: Vec<String>,
    reading_rule: String,
    heading: Option<String>,
    owner: String,
    body_word: bool,
}

fn definition(node: &Node) -> Option<&Node> {
    if node.kind == NodeKind::Block && node.macro_token.as_deref() == Some("It") {
        return Some(node);
    }
    node.children.iter().find_map(definition)
}

fn contains_body_word(node: &Node) -> bool {
    node.text.as_deref() == Some("BodyWord") || node.children.iter().any(contains_body_word)
}

fn description_rows(query: &ResolvedContent, heading: Option<&str>) -> Vec<String> {
    let rendered = mant_render::render_query_man(query);
    let rows = rendered.lines().collect::<Vec<_>>();
    let start = rows.iter().position(|row| *row == "DESCRIPTION").unwrap() + 1;
    let end = heading.map_or(rows.len(), |heading| {
        let boundary = rows.iter().position(|row| *row == heading).unwrap();
        let spacing = query
            .document
            .as_ref()
            .unwrap()
            .sections
            .iter()
            .find(|section| section.heading.plain_text() == heading)
            .unwrap()
            .spacing_before_lines;
        let end = boundary - usize::from(spacing);
        assert!(rows[end..boundary].iter().all(|row| row.is_empty()));
        end
    });
    rows[start..end]
        .iter()
        .map(|row| row.trim_start_matches(' ').to_owned())
        .collect()
}

#[test]
fn executed_empty_rows_have_one_owner_at_definition_and_section_edges() {
    // All 297 complete sources ran registered pristine ASCII/UTF-8/HTML/
    // tree/lint before these golds were written. term.c::term_vspace()
    // executes newln before skipvsp/endline; mdoc_term.c::termp_it_post()
    // cannot retract those completed rows when HEAD changes IR owner.
    // mdoc_validate.c can prune leading paragraph requests; a retained Pp
    // still executes vspace even when the output container is empty.
    let cases: Vec<Case> =
        serde_json::from_str(include_str!("fixtures/section_edge_rows/cases.json")).unwrap();
    assert_eq!(cases.len(), 297);
    let mut failures = Vec::new();
    for case in cases {
        let projected_rows = match case.reading_rule.as_str() {
            "common-left-margin-only" => case.native_rows.clone(),
            "generated-inset-body-blank-row" => {
                assert!(case.name.starts_with("inset-"));
                assert!(!case.source.contains("\\~") && !case.source.contains('\u{a0}'));
                case.native_rows
                    .iter()
                    .map(|row| row.strip_prefix('\u{a0}').unwrap_or(row).to_owned())
                    .collect()
            }
            rule => panic!("unknown reading rule {rule}"),
        };
        assert_eq!(
            projected_rows, case.rows,
            "{}: bounded reading projection",
            case.name
        );
        let parsed = Parser::default()
            .parse_bytes("section-edge-rows.1", case.source.as_bytes())
            .unwrap();
        if case.owner == "It" {
            let item = definition(&parsed.document.root).unwrap();
            let head = item
                .children
                .iter()
                .find(|node| node.kind == NodeKind::Head)
                .unwrap();
            let body = item
                .children
                .iter()
                .find(|node| node.kind == NodeKind::Body)
                .unwrap();
            assert!(
                !contains_body_word(head),
                "{}: BODY belongs outside HEAD",
                case.name
            );
            assert_eq!(
                contains_body_word(body),
                case.body_word,
                "{}: asserted BODY owner",
                case.name
            );
        }
        let loaded = mant_loader::load_roff_bytes(case.source.as_bytes()).unwrap();
        let json = mant_render::render_query_json(&loaded, false).unwrap();
        assert!(
            !json.contains("\\u0000mant:"),
            "{}: private row receipt escaped",
            case.name
        );
        let restored: mant_protocol::QueryBundle = serde_json::from_str(&json).unwrap();
        let query: ResolvedContent = restored.into();
        let actual = description_rows(&query, case.heading.as_deref());
        if actual != case.rows {
            failures.push(format!(
                "{}\n{}\nactual {actual:?}\nreference {:?}",
                case.name, case.source, case.rows
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

#[test]
fn subsection_reads_padding_only_on_the_accepted_live_row() {
    // man_term.c::pre_SS at PD=0 does not flush a live row. The checked
    // CVS ASCII and UTF-8 results both put B immediately after AA, even
    // if post_HP drained the previous padding under NOBREAK. Real .sp
    // and the distinct SH row projection remain independent controls.
    let start = ".TH CHECK 1 \"2026-11-10\"\n.SH NAME\ncheck \\- audit\n.SH FIRST\n.PD 0\nAA\n";
    for (prefix, heading, expected) in [
        (".br\n\\~\n", ".SS", &["AA", "B", "DD"][..]),
        (".br\n\\~\n.br\n", ".SS", &["AA", "B", "DD"]),
        (".HP 4n\n\\&\n\\~\n", ".SS", &["AA", "B", "DD"]),
        (".br\n\\~\n.sp 1\n", ".SS", &["AA", "", "", "B", "DD"]),
        (".br\n\\~\n", ".SH", &["AA", "", "B", "DD"]),
    ] {
        let source = format!("{start}{prefix}{heading} \\~ B\nDD\n");
        let native = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = mant_render::render_query_json(&native, false).unwrap();
        let readback: ResolvedContent = serde_json::from_str::<mant_protocol::QueryBundle>(&json)
            .unwrap()
            .into();
        let rendered = mant_render::render_query_man(&readback);
        let rows = rendered
            .split_once("\nFIRST\n")
            .unwrap()
            .1
            .lines()
            .map(str::trim);
        assert_eq!(rows.collect::<Vec<_>>(), expected, "{source}");
        assert_eq!(rendered.matches('\u{a0}').count(), 2, "{source}");
        let first = &readback.document.as_ref().unwrap().sections[1];
        let section = if heading == ".SS" {
            &first.children[0]
        } else {
            &readback.document.as_ref().unwrap().sections[2]
        };
        assert_eq!(section.id.as_str(), "b");
    }
}

#[test]
fn styled_linked_padding_is_one_accepted_subsection_row() {
    use mant_ir::Inline;

    // Pinned term.c::encode1 writes underline paint, backspace, and the
    // NBSP. Both devices put that fixed space on Y's row after AA.
    let header =
        ".TH DEMO 1 \"2026-11-20\"\n.SH NAME\ndemo \\- example\n.SH FIRST\n.PD 0\nAA\n.br\n";
    let target = "https://one.test";
    for (padding, ink, linked) in [
        (r"\~", false, false),
        (r"\fI\~\fP", false, false),
        (
            r"\X'tty: link https://one.test'\~\X'tty: link'",
            false,
            true,
        ),
        (
            r"\X'tty: link https://one.test'\fI\~\fP\X'tty: link'",
            false,
            true,
        ),
        (
            r"\X'tty: link https://one.test'\fIX\fP\X'tty: link'",
            true,
            true,
        ),
    ] {
        let source = format!("{header}{padding}\n.SS Y\nDD\n");
        let native = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = mant_render::render_query_json(&native, false).unwrap();
        let decoded = serde_json::from_str::<mant_protocol::QueryBundle>(&json)
            .unwrap()
            .into();
        let rendered = mant_render::render_query_man(&decoded);
        let rows = rendered
            .split_once("\nFIRST\n")
            .unwrap()
            .1
            .lines()
            .map(str::trim);
        // Real ink retains its own paragraph; a pure spacing prefix can
        // join the accepted heading row without creating a paragraph.
        let expected = if ink {
            &["AA", "X", "Y", "DD"][..]
        } else {
            &["AA", "Y", "DD"]
        };
        assert_eq!(rows.collect::<Vec<_>>(), expected, "{source}");
        let head = &decoded.document.as_ref().unwrap().sections[1].children[0].heading;
        assert_eq!(head.plain_text().contains('\u{a0}'), !ink, "{source}");
        let link = head.content.iter().find_map(|node| match node {
            Inline::Link {
                target: mant_ir::LinkTarget::External { uri },
                children,
                ..
            } => Some((uri.as_str(), children)),
            _ => None,
        });
        if linked && !ink {
            let (uri, children) = link.expect("link stays with accepted fixed spacing");
            assert_eq!(uri, target);
            assert_eq!(mant_ir::inline_plain_text(children), "\u{a0}");
            if padding.contains(r"\fI") {
                assert!(matches!(children.as_slice(), [Inline::Emphasis { .. }]));
            }
        } else {
            assert!(link.is_none(), "{source}");
        }
    }
}

#[test]
fn shared_subsection_prefix_keeps_both_authored_blank_labels() {
    use mant_ir::{Block, Inline, LinkTarget};

    fn links(nodes: &[Inline], out: &mut Vec<(String, String)>) {
        for node in nodes {
            match node {
                Inline::Link {
                    target: LinkTarget::External { uri },
                    children,
                    ..
                } => {
                    out.push((uri.clone(), mant_ir::inline_plain_text(children)));
                }
                Inline::Strong { children } | Inline::Emphasis { children } => links(children, out),
                _ => {}
            }
        }
    }

    // Fixed UTF-8 term_field() prints both fixed blanks on one row after
    // AA, even when the heading ends there or an authored \p closes it.
    let header = ".TH PROBE 1 2026-11-19\n.SH NAME\nprobe \\- example\n.SH FIRST\n.PD 0\nAA\n.br\n";
    for mode in ["", ".nf\n"] {
        for first in [r"\~", r"\0"] {
            for second in [r"\~", r"\fI\~\fP"] {
                for tail in [r"\p Z", ""] {
                    let source = format!(
                        "{header}{mode}\\X'tty: link https://one.test'{first}\\X'tty: link'\n.SS \"\\X'tty: link https://two.test'{second}\\X'tty: link'{tail}\"\nDD\n"
                    );
                    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
                    let query = crate::json_roundtrip::json_string_roundtrip(&content);
                    let section = &query.document.as_ref().unwrap().sections[1];
                    let mut tags = Vec::new();
                    for block in &section.blocks {
                        if let Block::Paragraph { children, .. }
                        | Block::Preformatted { children, .. } = block
                        {
                            links(children, &mut tags);
                        }
                    }
                    assert_eq!(
                        tags,
                        [
                            ("https://one.test".into(), "\u{a0}".into()),
                            ("https://two.test".into(), "\u{a0}".into())
                        ],
                        "{source}"
                    );
                    let heading = &section.children[0].heading;
                    assert_eq!(heading.plain_text(), if tail.is_empty() { "" } else { "Z" });
                    let rendered = mant_render::render_query_man(&query);
                    let rows = rendered
                        .split_once("\nFIRST\n")
                        .unwrap()
                        .1
                        .lines()
                        .map(|row| row.trim_start_matches(' '))
                        .collect::<Vec<_>>();
                    let expected = if tail.is_empty() {
                        &["AA", "\u{a0}\u{a0}", "DD"][..]
                    } else {
                        &["AA", "\u{a0}\u{a0}", "Z", "DD"]
                    };
                    assert_eq!(rows, expected, "{source}");
                    if mode.is_empty() && !tail.is_empty() {
                        let markdown = mant_codec::encode::render_markdown(&query);
                        let reloaded = mant_loader::load_markdown_text(&markdown, None).unwrap();
                        let first = reloaded
                            .document
                            .as_ref()
                            .unwrap()
                            .sections
                            .iter()
                            .find(|section| section.heading.plain_text() == "FIRST")
                            .unwrap();
                        let mut targets = Vec::new();
                        for block in &first.blocks {
                            if let Block::Paragraph { children, .. } = block {
                                links(children, &mut targets);
                            }
                        }
                        assert_eq!(targets, tags, "{markdown}");
                    }
                }
            }
        }
    }
}

#[test]
fn no_fill_padding_before_subsection_keeps_native_row_count() {
    use libmandoc_rs::{RenderFormat, Renderer};

    // term.c::term_field defers both literal tabs and spaces until it finds
    // a glyph to print. A truly empty source line, a heading break, and
    // paragraph distance still contribute their native rows.
    for distance in [0, 1] {
        for break_before in ["", ".br\n"] {
            for prior in ["", "\t", " ", "  ", "   "] {
                for (prefix, extra_row) in [("", 0), (r"\&\p ", 1)] {
                    let source = format!(
                        ".TH P 1\n.SH FIRST\n.PD {distance}\n.nf\nLEFT\n{break_before}{prior}\n.SS {prefix}NEXT\nAFTERMARK\n"
                    );
                    let blank_rows = if distance == 1 {
                        2
                    } else {
                        usize::from(prior.is_empty())
                    } + extra_row;
                    for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
                        let raw = Renderer::new(format)
                            .with_width(78)
                            .render_bytes("subsection-tab.1", source.as_bytes())
                            .unwrap();
                        let rows = raw.output.lines().collect::<Vec<_>>();
                        let left = rows.iter().position(|row| row.trim() == "LEFT").unwrap();
                        let after = rows
                            .iter()
                            .position(|row| row.trim() == "AFTERMARK")
                            .unwrap();
                        assert_eq!(after - left, blank_rows + 2, "{source:?} {format:?}");
                        assert!(
                            rows[left + 1..after - 1]
                                .iter()
                                .all(|row| row.trim().is_empty())
                        );
                    }
                    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
                    let json = crate::json_roundtrip::json_string_roundtrip(&content);
                    for content in [&content, &json] {
                        let rendered = mant_render::render_query_man(content);
                        let (_, first) = rendered.split_once("\nFIRST\n").unwrap();
                        let rows = first.lines().map(str::trim).collect::<Vec<_>>();
                        let mut expected = vec!["LEFT"];
                        expected.extend(std::iter::repeat_n("", blank_rows));
                        expected.extend(["NEXT", "AFTERMARK"]);
                        assert_eq!(rows, expected, "{source:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn no_fill_subsection_keeps_ink_written_before_the_heading_seam() {
    use libmandoc_rs::{RenderFormat, Renderer};

    // man_term.c::pre_SS lends the live PD=0 row to HEAD. term.c's
    // absolute horizontal motion can rewind into that row before encode1
    // writes bold heading glyphs. Their source owner is still HEAD.
    for (padding, head, expected) in [
        (" ".repeat(13), r"\h'|0n'NEXT", "NEXT"),
        (" ".repeat(4), r"\h'|0n'X", "X"),
        (format!(r"\&{}", " ".repeat(3)), r"\zA\h'|0n'X", "X A"),
    ] {
        let source = format!(
            ".TH AUDIT 1 \"December 3, 2026\"\n.SH NAME\naudit \\- sample\n.SH FIRST\n.PD 0\n.nf\nLEFT\n{padding}\n.SS {head}\nAFTERMARK\n.SH ENDTEST\nDone.\n"
        );
        for width in [32, 78, 108] {
            for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
                let raw = Renderer::new(format)
                    .with_width(width)
                    .render_bytes("subsection-rewind.1", source.as_bytes())
                    .unwrap();
                let rows = raw
                    .output
                    .lines()
                    .map(|row| {
                        let mut plain = String::new();
                        for ch in row.trim().chars() {
                            if ch == '\x08' {
                                plain.pop();
                            } else {
                                plain.push(ch);
                            }
                        }
                        plain.split_whitespace().collect::<Vec<_>>().join(" ")
                    })
                    .collect::<Vec<_>>();
                assert!(
                    rows.windows(3)
                        .any(|rows| rows == ["LEFT", expected, "AFTERMARK"]),
                    "{width} {format:?}: {rows:?}"
                );
            }
        }
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = crate::json_roundtrip::json_string_roundtrip(&content);
        for content in [&content, &json] {
            let rendered = mant_render::render_query_man(content);
            let rows = rendered
                .lines()
                .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
                .collect::<Vec<_>>();
            if expected == "X A" {
                // Check semantic ownership independently of empty-row
                // accounting: both glyphs must still be on the heading.
                let rows = rows
                    .iter()
                    .filter(|row| !row.is_empty())
                    .collect::<Vec<_>>();
                assert!(
                    rows.windows(3).any(|rows| rows[0] == "LEFT"
                        && rows[1] == expected
                        && rows[2] == "AFTERMARK"),
                    "{rows:?}"
                );
            } else {
                assert!(
                    rows.windows(3)
                        .any(|rows| rows == ["LEFT", expected, "AFTERMARK"]),
                    "{rows:?}"
                );
            }
        }
    }
}

#[test]
fn zero_spacing_request_before_subsection_does_not_duplicate_detached_blank_row() {
    use libmandoc_rs::{RenderFormat, Renderer};

    // roff_term.c::roff_term_pre_sp still calls pre_br when sp is zero;
    // term.c::term_field defers the new space until the subsection prints.
    let source = b".TH AUDIT 1 \"December 3, 2026\"\n.SH NAME\naudit \\- sample\n.SH FIRST\n.PD 0\n.nf\nLEFT\n.sp 0\n \n.SS NEXT\nAFTERMARK\n.SH ENDTEST\nDone.\n";
    for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
        let raw = Renderer::new(format)
            .with_width(78)
            .render_bytes("detached-blank.1", source)
            .unwrap();
        let rows = raw.output.lines().map(str::trim).collect::<Vec<_>>();
        let left = rows.iter().position(|row| *row == "LEFT").unwrap();
        assert_eq!(
            &rows[left..left + 3],
            ["LEFT", "N\x08NE\x08EX\x08XT\x08T", "AFTERMARK"]
        );
    }
    let content = mant_loader::load_roff_bytes(source).unwrap();
    let json = crate::json_roundtrip::json_string_roundtrip(&content);
    for content in [&content, &json] {
        let rendered = mant_render::render_query_man(content);
        let rows = rendered.lines().map(str::trim).collect::<Vec<_>>();
        assert!(
            rows.windows(3)
                .any(|rows| rows == ["LEFT", "NEXT", "AFTERMARK"]),
            "{rows:?}"
        );
    }
}
