//! Consume the active native buffer at real formatter line boundaries.

use super::super::LeadingLineBoundary;
use super::{
    CompletedRowOrigin, FormatterColumn, Inline, InlineBuilder, PendingBoundary, TrailingOutput,
    WordEndBreak, has_printable_character, has_rendered_formatter_glyph, push_row_break,
    tab_projection,
};

#[derive(Clone, Copy, Eq, PartialEq)]
enum HardBreakBoundary {
    Ordinary,
    ManSectionHeading,
    DefinitionBodySourceLine,
}

impl InlineBuilder {
    /// Preserve a formatter-requested line boundary without creating empty
    /// leading, repeated, or trailing rows around the paragraph.
    pub(in crate::mandoc) fn hard_break(&mut self) {
        self.hard_break_with_origin(CompletedRowOrigin::Layout);
    }

    pub(in crate::mandoc) fn finish_man_section_heading(&mut self) {
        self.tighten_next_boundary();
        if self.hard_break_using_field(
            None,
            false,
            CompletedRowOrigin::Layout,
            HardBreakBoundary::ManSectionHeading,
        ) {
            // pre_SH assigns the page's five-cell default indent to
            // trailspace. term_flushln restores it even without endline.
            self.execution.detached_device_row = Some(super::super::DetachedDeviceRow {
                viscol: 0,
                minbl: 5,
                page_origin_printed: false,
            });
        }
        self.tighten_next_boundary();
    }

    pub(in crate::mandoc::inline::flow) fn hard_break_with_origin(
        &mut self,
        origin: CompletedRowOrigin,
    ) {
        // term_newln() selects NOSPACE before even testing lastcol/viscol
        // (term.c:475-481). An empty word may have cleared it without
        // buffering a cell, so a no-output return still owns this update.
        self.tighten_next_boundary();
        if self.execution.definition.is_some()
            && self.execution.word_input().0.is_empty()
            && !self.execution.has_open_native_device_row()
        {
            // term_newln() tests lastcol/viscol before term_flushln(). An
            // empty speculative device sweep would consume a pending ti
            // even though no native endline ran (term.c:475-481).
            self.reset_native_tab_origin();
            self.join_projected_boundary();
            return;
        }
        self.project_hard_break_with_origin(origin);
        self.tighten_next_boundary();
    }

    /// A `term_fill` pass may end the projected row inside a word. That
    /// endline does not execute `term_newln` or alter the word-end NOSPACE.
    pub(in crate::mandoc::inline::flow) fn project_hard_break_with_origin(
        &mut self,
        origin: CompletedRowOrigin,
    ) {
        if let Some(mut native) = self.native_field_device(false) {
            // term_newln consumes the actual old field before clearing its
            // cells. Preserve accepted row ownership even when that owner
            // is a HEAD already drained into a different IR container.
            self.project_captured_definition_field(&native);
            for edits in self.project_consumed_row_layout(&native) {
                native.remap_output_projection(&edits);
            }
            self.hard_break_using_field(Some(&native), true, origin, HardBreakBoundary::Ordinary);
            // This standalone term_newln() has no later field-retirement
            // caller. Its row reset already consumed the live buffer, so
            // deliver the captured text receipt without re-running the tail
            // or changing the existing row-origin/padding projection.
            let tabs: Vec<_> = self
                .capture_consumed_native_tabs(&native)
                .iter()
                .map(|tab| tab_projection::TabExpansion {
                    owner: tab.owner.clone(),
                    scalar: native.rebase_scalar(&tab.owner, tab.scalar),
                    spaces: tab.spaces,
                })
                .collect();
            tab_projection::apply_from(&mut self.nodes, native.current_output_start(), &tabs);
            if let Some(receiver) = self
                .execution
                .definition
                .as_ref()
                .and_then(|state| state.deferred_head_projection.as_ref())
            {
                receiver.accept_tabs(&tabs);
            }
        } else {
            self.hard_break_using_field(None, false, origin, HardBreakBoundary::Ordinary);
        }
        // The separator that caused this projected row end belongs to the
        // consumed row, not to the new IR line. This is a projection join;
        // the global outgoing word flag still belongs to term_word().
        self.join_projected_boundary();
    }

