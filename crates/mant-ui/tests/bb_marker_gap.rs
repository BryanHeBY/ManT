use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;
use mant_ui::App;
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn native_and_json_list_views_keep_marker_body_gaps() {
    // Fixed CVS ASCII and UTF-8 put the marker and BODY on one row.
    for (kind, marker, gap) in [
        ("enum", "1.", 8),
        ("bullet", "•", 9),
        ("dash", "-", 9),
        ("hyphen", "-", 9),
    ] {
        for (prefix, extra) in [("", 0), (r"\&", 0), (r"\p", 0), ("\t", 5)] {
            let source = format!(
                ".Dd December 2, 2026\n.Dt PROBE 1\n.Os\n.Sh NAME\n.Nm probe\n.Nd sample\n.Sh DESCRIPTION\n.po -5n\n.Bl -{kind} -width 8n -compact\n.It\n{prefix}BODY\n.br\nTAIL\n.El\n.Sh ENDTEST\nDone.\n"
            );
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
            let restored: ResolvedContent =
                serde_json::from_str::<QueryBundle>(&json).unwrap().into();
            for document in [&content, &restored] {
                for width in [50, 78, 108] {
                    let mut app = App::new(document);
                    let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
                    terminal.draw(|frame| app.draw(frame)).unwrap();
                    let buffer = terminal.backend().buffer();
                    let rows: Vec<String> = (0..buffer.area.height)
                        .map(|row| {
                            (0..buffer.area.width)
                                .map(|column| buffer[(column, row)].symbol())
                                .collect()
                        })
                        .collect();
                    let row = rows.iter().find(|row| row.contains("BODY")).unwrap();
                    let body = row.find("BODY").unwrap();
                    let before = &row[..body];
                    let marker_end = before.rfind(marker).unwrap() + marker.len();
                    assert_eq!(
                        before[marker_end..],
                        " ".repeat(gap + extra),
                        "{kind} {prefix:?} width {width}: {row:?}"
                    );
                    assert!(rows.iter().any(|row| row.contains("TAIL")));
                }
            }
        }
    }
}
