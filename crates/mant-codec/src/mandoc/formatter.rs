//! Explicit persistent state, separate from source services and local joins.
use libmandoc_rs::AuthorMode;

use super::inline::{
    AuthorBreakEffect, InlineBuilder, InlineExecutionState, NativeInputRetirement,
    NoFillInlineState, PreservedInlineState,
};

pub(super) struct FinishedInlineLine {
    pub(super) output: Vec<mant_ir::Inline>,
    pub(super) definition_term_breaks: Vec<usize>,
    pub(super) definition_field_exited: bool,
    pub(super) definition_body_gap_consumed: bool,
    pub(super) head_layout_must_survive: bool,
}

/// A HEAD post's observed physical row, independent of the output container.
#[derive(Clone, Copy, Default)]
struct DefinitionHeadRows {
    occupied: bool,
    completed_empty_rows: u16,
    carried_hard_rows: u16,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum RowHandoff {
    #[default]
    None,
    AdoptTrailingLiteral,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::mandoc) enum AuthorFlow {
    #[default]
    Automatic,
    Split,
    NoSplit,
}

pub(super) struct FormatterState {
    /// One execution owner across paragraph, heading, definition, and output
    /// segment lifetimes. Inline builders borrow this state by moving it for
    /// one call and returning it before the next source node is dispatched.
    pub(super) execution: InlineExecutionState,
    // Reused inert slot; source-node execution never allocates a new state.
    spare_execution: Option<InlineExecutionState>,
    /// Source-order roff fill channel. List bodies return this state to their
    /// parent; a literal Bd restores its inbound channel at its own post.
    pub(super) no_fill: bool,
    /// The active no-fill formatter row survives nested block output owners.
    /// CVS term.c keeps the row and backtracking flags in one `termp`; a
    /// `BlockLowerer` is only a destination for IR, not a new formatter.
    pub(super) no_fill_inline: NoFillInlineState,
    /// A crossed display can return while its last literal row is still the
    /// formatter's active row. The parent output sink adopts that row before
    /// writing the next source or generated word.
    row_handoff: RowHandoff,
    /// Definition BODY checkpoints observe the one real source walk. Nested
    /// items push their own checkpoint without replaying their parent body.
    definition_bodies: Vec<DefinitionBodyObservation>,
    /// Last HEAD post's physical row, independent of its rendered term.
    definition_head_rows: DefinitionHeadRows,
    /// Accepted operand observations for one proven semantic head. This
    /// sidecar follows all output borrows; it never changes execution state.
    pub(super) head_operand_capture:
        Option<std::rc::Rc<std::cell::RefCell<super::inline::HeadOperandCapture>>>,
}

#[derive(Clone, Debug)]
// Independent observations of one BODY's native execution, not states.
#[allow(clippy::struct_excessive_bools)]
pub(super) struct DefinitionBodyObservation {
    before_visible: bool,
    head_row: DefinitionHeadRow,
    placement: DefinitionBodyPlacement,
    source_continues_after_run_in: Option<bool>,
    /// The BODY's first visible word printed under `TERMP_NOSPACE` (the
    /// request's `roff_term_pre_br()` left it, `roff_term.c:75-78`): no
    /// separator exists between the head and the body column.
    first_word_concatenated: bool,
    /// The first visible word concatenated because the cleared head field
    /// filled its capacity (term.c:250-253), not because of request
    /// `TERMP_NOSPACE` (`roff_term.c:78`).
    first_word_flushed_at_body: bool,
    run_in_boundary: Option<super::inline::RunInBoundaryReceipt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DefinitionHeadRow {
    Unshared,
    Pending,
    CarriedByTerm,
}

impl DefinitionHeadRow {
    fn settle(&mut self) {
        if *self == Self::Pending {
            *self = Self::Unshared;
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum DefinitionBodyPlacement {
    Pending,
    BreakRequested,
    HeadClosedAtSourceLine,
    HeadClosedAtRunInEntry,
    StructuralRowClosed,
}

impl DefinitionBodyObservation {
    pub(super) fn term_carried_row_close(&self) -> bool {
        self.head_row == DefinitionHeadRow::CarriedByTerm
    }

    pub(super) fn placement_breaks(&self) -> bool {
        !matches!(self.placement, DefinitionBodyPlacement::Pending)
            || self
                .run_in_boundary
                .as_ref()
                .is_some_and(super::inline::RunInBoundaryReceipt::starts_after_authored_break)
    }

    pub(super) const fn structural_row_closed(&self) -> bool {
        matches!(self.placement, DefinitionBodyPlacement::StructuralRowClosed)
    }

    pub(super) const fn source_continues_after_run_in(&self) -> Option<bool> {
        self.source_continues_after_run_in
    }

    pub(super) const fn first_word_concatenated(&self) -> bool {
        self.first_word_concatenated
    }

    #[must_use]
    pub(super) const fn first_word_flushed_at_body(&self) -> bool {
        self.first_word_flushed_at_body
    }

    pub(super) fn materialized_run_in_boundary(&self) -> bool {
        self.run_in_boundary
            .as_ref()
            .is_some_and(super::inline::RunInBoundaryReceipt::materialized)
    }

    pub(super) fn unprojected_run_in_gap(&self) -> u16 {
        self.run_in_boundary
            .as_ref()
            .map_or(0, super::inline::RunInBoundaryReceipt::unprojected_gap)
    }

    pub(super) fn joined_run_in_word(&self) -> bool {
        self.run_in_boundary
            .as_ref()
            .is_some_and(super::inline::RunInBoundaryReceipt::following_word_joined)
    }
}

impl Clone for FormatterState {
    fn clone(&self) -> Self {
        // Clones are speculative table/definition forks, never a second
        // source-order walk. A BODY post executed there must not mark the
        // live walk as closed through ScopePostState's shared record.
        let mut execution = self.execution.clone();
        execution.scope_posts = crate::mandoc::containers::ScopePostState::default();
        execution.escape_coverage = self.execution.escape_coverage.fork();
        let pending: std::collections::HashMap<_, _> = execution
            .shared_run_in_boundaries()
            .map(|receipt| (receipt.id(), receipt))
            .collect();
        let mut definition_bodies = self.definition_bodies.clone();
        for body in &mut definition_bodies {
            if let Some(receipt) = &body.run_in_boundary
                && let Some(forked) = pending.get(&receipt.id())
            {
                body.run_in_boundary = Some(forked.share());
            }
        }
        Self {
            execution,
            spare_execution: Some(InlineExecutionState::default()),
            no_fill: self.no_fill,
            no_fill_inline: self.no_fill_inline.clone(),
            row_handoff: self.row_handoff,
            definition_bodies,
            definition_head_rows: self.definition_head_rows,
            head_operand_capture: None,
        }
    }
}

impl Default for FormatterState {
    fn default() -> Self {
        Self {
            execution: InlineExecutionState::default(),
            spare_execution: Some(InlineExecutionState::default()),
            no_fill: false,
            no_fill_inline: NoFillInlineState::new(),
            row_handoff: RowHandoff::None,
            definition_bodies: Vec::new(),
            definition_head_rows: DefinitionHeadRows::default(),
            head_operand_capture: None,
        }
    }
}

impl std::ops::Deref for FormatterState {
    type Target = InlineExecutionState;

    fn deref(&self) -> &Self::Target {
        &self.execution
    }
}

impl std::ops::DerefMut for FormatterState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.execution
    }
}

impl FormatterState {
    pub(super) const fn definition_head_row_occupied(&self) -> bool {
        self.definition_head_rows.occupied
    }

