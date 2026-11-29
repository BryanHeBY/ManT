// Copyright (c) 2010-2022, 2025, 2026 Ingo Schwarze <schwarze@openbsd.org>
// Copyright (c) 2008, 2009, 2010, 2011 Kristaps Dzonsons <kristaps@bsd.lv>
//
// Permission to use, copy, modify, and distribute this software for any
// purpose with or without fee is hereby granted, provided that the above
// copyright notice and this permission notice appear in all copies.
//
// THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHORS DISCLAIM ALL WARRANTIES
// WITH REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF
// MERCHANTABILITY AND FITNESS. IN NO EVENT SHALL THE AUTHORS BE LIABLE FOR
// ANY SPECIAL, DIRECT, INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES
// WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS, WHETHER IN AN
// ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION, ARISING OUT OF
// OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THIS SOFTWARE.

//! Source and explicit line-request entry points on the shared formatter.

use super::super::native_field::FieldFlag;
#[cfg(test)]
use super::super::native_field::FieldFlags;
use super::super::{
    AuthorBreakEffect, Inline, InlineBuilder, InlineExecutionState, PendingBoundary,
};
use super::state::PendingFieldGapOrigin;

impl InlineExecutionState {
    pub(in crate::mandoc) fn has_initial_man_hanging_field(&self) -> bool {
        self.definition.as_ref().is_some_and(|field| {
            field.native_margin_units.is_some() && field.margin_override.is_none()
        })
    }

    /// The reading paragraph adopts its hanging origin independently of
    /// the live native field. Keep that field's offset and viscol in the
    /// original coordinate system until its post.
    pub(in crate::mandoc) fn set_man_hanging_reading_origin(
        &mut self,
        units: usize,
        shared_first_owner: bool,
    ) -> bool {
        let Some(state) = &mut self.definition else {
            return false;
        };
        state.declared_body_origin = Some(super::state::BodyOriginProjection {
            units: i64::try_from(units).unwrap_or(i64::MAX)
                - i64::from(self.row_presentation.parent),
            padding: if shared_first_owner {
                super::state::BodyPaddingPlacement::Continuation
            } else {
                super::state::BodyPaddingPlacement::Structural
            },
        });
        true
    }

    pub(in crate::mandoc) fn finish_man_hanging_field(&mut self) {
        // post_HP(BODY) already executed term_newln() with its live flags.
        // Restore mt->offset and the page margin without ending an occupied
        // device row left by the old NOBREAK field.
        self.exit_native_field_scope();
    }

    /// `pre_SY(BODY)` assigns mt->offset + len, rather than adding len to
    /// the previous offset. The two output paths can have different parents;
    /// retain one absolute native target and declare its IR placement once.
    pub(in crate::mandoc) fn begin_man_synopsis_body(&mut self, absolute_origin: usize) {
        self.enter_native_field_scope();
        self.native_word_spacing = super::super::NativeWordSpacing::NoSpace;
        self.boundary = PendingBoundary::Tight;
        let relative_origin = i64::try_from(absolute_origin)
            .unwrap_or(i64::MAX)
            .saturating_sub(i64::from(self.row_presentation.parent));
        let state = self.ensure_definition_state();
        // pre_SY(BODY) restores maxrmargin after the narrow name field.
        // The responsive page bound is deliberately not the HEAD's width;
        // keeping that cached bound would wrap even filled BODY words.
        state.native_margin_units = None;
        state.margin_override = Some(usize::MAX / 2);
        state.cleared_field_capacity_columns = 0;
        state.field_offset_units = usize::try_from(relative_origin).unwrap_or_default();
        state.hang_row.field_offset = state.field_offset_units.saturating_add(11) / 24;
        self.declare_name_body_origin();
    }

