use super::{description_rows, json_string_roundtrip, verify_cases};
use mant_ir::{Block, ResolvedContent, inline_plain_text};

const MANUAL: &str = ".Dd November 29, 2026\n.Dt AUDIT 1\n.Os\n.Sh DESCRIPTION\n";
const END: &str = ".Sh ENDTEST\nDone.\n";

fn lower(source: &str) -> ResolvedContent {
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    json_string_roundtrip(&content)
}

fn assert_rows(source: &str, content: &ResolvedContent, expected: &[&str]) {
    let rendered = mant_render::render_query_man(content);
    // Compare all accepted rows and internal columns. Reading output
    // spells the generated run-in nonbreaking cells as ordinary spaces.
    let rows: Vec<_> = description_rows(&rendered, source)
        .into_iter()
        .map(|row| row.trim_matches([' ', '\u{a0}']).replace('\u{a0}', " "))
        .collect();
    assert_eq!(rows, expected, "{source}");
}

#[test]
fn pending_run_in_head_rows_accept_body_edits_before_flush() {
    // Native mdoc_term.c::termp_it_post leaves inset and diagonal HEAD
    // in the terminal buffer. term.c::term_word handles BODY's absolute
    // motion before term_flushln consumes a marked pass or drops its tail.
    const A: &str = r#".No "\h'|0n'A""#;
    const ABC: &str = r#".No "\h'|0n'ABC""#;
    verify_cases(
        [
            ("inset", r"Fl a\p Fl b", A, &["-a", "-b"][..]),
            ("inset", r"Fl a\p Fl b", ABC, &["ABCa", "-b"]),
            ("inset", r"Fl a\p Fl b", "ABC", &["-a", "-b ABC"]),
            ("inset", r"ONE \p TWO", A, &["ANE", ""]),
            ("inset", r"ONE \p TWO", ABC, &["ABC", ""]),
            ("inset", r"ONE \p TWO", "ABC", &["ONE", ""]),
            ("inset", r"中 \p Fl b", A, &["A", ""]),
            ("inset", r"中 \p Fl b", ABC, &["ABC -b"]),
            ("inset", r"中 \p Fl b", "ABC", &["中", ""]),
            ("diag", r"Fl a\p Fl b", ABC, &["ABCl a", "Fl b"]),
            ("diag", r"Fl a\p Fl b", "ABC", &["Fl a", "Fl b  ABC"]),
            ("diag", r"Fl a \p Fl b", ABC, &["ABCl a", ""]),
            ("diag", r"ONE \p TWO", A, &["ONE", ""]),
            ("diag", r"ONE \p TWO", ABC, &["ABCNE", ""]),
            ("diag", r"ONE \p TWO", "ABC", &["ONE", ""]),
            ("diag", r"中 \p Fl b", "ABC", &["中", ""]),
            ("tag", r"Fl a\p Fl b", ABC, &["-a", "-b", "ABC"]),
            ("hang", r"Fl a\p Fl b", ABC, &["-a", "-b ABC"]),
            ("ohang", r"ONE \p TWO", A, &["ONE", "", "A"]),
        ],
        |(_, head, _, _)| *head,
        |(style, head, body, rows)| {
            let source = format!("{MANUAL}.Bl -{style}\n.It {head}\n{body}\n.El\n{END}");
            assert_rows(&source, &lower(&source), rows);
        },
    );
}

