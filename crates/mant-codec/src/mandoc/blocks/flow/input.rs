//! Execute filled and literal source input against their existing flow owners.
use super::{BlockState, InlineBuilder, InlineOutputRole, row::RowOwner};
use crate::mandoc::inline::CompletedRowOrigin;
use mant_ir::{Block, Inline};

impl BlockState {
    pub(in crate::mandoc::blocks) fn enter_synopsis_node(
        &mut self,
        node: &libmandoc_rs::Node,
        previous: Option<&libmandoc_rs::Node>,
    ) {
        if !crate::mandoc::inline::synopsis::has_pre(node) || previous.is_none() {
            return;
        }
        let enter = |builder: &mut InlineBuilder| {
            let occupied = builder.has_formatter_cell() || builder.has_open_native_device_row();
            crate::mandoc::inline::synopsis::enter(builder, node, previous);
            (occupied || builder.asserted_vertical_row())
                && !builder.has_formatter_cell()
                && !builder.has_open_native_device_row()
        };
        let visible_before = self.formatter.execution.visible_content_checkpoint();
        let owner = self.row_owner(self.formatter.no_fill);
        let closed = self.with_row_builder(owner, enter) && owner == RowOwner::Paragraph;
        // A real macro pre can close the detached HEAD before any child
        // becomes visible. Deliver that same BODY observation before an IR
        // drain resets its leading boundary or subtracts the HEAD row again.
        self.observe_inline_source_effects(visible_before);
        let return_type_pair = previous.is_some_and(|previous| {
            previous.macro_token.as_ref()
                == Some(&libmandoc_rs::MacroToken::Mdoc(libmandoc_rs::MdocMacro::Ft))
                && matches!(
                    node.macro_token.as_ref(),
                    Some(libmandoc_rs::MacroToken::Mdoc(
                        libmandoc_rs::MdocMacro::Fn | libmandoc_rs::MdocMacro::Fo
                    ))
                )
        });
        // Preserve semantic declaration owners after the actual pre
        // consumes their row. Ft + Fn/Fo is one declaration with an
        // internal hard row. An empty native pre cannot drain pending
        // zero-advance state merely to change its IR destination.
        if closed && !return_type_pair {
            self.flush_paragraph();
        }
    }

    pub(in crate::mandoc::blocks) fn enter_name_body_node(
        &mut self,
        node: &libmandoc_rs::Node,
        width: usize,
    ) -> crate::mandoc::inline::names::NameBodyScope {
        self.formatter.no_fill = node.flags.no_fill;
        self.with_active_output_builder(|builder| {
            builder.observe_no_fill_source_lines(true);
            crate::mandoc::inline::names::enter_body(builder, node, width)
        })
    }

    pub(in crate::mandoc::blocks) fn finish_name_body_node(
        &mut self,
        node: &libmandoc_rs::Node,
        saved: crate::mandoc::inline::names::NameBodyScope,
    ) {
        let finish = |builder: &mut InlineBuilder| {
            crate::mandoc::inline::names::finish_body(builder, node, saved);
        };
        self.with_row_boundary(self.row_owner(self.formatter.no_fill), finish);
        if !self.inline_output_is_literal(self.formatter.no_fill) {
            // The actual Nm BODY post has already flushed the native field.
            // Its completed owner can now retain the BODY's resolved wrap
            // origin before print_mdoc_node restores the source scope.
            self.flush_paragraph();
        }
    }

    /// The no-fill source gate may have completed this owner before the
    /// next macro's own pre. Its row bookkeeping and native empty input,
    /// not the later handler's incoming cell count, identify that handoff.
    pub(in crate::mandoc::blocks) fn has_completed_inline_owner(&self) -> bool {
        self.literal.has_output()
            && !self.literal.has_formatter_column()
            && !self.formatter.execution.has_formatter_cell()
            && !self.formatter.execution.has_open_native_device_row()
    }

    /// The real pre has consumed the old row; only its output owner remains.
    pub(in crate::mandoc::blocks) fn drain_closed_inline_owner(&mut self) {
        self.formatter.retire_no_fill_row_projection();
        self.flush_preformatted();
        self.flush_paragraph();
    }