    /// The actual BODY post already consumed its field, and the caller has
    /// assigned mt->offset as the parent again (man_term.c:884-885).
    pub(in crate::mandoc) fn finish_man_synopsis_body(&mut self) {
        if let Some(state) = &mut self.definition {
            state.field_offset_units = 0;
            state.hang_row.field_offset = 0;
            state.declared_body_origin = None;
        }
        self.exit_native_field_scope();
    }

    /// `post_SY(HEAD)` clears only NOBREAK after its real field flush
    /// (man_term.c:878-881). Keep the cached configuration in that state
    /// when a later IR output owner retires the live field ledger.
    pub(in crate::mandoc) fn clear_man_synopsis_head_no_break(&mut self) {
        if let Some(author) = &mut self.author_execution
            && let AuthorBreakEffect::Field { flags, .. } = &mut author.break_effect
        {
            *flags = flags.without(FieldFlag::NoBreak);
        }
        if let Some(field) = self
            .definition
            .as_mut()
            .and_then(|state| state.no_break.as_mut())
        {
            field.flags = field.flags.without(FieldFlag::NoBreak);
        }
    }
}

impl InlineBuilder {
    pub(in crate::mandoc) fn begin_man_hanging_field(&mut self, margin_units: i64) {
        // man_term.c::pre_HP(BODY) installs NOBREAK|BRIND and two cells of
        // trailspace for a filled first child. Feed this field to the same
        // term_flushln receipt as any other native field. The margin is in
        // basic units: 275u and 276u can straddle the half-EN tail test.
        let flags =
            super::super::native_field::FieldFlags::new(&[FieldFlag::NoBreak, FieldFlag::Brind], 2);
        self.execution.enter_native_field_scope();
        self.inherit_author_execution_with_effect(
            self.execution
                .author_flow()
                .unwrap_or(crate::mandoc::formatter::AuthorFlow::Automatic),
            false,
            AuthorBreakEffect::Field {
                flags,
                gap_cells: 2,
                body_width_columns: 0,
                field_width_columns: 0,
            },
        );
        let field = self.definition_state_mut();
        field.native_margin_units = Some(margin_units);
        field.margin_override = None;
        field.no_break = None;
        field.no_break_cleared = false;
        field.head_flags_cleared = false;
        field.field_offset_units = 0;
        field.hang_row.field_offset = 0;
        field.declared_body_origin = None;
    }

    /// Every definition HEAD eventually reaches `term_fill()`, including
    /// inset/diag/ohang heads without a NOBREAK field. Track accepted and
    /// rejected word-end slices in their shared native input buffer.
    pub(in crate::mandoc) fn begin_definition_head_consumption(&mut self) {
        self.definition_state_mut();
        if self.execution.has_column_output_scope() {
            // A new semantic HEAD owns its authored words, not the preceding
            // column field's deferred positioning pad. Preserve native minbl
            // for the real flush; its display origin is separate IR geometry.
            self.execution.pending_field_spaces = 0;
        }
    }

    pub(in crate::mandoc) fn begin_run_in_head(&mut self) {
        self.definition_state_mut().field_buffer.begin_run_in_head();
    }

    pub(in crate::mandoc) fn set_definition_native_margin(&mut self, units: usize) {
        let presentation = self.execution.row_presentation;
        let state = self.definition_state_mut();
        // It/SY HEAD pre assigns offset + width on the existing tcol.
        // Its width is not an absolute margin when an outer BODY already
        // moved offset, and this assignment replaces a request override.
        state.native_margin_units = Some(
            presentation
                .source_offset_units(state.field_offset_units)
                .saturating_add(i64::try_from(units).unwrap_or(i64::MAX)),
        );
        state.margin_override = None;
    }

    pub(in crate::mandoc) fn has_definition_head(&self) -> bool {
        self.execution
            .definition
            .as_ref()
            .is_some_and(|state| !state.head_flags_cleared && !state.run_in_continuation)
            && self.execution.author_execution.is_some()
    }