    /// The field's real flush already applied acceptance. Project its tail
    /// without re-querying the old buffer or rejecting it a second time.
    pub(in crate::mandoc::inline::flow) fn hard_break_after_field_projection_with_origin(
        &mut self,
        native: Option<&super::super::definition::NativeFieldDevice>,
        origin: CompletedRowOrigin,
    ) {
        self.hard_break_using_field(native, true, origin, HardBreakBoundary::Ordinary);
    }

    pub(in crate::mandoc::inline::flow) fn hard_break_after_definition_body_source_line(
        &mut self,
        native: &super::super::definition::NativeFieldDevice,
    ) {
        self.hard_break_using_field(
            Some(native),
            true,
            CompletedRowOrigin::LiteralText,
            HardBreakBoundary::DefinitionBodySourceLine,
        );
    }

    fn hard_break_using_field(
        &mut self,
        captured: Option<&super::super::definition::NativeFieldDevice>,
        projected: bool,
        origin: CompletedRowOrigin,
        boundary: HardBreakBoundary,
    ) -> bool {
        let had_native_buffer = self.has_unconsumed_field_cells();
        let unprinted_field_tail = had_native_buffer
            && if projected {
                captured
                    .is_some_and(super::super::definition::NativeFieldDevice::closes_unprinted_row)
            } else {
                self.native_field_closes_unprinted_row()
            };
        let exited_discarded_buffer = self.discarded_exited_definition_buffer();
        let exited_definition_row = self.has_open_exited_definition_row();
        // term_newln() flushes the plain flush unit through the same
        // term_flushln(): a definitive rejection ends its own row here.
        let (plain_flush, fitting_heading_tail) = self.consume_hard_break_buffer(
            projected,
            origin,
            boundary == HardBreakBoundary::ManSectionHeading,
        );
        let represented_equation_row = self.take_represented_equation_row(plain_flush.rejected());
        let closes_preceding_printed_row = captured
            .is_some_and(super::super::definition::NativeFieldDevice::closes_preceding_printed_row)
            || plain_flush.closes_represented_row();
        self.observe_hard_break_boundary(closes_preceding_printed_row);
        // term_newln() flushes only an occupied terminal cell. A completed
        // `\zX` glyph and a buffered `\p` both advanced the native buffer;
        // a bare armed `\z` did not and remains ordered before the next word.
        // A definitively rejected flush unit still occupied the native
        // buffer: term_newln() flushed it (lastcol > 0), term_flushln()
        // reset the buffer (term.c:233-237), and the nbr == 0 pass ended
        // its own row (term.c:250-253). The rejection must retire here.
        let retiring_rejection = self.execution.wipe_remainder || plain_flush.rejected();
        if !self.has_formatter_cell()
            && !had_native_buffer
            && !exited_definition_row
            && !exited_discarded_buffer
            && !retiring_rejection
        {
            if self.external_head_row_pending {
                // term_newln() still flushes the detached native tag row.
                // term_flushln() clears a bare \\z before the next BODY word.
                self.execution.zero_advance.discard_at_row_end();
                self.external_head_row_pending = false;
            }
            // A detached man HEAD can leave taboff live with no BODY cells.
            // An empty term_newln() still resets the active register.
            self.execution.plain_input.buffer.set_tab_offset(0);
            self.reset_native_tab_origin();
            return false;
        }
        // term.c:143-146 with 233-237: a definitively rejected unit dies
        // whole - including a `\z`-generated glyph still pending in the
        // zero-advance register. A bare armed `\z` wrote no cell and keeps
        // its request alive across the boundary (term.c:836-838), so it
        // still settles through the ordinary flush.
        self.flush_zero_advance();
        // An unmodeled rewind has no independent pass proving an empty
        // device row. If the HEAD is still detached, its synthetic tail
        // closes that pending row; the block owner already represents it.
        let unproved_head_close = self.external_head_row_pending
            && unprinted_field_tail
            && captured.is_some_and(|field| {
                matches!(
                    field.receipt,
                    super::super::field_buffer::FlushReceipt::UnmodeledRewind
                )
            });
        self.external_head_row_pending = false;
        let completed_unprinted_row = !unproved_head_close
            && !closes_preceding_printed_row
            && (plain_flush.rejected()
                || unprinted_field_tail
                || plain_flush.closes_unprinted_row()
                || !self.in_definition_field()
                    && self.execution.completed_vertical_rows > 0
                    && self.execution.formatter_column == FormatterColumn::Advanced
                    && !self
                        .nodes
                        .iter()
                        .rev()
                        .take_while(|node| !matches!(node, Inline::LineBreak { .. }))
                        .any(|node| has_rendered_formatter_glyph(std::slice::from_ref(node))));
        let current_row_has_printable = self.trailing_row_has_printable_character();
        if !represented_equation_row
            && !closes_preceding_printed_row
            && (had_native_buffer
                || self.execution.formatter_column == FormatterColumn::Advanced
                || (self.execution.word_end_break == WordEndBreak::Pending
                    && matches!(self.nodes.last(), Some(Inline::LineBreak { .. }))))
            && !current_row_has_printable
        {
            // ESCAPE_IGNORE (`\&`) and ESCAPE_BREAK (`\p`) can occupy a
            // fresh native buffer after an earlier line was already closed.
            // Its own term_newln() must remain distinct from that break.
            self.nodes.push(Inline::Text {
                value: String::new(),
            });
        }
        if !represented_equation_row
            && completed_unprinted_row
            && !fitting_heading_tail
            && (origin != CompletedRowOrigin::LiteralText || !current_row_has_printable)
        {
            // term_field() can accept only deferred padding without printing
            // it (term.c:389-427). If the literal owner already represents
            // that row with retained source SP/TAB, the same endline closes
            // that content. A separate empty-row receipt would replay it.
            // After NODE_LINE settled HEAD, the next term_newln closes
            // the BODY's own buffered row (mdoc_term.c:314-317,
            // term.c:475-481). Retain the proof until reading normalization:
            // this row is internal to the definition's content. A rejected
            // native pass likewise closed a real row before any accepted
            // scalar in the literal owner (term.c:143-146,250-253).
            if boundary == HardBreakBoundary::DefinitionBodySourceLine
                && captured.is_some_and(|field| self.has_unprinted_run_in_tail(field))
                || origin == CompletedRowOrigin::LiteralText && plain_flush.rejected()
            {
                self.nodes.push(Inline::anchor(
                    crate::mandoc::literal_reading::INDEPENDENT_BODY_ROW,
                ));
            }
            self.record_completed_rows(1, plain_flush.row_origin(origin));
        }
        // An empty or invisible field can end an already projected device
        // row. term_field() skips NBRZW and unprinted padding (term.c:389-427),
        // so these cells do not start a blank row after the reading break.
        let has_projected_end =
            if closes_preceding_printed_row || exited_definition_row && !had_native_buffer {
                super::ends_with_executed_line_break(&self.nodes)
            } else {
                matches!(self.nodes.last(), Some(Inline::LineBreak { .. }))
            };
        let project_delimiter = !represented_equation_row
            && ((exited_discarded_buffer && !exited_definition_row)
                || !has_projected_end
                || retiring_rejection && !closes_preceding_printed_row);
        // This path reached the real input/device reset. In particular,
        // an NBRZW-only buffer is consumed even without a projected glyph.
        self.note_native_input_retired();
        self.finish_hard_break_projection(project_delimiter);
        // term_newln() does not clear TERMP_NONEWLINE; the next word does.
        fitting_heading_tail
    }

