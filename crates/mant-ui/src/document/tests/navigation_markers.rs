//! Zero-width first roots preserve existing UI marker cells and navigation.
use super::*;

const EMPTY_URI: &str = "https://example.test/empty";
const BODY_URI: &str = "https://example.test/body";

#[test]
fn native_column_targets_follow_their_own_rows_after_resize() {
    // CVS mdoc_html.c emits a row tag on It, a paragraph tag after Pp's
    // spacing, and separate tags on the two display BODY nodes.
    let header = ".Dd November 18, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd review sample\n.Sh DESCRIPTION\n";
    for (body, alias, first, second, duplicate) in [
        (
            ".Bl -column a b\n.Tg Outer.Target\n.It FIRST Ta SECOND\n.Tg Mixed.Target\n.Pp\nTARGETONE\n.El\n",
            "Mixed.Target",
            ("outer-target", "FIRST"),
            ("mixed-target", "TARGETONE"),
            false,
        ),
        (
            ".Bl -column a b\n.It FIRST Ta SECOND\n.Tg Mixed.Target\n.D1 TARGETONE\n.Tg Mixed.Target\n.Dl TARGETTWO\n.El\n",
            "Mixed.Target",
            ("mixed-target", "TARGETONE"),
            ("mixed-target-2", "TARGETTWO"),
            true,
        ),
        (
            ".Bl -column a\n.Tg Mixed.Target\n.It FIRST\n.Tg Mixed.Target\n.D1 TARGETONE\n.El\n",
            "Mixed.Target",
            ("mixed-target", "FIRST"),
            ("mixed-target-2", "TARGETONE"),
            true,
        ),
        (
            ".Bl -column a b\n.It FIRST Ta SECOND\n.Tg mixed-target\n.D1 TARGETONE\n.Tg mixed-target\n.Dl TARGETTWO\n.El\n",
            "mixed-target",
            ("mixed-target-3", "TARGETONE"),
            ("mixed-target-2", "TARGETTWO"),
            true,
        ),
        (
            ".No BEFORE\n.Tg mixed-target\n.D1 TARGETONE\n.Tg mixed-target\n.Dl TARGETTWO\n",
            "mixed-target",
            ("mixed-target-3", "TARGETONE"),
            ("mixed-target-2", "TARGETTWO"),
            true,
        ),
    ] {
        let source = format!("{header}{body}");
        let query = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let view = DocumentView::new(&query);
        assert_eq!(view.validate_fragment(alias).is_err(), duplicate);
        for width in [80, 12, 32, 80] {
            let rendered = view.render(width);
            let mut rows = Vec::new();
            for (id, word) in [first, second] {
                assert!(view.validate_fragment(id).is_ok(), "{body}");
                let matches = rendered.search(word);
                assert_eq!(matches.len(), 1, "width={width}: {body}");
                let row = matches[0].row;
                assert_eq!(rendered.anchor_row(id), Some(row), "width={width}: {body}");
                rows.push(row);
            }
            assert!(rows[0] < rows[1], "width={width}: {body}");
            if !duplicate {
                assert_eq!(
                    rendered.anchor_row(alias),
                    Some(rows[1]),
                    "width={width}: {body}"
                );
            }
        }
    }
}

