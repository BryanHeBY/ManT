//! State-only requests execute before printable fallback and never leak operands.
use super::{
    Block, BlockState, LoweringContext, Node, NodeKind, SourceSequence, is_section,
    lower_inline_nodes, lower_inline_nodes_with_font_state, plain_text, source_span, targets,
    update_paragraph_distance, vertical_space_delta,
};
use libmandoc_rs::{
    MacroToken::{Man, Mdoc, Roff},
    ManMacro, MdocMacro, RoffMacro,
};

/// A read-only request classification, not a replayable formatter effect.
#[derive(Clone, Copy)]
enum BlockControl {
    ParagraphDistance,
    LiteralBoundary,
    PreBreak,
    Spacing,
}

fn classify_control(node: &Node, dialect: libmandoc_rs::MacroSet) -> Option<BlockControl> {
    match node.macro_token.as_ref()? {
        Man(ManMacro::Pd) => Some(BlockControl::ParagraphDistance),
        Roff(RoffMacro::Nf | RoffMacro::Fi) => Some(BlockControl::LiteralBoundary),
        // ti executes pre_br but does not select another output container.
        Roff(RoffMacro::Ti) => Some(BlockControl::PreBreak),
        Man(ManMacro::Ex | ManMacro::Ee) if dialect == libmandoc_rs::MacroSet::Man => {
            Some(BlockControl::LiteralBoundary)
        }
        Mdoc(MdocMacro::Sm) => Some(BlockControl::Spacing),
        _ => None,
    }
}

impl super::BlockLowerer<'_, '_> {
    /// Consume execution requests before the no-fill word fallback can
    /// mistake numeric operands for printable text.
    pub(super) fn push_executed_spacing(&mut self, node: &Node) -> bool {
        let space = node.macro_token.as_ref() == Some(&Roff(RoffMacro::Sp));
        if !(space || node.flags.no_fill && node.macro_token.as_ref() == Some(&Roff(RoffMacro::Br)))
        {
            return false;
        }
        if !space {
            self.state.preserve_completed_continued_body_row();
        }
        let requested = vertical_space_delta(node);
        if requested > 0 {
            // roff_term_pre_sp() first calls term_vspace: consume the live
            // field before its backend endline, with the old BRIND flags.
            self.state.finish_native_structural_row();
        }
        self.state.flush_preformatted();
        let lines = self.state.resolve_vertical_space(requested);
        self.state
            .formatter
            .execution
            .finish_native_vertical_rows(usize::from(lines));
        // Every spelling, including zero/negative .sp, ends in pre_br.
        // That real field consumption and flag update cannot be replaced
        // by the output owner's take_paragraph_segment(true).
        self.state
            .pre_break_request_in_source_mode(node.flags.no_fill);
        self.state.flush_paragraph_for_line_request();
        self.state.consume_hanging_first_line();
        if space {
            self.state.output.push(Block::VerticalSpace {
                lines,
                source: source_span(node),
            });
        }
        true
    }

    /// A retained Pp executes vspace independently of the native fill mode.
    pub(super) fn push_mdoc_paragraph_spacing(&mut self, node: &Node) -> bool {
        if node.macro_token.as_ref() != Some(&Mdoc(MdocMacro::Pp)) {
            return false;
        }
        // termp_pp_pre() calls term_vspace(), beginning with term_newln.
        // Settle the detached HEAD on that close, independently of any
        // completed empty pass that the paragraph owner still must deliver.
        if self.state.finish_native_structural_row() {
            self.state.settle_definition_line_boundary();
        }
        self.state.flush_preformatted();
        let lines = self.state.resolve_vertical_space(1);
        self.state
            .formatter
            .execution
            .finish_native_vertical_rows(usize::from(lines));
        self.state.flush_paragraph_for_line_request();
        self.state.queue_targets(targets::owned_target(node));
        // Empty output cannot cancel an already executed endline.
        if lines > 0 {
            self.state.output.push(Block::VerticalSpace {
                lines,
                source: source_span(node),
            });
        }
        true
    }

