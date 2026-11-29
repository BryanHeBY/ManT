use mant_ir::{Block, HeadBodyRelation, inline_plain_text};

#[test]
fn man_tp_body_tabs_follow_the_accepted_head_offset_until_a_newline_request() {
    const HEADER: &str = ".TH FIX 1\n.SH NAME\nfix \\- tab stops\n.SH DESCRIPTION\n";
    // CVS man_term.c::post_TP(HEAD) calls term_flushln(). The head's
    // accepted width plus one EN becomes taboff even when the head overruns
    // and the device ends its row. The BODY's explicit .br instead calls
    // term_newln() and clears taboff (term.c:164-168, 250-253, 475-481).
    for (label, head, control, body, shared, rendered) in [
        (
            "same row",
            "HEAD",
            "",
            "a  b       c",
            true,
            "HEAD       a  b       c",
        ),
        (
            "explicit break",
            "HEAD",
            ".br\n",
            "a       b       c",
            false,
            "HEAD\n           a       b       c",
        ),
        (
            "non-fitting head",
            "OVERLONGHEAD",
            "",
            "a  bc",
            false,
            "OVERLONGHEAD\n           a  bc",
        ),
    ] {
        let source = format!("{HEADER}.TP 11\n{head}\n{control}.ta 8n 16n\na\tb\tc\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let document = content.document.as_ref().unwrap();
        let section = document
            .sections
            .iter()
            .find(|section| section.heading.plain_text() == "DESCRIPTION")
            .unwrap();
        let [Block::DefinitionList { items, .. }] = section.blocks.as_slice() else {
            panic!("{label}: expected one definition list, got {section:#?}");
        };
        let [item] = items.as_slice() else {
            panic!("{label}: expected one definition item, got {items:#?}");
        };
        let [term] = item.terms.as_slice() else {
            panic!("{label}: expected one term, got {item:#?}");
        };
        assert_eq!(inline_plain_text(term), head, "{label}");
        let [Block::Paragraph { children, .. }] = item.description.as_slice() else {
            panic!("{label}: expected one body paragraph, got {item:#?}");
        };
        assert_eq!(inline_plain_text(children), body, "{label}");
        assert_eq!(
            matches!(item.head_body_relation, HeadBodyRelation::Shared { .. }),
            shared,
            "{label}"
        );

        // The ManT manual renderer omits the common five-column margin.
        let text = mant_render::render_query_man(&content);
        let (_, description) = text.split_once("DESCRIPTION\n").unwrap();
        assert_eq!(description.trim_matches('\n'), rendered, "{label}");
    }
}