#[test]
fn graphless_run_in_passes_survive_or_are_overwritten_before_flush() {
    // Each complete source ran pinned UTF-8 first. term.c::term_fill counts
    // NBRZW as graph, and the accepted pass ends a row even with no ink.
    // A BODY HORIZ can overwrite the still-buffered marker before that flush.
    for (head, body, expected) in [
        (r"\p\& Y", "BODY", &["", "Y Tail BODY"][..]),
        (r"\&\p Y", "BODY", &["", "Y Tail BODY"][..]),
        (r"X\p\& Y", "BODY", &["X", "Y Tail BODY"][..]),
        (r"\p\& Y", r#".No "\h'|0n'Q""#, &["Q Y Tail"][..]),
        (r"\&\p Y", r#".No "\h'|0n'Q""#, &["Q", "Y Tail"][..]),
    ] {
        let source = format!(
            "{MANUAL}.Bl -inset\n.It Xo\n.No \"{head}\"\n.No Tail\n.Xc\n{body}\n.El\n{END}"
        );
        assert_rows(&source, &lower(&source), expected);
    }
}

#[test]
fn wide_diagnostic_head_keeps_bold_slots_editable() {
    // preconv.c passes the wide character as one codepoint. term.c::encode1
    // writes its bold copy pair as raw slots, independent of display width.
    for (body, expected) in [("A", "中"), ("ABC", "ABC")] {
        let source =
            format!("{MANUAL}.Bl -diag\n.It 中 \\p Fl b\n.No \"\\h'|0n'{body}\"\n.El\n{END}");
        assert_rows(&source, &lower(&source), &[expected, ""]);
    }
}

#[test]
fn empty_words_traverse_retained_motion_blanks() {
    // Native term.c::bufferc advances over existing blanks without
    // writing over them. term_field prints their columns with the next
    // graph, including ordinary entry blanks from later empty words.
    verify_cases(
        [
            (
                r#"A\h'2n'\h'-2n' "" B"#,
                "A  B",
                "A  B BODY",
                "A  B    BODY",
            ),
            (
                r#"A\h'1n'\h'-1n' "" "" B"#,
                "A   B",
                "A   B BODY",
                "A   B   BODY",
            ),
            (
                r#"A\h'1n'\h'-1n' "" "" "" B"#,
                "A    B",
                "A    B BODY",
                "A    B  BODY",
            ),
            (r"A\h'2n'\h'-2n' B", "A B", "A B BODY", "A B     BODY"),
            (r#"A "" "" B"#, "A   B", "A   B BODY", "A   B   BODY"),
            (r#"A\h'1n'\h'-1n' "" ,"#, "A ,", "A , BODY", "A ,     BODY"),
        ],
        |(head, ..)| *head,
        |(head, prose, inset, tag)| {
            let source = format!("{MANUAL}.No {head}\n{END}");
            assert_rows(&source, &lower(&source), &[prose]);
            for (style, expected) in [("inset", inset), ("tag", tag)] {
                let source = format!("{MANUAL}.Bl -{style}\n.It {head}\nBODY\n.El\n{END}");
                assert_rows(&source, &lower(&source), &[expected]);
            }
        },
    );
}

#[test]
fn separate_empty_words_traverse_retained_motion_blanks() {
    // Each No calls term_word() independently. Its automatic SP may
    // traverse the retained HORIZ slots, with no projected ink of its own.
    for (motion, empty_words, prose, inset, tag) in [
        (2, 1, "A  B", "A  B BODY", "A  B    BODY"),
        (1, 2, "A   B", "A   B BODY", "A   B   BODY"),
        (3, 3, "A    B", "A    B BODY", "A    B  BODY"),
        (2, 0, "A B", "A B BODY", "A B     BODY"),
    ] {
        let empty = ".No \"\"\n".repeat(empty_words);
        let head = format!(".No A\\h'{motion}n'\\h'-{motion}n'\n{empty}.No B\n");
        let source = format!("{MANUAL}{head}{END}");
        assert_rows(&source, &lower(&source), &[prose]);
        for (style, expected) in [("inset", inset), ("tag", tag)] {
            let source = format!("{MANUAL}.Bl -{style}\n.It Xo\n{head}.Xc\nBODY\n.El\n{END}");
            assert_rows(&source, &lower(&source), &[expected]);
        }
    }
}

#[test]
fn escaped_period_binds_only_to_an_operandless_flag() {
    // mdoc.c::mdoc_isdelim classifies . and \. as closing punctuation.
    // mdoc_macro.c::in_line can emit an empty Fl before either delimiter.
    for (head, form, names) in [
        ("Fl .", "-.", &["-."][..]),
        (r"Fl \.", "-.", &["-."][..]),
        (r"Fl a \.", "-a.", &["-a"][..]),
        (r"Fl \. \.", "-..", &["-."][..]),
    ] {
        let source = format!("{MANUAL}.Bl -inset\n.It {head}\nBODY\n.El\n{END}");
        let content = lower(&source);
        let [Block::DefinitionList { items, .. }] = content.document.as_ref().unwrap().sections[0]
            .blocks
            .as_slice()
        else {
            panic!("expected definition list in {source}");
        };
        let [item] = items.as_slice() else {
            panic!("expected one definition item in {source}");
        };
        assert_eq!(inline_plain_text(&item.terms[0].content), form);
        assert_eq!(item.entry.as_ref().unwrap().names, names, "{head}");
    }
}
