//! List labels and definition bodies compose into the caller's content flow.
use super::{
    Block, BlockRenderer, DefinitionItem, Flow, LayoutText, ListItem, ListKind, ParagraphTail,
    TextRole, compose_origin, coordinate, padding,
};
use mant_ir::geometry::{
    aligned_definition_term, definition_term_end_padding, evidenced_marker_paragraph_gap,
    list_item_spacing, list_marker, list_marker_width,
};

impl BlockRenderer<'_> {
    pub(super) fn render_list(
        &self,
        kind: ListKind,
        items: &[ListItem],
        compact: bool,
        base_indent: i32,
    ) -> Flow {
        let mut output = Flow::default();
        for (index, item) in items.iter().enumerate() {
            output.gap(list_item_spacing(
                item.layout.spacing_before_lines,
                index,
                compact,
            ));
            let marker = list_marker(kind, index);
            let marker_width = list_marker_width(kind, index);
            let marker_offset = item.layout.marker_offset_columns.unwrap_or(0);
            let marker_origin = compose_origin(base_indent, marker_offset);
            let body_origin = compose_origin(base_indent, coordinate(marker_width));
            if marker.is_empty() {
                output.extend(self.block_flow(&item.blocks, body_origin));
                continue;
            }
            let prefix = format!("{}{marker}", " ".repeat(padding(marker_origin)));
            if let Some(
                first @ Block::Paragraph {
                    layout,
                    inline_layout,
                    ..
                },
            ) = item.blocks.first()
                && let Some(gap) = evidenced_marker_paragraph_gap(
                    marker_origin,
                    marker_width,
                    layout.indent_columns.saturating_sub(marker_offset),
                    inline_layout,
                    item.layout.marker_body_gap_columns,
                )
            {
                // The first paragraph's boundary precedes the whole item,
                // not the text after its marker. Keep it out of string
                // prefix tests and preserve subsequent hard-line origins.
                output.gap(layout.spacing_before_lines);
                let body = self.render_block(first, body_origin);
                let indent = " ".repeat(padding(
                    inline_layout
                        .row_layout(0)
                        .resolve(
                            compose_origin(body_origin, layout.indent_columns),
                            compose_origin(
                                compose_origin(body_origin, layout.indent_columns),
                                layout.continuation_indent_columns,
                            ),
                        )
                        .first_visual_origin,
                ));
                // A roff .br/.ce/.rj closes the marker row before the
                // following text; do not materialize an unused run-in gap.
                output.extend(body.prefix_first_row(&indent, &prefix, gap));
                output.extend(self.block_flow(&item.blocks[1..], body_origin));
            } else {
                output.push_text(prefix.trim_end().into());
                output.extend(self.block_flow(&item.blocks, body_origin));
            }
        }
        output
    }

    pub(super) fn render_definitions(
        &self,
        items: &[DefinitionItem],
        compact: bool,
        base_indent: i32,
    ) -> Flow {
        let mut output = Flow::default();
        for (index, item) in items.iter().enumerate() {
            output.gap(list_item_spacing(
                item.layout.spacing_before_lines,
                index,
                compact,
            ));
            output.extend(self.render_definition(item, base_indent));
        }
        output
    }

    fn render_definition(&self, item: &DefinitionItem, origin: i32) -> Flow {
        let body_origin = compose_origin(origin, item.layout.body_indent_columns);
        let aligned_term = aligned_definition_term(item);
        let mut terms = item
            .terms
            .iter()
            .enumerate()
            .filter_map(|(index, term)| {
                let inline = term.inline_content();
                let padding = if aligned_term == Some(index) {
                    definition_term_end_padding(inline.content)
                } else {
                    0
                };
                let rows = if padding == 0 {
                    self.inline_rows(inline, TextRole::DefinitionTerm)
                } else {
                    let mut bytes = 0;
                    mant_ir::visit_inline_plain_text(inline.content, |text| bytes += text.len());
                    self.inline_rows_through(inline, TextRole::DefinitionTerm, bytes - padding)
                };
                // A term that only breaks rows still owns those rows (an
                // empty `.It` operand's field owns its blank lines).
                (rows.len() > 1 || rows.iter().any(|(row, _)| !row.is_empty())).then_some(rows)
            })
            .collect::<Vec<_>>();
        // The item records shared/separate rows and the word boundary.
        // Independent layout hints resolve columns without changing adjacency.
        if !matches!(item.head_body_relation, mant_ir::HeadBodyRelation::Separate)
            && let Some(body) = item.shared_description()
            && let Some((content, layout)) = body.inline_content()
            && let Some(mut last_rows) = terms.pop()
        {
            let (mut shared_row, row_indent) = last_rows.pop().unwrap_or_default();
            let term_origin = row_indent.resolve(origin, origin).first_visual_origin;
            let last_width = super::super::layout::display_columns(&shared_row.visible);
            let mut lines = self.inline_rows(content, TextRole::Body);
            let completed_empty_tail = matches!(body.block, Block::Paragraph { .. })
                && Self::close_paragraph_rows(&mut lines, ParagraphTail::BlockBoundary);
            let mut lines = lines.into_iter();
            let first_line = lines.next().unwrap_or_default();
            let first_body_origin = compose_origin(body_origin, layout.indent_columns);
            let continued_body_origin =
                compose_origin(first_body_origin, layout.continuation_indent_columns);
            let preferred_body_origin = first_line
                .1
                .resolve(first_body_origin, continued_body_origin)
                .first_visual_origin;
            let mut output = self.definition_term_rows(terms, origin);
            output.extend(self.definition_term_rows(vec![last_rows], origin));
            // Position an actual BODY payload. A hard line can close the
            // shared row before BODY writes a single scalar.
            if !first_line.0.visible.is_empty() {
                let gap = mant_ir::geometry::definition_body_gap(
                    item.head_body_relation,
                    &item.layout,
                    term_origin,
                    last_width,
                    preferred_body_origin,
                );
                shared_row.push_plain(&" ".repeat(gap));
            }
            shared_row.append(&first_line.0);
            // An open HEAD tail can receive BODY content. Its origin is
            // applied to the completed shared row, never to an empty prefix.
            let shared_hint = mant_ir::RowLayoutHint {
                alignment: if row_indent.alignment == mant_ir::TextAlignment::Left {
                    first_line.1.alignment
                } else {
                    row_indent.alignment
                },
                ..row_indent
            };
            output.push(self.position_row(shared_row, shared_hint, origin, origin));
            output.extend(lines.map(|(line, row_indent)| {
                self.position_row(
                    line,
                    row_indent,
                    continued_body_origin,
                    continued_body_origin,
                )
            }));
            let mut result = Flow::default();
            result.extend(self.block_flow(body.leading_blocks, body_origin));
            result.gap(layout.spacing_before_lines);
            let value = LayoutText::join(output, "\n");
            result.extend(if completed_empty_tail {
                Flow::completed_text(value)
            } else {
                Flow::text(value)
            });
            result.extend(self.block_flow(&item.description[body.block_index + 1..], body_origin));
            return result;
        }
        // Rows keep their request-relative indents (a cleared-BRIND request
        // moved the upstream offset, roff_term.c:73-75).
        let rows = self.definition_term_rows(terms, origin);
        let mut result = Flow::text(LayoutText::join(rows, "\n"));
        result.extend(self.block_flow(&item.description, body_origin));
        result
    }
    fn definition_term_rows(
        &self,
        terms: Vec<Vec<(LayoutText, mant_ir::RowLayoutHint)>>,
        origin: i32,
    ) -> Vec<LayoutText> {
        terms
            .into_iter()
            .flat_map(|term| {
                term.into_iter()
                    .map(|(row, hint)| self.position_row(row, hint, origin, origin))
            })
            .collect()
    }
}
