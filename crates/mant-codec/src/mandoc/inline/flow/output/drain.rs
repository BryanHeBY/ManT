//! Drain IR ownership after the live formatter's real boundary executes.

use super::super::definition::{NativeFieldDevice, PreservedDefinitionField};
use super::super::plain_input::PlainFlushBoundary;
use super::super::{
    FormatterColumn, Inline, InlineBuilder, InlineExecutionState, NativeInputRetirement,
    PendingBoundary, PreservedInlineState, WordEndBreak, has_printable_character,
};
use super::CompletedRowOrigin;
use super::projection::{
    finalize_inline_output, has_rendered_formatter_glyph, retain_inline_identities,
    trim_output_terminators,
};

/// The one real HEAD post captured before acceptance can advance its output
/// cursor. Inspection and retirement consume this same old-state receipt.
pub(in crate::mandoc) struct FormatterLineBoundary {
    native: Option<NativeFieldDevice>,
    invisible_native_row_end: bool,
    occupied_head_row: bool,
    native_tail_end: bool,
}

impl FormatterLineBoundary {
    pub(in crate::mandoc) fn native(&self) -> Option<&NativeFieldDevice> {
        self.native.as_ref()
    }

    pub(in crate::mandoc) fn closes_invisible_row(&self) -> bool {
        self.invisible_native_row_end
    }
}

impl InlineBuilder {
    /// Retire an already flushed field's IR owner without resetting TABREF.
    /// `term_flushln()` retains `taboff` even when it ended the device row;
    /// only `term_newln()` resets it (term.c:169-172,475-481). Transfer that
    /// actual register without retaining the drained HEAD's field geometry.
    pub(in crate::mandoc) fn take_flushed_field_segment(
        &mut self,
    ) -> (
        Vec<Inline>,
        bool,
        Vec<CompletedRowOrigin>,
        super::OutputRowEnd,
    ) {
        let tab_offset = self
            .execution
            .definition
            .as_ref()
            .map(|state| state.field_buffer.tab_offset());
        let output = self.take_paragraph_segment(false);
        if let Some(tab_offset) = tab_offset {
            self.definition_state_mut()
                .field_buffer
                .set_tab_offset(tab_offset);
        }
        output
    }

    pub(in crate::mandoc) fn finish(mut self) -> Vec<Inline> {
        self.flush_zero_advance();
        self.finish_nodes()
    }

    /// A definition HEAD hands its completed source rows to the item layout.
    /// Only a paragraph terminator may discard a trailing `LineBreak`.
    pub(in crate::mandoc) fn finish_preserving_rows(mut self) -> Vec<Inline> {
        self.flush_zero_advance();
        self.drain_ir_nodes()
    }

    /// Detach a pending native control word at an IR owner boundary with no
    /// native newline. `man_term.c::pre_SS/post_SH` let the HEAD be the first
    /// owner to execute `term_newln()`. Only the earlier, completed rows
    /// belong to the old owner; the unresolved control cells (including
    /// their `term_word()` separators) are not a row yet.
    pub(in crate::mandoc) fn handoff_unprinted_plain_input(&mut self) -> bool {
        use super::super::field_buffer::FieldCell;
        let cells = self.execution.plain_input.buffer.cells();
        let output_start = self
            .execution
            .plain_input
            .output_start
            .min(self.nodes.len());
        if self.execution.definition.is_some()
            || self.execution.zero_advance.has_buffered_glyph()
            || !cells.iter().any(|cell| {
                matches!(
                    cell,
                    FieldCell::ZeroWidthGraph | FieldCell::Breakpoint | FieldCell::BreakMarker
                )
            })
            || !cells.iter().all(|cell| {
                matches!(
                    cell,
                    FieldCell::ZeroWidthGraph
                        | FieldCell::Breakpoint
                        | FieldCell::BreakMarker
                        | FieldCell::TabReference
                        | FieldCell::BreakableBlank
                )
            })
            || has_rendered_formatter_glyph(&self.nodes[output_start..])
        {
            return false;
        }
        let mut provisional = self.nodes.split_off(output_start);
        retain_inline_identities(&mut provisional);
        self.nodes.extend(provisional);
        self.execution.plain_input.detach_output_owner();
        self.execution.retire_output_owner();
        true
    }

