//! Exercises terminal lowering against the same real roff corpus as mant-engine.
//!
//! These tests intentionally avoid distribution-specific pixel snapshots.
//! They prove that large, structurally different manuals survive every common
//! terminal width while keeping all sidebar destinations addressable.
//! Small independently authored cases additionally constrain state and grid
//! boundaries that broad visible-character checks cannot prove.

use std::path::{Path, PathBuf};

use mant_ir::{Block, Document, Inline, ResolvedContent, Section};
use mant_protocol::{QueryInput, QueryRequest, QueryView, RequestSchema};
use mant_ui::DocumentView;
use ratatui::style::Modifier;

const REAL_MANUALS: &[&str] = &[
    "archlinux/clang.1.gz",
    "archlinux/gawk.1.zst",
    "archlinux/gcc.1.gz",
    "archlinux/git.1.gz",
    "archlinux/ls.1.gz",
    "archlinux/rsync.1.zst",
    "archlinux/sh.1p.gz",
    "archlinux/tar.1.gz",
    "debian/groff_man_style.7.gz",
    "debian/groff_me.7.gz",
    "debian/mt-gnu.1.gz",
    "debian/sh.1.gz",
    "fedora44/clang.1.zst",
    "fedora44/gcc.1.zst",
    "fedora44/git.1.zst",
    "fedora44/sh.1.zst",
    "fedora44/tar.1.zst",
];

fn fixture(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/roff/real")
        .join(relative)
}

fn project_file(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(relative)
}

fn view(relative: &str) -> DocumentView {
    let document =
        mant_loader::parse_manual_source(&fixture(relative)).expect("parse real fixture");
    DocumentView::new(&ResolvedContent {
        address: None,
        label: relative.to_owned(),
        document: Some(document),
        tldr: None,
    })
}

fn visible_characters(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace() && !character.is_control())
        .collect()
}

#[test]
fn inline_roff_continuations_use_block_coordinates_not_the_label_width() {
    let query = mant_loader::load_roff_bytes(include_bytes!(
        "../../../tests/fixtures/roff/inline-definition-continuations.1"
    ))
    .unwrap();
    let view = DocumentView::new(&query);
    for width in [40, 100] {
        let rendered = view.render(width);
        let owner_origin = rendered.search("--next-option")[0].start_column;
        for payload in [
            "INLINE_CONTINUATION.",
            "CODE_CONTINUATION",
            "SECOND_CONTINUATION.",
        ] {
            let found = rendered.search(payload);
            assert_eq!(found.len(), 1);
            let line = rendered.text.lines[found[0].row].to_string();
            assert_eq!(found[0].start_column, owner_origin + 4);
            assert_eq!(line.trim(), payload);
        }
    }
}

#[test]
fn compact_ctfdiff_exit_status_displays_start_below_their_labels() {
    let view = view("definition-displays/illumos-ctfdiff.1");
    for width in [30, 80] {
        let rendered = view.render(width);
        let first = rendered.search("Execution completed");
        assert_eq!(first.len(), 2);
        let invalid = rendered.search("Invalid command");
        let fatal = rendered.search("A fatal error");
        assert_eq!(invalid.len(), 1);
        assert_eq!(fatal.len(), 1);
        for (label, hit) in ["0", "1", "2", "3"]
            .into_iter()
            .zip(first.iter().chain(&invalid).chain(&fatal))
        {
            let head = rendered.text.lines[hit.row - 1].to_string();
            assert_eq!(head.trim(), label);
            let head_origin = head.find(label).unwrap();
            assert_eq!(hit.start_column, head_origin + 6);
        }
    }
}

