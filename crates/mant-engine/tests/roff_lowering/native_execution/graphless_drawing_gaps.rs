//! Retained drawing cells between printed words.

use super::definition_row_regressions::{MDOC, definition, round_trip, rows};
use mant_ir::{Block, HeadBodyRelation, inline_plain_text};

struct GapCase {
    width: u8,
    retreat: i8,
    intervening: &'static str,
    gap: usize,
}

impl GapCase {
    fn input(&self) -> String {
        format!(
            ".No \"AX\\l'{}n '\" Ns No \"\\h'{}n'\"\n{}END",
            self.width, self.retreat, self.intervening,
        )
    }
}

#[test]
fn graphless_words_keep_the_retained_drawn_gap_in_prose_and_tag_heads() {
    // term_word() writes entry SP before each operand (term.c:573–589).
    // HLINE writes the specified number of ordinary spaces (720–772).
    // After the retreat, SP advances over the old cell without overwriting
    // it (860–872, 901–929). term_field() prints the surviving blanks only
    // when END prints (389–427). The last cases overwrite or skip the gap.
    for case in [
        GapCase {
            width: 2,
            retreat: 0,
            intervening: ".No \"\\&\"\n",
            gap: 4,
        },
        GapCase {
            width: 2,
            retreat: -1,
            intervening: ".No \"\\&\"\n",
            gap: 3,
        },
        GapCase {
            width: 2,
            retreat: -2,
            intervening: ".No \"\"\n.No \"\"\n",
            gap: 3,
        },
        GapCase {
            width: 2,
            retreat: -2,
            intervening: ".No \"\\&\"\n.No \"\\&\"\n",
            gap: 3,
        },
        GapCase {
            width: 4,
            retreat: -2,
            intervening: ".No \"\\&\"\n",
            gap: 4,
        },
        GapCase {
            width: 4,
            retreat: -4,
            intervening: ".No \"\\&\"\n.No \"\"\n.No \"\\&\"\n",
            gap: 4,
        },
        GapCase {
            width: 2,
            retreat: -3,
            intervening: ".No \"\\&\"\n",
            gap: 1,
        },
        GapCase {
            width: 2,
            retreat: -2,
            intervening: "",
            gap: 1,
        },
    ] {
        let input = case.input();
        let expected = format!("AX{}END", " ".repeat(case.gap));
        let source = format!("{MDOC}{input}\n.Sh NEXT\n.No END\n");
        let query = round_trip(&source);
        let [Block::Paragraph { children, .. }] = query.document.as_ref().unwrap().sections[1]
            .blocks
            .as_slice()
        else {
            panic!("expected one paragraph for {source}");
        };
        assert_eq!(inline_plain_text(children), expected, "{source}");
        assert_eq!(
            rows(&mant_render::render_query_man(&query)),
            [expected.as_str()],
            "{source}"
        );

        let source = format!(
            "{MDOC}.Bl -tag -width 20n -compact\n.It Xo\n{input}\n.Xc\n.No BODY\n.El\n.Sh NEXT\n.No END\n"
        );
        let query = round_trip(&source);
        let item = definition(&query);
        assert_eq!(
            item.head_body_relation,
            HeadBodyRelation::separated(),
            "{source}"
        );
        assert_eq!(inline_plain_text(&item.terms[0]), expected, "{source}");
        let expected_row = format!("{expected}{}BODY", " ".repeat(22 - expected.len()));
        assert_eq!(
            rows(&mant_render::render_query_man(&query)),
            [expected_row.as_str()],
            "{source}"
        );
    }
}

#[test]
fn a_retained_drawing_gap_cannot_cross_a_completed_row_or_an_overwrite() {
    // .br executes term_newln(). Its final field pass discards deferred
    // trailing blanks. Absolute HORIZ instead lets Q and END overwrite
    // the retained interval within the still-open row (term.c:678–718).
    let cases: [(&str, &[&str]); 2] = [
        (".No \"\\&\"\n.br\n", &["AX", "END"]),
        (".No \"\\&\"\n.No \"\\h'|0n'Q\"\n", &["QXEND"]),
    ];
    for (intervening, expected) in cases {
        let input = GapCase {
            width: 2,
            retreat: -1,
            intervening,
            gap: 0,
        }
        .input();
        let source = format!("{MDOC}{input}\n.Sh NEXT\n.No END\n");
        let query = round_trip(&source);
        assert_eq!(
            rows(&mant_render::render_query_man(&query)),
            expected,
            "{source}"
        );
    }
}
