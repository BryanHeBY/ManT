//! Identify definitions in explicit preparation, counting and allocation passes.
//! Source-neutral topology is stable before identities are allocated.

mod binding;
mod context;
#[cfg(feature = "roff")]
mod diagnostics;
mod evidence;
mod groups;
mod hanging_owner;
mod identity;
mod normalize;
#[cfg(feature = "roff")]
pub(crate) use normalize::normalize_definition_nesting;
mod preparation;
mod recognized;
mod syntax;

use context::DefinitionContext;
#[cfg(feature = "roff")]
pub(crate) use diagnostics::manual_discovery_diagnostics;
#[cfg(feature = "roff")]
pub(crate) use evidence::{CapturedHeadOperands, InlinePublication, NativeSubject};
pub(crate) use evidence::{NativeHeadEvidence, NativeHeadRole, NativeOperand, NativeOperandRole};
#[cfg(feature = "roff")]
pub(crate) use groups::mark_native_definition_owner;
pub(crate) use groups::{
    is_internal_definition_owner_marker, remove_native_definition_owner_markers,
    remove_native_definition_owner_markers_from_items,
};
#[cfg(feature = "roff")]
pub(crate) use identity::document_id_slug;
use identity::{document_anchor_ids, identify_item, identify_list_item};
use mant_ir::{Block, Section};
pub(crate) use recognized::RecognizedName;
use std::collections::{HashMap, HashSet};
pub(crate) use syntax::option_prefix;
#[cfg(any(feature = "markdown", test))]
pub(crate) use syntax::{
    environment_variable_alias, option_names_from_terms, option_occurrences_from_terms,
    slash_option_forms,
};
#[cfg(test)]
use syntax::{is_value_name, option_names};

/// Explicit operators that can join two independent typed native fields.
#[cfg(feature = "roff")]
pub(crate) fn is_native_field_operator(glyph: char) -> bool {
    matches!(glyph, '=' | ':' | '@')
}

/// Annotate recognizable definitions and deliver their navigation targets
/// together with diagnostics from the same recognition pass.
#[cfg(any(feature = "markdown", test))]
pub(crate) fn identify_definitions(
    blocks: &mut Vec<Block>,
    sections: &mut [Section],
    reserved_targets: &HashSet<String>,
    document_name: Option<&str>,
) -> DefinitionIdentification {
    identify_definitions_with_evidence(
        blocks,
        sections,
        reserved_targets,
        document_name,
        &NativeHeadEvidence::default(),
    )
}

pub(crate) struct DefinitionIdentification {
    pub(crate) diagnostics: Vec<mant_ir::Diagnostic>,
}

pub(crate) fn identify_definitions_with_evidence(
    blocks: &mut Vec<Block>,
    sections: &mut [Section],
    reserved_targets: &HashSet<String>,
    document_name: Option<&str>,
    evidence: &NativeHeadEvidence,
) -> DefinitionIdentification {
    let root_context = document_name.map_or(DefinitionContext::Generic, |name| {
        let name = name.to_ascii_lowercase();
        if name.ends_with("_config") || name.ends_with("-config") {
            DefinitionContext::ConfigurationKeys
        } else {
            DefinitionContext::Generic
        }
    });
    let prepared = preparation::prepare(blocks, sections, root_context, evidence);

    let used = document_anchor_ids(blocks, sections);
    let mut discovery = DefinitionDiscovery {
        used,
        reserved: reserved_targets,
        preferred_counts: &prepared.preferred_counts,
        plans: prepared.plans.into_iter(),
    };
    discovery.identify_blocks(blocks);
    discovery.identify_sections(sections);
    assert!(
        discovery.plans.next().is_none(),
        "all prepared owners were allocated"
    );
    // Native owner identities are parse-local lowering evidence. They must
    // never become addressable anchors, serialized fields, or rendered text.
    remove_native_definition_owner_markers(blocks, sections);
    DefinitionIdentification {
        diagnostics: prepared.diagnostics,
    }
}

struct DefinitionDiscovery<'a> {
    plans: std::vec::IntoIter<preparation::PreparedDefinition>,
    used: HashSet<String>,
    reserved: &'a HashSet<String>,
    preferred_counts: &'a HashMap<String, usize>,
}

impl DefinitionDiscovery<'_> {
    fn identify_sections(&mut self, sections: &mut [Section]) {
        for section in sections {
            self.identify_blocks(&mut section.blocks);
            self.identify_sections(&mut section.children);
        }
    }

    fn identify_blocks(&mut self, blocks: &mut [Block]) {
        for block in blocks {
            match block {
                Block::List { items, .. } => {
                    for item in items {
                        identify_list_item(
                            item,
                            &mut self.used,
                            self.reserved,
                            self.preferred_counts,
                        );
                        self.identify_blocks(&mut item.blocks);
                    }
                }
                Block::DefinitionList { items, .. } => {
                    for item in items {
                        let plan = self
                            .plans
                            .next()
                            .expect("every final definition was prepared")
                            .for_item(item);
                        identify_item(
                            item,
                            plan,
                            &mut self.used,
                            self.reserved,
                            self.preferred_counts,
                        );
                        self.identify_blocks(&mut item.description);
                    }
                }
                Block::Table { rows, .. } => {
                    for row in rows {
                        for cell in &mut row.cells {
                            self.identify_blocks(&mut cell.blocks);
                        }
                    }
                }
                Block::Paragraph { .. }
                | Block::Preformatted { .. }
                | Block::Equation { .. }
                | Block::VerticalSpace { .. }
                | Block::ThematicBreak { .. }
                | Block::Unsupported { .. } => {}
            }
        }
    }
}

#[cfg(test)]
mod tests;
