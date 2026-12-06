//! Render-only membership for one validated legacy link occurrence.
#[cfg(feature = "native-link-layout")]
use mant_ir::LinkLayoutReceipt;
use mant_ir::{Document, Inline, LinkTarget};
use std::{collections::HashMap, ops::Range};

#[derive(Default)]
pub(super) struct LinkMembers {
    membership: HashMap<usize, Vec<Range<usize>>>,
    restrict_unidentified: bool,
    restrict_unidentified_email: bool,
}

impl LinkMembers {
    #[cfg(feature = "native-link-layout")]
    pub(super) fn from_layout(
        document: Option<&Document>,
        layout: Option<&mant_render::NativeLinkLayout>,
    ) -> Self {
        let Some(layout) = layout else {
            return Self::default();
        };
        let (mut members, _) = Self::collect(document, layout.receipts());
        members.restrict_unidentified |= layout.restrict_unidentified();
        members.restrict_unidentified_email |= layout.restrict_unidentified_email();
        for restriction in layout.restrictions() {
            let Some(target) = document
                .and_then(|doc| restriction.origin.resolve_link(doc))
                .and_then(|link| match link {
                    Inline::Link { target, .. } if target == &restriction.target => Some(target),
                    _ => None,
                })
            else {
                // SourceBoundLinkLayout cannot name another document; a
                // failed structural check cannot be interpreted as Whole.
                members.restrict_kind(&restriction.target);
                continue;
            };
            members
                .membership
                .insert(std::ptr::from_ref(target).addr(), Vec::new());
        }
        members
    }

    #[cfg(all(test, feature = "native-link-layout"))]
    pub(super) fn validate(
        document: Option<&Document>,
        receipts: &[LinkLayoutReceipt],
    ) -> Option<Self> {
        let (members, accepted) = Self::collect(document, receipts);
        accepted.then_some(members)
    }

    #[cfg(feature = "native-link-layout")]
    fn collect(document: Option<&Document>, receipts: &[LinkLayoutReceipt]) -> (Self, bool) {
        let mut ranges: HashMap<usize, Vec<Range<usize>>> = HashMap::new();
        let mut occurrences = HashMap::new();
        let mut budget = 1024 * 1024;
        let mut supported = receipts.len() <= 1000;
        let mut restricted = Self::default();
        // Inspect only target kinds beyond the work cap; never resolve their
        // potentially expensive paths or retain their receipt data.
        for receipt in receipts.iter().skip(1000) {
            restricted.restrict_kind(&receipt.target);
        }
        for receipt in receipts.iter().take(1000) {
            let Some(Inline::Link {
                target, children, ..
            }) = document.and_then(|document| receipt.origin.resolve_link(document))
            else {
                supported = false;
                restricted.restrict_kind(&receipt.target);
                continue;
            };
            // The paired loader supplies this position. An unrecognized
            // origin/target cannot disable a different source link.
            let supported_target = match target {
                LinkTarget::External { uri } => mant_ir::is_valid_external_uri(uri),
                LinkTarget::Email { .. } => {
                    super::inline::local_link_target(target, None).is_some()
                }
                _ => false,
            };
            if target != &receipt.target {
                supported = false;
                restricted.restrict_kind(&receipt.target);
                continue;
            }
            let address = std::ptr::from_ref(target).addr();
            let repeated = occurrences.insert(receipt.occurrence, address);
            if let Some(earlier) = repeated
                && let Some(members) = ranges.get_mut(&earlier)
            {
                members.clear();
            }
            let mut actual = String::new();
            let mut expected = String::new();
            let representable = supported_target
                && repeated.is_none()
                && !ranges.contains_key(&address)
                && (1..=1024).contains(&receipt.members.len())
                && receipt
                    .members
                    .windows(2)
                    .all(|pair| pair[0].end < pair[1].start)
                && checked_text(children, &mut actual, &mut budget, 64)
                && checked_text(&receipt.expected_children, &mut expected, &mut budget, 64)
                && children == &receipt.expected_children
                && whole_members(&actual, &receipt.members);
            // Do not make the document unreadable, or accidentally revive
            // foreign glyph clicks from the legacy wrapper. A matched but
            // unsupported origin keeps its text, with no clickable cells.
            let members = if representable {
                receipt.members.clone()
            } else {
                Vec::new()
            };
            ranges.insert(address, members);
            supported &= representable;
        }
        (
            Self {
                membership: ranges,
                restrict_unidentified: restricted.restrict_unidentified,
                restrict_unidentified_email: restricted.restrict_unidentified_email,
            },
            supported,
        )
    }