    pub(in crate::mandoc::blocks) fn temporary_indent(&mut self, node: &libmandoc_rs::Node) {
        self.pre_break_request();
        self.formatter.execution.apply_temporary_indent(
            node.children
                .first()
                .and_then(|child| child.text.as_deref()),
        );
    }

    pub(in crate::mandoc::blocks) fn set_text_alignment(
        &mut self,
        alignment: mant_ir::TextAlignment,
    ) {
        self.with_row_builder(self.row_owner(self.formatter.no_fill), |builder| {
            builder.set_text_alignment(alignment);
        });
    }
    pub(in crate::mandoc::blocks) fn literal_mode_boundary(&mut self) {
        // The request's native pre already executed term_newln, even when
        // the mode was already active. Keep adjacent literal blocks coalesced
        // without ending a still-qualified annotation's inline root.
        if self.hanging_origin.is_some() {
            self.flush_preformatted();
            self.flush_paragraph_for_line_request();
            self.consume_hanging_first_line();
        } else {
            self.literal.end_line();
            if !self.formatter.execution.zero_advance.has_qualified_root() {
                self.flush_paragraph_for_line_request();
            }
        }
        // .nf/.fi have an authored source position and close the current
        // terminal row. The next no-fill word cannot still consume a pending
        // definition HEAD row (man_term.c::print_man_node, NODE_NOFILL).
        self.formatter.settle_definition_head_rows();
    }

    /// A mdoc container's `NODE_LINE` is executed before its HEAD children.
    /// Those children can lack `NODE_LINE` themselves (notably Eo operands).
    pub(in crate::mandoc::blocks) fn begin_no_fill_source_line(&mut self) {
        // Both native node drivers call term_newln() at this source gate,
        // after testing NONEWLINE, even when the preceding word wrote no
        // cells. Retiring an inactive literal owner cannot stand in for
        // that global NOSPACE transition (mdoc_term.c:314-317,
        // man_term.c:922-925; term.c:475-480).
        self.formatter.execution.select_native_no_space();
        if self.literal.starts_new_row(true) {
            if self.hanging_origin.is_some() {
                // man_term.c switches an HP BODY to its hanging origin after
                // the first no-fill child row. Keep that first row in its own
                // IR owner before entering the next executed source row.
                self.flush_preformatted();
            } else {
                self.literal.end_line();
            }
        }
    }

    pub(in crate::mandoc::blocks) fn set_spacing(&mut self, setting: &str) {
        self.paragraph
            .with_inline_builder(&mut self.formatter, |builder| {
                builder.set_spacing(setting);
            });
    }

    /// A filled-to-literal destination change does not flush native cells.
    /// Inset BODY's generated word can still be owned by `ParagraphFlow` when
    /// the next source node enters no-fill execution. A real `NODE_LINE`
    /// consumes the original owner first; only a still-live destination
    /// change transfers the complete vector and its native anchor ranges.
    pub(in crate::mandoc::blocks) fn adopt_inline_output_owner(&mut self) {
        if self.inline_output_role == InlineOutputRole::Declaration
            && !self.uses_literal_output()
            && self.paragraph.is_empty()
            && self.literal.has_output()
        {
            let (nodes, source) = self.literal.take_active_output();
            self.paragraph.adopt_active_output(nodes, source);
        } else if self.inline_output_is_literal(self.formatter.no_fill)
            && self.formatter.execution.has_native_definition_field()
            && self.literal.is_empty()
            && !self.paragraph.is_empty()
        {
            let (nodes, source) = self.paragraph.take_active_output();
            let occupied = self.formatter.execution.has_formatter_cell()
                || self.formatter.execution.has_open_native_device_row();
            self.literal.adopt_active_output(nodes, source, occupied);
        }
    }

    fn consume_active_invisible_head_row(&mut self) -> bool {
        if self.paragraph.is_empty() && self.inline_output_is_literal(self.formatter.no_fill) {
            self.literal.consume_invisible_head_row(&mut self.formatter)
        } else {
            self.paragraph
                .consume_invisible_head_row(&mut self.formatter)
        }
    }

