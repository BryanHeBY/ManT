//! Shared LF normalization with sparse checkpoints back to original UTF-8 byte ranges.
use std::{borrow::Cow, ops::Range};

/// LF is the parser input spelling; sparse removed-byte checkpoints recover
/// original UTF-8 byte boundaries. A CRLF is one physical line, not two spaces
/// in a code span (`CommonMark` 0.31.2, characters-and-lines / code-spans).
pub(crate) struct LineEndings<'a> {
    pub(crate) text: Cow<'a, str>,
    removed: Vec<usize>,
}

impl<'a> LineEndings<'a> {
    pub(crate) fn new(source: &'a str) -> Self {
        if !source.contains('\r') {
            return Self {
                text: Cow::Borrowed(source),
                removed: Vec::new(),
            };
        }
        let mut text = String::with_capacity(source.len());
        let mut removed = Vec::new();
        let mut rest = source;
        while let Some(position) = rest.find('\r') {
            text.push_str(&rest[..position]);
            text.push('\n');
            rest = &rest[position + 1..];
            if let Some(next) = rest.strip_prefix('\n') {
                removed.push(text.len());
                rest = next;
            }
        }
        text.push_str(rest);
        Self {
            text: Cow::Owned(text),
            removed,
        }
    }

    #[cfg(feature = "markdown")]
    pub(crate) fn is_empty(&self) -> bool {
        self.removed.is_empty()
    }

    pub(crate) fn range(&self, range: Range<usize>) -> Range<usize> {
        let offset =
            |at: usize| at.saturating_add(self.removed.partition_point(|removed| *removed <= at));
        offset(range.start)..offset(range.end)
    }
}
