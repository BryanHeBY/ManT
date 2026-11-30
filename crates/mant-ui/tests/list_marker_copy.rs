//! Native list-marker clipboard projection, through real reader pointer events.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEventKind};
use mant_ui::{App, CopyRequest};
use ratatui::{Terminal, backend::TestBackend};

#[path = "support/reader_actions.rs"]
mod reader_actions;

use reader_actions::{click, copied_selections, opened_targets, pointer, positions, select_span};

#[test]
fn list_marker_copy_omits_only_unused_separator_cells() {
    for (prefix, source, first_row, own_marker, linked) in [
        (".br\n", "BODY", "•", true, false),
        (".sp 1\n", "BODY", "•", true, false),
        (".Tg anchor\n.br\n", "BODY", "•", true, false),
        (".br\n", ".Lk https://a.test BODY", "•", true, true),
        (".No \"\\~\"\n.br\n", "BODY", "•   \u{a0}", true, false),
        ("", "BODY", "•   BODY", false, false),
    ] {
        let roff = format!(
            ".Dd November 26, 2026\n.Dt SEL 1\n.Os\n.Sh NAME\n.Nm sel\n.Nd test reading\n\
             .Sh DESCRIPTION\n.Bl -bullet\n.It\n{prefix}{source}\n.It\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
        );
        let content = mant_loader::load_roff_bytes(roff.as_bytes()).unwrap();
        for width in [32, 78] {
            let mut app = App::new(&content);
            app.handle_key(KeyEvent::new(KeyCode::Char('B'), KeyModifiers::NONE));
            let mut terminal = Terminal::new(TestBackend::new(width + 4, 24)).unwrap();
            terminal.draw(|frame| app.draw(frame)).unwrap();
            let buffer = terminal.backend().buffer();
            let [(marker, row), ..] = positions(buffer, "•")[..] else {
                panic!("painted marker for {prefix:?}");
            };
            let [(body, body_row)] = positions(buffer, "BODY")[..] else {
                panic!("one painted BODY for {prefix:?}");
            };
            let [(tail, tail_row)] = positions(buffer, "TAIL")[..] else {
                panic!("one painted TAIL for {prefix:?}");
            };
            assert_eq!(body, marker + 4, "{prefix:?}, width {width}");
            assert_eq!(body_row > row, own_marker, "{prefix:?}, width {width}");
            assert_eq!(tail, marker + 4, "{prefix:?}, width {width}");

            if linked {
                for offset in 0..4 {
                    click(&mut app, body + offset, body_row);
                    assert_eq!(opened_targets(&mut app), ["https://a.test"]);
                }
                select_span(&mut app, body, body_row, body + 3, None);
                assert_eq!(
                    copied_selections(&mut app, |request| match request {
                        CopyRequest::Selection { text } => text,
                        _ => panic!("actual BODY selection"),
                    }),
                    ["BODY"]
                );
                click(&mut app, marker + 1, row);
                assert!(opened_targets(&mut app).is_empty());
            }

            pointer(
                &mut app,
                MouseEventKind::Down(MouseButton::Left),
                marker,
                row,
            );
            pointer(
                &mut app,
                MouseEventKind::Drag(MouseButton::Left),
                tail + 3,
                tail_row,
            );
            pointer(
                &mut app,
                MouseEventKind::Up(MouseButton::Left),
                tail + 3,
                tail_row,
            );
            let [selection] = copied_selections(&mut app, |request| match request {
                CopyRequest::Selection { text } => text,
                _ => panic!("actual pointer selection"),
            })
            .try_into()
            .unwrap_or_else(|copies: Vec<String>| panic!("one CopyRequest: {copies:?}"));
            let rows: Vec<_> = selection.lines().filter(|row| !row.is_empty()).collect();
            assert_eq!(rows[0], first_row, "{prefix:?}, width {width}");
            if own_marker {
                assert!(
                    rows[1].starts_with("       BODY"),
                    "{prefix:?}, width {width}: {rows:?}"
                );
            }
            assert_eq!(
                rows.last(),
                Some(&"   •   TAIL"),
                "{prefix:?}, width {width}"
            );
        }
    }
}