    pub(in crate::mandoc) fn take_paragraph_before_native_flush(
        &mut self,
    ) -> Option<(
        Vec<Inline>,
        bool,
        Vec<CompletedRowOrigin>,
        super::OutputRowEnd,
    )> {
        if !self.handoff_unprinted_plain_input() {
            return None;
        }
        Some(self.take_closed_paragraph_projection(false))
    }

    /// Transfer already completed rows to the block owner without retiring
    /// the native input or resetting the next owner's execution registers.
    pub(in crate::mandoc) fn take_closed_paragraph_projection(
        &mut self,
        trim_terminator: bool,
    ) -> (
        Vec<Inline>,
        bool,
        Vec<CompletedRowOrigin>,
        super::OutputRowEnd,
    ) {
        let completed_rows = super::row_observation::trailing_paragraph_row_origins(&self.nodes);
        let closed_graph_tail = self.closed_graph_tail();
        if !completed_rows.is_empty() {
            self.retire_completed_paragraph_tail();
        } else if trim_terminator {
            super::consume_one_row_ending(&mut self.nodes);
        }
        let output = self.drain_ir_nodes();
        (output, false, completed_rows, closed_graph_tail)
    }

    fn retire_completed_paragraph_tail(&mut self) {
        let tail = self.nodes.iter().rposition(|node| {
            !matches!(node, Inline::LineBreak { .. })
                && has_rendered_formatter_glyph(std::slice::from_ref(node))
        });
        let mut identities = self.nodes.split_off(tail.map_or(0, |index| index + 1));
        retain_inline_identities(&mut identities);
        self.nodes.extend(identities);
    }