    /// CVS `mdoc_term.c` enters `NODE_LINE` before each no-fill child, but
    /// `term_newln()` flushes an active `NOBREAK` definition field. `BRIND` may
    /// start a new row when a tag overruns its width; HANG keeps that row.
    pub(in crate::mandoc) fn no_fill_source_line(&mut self) {
        self.execute_native_newline();
    }

    /// The original Bd BODY post sets BRNEVER for literal/unfilled output,
    /// consumes the live buffer, then clears it even when that device row
    /// remains open under NOBREAK (mdoc_term.c:1474-1483).
    pub(in crate::mandoc) fn finish_display_body(
        &mut self,
        display: Option<libmandoc_rs::DisplayKind>,
    ) {
        if matches!(
            display,
            Some(libmandoc_rs::DisplayKind::Literal | libmandoc_rs::DisplayKind::Unfilled)
        ) {
            self.execution.no_fill_word_active = true;
        }
        self.execute_native_newline();
        self.execution.no_fill_word_active = false;
        if display == Some(libmandoc_rs::DisplayKind::Centered) {
            // Bd BODY post flushes the final row before clearing TERMP_CENTER.
            self.set_text_alignment(mant_ir::TextAlignment::Left);
        }
    }

    /// Execute `term_newln()` before any enclosing node restores geometry.
    /// Source `NODE_LINE` and macro posts share this flush; `roff_pre_br()` is
    /// separate because it also changes the field flags and row origin.
    pub(in crate::mandoc) fn execute_native_newline(&mut self) {
        let _ = self.execute_native_newline_with_tail();
    }

    /// `roff_term_pre_ce()` calls `term_flushln()`, even over an empty buffer.
    /// A HANG tail may keep its device row open; this is not a hard break.
    pub(in crate::mandoc) fn flush_execution_line(&mut self) {
        self.flush_execution_line_with_origin(super::super::CompletedRowOrigin::HardLine);
    }

    /// The same unconditional flush belongs to the active literal owner,
    /// including a row with native cells but no visible scalar.
    pub(in crate::mandoc) fn flush_literal_execution_line(&mut self) {
        self.flush_execution_line_with_origin(super::super::CompletedRowOrigin::LiteralText);
    }

    fn flush_execution_line_with_origin(&mut self, origin: super::super::CompletedRowOrigin) {
        let occupied = self.has_formatter_cell()
            || self.execution.has_open_native_device_row()
            || self
                .execution
                .definition
                .as_ref()
                .is_some_and(|state| !state.field_buffer.is_empty())
            || !self.execution.plain_input.buffer.is_empty();
        if occupied {
            self.consume_execution_line_with_origin(origin, false);
        } else {
            self.flush_empty_execution_line(origin);
        }
        // This is term_flushln(), not the lastcol/viscol guard in
        // term_newln(). A bare \z wrote no cell, but the unconditional
        // flush still clears BACKAFTER and BACKBEFORE (term.c:233-237).
        self.execution.zero_advance.discard_at_row_end();
    }

    fn flush_empty_execution_line(&mut self, origin: super::super::CompletedRowOrigin) {
        let native = self.native_field_device(false);
        let ends_row = native
            .as_ref()
            .is_none_or(super::NativeFieldDevice::ends_row);
        self.retire_native_field_with_device(native.as_ref());
        self.execution.boundary = PendingBoundary::Tight;
        if ends_row {
            // term.c:233-253 applies the ordinary tail even when nbr == 0.
            // Preserve this new empty row, independently of earlier breaks.
            self.execution.row_presentation.endline();
            self.nodes.push(Inline::Text {
                value: String::new(),
            });
            self.nodes.push(Inline::line_break());
            self.note_definition_output_row();
            // This unconditional term_flushln() ended a new empty device
            // row. Transfer its own receipt alongside earlier vspace rows;
            // a paragraph drain must not count only the preceding .sp and
            // trim this additional close (roff_term_pre_ce(), term.c:250).
            self.record_completed_rows(1, origin);
            self.execution.last_visible_character = Some('\n');
        }
    }

