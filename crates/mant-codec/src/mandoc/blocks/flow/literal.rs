//! Literal payload, row occupancy and continuation reset as one buffer.
use super::layout;
use crate::mandoc::inline::HeadOperandCapture;
use mant_ir::{Block, Inline, SourceSpan};
use std::cell::RefCell;

pub(super) struct LiteralFlow {
    nodes: Vec<Inline>,
    source: Option<SourceSpan>,
    tight_boundary: bool,
    ordinary_continuation: bool,
    row_occupied: bool,
    trailing_vertical_row: TrailingRow,
    section_motion_delimiter: Option<usize>,
    formatter_column: FormatterColumn,
    adopted_layout: Option<mant_ir::LayoutHint>,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum FormatterColumn {
    Origin,
    Advanced,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum TrailingRow {
    Ordinary,
    AssertedVertical,
}

impl LiteralFlow {
    pub(super) fn output_nodes_mut(&mut self) -> &mut Vec<Inline> {
        &mut self.nodes
    }

    pub(super) fn finish_section_handoff(&mut self) {
        self.row_occupied = false;
        self.formatter_column = FormatterColumn::Origin;
    }

    pub(super) fn lend_motion_only_section_delimiter(&mut self, delimiter: usize) {
        self.section_motion_delimiter = Some(delimiter);
    }

    pub(super) fn note_source(&mut self, source: Option<SourceSpan>) {
        if self.source.is_none() {
            self.source = source;
        }
    }

    pub(super) fn consume_invisible_head_row(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
    ) -> bool {
        self.with_inline_builder(
            formatter,
            crate::mandoc::inline::InlineBuilder::consume_invisible_head_row,
        )
    }

    pub(super) fn has_output(&self) -> bool {
        !self.nodes.is_empty()
    }

    /// Rehome the active paragraph vector without consuming its native unit.
    /// Field anchors retain their exact indices; no completed row is replayed.
    pub(super) fn adopt_active_output(
        &mut self,
        nodes: Vec<Inline>,
        source: Option<SourceSpan>,
        occupied: bool,
    ) {
        assert_eq!(self.nodes.len(), 0);
        self.nodes = nodes;
        self.source = source;
        self.row_occupied = occupied;
        self.formatter_column = if occupied {
            FormatterColumn::Advanced
        } else {
            FormatterColumn::Origin
        };
    }

    /// Transfer the unchanged active vector; native anchors keep addressing
    /// the same positions while its semantic output container changes.
    pub(super) fn take_active_output(&mut self) -> (Vec<Inline>, Option<SourceSpan>) {
        let previous = std::mem::replace(self, Self::new());
        (previous.nodes, previous.source)
    }

    /// Continue a filled source word in the output owner of an already
    /// printed, still-open device row. Bd BODY post calls `term_newln()`, but
    /// NOBREAK can keep that row alive (`mdoc_term.c:1474`; term.c:250-253).
    pub(super) fn append_filled_fragment(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
        continues_line: bool,
        append: impl FnOnce(&mut crate::mandoc::inline::InlineBuilder),
    ) {
        formatter.note_definition_source_line();
        self.with_inline_builder(formatter, |builder| {
            super::paragraph::append_filled_fragment(builder, continues_line, append);
        });
        self.row_occupied = formatter.execution.has_formatter_cell()
            || formatter.execution.has_open_native_device_row();
        self.formatter_column = if self.row_occupied {
            FormatterColumn::Advanced
        } else {
            FormatterColumn::Origin
        };
    }

    pub(super) fn with_inline_builder<R>(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
        operation: impl FnOnce(&mut crate::mandoc::inline::InlineBuilder) -> R,
    ) -> R {
        let result = formatter.with_output_builder(&mut self.nodes, operation);
        // Metadata can follow a projected delimiter, and NOBREAK can keep
        // device graph alive after the input buffer has been consumed. The
        // operation's actual row receipt determines occupancy in both cases.
        self.row_occupied = formatter.execution.has_formatter_cell()
            || formatter.execution.has_open_native_device_row();
        self.formatter_column = if self.row_occupied {
            FormatterColumn::Advanced
        } else {
            FormatterColumn::Origin
        };
        result
    }

    /// Execute against the live literal destination. All private word owners
    /// remain provisional until the native row consumer retires the buffer.
    pub(super) fn execute_fragment(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
        source: Option<SourceSpan>,
        fallback: bool,
        finishes_row: bool,
        append: impl FnOnce(&mut crate::mandoc::inline::InlineBuilder),
    ) {
        let (continued, asserted) = crate::mandoc::inline::lower_no_fill_fragment_with_formatter(
            formatter,
            &mut self.nodes,
            fallback,
            finishes_row,
            append,
        );
        let occupied = formatter.execution.has_formatter_cell()
            || formatter.execution.has_open_native_device_row();
        self.row_occupied = occupied;
        self.formatter_column = if occupied {
            FormatterColumn::Advanced
        } else {
            FormatterColumn::Origin
        };
        self.tight_boundary = continued;
        if self.source.is_none() {
            self.source = source;
        }
        self.trailing_vertical_row = if asserted {
            TrailingRow::AssertedVertical
        } else {
            TrailingRow::Ordinary
        };
    }

    pub(super) fn settle_native_row(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
    ) {
        formatter
            .no_fill_inline
            .finish_row(&mut formatter.execution, &mut self.nodes);
        if crate::mandoc::inline::ends_with_executed_line_break(&self.nodes) {
            self.row_occupied = false;
            self.formatter_column = FormatterColumn::Origin;
        }
    }

    pub(super) fn insert_link_cursor(&mut self, marker: String) {
        self.nodes.push(Inline::anchor(marker));
    }

    pub(super) fn discard_link_cursor(
        &mut self,
        marker: &str,
        entry: Option<&str>,
        execution: Option<&mut crate::mandoc::inline::InlineExecutionState>,
    ) {
        super::super::man_links::remove_link_cursor(&mut self.nodes, marker, entry, execution);
    }

    pub(super) fn finish_output_membership(
        &mut self,
        marker: &str,
        started: &mut bool,
        membership: crate::mandoc::inline::ownership::OutputMembership,
        execution: Option<&mut crate::mandoc::inline::InlineExecutionState>,
    ) {
        super::super::man_links::finish_inline_membership(
            &mut self.nodes,
            marker,
            started,
            membership,
            execution,
        );
    }

    pub(super) fn wrap_first_link(
        &mut self,
        target: &mant_ir::LinkTarget,
        marker: &str,
        started: &mut super::super::man_links::LabelRange,
        membership: crate::mandoc::inline::ownership::OutputMembership,
        execution: Option<&mut crate::mandoc::inline::InlineExecutionState>,
    ) -> bool {
        super::super::man_links::wrap_first_visible_inline(
            &mut self.nodes,
            target,
            marker,
            started,
            membership,
            execution,
        )
    }

    pub(super) const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            source: None,
            tight_boundary: false,
            ordinary_continuation: false,
            row_occupied: false,
            trailing_vertical_row: TrailingRow::Ordinary,
            section_motion_delimiter: None,
            formatter_column: FormatterColumn::Origin,
            adopted_layout: None,
        }
    }