    /// Drain one IR paragraph without ending the formatter's execution
    /// lifetime.  Only paragraph-local joins and row projections reset; the
    /// source formatter's keep, author, spacing, and vertical-space registers
    /// remain in this same execution state.
    pub(in crate::mandoc) fn take_paragraph_segment(
        &mut self,
        line_request: bool,
    ) -> (
        Vec<Inline>,
        bool,
        Vec<CompletedRowOrigin>,
        super::OutputRowEnd,
    ) {
        if line_request {
            // roff_term_pre_br() reaches term_newln() even with an empty
            // input buffer; the output drain alone has no such effect.
            self.tighten_next_boundary();
        }
        // term_newln() consumes first, then the output owner accounts for
        // every row in its receipt (term.c:143-146,220,250-253). Doing this
        // in finish_nodes() is too late: the block row count is already
        // detached, and trimming would erase the rejected pass's endline.
        let plain_flush = self.retire_plain_flush_unit(PlainFlushBoundary::Layout);
        if plain_flush.rejected() || line_request && plain_flush.closes_unprinted_row() {
            // A real block .sp/.br consumes this native tail here. Ordinary
            // blanks reach term_flushln's endline even when nbr == 0;
            // their filtered IR text cannot supply an invisible-row fallback.
            // A pure owner drain must not manufacture that native close.
            self.record_completed_rows(1, plain_flush.row_origin(CompletedRowOrigin::Layout));
            self.execution.zero_advance.discard_at_row_end();
            self.execution.word_end_break = WordEndBreak::Clear;
            self.execution.formatter_column = FormatterColumn::Origin;
        }
        // finish_nodes() trims a trailing break because it normally ends an
        // IR paragraph. If another invisible cell is already active after
        // that break, the break closed a real earlier row (term_newln()) and
        // must remain between the two cells.
        let carry_armed_zero_advance = !self.has_formatter_cell();
        let armed = carry_armed_zero_advance && self.execution.zero_advance.take_armed();
        let empty_word_end_break = self.take_unrepresented_word_end_break();
        self.flush_zero_advance();
        let mut invisible_formatter_cell = self.has_invisible_formatter_cell();
        // .br and the final pre_br() phase of .sp close an occupied native
        // cell before this output owner is drained. A preceding visible row
        // can already end in LineBreak while the current empty-word cell has
        // no glyph of its own; it still needs its own completed row. A bare
        // pending \p is already transferred through empty_word_end_break,
        // so it cannot also claim a completed empty-word row.
        let requested_invisible_row = line_request
            && invisible_formatter_cell
            && !empty_word_end_break
            && !self.external_head_row_pending;
        let trailing_invisible_rows = if requested_invisible_row {
            let mut rows = 0u16;
            let mut row_has_glyph = false;
            for node in &self.nodes {
                if matches!(node, Inline::LineBreak { .. }) {
                    rows = if row_has_glyph {
                        0
                    } else {
                        rows.saturating_add(1)
                    };
                    row_has_glyph = false;
                } else {
                    row_has_glyph |= has_rendered_formatter_glyph(std::slice::from_ref(node));
                }
            }
            rows
        } else {
            0
        };
        // Trailing LineBreak nodes own already closed rows; the current
        // invisible cell is a later row. A bare \p was excluded above and
        // is transferred separately through empty_word_end_break.
        let mut completed_rows =
            super::row_observation::trailing_paragraph_row_origins(&self.nodes);
        let extra_rows = usize::from(requested_invisible_row)
            + usize::from(trailing_invisible_rows).saturating_sub(completed_rows.len());
        completed_rows.extend(std::iter::repeat_n(CompletedRowOrigin::Layout, extra_rows));
        // The accepted tail's executed close survives transferring completed
        // request rows to their gap owner. Read before retiring those private
        // receipts; an empty IR drain cannot reopen term_vspace's endline.
        let closed_graph_tail = self.closed_graph_tail();
        if !completed_rows.is_empty() {
            // Native execution has already ended these rows. The block owner
            // carries their ordered receipts across the structural split.
            // Remove their old inline projection and any later invisible
            // word cell; a plain paragraph terminator remains trimmable.
            // term_fill() can end a row whose only buffered cells are
            // breakable blanks from a visited whitespace-only TEXT. Those
            // cells are printable to our inline model, yet still form an
            // additional physical row after term_vspace().
            let active_invisible_cell = self.execution.formatter_column
                == FormatterColumn::Advanced
                && !self
                    .nodes
                    .iter()
                    .rev()
                    .take_while(|node| !matches!(node, Inline::LineBreak { .. }))
                    .any(|node| has_rendered_formatter_glyph(std::slice::from_ref(node)));
            if active_invisible_cell && !requested_invisible_row {
                completed_rows.push(CompletedRowOrigin::Layout);
            }
            // The completed-row owner now accounts for this cell. The old
            // invisible-word fallback must not manufacture it a second time.
            invisible_formatter_cell &= !active_invisible_cell;
            self.retire_completed_paragraph_tail();
        }
        let completed_invisible_row =
            invisible_formatter_cell && matches!(self.nodes.last(), Some(Inline::LineBreak { .. }));
        let mut children = self.finish_nodes();
        if completed_invisible_row {
            children.push(Inline::line_break());
        }
        if invisible_formatter_cell && !empty_word_end_break && !has_printable_character(&children)
        {
            children.push(Inline::Text {
                value: String::new(),
            });
        }
        self.execution.reset_paragraph_segment(armed);
        (
            children,
            empty_word_end_break,
            completed_rows,
            closed_graph_tail,
        )
    }

