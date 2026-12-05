//! Borrow effective BODY content, navigation carriers and resolved boundaries.
use super::phrasing::{DefinitionHead, InlineRoot, has_math_syntax, render_roots};
use crate::encode::math_markdown::RenderOptions;
use crate::encode::{
    MarkdownInlineProjection,
    blocks::render_block,
    mapped::{BlockSyntax, MappedText},
};
use mant_ir::{Block, DefinitionBodyRef, DefinitionItem, InlineContentRef};

/// Keep the first effective BODY block and its already executed boundary
/// together. `VerticalSpace`'s distance can simplify in `CommonMark`, but its
/// paragraph boundary cannot disappear when an empty output block is skipped.
pub(super) struct DefinitionBody<'a> {
    pub(super) blocks: Vec<MappedText>,
    pub(super) first_prose: Option<Vec<InlineRoot<'a>>>,
    pub(super) navigation: Vec<InlineRoot<'a>>,
    pub(super) first_block: Option<&'a Block>,
    pub(super) leading_space: bool,
    pub(super) carriers: MappedText,
    pub(super) pending_space: bool,
}

impl<'a> DefinitionBody<'a> {
    fn push_prose(
        &mut self,
        block: &'a Block,
        rendered: MappedText,
        destinations: &mut Vec<InlineRoot<'a>>,
    ) {
        if self.blocks.is_empty() {
            self.first_prose = Some(std::mem::take(destinations));
            self.first_block = Some(block);
            self.blocks.push(rendered);
        } else if let Some(rendered) = rendered.nonempty() {
            self.blocks.push(rendered);
            destinations.clear();
        }
    }

    fn finish_navigation(
        &mut self,
        destinations: Vec<InlineRoot<'a>>,
        head: &DefinitionHead<'_>,
        options: RenderOptions<'_>,
    ) {
        if self.blocks.is_empty() || head.has_output {
            self.navigation.extend(destinations);
        } else if !destinations.is_empty() {
            let markers = render_roots(destinations.iter(), options);
            self.blocks
                .first_mut()
                .expect("a physical BODY block")
                .append_navigation(&markers);
        }
    }
}

// Geometry selects the first IR block with a physical row. Math Markdown has
// an additional kind of effective prose: otherwise empty inline mathematics.
pub(super) fn output_start<'a>(
    item: &'a DefinitionItem,
    options: RenderOptions<'_>,
) -> Option<DefinitionBodyRef<'a>> {
    let physical = item.description_start();
    if options.math.is_none() {
        return physical;
    }
    let candidates = physical.map_or(item.description.as_slice(), |body| body.leading_blocks);
    let mut has_leading_spacing = false;
    for (block_index, block) in candidates.iter().enumerate() {
        has_leading_spacing |= mant_ir::geometry::block_gap(block) > 0;
        if let Block::Paragraph { children, .. } = block
            && has_math_syntax(children)
        {
            return Some(DefinitionBodyRef {
                block_index,
                leading_blocks: &candidates[..block_index],
                block,
                has_leading_spacing,
            });
        }
    }
    physical
}

fn render_prose_roots(roots: &[InlineRoot<'_>], options: RenderOptions<'_>) -> MappedText {
    let root = roots.last().expect("prose owns an inline root");
    MappedText::from(render_roots(roots.iter(), options))
        .syntax_site(BlockSyntax::Phrasing)
        .tail_grammar(BlockSyntax::Phrasing, root.open_row)
        .hard_rows(root.hard_rows)
}

pub(super) fn definition_body<'a>(
    item: &'a DefinitionItem,
    start: Option<DefinitionBodyRef<'a>>,
    options: RenderOptions<'_>,
    locations: Option<&dyn MarkdownInlineProjection>,
    track: bool,
    head: &DefinitionHead<'_>,
) -> DefinitionBody<'a> {
    let mut body = DefinitionBody {
        blocks: Vec::new(),
        first_prose: None,
        navigation: Vec::new(),
        first_block: None,
        leading_space: start.is_some_and(|body| body.has_leading_spacing),
        carriers: MappedText::default(),
        pending_space: false,
    };
    let mut destinations = Vec::new();
    let mut markers = None;
    for (index, block) in item.description.iter().enumerate() {
        body.pending_space |= mant_ir::geometry::block_gap(block) > 0;
        if body.blocks.is_empty() {
            // Selection stops at structural content even if this format
            // omits it. Later executed gaps still precede the first export
            // output; they must not collapse into an ordinary hard row.
            body.leading_space |= mant_ir::geometry::block_gap(block) > 0;
        }
        if start.is_none_or(|body| index < body.block_index) {
            // Borrow the transparent prefix at its original owner address.
            // In particular, an empty literal root with no authored row must
            // not become an empty fence which changes BODY selection.
            // Structural carriers still render below: no effective inline BODY
            // does not prove that a nested container has no positive boundary.
            if let Some(root) = inline_body_root(block, locations, options) {
                destinations.push(root);
                markers = None;
                continue;
            }
        }
        if matches!(block, Block::VerticalSpace { .. }) {
            continue;
        }
        if let Block::Paragraph {
            children,
            inline_layout,
            ..
        } = block
        {
            // Decoration receives the original root, never an assembled seam.
            let projected = InlineRoot::project(
                InlineContentRef {
                    content: children,
                    layout: inline_layout,
                },
                locations,
                options,
            );
            let has_output = projected.has_output;
            destinations.push(projected);
            markers = None;
            if !has_output {
                continue;
            }
            let mut rendered = render_prose_roots(&destinations, options);
            rendered.contribution.before = std::mem::take(&mut body.pending_space);
            body.push_prose(block, rendered, &mut destinations);
        } else if let Some(mut rendered) = render_block(
            block,
            options,
            locations,
            track,
            body.blocks
                .last()
                .map_or_else(BlockSyntax::default, |block| block.syntax),
        ) {
            if !rendered.contribution.rows {
                body.pending_space |= rendered.contribution.spacing();
                if body.blocks.is_empty() {
                    body.leading_space |= body.pending_space;
                }
                // An omitted child has destinations, not a physical BODY.
                // Keep its borrowed owner ranges without inventing a marker.
                body.carriers.append(rendered);
                continue;
            }
            rendered.contribution.before |= std::mem::take(&mut body.pending_space);
            if body.blocks.is_empty() {
                body.leading_space |= rendered.contribution.before;
            }
            if !body.blocks.is_empty() || !head.has_output {
                let markers = markers.get_or_insert_with(|| {
                    render_roots(
                        head.roots
                            .iter()
                            .filter(|_| body.blocks.is_empty())
                            .chain(destinations.iter()),
                        options,
                    )
                });
                rendered.attach_navigation(markers);
            }
            if body.blocks.is_empty() {
                body.first_block = Some(block);
                body.navigation = std::mem::take(&mut destinations);
            } else {
                destinations.clear();
            }
            markers = None;
            body.pending_space = rendered.contribution.after;
            body.blocks.push(rendered);
        }
    }
    body.finish_navigation(destinations, head, options);
    body
}

fn inline_body_root<'a>(
    block: &'a Block,
    locations: Option<&dyn MarkdownInlineProjection>,
    options: RenderOptions<'_>,
) -> Option<InlineRoot<'a>> {
    match block {
        Block::Paragraph {
            children,
            inline_layout,
            ..
        }
        | Block::Preformatted {
            children,
            inline_layout,
            ..
        } => Some(InlineRoot::project(
            InlineContentRef {
                content: children,
                layout: inline_layout,
            },
            locations,
            options,
        )),
        _ => None,
    }
}