/// Independently authored state-boundary cases exercise native IR through
/// the terminal consumer; no reference executable or copied golden is needed.
#[test]
fn literal_scope_continuations_remain_searchable_after_terminal_wrapping() {
    let source = b".Dd September 7, 2026\n.Dt FLOW 1\n.Os\n.Sh DESCRIPTION\n.Bd -literal -offset left\nFIRST\\c\n.Bf -emphasis\nSECOND\\c\n.Ef\nTHIRD\n.Ed\n";
    let query = mant_loader::load_roff_bytes(source).unwrap();
    let view = DocumentView::new(&query);
    for width in [4, 16, 80] {
        let rendered = view.render(width);
        let found = rendered.search("FIRSTSECONDTHIRD");
        assert_eq!(found.len(), 1, "width={width}: {:?}", rendered.text);
        assert!(found[0].row < rendered.row_count);
        assert_eq!(rendered.search("FIRST SECOND").len(), 0);
        assert_eq!(rendered.search("SECOND THIRD").len(), 0);
    }
}

#[test]
fn empty_cells_and_span_owners_keep_payloads_in_every_terminal_width() {
    let query = mant_loader::load_roff_bytes(
        b".TH GRID 1\n.SH DESCRIPTION\n.TS\nl s l\nl l l.\nWIDE\tRIGHT\nLEFT\t\tEND\n.TE\nAFTER\n",
    )
    .unwrap();
    // Fixed CVS tbl_data.c::getdata skips the covered span column; the
    // pristine ASCII/UTF-8/tree run retains RIGHT/END in logical column 2.
    // CLI measures the whole grid, while portable Markdown remains compact.
    let plain = mant_render::render_query_text(&query);
    let rows = plain
        .lines()
        .filter(|row| row.contains("WIDE") || row.contains("LEFT"))
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 2);
    // A covered slot belongs to WIDE's complete region, so only the second
    // row has an independently empty middle cell. Pinned tbl_term.c skips
    // hspans without inserting a divider inside that owner. The exact input
    // was replayed again before updating these portable geometry assertions.
    assert_eq!(
        rows[0].split('|').map(str::trim).collect::<Vec<_>>(),
        ["WIDE", "RIGHT"]
    );
    assert_eq!(
        rows[1].split('|').map(str::trim).collect::<Vec<_>>(),
        ["LEFT", "", "END"]
    );
    assert_eq!(rows[0].find("RIGHT"), rows[1].find("END"));
    let markdown = mant_codec::encode::render_markdown(&query);
    assert!(markdown.contains("WIDE |  | RIGHT"), "{markdown}");
    assert!(markdown.contains("LEFT |  | END"), "{markdown}");
    let readback = mant_loader::load_markdown_text(&markdown, None).unwrap();
    let readback = mant_render::render_query_text(&readback);
    assert!(readback.contains("WIDE |  | RIGHT"), "{readback}");
    assert!(readback.contains("LEFT |  | END"), "{readback}");
    let view = DocumentView::new(&query);
    for width in [5, 24, 80] {
        let rendered = view.render(width);
        for token in ["WIDE", "RIGHT", "LEFT", "END", "AFTER"] {
            assert_eq!(
                rendered.search(token).len(),
                1,
                "width={width}, {token}: {:?}",
                rendered.text
            );
        }
        assert!(rendered.search("AFTER")[0].row > rendered.search("END")[0].row);
    }
}

#[derive(Debug)]
struct ExpectedFragment {
    value: String,
    independent: bool,
}

#[test]
fn real_manuals_render_at_narrow_and_wide_terminal_widths() {
    for &relative in REAL_MANUALS {
        let view = view(relative);
        assert!(
            !view.navigation().is_empty(),
            "{relative} has no navigation"
        );
        if relative == "archlinux/gcc.1.gz" {
            assert!(
                view.navigation()
                    .iter()
                    .all(|node| node.kind != mant_ui::NavKind::ReferenceNotice),
                "owner association must reuse the index without exhausting GCC's reference budget"
            );
        }

        for width in [32, 80, 132] {
            let rendered = view.render(width);
            assert!(
                rendered.row_count >= view.section_count(),
                "{relative} lost content at width {width}"
            );
            for item in view.navigation() {
                if item.kind == mant_ui::NavKind::ReferenceNotice {
                    // Budget disclosure is chrome, not manufactured document
                    // content or a navigable source coordinate.
                    assert_eq!(item.target_id, "");
                    assert!(rendered.anchor_row(&item.target_id).is_none());
                    continue;
                }
                assert!(
                    rendered.anchor_row(&item.target_id).is_some(),
                    "{relative} lost anchor {} for navigation {} at width {width}",
                    item.target_id,
                    item.id
                );
            }
            if let Some((row, character)) =
                rendered
                    .text
                    .lines
                    .iter()
                    .enumerate()
                    .find_map(|(row, line)| {
                        line.to_string()
                            .chars()
                            .find(|character| character.is_control())
                            .map(|character| (row, character))
                    })
            {
                panic!(
                    "{relative} emitted control U+{:04X} on row {row} at width {width}",
                    u32::from(character)
                );
            }
        }
    }
}

