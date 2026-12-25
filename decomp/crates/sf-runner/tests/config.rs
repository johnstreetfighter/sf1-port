//! The config file's defaults and its errors.

use std::path::Path;

use sf_runner::config::{Config, DEFAULT_TEXT};
use sf_runner::controls::{LP, PLAYER_CONTROLS, START, UP};
use winit::keyboard::KeyCode;

#[test]
fn the_defaults_bind_every_control_and_resolve_the_rom_path() {
    let config = Config::defaults(Path::new("/games/sf"));
    assert_eq!(config.roms, Path::new("/games/sf").join("roms/sf"));
    assert_eq!((config.scale, config.fullscreen, config.vsync), (0, false, true));
    let keyboard = &config.bindings.keyboard;
    for player in 0..2 {
        for (i, control) in PLAYER_CONTROLS.iter().enumerate() {
            assert!(!keyboard.players[player][i].is_empty(), "P{} {control} has a key", player + 1);
            assert!(!config.bindings.pad.controls[i].is_empty(), "pad {control} has a button");
        }
    }
    assert_eq!(keyboard.players[0][UP], [KeyCode::KeyW]);
    assert_eq!(keyboard.players[1][LP], [KeyCode::Numpad4]);
    assert_eq!(keyboard.players[0][START], [KeyCode::Digit1]);
    assert_eq!(keyboard.quit, [KeyCode::Escape]);
    // No key does two things for the players.
    let mut seen = std::collections::HashSet::new();
    for key in keyboard.players.iter().flatten().flatten().chain(&keyboard.service) {
        assert!(seen.insert(*key), "{key:?} is bound twice");
    }
}

#[test]
fn several_keys_can_share_a_control_and_an_absolute_rom_path_stays() {
    let text = DEFAULT_TEXT
        .replace("up = [\"KeyW\"]", "up = [\"KeyW\", \"Space\"]")
        .replace("roms = \"roms/sf\"", "roms = \"/somewhere/sf.zip\"");
    let config = Config::parse(&text, Path::new("/games")).unwrap();
    assert_eq!(config.bindings.keyboard.players[0][UP], [KeyCode::KeyW, KeyCode::Space]);
    assert!(config.roms.ends_with("sf.zip"));
}

#[test]
fn unknown_names_and_settings_are_refused_with_where_they_are() {
    let bad_button = DEFAULT_TEXT.replace("lp = [\"West\"]", "lp = [\"Square\"]");
    let e = Config::parse(&bad_button, Path::new(".")).unwrap_err();
    assert_eq!(e, "[gamepad] lp: unknown button \"Square\"");
    let typo = DEFAULT_TEXT.replace("vsync = true", "vsink = true");
    let e = Config::parse(&typo, Path::new(".")).unwrap_err();
    assert!(e.contains("vsink"), "{e}");
}
