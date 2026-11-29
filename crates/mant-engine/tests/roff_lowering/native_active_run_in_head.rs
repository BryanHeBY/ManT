//! A marked run-in HEAD stays writable until the native field flushes.

use mant_ir::ResolvedContent;

const REWIND: &str = "\\h'|0n'B C\n";
const ITALIC: &str = r#"No "\fIA\p ""#;
const DIAGONAL: &str = r#""A\p ""#;

fn source(style: &str, head: &str, body: &str) -> String {
    let description = if style == "diag" {
        "field execution review"
    } else {
        "field review"
    };
    format!(
        ".Dd November 26, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd {description}\n\
         .Sh DESCRIPTION\n.Bl -{style}\n.It {head}\n{body}.El\n.Sh ENDTEST\nDone.\n"
    )
}

fn description_rows(content: &ResolvedContent) -> Vec<String> {
    let rendered = mant_render::render_query_man(content);
    description(&rendered)
        .trim_end()
        .lines()
        .map(|row| row.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

fn description(rendered: &str) -> &str {
    rendered
        .split_once("DESCRIPTION\n")
        .unwrap()
        .1
        .split_once("\nENDTEST\n")
        .unwrap()
        .0
}

fn load(source: &str) -> ResolvedContent {
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    super::json_roundtrip::json_string_roundtrip(&content)
}

fn assert_exact_description(source: &str, expected: &str) {
    let content = load(source);
    for rendered in [
        mant_render::render_query_man(&content),
        mant_render::render_query_text(&content),
    ] {
        assert_eq!(
            description(&rendered).trim_end_matches('\n'),
            expected,
            "{source}"
        );
    }
}

#[test]
fn a_marked_run_in_head_consumes_only_the_skipped_word_spaces() {
    // term_flushln() consumes ordinary SP at the restart (term.c:205–207).
    // termp_it_pre() supplies one inset or two diagnostic NBSPs on BODY
    // entry (mdoc_term.c:757–772), projected here as reading spaces.
    for (style, head, expected) in [
        ("inset", r#"No "A\p" Fl b"#, "A\n-b BODY"),
        ("inset", r#"No "A\p " Fl b"#, "A\n-b BODY"),
        ("inset", r#"No "A\p   " Fl b"#, "A\n-b BODY"),
        (
            "inset",
            r#"No "A\p" Fl b No "C\p" Fl d"#,
            "A\n-b C\n-d BODY",
        ),
        ("diag", r#""A\p B""#, "A\nB  BODY"),
        ("diag", r#""A\p B\p C""#, "A\nB\nC  BODY"),
        ("inset", "No A Fl b", "A -b BODY"),
        ("diag", r#""A B""#, "A B  BODY"),
        ("diag", r#""A\p \ B""#, "A\n\u{a0}B  BODY"),
        ("inset", r#"No "A\p ""#, "A\n BODY"),
        ("diag", r#""A\p ""#, "A\n  BODY"),
    ] {
        assert_exact_description(&source(style, head, "BODY\n"), expected);
    }
}

#[test]
fn the_native_body_rewind_overwrites_the_first_bold_copy_until_a_real_break() {
    // term_word() handles HORIZ before termp_it_post() flushes BODY.
    // encode1() overwrites the first raw hyphen while the next BACKLINE
    // and its second hyphen survive (term.c:678–718, 903–929).
    let renderer = libmandoc_rs::Renderer::new(libmandoc_rs::RenderFormat::Utf8);
    let body = ".No \"A\\p\" B\n";
    let rewind = ".No \"\\h'|0n'X\"\n";
    for (next, device_rows, reading) in [
        (
            rewind.to_owned(),
            "     X\x08-a\x08a\u{a0}A\n     B",
            "-a A\nB",
        ),
        (String::new(), "     -\x08-a\x08a\u{a0}A\n     B", "-a A\nB"),
        (
            format!(".br\n{rewind}"),
            "     -\x08-a\x08a\u{a0}A\n     B\n     X",
            "-a A\nB\nX",
        ),
        (
            format!(".Pp\n{rewind}"),
            "     -\x08-a\x08a\u{a0}A\n     B\n\n     X",
            "-a A\nB\n\nX",
        ),
    ] {
        let source = source("inset", "Fl a", &format!("{body}{next}"));
        let output = renderer
            .render_bytes("probe.1", source.as_bytes())
            .unwrap()
            .output;
        assert!(
            output.contains(&format!("\n{device_rows}\n")),
            "{source}\n{output:?}"
        );
        assert_exact_description(&source, reading);
    }
}

#[test]
fn the_body_overstrike_keeps_the_head_option_and_body_in_the_same_api_entry() {
    use mant_ir::{Block, EntryOwner, inline_plain_text};
    use mant_protocol::{ContentSelector, EvidenceBasis, EvidenceClass, ExplanationQuery};

    let source = source("inset", "Fl a", ".No \"A\\p\" B\n.No \"\\h'|0n'X\"\n");
    let content = load(&source);
    let document = content.document.as_ref().unwrap();
    let [Block::DefinitionList { items, .. }] = document.sections[1].blocks.as_slice() else {
        panic!("expected the DESCRIPTION definition list");
    };
    let [item] = items.as_slice() else {
        panic!("expected a single definition item");
    };
    assert_eq!(inline_plain_text(&item.terms[0]), "-a");
    let [Block::Paragraph { children, .. }] = item.description.as_slice() else {
        panic!("expected a single BODY paragraph");
    };
    // The device's second hyphen covers X. It leaves the HEAD spelling
    // and the BODY's generated separator and hard row as visible content.
    assert_eq!(inline_plain_text(children), " A\nB");
    assert_eq!(
        EntryOwner::Definition(item).validated_names().unwrap(),
        ["-a"]
    );

    let explanation = mant_query::explain_query(
        &content,
        &ExplanationQuery {
            entry: "-a".into(),
            options: mant_protocol::ExplanationOptions::default(),
        },
    )
    .unwrap();
    assert_eq!(explanation.counts.direct_entry.total, 1);
    let evidence = explanation
        .evidence
        .iter()
        .find(|hit| hit.class == EvidenceClass::DirectEntry)
        .unwrap();
    assert!(
        evidence
            .bases
            .iter()
            .any(|basis| matches!(basis, EvidenceBasis::Name { .. }))
    );
    let selected =
        mant_query::select_excerpt(&content, &[ContentSelector::path(evidence.outline.path())])
            .unwrap();
    assert!(mant_render::render_excerpt_text(&selected).contains("-a A\nB"));
}

#[test]
fn a_body_rewind_can_replace_visible_ink_before_the_marker() {
    // For a plain HEAD glyph there is no second copy to cover X
    // (term.c:911–929). The following HEAD cells and BODY row survive.
    let source = source("inset", "No TAG", ".No \"A\\p\" B\n.No \"\\h'|0n'X\"\n");
    assert_exact_description(&source, "XAG A\nB");
}

#[test]
fn italic_inset_head_is_writable_after_a_marked_trailing_blank() {
    // termp_it_post leaves inset HEAD slots live. BODY pre appends NBSP,
    // then term_word's HORIZ revisits the field before term_fill reads the
    // marker (mdoc_term.c:757–772, 939–945 and term.c:659–660, 678–718).
    let source = source("inset", ITALIC, REWIND);
    assert_eq!(description_rows(&load(&source)), ["C"], "{source}");
}

#[test]
fn implicitly_bold_diagonal_head_is_writable_after_a_marked_trailing_blank() {
    // diag HEAD has no parsed child macros (mdoc_macro.c:1140–1142).
    // termp_it_pre supplies its font and appends two NBSPs on BODY entry.
    let source = source("diag", DIAGONAL, REWIND);
    assert_eq!(description_rows(&load(&source)), ["C"], "{source}");
}

#[test]
fn a_body_word_does_not_commit_the_live_head() {
    // term_word() can write B and then return to the same raw origin.
    // At BODY post, term_fill() reads the resulting slots (term.c:264–369).
    let source = source("diag", DIAGONAL, "B \\h'|0n'C D\n");
    assert_eq!(description_rows(&load(&source)), ["D", "B"], "{source}");
}

#[test]
fn a_real_break_flushes_the_marked_head_before_the_rewind() {
    // roff_term_pre_br calls term_newln. The accepted rows include the
    // separator-only row between the flushed HEAD and the rewound BODY.
    for (style, head) in [("inset", ITALIC), ("diag", DIAGONAL)] {
        let source = source(style, head, &format!(".br\n{REWIND}"));
        assert_eq!(
            description_rows(&load(&source)),
            ["A", "", "B C"],
            "{source}"
        );
    }
}

#[test]
fn unmarked_or_unpadded_head_still_accepts_the_rewind() {
    for (style, head) in [("inset", r#"No "\fIA\p""#), ("diag", r#""A ""#)] {
        let source = source(style, head, REWIND);
        assert_eq!(description_rows(&load(&source)), ["C"], "{source}");
    }
}

#[test]
fn the_marker_still_breaks_before_body_text_without_a_rewind() {
    for (style, head) in [("inset", ITALIC), ("diag", DIAGONAL)] {
        let source = source(style, head, "B C\n");
        assert_eq!(description_rows(&load(&source)), ["A", "B C"], "{source}");
    }
}

fn combined_inset(head: &str, body: &str) -> String {
    source("inset", head, body).replace(".Sh DESCRIPTION\n", ".Sh DESCRIPTION\n.ft BI\n")
}

#[test]
fn a_generated_separator_carries_its_backstep_into_the_live_body() {
    // encode() buffers the ordinary SP without consuming BACKAFTER.
    // BODY pre's generated U+00A0 consumes it in encode1(), leaving
    // BACKBEFORE for B. A later term_word() can still rewind before the
    // marker (term.c:659–660, 678–718, 903–969; mdoc_term.c:757–772).
    let body = "B\n.No \"\\h'|0n'C\" No D\n";
    for (head, first_row) in [
        (r#"No "J\fIA\fP\p\z ""#, "C_DA"),
        (r#"Em "J\fIA\fP\p\z ""#, "DA"),
        (r#"Sy "J\fIA\fP\p\z ""#, "DA"),
    ] {
        let source = combined_inset(head, body);
        assert_eq!(
            description_rows(&load(&source)),
            [first_row, "B"],
            "{source}"
        );
    }
}

#[test]
fn other_body_words_keep_the_separator_backstep_editable() {
    // An empty .No can add an automatic SP and a raw text node can
    // execute HORIZ before BODY post flushes the field (term.c:573–582,
    // 678–718; mdoc_term.c:939–945).
    let body = "B\n.No \"\"\n\\h'|0n'C D\n";
    for (head, row) in [
        (r#"No "J\fIA\fP\p\z ""#, "C B"),
        (r#"Em "J\fIA\fP\p\z ""#, "CAB"),
        (r#"Sy "J\fIA\fP\p\z ""#, "CAB"),
    ] {
        let source = combined_inset(head, body);
        assert_eq!(description_rows(&load(&source)), [row], "{source}");
    }
}

#[test]
fn generated_separator_controls_keep_their_accepted_rows() {
    let without_arm = combined_inset(r#"No "J\fIA\fP\p ""#, "B\n.No \"\\h'|0n'C\" No D\n");
    assert_eq!(
        description_rows(&load(&without_arm)),
        ["C_DA", "B"],
        "{without_arm}"
    );

    // A real .br retires the field before the later rewind.
    let flushed = combined_inset(r#"No "J\fIA\fP\p\z ""#, "B\n.br\n.No \"\\h'|0n'C\" No D\n");
    assert_eq!(
        description_rows(&load(&flushed)),
        ["JA", "B", "C D"],
        "{flushed}"
    );
}

#[test]
fn a_marked_successor_replays_both_live_retreats() {
    // The devices differ on wrapping, but on both the Z consumes the
    // preceding write position and the former J does not survive.
    let head = r#"Em "C\p J" No "\h'-5n'\z""#;
    for marker in [r"\p\z", r"\p\p\z"] {
        let source = source("inset", head, &format!(".No \"{marker}\" Ns No \"\\pZ\"\n"));
        let painted: String = description_rows(&load(&source))
            .iter()
            .flat_map(|row| row.chars())
            .filter(|ch| !ch.is_whitespace())
            .collect();
        assert_eq!(painted, "CZ", "{source}");
    }
}

fn before_definition(control: &str, head: &str, body: &str) -> String {
    source("inset", head, body).replacen(".Bl -inset\n", &format!("{control}.Bl -inset\n"), 1)
}

#[test]
fn inherited_head_font_leaves_a_marker_and_trailing_space_editable() {
    // mandoc receives the decorated A then LF/SP; BODY's absolute HORIZ
    // still addresses those bytes. R and BI previously reached this same
    // native result; B and I must not commit A before the rewind.
    for font in ["R", "B", "I", "BI"] {
        let control = format!(".ft {font}\n");
        let head = r#""A\p ""#;
        let open = before_definition(&control, head, "\\h'|0n'C\n");
        assert_eq!(description_rows(&load(&open)), ["C"], "{open}");
        let closed = before_definition(&control, head, ".br\n\\h'|0n'C\n");
        assert_eq!(description_rows(&load(&closed)), ["A", "", "C"], "{closed}");
    }
}

#[test]
fn generated_ap_preserves_native_decoration_and_the_following_glyph() {
    // A styled apostrophe occupies raw native slots, just like authored
    // glyphs. A rewind into the preceding J must not erase the apostrophe
    // or the following A in JSON or either public reading projection.
    for (control, head, body, expected) in [
        (".ft I\n", "No J Ap No A", "\\h'|0n'C\n", &["C'A"][..]),
        (".ft I\n", "No J Ap No AK", "\\h'|0n'C\n", &["C'AK"]),
        (".ft I\n", "No J Ap No A", ".br\n\\h'|0n'C\n", &["J'A", "C"]),
        (".ft I\n", "No J Op A", "\\h'|0n'C\n", &["[A]"]),
        (".ft I\n", "No J Pq A", "\\h'|0n'C\n", &["(A)"]),
        (
            ".Sm off\n.ft BI\n",
            r#"No J Ap No "A\p ""#,
            "\\h'|0n'C D\n",
            &["C'D"],
        ),
    ] {
        let source = before_definition(control, head, body);
        assert_reading_rows(&source, expected);
    }
}

#[test]
fn generated_ap_consumes_the_live_zero_advance_before_body_motion() {
    // termp_ap_pre() writes in the current font. Each filled NODE_LINE can
    // append TABREF before the next word consumes BACKBEFORE, changing which
    // raw slots a subsequent BODY motion overwrites (mdoc_term.c:314–323,
    // 1836–1842 and term.c:678–718, 873–878, 903–929).
    let head = r"J\z Ap No A";
    let wrapped = "Xo\n.No J\\z\n.Ap\n.No A\n.Xc";
    let rewind = "\\h'|0n'C\n";
    let flush = format!(".br\n{rewind}");
    for font in ["R", "B", "I", "BI"] {
        let control = format!(".ft {font}\n");
        for (head, body, expected) in [
            (head, rewind, &["CA"][..]),
            (wrapped, rewind, &[if font == "R" { "CA" } else { "A" }]),
            (head, flush.as_str(), &["JA", "C"]),
            (head, "C\n", &["JA C"]),
            (r"Q\z Ap Em YZ", rewind, &["CYZ"]),
        ] {
            assert_reading_rows(&before_definition(&control, head, body), expected);
        }
    }
}

#[test]
fn generated_ap_keeps_the_exact_slots_for_later_writes() {
    // encode() leaves authored blanks in the buffer, and bufferc() writes
    // NBRZW and the word-end marker without consuming BACKBEFORE.
    // HORIZ addresses the resulting raw buffer (term.c:621–622, 659–661,
    // 678–718, 860–872, 903–969).
    let origin = "\\h'|0n'C\n";
    let head = r#"No "J\z" Ap No A"#;
    for (font, head, body, row) in [
        ("I", head, "\\h'|3n'C\n", "JC"),
        ("I", head, "\\h'-5n'C\n", "JC"),
        ("I", r#"No "J\z" Ap Ap No A"#, origin, "C'A"),
        ("I", r#"No "J\z " Ap No A"#, "\\h'|1n'C\n", "JCA"),
        ("I", r#"No "J\z " Ap No "\&A""#, origin, "A"),
        ("I", "Xo\n.No J\\z\n.Ap No A\n.Xc", origin, "A"),
        ("BI", r#"No "J\z" Ap No "A\p ""#, "\\h'|3n'C\n", "JC"),
    ] {
        assert_reading_rows(
            &before_definition(&format!(".ft {font}\n"), head, body),
            &[row],
        );
    }
}

fn assert_reading_rows(source: &str, expected: &[&str]) {
    let content = load(source);
    assert_eq!(description_rows(&content), expected, "{source}");

    let markdown = mant_codec::encode::render_markdown(&content);
    let readback = mant_loader::load_markdown_text(&markdown, None).unwrap();
    let rows = description_rows(&readback);
    let rows: Vec<_> = rows
        .iter()
        .map(|row| row.strip_prefix("• ").unwrap_or(row))
        .collect();
    assert_eq!(rows, expected, "{source}\n{markdown}");
}
