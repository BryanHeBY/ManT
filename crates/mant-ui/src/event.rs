//! Platform-neutral input events accepted by [`crate::App`].
//!
//! `mant-ui` keeps its core event model independent of OS terminal backends so
//! embedded hosts and WebAssembly/WASI targets do not pull in `crossterm`,
//! `parking_lot`, or `signal-hook`. Native hosts that read from `crossterm`
//! can enable the optional `crossterm` feature for lossless conversions.

use std::ops::{BitAnd, BitAndAssign, BitOr, BitOrAssign, Sub, SubAssign};

/// One host-delivered input or viewport event.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Event {
    /// The terminal window gained focus.
    FocusGained,
    /// The terminal window lost focus.
    FocusLost,
    /// A keyboard event.
    Key(KeyEvent),
    /// A pointer or scroll-wheel event.
    Mouse(MouseEvent),
    /// Bracketed paste text.
    Paste(String),
    /// The terminal viewport resized to `(columns, rows)`.
    Resize(u16, u16),
}

/// One keyboard event with modifier, kind, and lock-key provenance.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct KeyEvent {
    /// Logical key pressed or released.
    pub code: KeyCode,
    /// Active modifier keys.
    pub modifiers: KeyModifiers,
    /// Whether this event is a key press, repeat, or release.
    pub kind: KeyEventKind,
    /// Additional keyboard state flags such as Caps Lock or Keypad.
    pub state: KeyEventState,
}

impl KeyEvent {
    /// Construct a key-press event with empty keyboard state flags.
    #[must_use]
    pub const fn new(code: KeyCode, modifiers: KeyModifiers) -> Self {
        Self {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    /// Construct a key event with an explicit press/repeat/release kind.
    #[must_use]
    pub const fn new_with_kind(code: KeyCode, modifiers: KeyModifiers, kind: KeyEventKind) -> Self {
        Self {
            code,
            modifiers,
            kind,
            state: KeyEventState::NONE,
        }
    }

    /// Return whether this event represents a key press.
    #[must_use]
    pub const fn is_press(&self) -> bool {
        matches!(self.kind, KeyEventKind::Press)
    }
}

/// Logical key identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum KeyCode {
    /// Backspace key.
    Backspace,
    /// Enter / Return key.
    Enter,
    /// Left arrow key.
    Left,
    /// Right arrow key.
    Right,
    /// Up arrow key.
    Up,
    /// Down arrow key.
    Down,
    /// Home key.
    Home,
    /// End key.
    End,
    /// Page Up key.
    PageUp,
    /// Page Down key.
    PageDown,
    /// Tab key.
    Tab,
    /// Shift+Tab (back-tab) key.
    BackTab,
    /// Delete key.
    Delete,
    /// Insert key.
    Insert,
    /// Function key (`F1`..=`F24`).
    F(u8),
    /// Unicode character key.
    Char(char),
    /// Null key.
    Null,
    /// Escape key.
    Esc,
}

/// Whether a keyboard event is a press, repeat, or release.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum KeyEventKind {
    /// Initial key press.
    #[default]
    Press,
    /// Repeated key press while held.
    Repeat,
    /// Key release.
    Release,
}

/// Bitmask of active keyboard modifiers.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct KeyModifiers(u8);

impl KeyModifiers {
    /// No modifiers active.
    pub const NONE: Self = Self(0);
    /// Shift modifier.
    pub const SHIFT: Self = Self(1 << 0);
    /// Control modifier.
    pub const CONTROL: Self = Self(1 << 1);
    /// Alt / Option modifier.
    pub const ALT: Self = Self(1 << 2);
    /// Super / Command / Windows modifier.
    pub const SUPER: Self = Self(1 << 3);
    /// Hyper modifier.
    pub const HYPER: Self = Self(1 << 4);
    /// Meta modifier.
    pub const META: Self = Self(1 << 5);

    /// Return an empty modifier set.
    #[must_use]
    pub const fn empty() -> Self {
        Self::NONE
    }