    #[cfg(test)]
    pub(in crate::mandoc::blocks) fn push_inline(
        &mut self,
        nodes: Vec<Inline>,
        source: Option<mant_ir::SourceSpan>,
        continues_line: bool,
    ) {
        if nodes.is_empty() {
            if continues_line {
                self.paragraph.tighten_next_boundary(&mut self.formatter);
            }
            return;
        }
        self.push_inline_with(source, continues_line, |paragraph| {
            paragraph.append(nodes);
        });
    }

    /// Lower siblings into the same flow so zero-width controls and two-sided
    /// punctuation can act on both the preceding and following visible runs.
    pub(in crate::mandoc::blocks) fn push_inline_with(
        &mut self,
        source: Option<mant_ir::SourceSpan>,
        continues_line: bool,
        append: impl FnOnce(&mut InlineBuilder),
    ) {
        let visible_before = self.formatter.execution.visible_content_checkpoint();
        if self.uses_literal_output() {
            self.literal
                .append_filled_fragment(&mut self.formatter, continues_line, append);
        } else {
            self.paragraph
                .append(&mut self.formatter, source, continues_line, append);
        }
        self.observe_inline_source_effects(visible_before);
    }

    pub(super) fn observe_inline_source_effects(&mut self, visible_before: (u64, bool)) {
        let visible = self.formatter.definition_before_visible()
            && self
                .formatter
                .execution
                .has_visible_content_since(visible_before);
        if self.formatter.definition_before_visible()
            && let Some(boundary_checkpoint) = self.formatter.execution.take_leading_line_boundary()
        {
            // mdoc_term.c::termp_lk_pre() executes the description word
            // before its generated colon/target settle a pending break.
            // One handler can report both observations; the actual glyph
            // checkpoint preserves their order across the output wrapper.
            if visible && boundary_checkpoint != visible_before.0 {
                self.formatter.note_definition_visible();
            }
            self.formatter.note_definition_boundary();
            if self.formatter.definition_head_row_pending()
                && self.consume_active_invisible_head_row()
            {
                self.formatter.consume_definition_head_row();
            }
            // Inline macro pre-handlers, such as An in AUTHORS, execute
            // term_newln() in the same source stream as block requests.
            self.formatter.settle_definition_head_rows();
        }
        if self.formatter.definition_before_visible() && visible {
            self.formatter.note_definition_visible();
        }
    }

    pub(in crate::mandoc::blocks) fn paragraph_is_empty(&self) -> bool {
        self.paragraph.is_empty()
    }

    pub(in crate::mandoc::blocks) fn note_relocated_body_ink_before_boundary(&mut self) {
        if self.formatter.definition_before_visible()
            && super::has_run_in_visible_ink(
                self.paragraph.nodes(),
                self.formatter.run_in_boundary_id(),
            )
        {
            // When a run-in replay relocated surviving HEAD ink or released an
            // unpaired underline `'_'` into BODY (`mdoc_term.c:757-772`,
            // `term.c:888-930`), BODY already carries visible content on the
            // shared row when a line/vertical break arrives.
            self.formatter.note_definition_visible();
        }
    }

    pub(in crate::mandoc::blocks) fn hard_break(&mut self) {
        self.note_relocated_body_ink_before_boundary();
        self.formatter.note_definition_boundary();
        self.paragraph.hard_break(&mut self.formatter);
        self.settle_definition_line_boundary();
    }

    /// The native request can close a row whose glyphs belong to HEAD.
    /// Its BODY owner consumes that same row once, before another word
    /// writes cells; request dispatch must not bypass this ownership seam.
    pub(in crate::mandoc::blocks) fn settle_definition_line_boundary(&mut self) {
        if self.formatter.definition_head_row_pending() && self.consume_active_invisible_head_row()
        {
            self.formatter.consume_definition_head_row();
        }
        self.formatter.settle_definition_head_rows();
    }

    /// Execute a native `term_newln()` request against the literal row owner.
    /// The request ends an active row even when its source was continued by
    /// \c; an IR paragraph break alone cannot release `LiteralFlow`'s join.
    pub(in crate::mandoc::blocks) fn end_literal_execution_line(&mut self) {
        self.literal.end_line();
    }