    pub(super) const fn starts_new_row(&self, starts_line: bool) -> bool {
        starts_line && self.row_occupied && !self.tight_boundary
    }

    pub(super) fn end_line(&mut self) {
        if self.row_occupied {
            self.nodes.push(Inline::line_break());
            self.row_occupied = false;
            self.formatter_column = FormatterColumn::Origin;
        }
        self.tight_boundary = false;
        self.ordinary_continuation = false;
    }

    pub(super) fn append(
        &mut self,
        mut nodes: Vec<Inline>,
        source: Option<SourceSpan>,
        continues_line: bool,
        starts_line: bool,
        occupies_row: bool,
    ) {
        if !nodes.is_empty() || occupies_row {
            self.trailing_vertical_row = TrailingRow::Ordinary;
        }
        if nodes.is_empty() && occupies_row {
            nodes.push(Inline::Text {
                value: String::new(),
            });
        }
        if self.starts_new_row(starts_line) {
            // A word-end `\p` at the physical line tail has already emitted
            // this row boundary. The following source row must consume that
            // boundary rather than add an empty line of its own.
            if !matches!(self.nodes.last(), Some(Inline::LineBreak { .. })) {
                self.nodes.push(Inline::line_break());
            }
            self.row_occupied = false;
            self.ordinary_continuation = false;
            self.formatter_column = FormatterColumn::Origin;
        }
        if self.ordinary_continuation && occupies_row {
            self.nodes.push(Inline::Text {
                value: " ".to_owned(),
            });
            self.ordinary_continuation = false;
        }
        let ends_formatter_row = nodes
            .iter()
            .rev()
            .find(|node| !matches!(node, Inline::Anchor { .. }))
            .is_some_and(|node| matches!(node, Inline::LineBreak { .. }));
        if let Some(last_break) = nodes
            .iter()
            .rposition(|node| matches!(node, Inline::LineBreak { .. }))
        {
            self.formatter_column =
                if mant_ir::has_printable_character(&nodes[last_break.saturating_add(1)..]) {
                    FormatterColumn::Advanced
                } else {
                    FormatterColumn::Origin
                };
        } else if mant_ir::has_printable_character(&nodes) {
            self.formatter_column = FormatterColumn::Advanced;
        }
        self.nodes.extend(nodes);
        if ends_formatter_row {
            self.row_occupied = false;
        } else {
            self.row_occupied |= occupies_row;
        }
        self.tight_boundary = continues_line;
        if self.source.is_none() {
            self.source = source;
        }
    }