    /// Return whether no modifiers are set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Return whether every flag in `other` is set in `self`.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Return whether any flag in `other` is set in `self`.
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        (self.0 & other.0) != 0
    }
}

impl BitOr for KeyModifiers {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for KeyModifiers {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl BitAnd for KeyModifiers {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl BitAndAssign for KeyModifiers {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0;
    }
}

impl Sub for KeyModifiers {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 & !rhs.0)
    }
}

impl SubAssign for KeyModifiers {
    fn sub_assign(&mut self, rhs: Self) {
        self.0 &= !rhs.0;
    }
}

/// Bitmask of additional keyboard lock/keypad state flags.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct KeyEventState(u8);

impl KeyEventState {
    /// No state flags set.
    pub const NONE: Self = Self(0);
    /// Key originated from the numeric keypad.
    pub const KEYPAD: Self = Self(1 << 0);
    /// Caps Lock was active.
    pub const CAPS_LOCK: Self = Self(1 << 1);
    /// Num Lock was active.
    pub const NUM_LOCK: Self = Self(1 << 2);

    /// Return an empty state set.
    #[must_use]
    pub const fn empty() -> Self {
        Self::NONE
    }

    /// Return whether no state flags are set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Return whether every flag in `other` is set in `self`.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

impl BitOr for KeyEventState {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl BitOrAssign for KeyEventState {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

/// One pointer or scroll-wheel event.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct MouseEvent {
    /// Button, movement, or scroll action.
    pub kind: MouseEventKind,
    /// Zero-based terminal column.
    pub column: u16,
    /// Zero-based terminal row.
    pub row: u16,
    /// Modifier keys held during the pointer event.
    pub modifiers: KeyModifiers,
}

/// Kind of pointer or scroll-wheel event.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MouseEventKind {
    /// Mouse button pressed.
    Down(MouseButton),
    /// Mouse button released.
    Up(MouseButton),
    /// Mouse moved while holding a button.
    Drag(MouseButton),
    /// Mouse moved without holding a button.
    Moved,
    /// Vertical scroll down.
    ScrollDown,
    /// Vertical scroll up.
    ScrollUp,
    /// Horizontal scroll left.
    ScrollLeft,
    /// Horizontal scroll right.
    ScrollRight,
}

/// Mouse button identifier.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MouseButton {
    /// Primary (left) button.
    Left,
    /// Secondary (right) button.
    Right,
    /// Middle button.
    Middle,
}

#[cfg(feature = "crossterm")]
mod crossterm_adapter {
    use super::{
        Event, KeyCode, KeyEvent, KeyEventKind, KeyEventState, KeyModifiers, MouseButton,
        MouseEvent, MouseEventKind,
    };

    impl Event {
        /// Convert a `crossterm` event into a platform-neutral [`Event`],
        /// returning `None` for unsupported media/modifier-only key codes.
        #[must_use]
        pub fn from_crossterm(event: &crossterm::event::Event) -> Option<Self> {
            match event {
                crossterm::event::Event::FocusGained => Some(Self::FocusGained),
                crossterm::event::Event::FocusLost => Some(Self::FocusLost),
                crossterm::event::Event::Key(key) => KeyEvent::try_from(*key).ok().map(Self::Key),
                crossterm::event::Event::Mouse(mouse) => Some(Self::Mouse((*mouse).into())),
                crossterm::event::Event::Paste(text) => Some(Self::Paste(text.clone())),
                crossterm::event::Event::Resize(cols, rows) => Some(Self::Resize(*cols, *rows)),
            }
        }
    }

    impl TryFrom<&crossterm::event::Event> for Event {
        type Error = ();

        fn try_from(value: &crossterm::event::Event) -> Result<Self, Self::Error> {
            Self::from_crossterm(value).ok_or(())
        }
    }

    impl TryFrom<crossterm::event::Event> for Event {
        type Error = ();

        fn try_from(value: crossterm::event::Event) -> Result<Self, Self::Error> {
            Self::from_crossterm(&value).ok_or(())
        }
    }

    impl TryFrom<crossterm::event::KeyCode> for KeyCode {
        type Error = ();

