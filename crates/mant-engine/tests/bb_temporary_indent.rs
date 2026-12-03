use libmandoc_rs::{RenderFormat, Renderer};

#[test]
fn nofill_break_retires_temporary_indent_only_after_a_device_endline() {
    // roff_term.c::roff_term_pre_br calls term_newln, which flushes only
    // an occupied field (term.c::term_newln). term_vspace can end an
    // empty row independently, consuming ti in the terminal backend.
    for (ink, request, expected) in [
        ("", ".br\n", [5, 2]),
        ("", ".sp 0\n", [5, 2]),
        ("", ".sp 1\n", [2, 2]),
        ("", "", [5, 2]),
        ("BEFORE\n", ".br\n", [2, 2]),
        ("BEFORE\n", ".sp 0\n", [2, 2]),
        ("BEFORE\n", ".sp 1\n", [2, 2]),
        ("BEFORE\n", "", [2, 2]),
    ] {
        let source = format!(
            ".TH P 1\n.SH TEST\n.nf\n.ti +3n\n{ink}{request}.in +2n\nMARK\n.br\nTAIL\n.fi\n"
        );
        let columns = |output: &str, gutter: usize| {
            ["MARK", "TAIL"].map(|word| {
                let line = output.lines().find(|line| line.trim() == word).unwrap();
                line.len() - line.trim_start().len() - gutter
            })
        };
        for format in [RenderFormat::Ascii, RenderFormat::Utf8] {
            let output = Renderer::new(format)
                .render_bytes("indent.1", source.as_bytes())
                .unwrap();
            assert_eq!(columns(&output.output, 5), expected, "{source}");
        }
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let output = mant_render::render_query_man(&content);
        assert_eq!(columns(&output, 0), expected, "{source}");
    }
}