    #[cfg(feature = "native-link-layout")]
    fn restrict_kind(&mut self, target: &LinkTarget) {
        match target {
            LinkTarget::External { .. } => self.restrict_unidentified = true,
            LinkTarget::Email { .. } => self.restrict_unidentified_email = true,
            _ => {}
        }
    }

    pub(super) fn validate_continuations(&mut self, document: &Document) {
        struct Validate<'a> {
            document: &'a Document,
            membership: &'a mut HashMap<usize, Vec<Range<usize>>>,
        }
        impl<'ir> mant_ir::visit::Visit<'ir> for Validate<'ir> {
            fn visit_inline(&mut self, inline: &'ir Inline) {
                if let Inline::ExternalLinkContinuation { target, .. } = inline
                    && inline.external_link_owner(self.document).is_none()
                {
                    self.membership
                        .insert(std::ptr::from_ref(target).addr(), Vec::new());
                }
                mant_ir::visit::walk_inline(self, inline);
            }
        }
        use mant_ir::visit::Visit;
        Validate {
            document,
            membership: &mut self.membership,
        }
        .visit_document(document);
    }

    pub(super) fn cursor(&self) -> MemberCursor<'_> {
        MemberCursor {
            membership: &self.membership,
            restrict_unidentified: self.restrict_unidentified,
            restrict_unidentified_email: self.restrict_unidentified_email,
            positions: HashMap::new(),
        }
    }
}

#[cfg(feature = "native-link-layout")]
fn checked_text(nodes: &[Inline], text: &mut String, budget: &mut usize, depth: usize) -> bool {
    if depth == 0 || nodes.len() > *budget {
        return false;
    }
    *budget -= nodes.len();
    for node in nodes {
        let value = match node {
            Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
                value.as_str()
            }
            Inline::LineBreak { .. } => "\n",
            Inline::Anchor {
                id,
                fragment_aliases,
                ..
            } => {
                let cost = fragment_aliases
                    .iter()
                    .fold(id.as_str().len(), |cost, alias| {
                        cost.saturating_add(alias.to_string().len())
                            .saturating_add(1)
                    });
                if cost > *budget {
                    return false;
                }
                *budget -= cost;
                continue;
            }
            // Nested competing targets are not part of this first contract.
            Inline::ExternalLinkContinuation { .. } | Inline::Link { .. } => return false,
            Inline::Strong { children } | Inline::Emphasis { children } => {
                if !checked_text(children, text, budget, depth - 1) {
                    return false;
                }
                continue;
            }
        };
        if value.len() > *budget {
            return false;
        }
        *budget -= value.len();
        text.push_str(value);
    }
    true
}

#[cfg(feature = "native-link-layout")]
fn whole_members(text: &str, members: &[Range<usize>]) -> bool {
    if members.iter().any(|r| r.start >= r.end) {
        return false;
    }
    let mut offsets = members.iter().flat_map(|r| [r.start, r.end]).peekable();
    let mut scalar = 0;
    for glyph in mant_render::cells::graphemes(text) {
        if offsets.peek() == Some(&scalar) {
            offsets.next();
        }
        scalar += glyph.text().chars().count();
        if offsets.peek().is_some_and(|offset| *offset < scalar) {
            return false;
        }
    }
    if offsets.peek() == Some(&scalar) {
        offsets.next();
    }
    offsets.next().is_none()
}

