//! Pure-Rust ANSI terminal backend and VT/xterm input parser for WASI targets.
//!
//! Keeps `wasm32-wasip1` interactive TUI builds independent from `crossterm`
//! while speaking standard xterm/VT100 escape sequences over WASI `stdin` and
//! `stdout` (compatible with browser PTY hosts such as xterm.js + `brush`).

use std::io::{self, Write};

use mant_ui::event::{
    Event, KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::{
    backend::{Backend, ClearType, WindowSize},
    buffer::Cell,
    layout::{Position, Size},
    style::{Color, Modifier},
};

const ENTER_TUI_SEQUENCE: &[u8] = b"\x1b[?1049h\x1b[?1000h\x1b[?1002h\x1b[?1006h\x1b[?25l";
const LEAVE_TUI_SEQUENCE: &[u8] = b"\x1b[?1006l\x1b[?1002l\x1b[?1000l\x1b[?25h\x1b[0m\x1b[?1049l";

/// Minimal pure-Rust ANSI `ratatui` backend writing differential frames to `W`.
pub(crate) struct AnsiBackend<W: Write> {
    writer: W,
    size: Size,
    cursor: Position,
}

impl<W: Write> AnsiBackend<W> {
    /// Construct an ANSI backend with explicit viewport dimensions.
    pub(crate) const fn new(writer: W, width: u16, height: u16) -> Self {
        Self {
            writer,
            size: Size::new(width, height),
            cursor: Position::new(0, 0),
        }
    }

    /// Update the logical viewport size (for example after an xterm resize).
    pub(crate) fn set_size(&mut self, width: u16, height: u16) {
        self.size = Size::new(width.max(1), height.max(1));
    }

    /// Enter alternate screen, enable SGR mouse tracking, and hide the cursor.
    pub(crate) fn enter_tui(&mut self) -> io::Result<()> {
        self.writer.write_all(ENTER_TUI_SEQUENCE)?;
        self.writer.flush()
    }

    /// Restore primary screen, disable mouse tracking, reset SGR, and show cursor.
    pub(crate) fn leave_tui(&mut self) -> io::Result<()> {
        self.writer.write_all(LEAVE_TUI_SEQUENCE)?;
        self.writer.flush()
    }
}

impl<W: Write> Backend for AnsiBackend<W> {
    type Error = io::Error;

    fn draw<'a, I>(&mut self, content: I) -> io::Result<()>
    where
        I: Iterator<Item = (u16, u16, &'a Cell)>,
    {
        let mut fg = Color::Reset;
        let mut bg = Color::Reset;
        let mut modifier = Modifier::empty();
        let mut last_pos: Option<(u16, u16)> = None;

        for (x, y, cell) in content {
            let need_move =
                !matches!(last_pos, Some((lx, ly)) if ly == y && lx.saturating_add(1) == x);
            if need_move {
                write!(
                    self.writer,
                    "\x1b[{};{}H",
                    y.saturating_add(1),
                    x.saturating_add(1)
                )?;
            }
            if cell.modifier != modifier || cell.fg != fg || cell.bg != bg {
                write_sgr(&mut self.writer, cell.fg, cell.bg, cell.modifier)?;
                fg = cell.fg;
                bg = cell.bg;
                modifier = cell.modifier;
            }
            self.writer.write_all(cell.symbol().as_bytes())?;
            last_pos = Some((x, y));
            self.cursor = Position::new(x, y);
        }
        if fg != Color::Reset || bg != Color::Reset || !modifier.is_empty() {
            self.writer.write_all(b"\x1b[0m")?;
        }
        Ok(())
    }

    fn hide_cursor(&mut self) -> io::Result<()> {
        self.writer.write_all(b"\x1b[?25l")
    }

    fn show_cursor(&mut self) -> io::Result<()> {
        self.writer.write_all(b"\x1b[?25h")
    }

    fn get_cursor_position(&mut self) -> io::Result<Position> {
        Ok(self.cursor)
    }

    fn set_cursor_position<P: Into<Position>>(&mut self, position: P) -> io::Result<()> {
        let pos = position.into();
        self.cursor = pos;
        write!(
            self.writer,
            "\x1b[{};{}H",
            pos.y.saturating_add(1),
            pos.x.saturating_add(1)
        )
    }

    fn clear(&mut self) -> io::Result<()> {
        self.writer.write_all(b"\x1b[0m\x1b[2J\x1b[H")
    }

    fn clear_region(&mut self, clear_type: ClearType) -> io::Result<()> {
        let seq: &[u8] = match clear_type {
            ClearType::All => b"\x1b[2J",
            ClearType::AfterCursor => b"\x1b[J",
            ClearType::BeforeCursor => b"\x1b[1J",
            ClearType::CurrentLine => b"\x1b[2K",
            ClearType::UntilNewLine => b"\x1b[K",
        };
        self.writer.write_all(seq)
    }

    fn size(&self) -> io::Result<Size> {
        Ok(self.size)
    }

    fn window_size(&mut self) -> io::Result<WindowSize> {
        Ok(WindowSize {
            columns_rows: self.size,
            pixels: Size::new(0, 0),
        })
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

fn write_sgr(writer: &mut impl Write, fg: Color, bg: Color, modifier: Modifier) -> io::Result<()> {
    writer.write_all(b"\x1b[0")?;
    if modifier.contains(Modifier::BOLD) {
        writer.write_all(b";1")?;
    }
    if modifier.contains(Modifier::DIM) {
        writer.write_all(b";2")?;
    }
    if modifier.contains(Modifier::ITALIC) {
        writer.write_all(b";3")?;
    }
    if modifier.contains(Modifier::UNDERLINED) {
        writer.write_all(b";4")?;
    }
    if modifier.contains(Modifier::REVERSED) {
        writer.write_all(b";7")?;
    }
    if modifier.contains(Modifier::CROSSED_OUT) {
        writer.write_all(b";9")?;
    }
    write_color_param(writer, fg, false)?;
    write_color_param(writer, bg, true)?;
    writer.write_all(b"m")
}

fn write_color_param(writer: &mut impl Write, color: Color, background: bool) -> io::Result<()> {
    let base: u8 = if background { 40 } else { 30 };
    let bright: u8 = if background { 100 } else { 90 };
    let ext: u8 = if background { 48 } else { 38 };
    match color {
        Color::Reset => Ok(()),
        Color::Black => write!(writer, ";{base}"),
        Color::Red => write!(writer, ";{}", base + 1),
        Color::Green => write!(writer, ";{}", base + 2),
        Color::Yellow => write!(writer, ";{}", base + 3),
        Color::Blue => write!(writer, ";{}", base + 4),
        Color::Magenta => write!(writer, ";{}", base + 5),
        Color::Cyan => write!(writer, ";{}", base + 6),
        Color::Gray => write!(writer, ";{}", base + 7),
        Color::DarkGray => write!(writer, ";{bright}"),
        Color::LightRed => write!(writer, ";{}", bright + 1),
        Color::LightGreen => write!(writer, ";{}", bright + 2),
        Color::LightYellow => write!(writer, ";{}", bright + 3),
        Color::LightBlue => write!(writer, ";{}", bright + 4),
        Color::LightMagenta => write!(writer, ";{}", bright + 5),
        Color::LightCyan => write!(writer, ";{}", bright + 6),
        Color::White => write!(writer, ";{}", bright + 7),
        Color::Indexed(index) => write!(writer, ";{ext};5;{index}"),
        Color::Rgb(r, g, b) => write!(writer, ";{ext};2;{r};{g};{b}"),
    }
}

/// Incremental VT/xterm byte-stream parser producing [`mant_ui::event::Event`].
#[derive(Default)]
pub(crate) struct VtInputParser {
    buffer: Vec<u8>,
    paste_buffer: Option<Vec<u8>>,
}

impl VtInputParser {
    /// Push newly read bytes and drain all complete decoded events.
    ///
    /// Pass `flush_incomplete = true` when no follow-up bytes are immediately
    /// available so a standalone `\x1b` byte is emitted as `KeyCode::Esc`.
    pub(crate) fn feed(&mut self, bytes: &[u8], flush_incomplete: bool) -> Vec<Event> {
        self.buffer.extend_from_slice(bytes);
        let mut events = Vec::new();
        while !self.buffer.is_empty() {
            if self.paste_buffer.is_some() {
                if let Some(pos) = find_subslice(&self.buffer, b"\x1b[201~") {
                    let mut paste = self.paste_buffer.take().unwrap_or_default();
                    paste.extend_from_slice(&self.buffer[..pos]);
                    self.buffer.drain(..pos + 6);
                    events.push(Event::Paste(String::from_utf8_lossy(&paste).into_owned()));
                    continue;
                }
                let keep = self.buffer.len().saturating_sub(5);
                if keep > 0 {
                    if let Some(paste) = self.paste_buffer.as_mut() {
                        paste.extend_from_slice(&self.buffer[..keep]);
                    }
                    self.buffer.drain(..keep);
                }
                break;
            }
            match self.parse_next(flush_incomplete) {
                ParseStep::Event(event) => events.push(event),
                ParseStep::Consumed => {}
                ParseStep::Incomplete => break,
            }
        }
        events
    }

    fn parse_next(&mut self, flush_incomplete: bool) -> ParseStep {
        let first = self.buffer[0];
        if first == 0x1b {
            return self.parse_escape(flush_incomplete);
        }
        if first < 0x20 || first == 0x7f {
            self.buffer.remove(0);
            return decode_control_byte(first)
                .map_or(ParseStep::Consumed, |key| ParseStep::Event(Event::Key(key)));
        }
        match std::str::from_utf8(&self.buffer) {
            Ok(text) => {
                let ch = text.chars().next().expect("non-empty buffer");
                self.buffer.drain(..ch.len_utf8());
                ParseStep::Event(Event::Key(KeyEvent::new(
                    KeyCode::Char(ch),
                    KeyModifiers::NONE,
                )))
            }
            Err(error) => {
                let valid = error.valid_up_to();
                if valid > 0 {
                    let text = std::str::from_utf8(&self.buffer[..valid]).expect("valid utf8");
                    let ch = text.chars().next().expect("non-empty valid prefix");
                    self.buffer.drain(..ch.len_utf8());
                    return ParseStep::Event(Event::Key(KeyEvent::new(
                        KeyCode::Char(ch),
                        KeyModifiers::NONE,
                    )));
                }
                if error.error_len().is_none() && !flush_incomplete {
                    return ParseStep::Incomplete;
                }
                self.buffer.remove(0);
                ParseStep::Consumed
            }
        }
    }

    fn parse_escape(&mut self, flush_incomplete: bool) -> ParseStep {
        if self.buffer.len() == 1 {
            if flush_incomplete {
                self.buffer.remove(0);
                return ParseStep::Event(Event::Key(KeyEvent::new(
                    KeyCode::Esc,
                    KeyModifiers::NONE,
                )));
            }
            return ParseStep::Incomplete;
        }
        match self.buffer[1] {
            b'[' => self.parse_csi(flush_incomplete),
            b'O' => self.parse_ss3(flush_incomplete),
            byte => {
                self.buffer.drain(..2);
                if byte == 0x1b {
                    return ParseStep::Event(Event::Key(KeyEvent::new(
                        KeyCode::Esc,
                        KeyModifiers::NONE,
                    )));
                }
                if let Some(mut key) = decode_control_byte(byte) {
                    key.modifiers |= KeyModifiers::ALT;
                    return ParseStep::Event(Event::Key(key));
                }
                if byte.is_ascii() {
                    return ParseStep::Event(Event::Key(KeyEvent::new(
                        KeyCode::Char(char::from(byte)),
                        KeyModifiers::ALT,
                    )));
                }
                ParseStep::Consumed
            }
        }
    }

    fn parse_ss3(&mut self, flush_incomplete: bool) -> ParseStep {
        if self.buffer.len() < 3 {
            return if flush_incomplete {
                self.buffer.drain(..);
                ParseStep::Consumed
            } else {
                ParseStep::Incomplete
            };
        }
        let code = match self.buffer[2] {
            b'P' => Some(KeyCode::F(1)),
            b'Q' => Some(KeyCode::F(2)),
            b'R' => Some(KeyCode::F(3)),
            b'S' => Some(KeyCode::F(4)),
            b'H' => Some(KeyCode::Home),
            b'F' => Some(KeyCode::End),
            b'A' => Some(KeyCode::Up),
            b'B' => Some(KeyCode::Down),
            b'C' => Some(KeyCode::Right),
            b'D' => Some(KeyCode::Left),
            _ => None,
        };
        self.buffer.drain(..3);
        code.map_or(ParseStep::Consumed, |code| {
            ParseStep::Event(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)))
        })
    }

    fn parse_csi(&mut self, flush_incomplete: bool) -> ParseStep {
        let Some(end_offset) = self.buffer[2..]
            .iter()
            .position(|&byte| (0x40..=0x7e).contains(&byte))
        else {
            if self.buffer.len() > 64 || flush_incomplete {
                self.buffer.drain(..2);
                return ParseStep::Consumed;
            }
            return ParseStep::Incomplete;
        };
        let end = 2 + end_offset;
        let final_byte = self.buffer[end];
        let params = self.buffer[2..end].to_vec();
        self.buffer.drain(..=end);

        if final_byte == b'~' && params == b"200" {
            self.paste_buffer = Some(Vec::new());
            return ParseStep::Consumed;
        }
        if let Some(rest) = params.strip_prefix(b"<")
            && matches!(final_byte, b'M' | b'm')
        {
            return parse_sgr_mouse(rest, final_byte == b'M')
                .map_or(ParseStep::Consumed, |mouse| {
                    ParseStep::Event(Event::Mouse(mouse))
                });
        }
        if final_byte == b'I' && params.is_empty() {
            return ParseStep::Event(Event::FocusGained);
        }
        if final_byte == b'O' && params.is_empty() {
            return ParseStep::Event(Event::FocusLost);
        }
        let numbers: Vec<u16> = std::str::from_utf8(&params)
            .ok()
            .map(|text| {
                text.split(';')
                    .filter(|part| !part.is_empty())
                    .filter_map(|part| part.parse::<u16>().ok())
                    .collect()
            })
            .unwrap_or_default();

        // Standard xterm resize report: CSI 8 ; rows ; cols t
        if final_byte == b't' && numbers.len() >= 3 && numbers[0] == 8 {
            return ParseStep::Event(Event::Resize(numbers[2].max(1), numbers[1].max(1)));
        }

        let modifiers = numbers
            .get(1)
            .copied()
            .map_or(KeyModifiers::NONE, decode_xterm_modifiers);
        let code = match final_byte {
            b'A' => Some(KeyCode::Up),
            b'B' => Some(KeyCode::Down),
            b'C' => Some(KeyCode::Right),
            b'D' => Some(KeyCode::Left),
            b'H' => Some(KeyCode::Home),
            b'F' => Some(KeyCode::End),
            b'Z' => Some(KeyCode::BackTab),
            b'P' => Some(KeyCode::F(1)),
            b'Q' => Some(KeyCode::F(2)),
            b'R' => Some(KeyCode::F(3)),
            b'S' => Some(KeyCode::F(4)),
            b'~' => match numbers.first().copied().unwrap_or(0) {
                1 | 7 => Some(KeyCode::Home),
                2 => Some(KeyCode::Insert),
                3 => Some(KeyCode::Delete),
                4 | 8 => Some(KeyCode::End),
                5 => Some(KeyCode::PageUp),
                6 => Some(KeyCode::PageDown),
                11 => Some(KeyCode::F(1)),
                12 => Some(KeyCode::F(2)),
                13 => Some(KeyCode::F(3)),
                14 => Some(KeyCode::F(4)),
                15 => Some(KeyCode::F(5)),
                17 => Some(KeyCode::F(6)),
                18 => Some(KeyCode::F(7)),
                19 => Some(KeyCode::F(8)),
                20 => Some(KeyCode::F(9)),
                21 => Some(KeyCode::F(10)),
                23 => Some(KeyCode::F(11)),
                24 => Some(KeyCode::F(12)),
                _ => None,
            },
            _ => None,
        };
        code.map_or(ParseStep::Consumed, |code| {
            ParseStep::Event(Event::Key(KeyEvent::new(code, modifiers)))
        })
    }
}

enum ParseStep {
    Event(Event),
    Consumed,
    Incomplete,
}

fn decode_control_byte(byte: u8) -> Option<KeyEvent> {
    match byte {
        b'\r' | b'\n' => Some(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)),
        b'\t' => Some(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE)),
        0x08 | 0x7f => Some(KeyEvent::new(KeyCode::Backspace, KeyModifiers::NONE)),
        0x00 => Some(KeyEvent::new(KeyCode::Null, KeyModifiers::CONTROL)),
        1..=26 => {
            let letter = char::from(b'a' + (byte - 1));
            Some(KeyEvent::new(KeyCode::Char(letter), KeyModifiers::CONTROL))
        }
        _ => None,
    }
}

