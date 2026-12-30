//! Keyboard shim over `cps_host::keys` converting to `minifb::Key` and
//! `sf_engine::front::TypedKey` (ADR 0060).

use minifb::Key;
use sf_engine::front::TypedKey;
use winit::keyboard::{Key as LogicalKey, KeyCode, PhysicalKey};

pub use cps_host::keys::RoomCodeShortcut;

pub(crate) fn to_cps_key(key: Key) -> cps_host::keys::Key {
    use cps_host::keys::Key as C;
    match key {
        Key::Key0 => C::Key0,
        Key::Key1 => C::Key1,
        Key::Key2 => C::Key2,
        Key::Key3 => C::Key3,
        Key::Key4 => C::Key4,
        Key::Key5 => C::Key5,
        Key::Key6 => C::Key6,
        Key::Key7 => C::Key7,
        Key::Key8 => C::Key8,
        Key::Key9 => C::Key9,
        Key::A => C::A,
        Key::B => C::B,
        Key::C => C::C,
        Key::D => C::D,
        Key::E => C::E,
        Key::F => C::F,
        Key::G => C::G,
        Key::H => C::H,
        Key::I => C::I,
        Key::J => C::J,
        Key::K => C::K,
        Key::L => C::L,
        Key::M => C::M,
        Key::N => C::N,
        Key::O => C::O,
        Key::P => C::P,
        Key::Q => C::Q,
        Key::R => C::R,
        Key::S => C::S,
        Key::T => C::T,
        Key::U => C::U,
        Key::V => C::V,
        Key::W => C::W,
        Key::X => C::X,
        Key::Y => C::Y,
        Key::Z => C::Z,
        Key::F1 => C::F1,
        Key::F2 => C::F2,
        Key::F3 => C::F3,
        Key::F4 => C::F4,
        Key::F5 => C::F5,
        Key::F6 => C::F6,
        Key::F7 => C::F7,
        Key::F8 => C::F8,
        Key::F9 => C::F9,
        Key::F10 => C::F10,
        Key::F11 => C::F11,
        Key::F12 => C::F12,
        Key::F13 => C::F13,
        Key::F14 => C::F14,
        Key::F15 => C::F15,
        Key::Down => C::Down,
        Key::Left => C::Left,
        Key::Right => C::Right,
        Key::Up => C::Up,
        Key::Apostrophe => C::Apostrophe,
        Key::Backquote => C::Backquote,
        Key::Backslash => C::Backslash,
        Key::Comma => C::Comma,
        Key::Equal => C::Equal,
        Key::LeftBracket => C::LeftBracket,
        Key::Minus => C::Minus,
        Key::Period => C::Period,
        Key::RightBracket => C::RightBracket,
        Key::Semicolon => C::Semicolon,
        Key::Slash => C::Slash,
        Key::Backspace => C::Backspace,
        Key::Delete => C::Delete,
        Key::End => C::End,
        Key::Enter => C::Enter,
        Key::Escape => C::Escape,
        Key::Home => C::Home,
        Key::Insert => C::Insert,
        Key::Menu => C::Menu,
        Key::PageDown => C::PageDown,
        Key::PageUp => C::PageUp,
        Key::Pause => C::Pause,
        Key::Space => C::Space,
        Key::Tab => C::Tab,
        Key::NumLock => C::NumLock,
        Key::CapsLock => C::CapsLock,
        Key::ScrollLock => C::ScrollLock,
        Key::LeftShift => C::LeftShift,
        Key::RightShift => C::RightShift,
        Key::LeftCtrl => C::LeftCtrl,
        Key::RightCtrl => C::RightCtrl,
        Key::NumPad0 => C::NumPad0,
        Key::NumPad1 => C::NumPad1,
        Key::NumPad2 => C::NumPad2,
        Key::NumPad3 => C::NumPad3,
        Key::NumPad4 => C::NumPad4,
        Key::NumPad5 => C::NumPad5,
        Key::NumPad6 => C::NumPad6,
        Key::NumPad7 => C::NumPad7,
        Key::NumPad8 => C::NumPad8,
        Key::NumPad9 => C::NumPad9,
        Key::NumPadDot => C::NumPadDot,
        Key::NumPadSlash => C::NumPadSlash,
        Key::NumPadAsterisk => C::NumPadAsterisk,
        Key::NumPadMinus => C::NumPadMinus,
        Key::NumPadPlus => C::NumPadPlus,
        Key::NumPadEnter => C::NumPadEnter,
        Key::LeftAlt => C::LeftAlt,
        Key::RightAlt => C::RightAlt,
        Key::LeftSuper => C::LeftSuper,
        Key::RightSuper => C::RightSuper,
        _ => C::Unknown,
    }
}

