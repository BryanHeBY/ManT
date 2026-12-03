use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;

#[test]
fn equation_words_share_the_native_temporary_indent_lifetime() {
    // CVS eqn_term.c::eqn_box sends words to term_word without ending the
    // row. roff_term.c::roff_term_pre_br then calls term_newln. Fixed ASCII
    // and UTF-8 at width 78 agree for every source below.
    for (body, expected) in [
        (".EQ\nX\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        (".EQ\nX\n.EN\n\\&\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        (".EQ\nX\n.EN\n.br\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        (".EQ\nX\n.EN\n.EQ\nY\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        (".EQ\nX Y\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        (".EQ\nX\n.EN\n.sp 1\nMARK\n.br\nTAIL\n", Some(0)),
        (".EQ\nX\n.EN\n\\h'|0n'Z\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        (".nf\n.EQ\nX\n.EN\n.br\nMARK\n.br\nTAIL\n.fi\n", Some(0)),
        (".EQ\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(3)),
        (".EQ\ndelim $$\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(3)),
        // Without br, CVS keeps X and MARK on the same physical line;
        // the reading IR retains the display equation as a distinct block.
        (".EQ\nX\n.EN\nMARK\n.br\nTAIL\n", None),
        ("PRE\n.EQ\nX\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        ("PRE\n.EQ\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(0)),
        ("PRE\n.EQ\ndelim $$\n.EN\n.br\nMARK\n.br\nTAIL\n", Some(0)),
    ] {
        let source = format!(".TH P 1\n.SH TEST\n.ti +3n\n{body}.SH NEXT\nEND\n");
        let original = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = serde_json::to_string(&QueryBundle::from(&original)).unwrap();
        let restored: ResolvedContent = serde_json::from_str::<QueryBundle>(&json).unwrap().into();
        for content in [&original, &restored] {
            let text = mant_render::render_query_man_at_width(content, 73);
            if body.starts_with(".EQ\nX\n") {
                let equation_count = content.document.as_ref().unwrap().sections.iter()
                    .flat_map(|section| &section.blocks)
                    .filter(|block| matches!(block, mant_ir::Block::Equation { value, display: true, .. } if value == "X"))
                    .count();
                assert_eq!(equation_count, 1, "{source}: {text:?}");
                assert_eq!(
                    text.lines().filter(|line| line.trim() == "X").count(),
                    1,
                    "{source}: {text:?}"
                );
            }
            if body.contains(".sp 1\n") {
                assert!(text.contains("X\n\nMARK\nTAIL"), "{source}: {text:?}");
            } else if expected == Some(0) {
                assert!(!text.contains("\n\nMARK"), "{source}: {text:?}");
            }
            if body.contains("\\h'|0n'Z") {
                assert!(!text.contains('Z'), "{source}: {text:?}");
            }
            if body.contains(".EQ\nY\n.EN") {
                assert_eq!(text.lines().filter(|line| line.trim() == "Y").count(), 1);
            }
            for (name, indent) in [("MARK", expected), ("TAIL", Some(0))] {
                let line = text.lines().find(|line| line.trim() == name).unwrap();
                if let Some(indent) = indent {
                    assert_eq!(
                        line.len() - line.trim_start().len(),
                        indent,
                        "{source}: {text:?}"
                    );
                }
            }
        }
    }
}