    fn retire_projected_equation_boundary(&mut self) -> bool {
        if !self.execution.detached_equation_row || has_rendered_formatter_glyph(&self.nodes) {
            return false;
        }
        let mut breaks =
            self.nodes.iter().enumerate().filter_map(|(index, node)| {
                matches!(node, Inline::LineBreak { .. }).then_some(index)
            });
        let (Some(index), None) = (breaks.next(), breaks.next()) else {
            return false;
        };
        self.nodes.remove(index);
        self.remap_output_positions(super::row_origins::OutputNodeEdit {
            start: index,
            removed: 1,
            inserted: 0,
        });
        true
    }

    fn take_represented_equation_row(&mut self, rejected: bool) -> bool {
        // A word-internal break can close the detached display's row before
        // the explicit break settles the rejected prose buffer. Retire only
        // the duplicate boundary; the rejected row still needs its receipt.
        if rejected && self.retire_projected_equation_boundary() {
            return false;
        }
        if !self.execution.detached_equation_row
            || has_rendered_formatter_glyph(&self.nodes)
            || self
                .nodes
                .iter()
                .any(|node| matches!(node, Inline::LineBreak { .. }))
        {
            return false;
        }
        // A rejected following word can leave a row-presentation receipt for
        // the already-owned row. It cannot become the first line's origin of
        // the next paragraph.
        for index in (0..self.nodes.len()).rev() {
            if super::row_origins::is_layout_carrier(&self.nodes[index]) {
                self.nodes.remove(index);
                self.remap_output_positions(super::row_origins::OutputNodeEdit {
                    start: index,
                    removed: 1,
                    inserted: 0,
                });
            }
        }
        true
    }

