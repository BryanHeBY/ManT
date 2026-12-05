//! Existing identities invariant contracts.
use super::*;

#[test]
fn manual_link_validation_uses_the_reusable_target_grammar() {
    for (name, manual_section, valid) in [
        ("printf", None, true),
        ("printf", Some("3p"), true),
        ("α", Some("3"), true),
        ("", Some("3"), false),
        ("printf ", Some("3"), false),
        ("part/name", Some("3"), false),
        ("part\\name", Some("3"), false),
        ("bad\nname", None, false),
        ("printf", Some(""), false),
        ("printf", Some("3 "), false),
        ("printf", Some("3\u{200b}"), false),
        ("printf", Some("qgroup"), false),
    ] {
        let target = LinkTarget::Manual {
            name: name.into(),
            manual_section: manual_section.map(str::to_owned),
        };
        let original = document(
            Vec::new(),
            vec![Block::Paragraph {
                children: vec![Inline::Link {
                    target: target.clone(),
                    title: None,
                    children: vec![Inline::Text {
                        value: "readable label".into(),
                    }],
                }],
                inline_layout: crate::InlineLayout::default(),
                layout: LayoutHint::default(),
                source: None,
            }],
        );
        let diagnostics = validate_document(&original);
        assert_eq!(target.to_uri().is_some(), valid, "{target:?}");
        assert_eq!(
            diagnostics
                .iter()
                .filter(|diagnostic| {
                    diagnostic.code.as_deref() == Some("ir.invalid-manual-reference")
                })
                .count(),
            usize::from(!valid),
            "{target:?}"
        );
        let [Block::Paragraph { children, .. }] = original.blocks.as_slice() else {
            unreachable!()
        };
        let [
            Inline::Link {
                target: retained,
                children,
                ..
            },
        ] = children.as_slice()
        else {
            unreachable!()
        };
        assert_eq!(retained, &target);
        assert_eq!(crate::inline_plain_text(children), "readable label");
    }
}

#[test]
fn reports_duplicate_and_empty_section_identities() {
    let diagnostics = validate_document(&document(
        vec![section(""), section("duplicate"), section("duplicate")],
        Vec::new(),
    ));
    let codes = diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.code.as_deref())
        .collect::<Vec<_>>();
    assert!(codes.contains(&"ir.empty-identity"));
    assert!(codes.contains(&"ir.duplicate-identity"));
}

#[test]
fn accepts_links_to_sections_and_inline_anchors() {
    let link = |id: &str| Inline::Link {
        target: LinkTarget::Section { id: id.into() },
        title: None,
        children: vec![Inline::Text {
            value: id.to_owned(),
        }],
    };
    let blocks = vec![Block::Paragraph {
        inline_layout: crate::InlineLayout::default(),
        children: vec![
            Inline::anchor("anchor"),
            link("section"),
            link("anchor"),
            link("missing"),
        ],
        layout: LayoutHint::default(),
        source: None,
    }];
    let diagnostics = validate_document(&document(vec![section("section")], blocks));
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(
        diagnostics[0].code.as_deref(),
        Some("ir.dangling-section-link")
    );
}

#[test]
fn fragment_aliases_keep_source_spelling_but_must_resolve_uniquely() {
    let mut first = section("first");
    first.fragment_aliases = vec!["Mixed.Target".into(), "--option".into()];
    let diagnostics = validate_document(&document(vec![first.clone()], Vec::new()));
    assert_eq!(diagnostics.len(), 0);

    let mut second = section("second");
    second.fragment_aliases = vec!["Mixed.Target".into(), "bad fragment".into()];
    let diagnostics = validate_document(&document(vec![first, second], Vec::new()));
    let codes = diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.code.as_deref())
        .collect::<Vec<_>>();
    assert!(codes.contains(&"ir.invalid-fragment-alias"));
    assert!(codes.contains(&"ir.ambiguous-fragment-alias"));
}

#[test]
fn reports_invalid_ids_role_collisions_ranges_tables_and_uris() {
    let source = SourceSpan {
        byte_range: Some(TextRange {
            start: TextSize::new(9),
            end: TextSize::new(3),
        }),
        line: 0,
        column: 0,
        end_line: Some(0),
        end_column: Some(0),
    };
    let shared: NodeId = "Bad ID".into();
    let section = Section {
        id: shared.clone(),
        fragment_aliases: Vec::new(),
        heading: "invalid".into(),
        spacing_before_lines: 0,
        blocks: vec![Block::DefinitionList {
            declaration_groups: Vec::new(),
            items: vec![DefinitionItem {
                head_body_relation: HeadBodyRelation::from(false),
                source: None,
                entry: Some(EntryFacts {
                    name_bindings: Vec::new(),
                    alias_groups: Vec::new(),
                    alias_of: None,
                    forms: Vec::new(),
                    id: shared.clone(),
                    kind: EntryKind::Term,
                    case: NameCase::Sensitive,
                    names: vec!["term".to_owned()],
                    value_domain: None,
                }),
                terms: vec![vec![Inline::anchor(shared.clone())].into()],
                description: Vec::new(),
                layout: crate::DefinitionLayout {
                    body_alignment: crate::DefinitionBodyAlignment::Indented,
                    spacing_before_lines: None,
                    ..Default::default()
                },
            }],
            compact: true,
            layout: LayoutHint::default(),
            source: Some(source),
        }],
        children: Vec::new(),
        source: None,
    };
    let blocks = vec![
        invalid_uri_paragraph(),
        Block::Table {
            borders: crate::TableBorders::default(),
            alignment: None,
            column_count: None,
            column_preferences: crate::ColumnPreferences::default(),
            rows: vec![TableRow {
                column_borders: vec![],
                kind: crate::TableRowKind::Data,
                cells: vec![TableCell {
                    preferred_width_columns: None,
                    break_after: false,
                    kind: crate::TableCellKind::Text,
                    blocks: Vec::new(),
                    column_span: 0,
                    row_span: 0,
                    alignment: None,
                }],
            }],
            layout: LayoutHint::default(),
            source: None,
        },
    ];

    let diagnostics = validate_document(&document(vec![section], blocks));
    let codes = diagnostics
        .iter()
        .filter_map(|diagnostic| diagnostic.code.as_deref())
        .collect::<Vec<_>>();
    for expected in [
        "ir.invalid-identity",
        "ir.identity-role-collision",
        "ir.invalid-source-position",
        "ir.reverse-source-range",
        "ir.invalid-table-span",
        "ir.invalid-external-uri",
        "ir.invalid-email-address",
    ] {
        assert!(codes.contains(&expected), "missing {expected}: {codes:?}");
    }
}

