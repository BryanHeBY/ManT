use super::{
    Inline, RoffInlineEvent, TextEventState, TextExecutionContext, WordExecution, WordOutput,
    ZeroAdvanceState, append_empty_destination, append_text_event, flush_segment,
};
use crate::mandoc::inline::flow::native_slots::ReadingOwnerEntry;

impl WordExecution {
    pub(super) fn new(context: &TextExecutionContext<'_>) -> Self {
        Self {
            content_prefix: super::ContentPrefix::Empty,
            output: Vec::new(),
            buffer: String::new(),
            font: context.font.display_current(),
            link: None,
            source_continuation: None,
            text_state: TextEventState::new(context.defer_leading_blanks),
            native_writes: Vec::new(),
            drawing_probe: None,
            table_device_buffer_written: false,
            table_reading_breaks: None,
            native_origin_retreat_units: 0,
        }
    }

    pub(super) fn retain_cursor_only_field(
        &mut self,
        events: &[RoffInlineEvent],
        context: &mut TextExecutionContext<'_>,
    ) {
        // Geometry replay could not import the prior slots. Execute the
        // word's registers and carry the proof of unchanged field paint.
        for (index, event) in events.iter().enumerate() {
            if !matches!(event, RoffInlineEvent::HorizontalMotion { .. }) {
                self.append_source_event(event, context, index + 1 == events.len());
            }
        }
        self.native_writes
            .push(super::FieldWrite::UnprovedCursorOnly);
    }

    pub(super) fn append_source_event(
        &mut self,
        event: &RoffInlineEvent,
        context: &mut TextExecutionContext<'_>,
        is_last: bool,
    ) {
        self.observe_source_payload(event);
        match event {
            RoffInlineEvent::NonBreakingWordBlank => {
                self.text_state.suppress_break_whitespace = false;
                self.text_state.note_graph();
                self.text_state.graph_count += 1;
                if !self.text_state.wiped {
                    // encode(ASCII_NBRSP) buffers a non-graph source byte
                    // without consuming BACKAFTER/BACKBEFORE. Its later
                    // term_fill scan is graph and normalizes it to SP.
                    context.zero_advance.append_text(
                        " ",
                        &mut self.output,
                        &mut self.buffer,
                        self.font,
                        self.link.as_deref(),
                    );
                }
            }
            RoffInlineEvent::Text(value) => append_text_event(
                value,
                WordOutput {
                    output: &mut self.output,
                    buffer: &mut self.buffer,
                    font: self.font,
                    link: self.link.as_deref(),
                    zero_advance: context.zero_advance,
                },
                &mut self.text_state,
                context.policy.field_authoritative,
                (context.policy.field_authoritative && context.policy.record_native_cells)
                    .then_some(&mut self.native_writes),
            ),
            RoffInlineEvent::Glyph(value, _)
            | RoffInlineEvent::Overstrike {
                terminal: Some(value),
                ..
            } => {
                self.append_glyph(value, context.zero_advance);
            }
            RoffInlineEvent::BreakableHyphen => self.append_glyph("-", context.zero_advance),
            RoffInlineEvent::FallbackGlyph(value) => {
                self.append_fallback_glyph(value, context.zero_advance);
            }
            RoffInlineEvent::DeviceName => self.append_device_name(context.zero_advance),
            RoffInlineEvent::ZeroAdvance => context.zero_advance.arm(),
            RoffInlineEvent::NoSpace => {
                let canceled_armed = context.zero_advance.cancel_armed_for_no_space();
                if is_last {
                    self.source_continuation = Some(!canceled_armed);
                }
            }
            RoffInlineEvent::Font(next_font) => {
                self.flush_segment();
                context.font.select(*next_font);
                self.font = context.font.display_current();
            }
            RoffInlineEvent::PreviousFont => {
                self.flush_segment();
                context.font.restore();
                self.font = context.font.display_current();
            }
            RoffInlineEvent::Link(target) => self.append_link_event(target.as_deref(), context),
            RoffInlineEvent::EmptyDestination => {
                if !self.text_state.wiped {
                    append_empty_destination(
                        &mut WordOutput {
                            output: &mut self.output,
                            buffer: &mut self.buffer,
                            font: self.font,
                            link: self.link.as_deref(),
                            zero_advance: context.zero_advance,
                        },
                        context.policy,
                        &mut self.text_state,
                    );
                }
            }
            RoffInlineEvent::LineBreak => {
                self.text_state.pending_word_end_break = true;
                self.text_state.break_started_after_blank =
                    self.text_state.last_breakable_blank && self.text_state.graph_seen;
                self.text_state.break_trailing_blanks = self.text_state.trailing_breakable_blanks;
                self.text_state.graph_since_break = false;
            }
            RoffInlineEvent::ZeroWidthGlyph => {
                self.text_state.note_graph();
            }
            RoffInlineEvent::Breakpoint => self.append_breakpoint(context),
            RoffInlineEvent::HorizontalMotion {
                reading_blank,
                argument,
            } => {
                self.append_horizontal_motion(*reading_blank, argument.as_deref(), context);
            }
            RoffInlineEvent::Presentation {
                kind: crate::mandoc::roff_escape::PresentationKind::HorizontalLine,
                argument: Some(argument),
            } => self.append_horizontal_line(argument, context),
            RoffInlineEvent::Presentation { .. }
            | RoffInlineEvent::Overstrike { terminal: None, .. } => {}
        }
    }

