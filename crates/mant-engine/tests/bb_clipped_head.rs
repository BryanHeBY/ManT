use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;

#[test]
fn clipped_short_man_tag_keeps_the_native_gap() {
    // man_term.c pre_TP/post_TP share field execution for TP and TQ.
    // The fixed ASCII and UTF-8 devices both print eight spaces.
    for request in [".TP 7n\n", ".TP 10n\nONE\n.TQ 7n\n"] {
        let source = format!(".TH P 1\n.SH TEST\n{request}.po -2n\nX\nBODY\n.br\nTAIL\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
        let restored: ResolvedContent = serde_json::from_str::<QueryBundle>(&json).unwrap().into();
        for content in [&content, &restored] {
            let text = mant_render::render_query_man_at_width(content, 73);
            assert!(
                text.lines().any(|line| line == "X        BODY"),
                "{source}: {text:?}"
            );
            assert!(
                text.lines().any(|line| line == "       TAIL"),
                "{source}: {text:?}"
            );
        }
    }
}

#[test]
fn clipped_head_gap_tracks_the_accepted_physical_origin() {
    // man_term.c::pre_TP selects the BODY edge before HEAD changes .po.
    // Fixed ASCII and UTF-8 agree for these accepted shared rows.
    for (offset, head, gap) in [
        ("-1n", "X", 7),
        ("-1n", "XY", 6),
        ("-2n", "X", 8),
        ("-2n", "XY", 7),
        ("-2n", "ABCDE FG", 1),
        ("-4n", "X", 10),
        ("-4n", "XY", 9),
        ("-4n", "ABCDE FG", 3),
        ("-6n", "X", 11),
        ("-6n", "XY", 10),
        ("-6n", "ABCDE FG", 4),
    ] {
        let source = format!(".TH P 1\n.SH TEST\n.TP 7n\n.po {offset}\n{head}\nBODY\n.br\nTAIL\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        let expected = format!("{head}{}BODY", " ".repeat(gap));
        assert!(
            rendered.lines().any(|line| line == expected),
            "{source}: {rendered:?}"
        );
        assert!(
            rendered.lines().any(|line| line == "       TAIL"),
            "{source}: {rendered:?}"
        );
    }
}

#[test]
fn clipped_head_gap_expires_when_a_request_closes_the_row() {
    // Fixed ASCII and UTF-8 show that br and sp close the HEAD before BODY.
    for request in [".br\n", ".sp 1\n"] {
        let source = format!(".TH P 1\n.SH TEST\n.TP 7n\n.po -2n\nX\n{request}BODY\n.br\nTAIL\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        assert!(
            rendered.lines().any(|line| line == "X"),
            "{source}: {rendered:?}"
        );
        assert!(
            rendered.lines().any(|line| line == "       BODY"),
            "{source}: {rendered:?}"
        );
        assert!(
            rendered.lines().any(|line| line == "       TAIL"),
            "{source}: {rendered:?}"
        );
    }
}

#[test]
fn clipped_head_gap_does_not_cross_nested_definition_owners() {
    // Fixed ASCII and UTF-8 close X's row before RS and a following TP.
    for (body, expected, tail) in [(".TP 4n\nY\nINNER\n.br\nTAIL\n", "Y   INNER", "    TAIL")] {
        let source = format!(".TH P 1\n.SH TEST\n.TP 7n\n.po -2n\nX\n{body}");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        for row in ["X", expected, tail] {
            assert!(
                rendered.lines().any(|line| line == row),
                "{source}: {rendered:?}"
            );
        }
    }
}

#[test]
fn clipped_head_gap_keeps_the_first_accepted_body_prefix() {
    // Fixed CVS UTF-8 provides these rows. The ASCII profile agrees on
    // positions, with its usual substitutions for the combining glyph.
    for (body, expected) in [
        (r"\[u0301]BODY", "X        \u{301}BODY"),
        (r"\&BODY", "X        BODY"),
        (r"\~BODY", "X        \u{a0}BODY"),
        (r"\h'1n'BODY", "X         BODY"),
        (r"\h'|1n'BODY", "X         BODY"),
    ] {
        let source = format!(".TH P 1\n.SH TEST\n.TP 7n\n.po -2n\nX\n{body}\n.br\nTAIL\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        assert!(
            rendered.lines().any(|line| line == expected),
            "{source}: {rendered:?}"
        );
        assert!(
            rendered.lines().any(|line| line == "       TAIL"),
            "{source}: {rendered:?}"
        );
    }
}
