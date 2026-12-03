//! Converts renderer-neutral inline nodes to safe `CommonMark` phrasing.
use crate::encode::math_markdown::RenderOptions;

mod code;
mod context;
mod links;
mod text;

use std::{borrow::Cow, collections::HashSet};

use mant_ir::{Inline, InlineContentRef};

use context::render_inline_nodes;
#[cfg(test)]
use text::escape_text as escape_plain_text;

pub(crate) use code::code_span;
pub(super) use code::{accepted_fenced_code, code_fences, fenced_code};
pub(super) use links::link_destination;
pub(super) use links::render_uri;
pub(super) use text::render_html_anchors;
pub(super) use text::{block_prefix_escape_position, protect_block_prefix};
pub(crate) use text::{escape_text, html_anchor};

pub(crate) fn render_inline<'ctx>(
    children: &[Inline],
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    render_inline_segments(&[children], options)
}

pub(crate) fn render_inline_content<'ctx>(
    content: InlineContentRef<'_>,
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    // Ordinary CommonMark carries author content and hard rows. Exceptional
    // reading origins remain on the IR owner and never become text cells.
    render_inline(content.content, options)
}

/// Encode source-owned fragments with one delimiter and escaping context.
/// A Joined seam belongs to the same inline stream even when its IR roots
/// remain separate for semantic ownership or report decoration.
pub(super) fn render_inline_segments<'ctx>(
    segments: &[&[Inline]],
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    render_inline_content_segments(segments, options, false)
}

/// Encode borrowed node selections without changing their source roots or
/// splitting the delimiter context at invisible metadata fragments.
#[cfg(test)]
pub(super) fn render_inline_node_refs<'ctx>(
    nodes: &[&Inline],
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    render_inline_nodes(nodes.iter().copied(), options, false, false)
}

/// A block root must be interruptible by the following fence, list or rule.
/// The newline entity carries the actual leading hard row without opening
/// an HTML block that would consume the following structural syntax.
pub(super) fn render_inline_block_refs<'ctx>(
    nodes: &[&Inline],
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    render_inline_nodes(nodes.iter().copied(), options, false, true)
}

#[cfg(test)]
pub(super) fn render_heading_inline<'ctx>(
    children: &[Inline],
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    render_inline_content_segments(&[children], options, true)
}

pub(super) fn render_heading_content<'ctx>(
    content: InlineContentRef<'_>,
    options: impl Into<RenderOptions<'ctx>>,
) -> String {
    let options = options.into();
    render_inline_content_segments(&[content.content], options, true)
}

fn render_inline_content_segments(
    segments: &[&[Inline]],
    options: RenderOptions<'_>,
    manual_links: bool,
) -> String {
    render_inline_nodes(
        segments.iter().flat_map(|nodes| nodes.iter()),
        options,
        manual_links,
        manual_links,
    )
}

#[cfg(test)]
fn render_inline_rows(raw: &str, manual_links: bool) -> String {
    render_inline_rows_with_origin(raw, manual_links, false)
}

fn render_inline_rows_with_origin(raw: &str, manual_links: bool, interruptible: bool) -> String {
    let mut lines = raw.split('\n').map(protect_author_row_edges).peekable();
    let mut output = String::with_capacity(raw.len());
    let mut index = 0;
    while let Some(line) = lines.next() {
        if !line.is_empty() {
            if let Some(position) = block_prefix_escape_position(&line) {
                output.push_str(&line[..position]);
                output.push('\\');
                output.push_str(&line[position..]);
            } else {
                output.push_str(&line);
            }
        }
        let Some(next) = lines.peek() else {
            continue;
        };
        if !line.is_empty() && !next.is_empty() {
            output.push_str("  \n");
        } else {
            // CommonMark's two-space form cannot represent a leading, trailing,
            // or consecutive hard break once empty source lines are retained.
            // At a block's first line the tag is an HTML block, not phrasing.
            // Reserve one exact spelling for the reader's narrow hard-row
            // block contract; ordinary raw HTML keeps its source policy.
            output.push_str(if index == 0 && line.is_empty() && interruptible {
                "&#10;\n"
            } else if index == 0 && line.is_empty() && !manual_links {
                "<br />\n"
            } else {
                "<br>\n"
            });
        }
        index += 1;
    }
    output
}

fn protect_author_row_edges(line: &str) -> Cow<'_, str> {
    let leading = line.len() - line.trim_start_matches([' ', '\t']).len();
    let trailing = line.trim_end_matches([' ', '\t']).len().max(leading);
    if leading == 0 && trailing == line.len() {
        return Cow::Borrowed(line);
    }
    let mut output = String::with_capacity(line.len());
    append_author_whitespace(&mut output, &line[..leading]);
    output.push_str(&line[leading..trailing]);
    append_author_whitespace(&mut output, &line[trailing..]);
    Cow::Owned(output)
}

fn append_author_whitespace(output: &mut String, edge: &str) {
    for character in edge.chars() {
        output.push_str(if character == ' ' { "&#32;" } else { "&#9;" });
    }
}

