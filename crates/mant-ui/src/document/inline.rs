//! Lowers semantic inline nodes into styled text, anchors, and link targets.

use super::{
    DocumentAddress, ExternalUri, Inline, LinkTarget, LogicalLinkRange, Section, Span, Style,
    StyledInlineLine, theme,
};

pub(super) fn tldr_style(role: mant_render::TldrRole) -> Style {
    use mant_render::TldrRole;
    use theme::StyleRole;

    theme::style(match role {
        TldrRole::Title => StyleRole::TldrTitle,
        TldrRole::Body | TldrRole::Placeholder => StyleRole::Text,
        TldrRole::Example => StyleRole::TldrExample,
        TldrRole::Command => StyleRole::TldrCommand,
        TldrRole::Link => StyleRole::Link,
        TldrRole::Attribution => StyleRole::Metadata,
    })
}

/// Anchor ownership follows original hard lines, independently of styling or
/// visual wrapping. Carry the row across nested wrappers instead of flattening
/// targets into an unordered set at the start of the whole paragraph.
pub(super) fn inline_anchor_rows(nodes: &[Inline]) -> Vec<(String, usize)> {
    let mut ids = Vec::new();
    collect_anchor_rows(nodes, &mut 0, &mut ids);
    ids
}

fn collect_anchor_rows(nodes: &[Inline], row: &mut usize, ids: &mut Vec<(String, usize)>) {
    for node in nodes {
        match node {
            Inline::Anchor {
                id,
                fragment_aliases,
                ..
            } => {
                ids.push((id.to_string(), *row));
                ids.extend(
                    fragment_aliases
                        .iter()
                        .map(|alias| (alias.to_string(), *row)),
                );
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::ExternalLinkContinuation { children, .. }
            | Inline::Link { children, .. } => collect_anchor_rows(children, row, ids),
            Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
                *row += value.matches('\n').count();
            }
            Inline::LineBreak { .. } => *row += 1,
        }
    }
}

#[cfg(test)]
pub(super) fn styled_inline_lines(
    nodes: &[Inline],
    style: Style,
    current_address: Option<&DocumentAddress>,
) -> Vec<StyledInlineLine> {
    styled_bound_inline_lines(nodes, style, current_address, &[])
}

#[cfg(test)]
pub(super) fn styled_bound_inline_lines(
    nodes: &[Inline],
    style: Style,
    current_address: Option<&DocumentAddress>,
    names: &[mant_render::InlineNameRange],
) -> Vec<StyledInlineLine> {
    styled_display_inline_lines(nodes, style, current_address, names, false)
}

#[cfg(test)]
pub(super) fn styled_display_inline_lines(
    nodes: &[Inline],
    style: Style,
    current_address: Option<&DocumentAddress>,
    names: &[mant_render::InlineNameRange],
    code: bool,
) -> Vec<StyledInlineLine> {
    styled_reference_inline_lines(
        nodes,
        style,
        current_address,
        names.into(),
        code.into(),
        &std::collections::HashMap::default(),
    )
}

#[cfg(test)]
pub(super) fn styled_reference_inline_lines(
    nodes: &[Inline],
    style: Style,
    current_address: Option<&DocumentAddress>,
    decorations: super::entries::InlineStyles<'_>,
    code: crate::highlight::HighlightContext,
    origins: &super::references::ReferenceOrigins,
) -> Vec<StyledInlineLine> {
    styled_masked_inline_lines(
        nodes,
        style,
        current_address,
        decorations,
        code,
        origins,
        &super::link_members::LinkMembers::default(),
    )
}

fn styled_masked_inline_lines(
    nodes: &[Inline],
    style: Style,
    current_address: Option<&DocumentAddress>,
    decorations: super::entries::InlineStyles<'_>,
    code: crate::highlight::HighlightContext,
    origins: &super::references::ReferenceOrigins,
    members: &super::link_members::LinkMembers,
) -> Vec<StyledInlineLine> {
    let mut lines = vec![StyledInlineLine::default()];
    append_inline(
        nodes,
        style,
        current_address,
        decorations,
        code,
        members,
        &mut lines,
    );
    if !origins.is_empty() {
        reference_marks(nodes, origins, &mut lines, &mut 0, &mut 0);
    }
    lines
}

