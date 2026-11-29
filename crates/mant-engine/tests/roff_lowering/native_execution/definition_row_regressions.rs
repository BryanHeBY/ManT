//! Physical rows at completed definition-head and run-in body boundaries.

use mant_ir::{Block, DefinitionBodyAlignment, DefinitionItem, HeadBodyRelation, ResolvedContent};

const MAN: &str = ".TH TEST 1\n.SH NAME\ntest \\- probe\n.SH DESCRIPTION\n";
pub(super) const MDOC: &str =
    ".Dd November 27, 2026\n.Dt TEST 1\n.Os\n.Sh NAME\n.Nm test\n.Nd probe\n.Sh DESCRIPTION\n";

pub(super) fn round_trip(source: &str) -> ResolvedContent {
    let query = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let json = mant_render::render_query_json(&query, false).unwrap();
    assert!(!json.contains("\\u0000mant:"), "{source}");
    let restored: mant_protocol::QueryBundle = serde_json::from_str(&json).unwrap();
    restored.into()
}

pub(super) fn rows(text: &str) -> Vec<&str> {
    text.split_once("DESCRIPTION\n")
        .unwrap()
        .1
        .split_once("\nNEXT\n")
        .unwrap()
        .0
        .trim_end_matches('\n')
        .split('\n')
        .collect()
}

pub(super) fn definition(content: &ResolvedContent) -> &DefinitionItem {
    let blocks = &content.document.as_ref().unwrap().sections[1].blocks;
    let [item] = blocks
        .iter()
        .find_map(|block| match block {
            Block::DefinitionList { items, .. } => Some(items.as_slice()),
            _ => None,
        })
        .expect("definition list in DESCRIPTION")
    else {
        panic!("expected one definition item");
    };
    item
}

#[test]
fn man_tags_keep_the_body_column_after_a_completed_head_row() {
    // man_term.c::pre_TP/pre_IP select NOBREAK without HANG for HEAD.
    // After an embedded \p, BODY can share the final fitting HEAD row at
    // mt->offset + len. term.c:250–253 closes an overrunning tail instead.
    let cases: [(&str, i32, HeadBodyRelation, &[&str]); 4] = [
        (
            ".TP 10\n.B \"A\\p\" B\nBODY",
            10,
            HeadBodyRelation::separated(),
            &["A", "B         BODY"],
        ),
        (
            ".IP \"A\\p B\" 10\nBODY",
            10,
            HeadBodyRelation::separated(),
            &["A", "B         BODY"],
        ),
        (
            ".TP 10\n.B B\nBODY",
            10,
            HeadBodyRelation::separated(),
            &["B         BODY"],
        ),
        (
            ".TP 3\n.B \"A\\p\" LONG\nBODY",
            3,
            HeadBodyRelation::Separate,
            &["A", "LONG", "   BODY"],
        ),
    ];
    for (body, indent, relation, expected) in cases {
        let source = format!("{MAN}{body}\n.SH NEXT\nEND\n");
        let query = round_trip(&source);
        let item = definition(&query);
        assert_eq!(item.head_body_relation, relation, "{source}");
        assert_eq!(
            item.layout.body_alignment,
            DefinitionBodyAlignment::Indented,
            "{source}"
        );
        assert_eq!(item.layout.body_indent_columns, indent, "{source}");
        assert_eq!(
            rows(&mant_render::render_query_man(&query)),
            expected,
            "{source}"
        );
    }
}

#[test]
fn only_the_hang_field_follows_the_end_of_a_restarted_head() {
    // mdoc_term.c::termp_it_pre sets HANG for -hang. An It with a BODY
    // under -tag instead closes an overrun restarted field (term.c:250–253).
    let cases: [(&str, HeadBodyRelation, DefinitionBodyAlignment, &[&str]); 2] = [
        (
            "hang",
            HeadBodyRelation::separated(),
            DefinitionBodyAlignment::AfterTerm,
            &["A", "          B BODY"],
        ),
        (
            "tag",
            HeadBodyRelation::Separate,
            DefinitionBodyAlignment::Indented,
            &["A", "          B", "          BODY"],
        ),
    ];
    for (style, relation, alignment, expected) in cases {
        let source = format!(
            "{MDOC}.Bl -{style} -compact -width 8n\n.It Xo\n.No \"A\\p B\"\n.Xc\n.No BODY\n.El\n.Sh NEXT\n.No END\n"
        );
        let query = round_trip(&source);
        let item = definition(&query);
        assert_eq!(
            (item.head_body_relation, item.layout.body_alignment),
            (relation, alignment),
            "{source}",
        );
        assert_eq!(
            rows(&mant_render::render_query_man(&query)),
            expected,
            "{source}"
        );
    }
}

#[test]
fn closed_run_in_head_leaves_an_independent_invisible_body_row() {
    // roff_term.c::roff_term_pre_br closes the shared row before changing
    // flags. The no-fill source gate, another request, or the It BODY post
    // can then consume the new NBRZW cell (mdoc_term.c:314–317, 939–945).
    // Bare BACKAFTER and an empty operand after NOSPACE write no new row.
    let cases: [(&str, &str, &[&str]); 11] = [
        (".br\n.nf", ".No X\n", &["L", "A", "X", "R"]),
        (".br\n.nf", "", &["L", "A", "R"]),
        (".br\n.nf", ".No \"\\z\"\n", &["L", "A", "R"]),
        (".br\n.nf", ".No \"\"\n", &["L", "A", "R"]),
        (".br", ".No \"\\&\"\n", &["L", "A", "", "R"]),
        (".nf", ".No \"\\&\"\n", &["L", "A", "", "R"]),
        (".br\n.nf", ".No \"\\&\"\n", &["L", "A", "", "R"]),
        (".br\n.nf", ".No \"\\&\"\n.br\n.br\n", &["L", "A", "", "R"]),
        (".br\n.nf", ".No \"\\&\"\n.fi\n", &["L", "A", "", "R"]),
        (
            ".br\n.nf",
            ".No \"\\&\"\n.No X\n",
            &["L", "A", "", "X", "R"],
        ),
        (
            ".br\n.nf",
            ".No \"\\&\\c\"\n.br\n.No X\n",
            &["L", "A", "", "X", "R"],
        ),
    ];
    for style in ["diag", "inset"] {
        for (request, body, expected) in cases {
            let source = format!(
                "{MDOC}L\n.Bl -{style} -compact\n.It A\n{request}\n{body}.El\n.fi\nR\n.Sh NEXT\n.No END\n"
            );
            let query = round_trip(&source);
            let item = definition(&query);
            assert_eq!(
                item.head_body_relation,
                HeadBodyRelation::Separate,
                "{source}"
            );
            if request == ".br\n.nf" && body == ".No \"\\&\"\n" {
                assert!(
                    item.description.iter().any(|block| matches!(
                        block,
                        Block::Preformatted { children, .. }
                            if mant_ir::geometry::has_literal_rows(children)
                                && mant_ir::inline_plain_text(children).is_empty()
                    )),
                    "{source}: completed no-fill BODY row: {item:#?}",
                );
            }
            let rendered = mant_render::render_query_man(&query);
            // The terminal devices can print the generated gap at the end
            // of A. Compare physical rows with trailing spaces ignored.
            let actual = rows(&rendered)
                .into_iter()
                .map(|row| row.trim_end_matches([' ', '\u{a0}']))
                .collect::<Vec<_>>();
            assert_eq!(actual, expected, "{source}");
        }
    }
}