    /// Model `TERMP_NOBREAK + term_flushln()` without exposing device margin
    /// geometry in the IR. Pending cells are committed, while the following
    /// formatter word remains on this visual row at an ordinary boundary.
    pub(super) fn no_break_flush(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
    ) {
        // roff_term_pre_mc() invokes the same term_flushln() consumer in
        // filled and no-fill modes (roff_term.c:147-151). Its accepted
        // prefix/rejected suffix must consume this live literal owner.
        self.with_inline_builder(
            formatter,
            crate::mandoc::inline::InlineBuilder::no_break_flush,
        );
        formatter.retire_no_fill_row_projection();
        // with_inline_builder already observed the consumed buffer's live
        // native row. Earlier accepted rows remain in nodes, but cannot
        // make the current row occupied after a marker pass ended it.
        self.ordinary_continuation = false;
    }

    pub(super) const fn has_formatter_column(&self) -> bool {
        matches!(self.formatter_column, FormatterColumn::Advanced)
    }

    pub(super) fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    pub(super) fn closed_graph_tail(&self) -> crate::mandoc::inline::OutputRowEnd {
        crate::mandoc::inline::InlineBuilder::output_has_closed_graph_tail(&self.nodes)
    }

    pub(super) fn handoff_pending_native_input(
        &mut self,
        formatter: &mut crate::mandoc::formatter::FormatterState,
    ) {
        if self.with_inline_builder(
            formatter,
            crate::mandoc::inline::InlineBuilder::handoff_unprinted_plain_input,
        ) {
            // The old literal projects only its completed rows. The live
            // formatter cells still belong to the next native consumer.
            self.row_occupied = false;
            self.formatter_column = FormatterColumn::Origin;
        }
    }

    pub(super) fn adopt(
        &mut self,
        nodes: Vec<Inline>,
        source: Option<SourceSpan>,
        layout: mant_ir::LayoutHint,
    ) {
        assert_eq!(self.nodes.len(), 0);
        let last_line = nodes
            .iter()
            .rposition(|node| matches!(node, Inline::LineBreak { .. }))
            .map_or(nodes.as_slice(), |index| &nodes[index + 1..]);
        self.row_occupied = mant_ir::has_printable_character(last_line);
        self.formatter_column = if self.row_occupied {
            FormatterColumn::Advanced
        } else {
            FormatterColumn::Origin
        };
        self.nodes = nodes;
        self.source = source;
        self.adopted_layout = Some(layout);
    }

    pub(super) fn take(
        &mut self,
        indent: crate::mandoc::layout::SourceIndent,
        begins_column_output: bool,
        capture: Option<&RefCell<HeadOperandCapture>>,
    ) -> (Vec<Block>, bool) {
        let mut previous = std::mem::replace(self, Self::new());
        // HEAD keeps the live formatter advance. Only the literal owner's
        // projected separator immediately before that live word disappears.
        let lends_motion_row = previous.section_motion_delimiter.is_some_and(|index| {
            if matches!(previous.nodes.get(index..), Some([Inline::LineBreak { .. }, Inline::Anchor { id, .. }])
                if id.as_str().starts_with("\0mant:field-word:"))
            {
                previous.nodes.remove(index);
                true
            } else {
                false
            }
        });
        let origins = crate::mandoc::inline::trailing_completed_row_origins(&previous.nodes);
        // The typed receipts retain their original order across this owner.
        // Empty TEXT content must not enter the bounded spacing-request plan.
        retire_completed_tail(&mut previous.nodes, origins.len());
        let leading_rows = if begins_column_output {
            crate::mandoc::inline::take_leading_column_rows(
                &mut previous.nodes,
                !origins.is_empty(),
            )
        } else {
            crate::mandoc::inline::ColumnLeadingRows::default()
        };
        // An already closed formatter row is joined to the next block once.
        // This decision belongs to the producer's actual row receipt:
        // public literal LineBreak remains content for every consumer.
        // Empty TEXT is an occupied-row witness and prevents consuming a
        // distinct completed literal row (term.c:475-497).
        if !lends_motion_row
            && !previous.row_occupied
            && crate::mandoc::inline::consume_one_row_ending(&mut previous.nodes)
            && origins.is_empty()
            && previous.trailing_vertical_row == TrailingRow::AssertedVertical
        {
            previous.nodes.push(Inline::Text {
                value: String::new(),
            });
        }
        crate::mandoc::inline::prepare_inline_output(&mut previous.nodes);
        let layout = previous.adopted_layout.unwrap_or_else(|| layout(indent));
        let mut blocks = origins::literal_blocks(previous.nodes, layout, previous.source, capture);
        append_completed_rows(&mut blocks, &origins, layout, previous.source);
        if leading_rows.spacing > 0 {
            // mdoc_term.c::print_bvspace asserts a gap on its own, even
            // when there is no previous field to close.
            blocks.insert(
                0,
                Block::VerticalSpace {
                    lines: leading_rows.spacing,
                    source: None,
                },
            );
        }
        (blocks, leading_rows.closes_previous_field)
    }
}

