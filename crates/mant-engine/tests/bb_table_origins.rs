#[test]
fn table_rows_restore_the_saved_live_offset_after_device_endlines() {
    // tbl_term.c saves the offset on entry and restores it after the span.
    // Both fixed terminal profiles agree for one and two physical rows.
    for (controls, close, expected) in [
        (".ti +3n\n", "", 3),
        (".po +2n\n.ti +3n\n", "", 5),
        (".ti +3n\n.po +2n\n", "", 5),
        (".RS 4n\n.ti +3n\n", ".RE\n", 7),
    ] {
        for (rows, markers) in [
            ("CELL\n", &["CELL", "MARK", "TAIL"][..]),
            ("CELL\nSECOND\n", &["CELL", "SECOND", "MARK", "TAIL"][..]),
        ] {
            let source = format!(
                ".TH P 1\n.SH TEST\n{controls}.TS\nl.\n{rows}.TE\n.br\nMARK\n.br\nTAIL\n{close}"
            );
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let text = mant_render::render_query_man_at_width(&content, 73);
            for name in markers {
                let line = text.lines().find(|line| line.trim() == *name).unwrap();
                assert_eq!(
                    line.len() - line.trim_start().len(),
                    expected,
                    "{source}: {text:?}"
                );
            }
        }
    }
}