        fn try_from(code: crossterm::event::KeyCode) -> Result<Self, Self::Error> {
            match code {
                crossterm::event::KeyCode::Backspace => Ok(Self::Backspace),
                crossterm::event::KeyCode::Enter => Ok(Self::Enter),
                crossterm::event::KeyCode::Left => Ok(Self::Left),
                crossterm::event::KeyCode::Right => Ok(Self::Right),
                crossterm::event::KeyCode::Up => Ok(Self::Up),
                crossterm::event::KeyCode::Down => Ok(Self::Down),
                crossterm::event::KeyCode::Home => Ok(Self::Home),
                crossterm::event::KeyCode::End => Ok(Self::End),
                crossterm::event::KeyCode::PageUp => Ok(Self::PageUp),
                crossterm::event::KeyCode::PageDown => Ok(Self::PageDown),
                crossterm::event::KeyCode::Tab => Ok(Self::Tab),
                crossterm::event::KeyCode::BackTab => Ok(Self::BackTab),
                crossterm::event::KeyCode::Delete => Ok(Self::Delete),
                crossterm::event::KeyCode::Insert => Ok(Self::Insert),
                crossterm::event::KeyCode::F(n) => Ok(Self::F(n)),
                crossterm::event::KeyCode::Char(c) => Ok(Self::Char(c)),
                crossterm::event::KeyCode::Null => Ok(Self::Null),
                crossterm::event::KeyCode::Esc => Ok(Self::Esc),
                _ => Err(()),
            }
        }
    }

    impl TryFrom<crossterm::event::KeyEvent> for KeyEvent {
        type Error = ();

        fn try_from(key: crossterm::event::KeyEvent) -> Result<Self, Self::Error> {
            Ok(Self {
                code: KeyCode::try_from(key.code)?,
                modifiers: key.modifiers.into(),
                kind: key.kind.into(),
                state: key.state.into(),
            })
        }
    }

    impl From<crossterm::event::KeyModifiers> for KeyModifiers {
        fn from(modifiers: crossterm::event::KeyModifiers) -> Self {
            let mut out = Self::NONE;
            if modifiers.contains(crossterm::event::KeyModifiers::SHIFT) {
                out |= Self::SHIFT;
            }
            if modifiers.contains(crossterm::event::KeyModifiers::CONTROL) {
                out |= Self::CONTROL;
            }
            if modifiers.contains(crossterm::event::KeyModifiers::ALT) {
                out |= Self::ALT;
            }
            if modifiers.contains(crossterm::event::KeyModifiers::SUPER) {
                out |= Self::SUPER;
            }
            if modifiers.contains(crossterm::event::KeyModifiers::HYPER) {
                out |= Self::HYPER;
            }
            if modifiers.contains(crossterm::event::KeyModifiers::META) {
                out |= Self::META;
            }
            out
        }
    }

    impl From<crossterm::event::KeyEventKind> for KeyEventKind {
        fn from(kind: crossterm::event::KeyEventKind) -> Self {
            match kind {
                crossterm::event::KeyEventKind::Press => Self::Press,
                crossterm::event::KeyEventKind::Repeat => Self::Repeat,
                crossterm::event::KeyEventKind::Release => Self::Release,
            }
        }
    }

    impl From<crossterm::event::KeyEventState> for KeyEventState {
        fn from(state: crossterm::event::KeyEventState) -> Self {
            let mut out = Self::NONE;
            if state.contains(crossterm::event::KeyEventState::KEYPAD) {
                out |= Self::KEYPAD;
            }
            if state.contains(crossterm::event::KeyEventState::CAPS_LOCK) {
                out |= Self::CAPS_LOCK;
            }
            if state.contains(crossterm::event::KeyEventState::NUM_LOCK) {
                out |= Self::NUM_LOCK;
            }
            out
        }
    }

    impl From<crossterm::event::MouseButton> for MouseButton {
        fn from(button: crossterm::event::MouseButton) -> Self {
            match button {
                crossterm::event::MouseButton::Left => Self::Left,
                crossterm::event::MouseButton::Right => Self::Right,
                crossterm::event::MouseButton::Middle => Self::Middle,
            }
        }
    }

