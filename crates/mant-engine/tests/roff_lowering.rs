//! End-to-end native lowering contracts across codec, query and rendering.
use std::{collections::HashSet, fmt::Write as _, fs, process};

use mant_ir::{
    Block, Inline, ListKind, ResolvedContent, SemanticIndex, SourceFormat, ValueDomain,
    visit::{self, Visit},
};

use mant_loader::parse_manual_bytes;

#[path = "support/semantic_read.rs"]
mod semantic_test_read;

#[path = "roff_lowering/source_sequences.rs"]
mod source_sequences;
#[path = "roff_lowering/word_spacing.rs"]
mod word_spacing;

#[path = "support/case_failures.rs"]
mod case_failures;
#[path = "support/json_roundtrip.rs"]
mod json_roundtrip;
#[path = "support/oracle_receipt.rs"]
mod oracle_receipt;

// Integration fixtures are read by the harness; product parsing uses public APIs.
fn parse_manual_source(
    path: &std::path::Path,
) -> Result<mant_ir::Document, Box<dyn std::error::Error>> {
    Ok(parse_manual_bytes(path, &fs::read(path)?)?)
}

#[path = "roff_lowering/acceptance_axes/mod.rs"]
mod acceptance_axes;
#[path = "roff_lowering/column_preferences.rs"]
mod column_preferences;
#[path = "roff_lowering/consumer_boundaries.rs"]
mod consumer_boundaries;
#[path = "roff_lowering/cvs_renderer_contracts.rs"]
mod cvs_renderer_contracts;
#[path = "roff_lowering/declaration_names.rs"]
mod declaration_names;
#[path = "roff_lowering/definition_consumers.rs"]
mod definition_consumers;
#[path = "roff_lowering/definition_handoff.rs"]
mod definition_handoff;
#[path = "roff_lowering/definition_relations.rs"]
mod definition_relations;
#[path = "roff_lowering/driver.rs"]
mod driver;
#[path = "roff_lowering/empty_word_columns.rs"]
mod empty_word_columns;
#[path = "roff_lowering/entry_forms.rs"]
mod entry_forms;
#[path = "roff_lowering/equation_execution.rs"]
mod equation_execution;
#[path = "roff_lowering/equation_json_depth.rs"]
mod equation_json_depth;
#[path = "roff_lowering/equation_quotes.rs"]
mod equation_quotes;
#[path = "roff_lowering/flow_controls.rs"]
mod flow_controls;
#[path = "roff_lowering/font_boundaries.rs"]
mod font_boundaries;
#[path = "roff_lowering/glyphs.rs"]
mod glyphs;
#[path = "roff_lowering/hanging_owners.rs"]
mod hanging_owners;
#[path = "roff_lowering/inline_boundaries.rs"]
mod inline_boundaries;
#[path = "roff_lowering/ip_operand_provenance.rs"]
mod ip_operand_provenance;
#[path = "roff_lowering/link_seams.rs"]
mod link_seams;
#[path = "roff_lowering/native_tabs.rs"]
mod native_tabs;
#[path = "roff_lowering/row_presentation.rs"]
mod row_presentation;
#[path = "roff_lowering/table_definitions.rs"]
mod table_definitions;

#[path = "roff_lowering/oracle_migrations.rs"]
mod oracle_migrations;

#[path = "roff_lowering/ordered_definition_heads.rs"]
mod ordered_definition_heads;

#[path = "roff_lowering/ordered_declaration_displays.rs"]
mod ordered_declaration_displays;

#[path = "roff_lowering/ordered_container_children.rs"]
mod ordered_container_children;

#[path = "roff_lowering/ordered_nested_definition_heads.rs"]
mod ordered_nested_definition_heads;

#[path = "roff_lowering/ordered_section_heads.rs"]
mod ordered_section_heads;

#[path = "roff_lowering/ordered_plain_list_children.rs"]
mod ordered_plain_list_children;

#[path = "roff_lowering/ordered_name_phases.rs"]
mod ordered_name_phases;

#[path = "roff_lowering/name_phase_matrix.rs"]
mod name_phase_matrix;

#[path = "roff_lowering/reference_scope_children.rs"]
mod reference_scope_children;

#[path = "roff_lowering/native_execution/mod.rs"]
mod native_execution;

#[path = "roff_lowering/native_active_run_in_head.rs"]
mod native_active_run_in_head;
#[path = "roff_lowering/native_field_lifecycle.rs"]
mod native_field_lifecycle;
#[path = "roff_lowering/native_fractional_margin.rs"]
mod native_fractional_margin;
#[path = "roff_lowering/native_input_limits.rs"]
mod native_input_limits;
#[path = "roff_lowering/native_nested_list_tabs.rs"]
mod native_nested_list_tabs;
#[path = "roff_lowering/native_page_offset.rs"]
mod native_page_offset;
#[path = "roff_lowering/native_tab_fields.rs"]
mod native_tab_fields;
#[path = "roff_lowering/native_text_cells.rs"]
mod native_text_cells;

#[path = "roff_lowering/native_sentence_words.rs"]
mod native_sentence_words;
#[path = "roff_lowering/tab_display_lifecycle.rs"]
mod tab_display_lifecycle;

#[path = "roff_lowering/macro_consumer_matrix/mod.rs"]
mod macro_consumer_matrix;
#[path = "roff_lowering/markdown_hard_rows.rs"]
mod markdown_hard_rows;