pub(crate) fn from_cps_key(key: cps_host::keys::Key) -> Key {
    use cps_host::keys::Key as C;
    match key {
        C::Key0 => Key::Key0,
        C::Key1 => Key::Key1,
        C::Key2 => Key::Key2,
        C::Key3 => Key::Key3,
        C::Key4 => Key::Key4,
        C::Key5 => Key::Key5,
        C::Key6 => Key::Key6,
        C::Key7 => Key::Key7,
        C::Key8 => Key::Key8,
        C::Key9 => Key::Key9,
        C::A => Key::A,
        C::B => Key::B,
        C::C => Key::C,
        C::D => Key::D,
        C::E => Key::E,
        C::F => Key::F,
        C::G => Key::G,
        C::H => Key::H,
        C::I => Key::I,
        C::J => Key::J,
        C::K => Key::K,
        C::L => Key::L,
        C::M => Key::M,
        C::N => Key::N,
        C::O => Key::O,
        C::P => Key::P,
        C::Q => Key::Q,
        C::R => Key::R,
        C::S => Key::S,
        C::T => Key::T,
        C::U => Key::U,
        C::V => Key::V,
        C::W => Key::W,
        C::X => Key::X,
        C::Y => Key::Y,
        C::Z => Key::Z,
        C::F1 => Key::F1,
        C::F2 => Key::F2,
        C::F3 => Key::F3,
        C::F4 => Key::F4,
        C::F5 => Key::F5,
        C::F6 => Key::F6,
        C::F7 => Key::F7,
        C::F8 => Key::F8,
        C::F9 => Key::F9,
        C::F10 => Key::F10,
        C::F11 => Key::F11,
        C::F12 => Key::F12,
        C::F13 => Key::F13,
        C::F14 => Key::F14,
        C::F15 => Key::F15,
        C::Down => Key::Down,
        C::Left => Key::Left,
        C::Right => Key::Right,
        C::Up => Key::Up,
        C::Apostrophe => Key::Apostrophe,
        C::Backquote => Key::Backquote,
        C::Backslash => Key::Backslash,
        C::Comma => Key::Comma,
        C::Equal => Key::Equal,
        C::LeftBracket => Key::LeftBracket,
        C::Minus => Key::Minus,
        C::Period => Key::Period,
        C::RightBracket => Key::RightBracket,
        C::Semicolon => Key::Semicolon,
        C::Slash => Key::Slash,
        C::Backspace => Key::Backspace,
        C::Delete => Key::Delete,
        C::End => Key::End,
        C::Enter => Key::Enter,
        C::Escape => Key::Escape,
        C::Home => Key::Home,
        C::Insert => Key::Insert,
        C::Menu => Key::Menu,
        C::PageDown => Key::PageDown,
        C::PageUp => Key::PageUp,
        C::Pause => Key::Pause,
        C::Space => Key::Space,
        C::Tab => Key::Tab,
        C::NumLock => Key::NumLock,
        C::CapsLock => Key::CapsLock,
        C::ScrollLock => Key::ScrollLock,
        C::LeftShift => Key::LeftShift,
        C::RightShift => Key::RightShift,
        C::LeftCtrl => Key::LeftCtrl,
        C::RightCtrl => Key::RightCtrl,
        C::NumPad0 => Key::NumPad0,
        C::NumPad1 => Key::NumPad1,
        C::NumPad2 => Key::NumPad2,
        C::NumPad3 => Key::NumPad3,
        C::NumPad4 => Key::NumPad4,
        C::NumPad5 => Key::NumPad5,
        C::NumPad6 => Key::NumPad6,
        C::NumPad7 => Key::NumPad7,
        C::NumPad8 => Key::NumPad8,
        C::NumPad9 => Key::NumPad9,
        C::NumPadDot => Key::NumPadDot,
        C::NumPadSlash => Key::NumPadSlash,
        C::NumPadAsterisk => Key::NumPadAsterisk,
        C::NumPadMinus => Key::NumPadMinus,
        C::NumPadPlus => Key::NumPadPlus,
        C::NumPadEnter => Key::NumPadEnter,
        C::LeftAlt => Key::LeftAlt,
        C::RightAlt => Key::RightAlt,
        C::LeftSuper => Key::LeftSuper,
        C::RightSuper => Key::RightSuper,
        C::Unknown => Key::Unknown,
    }
}

