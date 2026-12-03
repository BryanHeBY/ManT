//! Normalizes Markdown source spacing into the layout model shared with roff.
//!
//! `CommonMark` parsers retain a framing newline in fenced code and otherwise
//! leave blank-line presentation to HTML/CSS. `ManT` has no CSS layer, so this
//! pass makes those semantics explicit before any renderer sees the document.

use mant_ir::{Block, Inline, Section};

use super::source::MarkdownSource;
use mant_ir::geometry::{block_layout_mut, block_source};

/// Apply source-derived block spacing to the normalized document.
pub(super) fn normalize_markdown_layout(
    source: &MarkdownSource<'_>,
    root_blocks: &mut Vec<Block>,
    sections: &mut [Section],
) {
    normalize_blocks(source, root_blocks);
    normalize_sections(source, sections);
}

fn normalize_sections(source: &MarkdownSource<'_>, sections: &mut [Section]) {
    for section in sections {
        normalize_blocks(source, &mut section.blocks);
        normalize_sections(source, &mut section.children);
    }
}

/// Preserve one visible row for a source blank line, just as man(7) lowering
/// records paragraph distance in `LayoutHint::spacing_before_lines`.
fn normalize_blocks(source: &MarkdownSource<'_>, blocks: &mut Vec<Block>) {
    let mut previous_source = None;
    let original = std::mem::take(blocks);
    for mut block in original {
        if let (Some(previous), Some(current)) = (previous_source, block_source(&block))
            && source.has_blank_line_between(previous, current)
        {
            if let Some(layout) = block_layout_mut(&mut block) {
                layout.spacing_before_lines = layout.spacing_before_lines.max(1);
            } else if matches!(block, Block::ThematicBreak { .. }) {
                // Rules have no layout field. Give their source blank line
                // its own consumption point instead of requiring a renderer
                // default, without changing the rule's original source span.
                blocks.push(Block::VerticalSpace {
                    lines: 1,
                    source: None,
                });
            }
        }

        normalize_nested_blocks(source, &mut block);
        previous_source = block_source(&block);
        blocks.push(block);
    }
}

fn normalize_nested_blocks(source: &MarkdownSource<'_>, block: &mut Block) {
    match block {
        Block::Preformatted { children, .. } => {
            trim_code_framing_newline(children);
        }
        Block::List { items, .. } => {
            for item in items {
                normalize_blocks(source, &mut item.blocks);
            }
        }
        Block::DefinitionList { items, .. } => {
            for item in items {
                normalize_blocks(source, &mut item.description);
            }
        }
        Block::Table { rows, .. } => {
            for cell in rows.iter_mut().flat_map(|row| &mut row.cells) {
                normalize_blocks(source, &mut cell.blocks);
            }
        }
        Block::Paragraph { .. }
        | Block::Equation { .. }
        | Block::VerticalSpace { .. }
        | Block::ThematicBreak { .. }
        | Block::Unsupported { .. } => {}
    }
}

/// pulldown-cmark includes the newline before a closing fence in its text
/// event. It delimits source syntax and must not become an empty painted row.
fn trim_code_framing_newline(children: &mut Vec<Inline>) {
    let Some(last) = children.last_mut() else {
        return;
    };
    match last {
        Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
            if value.ends_with('\n') {
                value.pop();
            }
        }
        Inline::LineBreak { .. } => {
            children.pop();
        }
        Inline::Strong { .. }
        | Inline::Emphasis { .. }
        | Inline::ExternalLinkContinuation { .. }
        | Inline::Link { .. }
        | Inline::Anchor { .. } => {}
    }
}
