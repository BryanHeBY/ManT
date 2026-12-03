use mant_ir::{Block, ResolvedContent};
use mant_protocol::QueryBundle;

#[test]
fn native_marker_gaps_survive_zero_width_body_prefixes() {
    // mdoc_term.c::termp_it_pre uses HANG and trailspace=1 for each
    // marker. term.c::term_field skips NBRZW before printing BODY.
    // Pinned ASCII and UTF-8 agree for each source below at width 78.
    for (kind, marker, gap) in [
        ("enum", "1.", 8),
        ("bullet", "•", 9),
        ("dash", "-", 9),
        ("hyphen", "-", 9),
    ] {
        for prefix in ["", r"\&"] {
            let source = format!(
                ".Dd December 2, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n.po -5n\n.Bl -{kind} -width 8n -compact\n.It\n{prefix}BODY\n.br\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
            );
            let original = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let document = original.document.as_ref().unwrap();
            let item = document
                .sections
                .iter()
                .flat_map(|s| &s.blocks)
                .find_map(|b| {
                    if let Block::List { items, .. } = b {
                        items.first()
                    } else {
                        None
                    }
                })
                .unwrap();
            assert_eq!(
                item.layout
                    .marker_body_gap_columns
                    .map(std::num::NonZeroU16::get),
                Some(gap),
                "{kind} {prefix:?}"
            );
            let json = serde_json::to_string(&QueryBundle::from(&original)).unwrap();
            let restored: ResolvedContent =
                serde_json::from_str::<QueryBundle>(&json).unwrap().into();
            for content in [&original, &restored] {
                let rendered = mant_render::render_query_man_at_width(content, 73);
                let expected = format!("{marker}{}BODY\n     TAIL", " ".repeat(usize::from(gap)));
                assert!(
                    rendered.contains(&expected),
                    "{kind} {prefix:?}: {rendered:?}"
                );
            }
        }
    }
}

#[test]
fn explicit_break_does_not_claim_a_shared_marker_row() {
    // The same pinned CVS sources put the marker on its own row after br.
    for kind in ["enum", "bullet", "dash", "hyphen"] {
        let source = format!(
            ".Dd December 2, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n.po -5n\n.Bl -{kind} -width 8n -compact\n.It\n.br\nBODY\n.br\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
        );
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let item = content
            .document
            .as_ref()
            .unwrap()
            .sections
            .iter()
            .flat_map(|section| &section.blocks)
            .find_map(|block| match block {
                Block::List { items, .. } => items.first(),
                _ => None,
            })
            .unwrap();
        assert_eq!(item.layout.marker_body_gap_columns, None, "{kind}");
        let rendered = mant_render::render_query_man_at_width(&content, 73);
        let line = rendered.lines().find(|line| line.contains("BODY")).unwrap();
        assert_eq!(line.trim(), "BODY", "{kind}: {rendered:?}");
    }
}

#[test]
fn measured_gap_applies_at_visible_marker_origins() {
    // Pinned UTF-8 at width 78 prints the same gap before BODY at each
    // page offset. The five-column page gutter is excluded by the reader.
    for (kind, marker, gap) in [
        ("enum", "1.", 8),
        ("bullet", "•", 9),
        ("dash", "-", 9),
        ("hyphen", "-", 9),
    ] {
        for (offset, indent) in [("", 5), (".po +3n\n", 8), (".po -3n\n", 2)] {
            for prefix in ["", r"\&"] {
                let source = format!(
                    ".Dd December 2, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n{offset}.Bl -{kind} -width 8n -offset 5n -compact\n.It\n{prefix}BODY\n.br\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
                );
                let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
                let rendered = mant_render::render_query_man_at_width(&content, 73);
                let expected = format!("{}{marker}{}BODY", " ".repeat(indent), " ".repeat(gap));
                assert!(
                    rendered.lines().any(|line| line == expected),
                    "{kind} {offset:?} {prefix:?}: {rendered:?}"
                );
            }
        }
    }
}

#[test]
fn marker_gap_precedes_the_first_visible_body_word() {
    // Fixed CVS ASCII and UTF-8 agree for each complete input. An empty
    // macro operand adds its own separator before the next source word.
    for (kind, marker, gap) in [
        ("enum", "1.", 8),
        ("bullet", "•", 9),
        ("dash", "-", 9),
        ("hyphen", "-", 9),
    ] {
        for (body, extra) in [
            (r"\tBODY", 0),
            ("\tBODY", 5),
            (r"\pBODY", 0),
            (".No \"\"\nBODY", 1),
            (".Em BODY", 0),
            (".Lk https://example.test BODY", 0),
        ] {
            let source = format!(
                ".Dd December 2, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n.po -5n\n.Bl -{kind} -width 8n -compact\n.It\n{body}\n.br\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
            );
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let rendered = mant_render::render_query_man_at_width(&content, 73);
            let expected = format!("{marker}{}BODY", " ".repeat(gap + extra));
            assert!(
                rendered.contains(&expected),
                "{kind} {body:?}: {rendered:?}"
            );
            assert!(
                rendered.lines().any(|line| line == "     TAIL"),
                "{kind} {body:?}: {rendered:?}"
            );
        }
    }
}