pub(super) struct MemberCursor<'a> {
    membership: &'a HashMap<usize, Vec<Range<usize>>>,
    restrict_unidentified: bool,
    restrict_unidentified_email: bool,
    positions: HashMap<usize, (usize, usize)>,
}

impl MemberCursor<'_> {
    pub(super) fn emit<'text>(
        &mut self,
        target: Option<&'text LinkTarget>,
        text: &'text str,
        mut emit: impl FnMut(Option<&'text LinkTarget>, &'text str),
    ) {
        let Some((address, target, ranges)) = target.and_then(|target| {
            let address = std::ptr::from_ref(target).addr();
            Some((address, target, self.membership.get(&address)?))
        }) else {
            let restricted = match target {
                Some(LinkTarget::External { .. }) => self.restrict_unidentified,
                Some(LinkTarget::Email { .. }) => self.restrict_unidentified_email,
                _ => false,
            };
            emit(if restricted { None } else { target }, text);
            return;
        };
        if ranges.is_empty() {
            emit(None, text);
            return;
        }
        let (scalar, index) = self.positions.entry(address).or_default();
        let mut start = 0;
        let mut admitted = ranges
            .get(*index)
            .is_some_and(|range| range.contains(scalar));
        for (offset, _) in text.char_indices() {
            while ranges.get(*index).is_some_and(|range| *scalar >= range.end) {
                *index += 1;
            }
            let owned = ranges
                .get(*index)
                .is_some_and(|range| range.contains(scalar));
            if owned != admitted {
                if start < offset {
                    emit(admitted.then_some(target), &text[start..offset]);
                }
                start = offset;
                admitted = owned;
            }
            *scalar += 1;
        }
        if start < text.len() {
            emit(admitted.then_some(target), &text[start..]);
        }
    }
}

#[cfg(all(test, feature = "native-link-layout"))]
mod tests {
    use super::*;
    use crate::document::{DocumentView, RenderedSelection, TextPosition};
    use mant_ir::{
        Block, ContentBlockStep, ContentInlineRoot, ContentLocation, DocumentMeta, DocumentSource,
        ResolvedContent, SourceFormat,
    };

    fn external() -> LinkTarget {
        LinkTarget::External {
            uri: "https://example.test".into(),
        }
    }

    fn email() -> LinkTarget {
        LinkTarget::Email {
            address: "a@example.test".into(),
        }
    }

    fn fixture() -> (ResolvedContent, Vec<LinkLayoutReceipt>) {
        let targets = [external(), external(), email()];
        let labels = ["ZYU", "WEB", "MAIL"];
        let mut children = Vec::new();
        for (target, label) in targets.iter().zip(labels) {
            if !children.is_empty() {
                children.push(Inline::Text { value: " ".into() });
            }
            children.push(Inline::Link {
                target: target.clone(),
                title: None,
                children: vec![Inline::Text {
                    value: label.into(),
                }],
            });
        }
        let receipt = LinkLayoutReceipt {
            origin: ContentLocation::Content {
                sections: vec![],
                blocks: vec![ContentBlockStep::Block { index: 0 }],
                root: ContentInlineRoot::Inlines,
                path: vec![0],
            },
            occurrence: 1,
            target: external(),
            expected_children: vec![Inline::Text {
                value: "ZYU".into(),
            }],
            members: vec![0..1, 2..3],
        };
        let document = Document {
            parser: None,
            source: DocumentSource {
                format: SourceFormat::Markdown,
                path: None,
            },
            meta: DocumentMeta::default(),
            heading: None,
            fragment_aliases: vec![],
            diagnostics: vec![],
            blocks: vec![Block::Paragraph {
                children,
                inline_layout: mant_ir::InlineLayout::default(),
                layout: mant_ir::LayoutHint::default(),
                source: None,
            }],
            sections: vec![],
        };
        (
            ResolvedContent {
                label: "fixture".into(),
                address: None,
                document: Some(document),
                tldr: None,
            },
            vec![receipt],
        )
    }

