//! Executed man HP/headless-IP pairs, retaining their original block geometry.
//!
//! Source positions select no owner here: expanded macros can share them. The
//! real sibling dispatch records two parse-local markers, and only the actual
//! IP execution completes the witness. Preparation consumes that pair once.

use std::collections::HashMap;

use mant_ir::{Block, DefinitionItem, Inline, LayoutHint, SourceSpan};

#[cfg(feature = "roff")]
use super::evidence::head_content;
use super::groups::native_inline_owner;

struct HeadWitness {
    key: usize,
    literal: bool,
    source: Option<SourceSpan>,
    children: Vec<Inline>,
    layout: LayoutHint,
    operands: Vec<super::NativeOperand>,
}

struct PairWitness {
    head: HeadWitness,
    body_key: usize,
    body_source: Option<SourceSpan>,
}

/// Optional source evidence for semantic ownership, never formatter state.
#[derive(Default)]
pub(crate) struct HangingOwnerEvidence {
    #[cfg(feature = "roff")]
    pending: HashMap<usize, HeadWitness>,
    pairs: HashMap<usize, PairWitness>,
}

impl HangingOwnerEvidence {
    #[cfg(feature = "roff")]
    pub(super) fn receiver_of_proved_head(&self, key: usize, block: &Block) -> Option<usize> {
        let witness = self.pairs.get(&key)?;
        witness.head.matches(block).then_some(witness.body_key)
    }

    #[cfg(feature = "roff")]
    pub(super) fn discard_pair(&mut self, key: usize) {
        self.pairs.remove(&key);
    }

    #[cfg(feature = "roff")]
    pub(super) fn rebase_published_head(
        &mut self,
        key: usize,
        children: &[Inline],
        publication: &super::InlinePublication,
    ) -> bool {
        if let Some(pair) = self.pairs.get_mut(&key) {
            if let Some(lost_key) =
                publication.rebase_operands(&mut pair.head.operands, &pair.head.children, children)
            {
                pair.head.children = head_content(&[children]).pop().unwrap_or_default();
                return lost_key;
            }
            // An untracked edit must not turn a constrained head into an
            // unconstrained lexical candidate for this definition pair.
            let lost_operands = !pair.head.operands.is_empty();
            self.pairs.remove(&key);
            return lost_operands;
        }
        false
    }
    /// Preserve only an already matching execution proof through a producer
    /// reading transform. A changed/mismatching head cannot acquire evidence
    /// merely because its normalized text resembles a captured head.
    #[cfg(feature = "roff")]
    pub(crate) fn transform_literal_head(
        &mut self,
        block: &mut Block,
        transform: impl FnOnce(&mut Block) -> usize,
    ) {
        let key = match block {
            Block::Preformatted { children, .. } => native_inline_owner(children),
            _ => None,
        };
        let matches = key
            .and_then(|key| self.pairs.get(&key))
            .is_some_and(|witness| witness.head.matches(block));
        let removed_bytes = transform(block);
        if removed_bytes == 0 {
            return;
        }
        // A transform cannot rehabilitate an already invalid witness even if
        // the resulting content happens to equal its old snapshot.
        if !matches {
            if let Some(key) = key {
                self.pairs.remove(&key);
            }
            return;
        }
        if let Some(witness) = key.and_then(|key| self.pairs.get_mut(&key))
            && let Block::Preformatted {
                children, layout, ..
            } = block
        {
            witness.head.children = head_content(std::slice::from_ref(children))
                .pop()
                .unwrap_or_default();
            witness.head.layout = *layout;
            witness.head.operands.retain_mut(|operand| {
                operand.bytes.start = operand.bytes.start.saturating_sub(removed_bytes);
                operand.bytes.end = operand.bytes.end.saturating_sub(removed_bytes);
                !operand.bytes.is_empty()
            });
        }
    }

    /// Called after HP actually produced one paragraph, with the driver's
    /// immediate next sibling. A predicted IP alone is not a completed pair.
    #[cfg(feature = "roff")]
    pub(crate) fn head(
        &mut self,
        block: &mut Block,
        key: usize,
        next_key: usize,
        mut captured: super::CapturedHeadOperands,
    ) {
        let literal = matches!(block, Block::Preformatted { .. });
        let (Block::Paragraph {
            children,
            layout,
            source,
            ..
        }
        | Block::Preformatted {
            children,
            layout,
            source,
            ..
        }) = block
        else {
            return;
        };
        let visible = mant_ir::inline_plain_text(children);
        if captured.text != visible && !captured.operands.is_empty() {
            // post_HP() closes the no-fill BODY (man_term.c). The literal
            // block owns that final row implicitly, but capture records the
            // explicit terminator. No displaced ink or interior row can
            // acquire lexical authority by losing the accepted receipts.
            if !literal || captured.text.strip_suffix('\n') != Some(visible.as_str()) {
                return;
            }
            captured.operands.retain_mut(|operand| {
                operand.bytes.end = operand.bytes.end.min(visible.len());
                operand.bytes.start < operand.bytes.end
            });
        }
        self.pending.insert(
            next_key,
            HeadWitness {
                key,
                literal,
                source: *source,
                children: head_content(std::slice::from_ref(children))
                    .pop()
                    .unwrap_or_default(),
                layout: *layout,
                operands: captured.operands,
            },
        );
        super::groups::mark_native_inline_owner(children, key);
    }

