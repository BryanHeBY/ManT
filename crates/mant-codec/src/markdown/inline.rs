//! Lowers supported Markdown spans and preserves unsupported inline source.

use mant_ir::{Diagnostic, Inline};
use pulldown_cmark::{Event, LinkType, Tag, TagEnd};

use super::{EventCursor, source::MarkdownSource};

pub(super) fn parse_inlines(
    cursor: &mut EventCursor<'_>,
    source: &MarkdownSource<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    end: TagEnd,
) -> (Vec<Inline>, usize) {
    parse_inline_sequence(cursor, source, diagnostics, Some(end))
}

/// Parse the inline-only event stream emitted for a tight list item.
pub(super) fn parse_inline_run(
    cursor: &mut EventCursor<'_>,
    source: &MarkdownSource<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> (Vec<Inline>, usize) {
    parse_inline_sequence(cursor, source, diagnostics, None)
}

pub(super) fn starts_inline_run(event: &Event<'_>) -> bool {
    match event {
        Event::Text(_)
        | Event::Code(_)
        | Event::SoftBreak
        | Event::HardBreak
        | Event::InlineHtml(_)
        | Event::Html(_)
        | Event::InlineMath(_)
        | Event::DisplayMath(_)
        | Event::FootnoteReference(_)
        | Event::TaskListMarker(_) => true,
        Event::Start(tag) => matches!(
            tag,
            Tag::Emphasis
                | Tag::Strong
                | Tag::Strikethrough
                | Tag::Link { .. }
                | Tag::Image { .. }
                | Tag::Superscript
                | Tag::Subscript
        ),
        Event::End(_) | Event::Rule => false,
    }
}

fn parse_inline_sequence(
    cursor: &mut EventCursor<'_>,
    source: &MarkdownSource<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    expected_end: Option<TagEnd>,
) -> (Vec<Inline>, usize) {
    let mut output = Vec::new();
    let mut end_offset = 0;

    while let Some((event, _)) = cursor.peek() {
        if expected_end.is_none() && !starts_inline_run(event) {
            break;
        }
        let (event, range) = cursor.next().expect("peeked event remains available");
        end_offset = range.end;
        match event {
            Event::End(actual) if Some(actual) == expected_end => break,
            Event::Text(value) => push_text(
                &mut output,
                super::decoded::normalize(value.into_string(), &range, source, diagnostics),
            ),
            Event::Code(value) => output.push(Inline::Code {
                value: super::decoded::normalize(value.into_string(), &range, source, diagnostics),
            }),
            Event::SoftBreak if mant_ir::last_visible_character(&output) != Some('\n') => {
                push_text(&mut output, " ".to_owned());
            }
            Event::End(_) | Event::SoftBreak => {}
            Event::HardBreak => output.push(Inline::line_break()),
            Event::InlineHtml(ref raw) | Event::Html(ref raw) if is_html_line_break(raw) => {
                // The exporter uses this standard spelling for edge or
                // consecutive breaks that CommonMark's two-space form cannot
                // represent. Its following source newline is not another
                // formatter space or line, including through style or link
                // wrappers. Other HTML remains visible source.
                output.push(Inline::line_break());
            }
            Event::Start(tag @ (Tag::Strong | Tag::Emphasis)) if !cursor.try_descend() => {
                let name = unsupported_tag_name(&tag);
                let whole = cursor.consume_balanced(range);
                end_offset = whole.end;
                let raw = source.unsupported_inline(name, whole, diagnostics);
                push_text(&mut output, raw);
            }
            Event::Start(Tag::Strong) => {
                let (children, nested_end) =
                    parse_inlines(cursor, source, diagnostics, TagEnd::Strong);
                cursor.ascend();
                end_offset = nested_end;
                output.push(Inline::Strong { children });
            }
            Event::Start(Tag::Emphasis) => {
                let (children, nested_end) =
                    parse_inlines(cursor, source, diagnostics, TagEnd::Emphasis);
                cursor.ascend();
                end_offset = nested_end;
                output.push(Inline::Emphasis { children });
            }
            Event::Start(Tag::Link {
                link_type,
                dest_url,
                title,
                id,
            }) if supported_link(link_type) && cursor.try_descend() => {
                let (children, nested_end) =
                    parse_inlines(cursor, source, diagnostics, TagEnd::Link);
                cursor.ascend();
                end_offset = nested_end;
                let destination = dest_url.into_string();
                if !cursor.accept_link(link_type, &id, &destination, &range, source, diagnostics) {
                    // Rejected navigation retains its already admitted label,
                    // but discarded metadata is not an executed title. In
                    // particular, a repaired shadow definition must neither
                    // diagnose nor consume the real definition's dedup slot.
                    output.extend(children);
                    continue;
                }
                let title = (!title.is_empty()).then(|| {
                    super::decoded::title(
                        title.into_string(),
                        &range,
                        link_type,
                        cursor,
                        source,
                        diagnostics,
                    )
                });
                output.push(Inline::Link {
                    target: mant_ir::LinkTarget::from_uri(&destination),
                    title,
                    children,
                });
            }
            Event::Start(tag) => {
                let name = unsupported_tag_name(&tag);
                let whole = cursor.consume_balanced(range);
                end_offset = whole.end;
                let raw = source.unsupported_inline(name, whole, diagnostics);
                push_text(&mut output, raw);
            }
            Event::InlineMath(_) | Event::DisplayMath(_) => {
                let raw = source.unsupported_inline("math", range, diagnostics);
                push_text(&mut output, unescape_commonmark_punctuation(&raw));
            }
            Event::InlineHtml(_)
            | Event::Html(_)
            | Event::FootnoteReference(_)
            | Event::TaskListMarker(_)
            | Event::Rule => {
                let name = unsupported_event_name(&event);
                let raw = source.unsupported_inline(name, range, diagnostics);
                push_text(&mut output, raw);
            }
        }
    }

    (output, end_offset)
}

pub(super) fn is_html_line_break(raw: &str) -> bool {
    let Some(body) = raw.strip_prefix('<').and_then(|raw| raw.strip_suffix('>')) else {
        return false;
    };
    let Some(name) = body.get(..2) else {
        return false;
    };
    name.eq_ignore_ascii_case("br")
        && matches!(
            body[2..].trim_start_matches([' ', '\t', '\n', '\r', '\x0c']),
            "" | "/"
        )
}

fn unescape_commonmark_punctuation(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    let mut characters = value.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\\' && characters.peek().is_some_and(char::is_ascii_punctuation) {
            output.push(characters.next().expect("peeked punctuation remains"));
        } else {
            output.push(character);
        }
    }
    output
}