    /// Finish one native formatter line and return a bare `\\z` request only
    /// when no formatter cell was occupied.
    ///
    /// CVS `term_newln()` calls `term_flushln()` only after text, a pending
    /// glyph, or another formatter event occupied the current cell.  That
    /// flush clears both backtracking flags.  An otherwise empty line leaves
    /// `TERMP_BACKAFTER` live for the next formatter word.  Returning the
    /// surviving flag together with the committed output prevents callers
    /// from exporting state before this boundary has executed.
    pub(in crate::mandoc) fn prepare_formatter_line(&mut self) -> FormatterLineBoundary {
        if self.discarded_exited_definition_buffer() {
            // A prior rejected TAG field can leave an occupied, unprinted
            // row. Its close precedes this HEAD post (mdoc_term.c::termp_it_post).
            self.hard_break();
        }
        let _ = self.commit_definition_row_origin();
        // This is the HEAD post's real term_newln()/term_flushln(), not an
        // owner drain. Capture before acceptance advances projection ranges;
        // geometry is restored already, and pending glyphs enter their owner
        // before that receipt projects actual same-row padding and origins.
        let native = self.native_field_device(false);
        // The mdoc HEAD ledger has the list's actual pad/break flags, so
        // its accepted NBRZW field can prove a physical close even without
        // an IR glyph (term_fill():340-349, term_flushln():250-253).
        // Man's detached HEAD uses its established pre/post contract:
        // pre_IP/pre_TP set NOBREAK before post flush (man_term.c:525-668).
        // Its ordinary-line scratch ledger is not evidence of that close.
        let invisible_native_row_end = self.execution.macro_set == libmandoc_rs::MacroSet::Mdoc
            && self
                .execution
                .definition
                .as_ref()
                .is_some_and(|state| !state.field_buffer.is_empty())
            // Earlier accepted HEAD rows are already committed. Their IR
            // glyphs cannot represent the final NBRZW-only row that this
            // precise flush closes (term_fill():340-349, term_flushln():250-253).
            && native.as_ref().is_some_and(NativeFieldDevice::closes_unprinted_row)
            && !self.execution.zero_advance.has_buffered_glyph();
        // The actual HEAD post receipt also supplies its occupied row to
        // BODY; observing it cannot require a second numeric field sweep.
        let occupied_head_row = native
            .as_ref()
            .is_some_and(NativeFieldDevice::has_occupied_row);
        let native_tail_end = if let Some(device) = &native {
            self.project_captured_definition_field(device)
        } else {
            self.discard_unprinted_definition_field_output()
        };
        self.settle_provisional_definition_break();
        FormatterLineBoundary {
            native,
            invisible_native_row_end,
            occupied_head_row,
            native_tail_end,
        }
    }

    pub(in crate::mandoc) fn finish_captured_formatter_line(
        mut self,
        preserve_rows: bool,
        boundary: FormatterLineBoundary,
        retain_tab_origin: bool,
    ) -> (
        Vec<Inline>,
        InlineExecutionState,
        bool,
        NativeInputRetirement,
    ) {
        let FormatterLineBoundary {
            native,
            invisible_native_row_end,
            occupied_head_row,
            native_tail_end,
        } = boundary;
        let surviving_armed = if self.has_formatter_cell() {
            false
        } else {
            self.execution.zero_advance.take_armed()
        };
        // TERMP_NOBREAK / TERMP_HANG keep p->viscol and p->minbl open across
        // HEAD post into BODY (`mdoc_term.c:790-816, 950-952`; `term.c:113-116,
        // 250-253, 389-442`), so record proved open ink for later coverage.
        let open_ink = (preserve_rows
            && occupied_head_row
            && self.execution.has_persistent_native_field_scope())
        .then(|| {
            let device = native.as_ref()?;
            let accepted = device.receipt.accepted_passes()?;
            let pass = accepted.all().last()?;
            let state = self.execution.definition.as_ref()?;
            let text = state.field_buffer.proved_open_ink(pass)?;
            // device.viscol is measured from presentation.parent, so subtract
            // the HEAD's own relative field_offset_units to keep viscol in the
            // same HEAD-relative frame as retire_covered_head_ink().
            let head_viscol = device
                .viscol
                .saturating_sub(state.field_offset_units.saturating_add(11) / 24);
            Some((text, head_viscol, device.next_field_gap_cells))
        })
        .flatten();
        self.flush_zero_advance();
        self.retire_native_field_with_device(native.as_ref());
        let tab_offset = self
            .execution
            .definition
            .as_ref()
            .map_or(0, |state| state.field_buffer.tab_offset());
        if let Some((ink, viscol, minbl)) = open_ink {
            self.execution.remember_open_head_ink(ink, viscol, minbl);
        }
        // term_flushln() consumed every old input cell, including the
        // automatic separator after an empty HEAD operand. The persistent
        // native ledger retains viscol/minbl; this old IR projection debt
        // must not be replayed as a scalar in the next BODY owner.
        self.execution.pending_word_spaces.clear();
        if native_tail_end || invisible_native_row_end {
            self.nodes.push(Inline::line_break());
            self.note_definition_output_row();
        }
        let output = if preserve_rows {
            self.execution.word_end_break = WordEndBreak::Clear;
            self.drain_ir_nodes()
        } else {
            self.finish_nodes()
        };
        self.execution.reset_consumed_projection(surviving_armed);
        // A line close selects NOSPACE even if the flushed field leaves
        // viscol live (term.c:475-481). For man definitions, pre_IP/pre_TP
        // (BODY) selects NOSPACE and the HEAD post keeps taboff.
        self.execution.native_word_spacing = super::super::NativeWordSpacing::NoSpace;
        self.execution.boundary = PendingBoundary::Tight;
        if retain_tab_origin {
            // term_flushln() retains taboff even if its width check ended
            // the device row. The accepted register follows the live tcol
            // into BODY, including when the completed HEAD field detached.
            let buffer = if let Some(state) = &mut self.execution.definition {
                &mut state.field_buffer
            } else {
                &mut self.execution.plain_input.buffer
            };
            buffer.set_tab_offset(tab_offset);
        } else {
            self.reset_native_tab_origin();
        }
        (
            output,
            self.execution,
            occupied_head_row,
            self.input_retirement,
        )
    }