    fn check(bundle: &ResolvedContent, receipts: &[LinkLayoutReceipt], web: bool, mail: bool) {
        check_links(bundle, receipts, true, web, mail);
    }

    fn check_links(
        bundle: &ResolvedContent,
        receipts: &[LinkLayoutReceipt],
        split: bool,
        web: bool,
        mail: bool,
    ) {
        let (members, _) = LinkMembers::collect(bundle.document.as_ref(), receipts);
        let view = DocumentView::build(bundle, members);
        let rendered = view.render(80);
        for (label, hits) in [
            ("ZYU", vec![split, false, split]),
            ("WEB", vec![web; 3]),
            ("MAIL", vec![mail; 4]),
        ] {
            let [found] = rendered.search(label).try_into().unwrap();
            let activation = view
                .activation_target(&if label == "MAIL" { email() } else { external() })
                .unwrap();
            for (offset, expected) in hits.into_iter().enumerate() {
                assert_eq!(
                    rendered.link_target_at(found.row, found.start_column + offset),
                    expected.then_some(&activation),
                    "{label} at {offset}"
                );
            }
        }
        if let [bad] = &rendered.search("BAD")[..] {
            for offset in 0..3 {
                assert_eq!(
                    rendered.link_target_at(bad.row, bad.start_column + offset),
                    None
                );
            }
        }
        let [first] = rendered.search("ZYU").try_into().unwrap();
        let [last] = rendered.search("MAIL").try_into().unwrap();
        assert_eq!(
            rendered.selected_text(RenderedSelection {
                anchor: TextPosition {
                    row: first.row,
                    column: first.start_column
                },
                focus: TextPosition {
                    row: last.row,
                    column: last.end_column - 1
                },
            }),
            "ZYU WEB MAIL"
        );
    }

    #[test]
    fn unidentified_receipts_restrict_expected_kind_only() {
        let (bundle, genuine) = fixture();
        for expected in [external(), email()] {
            for mismatch in [false, true] {
                let mut receipts = genuine.clone();
                let mut bad = genuine[0].clone();
                bad.occurrence = 2;
                bad.target = expected.clone();
                if mismatch {
                    // Resolve to the other kind, which must stay unaffected.
                    if let ContentLocation::Content { path, .. } = &mut bad.origin {
                        *path = vec![if matches!(expected, LinkTarget::External { .. }) {
                            4
                        } else {
                            2
                        }];
                    }
                } else if let ContentLocation::Content { path, .. } = &mut bad.origin {
                    *path = vec![99];
                }
                receipts.push(bad);
                check(
                    &bundle,
                    &receipts,
                    matches!(expected, LinkTarget::Email { .. }),
                    matches!(expected, LinkTarget::External { .. }),
                );
            }
        }
    }

    #[test]
    fn malformed_but_identified_receipts_restrict_only_their_own_link() {
        for target in [
            LinkTarget::External {
                uri: "foo.html".into(),
            },
            LinkTarget::Email {
                address: "alice".into(),
            },
        ] {
            let (mut bundle, mut receipts) = fixture();
            let document = bundle.document.as_mut().unwrap();
            let Block::Paragraph { children, .. } = &mut document.blocks[0] else {
                unreachable!()
            };
            let mut receipt = receipts[0].clone();
            receipt.occurrence = 2;
            receipt.target = target.clone();
            let ContentLocation::Content { path, .. } = &mut receipt.origin else {
                unreachable!()
            };
            *path = vec![u32::try_from(children.len()).unwrap()];
            receipt.expected_children = vec![Inline::Text {
                value: "BAD".into(),
            }];
            children.push(Inline::Link {
                target,
                title: None,
                children: receipt.expected_children.clone(),
            });
            receipts.push(receipt);
            let bad = receipts.last().unwrap();
            let (members, accepted) = LinkMembers::collect(bundle.document.as_ref(), &receipts);
            let Some(Inline::Link { target, .. }) =
                bad.origin.resolve_link(bundle.document.as_ref().unwrap())
            else {
                unreachable!()
            };
            assert!(!accepted);
            assert_eq!(
                members.membership.get(&std::ptr::from_ref(target).addr()),
                Some(&Vec::new())
            );
            check(&bundle, &receipts, true, true);
            // An exact but malformed receipt with a duplicate owner still
            // revokes that owner's positive proof, never another occurrence.
            receipts.last_mut().unwrap().occurrence = receipts[0].occurrence;
            check_links(&bundle, &receipts, false, true, true);
        }
    }