fn from_cps_typed(key: cps_host::keys::TypedKey) -> TypedKey {
    match key {
        cps_host::keys::TypedKey::Char(c) => TypedKey::Char(c),
        cps_host::keys::TypedKey::Erase => TypedKey::Erase,
        cps_host::keys::TypedKey::EraseAhead => TypedKey::EraseAhead,
        cps_host::keys::TypedKey::Left => TypedKey::Left,
        cps_host::keys::TypedKey::Right => TypedKey::Right,
        cps_host::keys::TypedKey::Up => TypedKey::Up,
        cps_host::keys::TypedKey::Down => TypedKey::Down,
        cps_host::keys::TypedKey::Home => TypedKey::Home,
        cps_host::keys::TypedKey::End => TypedKey::End,
        cps_host::keys::TypedKey::Enter => TypedKey::Enter,
        cps_host::keys::TypedKey::Escape => TypedKey::Escape,
    }
}

pub fn typed_keys(logical: &LogicalKey, text: Option<&str>, repeat: bool) -> Vec<TypedKey> {
    cps_host::keys::typed_keys(logical, text, repeat)
        .into_iter()
        .map(from_cps_typed)
        .collect()
}

pub const CODES: &[(KeyCode, Key)] = &[
    (KeyCode::Digit0, Key::Key0),
    (KeyCode::Digit1, Key::Key1),
    (KeyCode::Digit2, Key::Key2),
    (KeyCode::Digit3, Key::Key3),
    (KeyCode::Digit4, Key::Key4),
    (KeyCode::Digit5, Key::Key5),
    (KeyCode::Digit6, Key::Key6),
    (KeyCode::Digit7, Key::Key7),
    (KeyCode::Digit8, Key::Key8),
    (KeyCode::Digit9, Key::Key9),
    (KeyCode::KeyA, Key::A),
    (KeyCode::KeyB, Key::B),
    (KeyCode::KeyC, Key::C),
    (KeyCode::KeyD, Key::D),
    (KeyCode::KeyE, Key::E),
    (KeyCode::KeyF, Key::F),
    (KeyCode::KeyG, Key::G),
    (KeyCode::KeyH, Key::H),
    (KeyCode::KeyI, Key::I),
    (KeyCode::KeyJ, Key::J),
    (KeyCode::KeyK, Key::K),
    (KeyCode::KeyL, Key::L),
    (KeyCode::KeyM, Key::M),
    (KeyCode::KeyN, Key::N),
    (KeyCode::KeyO, Key::O),
    (KeyCode::KeyP, Key::P),
    (KeyCode::KeyQ, Key::Q),
    (KeyCode::KeyR, Key::R),
    (KeyCode::KeyS, Key::S),
    (KeyCode::KeyT, Key::T),
    (KeyCode::KeyU, Key::U),
    (KeyCode::KeyV, Key::V),
    (KeyCode::KeyW, Key::W),
    (KeyCode::KeyX, Key::X),
    (KeyCode::KeyY, Key::Y),
    (KeyCode::KeyZ, Key::Z),
    (KeyCode::F1, Key::F1),
    (KeyCode::F2, Key::F2),
    (KeyCode::F3, Key::F3),
    (KeyCode::F4, Key::F4),
    (KeyCode::F5, Key::F5),
    (KeyCode::F6, Key::F6),
    (KeyCode::F7, Key::F7),
    (KeyCode::F8, Key::F8),
    (KeyCode::F9, Key::F9),
    (KeyCode::F10, Key::F10),
    (KeyCode::F11, Key::F11),
    (KeyCode::F12, Key::F12),
    (KeyCode::F13, Key::F13),
    (KeyCode::F14, Key::F14),
    (KeyCode::F15, Key::F15),
    (KeyCode::ArrowDown, Key::Down),
    (KeyCode::ArrowLeft, Key::Left),
    (KeyCode::ArrowRight, Key::Right),
    (KeyCode::ArrowUp, Key::Up),
    (KeyCode::Quote, Key::Apostrophe),
    (KeyCode::Backquote, Key::Backquote),
    (KeyCode::Backslash, Key::Backslash),
    (KeyCode::Comma, Key::Comma),
    (KeyCode::Equal, Key::Equal),
    (KeyCode::BracketLeft, Key::LeftBracket),
    (KeyCode::Minus, Key::Minus),
    (KeyCode::Period, Key::Period),
    (KeyCode::BracketRight, Key::RightBracket),
    (KeyCode::Semicolon, Key::Semicolon),
    (KeyCode::Slash, Key::Slash),
    (KeyCode::Backspace, Key::Backspace),
    (KeyCode::Delete, Key::Delete),
    (KeyCode::End, Key::End),
    (KeyCode::Enter, Key::Enter),
    (KeyCode::Escape, Key::Escape),
    (KeyCode::Home, Key::Home),
    (KeyCode::Insert, Key::Insert),
    (KeyCode::ContextMenu, Key::Menu),
    (KeyCode::PageDown, Key::PageDown),
    (KeyCode::PageUp, Key::PageUp),
    (KeyCode::Pause, Key::Pause),
    (KeyCode::Space, Key::Space),
    (KeyCode::Tab, Key::Tab),
    (KeyCode::NumLock, Key::NumLock),
    (KeyCode::CapsLock, Key::CapsLock),
    (KeyCode::ScrollLock, Key::ScrollLock),
    (KeyCode::ShiftLeft, Key::LeftShift),
    (KeyCode::ShiftRight, Key::RightShift),
    (KeyCode::ControlLeft, Key::LeftCtrl),
    (KeyCode::ControlRight, Key::RightCtrl),
    (KeyCode::Numpad0, Key::NumPad0),
    (KeyCode::Numpad1, Key::NumPad1),
    (KeyCode::Numpad2, Key::NumPad2),
    (KeyCode::Numpad3, Key::NumPad3),
    (KeyCode::Numpad4, Key::NumPad4),
    (KeyCode::Numpad5, Key::NumPad5),
    (KeyCode::Numpad6, Key::NumPad6),
    (KeyCode::Numpad7, Key::NumPad7),
    (KeyCode::Numpad8, Key::NumPad8),
    (KeyCode::Numpad9, Key::NumPad9),
    (KeyCode::NumpadDecimal, Key::NumPadDot),
    (KeyCode::NumpadDivide, Key::NumPadSlash),
    (KeyCode::NumpadMultiply, Key::NumPadAsterisk),
    (KeyCode::NumpadSubtract, Key::NumPadMinus),
    (KeyCode::NumpadAdd, Key::NumPadPlus),
    (KeyCode::NumpadEnter, Key::NumPadEnter),
    (KeyCode::AltLeft, Key::LeftAlt),
    (KeyCode::AltRight, Key::RightAlt),
    (KeyCode::SuperLeft, Key::LeftSuper),
    (KeyCode::SuperRight, Key::RightSuper),
];

