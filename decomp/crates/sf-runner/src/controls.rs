//! Controls: the names the config file uses for keys and pad buttons, the
//! bindings read from it, and the cabinet inputs that held keys and buttons
//! make. Pure, so the tests drive it without a window or a pad.

use std::collections::HashSet;

use gilrs::Button;
use winit::keyboard::KeyCode;

/// The controls each player has, in this order everywhere: the stick, the
/// six attack buttons, the coin slot and the start button.
pub const PLAYER_CONTROLS: [&str; 12] =
    ["up", "down", "left", "right", "lp", "mp", "hp", "lk", "mk", "hk", "coin", "start"];

pub const UP: usize = 0;
pub const DOWN: usize = 1;
pub const LEFT: usize = 2;
pub const RIGHT: usize = 3;
/// The first of the six attack buttons (LP, MP, HP, LK, MK, HK).
pub const LP: usize = 4;
pub const COIN: usize = 10;
pub const START: usize = 11;

/// How far a pad's left stick must lean to count as a direction.
pub const STICK_DEADZONE: f32 = 0.5;

/// What the config file binds the keyboard to.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct KeyboardBindings {
    /// Per player, per control of [`PLAYER_CONTROLS`].
    pub players: [[Vec<KeyCode>; 12]; 2],
    pub service: Vec<KeyCode>,
    pub quit: Vec<KeyCode>,
    pub fullscreen: Vec<KeyCode>,
}

/// What the config file binds each pad's buttons to (the first pad plays
/// P1, the second P2).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PadBindings {
    /// Per control of [`PLAYER_CONTROLS`].
    pub controls: [Vec<Button>; 12],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Bindings {
    pub keyboard: KeyboardBindings,
    pub pad: PadBindings,
}

/// The cabinet inputs held this frame.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Inputs {
    /// Per player, per control of [`PLAYER_CONTROLS`].
    pub players: [[bool; 12]; 2],
    pub service: bool,
}

/// What one pad is holding.
#[derive(Debug, Clone, Default)]
pub struct PadHeld {
    pub buttons: HashSet<Button>,
    /// The left stick (x right, y up), from -1 to 1.
    pub stick: (f32, f32),
}

impl Bindings {
    /// The cabinet inputs from the keys held and the pads' state (index 0
    /// plays P1, index 1 P2; further pads are ignored).
    pub fn inputs(&self, keys: &HashSet<KeyCode>, pads: &[PadHeld]) -> Inputs {
        let mut inputs = Inputs::default();
        for (player, controls) in self.keyboard.players.iter().enumerate() {
            for (i, bound) in controls.iter().enumerate() {
                inputs.players[player][i] |= bound.iter().any(|k| keys.contains(k));
            }
        }
        inputs.service = self.keyboard.service.iter().any(|k| keys.contains(k));
        for (player, pad) in pads.iter().take(2).enumerate() {
            for (i, bound) in self.pad.controls.iter().enumerate() {
                inputs.players[player][i] |= bound.iter().any(|b| pad.buttons.contains(b));
            }
            let (x, y) = pad.stick;
            inputs.players[player][UP] |= y >= STICK_DEADZONE;
            inputs.players[player][DOWN] |= y <= -STICK_DEADZONE;
            inputs.players[player][LEFT] |= x <= -STICK_DEADZONE;
            inputs.players[player][RIGHT] |= x >= STICK_DEADZONE;
        }
        inputs
    }
}

/// The keys the config file can name.
const KEYS: &[KeyCode] = {
    use KeyCode::*;
    &[
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN,
        KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
        Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
        Numpad0, Numpad1, Numpad2, Numpad3, Numpad4, Numpad5, Numpad6, Numpad7, Numpad8,
        Numpad9, NumpadAdd, NumpadSubtract, NumpadMultiply, NumpadDivide, NumpadDecimal,
        NumpadEnter, ArrowUp, ArrowDown, ArrowLeft, ArrowRight, Space, Enter, Tab, Backspace,
        Escape, ShiftLeft, ShiftRight, ControlLeft, ControlRight, AltLeft, AltRight, Comma,
        Period, Slash, Semicolon, Quote, BracketLeft, BracketRight, Backslash, Minus, Equal,
        Backquote, Insert, Delete, Home, End, PageUp, PageDown, F1, F2, F3, F4, F5, F6, F7, F8,
        F9, F10, F11, F12,
    ]
};

/// The pad buttons the config file can name.
const BUTTONS: &[Button] = {
    use Button::*;
    &[
        South, East, North, West, C, Z, LeftTrigger, LeftTrigger2, RightTrigger,
        RightTrigger2, Select, Start, Mode, LeftThumb, RightThumb, DPadUp, DPadDown,
        DPadLeft, DPadRight,
    ]
};

/// A key by its config name (winit's name for it, `KeyW`, `ArrowUp`, ...).
pub fn key(name: &str) -> Option<KeyCode> {
    KEYS.iter().copied().find(|k| format!("{k:?}") == name)
}

/// A pad button by its config name (gilrs's name for it, `South`, ...).
pub fn pad_button(name: &str) -> Option<Button> {
    BUTTONS.iter().copied().find(|b| format!("{b:?}") == name)
}

/// The keys `names` names, or the first name that is not a key.
pub fn keys(names: &[String]) -> Result<Vec<KeyCode>, String> {
    names.iter().map(|n| key(n).ok_or_else(|| n.clone())).collect()
}

/// The pad buttons `names` names, or the first name that is not one.
pub fn pad_buttons(names: &[String]) -> Result<Vec<Button>, String> {
    names.iter().map(|n| pad_button(n).ok_or_else(|| n.clone())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_winit_and_gilrs_names() {
        assert_eq!(key("KeyW"), Some(KeyCode::KeyW));
        assert_eq!(key("ArrowUp"), Some(KeyCode::ArrowUp));
        assert_eq!(key("Numpad4"), Some(KeyCode::Numpad4));
        assert_eq!(key("W"), None);
        assert_eq!(pad_button("South"), Some(Button::South));
        assert_eq!(pad_button("RightTrigger2"), Some(Button::RightTrigger2));
        assert_eq!(pad_button("A"), None);
    }

    #[test]
    fn held_keys_and_pads_make_the_cabinet_inputs() {
        let bindings = crate::config::Config::defaults(std::path::Path::new(".")).bindings;
        let keys: HashSet<KeyCode> = [KeyCode::KeyA, KeyCode::KeyU, KeyCode::Numpad3, KeyCode::Digit9]
            .into_iter()
            .collect();
        let pad = PadHeld {
            buttons: [Button::Start].into_iter().collect(),
            stick: (0.0, -0.8),
        };
        let inputs = bindings.inputs(&keys, &[PadHeld::default(), pad]);
        let mut p1 = [false; 12];
        p1[LEFT] = true;
        p1[LP] = true;
        let mut p2 = [false; 12];
        p2[LP + 5] = true; // HK, Numpad3
        p2[DOWN] = true;
        p2[START] = true;
        assert_eq!(inputs.players, [p1, p2]);
        assert!(inputs.service);
    }
}