    pub(in crate::mandoc::blocks) fn execute_no_fill_fragment(
        &mut self,
        source: Option<mant_ir::SourceSpan>,
        fallback: bool,
        finishes_row: bool,
        append: impl FnOnce(&mut InlineBuilder),
    ) {
        if !self.inline_output_is_literal(self.formatter.no_fill) {
            // NODE_LINE already ran through the common source gate. Rich
            // declaration text retains that hard row in Paragraph instead
            // of turning its styles into fenced-code content.
            self.push_inline_with(source, fallback, append);
            return;
        }
        let visible_before = self.formatter.execution.visible_content_checkpoint();
        self.literal
            .execute_fragment(&mut self.formatter, source, fallback, finishes_row, append);
        // Inherited HEAD cells can occupy the native row without this
        // source fragment writing a glyph. Visibility, unlike occupancy,
        // decides when the BODY's leading-boundary observation freezes.
        self.observe_inline_source_effects(visible_before);
    }

    pub(in crate::mandoc::blocks) fn settle_no_fill_row(
        &mut self,
        source_node: Option<&libmandoc_rs::Node>,
    ) -> bool {
        let source_line = source_node.is_some();
        let paragraph_owns_row = !self.paragraph.is_empty() && self.literal.is_empty();
        let executed_native_newline = self.formatter.execution.has_native_definition_field()
            && (source_line
                && (self.formatter.execution.has_formatter_cell()
                    || self.formatter.execution.has_open_native_device_row())
                || self
                    .formatter
                    .no_fill_inline
                    .has_pending_formatter_cell(&self.formatter.execution));
        if executed_native_newline {
            // NODE_LINE calls term_newln on the shared tcol buffer. Nm's
            // BODY retains a definition field after HEAD post; the plain
            // no-fill retire path intentionally cannot consume that buffer.
            // Filled-to-no-fill entry still consumes the old destination:
            // the generated inset BODY word can be buffered there. Its
            // native anchors must not be applied to an empty literal Vec.
            let ended_row = if paragraph_owns_row {
                self.with_row_builder(
                    RowOwner::Paragraph,
                    InlineBuilder::execute_native_newline_with_tail,
                )
            } else {
                let follows_head = source_node.is_some_and(|node| {
                    let before_explicit_break = node.macro_token.as_ref()
                        == Some(&libmandoc_rs::MacroToken::Roff(libmandoc_rs::RoffMacro::Br));
                    self.run_in_head_closed_by_request()
                        || self
                            .formatter
                            .definition_body_closes_independent_literal_row(before_explicit_break)
                });
                let ended_row = self.with_row_builder(RowOwner::Literal, |builder| {
                    builder.execute_native_literal_source_newline(follows_head)
                });
                if follows_head && ended_row {
                    // The actual source newline just completed a BODY row
                    // in this literal owner. Preserve only its existing
                    // graphless-row receipt, before the normal literal drain.
                    self.preserve_completed_independent_literal_row();
                }
                ended_row
            };
            if source_line && ended_row {
                // NODE_LINE closed the actual inherited physical row.
                // Deliver that fact before an owner drain clears its local
                // leading break; its eventual Block kind is irrelevant.
                self.note_relocated_body_ink_before_boundary();
                self.formatter.note_definition_boundary();
                self.formatter.note_definition_head_source_close();
            }
            // The native print receipt already delivered every completed
            // row to this literal owner. Retire the old cell classification
            // even if a buffered zero-advance glyph only printed at flush.
            self.formatter.retire_no_fill_row_projection();
            self.settle_definition_line_boundary();
            if paragraph_owns_row && self.inline_output_role == InlineOutputRole::SourceMode {
                // The actual source event already consumed this row. Drain
                // its original owner without requesting a second newline;
                // later no-fill words can now start their literal owner.
                self.flush_paragraph();
            }
        }
        self.literal.settle_native_row(&mut self.formatter);
        executed_native_newline
    }