pub fn key_from_physical(key: PhysicalKey) -> Option<Key> {
    cps_host::keys::key_from_physical(key).map(from_cps_key)
}

#[derive(Clone, Debug, Default)]
pub struct Keyboard(pub(crate) cps_host::keys::Keyboard);

impl Keyboard {
    pub fn focused() -> Self {
        Keyboard(cps_host::keys::Keyboard::focused())
    }

    pub fn key(&mut self, key: PhysicalKey, down: bool, repeat: bool) {
        self.0.key(key, down, repeat);
    }

    pub fn text(&mut self, logical: &LogicalKey, text: Option<&str>, repeat: bool) {
        self.0.text(logical, text, repeat);
    }

    pub fn set_room_code_shortcuts(&mut self, copy: bool, paste: bool) {
        self.0.set_room_code_shortcuts(copy, paste);
    }

    #[cfg(test)]
    pub(crate) fn room_code_key(&mut self, logical: &LogicalKey, repeat: bool) -> bool {
        self.0.room_code_key(logical, repeat)
    }

    pub fn take_room_code_shortcut(&mut self) -> Option<RoomCodeShortcut> {
        self.0.take_room_code_shortcut()
    }

    pub fn focus(&mut self, focused: bool) {
        self.0.focus(focused);
    }

