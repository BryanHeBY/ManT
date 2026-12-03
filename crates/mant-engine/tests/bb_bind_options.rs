use mant_protocol::{ExplanationOptions, ExplanationQuery};

#[test]
fn signed_aliases_after_a_parameter_keep_their_definition_owner() {
    // The exact heads ran through the pinned CVS ASCII, UTF-8, HTML and
    // tree devices. man_term.c::pre_TP and post_TP retain the head and
    // description as a single definition. A quoted BI argument remains
    // one native operand and must not create an independent option.
    for (head, queries) in [
        ("+hint=FILE, +nohint", &[("+hint", 1), ("+nohint", 1)][..]),
        ("+edns[=#], +noedns", &[("+edns", 1), ("+noedns", 1)][..]),
        (
            "+cookie=####, +nocookie",
            &[("+cookie", 1), ("+nocookie", 1)][..],
        ),
        ("+e, +noe", &[("+e", 1), ("+noe", 1)][..]),
        (
            ".B +hint=FILE, +nohint",
            &[("+hint", 1), ("+nohint", 1)][..],
        ),
        (
            ".B +cookie=####, +nocookie",
            &[("+cookie", 1), ("+nocookie", 1)][..],
        ),
        (
            ".B +qmin[=MODE], +noqmin",
            &[("+qmin", 1), ("+noqmin", 1)][..],
        ),
        ("+name[index]", &[("+name", 0)][..]),
        ("+name[", &[("+name", 0)][..]),
        (r"\f4[-+]e\fR", &[("-e", 1), ("+e", 1)][..]),
        (r"\f4+e\fR FILE", &[("+e", 1)][..]),
        (r"\fI[-+]e\fR FILE", &[("-e", 0), ("+e", 0)][..]),
        (".BI \"-a \" \"ARG, +fake\"", &[("-a", 1), ("+fake", 0)][..]),
        (
            ".BI \"+cookie=\" \"####, +fake\"",
            &[("+cookie", 1), ("+fake", 0)][..],
        ),
    ] {
        let source = format!(
            ".TH TYPES 1 \"2026-11-30\"\n.SH NAME\ntypes \\- identify\n.SH OPTIONS\n.TP\n{head}\nKnownbody.\n.SH ENDTEST\nDone.\n"
        );
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let mut owner_id = None;
        for (name, expected) in queries {
            let explanation = mant_query::explain_query(
                &content,
                &ExplanationQuery {
                    entry: (*name).into(),
                    options: ExplanationOptions::default(),
                },
            )
            .unwrap();
            assert_eq!(
                explanation.counts.direct_entry.total, *expected,
                "{head}: {name}"
            );
            if *expected == 1 {
                assert!(mant_render::render_explanation_text(&explanation).contains("Knownbody."));
                let document = content.document.as_ref().unwrap();
                let entry = document
                    .sections
                    .iter()
                    .flat_map(|section| mant_ir::content_entries(&section.blocks))
                    .find(|entry| entry.names().iter().any(|value| value == name))
                    .expect("declared name owner");
                let owner = entry.owner();
                let facts = owner.facts().unwrap();
                if let Some(previous) = &owner_id {
                    assert_eq!(previous, &facts.id, "{head}: {name}");
                } else {
                    owner_id = Some(facts.id.clone());
                }
                let binding = facts
                    .name_bindings
                    .iter()
                    .find(|binding| facts.names[binding.name] == *name)
                    .expect("name binding");
                assert!(
                    binding.occurrences.iter().any(|form| {
                        owner
                            .form(form)
                            .is_some_and(|value| mant_ir::inline_plain_text(&value) == *name)
                    }),
                    "{head}: {name}"
                );
                assert!(
                    facts.forms.iter().any(|form| {
                        owner.form(form).is_some_and(|value| {
                            let visible = mant_ir::inline_plain_text(&value);
                            visible.contains(*name)
                                || head.contains("[-+]e") && visible.contains("[-+]e")
                        })
                    }),
                    "{head}: {name}"
                );
            }
        }
    }
}
