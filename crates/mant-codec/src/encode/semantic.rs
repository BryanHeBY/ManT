//! Conservative semantic export: never infer relationships from shared heads.
#[cfg(feature = "markdown")]
use mant_ir::{
    Block, DefinitionItem, Document, DocumentReference, EntryFacts, EntryKind, EntryNameEvidence,
    NameCase, ParameterKind, ValueDomain,
    visit::{self, Visit},
};
#[cfg(not(feature = "markdown"))]
use mant_ir::{Document, EntryFacts, ValueDomain};

#[cfg(feature = "markdown")]
pub(super) fn supported(document: &Document, math: super::MarkdownMath) -> bool {
    struct Check(bool, super::MarkdownMath);
    impl<'a> Visit<'a> for Check {
        fn visit_definition_item(&mut self, item: &'a DefinitionItem) {
            self.0 &= item.entry.is_none();
            visit::walk_definition_item(self, item);
        }
        fn visit_block(&mut self, block: &'a Block) {
            if matches!(block, Block::Equation { .. }) && self.1 != super::MarkdownMath::Readable {
                self.0 = false;
            }
            if let Block::List { kind, items, .. } = block
                && let Some(first) = items.iter().find_map(|item| item.entry.as_ref())
            {
                // Explicit numeric labels in the portable fallback occupy
                // the leading code slot required by the entry grammar.
                self.0 &= kind
                    .ordinal(0)
                    .is_none_or(|start| start <= super::MAX_MARKDOWN_ORDINAL)
                    && crate::markdown::export_attached_policy(items).is_some()
                    && items.iter().all(|item| {
                        item.entry.as_ref().is_some_and(|facts| {
                            facts.kind == first.kind
                                && facts.case == first.case
                                && !facts.name_bindings.is_empty()
                                && facts
                                    .name_bindings
                                    .iter()
                                    .all(|b| b.evidence == EntryNameEvidence::Declared)
                                && matches!(item.blocks.first(), Some(Block::Paragraph { layout, .. })
                                    if layout.spacing_before_lines == 0)
                                && crate::markdown::export_entry_metadata(facts).is_some()
                                && facts
                                    .value_domain
                                    .as_ref()
                                    .is_none_or(|v| domain(v).is_some())
                        })
                    });
            }
            visit::walk_block(self, block);
        }
        fn visit_inline(&mut self, inline: &'a mant_ir::Inline) {
            if matches!(inline, mant_ir::Inline::Equation { .. })
                && self.1 != super::MarkdownMath::Readable
            {
                self.0 = false;
            }
            visit::walk_inline(self, inline);
        }
    }
    let mut check = Check(
        mant_ir::validate_document(document).is_empty()
            && mant_ir::semantics_complete(&document.diagnostics),
        math,
    );
    check.visit_document(document);
    check.0
}

#[cfg(not(feature = "markdown"))]
pub(super) fn supported(_document: &Document, _math: super::MarkdownMath) -> bool {
    false
}

#[cfg(feature = "markdown")]
pub(super) fn declaration(facts: &EntryFacts, items: &[mant_ir::ListItem]) -> String {
    format!(
        "<!-- mant:entries role={} case={}{} -->",
        role(facts.kind),
        match facts.case {
            NameCase::Sensitive => "sensitive",
            NameCase::Insensitive => "insensitive",
        },
        crate::markdown::export_attached_policy(items).expect("supported semantic export list")
    )
}

#[cfg(not(feature = "markdown"))]
pub(super) fn declaration(_facts: &EntryFacts, _items: &[mant_ir::ListItem]) -> String {
    unreachable!("semantic export is disabled without the 'markdown' feature")
}

#[cfg(feature = "markdown")]
pub(super) fn metadata(facts: &EntryFacts) -> String {
    crate::markdown::export_entry_metadata(facts).expect("supported semantic export metadata")
}

#[cfg(not(feature = "markdown"))]
pub(super) fn metadata(_facts: &EntryFacts) -> String {
    unreachable!("semantic export is disabled without the 'markdown' feature")
}

#[cfg(feature = "markdown")]
pub(super) fn domain(value: &ValueDomain) -> Option<String> {
    let fields = match value {
        ValueDomain::Choices { exhaustive } => format!(
            "choices={}",
            if *exhaustive { "exhaustive" } else { "open" }
        ),
        ValueDomain::EntrySet {
            reference,
            entry_kinds,
            ..
        } => {
            let target = match reference {
                DocumentReference::Document {
                    name,
                    fragment: None,
                } => mant_ir::LinkTarget::Document {
                    name: name.clone(),
                    fragment: None,
                }
                .to_uri()?,
                DocumentReference::Manual {
                    name,
                    manual_section: Some(section),
                } if !name.contains(char::is_whitespace) => format!("manual/{section}/{name}"),
                _ => return None,
            };
            format!(
                "entries={target} roles={}",
                entry_kinds
                    .iter()
                    .map(|kind| match kind {
                        EntryKind::Command => "command",
                        EntryKind::Parameter {
                            parameter_kind: ParameterKind::Option,
                        } => "option",
                        EntryKind::Parameter {
                            parameter_kind: ParameterKind::Marker,
                        } => "marker",
                        EntryKind::Parameter {
                            parameter_kind: ParameterKind::Operand,
                        } => "operand",
                        EntryKind::ConfigurationKey => "configuration-key",
                        EntryKind::EnvironmentVariable => "environment-variable",
                        EntryKind::Variable => "variable",
                        EntryKind::Value => "value",
                        EntryKind::Term => "term",
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            )
        }
    };
    Some(format!("<!-- mant:domain {fields} -->"))
}

#[cfg(not(feature = "markdown"))]
pub(super) fn domain(_value: &ValueDomain) -> Option<String> {
    None
}

#[cfg(feature = "markdown")]
fn role(role: EntryKind) -> &'static str {
    match role {
        EntryKind::Parameter {
            parameter_kind: mant_ir::ParameterKind::Option,
        } => "option",
        EntryKind::Command => "command",
        EntryKind::Variable => "variable",
        EntryKind::EnvironmentVariable => "environment-variable",
        EntryKind::ConfigurationKey => "configuration-key",
        EntryKind::Parameter {
            parameter_kind: mant_ir::ParameterKind::Marker,
        } => "marker",
        EntryKind::Parameter {
            parameter_kind: mant_ir::ParameterKind::Operand,
        } => "operand",
        EntryKind::Value => "value",
        EntryKind::Term => "term",
    }
}
