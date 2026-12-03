//! Seal native description receipts to final structural link locations.
use std::{
    collections::HashMap,
    ops::{ControlFlow, Range},
};

use mant_ir::{
    Document, Inline, LinkLayoutReceipt, LinkTarget, NavigationEvent, NavigationScanOptions,
    ReferenceScanLimits, ReferenceScope, ReferenceWorkBudget, scan_navigation_scope_with_budget,
    visit::{self, VisitMut},
};

use crate::{NativeLinkLayout, NativeLinkRestriction};

const TOKEN: &str = "\0mant:link-layout:";
pub(super) const MAX_LABEL: usize = 4096;
pub(super) const MAX_RUNS: usize = 64;
const MAX_RECEIPTS: usize = 256;
const MAX_RESTRICTIONS: usize = 1024;

pub(super) fn marker(
    occurrence: impl std::fmt::Display,
    children: &[Inline],
    painted_scalars: Option<usize>,
    runs: &[Range<usize>],
) -> String {
    let mut marker = format!("{TOKEN}{occurrence};");
    if !(1..=MAX_RUNS).contains(&runs.len()) {
        return marker;
    }
    let Some(expected) = bounded_label(children) else {
        return marker;
    };
    if painted_scalars != Some(expected.chars().count()) {
        return marker;
    }
    for range in runs {
        use std::fmt::Write;
        let _ = write!(marker, "{}:{},", range.start, range.end);
    }
    marker.push(';');
    marker.push_str(&expected);
    marker
}

// Publication can retain a link's text while cutting an earlier nested link.
// A truncated wrapper has lost the sender's coordinates, but not the fact
// that those coordinates are needed before permitting activation.
pub(in crate::mandoc) fn restrict_marker(title: &str) -> Option<String> {
    occurrence(title).map(|owner| format!("{TOKEN}{owner};"))
}

fn occurrence(title: &str) -> Option<u32> {
    title.strip_prefix(TOKEN)?.split_once(';')?.0.parse().ok()
}

// Bound both collected text and the number/depth of styled nodes copied at sealing.
fn bounded_label(nodes: &[Inline]) -> Option<String> {
    fn append(
        nodes: &[Inline],
        text: &mut String,
        remaining: &mut usize,
        depth: usize,
    ) -> Option<()> {
        if depth > 64 {
            return None;
        }
        *remaining = remaining.checked_sub(nodes.len())?;
        for node in nodes {
            let leaf = match node {
                Inline::Text { value } | Inline::Code { value } => value,
                Inline::Strong { children } | Inline::Emphasis { children } => {
                    append(children, text, remaining, depth + 1)?;
                    continue;
                }
                Inline::LineBreak {} => "\n",
                Inline::Anchor { id, .. } if id.as_str().len() <= MAX_LABEL => continue,
                Inline::Anchor { .. }
                | Inline::Equation { .. }
                | Inline::Link { .. }
                | Inline::ExternalLinkContinuation { .. } => {
                    return None;
                }
            };
            if leaf.len() > MAX_LABEL - text.len() {
                return None;
            }
            text.push_str(leaf);
        }
        Some(())
    }
    let mut label = String::new();
    append(nodes, &mut label, &mut 512, 0)?;
    Some(label)
}

pub(super) fn is_marker(title: &str) -> bool {
    title.starts_with(TOKEN)
}

fn valid_target(target: &LinkTarget) -> bool {
    match target {
        LinkTarget::External { uri } => mant_ir::is_valid_external_uri(uri),
        LinkTarget::Email { address } => mant_ir::is_valid_email_address(address),
        _ => false,
    }
}