/// Layout belongs to the complete owner, so style/link wrappers share its row
/// cursor. Applying sorted hints after text projection keeps scalar positions
/// and all reference marks independent of display corrections.
#[cfg(test)]
pub(super) fn styled_reference_content_lines(
    content: mant_ir::InlineContentRef<'_>,
    style: Style,
    current_address: Option<&DocumentAddress>,
    decorations: super::entries::InlineStyles<'_>,
    code: crate::highlight::HighlightContext,
    origins: &super::references::ReferenceOrigins,
) -> Vec<StyledInlineLine> {
    styled_masked_content_lines(
        content,
        style,
        current_address,
        decorations,
        code,
        origins,
        &super::link_members::LinkMembers::default(),
    )
}

pub(super) fn styled_masked_content_lines(
    content: mant_ir::InlineContentRef<'_>,
    style: Style,
    current_address: Option<&DocumentAddress>,
    decorations: super::entries::InlineStyles<'_>,
    code: crate::highlight::HighlightContext,
    origins: &super::references::ReferenceOrigins,
    members: &super::link_members::LinkMembers,
) -> Vec<StyledInlineLine> {
    let mut lines = styled_masked_inline_lines(
        content.content,
        style,
        current_address,
        decorations,
        code,
        origins,
        members,
    );
    let mut hints = content.layout.row_hints.iter().peekable();
    for (row, line) in lines.iter_mut().enumerate() {
        while hints.peek().is_some_and(|hint| (hint.row as usize) < row) {
            hints.next();
        }
        if hints.peek().is_some_and(|hint| hint.row as usize == row) {
            let hint = hints.next().expect("matching row hint");
            line.indent_columns = hint.indent_columns;
            line.first_line_indent_columns = hint.first_line_indent_columns;
            line.alignment = hint.alignment;
        }
    }
    lines
}

fn reference_marks(
    nodes: &[Inline],
    origins: &super::references::ReferenceOrigins,
    lines: &mut [StyledInlineLine],
    row: &mut usize,
    column: &mut usize,
) {
    for node in nodes {
        match node {
            Inline::Link {
                target, children, ..
            } => {
                if let Some(id) = origins.get(&std::ptr::from_ref(target).addr())
                    && let Some(line) = lines.get_mut(*row)
                {
                    line.reference_marks.push(super::model::ReferenceMark {
                        id: std::sync::Arc::clone(id),
                        scalar_offset: *column,
                    });
                }
                reference_marks(children, origins, lines, row, column);
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::ExternalLinkContinuation { children, .. } => {
                reference_marks(children, origins, lines, row, column);
            }
            Inline::LineBreak { .. } => {
                *row += 1;
                *column = 0;
            }
            Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
                for (index, part) in value.split('\n').enumerate() {
                    if index > 0 {
                        *row += 1;
                        *column = 0;
                    }
                    *column += part.chars().count();
                }
            }
            Inline::Anchor { .. } => {}
        }
    }
}

pub(super) fn shifted_reference_marks(
    mut marks: Vec<super::model::ReferenceMark>,
    scalars: usize,
) -> Vec<super::model::ReferenceMark> {
    for mark in &mut marks {
        mark.scalar_offset += scalars;
    }
    marks
}