#[test]
fn semantic_definition_anchors_survive_real_tar_lowering() {
    let document = mant_loader::parse_manual_source(&fixture("fedora44/tar.1.zst"))
        .expect("parse Fedora tar fixture");
    let acls_id = document
        .sections
        .iter()
        .flat_map(section_definitions)
        .find_map(|identity| {
            identity
                .names
                .iter()
                .any(|name| name == "--acls")
                .then(|| identity.id.clone())
        })
        .expect("tar --acls identity");
    let view = DocumentView::new(&ResolvedContent {
        address: None,
        label: "tar".to_owned(),
        document: Some(document),
        tldr: None,
    });

    for width in [32, 80, 132] {
        let rendered = view.render(width);
        assert!(rendered.anchor_row(&acls_id).is_some());
        assert!(
            !rendered.search("--acls").is_empty(),
            "tar --acls is visible but not searchable at width {width}"
        );
    }
}

#[test]
fn generated_git_presentation_requests_never_reach_terminal_text() {
    for relative in ["archlinux/git.1.gz", "fedora44/git.1.zst"] {
        let rendered = view(relative).render(132);
        let output = rendered
            .text
            .lines
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");

        assert!(output.contains("The Git User’s Manual[1]"), "{relative}");
        assert!(!output.contains("m[blue]"), "{relative}: {output}");
        assert!(!output.contains("s-2[1]s+2"), "{relative}: {output}");
    }
}

#[test]
fn generated_git_option_descriptions_follow_their_terms_without_a_blank_row() {
    for relative in ["archlinux/git.1.gz", "fedora44/git.1.zst"] {
        let rendered = view(relative).render(132);
        let rows = rendered
            .text
            .lines
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>();
        let version = rows
            .iter()
            .position(|row| row.trim() == "-v, --version")
            .unwrap_or_else(|| panic!("{relative}: visible version term"));
        assert!(
            rows.get(version + 1)
                .is_some_and(|row| row.trim_start().starts_with("Prints the Git suite version")),
            "{relative}: option description must immediately follow its term: {rows:?}",
        );
    }
}

#[test]
fn real_git_command_references_are_visibly_clickable() {
    let rendered = view("archlinux/git.1.gz").render(132);

    let line = rendered
        .text
        .lines
        .iter()
        .find(|line| line.to_string().contains("git-add(1)"))
        .expect("visible git-add(1) reference");
    let text = line.to_string();
    let start = text[..text.find("git-add(1)").unwrap()].chars().count();
    // Semantic naming can split git-add and its (1) suffix into differently
    // colored spans. Every displayed character still needs the link affordance.
    for (_, style) in line
        .spans
        .iter()
        .flat_map(|span| span.content.chars().map(move |ch| (ch, span.style)))
        .skip(start)
        .take("git-add(1)".len())
    {
        assert!(style.add_modifier.contains(Modifier::UNDERLINED));
    }
}