    /// Return the consumed native tail to callers with a real post effect.
    /// This is the same execution, never another IR-width observation.
    pub(in crate::mandoc) fn execute_native_newline_with_tail(&mut self) -> bool {
        self.execute_native_newline_with_origin(super::super::CompletedRowOrigin::Layout)
    }

    /// The literal owner receives the same consumed tail as content rows.
    /// Its old `Invisible` classification cannot distinguish a buffered
    /// zero-advance glyph from an accepted NBRZW cell after this flush.
    pub(in crate::mandoc) fn execute_native_literal_newline_with_tail(&mut self) -> bool {
        self.execute_native_newline_with_origin(super::super::CompletedRowOrigin::LiteralText)
    }

    pub(in crate::mandoc) fn execute_native_literal_source_newline(
        &mut self,
        follows_head: bool,
    ) -> bool {
        self.tighten_next_boundary();
        self.consume_execution_line_with_origin(
            super::super::CompletedRowOrigin::LiteralText,
            follows_head,
        )
    }

    pub(in crate::mandoc::inline::flow) fn execute_native_newline_with_origin(
        &mut self,
        origin: super::super::CompletedRowOrigin,
    ) -> bool {
        self.tighten_next_boundary();
        self.consume_execution_line_with_origin(origin, false)
    }

    fn consume_execution_line_with_origin(
        &mut self,
        origin: super::super::CompletedRowOrigin,
        follows_head: bool,
    ) -> bool {
        let _ = self.commit_definition_row_origin();
        if self.execution.definition.as_ref().is_some_and(|state| {
            state.field_buffer.is_empty() && !state.hang_row.native_row_occupied()
        }) {
            // term.c::term_newln tests lastcol || viscol before flushing.
            // A second vspace after endline still selects NOSPACE, but may
            // not revive the previous field's padding or reset BACKAFTER.
            self.execution.boundary = PendingBoundary::Tight;
            self.reset_native_tab_origin();
            return false;
        }
        let resumed = self.begin_resumed_native_line();
        let field = self
            .execution
            .author_execution
            .as_ref()
            .and_then(|execution| match execution.break_effect {
                AuthorBreakEffect::Field {
                    gap_cells,
                    body_width_columns,
                    field_width_columns,
                    flags,
                } => Some((
                    execution.field_output_start,
                    gap_cells,
                    body_width_columns,
                    field_width_columns,
                    flags,
                )),
                AuthorBreakEffect::Line => None,
            });
        let ends_row;
        if let Some((start, gap, body, field_width, flags)) = field {
            let native = self.native_field_device_at(false, None, start);
            ends_row = native
                .as_ref()
                .is_some_and(super::NativeFieldDevice::ends_row);
            self.flush_captured_definition_field_with_origin(
                super::flush::FieldFlush {
                    start,
                    gap,
                    body,
                    width: field_width,
                    flags,
                    boundary: super::flush::FieldFlushBoundary::Continue,
                },
                native,
                origin,
            );
            if self.execution.pending_field_spaces > 0 {
                self.execution.pending_field_gap_origin = PendingFieldGapOrigin::CommittedFlush;
            }
            // NODE_LINE and termp_fd_post() both request term_newln().
            // Even if that flush has no buffered glyph, term_newln() sets
            // NOSPACE for the next term_word(). The retained trailspace is
            // separate and can still position the next HANG field.
            self.execution.boundary = PendingBoundary::Tight;
            self.definition_state_mut()
                .hang_row
                .suppress_next_auto_space = true;
        } else {
            // A cleared TAG field still calls term_flushln() with the
            // current node's offset before print_mdoc_node restores it
            // (term.c:475-481; mdoc_term.c:437-439). Capture the accepted
            // print positions before hard_break retires its native cells.
            let native = self.native_field_device(false);
            ends_row = native
                .as_ref()
                .is_some_and(super::NativeFieldDevice::ends_row);
            if let Some(native) = &native {
                self.project_captured_definition_field(native);
                if follows_head {
                    self.hard_break_after_definition_body_source_line(native);
                } else {
                    self.hard_break_after_field_projection_with_origin(Some(native), origin);
                }
            } else {
                self.project_hard_break_with_origin(origin);
            }
            self.retire_native_field_with_device(native.as_ref());
        }
        if let Some(device) = resumed {
            self.finish_resumed_native_line(&device);
        }
        // term_newln() selects NOSPACE before its conditional buffer flush
        // (term.c:475-480). An empty Line owner can return from hard_break()
        // without any output, but that cannot skip the register transition.
        self.execution.boundary = PendingBoundary::Tight;
        self.reset_native_tab_origin();
        ends_row
    }

