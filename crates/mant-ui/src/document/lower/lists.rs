//! List markers, definition heads, and their shared content/anchor ownership.
use std::borrow::Cow;

use super::super::inline::{shifted_reference_marks, spans_scalars};
use super::super::{
    Block, ListKind, LogicalLine, Span, StyledInlineLine, WrapMode, inline_anchor_rows,
    shifted_links, spans_width, theme,
};
use super::DocumentBuilder;
use mant_ir::geometry::{
    aligned_definition_term, compose_origin, coordinate, definition_term_end_padding,
    evidenced_marker_paragraph_gap, list_item_spacing, list_marker, list_marker_width,
    marker_run_in_gap, padding,
};
use mant_ir::{DefinitionItem, ListItem};

impl DocumentBuilder<'_> {
    pub(super) fn list(&mut self, kind: ListKind, compact: bool, items: &[ListItem], indent: i32) {
        for (index, item) in items.iter().enumerate() {
            self.spacing(list_item_spacing(
                item.layout.spacing_before_lines,
                index,
                compact,
            ));
            let item_start = self.lines.len();
            let marker = list_marker(kind, index);
            let has_marker = !marker.is_empty();
            let marker_width = list_marker_width(kind, index);
            let marker_offset = item.layout.marker_offset_columns.unwrap_or(0);
            let marker_origin = compose_origin(indent, marker_offset);
            if has_marker
                && let Some(Block::Paragraph {
                    inline_layout,
                    layout,
                    ..
                }) = item.blocks.first()
                && let Some(gap) = evidenced_marker_paragraph_gap(
                    marker_origin,
                    marker_width,
                    layout.indent_columns.saturating_sub(marker_offset),
                    inline_layout,
                    item.layout.marker_body_gap_columns,
                )
            {
                self.run_in_list_paragraph(
                    &item.blocks[0],
                    marker,
                    indent,
                    marker_origin,
                    marker_width,
                    gap,
                );
                self.blocks(
                    &item.blocks[1..],
                    compose_origin(indent, coordinate(marker_width)),
                );
            } else {
                if has_marker {
                    let mut line = LogicalLine::plain(
                        padding(marker_origin),
                        marker.into_owned(),
                        theme::style(theme::StyleRole::ListMarker),
                    );
                    line.layout_scalars.push(marker_width - 1..marker_width);
                    self.push(line);
                }
                self.blocks(
                    &item.blocks,
                    compose_origin(indent, coordinate(marker_width)),
                );
            }
            if let Some(facts) = &item.entry {
                // Leading spacing is presentation, not the semantic landing row.
                let first_content = self.lines[item_start..]
                    .iter()
                    .position(|line| !line.spans.is_empty() || line.table_row.is_some())
                    .map_or(item_start, |offset| item_start + offset);
                self.anchors.insert(facts.id.to_string(), first_content);
            }
        }
    }

    fn run_in_list_paragraph(
        &mut self,
        paragraph: &Block,
        marker: Cow<'static, str>,
        indent: i32,
        marker_origin: i32,
        marker_width: usize,
        gap: usize,
    ) {
        let Block::Paragraph {
            children,
            inline_layout,
            layout,
            ..
        } = paragraph
        else {
            unreachable!("run-in admission selects a paragraph");
        };
        self.spacing(layout.spacing_before_lines);
        let content_indent = compose_origin(
            compose_origin(indent, coordinate(marker_width)),
            layout.indent_columns,
        );
        let continuation_indent =
            compose_origin(content_indent, layout.continuation_indent_columns);
        let mut inline_lines = self.styled_inlines(
            mant_ir::InlineContentRef {
                content: children,
                layout: inline_layout,
            },
            theme::style(theme::StyleRole::Text),
            true,
        );
        let mut deferred_targets = Self::trim_paragraph_tail(&mut inline_lines);
        for (id, row) in inline_anchor_rows(children) {
            if row >= inline_lines.len() {
                deferred_targets.push(id);
            } else {
                self.anchors.entry(id).or_insert(self.lines.len() + row);
            }
        }
        let first = inline_lines
            .first_mut()
            .map_or_else(StyledInlineLine::default, std::mem::take);
        // Reference marks can inhabit the marker row without adding body
        // cells. Authored whitespace and hard rows still own their gap.
        let empty_first = first.spans.is_empty();
        let gap = if empty_first && mant_ir::logical_row_count(children) == 1 {
            0
        } else {
            gap
        };
        let mut spans = vec![Span::styled(
            marker,
            theme::style(theme::StyleRole::ListMarker),
        )];
        spans.push(Span::raw(" ".repeat(gap)));
        let first_hint = first.row_hint();
        let prefix_scalars = spans_scalars(&spans);
        spans.extend(first.spans);
        let origins = first_hint.resolve(content_indent, continuation_indent);
        let base_gap = marker_run_in_gap(
            marker_origin,
            marker_width,
            layout
                .indent_columns
                .saturating_sub(marker_origin.saturating_sub(indent)),
        )
        .unwrap_or(0);
        let mut logical = LogicalLine::hanging(
            padding(marker_origin),
            padding(origins.continuation_origin),
            spans,
        )
        .with_links(shifted_links(first.links, marker_width.saturating_add(gap)))
        .with_reference_marks(shifted_reference_marks(
            first.reference_marks,
            marker_width.saturating_add(gap),
        ));
        logical.continuation_layout_padding = logical
            .continuation_indent
            .saturating_sub(padding(continuation_indent));
        logical.alignment = first.alignment;
        logical.alignment_prefix_scalars = prefix_scalars;
        if empty_first {
            logical
                .layout_scalars
                .push(marker_width - 1..prefix_scalars);
        } else if gap > base_gap {
            logical
                .layout_scalars
                .push(marker_width.saturating_add(base_gap)..marker_width.saturating_add(gap));
        }
        self.push(logical);
        for line in inline_lines.into_iter().skip(1) {
            self.push(
                LogicalLine::row_presentation(
                    continuation_indent,
                    continuation_indent,
                    line.row_hint(),
                    line.spans,
                )
                .with_links(line.links)
                .with_reference_marks(line.reference_marks),
            );
        }
        self.defer_anchors(deferred_targets);
    }

    pub(super) fn definitions(&mut self, items: &[DefinitionItem], compact: bool, indent: i32) {
        for (index, item) in items.iter().enumerate() {
            let spacing = list_item_spacing(item.layout.spacing_before_lines, index, compact);
            self.spacing(spacing);
            if let Some(identity) = &item.entry {
                self.anchors
                    .insert(identity.id.to_string(), self.lines.len());
            }
            if item.inline_term() {
                self.inline_definition(item, indent);
            } else {
                let prose = std::mem::replace(&mut self.highlight_context.prose, false);
                for term in &item.terms {
                    self.inline_lines_with_surface(
                        term.inline_content(),
                        indent,
                        theme::style(theme::StyleRole::Text),
                        super::super::LineSurface::Normal,
                    );
                }
                self.highlight_context.prose = prose;
                self.blocks(
                    &item.description,
                    compose_origin(indent, item.layout.body_indent_columns),
                );
            }
        }
    }

    fn definition_head(
        &self,
        item: &mant_ir::DefinitionItem,
    ) -> (Vec<StyledInlineLine>, Vec<(String, usize)>) {
        let mut head_lines = Vec::new();
        let mut head_targets = Vec::new();
        let aligned_term = aligned_definition_term(item);
        for (index, term) in item.terms.iter().enumerate() {
            for (id, row) in inline_anchor_rows(term) {
                head_targets.push((id, head_lines.len() + row));
            }
            let inline = term.inline_content();
            let mut lines =
                self.styled_inlines(inline, theme::style(theme::StyleRole::Text), false);
            if aligned_term == Some(index) {
                let padding = definition_term_end_padding(inline.content);
                if padding > 0 {
                    lines
                        .last_mut()
                        .expect("open term row")
                        .omit_end_padding(padding);
                }
            }
            if lines.len() != 1 || !lines[0].spans.is_empty() {
                head_lines.extend(lines);
            } else {
                head_targets.extend(
                    lines[0]
                        .reference_marks
                        .iter()
                        .map(|mark| (mark.id.to_string(), head_lines.len())),
                );
            }
        }
        (head_lines, head_targets)
    }

    fn inline_definition(&mut self, item: &mant_ir::DefinitionItem, indent: i32) {
        let (mut head_lines, head_targets) = self.definition_head(item);
        let block_origin = compose_origin(indent, item.layout.body_indent_columns);
        if head_lines.is_empty() {
            self.defer_anchors(head_targets.into_iter().map(|(id, _)| id));
            self.blocks(&item.description, block_origin);
            return;
        }
        let description = item.shared_description();
        // A trailing zero-width root shares the last head/body row when that
        // row runs in. Its provisional slot is not a new visible line.
        let last_target_row = if description.is_some() {
            head_lines.len().saturating_sub(1)
        } else {
            head_lines.len()
        };
        self.register_definition_head_targets(head_targets, last_target_row);
        let last = head_lines.pop().unwrap_or_default();
        for line in head_lines {
            self.push(
                LogicalLine::row_presentation(indent, indent, line.row_hint(), line.spans)
                    .with_links(line.links)
                    .with_reference_marks(line.reference_marks),
            );
        }
        if let Some(description) = description {
            // Transparent prefix roots keep their original targets. They
            // defer navigation until this shared row is pushed, without
            // inventing content or rebasing the selected owner's coordinates.
            self.blocks(description.leading_blocks, block_origin);
            let (content, layout) = description
                .inline_content()
                .expect("shared description has an inline root");
            let children = content.content;
            let mut description_lines =
                self.styled_inlines(content, theme::style(theme::StyleRole::Text), true);
            let literal_inline = matches!(description.block, Block::Preformatted { .. });
            let mut deferred_targets = if literal_inline {
                Vec::new()
            } else {
                Self::trim_paragraph_tail(&mut description_lines)
            };
            for (id, row) in inline_anchor_rows(children) {
                if row >= description_lines.len() {
                    deferred_targets.push(id);
                } else {
                    self.anchors.entry(id).or_insert(self.lines.len() + row);
                }
            }
            // A run-in literal keeps its authored spacing: the shared row and
            // its continuations wrap as characters, never as words.
            let wrap_mode = if literal_inline {
                WrapMode::Character
            } else {
                WrapMode::Word
            };
            let first = description_lines
                .first_mut()
                .map_or_else(StyledInlineLine::default, std::mem::take);
            let (logical, continuation_indent) =
                Self::shared_definition_line(item, indent, last, first, layout, wrap_mode);
            self.push(logical);
            for line in description_lines.into_iter().skip(1) {
                self.push(
                    LogicalLine::row_presentation(
                        continuation_indent,
                        continuation_indent,
                        line.row_hint(),
                        line.spans,
                    )
                    .wrap_mode(wrap_mode)
                    .with_links(line.links)
                    .with_reference_marks(line.reference_marks),
                );
            }
            self.defer_anchors(deferred_targets);
            self.blocks(
                &item.description[description.block_index + 1..],
                block_origin,
            );
        } else {
            self.push(
                LogicalLine::row_presentation(indent, indent, last.row_hint(), last.spans)
                    .with_links(last.links)
                    .with_reference_marks(last.reference_marks),
            );
            self.blocks(&item.description, block_origin);
        }
    }

    fn shared_definition_line(
        item: &DefinitionItem,
        indent: i32,
        head: StyledInlineLine,
        body: StyledInlineLine,
        layout: &mant_ir::LayoutHint,
        wrap_mode: WrapMode,
    ) -> (LogicalLine, i32) {
        let head_hint = head.row_hint();
        let body_hint = body.row_hint();
        let term_origin = head_hint.resolve(indent, indent).first_visual_origin;
        let mut term_spans = head.spans;
        let mut term_links = head.links;
        let mut term_marks = head.reference_marks;
        // Measure the final visible head's graphemes at the shared row.
        let term_width = spans_width(&term_spans);
        let block_origin = compose_origin(indent, item.layout.body_indent_columns);
        let first_indent = compose_origin(block_origin, layout.indent_columns);
        let continuation_indent = compose_origin(first_indent, layout.continuation_indent_columns);
        let origins = body_hint.resolve(first_indent, continuation_indent);
        let has_first_payload = body.spans.iter().any(|span| !span.content.is_empty());
        let gap_at = |preferred_body_origin| {
            if !has_first_payload {
                return 0;
            }
            mant_ir::geometry::definition_body_gap(
                item.head_body_relation,
                &item.layout,
                term_origin,
                term_width,
                preferred_body_origin,
            )
        };
        let gap = gap_at(origins.first_visual_origin);
        let base_gap = gap_at(first_indent);
        if gap > 0 {
            term_spans.push(Span::raw(" ".repeat(gap)));
        }
        let description_scalar_offset = spans_scalars(&term_spans);
        term_links.extend(shifted_links(body.links, description_scalar_offset));
        term_marks.extend(shifted_reference_marks(
            body.reference_marks,
            description_scalar_offset,
        ));
        term_spans.extend(body.spans);
        let mut logical = LogicalLine::hanging(
            padding(term_origin),
            padding(origins.continuation_origin),
            term_spans,
        )
        .wrap_mode(wrap_mode)
        .with_links(term_links)
        .with_reference_marks(term_marks);
        logical.layout_padding = logical.indent.saturating_sub(padding(indent));
        logical.alignment = if head.alignment == mant_ir::TextAlignment::Left {
            body.alignment
        } else {
            head.alignment
        };
        logical.continuation_layout_padding = logical
            .continuation_indent
            .saturating_sub(padding(continuation_indent));
        if gap > base_gap {
            let seam_start = description_scalar_offset.saturating_sub(gap);
            logical
                .layout_scalars
                .push(seam_start.saturating_add(base_gap)..seam_start.saturating_add(gap));
        }
        (logical, continuation_indent)
    }

    fn register_definition_head_targets(
        &mut self,
        targets: Vec<(String, usize)>,
        last_target_row: usize,
    ) {
        for (id, row) in targets {
            self.anchors
                .entry(id)
                .or_insert(self.lines.len() + row.min(last_target_row));
        }
    }
}