    /// Execute the actual original mdoc It BODY post, exactly once.
    pub(in crate::mandoc) fn finish_mdoc_item_body(
        &mut self,
        origin: CompletedRowOrigin,
        follows_head_source_close: bool,
        closed_request_row: bool,
    ) {
        if self
            .execution
            .definition
            .as_ref()
            .is_some_and(|state| state.run_in_continuation)
        {
            self.finish_run_in_field_row_with_body_gap(
                closed_request_row
                    || origin == CompletedRowOrigin::LiteralText && follows_head_source_close,
                if closed_request_row {
                    origin
                } else {
                    CompletedRowOrigin::Layout
                },
            );
        } else {
            self.execute_native_newline_with_origin(origin);
        }
        self.execution.clear_native_list_part_flags();
    }

    /// Settle run-in output after the caller's native post.
    /// An IR paragraph drain or a Preserve return must not invoke this.
    pub(in crate::mandoc) fn finish_run_in_field_row(&mut self) {
        self.finish_run_in_field_row_with_body_gap(false, CompletedRowOrigin::Layout);
    }

    fn finish_run_in_field_row_with_body_gap(
        &mut self,
        follows_head_source_close: bool,
        body_gap_origin: CompletedRowOrigin,
    ) {
        // This entry represents the real BODY post, including the ordinary
        // no-field path. term_newln() selects NOSPACE before testing cells.
        self.tighten_next_boundary();
        if self.execution.definition.is_none() && self.execution.detached_device_row.is_some() {
            // A fitting detached HEAD already consumed its input buffer,
            // leaving only viscol/minbl live. The BODY post still executes
            // term_newln() over that occupied device row (term.c:475-481).
            self.hard_break();
            return;
        }
        if !self
            .execution
            .definition
            .as_ref()
            .is_some_and(|state| state.run_in_continuation)
        {
            if self.execution.definition.is_none() && self.execution.plain_input.buffer.is_empty() {
                // A non-fitting man HEAD already ended its device row,
                // but an empty BODY post still resets its tab origin.
                self.execution.plain_input.buffer.set_tab_offset(0);
            }
            return;
        }
        // term_newln()477-480 calls term_flushln() only for a buffered cell
        // or an occupied device row. A bare BACKAFTER is neither: retiring
        // this field owner must leave it live for the next formatter word.
        let flushes_buffer =
            self.has_formatter_cell()
                || self.execution.definition.as_ref().is_some_and(|state| {
                    !state.field_buffer.is_empty() || state.hang_row.viscol > 0
                });
        if flushes_buffer {
            // A no-break flush may have committed HEAD glyphs while leaving
            // their device row occupied (term.c:250-253). A graphless BODY
            // tail closes that same represented row, rather than emitting a
            // second blank row in the description's output owner.
            let closes_represented_head = self.external_head_row_pending
                && self
                    .execution
                    .definition
                    .as_ref()
                    .is_some_and(|state| state.hang_row.viscol > 0);
            let mut native = self.native_field_device(false);
            if let Some(edit) = self.commit_definition_row_origin()
                && let Some(device) = &mut native
            {
                device.remap_output_positions(edit);
            }
            self.flush_zero_advance();
            let extra_row_end = if let Some(device) = &native {
                self.project_captured_definition_field(device)
            } else {
                self.discard_unprinted_definition_field_output()
            };
            // The inset/diag BODY post calls term_newln() just like the
            // no-fill source-line gate (mdoc_term.c:939-945). After that
            // gate closed HEAD, a buffered invisible BODY word can make
            // the post end a separate row even when its pass was accepted.
            let body_gap = follows_head_source_close
                && native
                    .as_ref()
                    .is_some_and(|field| self.has_unprinted_run_in_tail(field))
                && !self.trailing_row_has_printable_character();
            self.retire_native_field_with_device(native.as_ref());
            self.record_completed_rows(
                u16::from((extra_row_end || body_gap) && !closes_represented_head),
                if body_gap {
                    // A run-in setup consumed by pre_br cannot donate
                    // padding to this independent literal BODY row.
                    body_gap_origin
                } else {
                    CompletedRowOrigin::Layout
                },
            );
        }
        if let Some(state) = &mut self.execution.definition {
            state.field_buffer.clear();
            state.clear_word_anchors();
            state.deferred_head_projection = None;
            state.run_in_continuation = false;
        }
        // term_flushln()235-237 clears the consumed buffer for every field,
        // including NOBREAK fields whose device row remains open. That old
        // buffer is not a new invisible cell owned by the draining BODY.
        if flushes_buffer {
            self.execution.formatter_column = FormatterColumn::Origin;
            self.execution.word_end_break = WordEndBreak::Clear;
            self.execution.zero_advance.discard_at_row_end();
        }
        self.reset_native_tab_origin();
    }