    /// Execute an explicit formatter line request inside a definition HEAD.
    ///
    /// CVS keeps `LIST_tag/LIST_hang` in a NOBREAK field until `term_newln()`
    /// has settled that field.  A plain `hard_break()` loses BRIND geometry,
    /// so `.br`, `.ti`, and the break phase of `.sp` must use this entrypoint.
    pub(in crate::mandoc) fn control_line_break(&mut self) -> bool {
        self.control_line_break_with_origin(super::super::CompletedRowOrigin::for_source_mode(
            self.execution.no_fill_word_active,
        ))
    }

    pub(in crate::mandoc) fn control_line_break_with_origin(
        &mut self,
        origin: super::super::CompletedRowOrigin,
    ) -> bool {
        let _ = self.commit_definition_row_origin();
        // term_newln selects NOSPACE before its lastcol/viscol test or flush
        // (term.c:475-481). BRIND/NOBREAK still describe the old buffer here.
        self.tighten_next_boundary();
        let resumed = self
            .execution
            .definition
            .as_ref()
            .and_then(|state| state.no_break);
        let configuration = resumed
            .map(|field| super::flush::FieldFlush {
                start: field.resumed_output_start,
                gap: u8::try_from(field.trailspace_cells).unwrap_or(u8::MAX),
                body: u16::try_from(field.body_width).unwrap_or(u16::MAX),
                width: field.field_capacity_columns,
                flags: field.flags,
                boundary: super::flush::FieldFlushBoundary::Continue,
            })
            .or_else(|| {
                self.execution.author_execution.as_ref().and_then(|author| {
                    match author.break_effect {
                        AuthorBreakEffect::Field {
                            gap_cells,
                            body_width_columns,
                            field_width_columns,
                            flags,
                        } => Some(super::flush::FieldFlush {
                            start: author.field_output_start,
                            gap: gap_cells,
                            body: body_width_columns,
                            width: field_width_columns,
                            flags,
                            boundary: super::flush::FieldFlushBoundary::Continue,
                        }),
                        AuthorBreakEffect::Line => None,
                    }
                })
            });
        let Some(mut field) = configuration else {
            let occupied = self.has_formatter_cell();
            self.execute_native_newline_with_origin(origin);
            return occupied;
        };
        if let Some((flags, _, trailspace)) = self.native_field_parameters(false, resumed) {
            field.flags = flags;
            field.gap = u8::try_from(trailspace).unwrap_or(u8::MAX);
        }
        #[cfg(test)]
        {
            let (cells, viscol) = self.execution.definition.as_ref().map_or(
                (
                    self.execution.plain_input.buffer.cells().len(),
                    self.execution
                        .detached_device_row
                        .map_or(0, |row| row.viscol),
                ),
                |state| (state.field_buffer.cells().len(), state.hang_row.viscol),
            );
            super::control_trace::begin(
                field.flags,
                cells,
                viscol,
                self.execution.boundary == PendingBoundary::Tight,
            );
        }
        let brind = field.flags.contains(FieldFlag::Brind);
        let (body, capacity, old_flags) = (field.body, field.width, field.flags);
        field.boundary = if brind {
            super::flush::FieldFlushBoundary::ExitField
        } else {
            super::flush::FieldFlushBoundary::Continue
        };
        // Capture once while the old field and flags still exist. Projection
        // and the field tail borrow this receipt; the flush owns retirement.
        let occupied = self.execution.definition.as_ref().is_some_and(|state| {
            !state.field_buffer.is_empty() || state.hang_row.native_row_occupied()
        });
        let changed = if occupied {
            let native = self.native_field_device_at(false, resumed, field.start);
            self.flush_captured_definition_field_with_origin(field, native, origin)
        } else {
            // An empty term_newln has no flush. pre-br nevertheless performs
            // its BRIND post below; it cannot revive a previous separator.
            self.execution.pending_field_spaces = 0;
            if brind {
                self.exit_empty_definition_field(body, capacity, old_flags);
            }
            false
        };
        self.definition_state_mut().no_break = None;
        if brind {
            self.note_field_control_cleared_no_break(true, capacity);
            self.move_definition_field_origin_to_body(body);
            self.definition_state_mut().pending_indent = None;
        }
        // Neither clearing BRIND nor changing fill mode executes a new word.
        // Preserve an authored NONEWLINE continuation; NOSPACE is independent.
        self.execution.boundary = PendingBoundary::Tight;
        self.definition_state_mut()
            .hang_row
            .suppress_next_auto_space = true;
        self.reset_native_tab_origin();
        #[cfg(test)]
        super::control_trace::finish(
            self.native_field_parameters(false, None)
                .map(|value| value.0),
        );
        changed
    }

