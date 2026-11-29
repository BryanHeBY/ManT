use super::{INTERNAL_FIELD_WORD, Inline, remove_witnessed_ink, strip_aliases};
use mant_ir::LinkTarget;
use std::collections::BTreeMap;

fn link(children: Vec<Inline>) -> Inline {
    Inline::Link {
        target: LinkTarget::External {
            uri: "https://example.org".into(),
        },
        title: None,
        children,
    }
}

#[test]
fn scrub_removes_empty_wrappers_and_preserves_anchor_only_wrappers() {
    let meaningful = link(vec![Inline::Strong {
        children: vec![Inline::anchor("authored")],
    }]);
    let mut nodes = vec![
        Inline::Strong {
            children: vec![Inline::anchor(format!(
                "{INTERNAL_FIELD_WORD}2:relocated:3"
            ))],
        },
        link(vec![Inline::Emphasis {
            children: vec![Inline::Text {
                value: String::new(),
            }],
        }]),
        meaningful.clone(),
    ];
    strip_aliases(&mut nodes);
    assert_eq!(nodes, [meaningful]);
}

#[test]
fn removing_a_witnessed_break_counts_as_removing_content() {
    let anchor = Inline::anchor("authored");
    let remaining_break = Inline::line_break();
    let mut nodes = vec![
        Inline::Strong {
            children: vec![Inline::Emphasis {
                children: vec![Inline::line_break()],
            }],
        },
        anchor.clone(),
        remaining_break.clone(),
    ];
    let mut remaining_rows = 1;
    assert!(remove_witnessed_ink(
        &mut nodes,
        &BTreeMap::new(),
        &mut false,
        &mut remaining_rows
    ));
    assert_eq!(remaining_rows, 0);
    assert_eq!(nodes, [anchor, remaining_break]);
}