    /// Used only after `matches()` has proved this exact head/body pair.
    pub(super) fn operands(&self, head: &Block) -> &[super::NativeOperand] {
        let (Block::Paragraph { children, .. } | Block::Preformatted { children, .. }) = head
        else {
            return &[];
        };
        native_inline_owner(children)
            .and_then(|key| self.pairs.get(&key))
            .map_or(&[], |witness| witness.head.operands.as_slice())
    }

    /// Called after the proven IP really executed. Keep its entire description
    /// in place; only an existing direct inline carrier holds the private mark.
    #[cfg(feature = "roff")]
    pub(crate) fn body(&mut self, item: &mut DefinitionItem, key: usize) {
        let Some(head) = self.pending.remove(&key) else {
            return;
        };
        if head_content(&item.terms)
            .iter()
            .any(|term| !term.is_empty())
        {
            return;
        }
        let source = item.source;
        let Some(children) = body_carrier_mut(&mut item.description) else {
            return;
        };
        if mant_ir::inline_plain_text(children).trim().is_empty() {
            return;
        }
        super::groups::mark_native_inline_owner(children, key);
        self.pairs.insert(
            head.key,
            PairWitness {
                head,
                body_key: key,
                body_source: source,
            },
        );
    }

    pub(super) fn matches(&self, head: &Block, body: &DefinitionItem) -> bool {
        let (Block::Paragraph { children, .. } | Block::Preformatted { children, .. }) = head
        else {
            return false;
        };
        let Some(key) = native_inline_owner(children) else {
            return false;
        };
        let Some(witness) = self.pairs.get(&key) else {
            return false;
        };
        witness.head.matches(head)
            && body.source == witness.body_source
            && body_carrier(&body.description).and_then(native_inline_owner)
                == Some(witness.body_key)
    }

    /// Drop only this handoff's markers before public form paths are captured.
    /// Native declaration-group markers inside descriptions remain available.
    pub(super) fn consume(head: &mut Block, body: &mut DefinitionItem) {
        if let Block::Paragraph { children, .. } | Block::Preformatted { children, .. } = head {
            remove_marker(children);
        }
        if let Some(children) = body_carrier_mut(&mut body.description) {
            remove_marker(children);
        }
    }
}

impl HeadWitness {
    fn matches(&self, block: &Block) -> bool {
        let (Block::Paragraph {
            children,
            layout,
            source,
            ..
        }
        | Block::Preformatted {
            children,
            layout,
            source,
            ..
        }) = block
        else {
            return false;
        };
        native_inline_owner(children) == Some(self.key)
            && matches!(block, Block::Preformatted { .. }) == self.literal
            && *source == self.source
            && *layout == self.layout
            && super::evidence::inline_matches(children, &self.children, false)
    }
}

fn remove_marker(children: &mut Vec<Inline>) {
    let Some(key) = native_inline_owner(children) else {
        return;
    };
    children.retain(|inline| native_inline_owner(std::slice::from_ref(inline)) != Some(key));
}

/// Spacing can precede the direct prose carrier, but a table, another owner or
/// any structural block cannot be searched through to obtain a convenient mark.
fn body_carrier(blocks: &[Block]) -> Option<&[Inline]> {
    match blocks
        .iter()
        .find(|block| !matches!(block, Block::VerticalSpace { .. }))?
    {
        Block::Paragraph { children, .. } | Block::Preformatted { children, .. } => Some(children),
        _ => None,
    }
}

fn body_carrier_mut(blocks: &mut [Block]) -> Option<&mut Vec<Inline>> {
    match blocks
        .iter_mut()
        .find(|block| !matches!(block, Block::VerticalSpace { .. }))?
    {
        Block::Paragraph { children, .. } | Block::Preformatted { children, .. } => Some(children),
        _ => None,
    }
}

#[cfg(all(test, feature = "roff"))]
mod tests;
