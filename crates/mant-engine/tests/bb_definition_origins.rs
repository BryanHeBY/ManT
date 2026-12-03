use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;

#[test]
fn moved_tp_and_tq_keep_the_final_head_on_its_accepted_row() {
    // man_term.c::pre_TP and post_TP execute both TP and TQ through the
    // same field rules. Fixed ASCII and UTF-8 agree for these exact sources.
    let (head, gap) = ("ABCDE FG", 1);
    for (request, multiple) in [(".TP 7n\n", false), (".TP 10n\nONE\n.TQ 7n\n", true)] {
        for (open, close, indent, tail) in [("", "", 0, 7), (".RS 4n\n", ".RE\n", 2, 11)] {
            let source = format!(
                ".TH P 1\n.SH TEST\n{open}{request}.po -2n\n{head}\nBODY\n.br\nTAIL\n{close}"
            );
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
            let restored: ResolvedContent =
                serde_json::from_str::<QueryBundle>(&json).unwrap().into();
            for content in [&content, &restored] {
                let text = mant_render::render_query_man_at_width(content, 73);
                let line = format!("{}{head}{}BODY", " ".repeat(indent), " ".repeat(gap));
                assert!(
                    text.lines().any(|actual| actual == line),
                    "{source}: {text:?}"
                );
                let tail_line = format!("{}TAIL", " ".repeat(tail));
                assert!(
                    text.lines().any(|actual| actual == tail_line),
                    "{source}: {text:?}"
                );
                if multiple {
                    assert_eq!(text.matches("ONE").count(), 1, "{source}: {text:?}");
                }
            }
        }
    }
}

#[test]
fn tag_and_hang_use_the_active_origin_for_the_shared_row() {
    // mdoc_term.c::termp_it_pre uses the current origin for both fields.
    // Fixed ASCII and UTF-8 agree on these complete input rows.
    for kind in ["tag", "hang"] {
        for (offset, indent, tail) in [("", 5, 14), (".po -3n\n", 2, 11)] {
            for inside in [false, true] {
                let before = if inside { "" } else { offset };
                let after = if inside { offset } else { "" };
                let source = format!(
                    ".Dd December 2, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n{before}.Bl -{kind} -width 7n -offset 5n -compact\n{after}.It LABEL\nBODY\n.br\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
                );
                let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
                let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
                let restored: ResolvedContent =
                    serde_json::from_str::<QueryBundle>(&json).unwrap().into();
                for content in [&content, &restored] {
                    let text = mant_render::render_query_man_at_width(content, 73);
                    let line = format!("{}LABEL    BODY", " ".repeat(indent));
                    assert!(
                        text.lines().any(|actual| actual == line),
                        "{source}: {text:?}"
                    );
                    let tail_line = format!("{}TAIL", " ".repeat(tail));
                    assert!(
                        text.lines().any(|actual| actual == tail_line),
                        "{source}: {text:?}"
                    );
                }
            }
        }
    }
}