    pub fn take_typed(&mut self) -> Vec<TypedKey> {
        self.0.take_typed().into_iter().map(from_cps_typed).collect()
    }

    pub fn has_focus(&self) -> bool {
        self.0.has_focus()
    }

    pub fn is_down(&self, key: Key) -> bool {
        self.0.is_down(to_cps_key(key))
    }

    pub fn take_pressed(&mut self) -> Option<Key> {
        self.0.take_pressed().map(from_cps_key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bindings::{key_names, key_to_name, name_to_key, BindingsTable};

    #[test]
    fn every_binding_name_has_its_winit_key_and_no_two_codes_share_one() {
        for name in key_names() {
            let key = name_to_key(name).unwrap();
            let codes: Vec<_> = CODES.iter().filter(|&&(_, k)| k == key).collect();
            assert_eq!(codes.len(), 1, "{name}: {codes:?}");
            assert_eq!(from_cps_key(to_cps_key(key)), key);
        }
        assert_eq!(CODES.len(), key_names().count());
    }

    #[test]
    fn focus_and_room_code_shortcuts_delegate_to_cps_host() {
        let mut keys = Keyboard::focused();
        keys.key(PhysicalKey::Code(KeyCode::KeyA), true, false);
        assert!(keys.is_down(Key::A));
        assert_eq!(keys.take_pressed(), Some(Key::A));
        keys.focus(false);
        assert!(!keys.is_down(Key::A));
        keys.focus(true);
        keys.key(PhysicalKey::Code(KeyCode::ControlLeft), true, false);
        keys.set_room_code_shortcuts(true, false);
        assert!(keys.room_code_key(&LogicalKey::Character("c".into()), false));
        assert_eq!(keys.take_room_code_shortcut(), Some(RoomCodeShortcut::Copy));
        assert_eq!(key_to_name(key_from_physical(PhysicalKey::Code(KeyCode::KeyA)).unwrap()).unwrap(), "A");
        let defaults = BindingsTable::default();
        for (_, key) in defaults.entries() {
            assert!(CODES.iter().any(|&(_, k)| k == key), "{key:?}");
        }
    }
}
