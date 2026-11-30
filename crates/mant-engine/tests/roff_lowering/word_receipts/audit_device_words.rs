//! Exact reading rows for native motion and overstrike controls.

const MAN: &str = ".TH PROBE 1 \"November 29, 2026\"\n.SH NAME\nprobe \\- fixture\n.SH CASESTART\n";
const END: &str = "\n.SH CASEEND\nENDTEXT\n";

fn assert_body(body: &str, expected: &str) {
    let source = format!("{MAN}{body}{END}");
    let doc = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let restored = super::json_string_roundtrip(&doc);
    for document in [&doc, &restored] {
        let rendered = mant_render::render_query_man(document);
        let (_, body) = rendered.split_once("CASESTART\n").unwrap();
        let (body, _) = body.split_once("\nCASEEND").unwrap();
        assert_eq!(
            body.trim_end_matches('\n'),
            expected,
            "{source}\n{rendered}"
        );
    }
}

#[test]
fn the_empty_overstrike_still_trims_a_native_blank_tail() {
    // term.c::ESCAPE_OVERSTRIKE checks lastcol after the operand loop,
    // even when there was no operand. Pinned UTF-8 and ASCII agree.
    for (body, expected) in [
        (r"XY \o''", "X"),
        ("XY\t\\o''", "X"),
        (r"XY\o''", "XY"),
        (r"X \o''", "X"),
        (r"XY\~\o''", "XY\u{a0}"),
        (r"XYZ \o''", "XY"),
    ] {
        assert_body(body, expected);
    }
}