    pub(super) const fn definition_head_completed_empty_rows(&self) -> (u16, u16) {
        let rows = self.definition_head_rows;
        (rows.completed_empty_rows, rows.carried_hard_rows)
    }

    pub(super) fn enter_man_definition_body(&mut self) {
        // man_term.c::pre_IP/pre_TP(BODY), independent of HEAD fitting:
        // an empty visited TEXT calls term_newln, not term_vspace, until
        // the first actual term_word clears NONEWLINE (term.c::term_word).
        self.execution.enter_man_definition_body();
    }

    pub(super) fn begin_definition_body(&mut self, shares_pending_head_row: bool) {
        self.execution.concat_consumed_for_body = false;
        self.definition_bodies.push(DefinitionBodyObservation {
            before_visible: true,
            head_row: if shares_pending_head_row {
                DefinitionHeadRow::Pending
            } else {
                DefinitionHeadRow::Unshared
            },
            placement: DefinitionBodyPlacement::Pending,
            source_continues_after_run_in: None,
            first_word_concatenated: false,
            first_word_flushed_at_body: false,
            run_in_boundary: None,
        });
    }

    pub(super) fn finish_definition_body(&mut self) -> DefinitionBodyObservation {
        self.definition_bodies
            .pop()
            .expect("definition body checkpoint must close after its source walk")
    }