    /// Return an inner scope without forcing a pending `\\z` glyph to become
    /// visible.  CVS mandoc carries its backtracking flags through nested
    /// `term_word()` calls, so the caller must continue the state in the
    /// surrounding inline stream before committing it at a real boundary.
    ///
    /// Run-in `-inset`/`-diag` HEAD post does not call `term_newln()`
    /// (`mdoc_term.c:757-772, 939-945`). Keep `deferred_head_projection` live
    /// whenever pending layout, editable/positioned/retreated slots, deferred
    /// blanks, or a proved `nbr == 0` rejection (`term.c:143-146, 205-220`)
    /// must resolve against HEAD at the eventual BODY flush.
    pub(in crate::mandoc) fn finish_preserving_execution(
        mut self,
    ) -> (Vec<Inline>, PreservedInlineState, InlineExecutionState) {
        let _ = self.commit_definition_row_origin();
        self.project_definition_owner_prefix();
        let inset_styled_separator = matches!(
            self.run_in_head_word_proof,
            Some(super::super::RunInHeadWordProof::Inset)
        ) && matches!(
            self.execution.font.current,
            super::super::Font::Strong | super::super::Font::Emphasis
        );
        let deferred_head = self
            .execution
            .row_presentation
            .has_pending_layout(self.execution.text_alignment)
            || self.execution.definition.as_ref().is_some_and(|state| {
                !state.field_word_anchors.is_empty()
                    && (self.run_in_head_word_proof.is_some()
                        && (state.field_buffer.has_pending_break_markers()
                            || has_rendered_formatter_glyph(&self.nodes))
                        && state.field_buffer.has_bounded_run_in_projection()
                        || state.field_buffer.has_bounded_decorated_run_in_projection()
                        || inset_styled_separator
                            && state.field_buffer.has_proved_inset_styled_append_entry()
                        || matches!(
                            self.run_in_head_word_proof,
                            Some(super::super::RunInHeadWordProof::Diagonal)
                        ) && state.field_buffer.has_pending_diag_head_projection())
                    || state.field_buffer.has_deferred_blanks()
                    || state.field_buffer.has_positioned_slots()
                    || state.field_buffer.has_pass_retreats()
                    || state.field_buffer.has_proved_rejection()
                    || state.field_buffer.has_marked_backbefore_tail()
                        && self.execution.zero_advance.can_project_prior_slot()
                    || state.field_buffer.awaits_flush()
                        && state.field_buffer.has_pending_break_markers()
                        && state
                            .field_buffer
                            .projection_length(0, state.field_buffer.cells().len())
                            > 0
                    || state
                        .field_buffer
                        .cells()
                        .iter()
                        .any(|cell| matches!(cell, super::super::field_buffer::FieldCell::Tab))
            });
        if let Some(definition) = &mut self.execution.definition {
            definition.deferred_head_projection = deferred_head.then(|| {
                super::super::definition::head_presentation::DeferredHeadProjection::new(
                    &definition.field_word_anchors,
                    self.head_operand_capture.clone(),
                )
            });
            definition.row.retire_row_origin();
            definition.field_buffer.detach_projection_owner();
        }
        let formatter_cell_occupied = self.has_formatter_cell();
        // term.c keeps one NOBREAK field active across the whole list item
        // (mdoc_term.c::termp_it_pre() through the item's BODY post). When
        // the HEAD session ends while that field is still configured, carry
        // it instead of retiring it with the drained output owner.
        let definition_field = self
            .execution
            .definition
            .take()
            .zip(
                self.execution
                    .author_execution
                    .as_ref()
                    .map(|author| author.break_effect),
            )
            .map(|(state, author_effect)| PreservedDefinitionField {
                state,
                author_effect,
            });
        self.detach_pending_operand();
        let mut state = PreservedInlineState {
            zero_advance: std::mem::take(&mut self.execution.zero_advance),
            word_end_break: self.execution.word_end_break == WordEndBreak::Pending,
            definition_field,
            source_continuation: self.execution.final_source_continuation,
            formatter_cell_occupied,
            pending_line_indent: self.execution.pending_line_indent,
            pending_definition_indent: self.pending_definition_indent(),
        };
        // A scope return is not term_newln(). In particular, an authored
        // br/sp at the end of an inset HEAD closed its last physical row;
        // keep that break in the detached term so the BODY cannot run in.
        self.execution.word_end_break = WordEndBreak::Clear;
        // Run-in HEAD post does not flush (mdoc_term.c:939-945). Keep
        // only its private word coordinates until the real BODY flush can
        // return accepted layout and text to this already detached owner.
        let output = self.drain_ir_nodes_with_native_owners(deferred_head);
        if !deferred_head && let Some(field) = &mut state.definition_field {
            field.state.clear_word_anchors();
        }
        // The plain flush unit carries across the scope return like the
        // preserved field's cells, but its IR anchors and output interval
        // belong to the drained owner and cannot cross it.
        self.execution.plain_input.detach_output_owner();
        // The output owner ended, but CVS term_word() still sees the same
        // physical row and word separator after an inset/diag HEAD. Keep its
        // registers, retiring only offsets into the drained node vector.
        self.execution.retire_output_owner();
        (output, state, self.execution)
    }