    impl From<crossterm::event::MouseEventKind> for MouseEventKind {
        fn from(kind: crossterm::event::MouseEventKind) -> Self {
            match kind {
                crossterm::event::MouseEventKind::Down(button) => Self::Down(button.into()),
                crossterm::event::MouseEventKind::Up(button) => Self::Up(button.into()),
                crossterm::event::MouseEventKind::Drag(button) => Self::Drag(button.into()),
                crossterm::event::MouseEventKind::Moved => Self::Moved,
                crossterm::event::MouseEventKind::ScrollDown => Self::ScrollDown,
                crossterm::event::MouseEventKind::ScrollUp => Self::ScrollUp,
                crossterm::event::MouseEventKind::ScrollLeft => Self::ScrollLeft,
                crossterm::event::MouseEventKind::ScrollRight => Self::ScrollRight,
            }
        }
    }

    impl From<crossterm::event::MouseEvent> for MouseEvent {
        fn from(mouse: crossterm::event::MouseEvent) -> Self {
            Self {
                kind: mouse.kind.into(),
                column: mouse.column,
                row: mouse.row,
                modifiers: mouse.modifiers.into(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_modifiers_and_state_bitmask_operations_work_without_external_deps() {
        let mut mods = KeyModifiers::CONTROL | KeyModifiers::SHIFT;
        assert!(mods.contains(KeyModifiers::CONTROL));
        assert!(mods.contains(KeyModifiers::SHIFT));
        assert!(!mods.contains(KeyModifiers::ALT));
        assert!(mods.intersects(KeyModifiers::ALT | KeyModifiers::SHIFT));
        mods &= KeyModifiers::CONTROL;
        assert_eq!(mods, KeyModifiers::CONTROL);

        let state = KeyEventState::CAPS_LOCK | KeyEventState::KEYPAD;
        assert!(state.contains(KeyEventState::CAPS_LOCK));
        assert!(!state.contains(KeyEventState::NUM_LOCK));
    }

    #[cfg(feature = "crossterm")]
    #[test]
    fn crossterm_adapter_converts_key_mouse_and_resize_events() {
        let key =
            crossterm::event::Event::Key(crossterm::event::KeyEvent::new_with_kind_and_state(
                crossterm::event::KeyCode::Char('o'),
                crossterm::event::KeyModifiers::CONTROL | crossterm::event::KeyModifiers::SHIFT,
                crossterm::event::KeyEventKind::Press,
                crossterm::event::KeyEventState::CAPS_LOCK,
            ));
        assert_eq!(
            Event::from_crossterm(&key),
            Some(Event::Key(KeyEvent {
                code: KeyCode::Char('o'),
                modifiers: KeyModifiers::CONTROL | KeyModifiers::SHIFT,
                kind: KeyEventKind::Press,
                state: KeyEventState::CAPS_LOCK,
            }))
        );

        let mouse = crossterm::event::Event::Mouse(crossterm::event::MouseEvent {
            kind: crossterm::event::MouseEventKind::Down(crossterm::event::MouseButton::Left),
            column: 12,
            row: 5,
            modifiers: crossterm::event::KeyModifiers::ALT,
        });
        assert_eq!(
            Event::from_crossterm(&mouse),
            Some(Event::Mouse(MouseEvent {
                kind: MouseEventKind::Down(MouseButton::Left),
                column: 12,
                row: 5,
                modifiers: KeyModifiers::ALT,
            }))
        );

        let resize = crossterm::event::Event::Resize(100, 30);
        assert_eq!(Event::from_crossterm(&resize), Some(Event::Resize(100, 30)));

        let media = crossterm::event::Event::Key(crossterm::event::KeyEvent::new(
            crossterm::event::KeyCode::CapsLock,
            crossterm::event::KeyModifiers::NONE,
        ));
        assert_eq!(Event::from_crossterm(&media), None);
    }
}