    pub(super) fn definition_before_visible(&self) -> bool {
        self.definition_bodies
            .last()
            .is_some_and(|body| body.before_visible)
    }

    pub(super) fn note_definition_boundary(&mut self) {
        for body in &mut self.definition_bodies {
            if body.before_visible && matches!(body.placement, DefinitionBodyPlacement::Pending) {
                body.placement = DefinitionBodyPlacement::BreakRequested;
            }
        }
    }

    pub(super) fn note_definition_head_source_close(&mut self) {
        self.note_definition_head_close(DefinitionBodyPlacement::HeadClosedAtSourceLine, false);
    }

    pub(super) fn note_run_in_definition_head_source_close(&mut self, unrepresented_row: bool) {
        self.note_definition_head_close(
            DefinitionBodyPlacement::HeadClosedAtRunInEntry,
            unrepresented_row,
        );
    }

    fn note_definition_head_close(
        &mut self,
        placement: DefinitionBodyPlacement,
        unrepresented_row: bool,
    ) {
        if let Some(body) = self.definition_bodies.last_mut()
            && body.before_visible
            && (body.head_row == DefinitionHeadRow::Pending || unrepresented_row)
            && !body.structural_row_closed()
        {
            body.placement = placement;
        }
    }

    pub(super) fn definition_body_follows_head_source_close(&self) -> bool {
        self.definition_body_closes_independent_literal_row(false)
    }

    pub(super) fn definition_body_closes_independent_literal_row(
        &self,
        before_explicit_break: bool,
    ) -> bool {
        self.definition_bodies.last().is_some_and(|body| {
            body.before_visible
                && match body.placement {
                    DefinitionBodyPlacement::HeadClosedAtSourceLine => true,
                    // An uncontinued explicit .br observes NODE_LINE first,
                    // but its leading empty literal row remains subject to
                    // the reading exception. A continued .br skips this
                    // source gate and instead keeps its completed receipt.
                    DefinitionBodyPlacement::HeadClosedAtRunInEntry => !before_explicit_break,
                    _ => false,
                }
        })
    }

    pub(super) fn note_definition_structural_row_close(&mut self) {
        for body in &mut self.definition_bodies {
            if body.before_visible {
                body.placement = DefinitionBodyPlacement::StructuralRowClosed;
            }
        }
    }

    pub(super) fn run_in_boundary_id(&self) -> Option<u64> {
        self.definition_bodies
            .last()?
            .run_in_boundary
            .as_ref()
            .map(super::inline::RunInBoundaryReceipt::id)
    }

    pub(super) fn note_definition_run_in_executed(
        &mut self,
        boundary: Option<super::inline::RunInBoundaryReceipt>,
    ) {
        let continuation = self.execution.source_row_continues();
        if let Some(body) = self.definition_bodies.last_mut() {
            body.source_continues_after_run_in = Some(continuation);
            body.run_in_boundary = boundary;
        }
    }

    /// Record the source-continuation register as it stands at a BODY word's
    /// source-line entry, before that word's own `term_word()` can clear it
    /// (term.c:588). The last record before the first visible row is the
    /// `TERMP_NONEWLINE` state that row's `NODE_LINE` gate reads
    /// (mdoc_term.c:314-317).
    pub(super) fn note_definition_source_line(&mut self) {
        if let Some(body) = self.definition_bodies.last_mut()
            && body.before_visible
        {
            body.source_continues_after_run_in = Some(self.execution.source_row_continues());
        }
    }