    fn finish_nodes(&mut self) -> Vec<Inline> {
        self.execution.word_end_break = WordEndBreak::Clear;
        // The paragraph terminator is a term_newln() over the plain flush
        // unit: consume the unit's full receipt before the segment drains -
        // a definitively rejected suffix is trimmed, and its nbr == 0 pass
        // still ended a native row (term.c:143-146 with 233-237 and
        // 250-253). That row event must survive the terminator trim: the
        // empty row precedes whatever the next flow emits.
        self.retire_plain_flush_unit(PlainFlushBoundary::Layout);
        if self.execution.definition.is_none() {
            self.execution.plain_input.clear_input_at(0);
        }
        if !super::row_observation::trailing_device_row_end_receipt(&self.nodes).is_closed() {
            trim_output_terminators(&mut self.nodes);
        }
        self.drain_ir_nodes()
    }

    fn drain_ir_nodes(&mut self) -> Vec<Inline> {
        self.drain_ir_nodes_with_native_owners(false)
    }

    fn drain_ir_nodes_with_native_owners(&mut self, preserve_owners: bool) -> Vec<Inline> {
        if let Some(definition) = &mut self.execution.definition {
            definition.row.retire_row_origin();
        }
        let mut nodes = std::mem::take(&mut self.nodes);

        if let Some(capture) = &self.head_operand_capture {
            super::projection::prepare_inline_output(&mut nodes);
            capture.borrow_mut().observe_accepted_output(&nodes);
            if !preserve_owners {
                super::projection::strip_native_projection_markers(&mut nodes);
            }
        } else if preserve_owners {
            super::projection::prepare_inline_output(&mut nodes);
        } else {
            finalize_inline_output(&mut nodes);
        }
        if let Some(annotations) = &self.execution.zero_advance.annotations {
            annotations.finish_local(&mut nodes);
        }
        nodes
    }
}

#[cfg(test)]
#[path = "drain/tests.rs"]
mod tests;
