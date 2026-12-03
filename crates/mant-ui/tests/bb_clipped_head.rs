use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;
use mant_ui::App;
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn clipped_man_head_gap_survives_json_and_app_layout() {
    // Fixed ASCII and UTF-8 show eight cells between X and BODY in both
    // complete sources, with TAIL on the following physical row.
    for request in [".TP 7n\n", ".TP 10n\nONE\n.TQ 7n\n"] {
        for (body, gap) in [
            ("BODY", 8),
            (r"\&BODY", 8),
            (r"\h'1n'BODY", 9),
            (r"\h'|1n'BODY", 9),
        ] {
            let source = format!(".TH P 1\n.SH TEST\n{request}.po -2n\nX\n{body}\n.br\nTAIL\n");
            let content = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let json = serde_json::to_string(&QueryBundle::from(&content)).unwrap();
            let restored: ResolvedContent =
                serde_json::from_str::<QueryBundle>(&json).unwrap().into();
            for document in [&content, &restored] {
                for width in [50, 78, 108] {
                    let mut app = App::new(document);
                    let mut terminal = Terminal::new(TestBackend::new(width, 25)).unwrap();
                    terminal.draw(|frame| app.draw(frame)).unwrap();
                    let buffer = terminal.backend().buffer();
                    let rows: Vec<String> = (0..buffer.area.height)
                        .map(|row| {
                            (0..buffer.area.width)
                                .map(|col| buffer[(col, row)].symbol())
                                .collect()
                        })
                        .collect();
                    assert!(
                        rows.iter()
                            .any(|row| row.contains(&format!("X{}BODY", " ".repeat(gap)))),
                        "{width}: {rows:?}"
                    );
                    assert!(rows.iter().any(|row| row.contains("TAIL")));
                }
            }
        }
    }
}
