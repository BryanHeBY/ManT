use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;
use mant_ui::App;
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer};

fn position(buffer: &Buffer, needle: &str) -> (u16, u16) {
    for y in 0..buffer.area.height {
        let line: String = (0..buffer.area.width)
            .map(|x| buffer[(x, y)].symbol())
            .collect();
        if let Some(x) = line.find(needle) {
            return (u16::try_from(x).unwrap(), y);
        }
    }
    panic!("missing {needle:?} in terminal buffer");
}

#[test]
fn equation_and_br_share_a_single_native_row_across_app_inputs() {
    // Pinned eqn_term.c::eqn_box writes X into the live field; pre_br
    // closes that row. Exact ASCII and UTF-8 sources place MARK directly
    // after the equation and consume .ti, while an empty equation does not.
    for (formula, mark_indent) in [("X", 0), ("", 3)] {
        let source = format!(
            ".TH P 1\n.SH TEST\n.ti +3n\n.EQ\n{formula}\n.EN\n.br\nMARK\n.br\nTAIL\n.SH END\nEND\n"
        );
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
        let restored: ResolvedContent = serde_json::from_str::<QueryBundle>(&json).unwrap().into();
        #[cfg(feature = "native-link-layout")]
        let snapshot = mant_loader::load_roff_bytes_with_link_layout(source.as_bytes()).unwrap();
        for width in [50, 78, 108] {
            let apps = vec![App::new(&content), App::new(&restored)];
            #[cfg(feature = "native-link-layout")]
            let apps = {
                let mut apps = apps;
                apps.push(App::from_native_snapshot(
                    &snapshot,
                    mant_protocol::DocumentCatalog::default(),
                ));
                apps
            };
            for mut app in apps {
                app.handle_key(KeyEvent::new(KeyCode::Char('B'), KeyModifiers::NONE));
                let mut terminal = Terminal::new(TestBackend::new(width + 4, 24)).unwrap();
                terminal.draw(|frame| app.draw(frame)).unwrap();
                let buffer = terminal.backend().buffer();
                let mark = position(buffer, "MARK");
                let tail = position(buffer, "TAIL");
                assert_eq!(mark.0, tail.0 + mark_indent, "{formula:?} {width}");
                assert_eq!(tail.1, mark.1 + 1, "{formula:?} {width}");
                if formula == "X" {
                    let eq = position(buffer, "X");
                    assert_eq!(eq, (tail.0 + 3, mark.1 - 1), "{width}");
                }
            }
        }
    }
}

#[test]
fn detached_equation_preserves_the_next_prose_origin_in_app() {
    // eqn_term.c leaves the fixed ASCII/UTF-8 device row open. The reader
    // keeps an independent equation block and preserves an authored blank.
    for (suffix, leading) in [(r"\h'1n'Z", 0), (r"\h'1n' Z", 1)] {
        let source =
            format!(".TH MATH 1\n.SH DESCRIPTION\nBefore\n.EQ\nx = a + b\n.EN\n{suffix}\n");
        let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let wire = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
        let restored: ResolvedContent = serde_json::from_str::<QueryBundle>(&wire).unwrap().into();
        #[cfg(feature = "native-link-layout")]
        let snapshot = mant_loader::load_roff_bytes_with_link_layout(source.as_bytes()).unwrap();
        for width in [50, 78, 108] {
            let apps = vec![App::new(&content), App::new(&restored)];
            #[cfg(feature = "native-link-layout")]
            let apps = {
                let mut apps = apps;
                apps.push(App::from_native_snapshot(
                    &snapshot,
                    mant_protocol::DocumentCatalog::default(),
                ));
                apps
            };
            for mut app in apps {
                app.handle_key(KeyEvent::new(KeyCode::Char('B'), KeyModifiers::NONE));
                let mut terminal = Terminal::new(TestBackend::new(width + 4, 24)).unwrap();
                terminal.draw(|frame| app.draw(frame)).unwrap();
                let before = position(terminal.backend().buffer(), "Before");
                let after = position(terminal.backend().buffer(), "Z");
                assert_eq!(after.0, before.0 + leading, "{suffix} {width}");
                assert!(after.1 > before.1, "{suffix} {width}");
            }
        }
    }
}