#[test]
fn real_manual_lowering_preserves_every_substantial_text_fragment() {
    for &relative in REAL_MANUALS {
        let document =
            mant_loader::parse_manual_source(&fixture(relative)).expect("parse real fixture");
        let mut fragments = Vec::new();
        collect_document_fragments(&document, &mut fragments);
        let view = DocumentView::new(&ResolvedContent {
            address: None,
            label: relative.to_owned(),
            document: Some(document),
            tldr: None,
        });

        for width in [32, 80, 132] {
            let rendered = view.render(width);
            let output = visible_characters(
                &rendered
                    .text
                    .lines
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join("\n"),
            );
            let mut cursor = 0;
            for fragment in &fragments {
                let expected = visible_characters(&fragment.value);
                if expected.chars().count() < 4 {
                    continue;
                }
                if fragment.independent {
                    let query = fragment
                        .value
                        .split_whitespace()
                        .collect::<Vec<_>>()
                        .join(" ");
                    assert!(
                        !rendered.search(&query).is_empty(),
                        "{relative} lost independently wrapped table fragment {:?} at width {width}; word hits: {:?}",
                        fragment.value,
                        query
                            .split_whitespace()
                            .map(|word| (word, rendered.search(word).len()))
                            .collect::<Vec<_>>()
                    );
                    continue;
                }
                let Some(relative_position) = output[cursor..].find(&expected) else {
                    panic!(
                        "{relative} lost or reordered fragment {:?} at width {width}",
                        fragment.value
                    );
                };
                cursor += relative_position + expected.len();
            }
        }
    }
}

#[test]
fn self_hosted_markdown_manuals_use_the_same_terminal_pipeline() {
    for relative in ["docs/manuals/mant.md"] {
        let path = project_file(relative);
        let bundle = mant_engine::resolve_query(&QueryRequest {
            schema: RequestSchema::V0Dot14,
            input: QueryInput::File {
                path: path.to_string_lossy().into_owned(),
                format: mant_protocol::InputFormat::Markdown,
            },
            view: QueryView::Full {},
        })
        .expect("query self-hosted Markdown manual");
        assert!(bundle.tldr.is_some(), "{relative} has no embedded tldr");
        let view = DocumentView::new(&bundle);
        let tldr_nodes: Vec<_> = view
            .navigation()
            .iter()
            .filter(|node| node.kind == mant_ui::NavKind::Tldr)
            .collect();
        assert_eq!(tldr_nodes.len(), 1, "one semantic quick-reference panel");

        for width in [32, 80, 132] {
            let rendered = view.render(width);
            // The manual body may itself discuss a "TLDR quick reference".
            // Count the heading within the panel, not prose search hits.
            let body_start = view
                .navigation()
                .iter()
                .filter(|node| node.kind != mant_ui::NavKind::Tldr)
                .filter_map(|node| rendered.anchor_row(&node.target_id))
                .min()
                .expect("manual body follows the quick reference");
            assert_eq!(
                rendered
                    .search("TLDR QUICK REFERENCE")
                    .iter()
                    .filter(|hit| hit.row < body_start)
                    .count(),
                1,
            );
            assert!(
                !rendered.search("Synopsis").is_empty(),
                "{relative} lost its manual body at width {width}"
            );
            // The shipped synopsis is deliberately tagged `text`, not shell.
            // Tags must not disable language-neutral command/synopsis accents.
            let hit = &rendered.search("mant <SELECTOR> [OPTIONS]")[0];
            let row = &rendered.text.lines[hit.row];
            let delimiter = row
                .spans
                .iter()
                .find(|span| span.content == "<")
                .expect("visible placeholder delimiter");
            let value = row
                .spans
                .iter()
                .find(|span| span.content == "SELECTOR")
                .expect("visible placeholder value");
            assert_ne!(
                delimiter.style.fg, value.style.fg,
                "{relative}: width {width}"
            );
            let hit = &rendered.search("mant --document <SELECTOR>...")[0];
            let row = &rendered.text.lines[hit.row];
            let option = row
                .spans
                .iter()
                .find(|span| span.content.contains("--document"))
                .expect("visible synopsis option");
            let name = row
                .spans
                .iter()
                .find(|span| span.content == "mant")
                .expect("visible command name");
            assert_ne!(option.style.fg, name.style.fg, "{relative}: width {width}");
            for item in view.navigation() {
                assert!(
                    rendered.anchor_row(&item.target_id).is_some(),
                    "{relative} lost target {} at width {width}",
                    item.target_id
                );
            }
        }
    }
}