fn invalid_uri_paragraph() -> Block {
    Block::Paragraph {
        inline_layout: crate::InlineLayout::default(),
        children: vec![
            Inline::Link {
                target: LinkTarget::External {
                    uri: "relative target".to_owned(),
                },
                title: None,
                children: Vec::new(),
            },
            Inline::Link {
                target: LinkTarget::Email {
                    address: "missing-domain".to_owned(),
                },
                title: None,
                children: Vec::new(),
            },
        ],
        layout: LayoutHint::default(),
        source: None,
    }
}

#[test]
fn split_external_links_validate_the_same_destination_grammar() {
    for uri in [
        "https://example.test/rfc",
        "",
        "relative/reference",
        "https://example.test/a b",
    ] {
        let target = LinkTarget::External { uri: uri.into() };
        let blocks = vec![Block::Paragraph {
            children: vec![Inline::ExternalLinkContinuation {
                owner: None,
                target: target.clone(),
                children: vec![Inline::Text {
                    value: "retained".into(),
                }],
            }],
            inline_layout: crate::InlineLayout::default(),
            layout: LayoutHint::default(),
            source: None,
        }];
        let document = document(Vec::new(), blocks);
        let diagnostics = validate_document(&document);
        assert_eq!(
            diagnostics
                .iter()
                .filter(|diagnostic| {
                    diagnostic.code.as_deref() == Some("ir.invalid-external-uri")
                })
                .count(),
            usize::from(target.to_uri().is_none()),
            "{target:?}",
        );
        let json = serde_json::to_value(&document).unwrap();
        assert_eq!(
            serde_json::from_value::<crate::Document>(json.clone()).is_ok(),
            target.to_uri().is_some(),
            "{json}"
        );
        assert_eq!(
            serde_json::from_str::<crate::Document>(&json.to_string()).is_ok(),
            target.to_uri().is_some(),
            "{json}"
        );
    }
}

#[test]
fn continuations_require_a_precise_matching_primary() {
    use crate::{ContentBlockStep, ContentInlineRoot, ContentLocation};

    let destination = |name| LinkTarget::External {
        uri: format!("https://example.test/{name}"),
    };
    let owner = |index| ContentLocation::Content {
        sections: vec![],
        blocks: vec![ContentBlockStep::Block { index: 0 }],
        root: ContentInlineRoot::Inlines,
        path: vec![index],
    };
    let text = |value: &str| Inline::Text {
        value: value.into(),
    };
    let children = vec![
        Inline::Link {
            target: destination("same"),
            title: None,
            children: vec![text("A")],
        },
        Inline::Link {
            target: destination("same"),
            title: None,
            children: vec![text("B")],
        },
        Inline::ExternalLinkContinuation {
            target: destination("same"),
            owner: Some(Box::new(owner(0))),
            children: vec![text("A2")],
        },
        Inline::ExternalLinkContinuation {
            target: destination("same"),
            owner: Some(Box::new(owner(1))),
            children: vec![text("B2")],
        },
        Inline::ExternalLinkContinuation {
            target: destination("different"),
            owner: Some(Box::new(owner(0))),
            children: vec![text("mismatch")],
        },
        Inline::ExternalLinkContinuation {
            target: destination("same"),
            owner: Some(Box::new(owner(9))),
            children: vec![text("orphan")],
        },
        Inline::ExternalLinkContinuation {
            target: destination("same"),
            owner: None,
            children: vec![text("legacy")],
        },
    ];
    let doc = document(
        vec![],
        vec![Block::Paragraph {
            children: children.clone(),
            inline_layout: crate::InlineLayout::default(),
            layout: LayoutHint::default(),
            source: None,
        }],
    );
    for (part, primary) in [(2, 0), (3, 1)] {
        assert_eq!(
            children[part].external_link_owner(&doc),
            Some(&children[primary])
        );
    }
    for part in &children[4..] {
        assert_eq!(part.external_link_owner(&doc), None);
    }
    assert_eq!(
        validate_document(&doc)
            .iter()
            .filter(|diagnostic| {
                diagnostic.code.as_deref() == Some("ir.unproven-link-continuation")
            })
            .count(),
        3
    );
    let wire = serde_json::to_string(&doc).unwrap();
    let restored: crate::Document = serde_json::from_str(&wire).unwrap();
    assert_eq!(restored, doc);
    assert_eq!(
        serde_json::from_value::<crate::Document>(serde_json::to_value(&doc).unwrap()).unwrap(),
        doc
    );
    let count = crate::scan_references(&restored, crate::ReferenceScanLimits::default(), |_| {
        std::ops::ControlFlow::Continue(())
    });
    assert!(count.complete());
    assert_eq!(count.occurrences, 2);
}
