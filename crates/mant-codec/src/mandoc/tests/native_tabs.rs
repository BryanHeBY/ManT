use std::path::Path;

use super::{Block, Inline, inline_text, parse_manual_bytes};

const MAN: &str = ".TH TAB-WIDTH 1\n.SH DESCRIPTION\n";
const MDOC: &str = ".Dd October 13, 2026\n.Dt TAB-WIDTH 1\n.Os\n.Sh DESCRIPTION\n";
const EXPANDED: &str = "a       b       c";

fn parse(name: &str, source: &str) -> mant_ir::Document {
    parse_manual_bytes(
        Path::new(&format!("native-tabs-{name}.1")),
        source.as_bytes(),
    )
    .unwrap()
}

#[test]
fn man_filled_and_code_words_keep_emitted_tab_widths() {
    // CVS term.c::term_field() advances to .ta's resolved stops before
    // printing each following graph. Both exact sources ran ASCII and UTF-8.
    for (name, word) in [("filled", "a\tb\tc"), ("code", "\\f(CWa\tb\tc\\fP")] {
        let document = parse(name, &format!("{MAN}.ta 8n 16n\n{word}\n"));
        let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
            panic!("{name}: expected one paragraph");
        };
        assert_eq!(inline_text(children), EXPANDED, "{name}");
        if name == "code" {
            assert!(
                children
                    .iter()
                    .any(|child| { matches!(child, Inline::Code { value } if value == EXPANDED) })
            );
        }
    }
}

#[test]
fn man_and_mdoc_literal_owners_keep_emitted_tab_widths() {
    // CVS man_term.c and mdoc_term.c both flush NODE_NOFILL rows through
    // term_field(). The literal Bd default is replaced by the inner .ta.
    for (name, header, open, close) in [
        ("nf", MAN, ".nf", ".fi"),
        ("ex", MAN, ".EX", ".EE"),
        ("bd-literal", MDOC, ".Bd -literal", ".Ed"),
    ] {
        let document = parse(
            name,
            &format!("{header}{open}\n.ta 8n 16n\na\tb\tc\n{close}\n"),
        );
        let [Block::Preformatted { children, .. }] = document.sections[0].blocks.as_slice() else {
            panic!("{name}: expected one literal owner");
        };
        assert_eq!(inline_text(children), EXPANDED, "{name}");
    }
}

#[test]
fn tp_filled_body_uses_its_own_tab_origin_after_br() {
    // CVS roff_term_pre_br() uses term_newln(), which clears taboff after
    // the TP head's flush (man_term.c::post_TP()).
    let document = parse("tp", &format!("{MAN}.TP\nTag\n.br\n.ta 8n 16n\na\tb\tc\n"));
    let [Block::DefinitionList { items, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one definition list");
    };
    assert_eq!(inline_text(&items[0].terms[0]), "Tag");
    let [Block::Paragraph { children, .. }] = items[0].description.as_slice() else {
        panic!("expected one filled definition body");
    };
    assert_eq!(inline_text(children), EXPANDED);
}

#[test]
fn plain_flush_uses_live_tab_stops_and_source_line_reference() {
    // CVS roff_term_pre_ta() configures the pending text without flushing.
    // The second source line's TABREF resets term_field()'s tab origin.
    let document = parse("tabref", &format!("{MAN}xx\na\tb\tc\n.ta 5n +6n\n"));
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one paragraph");
    };
    assert_eq!(inline_text(children), "xx a    b     c");
}

#[test]
fn plain_flush_projects_tab_advances_on_both_sides_of_a_native_pass_cut() {
    // CVS term_flushln() advances taboff by vbr plus one EN after the
    // first pass and then skips the break space before printing the second.
    let document = parse("pass-cut", &format!("{MAN}.ta 5n +6n\na\tb\\p c\td\n"));
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one paragraph");
    };
    assert_eq!(inline_text(children), "a    b\nc   d");
}

#[test]
fn plain_flush_distinguishes_zero_width_tabs_from_unemitted_literal_tabs() {
    // CVS term_tab_next() returns the current column after the last stop.
    let document = parse("zero-width", &format!("{MAN}.ta 1n\na\tb\n"));
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one paragraph");
    };
    assert_eq!(inline_text(children), "ab");

    // CVS term_field() never releases the TAB before NBRZW. The accepted
    // literal row retains its source spelling when no advance was emitted.
    let document = parse(
        "unemitted",
        &format!("{MAN}.nf\n.ta 8n 16n\nA\n\t\\&\nB\n.fi\n"),
    );
    let [Block::Preformatted { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one literal owner");
    };
    assert_eq!(inline_text(children), "A\n\t\nB");
}

#[test]
fn numbered_tabs_advance_without_triggering_a_pending_word_end_break() {
    // CVS term_word() encodes \N'9' as a TAB. term_fill() defers the
    // pending \p until an ordinary blank and term_field() emits the TAB.
    let document = parse(
        "numbered-filled",
        ".Dd September 12, 2026\n.Dt PROBE 1\n.Os\n.Sh DESCRIPTION\n.No A\\pB\\N'9'C\n.No D\n",
    );
    let [Block::Paragraph { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one paragraph");
    };
    assert_eq!(inline_text(children), "AB   C\nD");

    let document = parse(
        "numbered-literal",
        ".TH PROBE 1\n.SH DESCRIPTION\n.nf\nPLAIN:A\\pB\\N'9'C\nNEXT\n.fi\n",
    );
    let [Block::Preformatted { children, .. }] = document.sections[0].blocks.as_slice() else {
        panic!("expected one literal owner");
    };
    assert_eq!(inline_text(children), "PLAIN:AB  C\nNEXT");
}