    fn observe_source_payload(&mut self, event: &RoffInlineEvent) {
        match event {
            RoffInlineEvent::Text(value) if value.is_empty() => {}
            RoffInlineEvent::Text(_)
            | RoffInlineEvent::Glyph(..)
            | RoffInlineEvent::NonBreakingWordBlank
            | RoffInlineEvent::Overstrike {
                terminal: Some(_), ..
            }
            | RoffInlineEvent::FallbackGlyph(_)
            | RoffInlineEvent::DeviceName
            | RoffInlineEvent::BreakableHyphen
            | RoffInlineEvent::EmptyDestination => {
                // NBRZW, ASCII_BREAK and a pending \p have native cell
                // effects without beginning the author's visible label.
                // term_word() still executes those writes independently.
                self.finish_content_prefix();
                self.content_prefix = super::ContentPrefix::Authored;
            }
            _ => {}
        }
    }

    pub(super) fn finish_content_prefix(&mut self) {
        if self.content_prefix == super::ContentPrefix::Motion {
            self.flush_segment();
            self.output
                .push(Inline::anchor(super::CONTENT_AFTER_MOTION));
            self.content_prefix = super::ContentPrefix::Empty;
        }
    }

    fn append_link_event(&mut self, target: Option<&str>, context: &mut TextExecutionContext<'_>) {
        self.flush_segment();
        self.link = target.map(|target| {
            let mant_ir::LinkTarget::External { uri } = context
                .zero_advance
                .glyph_annotation_target(mant_ir::LinkTarget::External { uri: target.into() })
            else {
                unreachable!()
            };
            uri
        });
    }