    fn has_open_exited_definition_row(&self) -> bool {
        self.execution
            .detached_device_row
            .is_some_and(|row| row.page_origin_printed || row.viscol > 0)
            || self
                .execution
                .definition
                .as_ref()
                .is_some_and(|definition| {
                    definition.hang_row.native_row_occupied()
                        && self
                            .execution
                            .author_execution
                            .as_ref()
                            .is_some_and(|execution| {
                                matches!(
                                    execution.break_effect,
                                    super::super::AuthorBreakEffect::Line
                                )
                            })
                })
    }

    fn has_unconsumed_field_cells(&self) -> bool {
        let buffer = if let Some(definition) = &self.execution.definition {
            &definition.field_buffer
        } else {
            &self.execution.plain_input.buffer
        };
        buffer.resume_offset() < buffer.cells().len()
    }

    pub(super) fn has_unprinted_run_in_tail(
        &self,
        field: &super::super::definition::NativeFieldDevice,
    ) -> bool {
        self.execution
            .definition
            .as_ref()
            .is_some_and(|state| state.run_in_continuation)
            && self.has_unconsumed_field_cells()
            && field.closes_unprinted_row()
            && field.receipt.accepted_passes().is_some()
    }

    pub(super) fn trailing_row_has_printable_character(&self) -> bool {
        self.nodes
            .iter()
            .rev()
            .take_while(|node| !matches!(node, Inline::LineBreak { .. }))
            .any(|node| has_printable_character(std::slice::from_ref(node)))
    }

    fn consume_hard_break_buffer(
        &mut self,
        projected: bool,
        origin: CompletedRowOrigin,
        man_section_heading: bool,
    ) -> (super::super::plain_input::PlainFlushOutcome, bool) {
        use super::super::plain_input::{PlainFlushBoundary, PlainFlushOutcome};
        let rejected = if projected {
            self.execution
                .definition
                .as_ref()
                .is_some_and(|state| state.hang_row.field_discarded)
        } else if self.in_definition_field() {
            // term_newln() flushes the same tcol->buf after a TAG request
            // cleared NOBREAK. A definition session still owns that input;
            // consume its receipt before the row reset retires the cells.
            self.discard_unprinted_definition_field_output()
        } else {
            let boundary = match origin {
                _ if man_section_heading => PlainFlushBoundary::ManSectionHeading,
                CompletedRowOrigin::LiteralText => PlainFlushBoundary::LiteralLineEnd,
                CompletedRowOrigin::Layout | CompletedRowOrigin::HardLine => {
                    PlainFlushBoundary::Layout
                }
            };
            let (outcome, fitting_heading_tail) = self.retire_plain_row(boundary);
            if let Some(from) = outcome.rejection_start() {
                self.note_section_rejection(from);
            }
            return (outcome, fitting_heading_tail);
        };
        let outcome = if rejected {
            PlainFlushOutcome::Rejected {
                from: None,
                after_printed_pass: false,
                closes_represented_row: false,
            }
        } else {
            PlainFlushOutcome::Ordinary
        };
        (outcome, false)
    }

