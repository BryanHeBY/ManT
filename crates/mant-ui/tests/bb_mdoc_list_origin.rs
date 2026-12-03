use mant_ir::ResolvedContent;
use mant_protocol::QueryBundle;
use mant_ui::App;
use ratatui::{Terminal, backend::TestBackend};

#[test]
fn item_marker_origins_survive_json_and_app_layout() {
    // Fixed mandoc ASCII and UTF-8 render these complete sources at the
    // indicated positions relative to the TEST section's reading origin.
    for (kind, marker, tail_extra) in [
        ("enum", "1.", 1),
        ("dash", "-", 0),
        ("bullet", "•", 0),
        ("hyphen", "-", 0),
    ] {
        for (position, offset, indent, gap, tail) in [
            ("before-it", "+3n", 8, 3, 12),
            ("inside", "+3n", 5, 6, 12),
            ("before-it", "-3n", 2, 3, 6),
        ] {
            let request = format!(".po {offset}\n");
            let before = if position == "before-it" {
                request.as_str()
            } else {
                ""
            };
            let inside = if position == "inside" {
                request.as_str()
            } else {
                ""
            };
            let source = format!(
                ".Dd December 1, 2026\n.Dt P 1\n.Os\n.Sh NAME\n.Nm P\n.Nd pagination review\n.Sh TEST\n.Bl -{kind} -offset 5n -compact\n{before}.It\n{inside}BODY\n.br\nTAIL\n.El\n.Sh NEXT\nAFTEREND\n"
            );
            let original = mant_loader::load_roff_bytes(source.as_bytes()).unwrap();
            let wire = serde_json::to_string(&QueryBundle::from(&original)).unwrap();
            let restored: ResolvedContent =
                serde_json::from_str::<QueryBundle>(&wire).unwrap().into();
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
                    // App section bodies use a three-column inset relative to
                    // the heading; native positions are relative to the body.
                    let start = rows
                        .iter()
                        .filter_map(|row| row.rfind("TEST").map(|at| row[..at].chars().count()))
                        .max()
                        .unwrap()
                        + 3;
                    let expected = format!("{marker}{}BODY", " ".repeat(gap));
                    let actual = rows
                        .iter()
                        .find_map(|row| row.find(&expected).map(|at| row[..at].chars().count()))
                        .unwrap_or_else(|| panic!("{source} {width}: {rows:?}"));
                    let actual_tail = rows
                        .iter()
                        .find_map(|row| row.find("TAIL").map(|at| row[..at].chars().count()))
                        .unwrap();
                    // Narrow viewports intentionally reduce deep indentation
                    // to reserve readable content width (wrap::readable_origins).
                    if width > 32 {
                        assert_eq!(actual, start + indent, "{source} {width}: {rows:?}");
                        assert_eq!(
                            actual_tail,
                            start + tail + tail_extra,
                            "{source} {width}: {rows:?}"
                        );
                    }
                }
            }
        }
    }
}