fn decode_xterm_modifiers(param: u16) -> KeyModifiers {
    let bits = param.saturating_sub(1);
    let mut modifiers = KeyModifiers::NONE;
    if bits & 1 != 0 {
        modifiers |= KeyModifiers::SHIFT;
    }
    if bits & 2 != 0 {
        modifiers |= KeyModifiers::ALT;
    }
    if bits & 4 != 0 {
        modifiers |= KeyModifiers::CONTROL;
    }
    if bits & 8 != 0 {
        modifiers |= KeyModifiers::META;
    }
    modifiers
}

fn parse_sgr_mouse(params: &[u8], pressed: bool) -> Option<MouseEvent> {
    let text = std::str::from_utf8(params).ok()?;
    let mut parts = text.split(';');
    let cb = parts.next()?.parse::<u16>().ok()?;
    let cx = parts.next()?.parse::<u16>().ok()?.saturating_sub(1);
    let cy = parts.next()?.parse::<u16>().ok()?.saturating_sub(1);

    let mut modifiers = KeyModifiers::NONE;
    if cb & 4 != 0 {
        modifiers |= KeyModifiers::SHIFT;
    }
    if cb & 8 != 0 {
        modifiers |= KeyModifiers::ALT;
    }
    if cb & 16 != 0 {
        modifiers |= KeyModifiers::CONTROL;
    }

    let motion = cb & 32 != 0;
    let wheel = cb & 64 != 0;
    let code = cb & 3;
    let kind = if wheel {
        match code {
            0 => MouseEventKind::ScrollUp,
            1 => MouseEventKind::ScrollDown,
            2 => MouseEventKind::ScrollLeft,
            3 => MouseEventKind::ScrollRight,
            _ => return None,
        }
    } else if motion {
        match code {
            0 => MouseEventKind::Drag(MouseButton::Left),
            1 => MouseEventKind::Drag(MouseButton::Middle),
            2 => MouseEventKind::Drag(MouseButton::Right),
            3 => MouseEventKind::Moved,
            _ => return None,
        }
    } else {
        let button = match code {
            0 => MouseButton::Left,
            1 => MouseButton::Middle,
            2 => MouseButton::Right,
            _ => return None,
        };
        if pressed {
            MouseEventKind::Down(button)
        } else {
            MouseEventKind::Up(button)
        }
    };
    Some(MouseEvent {
        kind,
        column: cx,
        row: cy,
        modifiers,
    })
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(target_os = "wasi")]
pub(super) fn run(
    options: mant_ui::ReaderOptions,
    services: &mut mant_ui::ReaderServices<'_>,
) -> io::Result<()> {
    run_app(
        mant_ui::App::from_shared(options),
        services,
        mant_ui::App::service_pending,
    )
}