fn collect_document_fragments(document: &Document, output: &mut Vec<ExpectedFragment>) {
    if let Some(heading) = &document.heading {
        collect_inlines(&heading.content, output, false);
    }
    collect_blocks(&document.blocks, output, false);
    for section in &document.sections {
        collect_section_fragments(section, output);
    }
}

fn collect_section_fragments(section: &Section, output: &mut Vec<ExpectedFragment>) {
    collect_inlines(&section.heading.content, output, false);
    collect_blocks(&section.blocks, output, false);
    for child in &section.children {
        collect_section_fragments(child, output);
    }
}

fn collect_blocks(blocks: &[Block], output: &mut Vec<ExpectedFragment>, independent: bool) {
    for block in blocks {
        match block {
            Block::Paragraph { children, .. } | Block::Preformatted { children, .. } => {
                collect_inlines(children, output, independent);
            }
            Block::List { items, .. } => {
                for item in items {
                    collect_blocks(&item.blocks, output, independent);
                }
            }
            Block::DefinitionList { items, .. } => {
                for item in items {
                    for term in &item.terms {
                        collect_inlines(term, output, independent);
                    }
                    collect_blocks(&item.description, output, independent);
                }
            }
            Block::Table { rows, .. } => {
                for cell in rows.iter().flat_map(|row| &row.cells) {
                    collect_blocks(&cell.blocks, output, true);
                }
            }
            Block::Equation { value, .. } | Block::Unsupported { text: value, .. } => {
                output.push(ExpectedFragment {
                    value: value.clone(),
                    independent,
                });
            }
            Block::VerticalSpace { .. } | Block::ThematicBreak { .. } => {}
        }
    }
}

fn collect_inlines(inlines: &[Inline], output: &mut Vec<ExpectedFragment>, independent: bool) {
    for inline in inlines {
        match inline {
            Inline::Text { value } | Inline::Code { value } | Inline::Equation { value, .. } => {
                output.push(ExpectedFragment {
                    value: value.clone(),
                    independent,
                });
            }
            Inline::Strong { children }
            | Inline::Emphasis { children }
            | Inline::ExternalLinkContinuation { children, .. }
            | Inline::Link { children, .. } => {
                collect_inlines(children, output, independent);
            }
            Inline::Anchor { .. } | Inline::LineBreak { .. } => {}
        }
    }
}

fn section_definitions(section: &mant_ir::Section) -> Vec<&mant_ir::EntryFacts> {
    let mut definitions = Vec::new();
    collect_block_definitions(&section.blocks, &mut definitions);
    for child in &section.children {
        definitions.extend(section_definitions(child));
    }
    definitions
}

fn collect_block_definitions<'a>(
    blocks: &'a [mant_ir::Block],
    definitions: &mut Vec<&'a mant_ir::EntryFacts>,
) {
    for block in blocks {
        match block {
            mant_ir::Block::DefinitionList { items, .. } => {
                for item in items {
                    if let Some(identity) = &item.entry {
                        definitions.push(identity);
                    }
                    collect_block_definitions(&item.description, definitions);
                }
            }
            mant_ir::Block::List { items, .. } => {
                for item in items {
                    collect_block_definitions(&item.blocks, definitions);
                }
            }
            mant_ir::Block::Table { rows, .. } => {
                for cell in rows.iter().flat_map(|row| &row.cells) {
                    collect_block_definitions(&cell.blocks, definitions);
                }
            }
            mant_ir::Block::Paragraph { .. }
            | mant_ir::Block::Preformatted { .. }
            | mant_ir::Block::Equation { .. }
            | mant_ir::Block::VerticalSpace { .. }
            | mant_ir::Block::ThematicBreak { .. }
            | mant_ir::Block::Unsupported { .. } => {}
        }
    }
}