pub(super) fn spans_width(spans: &[Span<'_>]) -> usize {
    if let [span] = spans {
        return mant_render::cells::graphemes(&span.content)
            .map(|g| g.columns())
            .sum();
    }
    let text = spans
        .iter()
        .map(|span| span.content.as_ref())
        .collect::<String>();
    mant_render::cells::graphemes(&text)
        .map(|g| g.columns())
        .sum()
}

pub(super) fn shifted_links(links: Vec<LogicalLinkRange>, scalars: usize) -> Vec<LogicalLinkRange> {
    links
        .into_iter()
        .map(|mut link| {
            link.start_scalar += scalars;
            link.end_scalar += scalars;
            link
        })
        .collect()
}

pub(super) fn count_sections(sections: &[Section]) -> usize {
    sections
        .iter()
        .map(|section| 1 + count_sections(&section.children))
        .sum()
}

fn append_inline(
    nodes: &[Inline],
    style: Style,
    current_address: Option<&DocumentAddress>,
    decorations: super::entries::InlineStyles<'_>,
    code: crate::highlight::HighlightContext,
    members: &super::link_members::LinkMembers,
    lines: &mut Vec<StyledInlineLine>,
) {
    let literal = code.literal;
    let mut code = crate::highlight::CodeHighlights::for_inlines(nodes, code);
    let mut entry = crate::highlight::entry::AccentCursor::new(decorations.accents);
    let mut scalar_cursor = 0;
    let mut cursor = members.cursor();
    mant_render::visit_inline_text(nodes, decorations.names, |source, target, text| {
        cursor.emit(target, text, |target, text| {
            let source = mant_render::InlinePresentation {
                link: source.link && target.is_some(),
                ..source
            };
            let first_line = lines.len() - 1;
            let first_scalar = scalar_cursor;
            if let Some(code) = &mut code {
                // Fonts supply fallback appearance before lexical colors. The
                // theme then preserves their modifiers, links and validated names
                // without allowing generic emphasis colors to erase code roles.
                let base = if literal {
                    theme::DEFAULT_THEME.code_base_style(style, source)
                } else {
                    theme::inline_style(style, source)
                };
                for span in code.spans(text, base, theme::DEFAULT_THEME.code_styles()) {
                    for decorated in entry.spans(
                        &span.content,
                        theme::DEFAULT_THEME.code_inline_style(span.style, source),
                        &theme::DEFAULT_THEME,
                        source.link,
                    ) {
                        append_text(
                            &decorated.content,
                            decorated.style,
                            lines,
                            &mut scalar_cursor,
                        );
                    }
                }
            } else {
                for span in entry.spans(
                    text,
                    theme::inline_style(style, source),
                    &theme::DEFAULT_THEME,
                    source.link,
                ) {
                    append_text(&span.content, span.style, lines, &mut scalar_cursor);
                }
            }
            if let Some(target) =
                target.and_then(|target| local_link_target(target, current_address))
            {
                record_link(lines, first_line, first_scalar, scalar_cursor, &target);
            }
        });
    });
}

pub(super) fn local_link_target(
    target: &mant_ir::LinkTarget,
    current: Option<&DocumentAddress>,
) -> Option<LinkTarget> {
    match target {
        mant_ir::LinkTarget::External { uri } => ExternalUri::parse(uri).map(LinkTarget::External),
        mant_ir::LinkTarget::Email { address } => mant_ir::mailto_uri_for_email_address(address)
            .as_deref()
            .and_then(ExternalUri::parse)
            .map(LinkTarget::External),
        mant_ir::LinkTarget::Document { name, fragment }
            if mant_ir::is_valid_document_reference(name, fragment.as_deref()) =>
        {
            markdown_reference_address(current, name).map(|address| LinkTarget::Document {
                address,
                fragment: fragment.clone(),
            })
        }
        mant_ir::LinkTarget::Manual {
            name,
            manual_section,
        } if target.to_uri().is_some() => Some(LinkTarget::Manual {
            name: name.clone(),
            manual_section: manual_section.clone(),
        }),
        mant_ir::LinkTarget::Document { .. } | mant_ir::LinkTarget::Manual { .. } => None,
        mant_ir::LinkTarget::Section { id } => Some(LinkTarget::Section(id.to_string())),
    }
}

fn markdown_reference_address(
    current: Option<&DocumentAddress>,
    name: &str,
) -> Option<DocumentAddress> {
    current?.resolve_document_reference(name)
}

fn record_link(
    lines: &mut [StyledInlineLine],
    first_line: usize,
    first_scalar: usize,
    last_scalar: usize,
    target: &LinkTarget,
) {
    let last_line = lines.len() - 1;
    for (line_index, line) in lines
        .iter_mut()
        .enumerate()
        .take(last_line + 1)
        .skip(first_line)
    {
        let start_scalar = if line_index == first_line {
            first_scalar
        } else {
            0
        };
        // Completed hard rows are measured once. The active row's cursor is
        // already known, so adjacent fragments never rescan its full prefix.
        let end_scalar = if line_index == last_line {
            last_scalar
        } else {
            spans_scalars(&line.spans)
        };
        if end_scalar > start_scalar {
            line.links.push(LogicalLinkRange {
                target: target.clone(),
                start_scalar,
                end_scalar,
            });
        }
    }
}

pub(super) fn spans_scalars(spans: &[Span<'_>]) -> usize {
    spans.iter().map(|span| scalar_count(&span.content)).sum()
}

impl StyledInlineLine {
    /// Replace an already measured ASCII-space suffix at a field seam.
    /// Preserve original link occurrences and keep the new gap outside clicks.
    pub(super) fn omit_end_padding(&mut self, mut padding: usize) {
        while padding > 0 {
            let span = self.spans.last_mut().expect("measured field padding");
            let length = span.content.len();
            if length > padding {
                span.content.to_mut().truncate(length - padding);
                break;
            }
            self.spans.pop();
            padding -= length;
        }
        let end = spans_scalars(&self.spans);
        self.links.retain_mut(|link| {
            link.end_scalar = link.end_scalar.min(end);
            link.start_scalar < link.end_scalar
        });
        for mark in &mut self.reference_marks {
            mark.scalar_offset = mark.scalar_offset.min(end);
        }
    }
}

fn scalar_count(value: &str) -> usize {
    #[cfg(test)]
    SCALAR_WORK.with(|work| work.set(work.get() + value.len()));
    value.chars().count()
}

#[cfg(test)]
thread_local! {
    static SCALAR_WORK: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn append_text(
    value: &str,
    style: Style,
    lines: &mut Vec<StyledInlineLine>,
    scalar_cursor: &mut usize,
) {
    for (index, part) in value.split('\n').enumerate() {
        if index > 0 {
            lines.push(StyledInlineLine::default());
            *scalar_cursor = 0;
        }
        if !part.is_empty() {
            lines
                .last_mut()
                .expect("inline builder always owns one line")
                .spans
                .push(Span::styled(part.to_owned(), style));
            *scalar_cursor += scalar_count(part);
        }
    }
}

/// Split plain block payloads at the same source line boundaries as inline
/// text. The resulting logical rows feed rendering, search and selection.
pub(super) fn styled_plain_text_lines(value: &str, style: Style) -> Vec<StyledInlineLine> {
    let mut lines = vec![StyledInlineLine::default()];
    append_text(value, style, &mut lines, &mut 0);
    lines
}

#[cfg(test)]
mod workload {
    use super::*;

    #[test]
    fn fragmented_inlines_advance_one_scalar_cursor_instead_of_rescanning_prefixes() {
        for count in [256, 1024, 4096] {
            for hard_rows in [false, true] {
                let mut expected = String::new();
                let nodes: Vec<_> = (0..count)
                    .map(|index| {
                        let value = if hard_rows && index % 16 == 0 {
                            "e\u{301}\n界"
                        } else {
                            "e\u{301}界"
                        };
                        expected.push_str(value);
                        let children = vec![Inline::Text {
                            value: value.into(),
                        }];
                        match index % 3 {
                            0 => Inline::Strong { children },
                            1 => Inline::Emphasis { children },
                            _ => Inline::Link {
                                target: mant_ir::LinkTarget::External {
                                    uri: format!("https://example.test/{index}"),
                                },
                                title: None,
                                children,
                            },
                        }
                    })
                    .collect();
                SCALAR_WORK.with(|work| work.set(0));
                let lines = styled_inline_lines(&nodes, Style::default(), None);
                let work = SCALAR_WORK.with(std::cell::Cell::get);
                assert!(work <= 3 * expected.len(), "{count}, {hard_rows}: {work}");
                let actual = lines
                    .iter()
                    .map(|line| {
                        line.spans
                            .iter()
                            .map(|span| span.content.as_ref())
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                assert_eq!(actual, expected);
                for line in lines {
                    let count = line
                        .spans
                        .iter()
                        .map(|span| span.content.chars().count())
                        .sum();
                    for link in line.links {
                        assert!(link.start_scalar < link.end_scalar);
                        assert!(link.end_scalar <= count);
                    }
                }
            }
        }
    }
}