#[test]
fn ancestral_and_display_body_targets_reveal_their_own_visible_rows() {
    // CVS post_tg and mdoc_d1_pre publish the outer table and inner
    // display destinations separately. The display BODY begins after '('.
    let header = ".Dd November 18, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n";
    for (body, targets) in [
        (
            ".Tg Mixed.Target\n.Bl -column Ds\n.It FIRST\n.Tg Mixed.Target\n.D1 TARGET\n.El\n",
            &[("mixed-target", "FIRST"), ("mixed-target-2", "TARGET")][..],
        ),
        (
            ".No BEFORE\n.Tg Mixed.Target\n.D1 ( MARK )\n",
            &[("mixed-target", "MARK")][..],
        ),
    ] {
        let source = format!("{header}{body}");
        let query = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let view = DocumentView::new(&query);
        assert_eq!(
            view.validate_fragment("Mixed.Target").is_err(),
            targets.len() == 2
        );
        for width in [14, 78, 14] {
            let rendered = view.render(width);
            for (id, word) in targets {
                assert!(view.validate_fragment(id).is_ok());
                assert_eq!(
                    rendered.anchor_row(id),
                    Some(rendered.search(word)[0].row),
                    "{source}: width {width}"
                );
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Prefix {
    Empty,
    Text,
    Anchor,
    External,
    Styled,
    Manual,
    StyledManual,
    Spaces,
    Hard,
    Completed,
}

fn link(target: mant_ir::LinkTarget, children: Vec<Inline>) -> Inline {
    Inline::Link {
        target,
        children,
        title: None,
    }
}

impl Prefix {
    fn nodes(self) -> Vec<Inline> {
        let target = if matches!(self, Self::Manual | Self::StyledManual) {
            mant_ir::LinkTarget::Manual {
                name: "destination".into(),
                manual_section: Some("1".into()),
            }
        } else {
            mant_ir::LinkTarget::External {
                uri: EMPTY_URI.into(),
            }
        };
        match self {
            Self::Empty => vec![],
            Self::Text => vec![Inline::Text {
                value: String::new(),
            }],
            Self::Anchor => vec![Inline::anchor_with_aliases(
                "prefix",
                vec!["Prefix.Exact".into()],
            )],
            Self::External | Self::Manual => vec![link(target, vec![])],
            Self::Styled | Self::StyledManual => vec![Inline::Strong {
                children: vec![link(target, vec![])],
            }],
            Self::Spaces => vec![Inline::Text { value: "  ".into() }],
            Self::Hard => vec![Inline::LineBreak {}],
            Self::Completed => vec![Inline::LineBreak {}, Inline::LineBreak {}],
        }
    }
}

fn first(prefix: Prefix, spacing: u16) -> Block {
    Block::Paragraph {
        children: prefix.nodes(),
        inline_layout: mant_ir::InlineLayout::default(),
        layout: LayoutHint {
            indent_columns: 3,
            spacing_before_lines: spacing,
            ..Default::default()
        },
        source: None,
    }
}

fn body(literal: bool) -> Block {
    let children = vec![link(
        mant_ir::LinkTarget::External {
            uri: BODY_URI.into(),
        },
        vec![Inline::Text {
            value: "BODY".into(),
        }],
    )];
    if literal {
        Block::Preformatted {
            children,
            inline_layout: mant_ir::InlineLayout::default(),
            language: None,
            layout: LayoutHint::default(),
            source: None,
        }
    } else {
        Block::Paragraph {
            children,
            inline_layout: mant_ir::InlineLayout::default(),
            layout: LayoutHint::default(),
            source: None,
        }
    }
}

fn content(kind: ListKind, blocks: Vec<Block>, spacing: Option<u16>) -> ResolvedContent {
    let mut content = bundle();
    let document = content.document.as_mut().unwrap();
    document.sections.clear();
    document.blocks = vec![
        paragraph("BEFORE"),
        Block::List {
            kind,
            compact: true,
            items: vec![ListItem {
                blocks,
                layout: mant_ir::ListItemLayout {
                    spacing_before_lines: spacing,
                    ..mant_ir::ListItemLayout::default()
                },
                source: None,
                entry: None,
            }],
            layout: LayoutHint::default(),
            source: None,
        },
        paragraph("AFTER"),
    ];
    assert_eq!(mant_ir::validate_document(document).len(), 0);
    let wire = serde_json::to_string(&mant_protocol::QueryBundle::from(&content)).unwrap();
    let restored: ResolvedContent = serde_json::from_str::<mant_protocol::QueryBundle>(&wire)
        .unwrap()
        .into();
    assert_eq!(restored, content);
    restored
}

fn copied_rows(rendered: &RenderedDocument) -> Vec<String> {
    (0..rendered.row_count)
        .map(|row| {
            rendered.selected_text(RenderedSelection {
                anchor: TextPosition { row, column: 0 },
                focus: TextPosition { row, column: 79 },
            })
        })
        .collect()
}

fn assert_body(rendered: &RenderedDocument, row: usize, column: usize) {
    let hits = rendered.search("BODY");
    let [hit] = hits.as_slice() else {
        panic!("one BODY: {hits:?}")
    };
    assert_eq!(
        (hit.row, hit.start_column, hit.end_column),
        (row, column, column + 4)
    );
    let target = LinkTarget::External(ExternalUri::parse(BODY_URI).unwrap());
    assert_eq!(rendered.link_target_at(row, column), Some(&target));
    assert_eq!(rendered.link_target_at(row, column + 4), None);
    assert_eq!(
        rendered.links.len(),
        1,
        "empty labels cannot invent a hit region"
    );
    assert_eq!(rendered.search("AFTER")[0].row, row + 1);
}

fn assert_navigation(
    content: &ResolvedContent,
    view: &DocumentView,
    rendered: &RenderedDocument,
    prefix: Prefix,
    marker_row: usize,
) {
    if matches!(prefix, Prefix::Anchor) {
        for id in ["prefix", "Prefix.Exact"] {
            assert_eq!(rendered.anchor_row(id), Some(marker_row));
        }
    }
    let manual = matches!(prefix, Prefix::Manual | Prefix::StyledManual);
    assert_eq!(view.references.len(), usize::from(manual));
    if manual {
        let reference = &view.references[0];
        assert_eq!(rendered.anchor_row(&reference.id), Some(marker_row));
        let document = content.document.as_ref().unwrap();
        let root = reference.location.inline_content(document).unwrap();
        assert_eq!(mant_ir::inline_plain_text(root.content), "");
        let Inline::Link {
            children, target, ..
        } = reference.location.resolve_link(document).unwrap()
        else {
            unreachable!()
        };
        assert_eq!(children, &Vec::<Inline>::new());
        assert_eq!(
            target,
            &mant_ir::LinkTarget::Manual {
                name: "destination".into(),
                manual_section: Some("1".into())
            }
        );
    }
}

fn expected_rows(
    marker: &str,
    indent: usize,
    spacing: u16,
    suffix: &str,
    blank: bool,
) -> Vec<String> {
    let mut rows = vec!["BEFORE".into()];
    rows.extend((0..spacing).map(|_| String::new()));
    rows.push(format!("{marker}{suffix}"));
    if blank {
        rows.push(String::new());
    }
    rows.push(format!("{}BODY", " ".repeat(indent)));
    rows.push("AFTER".into());
    rows
}

#[test]
fn navigation_only_roots_match_existing_ui_marker_rows_after_json() {
    for (kind, marker, indent) in [
        (ListKind::Bullet, "• ", 2),
        (ListKind::Ordered { start: Some(2) }, "2. ", 3),
    ] {
        for literal in [false, true] {
            for spacing in [0, 1] {
                let expected = expected_rows(marker.trim_end(), indent, spacing, "", false);
                let baseline = content(
                    kind,
                    vec![first(Prefix::Empty, spacing), body(literal)],
                    None,
                );
                assert_eq!(
                    copied_rows(&DocumentView::new(&baseline).render(80)),
                    expected
                );
                for prefix in [
                    Prefix::Empty,
                    Prefix::Text,
                    Prefix::Anchor,
                    Prefix::External,
                    Prefix::Styled,
                    Prefix::Manual,
                    Prefix::StyledManual,
                ] {
                    let content = content(kind, vec![first(prefix, spacing), body(literal)], None);
                    let view = DocumentView::new(&content);
                    let rendered = view.render(80);
                    assert_eq!(
                        copied_rows(&rendered),
                        expected,
                        "{kind:?}/{prefix:?}/{literal}/{spacing}"
                    );
                    assert_eq!(
                        rendered.text.lines[usize::from(spacing) + 1].to_string(),
                        marker
                    );
                    assert_body(&rendered, usize::from(spacing) + 2, indent);
                    assert_navigation(&content, &view, &rendered, prefix, usize::from(spacing) + 1);
                }
                if literal {
                    // Navigation-only roots and bare literal bodies copy the
                    // marker without its generated separator.
                    let bare = content(kind, vec![body(true)], Some(spacing));
                    assert_eq!(copied_rows(&DocumentView::new(&bare).render(80)), expected);
                }
            }
        }
    }
}

#[test]
fn authored_whitespace_hard_rows_and_completed_spacing_remain_copyable() {
    for (kind, marker, indent) in [
        (ListKind::Bullet, "• ", 2),
        (ListKind::Ordered { start: Some(2) }, "2. ", 3),
    ] {
        for literal in [false, true] {
            for spacing in [0, 1] {
                for (prefix, suffix, blank) in [
                    (Prefix::Spaces, "     ", false),
                    (Prefix::Hard, "", false),
                    (Prefix::Completed, "", true),
                ] {
                    let content = content(kind, vec![first(prefix, spacing), body(literal)], None);
                    let rendered = DocumentView::new(&content).render(80);
                    assert_eq!(
                        copied_rows(&rendered),
                        expected_rows(
                            if matches!(prefix, Prefix::Spaces) {
                                marker
                            } else {
                                marker.trim_end()
                            },
                            indent,
                            spacing,
                            suffix,
                            blank,
                        ),
                        "{kind:?}/{prefix:?}/{literal}/{spacing}"
                    );
                    assert_body(
                        &rendered,
                        usize::from(spacing) + 2 + usize::from(blank),
                        indent,
                    );
                    if matches!(prefix, Prefix::Spaces) {
                        let row = usize::from(spacing) + 1;
                        assert_eq!(
                            rendered.selected_text(RenderedSelection {
                                anchor: TextPosition {
                                    row,
                                    column: indent + 3
                                },
                                focus: TextPosition {
                                    row,
                                    column: indent + 4
                                },
                            }),
                            "  "
                        );
                    }
                }
            }
        }
    }
}