    #[test]
    fn overflow_restricts_only_kinds_in_unresolved_tail() {
        let (bundle, genuine) = fixture();
        for kind in [external(), email()] {
            let mut receipts = genuine.clone();
            // Unsupported origins in the retained prefix restrict no other kind.
            let mut filler = genuine[0].clone();
            filler.target = LinkTarget::Section {
                id: "unused".into(),
            };
            if let ContentLocation::Content { path, .. } = &mut filler.origin {
                *path = vec![99];
            }
            receipts.resize(1000, filler.clone());
            filler.target = kind.clone();
            receipts.push(filler);
            check(
                &bundle,
                &receipts,
                matches!(kind, LinkTarget::Email { .. }),
                matches!(kind, LinkTarget::External { .. }),
            );
        }
    }
}

#[cfg(test)]
mod continuation_tests {
    use crate::document::DocumentView;
    use mant_ir::{Inline, ResolvedContent};

    #[test]
    fn split_link_hits_require_a_bound_primary_in_the_document() {
        use mant_ir::{ContentLocation, LinkTarget, visit};

        struct Reject(RejectMode);
        #[derive(Clone, Copy)]
        enum RejectMode {
            Missing,
            Mismatched,
            NotFound,
        }
        impl visit::VisitMut for Reject {
            fn visit_inline_mut(&mut self, inline: &mut Inline) {
                if let Inline::ExternalLinkContinuation { target, owner, .. } = inline {
                    match self.0 {
                        RejectMode::Missing => *owner = None,
                        RejectMode::Mismatched => {
                            *target = LinkTarget::External {
                                uri: "https://example.test/unrelated".into(),
                            }
                        }
                        RejectMode::NotFound => {
                            *owner =
                                Some(Box::new(ContentLocation::DocumentHeading { path: vec![0] }));
                        }
                    }
                }
                visit::walk_inline_mut(self, inline);
            }
        }
        fn check(query: &ResolvedContent, active: bool) {
            let view = DocumentView::new(query);
            for width in [40, 78, 108] {
                let rendered = view.render(width);
                let [part]: [_; 1] = rendered.search("999").try_into().expect("visible text");
                assert_eq!(
                    rendered
                        .link_target_at(part.row, part.start_column)
                        .is_some(),
                    active,
                    "{width} columns: {part:?}"
                );
            }
        }

        let source = include_bytes!(
            "../../../mant-codec/src/mandoc/tests/annotation_ownership/split_rfc_head.1"
        );
        let native = mant_loader::load_roff_bytes(source).expect("parse exact split RFC source");
        let mut document = native.document.clone().expect("document");

        check(&native, true);
        for policy in [
            RejectMode::Missing,
            RejectMode::Mismatched,
            RejectMode::NotFound,
        ] {
            use visit::VisitMut;
            document.clone_from(native.document.as_ref().unwrap());
            Reject(policy).visit_document_mut(&mut document);
            let mut supplied = native.clone();
            supplied.document = Some(document.clone());
            check(&supplied, false);
        }
    }
}