    pub(super) fn note_definition_visible(&mut self) {
        // A nested list or definition is also visible content in every
        // enclosing BODY. Do not let an outer pending head row consume a
        // later control-only row after the nested content has appeared.
        let concatenated = self.execution.concat_consumed_for_body;
        let flushed = self.execution.flush_consumed_for_body;
        let last = self.definition_bodies.len().saturating_sub(1);
        for (index, body) in self.definition_bodies.iter_mut().enumerate() {
            body.before_visible = false;
            body.head_row.settle();
            if concatenated && index == last {
                body.first_word_concatenated = true;
                body.first_word_flushed_at_body |= flushed;
            }
        }
        self.execution.concat_consumed_for_body = false;
        self.execution.flush_consumed_for_body = false;
    }

    pub(super) fn consume_definition_head_row(&mut self) -> bool {
        let Some(body) = self.definition_bodies.last_mut() else {
            return false;
        };
        let pending = body.before_visible && body.head_row == DefinitionHeadRow::Pending;
        if pending {
            body.head_row = DefinitionHeadRow::CarriedByTerm;
        }
        pending
    }

    pub(super) fn settle_definition_head_rows(&mut self) {
        // CVS term_newln() closes the current tag row even when that request
        // had no BODY cell to project into IR. A later invisible word starts
        // its own physical row and must not be consumed as the tag row.
        if self
            .definition_bodies
            .iter()
            .any(|body| body.head_row == DefinitionHeadRow::Pending)
            && !self.execution.has_printable_pending_zero_advance_glyph()
        {
            self.execution.discard_zero_advance_at_row_end();
        }
        for body in &mut self.definition_bodies {
            body.head_row.settle();
        }
    }

    pub(super) fn definition_head_row_pending(&self) -> bool {
        self.definition_bodies
            .last()
            .is_some_and(|body| body.before_visible && body.head_row == DefinitionHeadRow::Pending)
    }

    pub(super) fn with_output_builder<R>(
        &mut self,
        nodes: &mut Vec<mant_ir::Inline>,
        operation: impl FnOnce(&mut InlineBuilder) -> R,
    ) -> R {
        let mut builder = self.take_inline_builder(nodes);
        builder.inherit_external_head_row(self.definition_head_row_pending());
        let result = operation(&mut builder);
        let (output, returned) = builder.into_parts();
        *nodes = output;
        // An ordinary owner drain can produce a projection receipt without
        // consuming the literal sidecar. Only source boundaries or a
        // detached session's explicit input receipt may retire it.
        self.return_inline_execution(returned);
        result
    }

    fn take_inline_builder(&mut self, nodes: &mut Vec<mant_ir::Inline>) -> InlineBuilder {
        let mut active = self
            .spare_execution
            .take()
            .expect("only one builder can borrow formatter execution");
        std::mem::swap(&mut active, &mut self.execution);
        let mut builder = InlineBuilder::from_parts(std::mem::take(nodes), active);
        builder
            .head_operand_capture
            .clone_from(&self.head_operand_capture);
        builder
    }

    fn return_inline_execution(&mut self, mut execution: InlineExecutionState) {
        std::mem::swap(&mut execution, &mut self.execution);
        self.spare_execution = Some(execution);
    }

    pub(super) fn retire_no_fill_row_projection(&mut self) {
        self.no_fill_inline.retire_consumed_cell();
    }

    pub(super) fn mark_trailing_literal_row(&mut self) {
        self.row_handoff = RowHandoff::AdoptTrailingLiteral;
    }

    pub(super) fn take_trailing_literal_row(&mut self) -> bool {
        matches!(
            std::mem::take(&mut self.row_handoff),
            RowHandoff::AdoptTrailingLiteral
        )
    }

    pub(super) fn clear_trailing_literal_row(&mut self) {
        self.row_handoff = RowHandoff::None;
    }
    /// Move document-global registers into one active inline session.
    ///
    /// Keeping this paired with [`Self::finish_inline_line_with_rows`] and
    /// [`Self::finish_inline_scope`] returns every register to the same owner.
    /// Ordinary paragraphs borrow through [`Self::with_output_builder`];
    /// table fragments execute in a separately proved local scope.
    pub(super) fn begin_inline_session(
        &mut self,
        spacing: bool,
        authors_section: bool,
        author_break_effect: AuthorBreakEffect,
    ) -> InlineBuilder {
        self.begin_inline_session_on(
            &mut Vec::new(),
            spacing,
            authors_section,
            author_break_effect,
        )
    }

