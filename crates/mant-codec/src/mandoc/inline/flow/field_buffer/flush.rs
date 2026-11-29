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

//! Final native receipts, accepted pass commits and projection positions.

use std::collections::{BTreeMap, BTreeSet};

use super::{
    EN, FieldBuffer, FieldCell, FillPass, FillTargets, FlushReceipt, WriteCursor, advance_tab,
    cell_units, columns, signed,
};

mod overstrikes;

fn resolve_pending_tabs(
    tabs: &mut Option<&mut Vec<(usize, usize)>>,
    pending: &mut usize,
    units: usize,
    non_tab_units: usize,
) {
    let Some(tabs) = tabs else { return };
    let mut remaining =
        columns(units.min(256 * EN)).saturating_sub(columns(non_tab_units.min(256 * EN)));
    let count = tabs.len();
    for (index, (_, cells)) in tabs[*pending..].iter_mut().enumerate() {
        let advance = if *pending + index + 1 == count {
            remaining
        } else {
            columns(*cells).min(remaining)
        };
        *cells = advance;
        remaining -= advance;
    }
    *pending = count;
}

#[cfg(test)]
std::thread_local! {
    static PRINT_CELLS_VISITED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl FieldBuffer {
    pub(in crate::mandoc::inline::flow) fn proved_open_ink(
        &self,
        pass: &FillPass,
    ) -> Option<String> {
        let origin = self.plain_paint_origin(pass);
        if !self.has_pass_retreats() && origin.is_none() {
            return None;
        }
        self.prove_device_overprint(pass.start, pass.end, origin)?
            .overhang
    }
    pub(in crate::mandoc::inline::flow) fn has_deferred_blanks(&self) -> bool {
        !self.deferred_blanks.is_empty()
    }

    pub(in crate::mandoc::inline::flow) fn has_deferred_drawing_advances(&self) -> bool {
        self.deferred_blanks
            .iter()
            .any(|run| self.cells.get(run.start) == Some(&FieldCell::FixedDrawingAdvance(1)))
    }

    pub(in crate::mandoc::inline::flow) fn closed_underline_graphs(
        &self,
        passes: &[FillPass],
        closes: impl Fn(usize, &FillPass) -> bool,
    ) -> Vec<usize> {
        use super::{FieldProjectionOwner, FillBoundary};
        if self.underline_strokes.is_empty()
            || self.projection_owner == FieldProjectionOwner::Detached
        {
            return Vec::new();
        }
        // term_flushln() closes a printed loop pass before starting the
        // next one (term.c:217), and can also close a final field (250–253).
        // An open field can still be covered by BODY, even if its last
        // raw cells include the same underline, backspace and marker.
        passes
            .iter()
            .enumerate()
            .filter(|(index, pass)| {
                pass.boundary == FillBoundary::WordEndBreak && closes(*index, pass)
            })
            .filter_map(|(_, pass)| {
                let stroke = pass.end.checked_sub(3)?;
                let graph = stroke.checked_sub(2)?;
                if graph < pass.start
                    || self.underline_strokes.binary_search(&stroke).is_err()
                    || self.projection_length(graph, graph + 1) != 1
                    || !matches!(
                        self.cells.get(graph..pass.end),
                        Some([
                            FieldCell::Graph { width: 1, .. },
                            FieldCell::BreakMarker,
                            FieldCell::Graph {
                                text: '_',
                                width: 1
                            },
                            FieldCell::Backline,
                            FieldCell::BreakMarker,
                        ])
                    )
                {
                    return None;
                }
                Some(graph)
            })
            .collect()
    }

    pub(in crate::mandoc::inline::flow) fn printed_deferred_blanks(
        &self,
        passes: &[FillPass],
    ) -> Vec<(super::cells::DeferredSourceBlank, usize)> {
        self.printed_deferred_blanks_at_handoff(passes, |_| false)
    }

    pub(in crate::mandoc::inline::flow) fn first_deferred_run_in_blank(
        &self,
        start: usize,
        end: usize,
    ) -> Option<usize> {
        let first = self.deferred_blanks.partition_point(|run| run.end <= start);
        self.deferred_blanks[first..]
            .iter()
            .take_while(|run| run.start.max(start) < end)
            .find(|run| run.source.generated_run_in && !run.run_in_overlap)
            .map(|run| run.start.max(start))
    }

    pub(in crate::mandoc::inline::flow) fn printed_deferred_blanks_at_handoff(
        &self,
        passes: &[FillPass],
        belongs_to_head: impl Fn(usize) -> bool,
    ) -> Vec<(super::cells::DeferredSourceBlank, usize)> {
        let mut next = self.deferred_blanks.iter().peekable();
        let covered = self.covered_pass_retreats(passes);
        let mut output = Vec::new();
        for pass in passes {
            // A pass's ordinary boundary SP is swept before the next
            // interval (term.c:205-207). Inside it, term_field() advances
            // an authored SP only in front of a real graph (389-427).
            let printed_end = self.printed_content_end(pass.start, pass.end);
            while let Some(run) = next.peek().filter(|run| run.start < pass.end) {
                let start = run.start.max(pass.start);
                let end = run.end.min(printed_end);
                // A generated BODY separator lying before surviving HEAD
                // ink cannot contribute a lexical gap at the ownership
                // seam. Test accepted positions after any BODY overwrite.
                let displaced = run.run_in_overlap && (end..printed_end).take(super::placement::MAX_REPLAY_PREFIX_CELLS).any(|cell| {
                    matches!(self.cells[cell], FieldCell::Graph { text, .. } if !text.is_whitespace())
                        && self.projection_length(cell, cell + 1) > 0
                        && covered.binary_search(&cell).is_err()
                        && belongs_to_head(cell)
                });
                // The device may print a generated styled graph after its
                // last word (term.c:389-436). Its output marker still names
                // the run-in seam, not an authored lexical space at row end.
                let trailing = run.settled_trailing_run_in
                    && start == run.start
                    && run.end == printed_end
                    && matches!(
                        self.cells[start],
                        FieldCell::Graph {
                            text: '\u{a0}',
                            width: 1
                        }
                    );
                if start < end && !displaced && !trailing {
                    // Some authored spaces have no provisional scalar but
                    // can still be covered by an accepted backline.
                    let overwritten = covered.partition_point(|&cell| cell < end)
                        - covered.partition_point(|&cell| cell < start);
                    let count = end - start - overwritten;
                    if count > 0 {
                        output.push((run.source, count));
                    }
                }
                if run.end > pass.end {
                    break;
                }
                next.next();
            }
            if next.peek().is_none() {
                break;
            }
        }
        output
    }

    /// Mirror `term_flushln()` (`term.c:123-207`): scan `term_fill()` passes
    /// (`term.c:143-146`), advance `taboff` (`term.c:164-168`), stop on an
    /// ignorable remainder (`term.c:177-198`, respecting `TERMP_BRTRSP`), and
    /// otherwise consume break-point blanks (`term.c:205-207`) per pass.
    pub(in crate::mandoc::inline::flow) fn flush_receipt(
        &self,
        targets: FillTargets,
        brtrsp: bool,
    ) -> FlushReceipt {
        if matches!(self.word_scan, super::WordScanPolicy::UnmodeledRewind)
            && self.cursor_only_paint == super::CursorOnlyPaint::Unproved
        {
            if self.proved_rejection.is_some() {
                return FlushReceipt::Rejected {
                    passes: self.committed_passes.clone(),
                    native_cells: self.cells.clone(),
                    rejected_from: self.resume,
                    definitive: true,
                };
            }
            return FlushReceipt::UnmodeledRewind;
        }
        let mut scan = self.native_flush_scan();
        // A width prediction has not executed term_fill(). Start the real
        // remaining pass from its native col, preserving only committed
        // marker passes and their in-place byte normalization.
        let mut passes = self.committed_passes.clone();
        loop {
            let first = passes.is_empty();
            let Some(pass) = scan.scan_fill_pass(targets.scan(first), true) else {
                return FlushReceipt::Rejected {
                    passes,
                    native_cells: std::mem::take(&mut scan.cells),
                    rejected_from: scan.resume_offset(),
                    definitive: scan.scan.as_ref().is_some_and(|scanner| {
                        // A live write cursor before `scanned_end` (including a
                        // pending BACKBEFORE retreat) can still overwrite the
                        // rejecting break/blank in a later term_word() before
                        // term_flushln() runs (`term.c:143-146, 281-366, 659-718`).
                        scanner.stopped.is_some()
                            && self.cells.len().saturating_sub(
                                self.write_cursor
                                    .retreat()
                                    .saturating_add(usize::from(self.backbefore_armed)),
                            ) >= scanner.scanned_end
                    }),
                };
            };
            passes.push(pass);
            // term.c:165-168 advances the reference after each printed pass.
            scan.advance_tab_offset(pass.units, targets.actual(first));
            scan.advance_past(pass.end);
            // term_flushln() tests the remaining buffer before consuming
            // ordinary blanks at a genuine continuation boundary.
            if scan.resume_offset() >= scan.cells.len() || scan.only_ignorable_remainder(brtrsp) {
                return FlushReceipt::Accepted {
                    passes,
                    native_cells: std::mem::take(&mut scan.cells),
                };
            }
            scan.consume_break_blanks();
        }
    }

    pub(in crate::mandoc::inline::flow) fn conservative_deferred_blanks(
        &self,
    ) -> Vec<(super::cells::DeferredSourceBlank, usize)> {
        self.deferred_blanks
            .iter()
            .map(|run| (run.source, run.end - run.start))
            .collect()
    }

    /// A final sweep needs native cells and tail/tab registers, not the
    /// projection prefix, word receipts or already-emitted owner ledger.
    /// Keep the same scanner; only avoid copying unrelated output state.
    pub(super) fn native_flush_scan(&self) -> Self {
        Self {
            cells: self.cells.clone(),
            first_uncompact_slot: self.first_uncompact_slot,
            device_tail: None,
            raw_slot_fence: 0,
            raw_edit_fence: 0,
            deferred_tail_tape: super::super::native_slots::DeferredTail::Absent,
            write_cursor: WriteCursor::End,
            raw_tail_fonts: Vec::new(),
            raw_copy_aliases: Vec::new(),
            projection_owner: super::FieldProjectionOwner::Active,
            plain_paint_origins: Vec::new(),
            tabs: self.tabs.clone(),
            tab_offset: self.tab_offset,
            pass_tab_offset: self.pass_tab_offset,
            resume: self.resume,
            normalized_until: self.normalized_until,
            last_graph_position: self.last_graph_position,
            previous_graph_position: self.previous_graph_position,
            nonbreaking_positions: self.nonbreaking_positions.clone(),
            blank_positions: self.blank_positions.clone(),
            projection_prefix: Vec::new(),
            deferred_blanks: Vec::new(),
            underline_strokes: Vec::new(),
            pass_retreats: Vec::new(),
            staged_backline_projection: false,
            backline_projection_target: None,
            backbefore_graph: None,
            backbefore_armed: false,
            backafter_armed: false,
            committed_passes: Vec::new(),
            word_scan: super::WordScanPolicy::Incremental,
            break_markers: Vec::new(),
            projected_pass_ends: BTreeMap::new(),
            deferred_projected_gaps: BTreeSet::new(),
            scan: None,
            proved_rejection: None,
            cursor_only_paint: super::CursorOnlyPaint::Unproved,
            word_first_content: None,
            completed_empty_pass_end: None,
            #[cfg(test)]
            scan_work: 0,
            #[cfg(test)]
            projection_work: 0,
        }
    }

    /// `term_field()`374-444 prints buffered padding only when a real
    /// encoded glyph follows it. Internal NBRZW and recovery spellings do
    /// not advance the device; Unicode whitespace glyphs do.
    pub(in crate::mandoc::inline::flow) fn printed_columns(
        &self,
        start: usize,
        end: usize,
        tab_offset: i64,
        initial_padding: usize,
    ) -> Option<usize> {
        self.printed_columns_with_tabs(start, end, tab_offset, initial_padding, None)
    }

    /// Read TAB advances from the accepted `term_field()` intervals.
    pub(in crate::mandoc::inline::flow) fn printed_pass_tabs(
        &self,
        passes: &[FillPass],
        targets: FillTargets,
        mut initial_padding: impl FnMut() -> usize,
    ) -> Vec<(usize, usize)> {
        let mut tabs = Vec::new();
        if passes.is_empty() || !self.cells.contains(&FieldCell::Tab) {
            return tabs;
        }
        let mut tab_offset = self.tab_offset;
        for (index, pass) in passes.iter().enumerate() {
            let previous = tabs.len();
            let _ = self.printed_columns_with_tabs(
                pass.start,
                pass.end,
                tab_offset,
                initial_padding(),
                Some(&mut tabs),
            );
            if tabs.len() > previous {
                // A zero-column TAB before a graph was consumed. A TAB
                // after the final graph never reached ascii_advance().
                let end = self.printed_content_end(pass.start, pass.end);
                tabs.truncate(previous + tabs[previous..].partition_point(|&(cell, _)| cell < end));
            }
            tab_offset = next_tab_offset(tab_offset, pass.units, targets.actual(index == 0));
        }
        tabs
    }

    /// `term_field()` only commits deferred blanks and tabs at a real
    /// graph or backspace. NBRZW can make `term_fill()` accept the tail
    /// without printing that padding (term.c:389-427).
    pub(in crate::mandoc::inline::flow) fn printed_content_end(
        &self,
        start: usize,
        end: usize,
    ) -> usize {
        let end = end.min(self.cells.len());
        let start = start.min(end);
        self.cells[start..end]
            .iter()
            .rposition(|cell| {
                matches!(
                    cell,
                    FieldCell::Graph { .. } | FieldCell::Hyphen | FieldCell::Backline
                )
            })
            .map_or(start, |index| start + index + 1)
    }

    pub(in crate::mandoc::inline::flow) fn has_unprinted_padding(
        &self,
        start: usize,
        end: usize,
    ) -> bool {
        let printed_end = self.printed_content_end(start, end);
        self.cells[printed_end..end.min(self.cells.len())]
            .iter()
            .any(|cell| {
                matches!(
                    cell,
                    FieldCell::BreakableBlank | FieldCell::NonBreakingBlank | FieldCell::Tab
                )
            })
    }

    pub(in crate::mandoc::inline::flow) fn has_unprinted_projection(
        &self,
        passes: &[FillPass],
    ) -> bool {
        passes
            .iter()
            .any(|pass| self.has_unprinted_padding(pass.start, pass.end))
            || passes
                .windows(2)
                .any(|pair| self.projects_skipped_gap(pair[0].end, pair[1].start))
    }

    pub(in crate::mandoc::inline::flow) fn has_unprinted_tail(&self, passes: &[FillPass]) -> bool {
        passes
            .last()
            .is_some_and(|pass| self.projection_length(pass.end, self.cells.len()) > 0)
    }

    pub(in crate::mandoc::inline::flow) fn has_pass_retreats(&self) -> bool {
        !self.pass_retreats.is_empty()
    }

    /// Does this native cell stand for visible source ink, rather than
    /// spacing or a formatter-only overstrike prefix? A literal underscore
    /// is a graph, unlike an underline prefix stored as decoration.
    pub(in crate::mandoc::inline::flow) fn has_projected_ink_at(&self, cell: usize) -> bool {
        let graph = match self.cells.get(cell) {
            Some(FieldCell::Graph { text, .. }) => !text.is_whitespace(),
            Some(FieldCell::Hyphen) => true,
            _ => false,
        };
        graph
            && self.underline_strokes.binary_search(&cell).is_err()
            && self.projection_length(cell, cell + 1) != 0
    }

    /// A bold or underline copy may do the writing before its source
    /// word's visible content anchor. Resolve that copy to the real owner.
    pub(in crate::mandoc::inline::flow) fn native_ink_owner_cell(&self, cell: usize) -> usize {
        self.raw_copy_aliases
            .binary_search_by_key(&cell, |&(copy, _)| copy)
            .ok()
            .map_or(cell, |index| self.raw_copy_aliases[index].1)
    }

    pub(in crate::mandoc::inline::flow) fn covered_pass_retreats(
        &self,
        passes: &[FillPass],
    ) -> Vec<usize> {
        let mut covered = Vec::new();
        self.visit_accepted_covers(passes, |target, _| {
            if covered.last() != Some(&target) {
                covered.push(target);
            }
        });
        covered.sort_unstable();
        covered.dedup();
        covered
    }

    pub(in crate::mandoc::inline::flow) fn visit_accepted_covers(
        &self,
        passes: &[FillPass],
        accept: impl FnMut(usize, Option<usize>),
    ) {
        self.visit_accepted_overprints(passes, accept, |_| {});
    }

    pub(in crate::mandoc::inline::flow) fn visit_accepted_overprints(
        &self,
        passes: &[FillPass],
        mut accept: impl FnMut(usize, Option<usize>),
        mut order: impl FnMut(Vec<usize>),
    ) {
        let can_paint_without_origin = self.has_pass_retreats()
            || self.has_edited_font_copies()
            || self.projection_owner == super::FieldProjectionOwner::Detached;
        if !can_paint_without_origin && self.plain_paint_origins.is_empty() {
            return;
        }
        let mut retreats = self.pass_retreats.iter().peekable();
        for pass in passes {
            let origin = self.plain_paint_origin(pass);
            if !can_paint_without_origin && origin.is_none() {
                continue;
            }
            if let Some(overprint) = self.prove_device_overprint(pass.start, pass.end, origin) {
                for (target, by) in overprint.covered {
                    accept(target, by);
                }
                for ordered in overprint.order_groups {
                    order(ordered);
                }
                while retreats.peek().is_some_and(|&&(_, mark)| mark < pass.end) {
                    retreats.next();
                }
                continue;
            }
            let Some(&&(_, mark)) = retreats.peek() else {
                continue;
            };
            if mark < pass.end {
                let start = pass.start;
                let printed_end = self.printed_content_end(start, pass.end);
                let last_advance = self.cells[start.min(printed_end)..printed_end]
                    .iter()
                    .rposition(|cell| {
                        matches!(
                            cell,
                            FieldCell::Graph { width: 1.., .. }
                                | FieldCell::Hyphen
                                | FieldCell::BreakableBlank
                                | FieldCell::NonBreakingBlank
                                | FieldCell::DrawnSpaces(_)
                                | FieldCell::FixedDrawingAdvance(_)
                                | FieldCell::Tab
                        )
                    })
                    .map(|index| start + index);
                while let Some(&&(target, mark)) = retreats.peek().filter(|pair| pair.1 < pass.end)
                {
                    // The original mark has no width. A leading HORIZ can
                    // overwrite its cell with an advancing graph while the
                    // preceding backline still owns the retreat.
                    if target >= start && last_advance.is_some_and(|advance| advance >= mark) {
                        accept(target, Some(mark));
                    }
                    retreats.next();
                }
            }
        }
    }

    /// Count the projected cells in a padding range that can still print.
    /// A committed `term_field()` pass drops its deferred tail, and
    /// `term_flushln()` skips ordinary blanks before the next pass (205-207).
    pub(in crate::mandoc::inline::flow) fn projectable_padding(
        &self,
        start: usize,
        end: usize,
    ) -> usize {
        if start >= self.resume || start >= end {
            return self.projection_length(start, end);
        }
        let index = self
            .committed_passes
            .partition_point(|pass| pass.end <= start);
        let mut count = 0;
        for pass in &self.committed_passes[index..] {
            let first = start.max(pass.start);
            let last = end.min(pass.end);
            if first < last {
                count += self
                    .projection_length(first, self.printed_content_end(first, pass.end).min(last));
            }
            if pass.end >= end {
                break;
            }
        }
        count + self.projection_length(start.max(self.resume), end)
    }

    /// Queued automatic blanks may belong to a pass committed while
    /// recording a later operand. Test their real printed range, caching
    /// the last pass so a long queue cannot rescan its trailing padding.
    pub(in crate::mandoc::inline::flow) fn word_space_is_printed_or_live(
        &self,
        cell: usize,
        last_pass: &mut Option<(std::ops::Range<usize>, std::ops::Range<usize>)>,
    ) -> bool {
        if cell >= self.resume {
            return true;
        }
        if let Some((input, printed)) = last_pass.as_ref()
            && input.contains(&cell)
        {
            return printed.contains(&cell);
        }
        let index = self
            .committed_passes
            .partition_point(|pass| pass.end <= cell);
        let Some(pass) = self.committed_passes.get(index) else {
            return false;
        };
        let start = index
            .checked_sub(1)
            .map_or(0, |previous| self.committed_passes[previous].end);
        let printed = pass.start..self.printed_content_end(pass.start, pass.end);
        let accepted = printed.contains(&cell);
        *last_pass = Some((start..pass.end, printed));
        accepted
    }

    pub(in crate::mandoc::inline::flow) fn after_break_blanks(&self, mut cell: usize) -> usize {
        while matches!(
            self.cells.get(cell),
            Some(FieldCell::BreakableBlank | FieldCell::DrawnSpaces(_))
        ) {
            cell += 1;
        }
        cell
    }

    /// The same accepted `term_field` scan can record how literal TAB cells
    /// actually printed. Deferred tail TABs consume no device cells.
    pub(in crate::mandoc::inline::flow) fn printed_columns_with_tabs(
        &self,
        start: usize,
        end: usize,
        mut tab_offset: i64,
        initial_padding: usize,
        mut tabs: Option<&mut Vec<(usize, usize)>>,
    ) -> Option<usize> {
        let mut column = 0usize;
        let mut pending_units = initial_padding;
        let mut non_tab_units = initial_padding;
        let mut pending_tabs = tabs.as_ref().map_or(0, |tabs| tabs.len());
        let mut device_columns = 0usize;
        let mut printed = None;
        for index in start..end.min(self.cells.len()) {
            #[cfg(test)]
            PRINT_CELLS_VISITED.with(|work| work.set(work.get().saturating_add(1)));
            match self.cells[index] {
                FieldCell::BreakableBlank
                | FieldCell::DrawnSpaces(_)
                | FieldCell::FixedDrawingAdvance(_)
                | FieldCell::NonBreakingBlank => {
                    let units = cell_units(&self.cells[index]);
                    column += units;
                    pending_units += units;
                    non_tab_units += units;
                }
                FieldCell::Graph { .. } | FieldCell::Hyphen => {
                    let width = match self.cells[index] {
                        FieldCell::Graph { width, .. } => width,
                        _ => 1,
                    };
                    // term_field() advances deferred blanks before EACH
                    // graph. ascii_advance() rounds that individual advance
                    // with half-EN tolerance, capped at 256 EN; rounding the
                    // complete field instead changes later vfield decisions
                    // after fractional tabs (term_ascii.c:279-299).
                    resolve_pending_tabs(
                        &mut tabs,
                        &mut pending_tabs,
                        pending_units,
                        non_tab_units,
                    );
                    device_columns += columns(pending_units.min(256 * EN)) + width;
                    pending_units = 0;
                    non_tab_units = 0;
                    column += width.saturating_mul(EN);
                    printed = Some(device_columns);
                }
                FieldCell::Backline => {
                    let width = index
                        .checked_sub(1)
                        .and_then(|previous| self.cells.get(previous))
                        .map_or(0, cell_units);
                    resolve_pending_tabs(
                        &mut tabs,
                        &mut pending_tabs,
                        pending_units,
                        non_tab_units,
                    );
                    device_columns = (device_columns + columns(pending_units.min(256 * EN)))
                        .saturating_sub(columns(width));
                    pending_units = 0;
                    non_tab_units = 0;
                    column = column.saturating_sub(width);
                    printed = Some(device_columns);
                }
                FieldCell::Tab => {
                    // term_field() treats a tab like deferred whitespace:
                    // the advance only flushes when a later graph prints.
                    let next = advance_tab(&self.tabs, column, tab_offset);
                    if let Some(tabs) = &mut tabs {
                        tabs.push((index, next.saturating_sub(column)));
                    }
                    pending_units += next.saturating_sub(column);
                    column = next;
                }
                FieldCell::TabReference => {
                    tab_offset = -signed(column).saturating_add(signed(EN));
                }
                FieldCell::BreakMarker | FieldCell::ZeroWidthGraph | FieldCell::Breakpoint => {}
            }
        }
        if let Some(tabs) = tabs {
            for (_, cells) in &mut tabs[pending_tabs..] {
                *cells = 0;
            }
        }
        printed
    }

    /// A pass starting with fixed device motion queues its advance until
    /// the first printed graph, independently of the field's offset/minbl.
    /// An already represented prefix keeps its original output ownership.
    pub(in crate::mandoc::inline::flow) fn unprojected_leading_advance(
        &self,
        start: usize,
        graph: usize,
    ) -> usize {
        if start == graph || self.projection_length(start, graph) != 0 {
            return 0;
        }
        let deferred = self.deferred_blanks.partition_point(|run| run.end <= start);
        if self
            .deferred_blanks
            .get(deferred)
            .is_some_and(|run| run.start < graph)
        {
            return 0;
        }
        let mut cells = 0usize;
        for cell in &self.cells[start..graph] {
            match cell {
                FieldCell::FixedDrawingAdvance(count) => cells = cells.saturating_add(*count),
                FieldCell::BreakMarker
                | FieldCell::ZeroWidthGraph
                | FieldCell::Breakpoint
                | FieldCell::TabReference => {}
                // A mixed prefix has independent spacing or overprint
                // ownership; this receipt proves only fixed motion.
                _ => return 0,
            }
        }
        cells
    }

    /// Translate only projection positions, never native execution facts.
    /// Invisible native cells have no corresponding scalar in semantic IR.
    pub(in crate::mandoc::inline::flow) fn projection_length(
        &self,
        start: usize,
        end: usize,
    ) -> usize {
        let low = start.min(self.cells.len());
        let high = end.min(self.cells.len());
        self.projection_prefix
            .get(high)
            .copied()
            .unwrap_or(0)
            .saturating_sub(self.projection_prefix.get(low).copied().unwrap_or(0))
    }

    pub(in crate::mandoc::inline::flow) fn last_projected_cell(
        &self,
        interval: std::ops::Range<usize>,
    ) -> Option<usize> {
        let start = interval.start;
        let end = *self.projection_prefix.get(interval.end)?;
        let earlier = self.projection_prefix.get(interval)?;
        let cell = earlier.partition_point(|&count| count < end);
        cell.checked_sub(1).map(|offset| offset + start)
    }

    /// A pass with a genuine following suffix is established for ordinary
    /// appends. A changed Tab configuration invalidates these pending scans;
    /// a real flush retires them. Neither operation re-feeds printed fields.
    pub(in crate::mandoc::inline::flow) fn commit_pass(
        &mut self,
        pass: FillPass,
        tab_target: usize,
    ) {
        if let Some(scan) = &self.scan {
            self.normalize_scanned_cells(scan.scanned_end);
        }
        self.advance_tab_offset(pass.units, tab_target);
        self.committed_passes.push(pass);
        self.scan = None;
        self.advance_past(pass.end);
        self.consume_break_blanks();
    }

    pub(super) fn normalize_scanned_cells(&mut self, through: usize) {
        let end = through.min(self.cells.len());
        for index in self.normalized_until.min(end)..end {
            Self::normalize_scanned_cell(
                &mut self.cells[index],
                index,
                &mut self.nonbreaking_positions,
                &mut self.blank_positions,
            );
        }
        self.normalized_until = self.normalized_until.max(end);
    }

    pub(super) fn normalize_scanned_cell(
        cell: &mut FieldCell,
        index: usize,
        nonbreaking: &mut BTreeSet<usize>,
        blanks: &mut BTreeSet<usize>,
    ) {
        // term.c:316/340 normalizes each sentinel before its own current
        // pass guard, including lookahead beyond the accepted prefix.
        match cell {
            FieldCell::Hyphen => {
                *cell = FieldCell::Graph {
                    text: '-',
                    width: 1,
                }
            }
            FieldCell::NonBreakingBlank => {
                *cell = FieldCell::BreakableBlank;
                nonbreaking.remove(&index);
                blanks.insert(index);
            }
            FieldCell::FixedDrawingAdvance(count) => {
                *cell = FieldCell::DrawnSpaces(*count);
                nonbreaking.remove(&index);
                blanks.insert(index);
            }
            _ => {}
        }
    }

    pub(in crate::mandoc::inline::flow) fn has_committed_pass(&self) -> bool {
        !self.committed_passes.is_empty()
    }

    /// A committed native row is represented only once its owner has
    /// emitted the boundary. A still-cached glyph may leave the split
    /// position outside the current projection fragment.
    pub(in crate::mandoc::inline::flow) fn acknowledge_projected_pass(&mut self, end: usize) {
        self.acknowledge_projected_pass_cut(end, end);
    }

    /// Record the exact `LineBreak` cut cell within a committed `term_flushln()`
    /// pass (`term.c:143-163`), preserving unprinted padding in `cut..end`
    /// (`term.c:389-428`).
    pub(in crate::mandoc::inline::flow) fn acknowledge_projected_pass_cut(
        &mut self,
        end: usize,
        cut: usize,
    ) {
        self.projected_pass_ends.insert(end, cut.min(end));
    }

    pub(in crate::mandoc::inline::flow) fn has_non_ignorable_after(
        &self,
        position: usize,
        brtrsp: bool,
    ) -> bool {
        self.last_graph_position
            .is_some_and(|index| index >= position)
            || self
                .nonbreaking_positions
                .last()
                .is_some_and(|&index| index >= position)
            || (brtrsp
                && self
                    .blank_positions
                    .last()
                    .is_some_and(|&index| index >= position))
    }

    /// term.c:205-207: input blanks at the resume point are consumed by
    /// the automatic line break itself.
    pub(in crate::mandoc::inline::flow) fn consume_break_blanks(&mut self) {
        while self.resume < self.cells.len()
            && matches!(
                self.cells[self.resume],
                FieldCell::BreakableBlank | FieldCell::DrawnSpaces(_)
            )
        {
            self.resume += 1;
        }
    }

    /// The nbr=0 wipe (term.c:233-237 reached through 145-146): the whole
    /// unprinted remainder dies with the row.
    #[cfg(test)]
    pub(in crate::mandoc::inline::flow) fn wipe_remainder(&mut self) {
        self.clear();
    }

    /// `term_field()` committed `nbr` cells and advanced `col`
    /// (term.c:443); drop them so later passes index the remainder.
    pub(in crate::mandoc::inline::flow) fn advance_past(&mut self, accepted_end: usize) {
        self.resume = self.resume.max(accepted_end.min(self.cells.len()));
        self.scan = None;
    }

    /// term.c:177-198: whether anything but ignorable cells (blanks,
    /// markers; trailing blanks under BRTRSP count) remains unprinted.
    pub(in crate::mandoc::inline::flow) fn only_ignorable_remainder(&self, brtrsp: bool) -> bool {
        !self.has_non_ignorable_after(self.resume, brtrsp)
    }

    /// term.c:177-196: the trailing ignorable-cell sweep `term_flushln()`
    /// runs after each printed pass. Starting from the last pass's
    /// `accepted_end` with its `vbr`, blanks add one EN and a tab jumps
    /// to the next configured stop while `TERMP_BRTRSP` is set; markers and
    /// zero-width cells never stop the sweep, everything else does. The
    /// result is the `vbr` the final row decision at term.c:250-253 sees.
    pub(in crate::mandoc::inline::flow) fn brtrsp_tail_sweep(
        &self,
        native_cells: &[FieldCell],
        from: usize,
        vbr: usize,
        brtrsp: bool,
    ) -> usize {
        let mut vbr = vbr;
        for cell in native_cells.iter().skip(from.min(native_cells.len())) {
            match cell {
                FieldCell::BreakableBlank | FieldCell::DrawnSpaces(_) => {
                    if brtrsp {
                        vbr += cell_units(cell);
                    }
                }
                FieldCell::Tab => {
                    if brtrsp {
                        vbr = self.tabs.next_stop(vbr);
                    }
                }
                FieldCell::BreakMarker
                | FieldCell::TabReference
                | FieldCell::ZeroWidthGraph
                | FieldCell::Breakpoint => {}
                FieldCell::Graph { .. }
                | FieldCell::Hyphen
                | FieldCell::NonBreakingBlank
                | FieldCell::FixedDrawingAdvance(_)
                | FieldCell::Backline => {
                    break;
                }
            }
        }
        vbr
    }

    pub(in crate::mandoc::inline::flow) fn cells(&self) -> &[FieldCell] {
        &self.cells
    }

    pub(in crate::mandoc::inline::flow) fn resume_offset(&self) -> usize {
        self.resume
    }

    fn advance_tab_offset(&mut self, width: usize, target: usize) {
        self.pass_tab_offset = next_tab_offset(self.pass_tab_offset, width, target);
    }
}

fn next_tab_offset(offset: i64, width: usize, target: usize) -> i64 {
    offset
        .saturating_add(signed(width.min(target)))
        .saturating_add(signed(EN))
}

#[cfg(test)]
mod tab_tests {
    use super::super::{FieldWrite, TabStops};
    use super::*;
    use std::sync::Arc;

    #[test]
    fn native_tab_receipts_share_rounding_and_one_capped_deferred_advance() {
        // Exact quoted TAB/TAB/Z/TAB column sources with T3.5n and T300n
        // ran all five pristine profiles first. term.c:394-427 defers one
        // run; term_ascii.c:279-299 rounds/caps that advance, not each TAB.
        for (period, expected, printed) in [
            ("3.5n", vec![(0, 3), (1, 4), (3, 0)], 8),
            ("300n", vec![(0, 256), (1, 0), (3, 0)], 257),
        ] {
            let mut buffer = FieldBuffer::default();
            buffer.configure_tabs(&Arc::new(TabStops::from_arguments(
                ["T", period].into_iter(),
            )));
            buffer.apply_writes(&FieldWrite::literal("\t\tZ\t"));
            let mut tabs = Vec::new();
            assert_eq!(
                buffer.printed_columns_with_tabs(0, 4, 0, 0, Some(&mut tabs)),
                Some(printed)
            );
            assert_eq!(tabs, expected);
            assert!(tabs.iter().map(|(_, cells)| cells).sum::<usize>() <= 256);
        }
    }

    #[test]
    fn consumed_tab_projection_visits_each_native_cell_once() {
        // Exact 1k/4k A-TAB words plus Z ran five pristine profiles before
        // this work counter. It counts the actual shared term_field loop.
        for words in [1024, 4096] {
            let source = format!("{}Z", "A\t".repeat(words));
            let mut buffer = FieldBuffer::default();
            buffer.configure_tabs(&Arc::new(TabStops::literal()));
            buffer.apply_writes(&FieldWrite::literal(&source));
            PRINT_CELLS_VISITED.with(|work| work.set(0));
            let mut tabs = Vec::new();
            assert_eq!(
                buffer.printed_columns_with_tabs(0, source.len(), 0, 0, Some(&mut tabs)),
                Some(words * 8 + 1)
            );
            assert_eq!(
                PRINT_CELLS_VISITED.with(std::cell::Cell::get),
                words * 2 + 1
            );
            assert_eq!(tabs.len(), words);
            assert!(tabs.iter().all(|(_, cells)| *cells == 7));
        }
    }
}
