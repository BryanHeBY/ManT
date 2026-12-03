#[test]
fn relative_indent_closes_the_previous_definition_head_row() {
    // man_term.c::pre_RS(BLOCK) calls term_newln before installing the
    // new BODY offset. Fixed ASCII and UTF-8 agree on these rows.
    let source = ".TH P 1\n.SH TEST\n.TP 7n\n.po -2n\nX\n.RS 2n\nBODY\n.br\nTAIL\n.RE\n";
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let rendered = mant_render::render_query_man_at_width(&content, 73);
    for row in ["X", "  BODY", "  TAIL"] {
        assert!(
            rendered.lines().any(|line| line == row),
            "{source}: {rendered:?}"
        );
    }
}

#[test]
fn temporary_indent_keeps_its_device_lifetime_across_relative_indent() {
    // CVS post_TP(BODY), roff_term_pre_ti and pre_RS(BLOCK) perform their
    // own transitions; ASCII and UTF-8 agree on this complete source.
    let source = ".TH P 1\n.SH TEST\n.TP 7n\n.po -2n\nX\n.ti +3n\n.RS 2n\nBODY\n.br\nTAIL\n.RE\n.br\nAFTER\n.SH NEXT\nDONE\n";
    let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
    let rendered = mant_render::render_query_man_at_width(&content, 73);
    for row in ["X", "  BODY", "TAIL", "AFTER"] {
        assert!(
            rendered.lines().any(|line| line == row),
            "{source}: {rendered:?}"
        );
    }
}

#[test]
fn relative_indent_control_cases_keep_their_existing_owners() {
    // Fixed CVS ASCII and UTF-8 agree for these complete sources. A BODY
    // already printed beside its HEAD, empty RS, and nested RS are distinct.
    for (body, term, indent) in [
        ("FIRST\n.RS 2n\nBODY\n.br\nTAIL\n.RE\n", "X        FIRST", 2),
        (".br\n.RS 2n\nBODY\n.br\nTAIL\n.RE\n", "X", 2),
        (".RS 2n\n.RE\nBODY\n.br\nTAIL\n", "X", 0),
        (".RS 2n\n.RS 1n\nBODY\n.br\nTAIL\n.RE\n.RE\n", "X", 3),
    ] {
        let source = format!(".TH P 1\n.SH TEST\n.TP 7n\n.po -2n\nX\n{body}.SH NEXT\nDONE\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        assert!(
            rendered.lines().any(|line| line == term),
            "{source}: {rendered:?}"
        );
        let expected = format!("{}BODY\n{}TAIL", " ".repeat(indent), " ".repeat(indent));
        assert!(rendered.contains(&expected), "{source}: {rendered:?}");
    }
}

#[test]
fn relative_indent_follows_an_already_finished_empty_definition_body() {
    // man_term.c::post_TP(BODY) and pre_RS(BLOCK) both request term_newln.
    // Fixed CVS ASCII and UTF-8 agree for each complete input at width 78.
    for (head, term) in [
        (".TP 7n\nX\n", Some("X")),
        (".TP 7n\n.po -2n\nX\n", Some("X")),
        (".TP 7n\n.po +2n\nX\n", Some("  X")),
        (".TP 7n\n\\&\n", None),
        (".TP 10n\nONE\n.TQ 7n\n.po -2n\nX\n", Some("X")),
        (".nf\n.TP 7n\n.po -2n\nX\n", Some("X")),
    ] {
        let close = if head.starts_with(".nf") { ".fi\n" } else { "" };
        let source = format!(
            ".TH P 1\n.SH TEST\n{head}.RS 2n\nBODY\n.br\nTAIL\n.RE\n{close}.SH NEXT\nDONE\n"
        );
        let original = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let wire = serde_json::to_string(&mant_protocol::QueryBundle::from(&original)).unwrap();
        let restored: mant_ir::ResolvedContent =
            serde_json::from_str::<mant_protocol::QueryBundle>(&wire)
                .unwrap()
                .into();
        for content in [&original, &restored] {
            let rendered = mant_render::render_query_man_at_width(content, 73);
            if let Some(term) = term {
                assert!(
                    rendered.lines().any(|line| line == term),
                    "{source}: {rendered:?}"
                );
            }
            if head.contains("ONE") {
                assert!(
                    rendered.lines().any(|line| line == "ONE"),
                    "{source}: {rendered:?}"
                );
            }
            assert!(
                rendered.contains("  BODY\n  TAIL"),
                "{source}: {rendered:?}"
            );
        }
    }
}