    /// `roff_term_pre_br()` clears `TERMP_NOBREAK` (with `TERMP_BRIND`) for the
    /// rest of this field (roff_term.c:71-78); the enclosing request node
    /// returns before any flag restore (mdoc_term.c:394-396).
    pub(super) fn note_field_control_cleared_no_break(&mut self, brind: bool, capacity: u16) {
        if !brind {
            return;
        }
        let definition = self.definition_state_mut();
        definition.no_break_cleared = true;
        definition.margin_override = Some(usize::MAX / 2);
        definition.cleared_field_capacity_columns = capacity;
    }

    /// Finish `pre_br`'s BRIND geometry after its conditional `term_newln`.
    /// A positive .sp executes backend endlines first; they reset viscol,
    /// then `pre_br` moves offset to rmargin without printing a cell
    /// (roff_term.c:69-78,195-214). That origin stays scoped to this node.
    pub(super) fn move_definition_field_origin_to_body(&mut self, body: u16) {
        let origin = self
            .definition_state_mut()
            .native_margin_units
            .unwrap_or_else(|| i64::from(body).saturating_mul(24));
        self.set_definition_source_origin(origin);
    }

    /// Keep the source coordinate signed until returning to the native
    /// nonnegative offset ledger. Its negative reading-relative remainder
    /// is the existing presentation shift, with the same page-zero floor.
    pub(super) fn set_definition_source_origin(&mut self, origin: i64) {
        let origin = origin.max(-i64::from(self.execution.row_presentation.parent));
        let stored = usize::try_from(origin.max(0)).unwrap_or(usize::MAX);
        self.execution.row_presentation.offset_shift =
            i32::try_from(origin.min(0)).unwrap_or(i32::MIN);
        let definition = self.definition_state_mut();
        definition.field_offset_units = stored;
        definition.hang_row.field_offset = stored.saturating_add(11) / 24;
    }

    /// Whether the next word already has a request-armed concatenation
    /// (`TERMP_NOSPACE`, `roff_term.c:78`) pending.
    pub(in crate::mandoc) fn concat_word_armed(&self) -> bool {
        self.execution.concat_next_word
    }