#[path = "roff_lowering/markdown_style_sequences.rs"]
mod markdown_style_sequences;
#[path = "roff_lowering/shared_execution_matrix.rs"]
mod shared_execution_matrix;
#[path = "roff_lowering/spacing_execution.rs"]
mod spacing_execution;
#[path = "roff_lowering/upstream_inline.rs"]
mod upstream_inline;
#[path = "roff_lowering/upstream_tables.rs"]
mod upstream_tables;

fn temporary_source(label: &str, source: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("mant-lower-{label}-{}.1", process::id()));
    fs::write(&path, source).expect("write temporary roff fixture");
    path
}

fn anchor_ids(document: &mant_ir::Document) -> Vec<String> {
    struct AnchorCollector(Vec<String>);

    impl<'ir> Visit<'ir> for AnchorCollector {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            if let Inline::Anchor { id, .. } = inline {
                self.0.push(id.to_string());
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut collector = AnchorCollector(Vec::new());
    collector.visit_document(document);
    collector.0
}

fn anchor_owner_lines(document: &mant_ir::Document) -> Vec<(String, u32)> {
    struct AnchorCollector(Vec<(String, u32)>);

    impl<'ir> Visit<'ir> for AnchorCollector {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            if let Inline::Anchor {
                id,
                owner_source: Some(source),
                ..
            } = inline
            {
                self.0.push((id.to_string(), source.line));
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut collector = AnchorCollector(Vec::new());
    collector.visit_document(document);
    collector.0
}

fn visible_document_text(document: &mant_ir::Document) -> String {
    struct TextCollector(String);

    impl<'ir> Visit<'ir> for TextCollector {
        fn visit_inline(&mut self, inline: &'ir Inline) {
            match inline {
                Inline::Text { value }
                | Inline::Code { value }
                | Inline::Equation { value, .. } => {
                    self.0.push_str(value);
                    self.0.push(' ');
                }
                Inline::LineBreak { .. } => self.0.push('\n'),
                Inline::Strong { .. }
                | Inline::Emphasis { .. }
                | Inline::ExternalLinkContinuation { .. }
                | Inline::Link { .. }
                | Inline::Anchor { .. } => {}
            }
            visit::walk_inline(self, inline);
        }
    }

    let mut collector = TextCollector(String::new());
    collector.visit_document(document);
    collector.0
}

fn inline_text(children: &[Inline]) -> String {
    children
        .iter()
        .map(|child| match child {
            Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
                value.clone()
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::ExternalLinkContinuation { children, .. }
            | Inline::Link { children, .. } => inline_text(children),
            Inline::Anchor { .. } => String::new(),
            Inline::LineBreak { .. } => "\n".to_owned(),
        })
        .collect()
}

#[path = "roff_lowering/definition_execution_rows.rs"]
mod definition_execution_rows;
#[path = "roff_lowering/definition_matrix.rs"]
mod definition_matrix;
#[path = "roff_lowering/entries/mod.rs"]
mod entries;
#[path = "roff_lowering/escape_matrix.rs"]
mod escape_matrix;
#[path = "roff_lowering/field_retirement_matrix.rs"]
mod field_retirement_matrix;
#[path = "roff_lowering/layout.rs"]
mod layout;
#[path = "roff_lowering/layout_geometry.rs"]
mod layout_geometry;
#[path = "roff_lowering/navigation.rs"]
mod navigation;
#[path = "roff_lowering/tables.rs"]
mod tables;

#[path = "roff_lowering/fd_macro_lifecycle.rs"]
mod fd_macro_lifecycle;

#[path = "roff_lowering/shared_execution_contracts.rs"]
mod shared_execution_contracts;

#[path = "roff_lowering/shared_execution_owners.rs"]
mod shared_execution_owners;

#[path = "roff_lowering/control_request_matrix.rs"]
mod control_request_matrix;
#[path = "roff_lowering/control_requests.rs"]
mod control_requests;

#[path = "roff_lowering/display_return.rs"]
mod display_return;

#[path = "roff_lowering/source_line_consumers.rs"]
mod source_line_consumers;
#[path = "roff_lowering/source_spacing.rs"]
mod source_spacing;

#[path = "roff_lowering/source_adjacency.rs"]
mod source_adjacency;
#[path = "roff_lowering/synopsis_execution.rs"]
mod synopsis_execution;

#[path = "roff_lowering/enclosure_operands.rs"]
mod enclosure_operands;

#[path = "roff_lowering/name_body_handoffs.rs"]
mod name_body_handoffs;
#[path = "roff_lowering/name_field_sessions.rs"]
mod name_field_sessions;

#[path = "roff_lowering/execution_scopes.rs"]
mod execution_scopes;
#[path = "roff_lowering/table_execution.rs"]
mod table_execution;

#[path = "roff_lowering/deferred_ownership.rs"]
mod deferred_ownership;

#[path = "roff_lowering/shared_source_lines.rs"]
mod shared_source_lines;

#[path = "roff_lowering/grouped_line_flush.rs"]
mod grouped_line_flush;

#[path = "roff_lowering/deferred_word_spaces.rs"]
mod deferred_word_spaces;

#[path = "roff_lowering/word_receipts.rs"]
mod word_receipts;