pub(super) fn flatten_inline(children: &[Inline]) -> String {
    mant_ir::inline_plain_text(children)
}

pub(super) fn flatten_inline_content(content: InlineContentRef<'_>) -> String {
    super::accepted_rows::AcceptedRows::from_inlines(
        content.content,
        super::accepted_rows::ContentRole::Code,
    )
    .into_layout_text(content.layout, false)
}

/// Fenced code cannot contain active HTML anchors. Project its zero-width
/// destinations immediately before the fence, preserving their source order
/// and aliases while the code text remains one preformatted block.
pub(super) fn preformatted_anchor_markers(
    children: &[Inline],
    options: RenderOptions<'_>,
) -> String {
    let mut markers = Vec::new();
    let mut seen = HashSet::new();
    let mut stack: Vec<_> = children.iter().rev().collect();
    while let Some(child) = stack.pop() {
        match child {
            Inline::Anchor {
                id,
                fragment_aliases,
                ..
            } => {
                for target in std::iter::once(id.as_str())
                    .chain(fragment_aliases.iter().map(mant_ir::FragmentAlias::as_str))
                {
                    if seen.insert(target)
                        && let Some(anchor) = options.anchor(target)
                    {
                        markers.push(anchor);
                    }
                }
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::Link { children, .. }
            | Inline::ExternalLinkContinuation { children, .. } => {
                stack.extend(children.iter().rev());
            }
            Inline::Text { .. }
            | Inline::Code { .. }
            | Inline::Equation { .. }
            | Inline::LineBreak {} => {}
        }
    }
    markers.join("\n")
}

#[cfg(test)]
mod tests {
    use super::escape_plain_text;

    #[test]
    fn row_stream_preserves_author_whitespace_edge_breaks_and_block_protection() {
        for (source, body, heading) in [
            ("", "", ""),
            (" \t", "&#32;&#9;", "&#32;&#9;"),
            ("\nX", "<br />\nX", "<br>\nX"),
            ("X\n", "X<br>\n", "X<br>\n"),
            ("X\n\nY", "X<br>\n<br>\nY", "X<br>\n<br>\nY"),
            (
                " X \n\tY ",
                "&#32;X&#32;  \n&#9;Y&#32;",
                "&#32;X&#32;  \n&#9;Y&#32;",
            ),
            (
                "1. X\n# Y\n-",
                "1\\. X  \n\\# Y  \n\\-",
                "1\\. X  \n\\# Y  \n\\-",
            ),
        ] {
            assert_eq!(super::render_inline_rows(source, false), body);
            assert_eq!(super::render_inline_rows(source, true), heading);
        }
    }

    #[test]
    fn ordinary_markdown_omits_reading_padding_while_literal_projection_retains_it() {
        let nodes = vec![
            mant_ir::Inline::Text {
                value: "Alpha".into(),
            },
            mant_ir::Inline::line_break(),
            mant_ir::Inline::Strong {
                children: vec![mant_ir::Inline::Text {
                    value: "Beta".into(),
                }],
            },
        ];
        let layout = mant_ir::InlineLayout {
            row_hints: vec![mant_ir::RowLayoutHint {
                row: 1,
                indent_columns: 3,
                ..Default::default()
            }],
        };
        let content = mant_ir::InlineContentRef {
            content: &nodes,
            layout: &layout,
        };
        assert_eq!(super::flatten_inline_content(content), "Alpha\n   Beta");
        assert_eq!(
            super::render_inline_content(content, super::RenderOptions::default()),
            "Alpha  \n**Beta**"
        );
        assert_eq!(mant_ir::inline_plain_text(&nodes), "Alpha\nBeta");
    }

    #[test]
    fn preformatted_styles_keep_anchor_order() {
        // Fenced output cannot embed anchors. Transparent style traversal
        // retains the original zero-width destination order before the fence.
        let children = vec![
            mant_ir::Inline::anchor("first"),
            mant_ir::Inline::Strong {
                children: vec![
                    mant_ir::Inline::anchor("second"),
                    mant_ir::Inline::Text {
                        value: "native".into(),
                    },
                ],
            },
        ];
        assert_eq!(
            super::preformatted_anchor_markers(
                &children,
                super::RenderOptions::portable(super::super::MarkdownOptions::ADDRESSABLE)
            ),
            "<span id=\"first\"></span>\n<span id=\"second\"></span>"
        );
    }

    #[test]
    fn plain_text_escapes_only_delimiter_capable_underscores() {
        for (source, expected) in [
            ("PATH_SCRIPT", "PATH_SCRIPT"),
            ("a_b", "a_b"),
            ("路径_脚本", "路径_脚本"),
            ("_leading", "\\_leading"),
            ("trailing_", "trailing\\_"),
            ("a__b", "a\\_\\_b"),
        ] {
            assert_eq!(escape_plain_text(source), expected, "{source}");
        }
    }

    #[test]
    fn plain_text_escapes_literal_backticks() {
        assert_eq!(
            escape_plain_text("`bold' and ```"),
            "\\`bold' and \\`\\`\\`"
        );
    }
}