    pub(in crate::mandoc::blocks) fn push_preformatted(
        &mut self,
        nodes: Vec<Inline>,
        source: Option<mant_ir::SourceSpan>,
        continues_line: bool,
        starts_line: bool,
        occupies_row: bool,
    ) {
        // The no-fill word has already executed against the same formatter.
        // Flushing an empty paragraph here would reset its live row state.
        if !self.formatter.no_fill || !self.paragraph.is_empty() {
            self.flush_paragraph();
        }
        if mant_ir::has_printable_character(&nodes) {
            self.formatter.note_definition_visible();
        }
        if self.hanging_origin.is_some() && self.literal.starts_new_row(starts_line) {
            // Materialize HP's temporary first row before adopting its permanent
            // body origin. A continued source line does not reach this boundary.
            self.flush_preformatted();
        }
        self.literal
            .append(nodes, source, continues_line, starts_line, occupies_row);
    }

    pub(in crate::mandoc::blocks) fn adopt_trailing_preformatted(&mut self) -> bool {
        if !self.literal.is_empty() {
            return false;
        }
        if !matches!(self.output.last(), Some(Block::Preformatted { .. })) {
            return false;
        }
        let Some(Block::Preformatted {
            children,
            layout,
            source,
            ..
        }) = self.output.pop()
        else {
            unreachable!("the last block was checked above")
        };
        self.literal_assembly.remove(self.output.len());
        self.literal.adopt(children, source, layout);
        true
    }

    /// A request's `pre_br` consumes the live row without changing IR owner.
    /// `ti` uses exactly this entry with or without numeric operands; source
    /// `NODE_LINE` and the request are separate `term_newln` events.
    pub(in crate::mandoc::blocks) fn pre_break_request(&mut self) {
        self.pre_break_request_in_source_mode(self.formatter.no_fill);
    }

    /// Keep a completed, invisible no-fill BODY row when its continued
    /// source word is followed by an explicit break. `NODE_LINE` already
    /// closed HEAD; a distinct completed literal receipt must survive the
    /// initial-code-row reading exception (mdoc_term.c:314-317, term.c:475-481).
    pub(in crate::mandoc::blocks) fn preserve_completed_continued_body_row(&mut self) {
        if !(self.run_in_head_closed_by_request()
            || self.formatter.definition_body_follows_head_source_close())
            || !self.formatter.execution.source_row_continues()
            || self.row_owner(true) != RowOwner::Literal
        {
            return;
        }
        self.preserve_completed_independent_literal_row();
    }

    fn preserve_completed_independent_literal_row(&mut self) {
        let nodes = self.literal.output_nodes_mut();
        if !mant_ir::has_printable_character(nodes)
            && !nodes
                .first()
                .is_some_and(crate::mandoc::literal_reading::is_independent_body_row)
            && crate::mandoc::inline::trailing_completed_row_origins(nodes)
                == [CompletedRowOrigin::LiteralText]
        {
            // The literal drain retires the empty projection and re-appends
            // the completed row; its zero-width proof is retained at the start.
            nodes.insert(
                0,
                mant_ir::Inline::anchor(crate::mandoc::literal_reading::INDEPENDENT_BODY_ROW),
            );
        }
    }

    /// A fill-mode request consumes the already active projection. Leaving
    /// no-fill does not enter a literal word node and must not borrow a
    /// fresh literal vector if BODY pre still owns the paragraph vector.
    pub(in crate::mandoc::blocks) fn pre_break_mode_boundary(&mut self, no_fill: bool) {
        if no_fill
            && self.formatter.execution.has_native_definition_field()
            && !self.paragraph.is_empty()
            && self.literal.is_empty()
        {
            self.pre_break_with_owner(RowOwner::Paragraph, CompletedRowOrigin::Layout);
        } else {
            self.pre_break_request_in_source_mode(no_fill);
        }
    }

    pub(in crate::mandoc::blocks) fn pre_break_request_in_source_mode(&mut self, no_fill: bool) {
        self.pre_break_with_owner(
            self.row_owner(no_fill),
            CompletedRowOrigin::for_source_mode(no_fill),
        );
    }

