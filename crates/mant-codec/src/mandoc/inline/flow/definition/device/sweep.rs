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

//! Ordered native field passes and their real loop-endline receipts.

use super::super::super::InlineBuilder;
use super::super::super::field_buffer::{FillBoundary, FlushReceipt};
use super::super::super::native_field::{FieldFlag, FieldFlags};
use super::super::state::{DefinitionFieldState, NoBreakField};
use super::{
    LoopRowEnd, NativeFieldEmission, NativeFieldPrint, NativeFieldSweep, NativeLoopRow,
    NativePassSweep,
};

struct PresentedPass {
    print: NativeFieldPrint,
    placement: super::super::super::presentation::FieldPlacement,
    width: usize,
    margin: i64,
    unprojected_brind_columns: i32,
}

impl InlineBuilder {
    /// Run the `term_flushln()` pass loop (term.c:143-230) over one
    /// receipt: print each accepted pass at its computed origin, execute
    /// the loop `endline()` while a genuine remaining field exists, and
    /// keep BRIND's restart origin for the following pass.
    pub(super) fn sweep_native_field_passes(
        &self,
        state: &DefinitionFieldState,
        receipt: &FlushReceipt,
        flags: FieldFlags,
        no_break: bool,
        rmargin: i64,
        resumed: Option<NoBreakField>,
    ) -> NativePassSweep {
        let accepted = receipt.accepted_passes().unwrap_or_default();
        let loop_ends = accepted.with_remaining_field().len();
        let row = &state.hang_row;
        let mut sweep = self.begin_native_sweep(state);
        let mut row_origin_units = self.native_first_field_origin();
        let mut placement = sweep.presentation.field_placement_signed(
            row_origin_units,
            sweep.viscol,
            row.minbl,
            sweep.printed_row.is_some(),
        );
        let mut vfield = placement.capacity(rmargin);
        let mut unprojected_brind_columns = 0;
        let mut width = 0;
        let mut width_units = 0;
        let mut tab_offset = state.field_buffer.tab_offset();
        for (index, pass) in accepted.all().iter().enumerate() {
            vfield = placement.capacity(rmargin);
            let tab_target = if no_break {
                // The responsive reading projection has no screen margin.
                usize::MAX / 2
            } else {
                vfield
            };
            width = pass.width;
            width_units = pass.units;
            self.print_presented_native_pass(
                &mut sweep,
                &PresentedPass {
                    print: NativeFieldPrint {
                        start: pass.start,
                        end: pass.end,
                        first: index == 0,
                        padding_units: placement.projection_padding,
                        origin_units: row_origin_units,
                        tab_offset,
                    },
                    placement,
                    width: width_units,
                    margin: if no_break { i64::MAX / 2 } else { rmargin },
                    unprojected_brind_columns,
                },
                resumed,
            );
            tab_offset = tab_offset
                // term.c:165-168 clamps to the actual vtarget, even if
                // BRNEVER allowed an unbounded term_fill() pass.
                .saturating_add(i64::try_from(width_units.min(tab_target)).unwrap_or(i64::MAX))
                .saturating_add(24);
            if index < loop_ends {
                row_origin_units = end_native_loop_pass(&mut sweep, pass, state, flags, rmargin);
                // term.c:217-228: even a pass whose only graph was NBRZW
                // runs endline and restarts at the BRIND right margin.
                // Printed passes have existing reading seams, but the
                // deferred empty pass supplies no origin through its ink.
                unprojected_brind_columns = if flags.contains(FieldFlag::Brind)
                    && pass.boundary == FillBoundary::WordEndBreak
                    && !state.field_buffer.has_projected_pass(pass.end)
                    && sweep.loop_rows.last().is_some_and(|row| !row.printed)
                {
                    let nominal = i64::try_from(state.field_offset_units).unwrap_or(i64::MAX);
                    i32::try_from(
                        rmargin
                            .saturating_sub(nominal)
                            .saturating_add(11)
                            .div_euclid(24),
                    )
                    .unwrap_or(i32::MAX)
                } else {
                    0
                };
                placement =
                    sweep
                        .presentation
                        .field_placement_signed(row_origin_units, 0, 0, false);
            }
        }
        if accepted.rejected() {
            width = 0;
            width_units = 0;
            vfield = placement.capacity(rmargin);
        }
        NativePassSweep {
            sweep,
            width,
            width_units,
            tab_offset,
            vfield,
        }
    }