/// Consecutive literal rows remain content in the preceding literal owner;
/// a layout request instead creates a separate bounded gap. A literal group
/// after that gap starts its own empty-row block, preserving execution order.
fn append_completed_rows(
    blocks: &mut Vec<Block>,
    origins: &[crate::mandoc::inline::CompletedRowOrigin],
    layout: mant_ir::LayoutHint,
    source: Option<SourceSpan>,
) {
    use crate::mandoc::inline::CompletedRowOrigin;
    let mut index = 0;
    while index < origins.len() {
        let origin = origins[index];
        let rows = origins[index..]
            .iter()
            .take_while(|next| **next == origin)
            .count();
        match origin {
            CompletedRowOrigin::Layout => blocks.push(Block::VerticalSpace {
                lines: u16::try_from(rows).unwrap_or(u16::MAX),
                source: None,
            }),
            CompletedRowOrigin::LiteralText | CompletedRowOrigin::HardLine => {
                if !matches!(blocks.last(), Some(Block::Preformatted { .. })) {
                    blocks.push(Block::Preformatted {
                        inline_layout: mant_ir::InlineLayout::default(),
                        children: Vec::new(),
                        language: None,
                        layout,
                        source,
                    });
                }
                let Some(Block::Preformatted { children, .. }) = blocks.last_mut() else {
                    unreachable!("completed literal rows have a literal owner");
                };
                // A link cursor can preserve a fragment with no physical
                // rows. The first completed row starts here, without a
                // delimiter from an earlier row the cursor never occupied.
                let separators = if mant_ir::geometry::has_literal_rows(children) {
                    rows
                } else {
                    children.push(Inline::Text {
                        value: String::new(),
                    });
                    rows - 1
                };
                children.extend(std::iter::repeat_n(Inline::line_break(), separators));
                if separators > 0 {
                    // term_vspace() completes every empty TEXT row
                    // (term.c:489-497), including this final empty row.
                    children.push(Inline::Text {
                        value: String::new(),
                    });
                }
            }
        }
        index += rows;
    }
}

/// Each actual `term_vspace()` row transfers exactly once. Scan the tail in
/// one reverse pass rather than searching past retained identities once for
/// every row. Authored spaces remain cells; only empty occupancy witnesses
/// associated with this completed tail can be retired.
fn retire_completed_tail(nodes: &mut Vec<Inline>, completed_rows: usize) {
    let mut tail = CompletedTail {
        remaining: completed_rows,
        active: completed_rows > 0,
        #[cfg(test)]
        visits: 0,
    };
    tail.retire(nodes);
}

struct CompletedTail {
    remaining: usize,
    active: bool,
    #[cfg(test)]
    visits: usize,
}

impl CompletedTail {
    fn retire(&mut self, nodes: &mut Vec<Inline>) {
        let mut retained = Vec::with_capacity(nodes.len());
        for mut node in nodes.drain(..).rev() {
            #[cfg(test)]
            {
                self.visits += 1;
            }
            if self.active {
                match &mut node {
                    Inline::Anchor { .. } => {}
                    Inline::Text { value } if value.is_empty() => continue,
                    Inline::LineBreak { .. } if self.remaining > 0 => {
                        self.remaining -= 1;
                        continue;
                    }
                    Inline::Strong { children }
                    | Inline::Emphasis { children }
                    | Inline::Link { children, .. } => self.retire(children),
                    _ => self.active = false,
                }
            }
            retained.push(node);
        }
        retained.reverse();
        *nodes = retained;
    }
}

mod origins;
#[cfg(test)]
mod tests;