    fn observe_hard_break_boundary(&mut self, closes_preceding_printed_row: bool) {
        if (!self.execution.has_printable_content || closes_preceding_printed_row)
            && self.execution.leading_line_boundary == LeadingLineBoundary::None
        {
            // An ordinary blank can set the projection's printable flag,
            // while its real flush only closes the inherited HEAD row.
            // Publish that boundary before its vspace successor, so the
            // existing BODY observer retires HEAD rather than the new gap.
            self.execution.leading_line_boundary =
                LeadingLineBoundary::AtVisibleCheckpoint(self.execution.visible_glyph_epoch);
        }
    }

    fn finish_hard_break_projection(&mut self, project_delimiter: bool) {
        // This is a committed device-row end, including a detached HEAD
        // whose buffer already belongs to another IR owner. ascii_endline()
        // consumes ti here; an owner drain or a retained HANG field does not.
        let offset = self
            .execution
            .definition
            .as_ref()
            .map_or(0, |state| state.field_offset_units);
        self.execution.row_presentation.endline_at(offset);
        self.execution.detached_equation_row = false;
        self.execution.boundary = PendingBoundary::Ordinary;
        self.execution.empty_word = false;
        self.execution.trailing_output = TrailingOutput::None;
        self.execution.pending_word_spaces.clear();
        self.execution.pending_field_spaces = 0;
        self.execution.word_end_break = WordEndBreak::Clear;
        self.execution.wipe_remainder = false;
        self.execution.formatter_column = FormatterColumn::Origin;
        if project_delimiter {
            let row_indent = self.take_definition_row_indent();
            push_row_break(&mut self.nodes, row_indent);
            self.note_definition_output_row();
            self.execution.last_visible_character = Some('\n');
        }
        self.execution.final_word_join = Some(false);
        if let Some(definition) = &mut self.execution.definition {
            // A committed hard break closes the native device row even when
            // the HEAD is still in its TAG field. Otherwise an overrun tag
            // leaves stale viscol for a later discarded buffer.
            definition.hang_row.endline();
            definition.field_buffer.clear();
            definition.field_buffer.set_tab_offset(0);
            definition.clear_word_anchors();
        }
        if self.execution.definition.is_none() {
            self.execution.detached_device_row = None;
            // term_flushln() resets the plain unit with the same row
            // (term.c:233-237): the next word starts a fresh buffer whose
            // output interval begins after this committed row.
            self.execution.plain_input.retire_row_at(self.nodes.len());
        }
        if let Some(author) = &mut self.execution.author_execution {
            // term_flushln() commits its accepted prefix before it starts
            // another field. A later nbr=0 may discard only the new suffix.
            author.field_output_start = self.nodes.len();
        }
    }

    pub(in crate::mandoc::inline::flow) fn commit_table_row_projection(
        &mut self,
        project_delimiter: bool,
        native_data: bool,
    ) {
        self.finish_hard_break_projection(project_delimiter);
        if native_data {
            self.nodes.push(super::RowReceipt::TableDataEnd.anchor());
        } else if project_delimiter {
            self.record_device_row_end();
        }
        self.tighten_next_boundary();
    }

    pub(in crate::mandoc) fn has_formatter_cell(&self) -> bool {
        self.execution.formatter_column == FormatterColumn::Advanced
            || self.execution.zero_advance.has_buffered_glyph()
            || self.execution.word_end_break == WordEndBreak::Pending
    }

    pub(in crate::mandoc) fn has_invisible_formatter_cell(&self) -> bool {
        self.execution.formatter_column == FormatterColumn::Advanced
            && !self.trailing_row_has_printable_character()
    }
}
