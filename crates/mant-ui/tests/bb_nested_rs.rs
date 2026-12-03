use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;
use mant_ui::App;
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn closed_definition_head_stays_separate_from_relative_body_in_app() {
    // CVS ASCII and UTF-8 print the final X, BODY, and TAIL on separate rows.
    for head in [".TP 7n\n.po -2n\nX\n", ".TP 10n\nONE\n.TQ 7n\n.po -2n\nX\n"] {
        let source =
            format!(".TH P 1\n.SH TEST\n{head}.RS 2n\nBODY\n.br\nTAIL\n.RE\n.SH NEXT\nDONE\n");
        let original = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
        let wire = serde_json::to_string(&QueryBundle::from(&original)).unwrap();
        let restored: ResolvedContent = serde_json::from_str::<QueryBundle>(&wire).unwrap().into();
        for content in [&original, &restored] {
            for width in [32, 78, 108] {
                let mut app = App::new(content);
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
                let content_rows: Vec<&str> = rows
                    .iter()
                    .map(|row| row.rsplit('│').next().unwrap().trim())
                    .collect();
                let term = content_rows
                    .iter()
                    .position(|row| *row == "X")
                    .unwrap_or_else(|| panic!("{source} {width}: {rows:?}"));
                let body = content_rows.iter().position(|row| *row == "BODY").unwrap();
                let tail = content_rows.iter().position(|row| *row == "TAIL").unwrap();
                assert_eq!(body, term + 1, "{source} {width}: {rows:?}");
                assert_eq!(tail, body + 1, "{source} {width}: {rows:?}");
            }
        }
    }
}