    fn append_horizontal_motion(
        &mut self,
        reading_blank: bool,
        argument: Option<&str>,
        context: &mut TextExecutionContext<'_>,
    ) {
        use crate::mandoc::inline::flow::field_buffer::FieldWrite;
        if matches!(self.native_writes.last(), Some(FieldWrite::DrawSpaces(_)))
            && let Some(argument) = argument
        {
            let absolute = argument.starts_with('|');
            let argument = argument.strip_prefix('|').unwrap_or(argument);
            if let Some((units, _)) = libmandoc_rs::TableColumnMetrics::motion_argument(argument)
                && (absolute || units < 0)
            {
                self.native_writes
                    .push(FieldWrite::MoveInDrawing { absolute, units });
                context.zero_advance.take_armed();
                if !context.policy.field_authoritative
                    && self
                        .drawing_probe
                        .get_or_insert_with(Box::default)
                        .observes_fixed_advance(&self.native_writes)
                {
                    self.text_state.note_graph();
                    self.text_state.saw_source_cell = true;
                }
                return;
            }
        }
        let armed = context.zero_advance.take_armed();
        let pending = context.zero_advance.has_pending_glyph();
        let preserves_advance = reading_blank
            && (!pending
                || argument.is_some_and(
                    libmandoc_rs::TableColumnMetrics::horizontal_motion_has_input_after_backbefore,
                ));
        let mut rewind_entry = false;
        if context.policy.record_native_cells {
            if !armed
                && let Some(columns) = super::super::word_input::negative_entry_columns(argument)
            {
                rewind_entry = self.native_writes.is_empty();
                self.native_writes
                    .push(FieldWrite::RewindWordEntry(columns));
            } else if !armed && reading_blank {
                if pending {
                    // The first positive advance clears BACKBEFORE
                    // without overwriting the previous graph (term.c:692).
                    self.native_writes.push(FieldWrite::CancelBackbefore);
                }
                if preserves_advance {
                    self.native_writes.push(FieldWrite::MotionPadding {
                        consumed_by_backbefore: argument.is_some_and(|argument| {
                            !libmandoc_rs::TableColumnMetrics::horizontal_motion_has_input_after_backbefore(argument)
                        }),
                    });
                }
            }
            if !rewind_entry {
                self.native_writes.push(FieldWrite::CancelBackafter);
            }
        }
        // ESCAPE_HORIZ clears BACKAFTER before parsing the operand. Omit
        // only this generated approximation; never remove an author blank.
        if armed || !(rewind_entry || reading_blank) {
            return;
        }
        if pending {
            // The first positive HORIZ cell clears BACKBEFORE, rather than
            // overstriking its graph. Absolute zero motion is not this path.
            context.zero_advance.settle_horizontal_motion(
                &mut self.output,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
            );
        }
        // A leading advance following a detached display equation belongs
        // to the still-open device row, not to the new prose owner's text.
        // Its native write was recorded above, including BACKBEFORE effects.
        if preserves_advance
            && !(context.slot_entry.reading_owner == ReadingOwnerEntry::DetachedEquation
                && self.content_prefix == super::ContentPrefix::Empty)
        {
            self.append_glyph(" ", context.zero_advance);
            if self.content_prefix != super::ContentPrefix::Authored
                && context.zero_advance.leading_motion_origin().is_some()
            {
                self.content_prefix = super::ContentPrefix::Motion;
            }
        }
    }

    fn append_horizontal_line(&mut self, argument: &str, context: &mut TextExecutionContext<'_>) {
        use crate::mandoc::inline::flow::field_buffer::FieldWrite;
        use crate::mandoc::roff_escape::horizontal_line_stroke;

        let Some(stroke) = horizontal_line_stroke(argument, context.line_width_units) else {
            return;
        };
        self.table_device_buffer_written = true;
        if self.text_state.wiped {
            return;
        }
        if stroke.glyph == ' ' {
            context.zero_advance.append_hidden_spaces(
                stroke.count,
                &mut self.output,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
            );
            // term.c:294-306: a drawn ordinary space is a break cell even
            // when its decoration is absent from the reading projection.
            if self.text_state.pending_word_end_break {
                append_text_event(
                    " ",
                    WordOutput {
                        output: &mut self.output,
                        buffer: &mut self.buffer,
                        font: self.font,
                        link: self.link.as_deref(),
                        zero_advance: context.zero_advance,
                    },
                    &mut self.text_state,
                    context.policy.field_authoritative,
                    None,
                );
            } else {
                self.text_state.note_text_character(' ');
            }
            if context.policy.record_native_cells {
                self.native_writes
                    .push(FieldWrite::DrawSpaces(stroke.count));
            }
            return;
        }

        // term.c:720-774 calls encode/encode1 for the stroke. The scan
        // observes a graph before the marker, whether or not we draw it.
        self.text_state.note_graph();
        self.text_state.saw_source_cell = true;
        self.text_state.suppress_break_whitespace = false;
        let separate = context.zero_advance.is_armed() && stroke.count > 1;
        for _ in 0..=usize::from(separate) {
            context.zero_advance.append_hidden_glyph(
                stroke.glyph,
                &mut self.output,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
            );
        }
        if context.policy.record_native_cells {
            if separate {
                self.native_writes.push(FieldWrite::UnprojectedGraph {
                    text: stroke.glyph,
                    width: stroke.width,
                });
            }
            self.native_writes.push(FieldWrite::UnprojectedGraph {
                text: stroke.glyph,
                width: stroke
                    .width
                    .saturating_mul(stroke.count - usize::from(separate)),
            });
        }
    }