    fn begin_native_sweep(&self, state: &DefinitionFieldState) -> NativeFieldSweep {
        let row = &state.hang_row;
        NativeFieldSweep {
            presentation: self.execution.row_presentation,
            partial_alignment: false,
            cleared_alignment: None,
            row_presentations: Vec::new(),
            viscol: row.viscol,
            printed_row: row.native_row_occupied().then_some(row.viscol),
            emission: NativeFieldEmission::Unprinted,
            inherited_row_advance: 0,
            structural_marker_body_gap: None,
            clipped_head_gap: None,
            separator_retention: None,
            row_origins: Vec::new(),
            field_padding: Vec::new(),
            tab_spaces: Vec::new(),
            pass_paint_origins: Vec::new(),
            unprojected_origin_units: row.unprojected_origin_units,
            loop_row_end: LoopRowEnd::Open,
            loop_rows: Vec::new(),
        }
    }

    fn print_presented_native_pass(
        &self,
        sweep: &mut NativeFieldSweep,
        pass: &PresentedPass,
        resumed: Option<NoBreakField>,
    ) {
        let state = self.execution.definition.as_ref().expect("field session");
        let fresh = sweep.printed_row.is_none();
        let old_presentation = sweep.presentation;
        let placement = pass.placement.aligned(
            self.execution.text_alignment,
            pass.width,
            pass.margin,
            sweep.presentation.parent,
            !fresh,
        );
        if fresh {
            if self.execution.macro_set == libmandoc_rs::MacroSet::Mdoc
                && self.execution.text_alignment == mant_ir::TextAlignment::Left
                && state.column_origin_units.is_none()
            {
                sweep.pass_paint_origins.push((
                    pass.print.start,
                    placement.fresh_device_origin_columns(sweep.presentation.parent),
                ));
            }
            let mut hint = sweep
                .presentation
                .hint_at_signed(self.execution.text_alignment, pass.print.origin_units);
            hint.indent_columns = hint
                .indent_columns
                .saturating_add(pass.unprojected_brind_columns);
            hint.first_line_indent_columns =
                hint.first_line_indent_columns
                    .saturating_add(self.fresh_row_leading_advance(
                        pass.print.start,
                        pass.print.end,
                        placement.projection_padding,
                    ));
            if let Some(receipt) = super::super::super::presentation::pass_receipt(
                &state.field_buffer,
                &state.field_word_anchors,
                pass.print.start,
                pass.print.end,
                hint,
            ) {
                sweep.row_presentations.push(receipt);
            }
        }
        sweep.presentation.record_field_placement(placement);
        let print = NativeFieldPrint {
            padding_units: placement.projection_padding,
            ..pass.print
        };
        if !self.print_native_field_pass(sweep, &print, resumed) {
            // Graphless NBRZW/rejected cells do not call device advance().
            sweep.presentation = old_presentation;
        } else if fresh {
            if let Some(receipt) = sweep.row_presentations.last() {
                sweep.presentation.remember_alignment(receipt);
            }
        } else if self.execution.text_alignment != mant_ir::TextAlignment::Left {
            // Whole-row alignment cannot reposition this accepted suffix.
            sweep.partial_alignment = true;
            sweep.cleared_alignment = sweep.presentation.retire_partial_alignment();
        }
    }
}

/// term.c:217-228: the loop endline is real even while HANG keeps
/// the final tail open. BRIND chooses only the following print origin.
fn end_native_loop_pass(
    sweep: &mut NativeFieldSweep,
    pass: &super::super::super::field_buffer::FillPass,
    state: &DefinitionFieldState,
    flags: FieldFlags,
    rmargin: i64,
) -> i64 {
    sweep.loop_rows.push(NativeLoopRow {
        end_cell: pass.end,
        printed: sweep.printed_row.is_some(),
        boundary: pass.boundary,
    });
    sweep.loop_row_end = if pass.boundary == FillBoundary::WordEndBreak {
        LoopRowEnd::Authored
    } else {
        LoopRowEnd::Responsive
    };
    sweep.viscol = 0;
    sweep.printed_row = None;
    sweep.unprojected_origin_units = 0;
    sweep.presentation.endline_at(state.field_offset_units);
    if flags.contains(FieldFlag::Brind) {
        rmargin.saturating_sub(i64::from(sweep.presentation.offset_shift))
    } else {
        i64::try_from(state.field_offset_units).unwrap_or(i64::MAX)
    }
}