    pub(super) fn consume_control(&mut self, node: &Node, sequence: SourceSequence) -> bool {
        if node.macro_token.as_ref() == Some(&Man(ManMacro::In))
            && self.context.macro_set == libmandoc_rs::MacroSet::Man
        {
            self.state.flush_preformatted();
            self.state.flush_paragraph();
            let current = self.state.source_indent();
            let prior_page_change = self.state.formatter.page_offset_origin_changes() != 0;
            let next = node
                .children
                .first()
                .and_then(|node| node.text.as_deref())
                .map_or(Some(self.indent_columns.macro_origin()), |argument| {
                    let Some(mut distance) = self.context.checked_distance(node, argument) else {
                        // A rejected native operand preserves the live offset.
                        return (!prior_page_change).then_some(current);
                    };
                    Some(if argument.starts_with(['+', '-']) {
                        // pre_in() adds to the live offset, after term_newln
                        // retires the temporary correction. set_source_indent
                        // then installs that value without clearing po history.
                        if prior_page_change {
                            let shift = self.state.formatter.row_presentation.offset_shift;
                            distance = distance
                                .add(crate::mandoc::layout::Distance::from_basic_units(shift))
                                .0;
                        }
                        self.context.offset_indent(node, current, distance)
                    } else {
                        current.absolute(distance)
                    })
                });
            if let Some(next) = next {
                self.state.set_source_indent(next);
            }
            return true;
        }
        if node.macro_token.as_ref() == Some(&Roff(RoffMacro::Po)) && !node.flags.no_print {
            self.state
                .formatter
                .execution
                .apply_page_offset(node.children.first().and_then(Node::decoder_text));
            return true;
        }
        // Classification itself must not consume a font, boundary or request.
        // Execute once, before the later no-print/operand filters, as in source.
        let control_consumed = classify_control(node, self.context.macro_set)
            .map(|request| {
                execute_block_control(
                    request,
                    node,
                    self.context,
                    &mut self.state,
                    self.paragraph_distance,
                    sequence,
                );
            })
            .is_some();
        control_consumed
            || node.flags.no_print
            || node.kind == NodeKind::Comment
            || is_section(node, false)
            || crate::mandoc::controls::operand_control(node.macro_token.as_ref()).is_some()
    }

    /// `.ft` selects fonts without printable block output of its own; it is
    /// the roff-request analog of upstream `roff_html.c::roff_html_pre_ft`.
    pub(super) fn consume_font_request(&mut self, node: &Node) -> bool {
        if node.macro_token.as_ref() != Some(&Roff(RoffMacro::Ft)) {
            return false;
        }
        lower_inline_nodes_with_font_state(
            std::slice::from_ref(node),
            self.context.default_name,
            self.state.spacing_enabled(),
            &mut self.state.formatter.font,
        );
        true
    }
}

/// Execute exactly one classified request before printable block lowering.
fn execute_block_control(
    request: BlockControl,
    node: &Node,
    context: &LoweringContext<'_>,
    state: &mut BlockState,
    paragraph_distance: &mut u16,
    sequence: SourceSequence,
) {
    match request {
        BlockControl::ParagraphDistance => update_paragraph_distance(node, paragraph_distance),
        BlockControl::LiteralBoundary => {
            // fi/nf dispatch directly to pre_br. man_term.c::pre_literal
            // applies the same BRIND conversion while a direct HP parent
            // still has a finite first field, including before its first
            // word. Both paths reset TAB even if term_newln has no input.
            let pre_break = matches!(
                node.macro_token.as_ref(),
                Some(Roff(RoffMacro::Fi | RoffMacro::Nf))
            ) || sequence == SourceSequence::ManHanging
                && state.formatter.execution.has_initial_man_hanging_field();
            if pre_break {
                state.pre_break_mode_boundary(node.flags.no_fill);
            } else {
                // man_term.c::pre_literal calls term_newln directly.
                state.finish_native_line_in_source_mode(node.flags.no_fill);
            }
            // roff_term_pre_br and man pre_literal end the current line and
            // switch HP from its temporary first-line origin to its permanent
            // body origin, including when no text preceded the request.
            state.literal_mode_boundary();
        }
        BlockControl::PreBreak => state.temporary_indent(node),
        BlockControl::Spacing => {
            let setting = plain_text(&lower_inline_nodes(&node.children, context.default_name));
            state.set_spacing(setting.trim());
        }
    }
}