fn decode(title: &str, children: &[Inline]) -> Option<(u32, Vec<Range<usize>>)> {
    let mut fields = title.strip_prefix(TOKEN)?.splitn(3, ';');
    let occurrence = fields.next()?.parse().ok()?;
    let members = fields.next()?.strip_suffix(',')?;
    let expected = fields.next()?;
    if expected.len() > MAX_LABEL || expected != bounded_label(children)? {
        return None;
    }
    let len = expected.chars().count();
    let mut ranges = Vec::new();
    for member in members.split(',') {
        let (start, end) = member.split_once(':')?;
        let (start, end) = (start.parse().ok()?, end.parse().ok()?);
        if start >= end
            || end > len
            || ranges
                .last()
                .is_some_and(|previous: &Range<usize>| previous.end >= start)
            || ranges.len() == MAX_RUNS
        {
            return None;
        }
        ranges.push(start..end);
    }
    (!ranges.is_empty()).then_some((occurrence, ranges))
}

pub(super) fn seal(document: &mut Document) -> NativeLinkLayout {
    let mut layout = NativeLinkLayout::default();
    let mut budget = ReferenceWorkBudget::new(ReferenceScanLimits::default());
    let _ = scan_navigation_scope_with_budget(
        document,
        ReferenceScope::Document,
        &mut budget,
        NavigationScanOptions {
            targets: false,
            entry_sets: false,
            ..Default::default()
        },
        |event, _| {
            if let NavigationEvent::Link(link) = event
                && let Inline::Link {
                    title: Some(title),
                    children,
                    ..
                } = link.link
                && is_marker(title)
            {
                let Some(origin) = link.location.to_owned() else {
                    return ControlFlow::Continue(());
                };
                if layout.receipts.len() < MAX_RECEIPTS
                    && valid_target(link.target)
                    && let Some((occurrence, members)) = decode(title, children)
                {
                    layout.receipts.push(LinkLayoutReceipt {
                        occurrence,
                        members,
                        origin,
                        target: link.target.clone(),
                        expected_children: children.clone(),
                    });
                } else if layout.restrictions.len() < MAX_RESTRICTIONS {
                    layout.restrictions.push(NativeLinkRestriction {
                        origin,
                        target: link.target.clone(),
                    });
                } else {
                    return ControlFlow::Break(());
                }
            }
            ControlFlow::Continue(())
        },
    );
    let mut located = MarkedTargets::default();
    for target in layout.receipts.iter().map(|receipt| &receipt.target).chain(
        layout
            .restrictions
            .iter()
            .map(|restriction| &restriction.target),
    ) {
        located.count(target);
    }

    // Existing cleanup visits the entire document. During that same walk,
    // count matches only for the bounded proven prefix. Later or restricted
    // duplicates therefore invalidate their own alleged occurrence without
    // revoking independent earlier proofs when the budget runs out.
    let mut occurrences: HashMap<_, u8> = layout
        .receipts
        .iter()
        .map(|receipt| (receipt.occurrence, 0))
        .collect();
    let mut cleanup = Remove {
        occurrences: &mut occurrences,
        markers: MarkedTargets::default(),
    };
    cleanup.visit_document_mut(document);
    layout.restrict_unidentified = cleanup.markers.external != located.external;
    layout.restrict_unidentified_email = cleanup.markers.email != located.email;
    layout.receipts.retain(|receipt| {
        if occurrences.get(&receipt.occurrence) == Some(&1) {
            return true;
        }
        if layout.restrictions.len() < MAX_RESTRICTIONS {
            layout.restrictions.push(NativeLinkRestriction {
                origin: receipt.origin.clone(),
                target: receipt.target.clone(),
            });
        } else if matches!(receipt.target, LinkTarget::Email { .. }) {
            layout.restrict_unidentified_email = true;
        } else {
            layout.restrict_unidentified = true;
        }
        false
    });
    layout
}

#[derive(Default)]
struct MarkedTargets {
    external: usize,
    email: usize,
}

impl MarkedTargets {
    fn count(&mut self, target: &LinkTarget) {
        if matches!(target, LinkTarget::Email { .. }) {
            self.email += 1;
        } else {
            // Native author markers currently cover only outbound targets.
            // Keep the existing generic fallback for other marker types.
            self.external += 1;
        }
    }
}