    /// A word's `\p` marker met a surviving breakable blank with no graph
    /// recorded in the flush unit (term.c:143-146): the unprinted remainder
    /// of the unit dies with the row reset (term.c:233-237). Every word
    /// appended until the next real row retirement projects nothing.
    pub(in crate::mandoc) fn note_definitive_word_rejection(&mut self) {
        self.execution.wipe_remainder = true;
    }

    /// Whether a pending marker can close a row represented by readable
    /// content rather than projecting a second row for an unprinted cell.
    pub(in crate::mandoc::inline::flow) fn word_break_has_represented_row(&self) -> bool {
        // post_TP(HEAD)/post_IP(HEAD) already printed a fitting tag via
        // term_flushln() but left the device row open. In BODY the printed
        // row lives in the detached HEAD, not in the current inline Vec.
        // A live NBRZW is native graph and can close that represented row;
        // a bare marker or ASCII_BREAK is not graph (term.c:287-366).
        let plain = &self.execution.plain_input.buffer;
        let detached_head_printed = self.external_head_row_pending
            && self
                .execution
                .detached_device_row
                .is_some_and(|row| row.page_origin_printed || row.viscol > 0)
            && plain.cells()[plain.resume_offset().min(plain.cells().len())..]
                .iter()
                .any(|cell| matches!(cell, super::super::field_buffer::FieldCell::ZeroWidthGraph));
        detached_head_printed
            || self
                .nodes
                .iter()
                .rev()
                .take_while(|node| !matches!(node, Inline::LineBreak { .. }))
                .any(|node| {
                    let mut readable = false;
                    mant_ir::visit_inline_plain_text(std::slice::from_ref(node), |text| {
                        readable |= text.chars().any(|ch| !ch.is_whitespace());
                    });
                    readable
                })
            || self.execution.zero_advance.has_pending_glyph()
    }

    /// Arm the next word from the captured open row and zero minbl.
    /// BODY prefers its description origin, while the receipt proves that
    /// reaching that origin adds no cell (term.c:113-116,233-253).
    pub(in crate::mandoc) fn note_flushed_at_body_column(&mut self) {
        self.execution.concat_next_word = true;
        self.execution.concat_flush_source = true;
    }

    /// The It HEAD post executed (mdoc_term.c:961-962): the field's
    /// NOBREAK/BRTRSP/BRIND/HANG flags and trailspace are gone, but the
    /// run-in kinds keep the shared input buffer (939-945 runs no
    /// `term_newln` at HEAD post). Later flush decisions over the surviving
    /// cells must use the cleared flag set.
    pub(in crate::mandoc) fn note_definition_head_flags_cleared(&mut self) {
        if let Some(state) = &mut self.execution.definition {
            state.head_flags_cleared = true;
        }
        if let Some(author) = &mut self.execution.author_execution
            && let AuthorBreakEffect::Field {
                gap_cells, flags, ..
            } = &mut author.break_effect
        {
            // It HEAD post clears these native registers even when the
            // run-in buffer stays live (mdoc_term.c:939-963). Its cached
            // field configuration must carry that post across later IR
            // owner drains, which may retire DefinitionFieldState itself.
            *gap_cells = 0;
            *flags = super::super::native_field::FieldFlags::inset();
        }
    }

    /// A pending `\p` breaks through a graphless pass in whichever native
    /// buffer owns the current word (term.c:143-146): the definition field
    /// when an author session holds it, otherwise the plain flush unit.
    /// No-fill words keep the text executor's own decision path.
    pub(in crate::mandoc) fn pending_flush_break_has_no_graph(&self) -> bool {
        if self.in_definition_field() {
            return self
                .execution
                .definition
                .as_ref()
                .is_some_and(|state| state.field_buffer.pending_pass_is_graphless());
        }
        !self.execution.no_fill_word_active
            && !self.execution.plain_input.buffer.is_empty()
            && self
                .execution
                .plain_input
                .buffer
                .pending_pass_is_graphless()
    }
}

#[cfg(test)]
mod recording_tests;