#[test]
fn local_styled_tail_trim_releases_the_stroke_not_the_recycled_author() {
    // Both fixed CVS devices send '_', BS after the empty operand trims
    // X and the trailing SP. If the style's source glyph survives, only
    // that glyph is reading content. A prior same-style scalar survives.
    for (body, expected) in [
        (r#".Em "X \o''""#, "_"),
        (r#".Em "X\o''""#, "X"),
        (r#".Em "XY \o''""#, "X_"),
        (r#".Em "X \o'R'""#, "X R"),
        (r#".Sy "X \o''""#, "X"),
    ] {
        let source = format!(".Dd November 29, 2026\n.Dt PROBE 1\n.Os\n.Sh DESCRIPTION\n{body}\n");
        let doc = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man(&doc);
        let (_, rows) = rendered.split_once("DESCRIPTION\n").unwrap();
        assert_eq!(rows.lines().next(), Some(expected), "{source}\n{rendered}");
    }
}

#[test]
fn man_filled_origin_uses_the_native_retreat_not_the_parent_offset() {
    // CVS shows two, not four, columns after the normal five-cell page
    // margin. That is the actual native origin, not authored whitespace.
    assert_body(".RS 4\n\\h'-2n'negh\nnext\n.RE", "  negh next");
    assert_body(".RS 4\nnegh\nnext\n.RE", "    negh next");
}

#[test]
fn resetting_the_raw_cursor_does_not_reverse_the_origin_retreat() {
    const MDOC: &str = ".Dd November 29, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd fixture\n.Sh CASESTART\n";
    // Pinned ASCII and UTF-8 agree after subtracting the five-column
    // page margin. Separate operands and a combined operand both carry
    // the two cells of origin excess forward to physical line close.
    for mode in ["-ragged", "-filled"] {
        for (motion, second) in [
            (r#".No "\h'-2n'\h'|0n'""#, "        TAILMARK"),
            (".No \"\\h'-2n'\"\n.No \"\\h'|0n'\"", "        TAILMARK"),
            (r#".No "\h'0n'\h'|0n'""#, "      TAILMARK"),
        ] {
            let source = format!(
                "{MDOC}.Bd {mode} -offset 6n\n{motion}\n.No ROWMARK\n.br\n.No TAILMARK\n.Ed\n"
            );
            let doc = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let rendered = mant_render::render_query_man(&doc);
            let rows: Vec<_> = rendered
                .lines()
                .filter(|line| line.contains("ROWMARK") || line.contains("TAILMARK"))
                .collect();
            assert_eq!(rows, ["       ROWMARK", second], "{source}\n{rendered}");
        }
    }
}

#[test]
fn fresh_midword_retreat_preserves_native_current_row_origin() {
    const MAN: &str = ".TH PROBE 1\n.SH DESCRIPTION\n";
    for (opening, separator, closing) in [("", ".br\n", ""), (".nf\n", "", ".fi\n")] {
        for (motion, delta) in [("-3", 2), ("-1", 0)] {
            let source =
                format!("{MAN}.RS 4\n{opening}B\\h'{motion}n'C\n{separator}Y\n{closing}.RE\n");
            let doc = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let man = mant_render::render_query_man(&doc);
            let column = |tag: &str| {
                man.lines()
                    .find_map(|line| {
                        let text = line.trim_start_matches(' ');
                        (text == tag).then_some(
                            isize::try_from(line.len() - text.len())
                                .expect("bounded fixture indent"),
                        )
                    })
                    .unwrap_or_else(|| panic!("missing {tag}: {source}\n{man}"))
            };
            assert_eq!(column("Y") - column("C"), delta, "{source}\n{man}");
        }
    }
}

#[test]
fn complete_prefix_motion_reset_retains_only_the_proved_origin_excess() {
    // Frozen device profiles agree on both word boundaries. The -1 case
    // reaches an in-field spot and must not report any origin excess.
    const MDOC: &str = ".Dd November 19, 2026\n.Dt PROBE 1\n.Os\n.Sh DESCRIPTION\n.Bd -filled -offset 6n\n.No B\\c\n";
    for (motion, tail) in [
        (".No \"\\h'-3n'\"\n.No \"\\h'|0n'\"", "       TAILMARK"),
        (r#".No "\h'-3n'\h'|0n'""#, "       TAILMARK"),
        (r#".No "\h'-1n'\h'|0n'""#, "      TAILMARK"),
    ] {
        let source = format!("{MDOC}{motion}\n.No ROWMARK\n.br\n.No TAILMARK\n.Ed\n");
        let doc = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let doc = super::json_string_roundtrip(&doc);
        let man = mant_render::render_query_man(&doc);
        let rows: Vec<_> = man
            .lines()
            .filter(|row| row.contains("ROWMARK") || row.contains("TAILMARK"))
            .collect();
        assert_eq!(rows, ["      BROWMARK", tail], "{source}\n{man}");
    }
}

#[test]
fn absolute_no_fill_outdent_stays_signed_even_when_viewport_clips_it() {
    // The frozen terminal has a fixed five-column page margin. Our reader
    // has zero base padding and cannot draw left of it; retain the signed
    // clue in IR and verify the actual three columns inside a wider owner.
    for (frame, close, margin) in [("", "", 0), (".RS 4\n", ".RE\n", 4)] {
        for (motion, offset) in [("|-3", -3), ("-3", -3), ("|0", 0)] {
            let source = format!(
                ".TH PROBE 1\n.SH DESCRIPTION\n{frame}.nf\n\\h'{motion}n'X\nY\n.fi\n{close}"
            );
            let doc = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let doc = super::json_string_roundtrip(&doc);
            let [
                mant_ir::Block::Preformatted {
                    children,
                    inline_layout,
                    ..
                },
            ] = doc.document.as_ref().unwrap().sections[0].blocks.as_slice()
            else {
                panic!("missing preformatted block: {source}");
            };
            assert_eq!(mant_ir::inline_plain_text(children), "X\nY", "{source}");
            let correction = inline_layout
                .row_hints
                .iter()
                .find(|h| h.row == 0)
                .map_or(0, |h| h.first_line_indent_columns);
            assert_eq!(correction, offset, "{source}");
            let man = mant_render::render_query_man(&doc);
            let columns = |tag: &str| {
                man.lines()
                    .find_map(|line| {
                        let text = line.trim_start_matches(' ');
                        (text == tag).then_some(line.len() - text.len())
                    })
                    .unwrap_or_else(|| panic!("missing {tag}: {source}\n{man}"))
            };
            assert_eq!(
                columns("X"),
                usize::try_from((margin + offset).max(0)).unwrap(),
                "{source}\n{man}"
            );
            assert_eq!(
                columns("Y"),
                usize::try_from(margin).unwrap(),
                "{source}\n{man}"
            );
        }
    }
}