    fn append_breakpoint(&mut self, context: &mut TextExecutionContext<'_>) {
        // term_fill() treats ASCII_BREAK like a zero-width breakable blank,
        // not ASCII_NBRZW: it clears graph and can stop a pending \p pass.
        // An isolated tbl word uses the same local projection rule; live
        // paragraph/definition fields keep acceptance with their cell sink.
        if context.policy.field_authoritative && context.zero_advance.has_buffered_glyph() {
            WordOutput {
                output: &mut self.output,
                buffer: &mut self.buffer,
                font: self.font,
                link: self.link.as_deref(),
                zero_advance: context.zero_advance,
            }
            .stage_backline_projection(&mut self.native_writes);
        } else if self.text_state.pending_word_end_break && !context.policy.field_authoritative {
            context.zero_advance.commit_pending_projection(
                &mut self.output,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
                false,
            );
        }
        if self.text_state.pending_word_end_break {
            let state = &mut self.text_state;
            if !context.policy.field_authoritative {
                if state.graph_since_blank || state.graph_seen {
                    self.output.push(Inline::line_break());
                }
                state.wiped |= !state.graph_since_blank;
            }
            state.pending_word_end_break = false;
            // term_flushln() consumes only consecutive SP at the resume
            // position (term.c:205-207). ASCII_BREAK can stop that sweep
            // before a source blank, even if its word ends before the next
            // printable glyph. Keep that blank pending native acceptance.
            state.suppress_break_whitespace |= context.policy.field_authoritative;
            state.graph_seen = false;
            state.graph_since_break = false;
            state.break_started_after_blank = false;
            state.break_trailing_blanks = 0;
        }
        self.text_state.graph_since_blank = false;
        self.text_state.last_breakable_blank = false;
        self.text_state.trailing_breakable_blanks = 0;
    }

    fn append_glyph(&mut self, value: &str, zero_advance: &mut ZeroAdvanceState) {
        self.text_state.suppress_break_whitespace = false;
        self.text_state.note_graph();
        self.text_state.graph_count += 1;
        if !self.text_state.wiped {
            zero_advance.append_glyph(
                value,
                &mut self.output,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
            );
        }
    }

    fn append_fallback_glyph(&mut self, value: &str, zero_advance: &mut ZeroAdvanceState) {
        if !self.text_state.wiped {
            zero_advance.append_fallback_glyph(
                value,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
            );
        }
        // Native recovery is graph even when \z erases its source spelling.
        self.text_state.suppress_break_whitespace = false;
        self.text_state.note_graph();
        self.text_state.graph_count += 1;
    }

    fn append_device_name(&mut self, zero_advance: &mut ZeroAdvanceState) {
        self.text_state.suppress_break_whitespace = false;
        self.text_state.note_graph();
        if !self.text_state.wiped {
            zero_advance.append_text(
                "utf8",
                &mut self.output,
                &mut self.buffer,
                self.font,
                self.link.as_deref(),
            );
        }
    }

    pub(super) fn flush_segment(&mut self) {
        flush_segment(
            &mut self.output,
            &mut self.buffer,
            self.font,
            self.link.as_deref(),
        );
    }
}