    pub(super) fn begin_inline_session_on(
        &mut self,
        output: &mut Vec<mant_ir::Inline>,
        spacing: bool,
        authors_section: bool,
        author_break_effect: AuthorBreakEffect,
    ) -> InlineBuilder {
        let flow = self.author_flow();
        self.execution.set_spacing_enabled(spacing);
        let mut builder = self.take_inline_builder(output);
        builder.inherit_author_execution_with_effect(flow, authors_section, author_break_effect);
        builder
    }

    /// Commit an inline session at a native formatter-line boundary.
    pub(super) fn finish_inline_line_with_rows(
        &mut self,
        builder: InlineBuilder,
        preserve_rows: bool,
    ) -> FinishedInlineLine {
        self.finish_inline_rows(builder, preserve_rows, false)
    }

    /// `post_IP` and `post_TP` use `term_flushln()`, which keeps the field's tab origin.
    pub(super) fn finish_man_definition_head(
        &mut self,
        builder: InlineBuilder,
    ) -> FinishedInlineLine {
        self.finish_inline_rows(builder, true, true)
    }

    fn finish_inline_rows(
        &mut self,
        mut builder: InlineBuilder,
        preserve_rows: bool,
        retain_tab_origin: bool,
    ) -> FinishedInlineLine {
        // The definition HEAD post consumes the old field once. Capture
        // before rejection can move its output start; the outcome below and
        // final drain must retain the same accepted-prefix/device receipt.
        let boundary = builder.prepare_formatter_line();
        let definition_field_exited = builder.definition_field_exited(boundary.native());
        // An armed request NOSPACE (`roff_term.c:78`) already owns the
        // word join; the filled-field rule would misclassify its row.
        if !definition_field_exited
            && !builder.concat_word_armed()
            && builder.cleared_field_reaches_body_without_gap(boundary.native())
        {
            // HEAD post kept a printed row open at BODY's origin or later,
            // with no minbl left for the next field (term.c:113-116,233-253).
            // Equality joins even when a single fill pass accepted the word.
            builder.note_flushed_at_body_column();
        }
        let definition_body_gap_consumed = builder.definition_body_gap_consumed(boundary.native());
        let completed_empty_rows = builder.completed_empty_rows();
        let carried_hard_rows = if completed_empty_rows > 0 {
            // The final native HEAD post can consume a table-following
            // NBRZW-only field, independently of tbl endlines and .sp.
            builder
                .trailing_table_data_rows()
                .saturating_add(u16::from(boundary.closes_invisible_row()))
        } else {
            0
        };
        let head_layout_must_survive =
            builder.definition_control_exited_field() || builder.has_table_data_row();
        let (mut output, execution, occupied, retirement) =
            builder.finish_captured_formatter_line(preserve_rows, boundary, retain_tab_origin);
        let definition_term_breaks = super::inline::take_definition_term_breaks(&mut output);
        self.definition_head_rows = DefinitionHeadRows {
            occupied,
            completed_empty_rows,
            carried_hard_rows,
        };
        self.return_inline_session(execution, retirement);
        FinishedInlineLine {
            output,
            definition_term_breaks,
            definition_field_exited,
            definition_body_gap_consumed,
            head_layout_must_survive,
        }
    }

    /// Consume one unconditional field post, then retire its output owner.
    /// The post retains native Tab state; this drain performs no new line call.
    pub(super) fn finish_inline_field_flush(
        &mut self,
        mut builder: InlineBuilder,
    ) -> Vec<mant_ir::Inline> {
        let occupied = builder.flush_native_field();
        let (mut output, _, completed_empty_rows, _) = builder.take_flushed_field_segment();
        let completed_empty_rows = u16::try_from(completed_empty_rows.len()).unwrap_or(u16::MAX);
        self.definition_head_rows = DefinitionHeadRows {
            occupied,
            completed_empty_rows,
            carried_hard_rows: 0,
        };
        // These exact completed tails have already executed. Transfer their
        // physical rows to the HEAD owner before its structural representation
        // is chosen; no visible-text width or empty-Vec execution decision.
        let has_rows = mant_ir::geometry::has_literal_rows(&output);
        for row in 0..completed_empty_rows {
            if has_rows || row > 0 {
                output.push(mant_ir::Inline::line_break());
            }
            output.push(mant_ir::Inline::Text {
                value: String::new(),
            });
        }
        let retirement = builder.native_input_retirement();
        let (_, execution) = builder.into_parts();
        self.return_inline_session(execution, retirement);
        output
    }