struct Remove<'a> {
    occurrences: &'a mut HashMap<u32, u8>,
    markers: MarkedTargets,
}

impl VisitMut for Remove<'_> {
    fn visit_inline_mut(&mut self, inline: &mut Inline) {
        if let Inline::Link { target, title, .. } = inline
            && let Some(marker) = title.as_deref().filter(|title| is_marker(title))
        {
            self.markers.count(target);
            if let Some(count) = occurrence(marker).and_then(|key| self.occurrences.get_mut(&key)) {
                *count = count.saturating_add(1);
            }
            *title = None;
        }
        visit::walk_inline_mut(self, inline);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mant_ir::{
        Block, DocumentMeta, DocumentSource, InlineLayout, LayoutHint, LinkTarget, SourceFormat,
    };

    #[test]
    fn malformed_targets_keep_their_own_restrictions_not_positive_receipts() {
        let children = vec![Inline::Text {
            value: "ZYU".into(),
        }];
        let mut document = fixture_document(
            [
                LinkTarget::External {
                    uri: "foo.html".into(),
                },
                LinkTarget::Email {
                    address: "alice".into(),
                },
                LinkTarget::External {
                    uri: "https://example.test".into(),
                },
                LinkTarget::Email {
                    address: "a@example.test".into(),
                },
            ]
            .into_iter()
            .enumerate()
            .map(|(owner, target)| Inline::Link {
                title: Some(marker(owner, &children, Some(3), &[0..1, 2..3])),
                target,
                children: children.clone(),
            })
            .collect(),
        );
        let layout = seal(&mut document);
        assert_eq!(
            layout
                .receipts
                .iter()
                .map(|r| r.occurrence)
                .collect::<Vec<_>>(),
            [2, 3]
        );
        assert_eq!(layout.restrictions.len(), 2);
        assert!(!layout.restrict_unidentified && !layout.restrict_unidentified_email);
    }

    #[test]
    fn a_late_duplicate_revokes_only_its_own_membership() {
        // Synthetic sealed input, not a parser fixture: test the uniqueness
        // check where a later receipt no longer fits the positive budget.
        let pieces = [Inline::Text {
            value: "ZYU".into(),
        }];
        let inline = |owner| Inline::Link {
            title: Some(marker(owner, &pieces, Some(3), &[0..1, 2..3])),
            target: LinkTarget::External {
                uri: "https://one.test".into(),
            },
            children: pieces.to_vec(),
        };
        let mut children: Vec<_> = (0..MAX_RECEIPTS).map(inline).collect();
        children.push(inline(0));
        let mut document = fixture_document(children);
        let layout = seal(&mut document);
        assert_eq!(layout.receipts.len(), MAX_RECEIPTS - 1);
        assert!(
            layout
                .receipts
                .iter()
                .all(|receipt| receipt.occurrence != 0)
        );
        assert_eq!(layout.restrictions.len(), 2);
        assert!(!layout.restrict_unidentified);
        let Block::Paragraph { children, .. } = &document.blocks[0] else {
            unreachable!()
        };
        assert!(
            children
                .iter()
                .all(|inline| matches!(inline, Inline::Link { title: None, .. }))
        );
    }
    fn fixture_document(children: Vec<Inline>) -> Document {
        Document {
            parser: None,
            source: DocumentSource {
                format: SourceFormat::Mdoc,
                path: None,
            },
            meta: DocumentMeta::default(),
            heading: None,
            fragment_aliases: Vec::new(),
            diagnostics: Vec::new(),
            blocks: vec![Block::Paragraph {
                children,
                inline_layout: InlineLayout::default(),
                layout: LayoutHint::default(),
                source: None,
            }],
            sections: Vec::new(),
        }
    }
}