    fn pre_break_with_owner(&mut self, owner: RowOwner, origin: CompletedRowOrigin) {
        self.note_relocated_body_ink_before_boundary();
        let had_run_in_setup = self.formatter.definition_before_visible()
            && self.formatter.execution.has_live_native_run_in_row();
        let independent_body_row = self.run_in_head_closed_by_request();
        self.formatter.note_definition_boundary();
        self.with_row_builder(owner, |builder| {
            builder.control_line_break_with_origin(origin);
        });
        // pre_br calls term_newln before changing BRIND (roff_term.c:69–78).
        // A later NBRZW word can end its own BODY row once the shared input
        // and device row have both retired, even if the close had no IR break.
        if had_run_in_setup
            && !self.formatter.execution.has_live_native_run_in_row()
            && !self.formatter.execution.has_open_native_device_row()
        {
            self.run_in_request_close = super::RunInRequestClose::Closed;
        }
        if independent_body_row && owner == RowOwner::Literal {
            self.preserve_completed_independent_literal_row();
        }
        if owner == RowOwner::Paragraph
            && let Some(origin) = self.hanging_origin
            && self.formatter.execution.has_open_native_device_row()
            && !self.paragraph.is_empty()
        {
            // A short HP field can retain viscol after pre_br's
            // BRIND conversion. Preserve the requested reading line
            // break, leaving the native device row for later requests.
            self.formatter
                .execution
                .set_man_hanging_reading_origin(origin.physical_basic_units(), true);
            self.with_row_builder(owner, |builder| {
                builder.force_output_line_break();
                builder.tighten_next_boundary();
            });
        }
        self.formatter.retire_no_fill_row_projection();
        self.settle_definition_line_boundary();
    }

    pub(in crate::mandoc::blocks) fn no_break_formatter_flush(&mut self) {
        if self.inline_output_is_literal(self.formatter.no_fill) {
            self.literal.no_break_flush(&mut self.formatter);
        } else {
            self.paragraph.no_break_flush(&mut self.formatter);
        }
    }

    /// Execute a real BODY post's `term_newln` while its output owner is live.
    pub(in crate::mandoc::blocks) fn finish_native_body_line(&mut self) {
        self.note_relocated_body_ink_before_boundary();
        self.finish_native_line_in_source_mode(self.formatter.no_fill);
    }

    /// `man_term.c::pre_literal` executes `term_newln` in the request's source
    /// mode, including when the next output mode has already been selected.
    pub(in crate::mandoc::blocks) fn finish_native_line_in_source_mode(
        &mut self,
        no_fill: bool,
    ) -> bool {
        // A one-line display uses a literal destination without setting
        // NODE_NOFILL. Its rejected row is resolved layout, not authored text.
        let literal_owns_row = self.inline_output_is_literal(no_fill)
            && (self.paragraph.is_empty()
                || self.literal.has_output()
                || self.literal.has_formatter_column());
        let owner = RowOwner::from_literal(literal_owns_row);
        let finish: fn(&mut InlineBuilder) -> bool = if owner == RowOwner::Literal && no_fill {
            InlineBuilder::execute_native_literal_newline_with_tail
        } else {
            // A declaration can leave its row in ParagraphFlow after
            // restoring the source mode (mdoc_term.c::termp_nm_post).
            // The next real post must close that vector, not a new literal.
            InlineBuilder::execute_native_newline_with_tail
        };
        // fi can leave historical no-fill bookkeeping while the live native
        // buffer already belongs to ParagraphFlow. The real post selected
        // that current owner above; retire the old classification either way.
        self.with_row_boundary(owner, finish)
    }

    pub(in crate::mandoc::blocks) fn has_formatter_cell(&self) -> bool {
        self.formatter.execution.has_formatter_cell() || self.literal.has_formatter_column()
    }

    pub(in crate::mandoc::blocks) fn resolve_vertical_space(&mut self, rows: i32) -> u16 {
        self.note_relocated_body_ink_before_boundary();
        self.formatter.note_definition_boundary();
        self.paragraph
            .resolve_vertical_space(&mut self.formatter, rows)
    }
}
