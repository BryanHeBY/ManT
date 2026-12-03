#[test]
fn rewound_underline_stroke_keeps_wide_glyphs_after_the_new_writer() {
    // term.c::encode1 stores the underline, backspace and wide scalar in
    // separate native slots. Both fixed devices place X before the scalar
    // when the second word rewinds to absolute slot one.
    for glyph in ["界", "中"] {
        for prefix in ["", r"\[u0301]"] {
            let source = format!(
                ".Dd November 30, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd test manual\n.Sh DESCRIPTION\n.Em \"{prefix}{glyph}\"\n.No \"\\h'|1n'X\"\n.Sh ENDTEST\nDone.\n"
            );
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let output = mant_render::render_query_man(&content);
            let body = output
                .split_once("DESCRIPTION\n")
                .unwrap()
                .1
                .split_once("ENDTEST")
                .unwrap()
                .0;
            assert_eq!(body.matches('X').count(), 1, "{source}\n{output}");
            assert_eq!(body.matches(glyph).count(), 1, "{source}\n{output}");
            assert!(body.find('X') < body.find(glyph), "{source}\n{output}");
            assert_eq!(
                body.matches('\u{301}').count(),
                usize::from(!prefix.is_empty()),
                "{source}\n{output}"
            );
        }
    }
}
