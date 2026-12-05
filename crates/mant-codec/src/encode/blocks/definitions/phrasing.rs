//! Borrow projected owner roots into one phrasing context and group HEAD rows.
use super::super::super::MarkdownInlineProjection;
use super::super::super::inline::{link_destination, render_inline_block_refs};
use super::super::project_inline;
use crate::encode::math_markdown::RenderOptions;
use mant_ir::{DefinitionTerm, Inline, InlineContentRef};
use std::borrow::Cow;

pub(in crate::encode::blocks) struct InlineRoot<'a> {
    nodes: Cow<'a, [Inline]>,
    padding_source: Option<&'a [Inline]>,
    pub(in crate::encode::blocks) has_output: bool,
    pub(in crate::encode::blocks) open_row: bool,
    pub(in crate::encode::blocks) hard_rows: bool,
}

impl<'a> InlineRoot<'a> {
    pub(in crate::encode::blocks) fn project(
        content: InlineContentRef<'a>,
        locations: Option<&dyn MarkdownInlineProjection>,
        options: RenderOptions<'_>,
    ) -> Self {
        let nodes = project_inline(content.content, locations);
        let has_math = options.math.is_some() && has_math_syntax(&nodes);
        let has_output = has_math || has_body_scalar(&nodes);
        let open_row = mant_ir::last_visible_character(&nodes) == Some('\n');
        let hard_rows = has_output && !has_math && only_hard_rows(&nodes);
        Self {
            nodes,
            padding_source: None,
            has_output,
            open_row,
            hard_rows,
        }
    }

    fn omit_end_padding(&mut self) {
        let original = match &self.nodes {
            Cow::Borrowed(nodes) => Some(*nodes),
            Cow::Owned(_) => None,
        };
        mant_ir::geometry::omit_term_end_padding(&mut self.nodes);
        if matches!(self.nodes, Cow::Owned(_)) {
            self.padding_source = original;
        }
    }

    fn append_nodes<'root>(
        &'root self,
        output: &mut Vec<&'root Inline>,
        options: RenderOptions<'_>,
    ) {
        if self.has_output {
            output.extend(self.nodes.iter());
        } else {
            append_destinations(&self.nodes, output, options);
        }
    }
}

fn append_destinations<'a>(
    nodes: &'a [Inline],
    output: &mut Vec<&'a Inline>,
    options: RenderOptions<'_>,
) {
    for node in nodes {
        match node {
            Inline::Anchor { .. } => output.push(node),
            Inline::Link {
                target, children, ..
            } => {
                if link_destination(target, options, false).is_some() {
                    output.push(node);
                } else {
                    // This standalone root owns no body scalars. A transparent
                    // wrapper contributes only its destinations to the stream.
                    append_destinations(children, output, options);
                }
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::ExternalLinkContinuation { children, .. } => {
                append_destinations(children, output, options);
            }
            Inline::Text { .. }
            | Inline::Code { .. }
            | Inline::Equation { .. }
            | Inline::LineBreak {} => {}
        }
    }
}

pub(in crate::encode::blocks) fn render_roots<'a>(
    roots: impl Iterator<Item = &'a InlineRoot<'a>>,
    options: RenderOptions<'_>,
) -> String {
    let mut nodes = Vec::new();
    let mut projections = Vec::new();
    for root in roots {
        root.append_nodes(&mut nodes, options);
        if let Some(original) = root.padding_source {
            projections.push((original, root.nodes.as_ref()));
        }
    }
    let render = || render_inline_block_refs(&nodes, options);
    match options.math {
        Some(math) => math.with_projected_expressions(projections.into_iter(), render),
        None => render(),
    }
}

// A math atom contributes semantic markup even when its readable projection
// owns no visible glyph. Do not give this property to anchors or empty text.
pub(super) fn has_math_syntax(nodes: &[Inline]) -> bool {
    nodes.iter().any(|node| match node {
        Inline::Equation { .. } => true,
        Inline::Strong { children }
        | Inline::Emphasis { children }
        | Inline::ExternalLinkContinuation { children, .. }
        | Inline::Link { children, .. } => has_math_syntax(children),
        _ => false,
    })
}

fn only_hard_rows(nodes: &[Inline]) -> bool {
    nodes.iter().all(|node| match node {
        Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
            value.chars().all(|character| character == '\n')
        }
        Inline::Strong { children }
        | Inline::Emphasis { children }
        | Inline::ExternalLinkContinuation { children, .. }
        | Inline::Link { children, .. } => only_hard_rows(children),
        Inline::LineBreak {} | Inline::Anchor { .. } => true,
    })
}

fn has_body_scalar(nodes: &[Inline]) -> bool {
    nodes.iter().any(|node| match node {
        Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
            !value.is_empty()
        }
        Inline::Strong { children }
        | Inline::Emphasis { children }
        | Inline::ExternalLinkContinuation { children, .. }
        | Inline::Link { children, .. } => has_body_scalar(children),
        Inline::LineBreak {} => true,
        Inline::Anchor { .. } => false,
    })
}

pub(super) struct DefinitionHead<'a> {
    pub(super) roots: Vec<InlineRoot<'a>>,
    pub(super) terms: Vec<(Vec<usize>, String)>,
    pub(super) has_output: bool,
}

impl<'a> DefinitionHead<'a> {
    pub(super) fn project(
        terms: &'a [DefinitionTerm],
        aligned_term: Option<usize>,
        options: RenderOptions<'_>,
        locations: Option<&dyn MarkdownInlineProjection>,
    ) -> Self {
        let roots = terms
            .iter()
            .enumerate()
            .map(|(index, term)| {
                let mut root = InlineRoot::project(term.inline_content(), locations, options);
                if aligned_term == Some(index) {
                    root.omit_end_padding();
                }
                root
            })
            .collect::<Vec<_>>();
        let has_output = roots.iter().any(|root| root.has_output);
        // Navigation stays on an adjacent real HEAD row, never a new row
        // selected solely because its Markdown syntax is nonempty.
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut pending = Vec::new();
        for (index, root) in roots.iter().enumerate() {
            if root.has_output {
                pending.push(index);
                groups.push(std::mem::take(&mut pending));
            } else if let Some(last) = groups.last_mut() {
                last.push(index);
            } else {
                pending.push(index);
            }
        }
        if !pending.is_empty() {
            groups.push(pending);
        }
        let terms = groups
            .into_iter()
            .filter_map(|mut indices| {
                // Every group has at most one physical root. Keep destination
                // roots before it so trailing navigation cannot occupy that
                // root's open hard tail. Move once per group, never per target.
                if let Some(position) = indices.iter().position(|&i| roots[i].has_output) {
                    let physical = indices.remove(position);
                    indices.push(physical);
                }
                let text = render_roots(indices.iter().map(|&index| &roots[index]), options);
                (!text.is_empty()).then_some((indices, text))
            })
            .collect();
        Self {
            roots,
            terms,
            has_output,
        }
    }
}
