//! Conventional plus flags and compact optional long-name prefixes.
//! Parse only at an admitted option boundary, never inside an argument.
use super::{HeadView, RecognizedName, option_character};
use crate::definitions::syntax::options::is_option_name_body;

#[derive(Clone, Copy)]
enum Kind {
    Plus,
    EitherSign,
    OptionalNo,
}

pub(super) struct SpecialOption<'a> {
    kind: Kind,
    start: usize,
    pub(super) end: usize,
    body: &'a str,
}

pub(super) fn at<'a>(view: &'a HeadView<'_>, start: usize) -> Option<SpecialOption<'a>> {
    let tail = &view.text[start..];
    let (kind, prefix) = if tail.starts_with("[-+]") {
        (Kind::EitherSign, "[-+]")
    } else if tail.starts_with("--[no-]") {
        (Kind::OptionalNo, "--[no-]")
    } else {
        (Kind::Plus, "+")
    };
    let tail = tail.strip_prefix(prefix)?;
    let len = tail.find(|c| !option_character(c)).unwrap_or(tail.len());
    let body = &tail[..len];
    let end = start + prefix.len() + len;
    let optional_assignment = tail[len..]
        .strip_prefix("[=")
        .and_then(|suffix| suffix.split_once(']'))
        .is_some_and(|(value, rest)| {
            !value.is_empty()
                && rest
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_whitespace() || matches!(c, ',' | '|'))
        });
    if !is_option_name_body(body)
        || tail[len..].chars().next().is_some_and(|c| {
            !c.is_whitespace() && !matches!(c, '=' | ',' | '|') && !optional_assignment
        })
        || !view.permits_option_spelling(start..end, false)
        || (start..end).any(|offset| {
            view.style(offset).emphasis
                || view.is_parameter(offset)
                || view.reference_or_environment(offset)
        })
    {
        return None;
    }
    Some(SpecialOption {
        kind,
        start,
        end,
        body,
    })
}

impl SpecialOption<'_> {
    pub(super) fn record(self, names: &mut Vec<RecognizedName>) {
        let Self {
            kind,
            start,
            end,
            body,
        } = self;
        let body_start = end - body.len();
        match kind {
            Kind::Plus => names.push(RecognizedName::contiguous(&format!("+{body}"), start)),
            Kind::EitherSign => {
                for (sign, offset) in [('-', 1), ('+', 2)] {
                    names.push(RecognizedName {
                        name: format!("{sign}{body}"),
                        parts: vec![start + offset..start + offset + 1, body_start..end],
                    });
                }
            }
            Kind::OptionalNo => {
                for (prefix, include_no) in [("--", false), ("--no-", true)] {
                    let mut parts = Vec::with_capacity(3);
                    parts.push(start..start + 2);
                    if include_no {
                        parts.push(start + 3..start + 6);
                    }
                    parts.push(body_start..end);
                    names.push(RecognizedName {
                        name: format!("{prefix}{body}"),
                        parts,
                    });
                }
            }
        }
    }
}
