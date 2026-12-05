//! Seal split-link source identities against the final authoritative document.
use std::{collections::HashMap, ops::ControlFlow};

use mant_ir::{
    ContentLocation, Document, Inline, NavigationEvent, NavigationScanOptions, ReferenceLinkFilter,
    ReferenceScanLimits, ReferenceScope, ReferenceTargetType, ReferenceWorkBudget,
    scan_navigation_scope_with_budget,
    visit::{self, Visit, VisitMut},
};

// A split link may also carry a separate native layout receipt; preserve it.
const TOKEN: &str = "\0mant:split-primary:";

pub(super) fn pending_primary(key: u32, title: Option<String>) -> String {
    format!("{TOKEN}{key};{}", title.unwrap_or_default())
}

pub(super) fn pending_owner(key: u32) -> ContentLocation {
    // Native manuals have no document heading. This scratch coordinate can
    // never resolve until the sealer replaces it with an authoritative path.
    ContentLocation::DocumentHeading {
        path: vec![u32::MAX, key],
    }
}

fn provisional_key(owner: &ContentLocation) -> Option<u32> {
    match owner {
        ContentLocation::DocumentHeading { path } => match path.as_slice() {
            [u32::MAX, key] => Some(*key),
            _ => None,
        },
        _ => None,
    }
}

fn primary(title: &str) -> Option<(u32, &str)> {
    let (key, title) = title.strip_prefix(TOKEN)?.split_once(';')?;
    Some((key.parse().ok()?, title))
}

pub(super) fn seal(document: &mut Document) {
    #[derive(Default)]
    struct Markers {
        counts: HashMap<u32, usize>,
        pending: bool,
    }
    impl<'ir> Visit<'ir> for Markers {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            match inline {
                Inline::Link {
                    title: Some(title), ..
                } => {
                    if let Some((key, _)) = primary(title) {
                        *self.counts.entry(key).or_default() += 1;
                    }
                }
                Inline::ExternalLinkContinuation {
                    owner: Some(owner), ..
                } => {
                    self.pending |= provisional_key(owner).is_some();
                }
                _ => {}
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut markers = Markers::default();
    markers.visit_document(document);
    if !markers.pending && markers.counts.is_empty() {
        return;
    }
    let mut positions = HashMap::new();
    let mut budget = ReferenceWorkBudget::new(ReferenceScanLimits::default());
    if markers.pending {
        let _ = scan_navigation_scope_with_budget(
            document,
            ReferenceScope::Document,
            &mut budget,
            NavigationScanOptions {
                links: ReferenceLinkFilter::from_types(&[ReferenceTargetType::External]),
                targets: false,
                entry_sets: false,
                ..Default::default()
            },
            |event, _| {
                if let NavigationEvent::Link(link) = event
                    && let Inline::Link {
                        title: Some(title), ..
                    } = link.link
                    && let Some((key, _)) = primary(title)
                    && markers.counts.get(&key) == Some(&1)
                    && let Some(location) = link.location.to_owned()
                {
                    positions.insert(key, location);
                }
                ControlFlow::Continue(())
            },
        );
    }

    struct Seal<'a>(&'a HashMap<u32, ContentLocation>);
    impl VisitMut for Seal<'_> {
        fn visit_inline_mut(&mut self, inline: &mut Inline) {
            match inline {
                Inline::Link { title, .. } => {
                    if let Some((_, retained)) = title.as_deref().and_then(primary) {
                        *title = (!retained.is_empty()).then(|| retained.to_owned());
                    }
                }
                Inline::ExternalLinkContinuation { owner, .. } => {
                    if let Some(key) = owner.as_deref().and_then(provisional_key) {
                        *owner = self.0.get(&key).cloned().map(Box::new);
                    }
                }
                _ => {}
            }
            visit::walk_inline_mut(self, inline);
        }
    }
    Seal(&positions).visit_document_mut(document);
}