#[cfg(target_os = "wasi")]
pub(super) fn run_app(
    mut app: mant_ui::App,
    services: &mut mant_ui::ReaderServices<'_>,
    mut service_pending: impl FnMut(&mut mant_ui::App, &mut mant_ui::ReaderServices<'_>) -> bool,
) -> io::Result<()> {
    use rustix::event::{PollFd, PollFlags, Timespec, poll};
    use rustix::io::{Errno, read};
    use std::panic;
    use std::time::Instant;

    let cols = std::env::var("COLUMNS")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(80);
    let rows = std::env::var("LINES")
        .ok()
        .and_then(|v| v.parse::<u16>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(24);

    let mut backend = AnsiBackend::new(io::stdout(), cols, rows);
    backend.enter_tui()?;
    let mut terminal = ratatui::Terminal::new(backend)?;
    let mut parser = VtInputParser::default();
    let stdin = io::stdin();
    let mut chunk = [0u8; 256];

    let result = panic::catch_unwind(panic::AssertUnwindSafe(|| -> io::Result<()> {
        let mut redraw = true;
        loop {
            if app.should_quit() {
                return Ok(());
            }
            redraw |= app.tick(Instant::now()).needs_redraw();
            if redraw {
                terminal.draw(|frame| app.draw(frame))?;
                redraw = false;
            }
            if let Some(delay) = app.next_wakeup(Instant::now()) {
                let timeout = Timespec::try_from(delay).map_err(io::Error::other)?;
                match poll(&mut [PollFd::new(&stdin, PollFlags::IN)], Some(&timeout)) {
                    Ok(0) | Err(Errno::INTR) => continue,
                    Ok(_) => (),
                    Err(error) => return Err(error.into()),
                }
            }
            let count = match read(&stdin, &mut chunk[..]) {
                Ok(count) => count,
                Err(Errno::INTR) => continue,
                Err(error) => return Err(error.into()),
            };
            if count == 0 {
                return Ok(());
            }
            for event in parser.feed(&chunk[..count], true) {
                if let Event::Resize(width, height) = event {
                    terminal.backend_mut().set_size(width, height);
                    let _ = terminal.autoresize();
                }
                redraw |= app.handle_event(&event).needs_redraw();
                redraw |= service_pending(&mut app, services);
                if app.should_quit() {
                    return Ok(());
                }
            }
        }
    }));

    let restore = terminal.backend_mut().leave_tui();
    match result {
        Ok(Ok(())) => restore,
        Ok(Err(error)) => Err(error),
        Err(payload) => {
            let _ = restore;
            panic::resume_unwind(payload);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Terminal;

    #[test]
    fn ansi_backend_renders_styled_cells_and_restores_alternate_screen() {
        let mut backend = AnsiBackend::new(Vec::<u8>::new(), 20, 4);
        backend.set_size(20, 4);
        backend.enter_tui().unwrap();
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| {
                let buf = frame.buffer_mut();
                buf[(0, 0)]
                    .set_symbol("A")
                    .set_fg(Color::Green)
                    .set_bg(Color::Rgb(10, 20, 30))
                    .modifier = Modifier::BOLD;
                buf[(1, 0)]
                    .set_symbol("B")
                    .set_fg(Color::Indexed(196))
                    .modifier = Modifier::UNDERLINED;
            })
            .unwrap();
        terminal.backend_mut().leave_tui().unwrap();
        let out = String::from_utf8(terminal.backend_mut().writer.clone()).unwrap();
        assert!(out.contains("\x1b[?1049h"));
        assert!(out.contains("\x1b[1;1H"));
        assert!(out.contains(";1;32;48;2;10;20;30mA"));
        assert!(out.contains(";4;38;5;196mB"));
        assert!(out.contains("\x1b[?1049l"));
    }

    #[test]
    fn vt_input_parser_decodes_keys_utf8_sgr_mouse_resize_and_paste() {
        let mut parser = VtInputParser::default();
        assert_eq!(
            parser.feed(b"q\x03\x0f\x1b[A\x1b[1;3D\x1b[5~\x1b[21~\x1bOP\x1b[Z", true),
            vec![
                Event::Key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)),
                Event::Key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL)),
                Event::Key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::Left, KeyModifiers::ALT)),
                Event::Key(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::F(10), KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::F(1), KeyModifiers::NONE)),
                Event::Key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::NONE)),
            ]
        );

        // Streaming partial UTF-8 and CSI sequences reassemble cleanly.
        assert_eq!(
            parser.feed("日".as_bytes().get(..2).unwrap(), false),
            vec![]
        );
        assert_eq!(
            parser.feed("日".as_bytes().get(2..).unwrap(), true),
            vec![Event::Key(KeyEvent::new(
                KeyCode::Char('日'),
                KeyModifiers::NONE
            ))]
        );

        // SGR mouse press, drag, release, and scroll wheel.
        assert_eq!(
            parser.feed(
                b"\x1b[<0;10;5M\x1b[<32;11;5M\x1b[<0;11;5m\x1b[<65;11;5M",
                true
            ),
            vec![
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Down(MouseButton::Left),
                    column: 9,
                    row: 4,
                    modifiers: KeyModifiers::NONE,
                }),
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Drag(MouseButton::Left),
                    column: 10,
                    row: 4,
                    modifiers: KeyModifiers::NONE,
                }),
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::Up(MouseButton::Left),
                    column: 10,
                    row: 4,
                    modifiers: KeyModifiers::NONE,
                }),
                Event::Mouse(MouseEvent {
                    kind: MouseEventKind::ScrollDown,
                    column: 10,
                    row: 4,
                    modifiers: KeyModifiers::NONE,
                }),
            ]
        );

        // Resize notification and bracketed paste.
        assert_eq!(
            parser.feed(b"\x1b[8;40;120t\x1b[200~hello world\x1b[201~", true),
            vec![
                Event::Resize(120, 40),
                Event::Paste("hello world".to_owned()),
            ]
        );
    }
}