    /// Commit persistent registers while leaving the local inline execution
    /// state available to a run-in continuation in the surrounding stream.
    pub(super) fn finish_inline_scope(
        &mut self,
        builder: InlineBuilder,
    ) -> (Vec<mant_ir::Inline>, PreservedInlineState) {
        let occupied = builder.definition_head_row_occupied();
        self.finish_inline_scope_with_occupied(builder, occupied)
    }

    /// A real Nm HEAD post has already consumed its field. Its receipt,
    /// rather than another flush under the now-cleared flags, owns occupancy.
    pub(super) fn finish_inline_scope_with_occupied(
        &mut self,
        builder: InlineBuilder,
        occupied: bool,
    ) -> (Vec<mant_ir::Inline>, PreservedInlineState) {
        let completed_empty_rows = builder.completed_empty_rows();
        self.definition_head_rows = DefinitionHeadRows {
            occupied,
            completed_empty_rows,
            carried_hard_rows: if completed_empty_rows > 0 {
                builder.trailing_table_data_rows()
            } else {
                0
            },
        };
        let retirement = builder.native_input_retirement();
        let (output, preserved, execution) = builder.finish_preserving_execution();
        self.return_inline_session(execution, retirement);
        (output, preserved)
    }

    fn return_inline_session(
        &mut self,
        execution: InlineExecutionState,
        retirement: NativeInputRetirement,
    ) {
        // term_flushln() retired input at the actual consumer (term.c:
        // 233-237), possibly while HANG/NOBREAK kept viscol open. The old
        // literal projection may not materialize that input again in the
        // next output owner. This does not execute another endline or
        // change the surviving word, backtracking, or device registers.
        if retirement == NativeInputRetirement::Consumed {
            self.retire_no_fill_row_projection();
        }
        self.return_inline_execution(execution);
    }

    /// Enter the body of a top-level mdoc AUTHORS section.
    ///
    /// CVS clears both renderer-global author switches at this exact point;
    /// subsections inherit the resulting mode and unrelated sections do not
    /// reset an explicitly selected mode.
    pub(super) fn enter_authors_section(&mut self) {
        self.execution.set_author_flow(AuthorFlow::Automatic);
    }

    /// Execute one formatter word at a structural boundary.
    ///
    /// The visible spelling belongs to the renderer-neutral IR, but CVS
    /// still routes list markers and similar generated text through
    /// `term_word()`, which clears pending vertical-space debt.
    pub(super) fn execute_word(&mut self) {
        self.vertical_space_debt = 0;
        self.execution.take_zero_advance_armed();
    }

    pub(super) fn clear_zero_advance(&mut self) {
        self.execution.take_zero_advance_armed();
    }

    pub(super) fn author_flow(&self) -> AuthorFlow {
        self.execution.author_flow().unwrap_or_default()
    }

    pub(super) fn spacing_enabled(&self) -> bool {
        self.execution.spacing_enabled()
    }

    pub(super) fn set_spacing_enabled(&mut self, enabled: bool) {
        self.execution.set_spacing_enabled(enabled);
    }

    pub(super) fn take_zero_advance_armed(&mut self) -> bool {
        self.execution.take_zero_advance_armed()
    }

    pub(super) fn inherit_zero_advance_armed(&mut self, armed: bool) {
        self.execution.inherit_zero_advance_armed(armed);
    }

    pub(super) fn enter_keep_words(&mut self) {
        self.keep.enter();
    }

    pub(super) fn exit_keep_words(&mut self) {
        self.keep.exit();
    }
}

impl AuthorFlow {
    pub(in crate::mandoc) fn execute(
        &mut self,
        mode: Option<AuthorMode>,
        authors_section: bool,
    ) -> bool {
        match mode {
            Some(AuthorMode::Split) => {
                *self = Self::Split;
                false
            }
            Some(AuthorMode::NoSplit) => {
                *self = Self::NoSplit;
                false
            }
            None => {
                let breaks = *self == Self::Split;
                if authors_section && *self != Self::NoSplit {
                    *self = Self::Split;
                }
                breaks
            }
        }
    }
}