fn supported_link(link_type: LinkType) -> bool {
    !matches!(link_type, LinkType::WikiLink { .. })
}

fn unsupported_tag_name(tag: &Tag<'_>) -> &'static str {
    match tag {
        Tag::Image { .. } => "image",
        Tag::Strikethrough => "strikethrough",
        Tag::Superscript => "superscript",
        Tag::Subscript => "subscript",
        Tag::Link { .. } => "link",
        _ => "inline construct",
    }
}

fn unsupported_event_name(event: &Event<'_>) -> &'static str {
    match event {
        Event::InlineHtml(_) | Event::Html(_) => "HTML",
        Event::InlineMath(_) | Event::DisplayMath(_) => "math",
        Event::FootnoteReference(_) => "footnote reference",
        Event::TaskListMarker(_) => "task marker",
        Event::Rule => "thematic break",
        _ => "inline construct",
    }
}

fn push_text(output: &mut Vec<Inline>, value: String) {
    if value.is_empty() {
        return;
    }
    if let Some(Inline::Text { value: previous }) = output.last_mut() {
        previous.push_str(&value);
    } else {
        output.push(Inline::Text { value });
    }
}

pub(super) fn inline_text(inlines: &[Inline]) -> String {
    let mut output = String::new();
    for inline in inlines {
        match inline {
            Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
                output.push_str(value);
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::ExternalLinkContinuation { children, .. }
            | Inline::Link { children, .. } => output.push_str(&inline_text(children)),
            Inline::Anchor { .. } => {}
            Inline::LineBreak { .. } => output.push(' '),
        }
    }
    output.trim().to_owned()
}
