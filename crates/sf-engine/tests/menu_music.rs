//! Ticket #359: the main menu plays a bonus-stage tune, in every preset.
//!
//! The Jukebox's MENU row chooses it from the menu tracks: `0x3a` (the
//! power and timing stage's, the default), `0x3b` (the break-the-objects
//! stage's) or the two alternating. Both loop for ever in the driver, so the
//! alternation switches at each tune's first loop point (1080 and 1370
//! frames). The title theme `0x7e` never plays on the main menu, a mode's
//! music stops on the way back, and other screens' music is as it was.
//! Local ROMs only; each test skips without them.

#[path = "support/select.rs"]
mod select;

use std::path::Path;

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::front::settings::Settings;
use sf_engine::front::{sound, FrameInputs, GameSession};
use sf_engine::jukebox::{Jukebox, MENU_TRACKS};
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const FIGHT_LOOP: u32 = 0x3eafa;
const DOWN: usize = 2;
const UP: usize = 3;

fn assets() -> Option<Assets> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(load_assets(ROMS, MANIFEST).expect("local ROM set assembles"))
}

fn idle() -> FrameInputs {
    FrameInputs::default()
}

fn with(f: impl Fn(&mut FrameInputs)) -> FrameInputs {
    let mut i = FrameInputs::default();
    f(&mut i);
    i
}

fn tap(s: &mut GameSession, input: FrameInputs) {
    s.step(input);
    s.step(idle());
}

/// A session under `preset` whose Jukebox's menu track is entry `track`.
fn session(preset: RulesetPreset, track: usize) -> GameSession {
    let mut settings = Settings::default();
    let mut jukebox = Jukebox::default();
    jukebox.set_menu_index(track);
    settings.jukebox = jukebox;
    GameSession::new(assets().expect("ROMs"), MatchConfig::from_preset(preset)).with_settings(settings)
}

/// The commands the session latches over `frames` idle frames.
fn latches(s: &mut GameSession, frames: u32) -> Vec<u8> {
    (0..frames).map(|_| s.step(idle()).sound_latch).filter(|&l| l != sound::IDLE).collect()
}

/// Past the attract, open the main menu with Start.
fn open_main_menu(s: &mut GameSession) -> Vec<u8> {
    for _ in 0..200 {
        s.step(idle());
    }
    let mut seen = vec![s.step(with(|i| i.menu.start = true)).sound_latch];
    assert_eq!(s.screen(), "main menu");
    seen.extend(latches(s, 30));
    seen.retain(|&l| l != sound::IDLE);
    seen
}

fn to_fight_loop(s: &mut GameSession) {
    for _ in 0..3000 {
        if s.fight_machine().map(sf_engine::front::cabinet::flow_position) == Some(FIGHT_LOOP) {
            for _ in 0..4 {
                s.step(idle());
            }
            return;
        }
        s.step(idle());
    }
    panic!("the fight loop did not open");
}

/// Quit a fight and report the commands latched on the way back to the menu
/// the quit leads to (`menu` is its screen's name).
fn quit_and_listen(s: &mut GameSession, menu: &str) -> Vec<u8> {
    let mut seen = Vec::new();
    let mut step = |s: &mut GameSession, input: FrameInputs| {
        let out = s.step(input);
        if out.sound_latch != sound::IDLE {
            seen.push(out.sound_latch);
        }
    };
    step(s, with(|i| i.menu.start = true));
    assert_eq!(s.screen(), "pause");
    step(s, idle());
    for input in [
        with(|i| i.p1.directions[UP] = true),
        with(|i| i.menu.confirm = true),
        with(|i| i.p1.directions[0] = true),
        with(|i| i.menu.confirm = true),
    ] {
        step(s, input);
        step(s, idle());
    }
    for _ in 0..40 {
        step(s, idle());
    }
    assert_eq!(s.screen(), menu, "the quit leaves for {menu}");
    seen
}

/// Asserts the commands end with the stop and then the menu's tune, with the
/// title theme nowhere.
fn assert_stop_then(seen: &[u8], tune: u8, what: &str) {
    assert!(!seen.contains(&sound::TITLE_THEME), "{what}: the title theme never plays: {seen:02x?}");
    let stop = seen.iter().position(|&l| l == sound::STOP_MUSIC || l == sound::STOP_ALL);
    let start = seen.iter().rposition(|&l| l == tune);
    assert!(
        matches!((stop, start), (Some(a), Some(b)) if a < b),
        "{what}: the mode's music stops, then {tune:#x} plays: {seen:02x?}"
    );
}

#[test]
fn the_main_menu_plays_the_chosen_tune_in_every_preset() {
    if assets().is_none() {
        return;
    }
    let tunes = [0x3a, 0x3b, 0x3a];
    for preset in [RulesetPreset::Faithful1987, RulesetPreset::DefinitiveOverhaul] {
        for (track, tune) in tunes.into_iter().enumerate() {
            let mut s = session(preset, track);
            let seen = open_main_menu(&mut s);
            assert!(seen.contains(&tune), "{preset:?} track {} ({}): {tune:#x} plays: {seen:02x?}", track, MENU_TRACKS[track].key);
            assert!(!seen.contains(&sound::TITLE_THEME), "{preset:?}: no title theme");
        }
    }
}

#[test]
fn the_default_is_the_power_and_timing_tune_with_or_without_a_music_pack() {
    if assets().is_none() {
        return;
    }
    for pack in [false, true] {
        for preset in [RulesetPreset::Faithful1987, RulesetPreset::DefinitiveOverhaul] {
            let mut s = GameSession::new(assets().unwrap(), MatchConfig::from_preset(preset));
            s.set_title_theme_available(pack);
            let seen = open_main_menu(&mut s);
            assert!(seen.contains(&0x3a), "pack {pack}, {preset:?}: {seen:02x?}");
            assert!(!seen.contains(&sound::TITLE_THEME), "pack {pack}, {preset:?}: 0x7e stays off the main menu");
        }
    }
}

#[test]
fn alternating_moves_to_the_other_tune_at_each_first_loop_point() {
    if assets().is_none() {
        return;
    }
    let alternate = MENU_TRACKS.iter().position(|t| t.tunes.len() > 1).expect("an alternating track");
    for preset in [RulesetPreset::Faithful1987, RulesetPreset::DefinitiveOverhaul] {
        let mut s = session(preset, alternate);
        let mut seen = open_main_menu(&mut s);
        // 0x3a runs 1080 frames, 0x3b 1370, then 0x3a again.
        seen.extend(latches(&mut s, 1080 + 1370 + 1080 - 100));
        let tunes: Vec<u8> = seen.iter().copied().filter(|l| [0x3a, 0x3b].contains(l)).collect();
        assert_eq!(tunes, [0x3a, 0x3b, 0x3a], "{preset:?}: {seen:02x?}");
        assert!(seen.iter().filter(|&&l| l == sound::STOP_MUSIC).count() >= 2, "{preset:?}: each switch stops the tune first");
    }
}

#[test]
fn a_single_track_never_switches() {
    if assets().is_none() {
        return;
    }
    let mut s = session(RulesetPreset::DefinitiveOverhaul, 1);
    let mut seen = open_main_menu(&mut s);
    seen.extend(latches(&mut s, 1500));
    assert_eq!(seen.iter().filter(|&&l| l == 0x3b).count(), 1, "{seen:02x?}");
    assert!(!seen.contains(&0x3a));
}

fn arcade(s: &mut GameSession) {
    for _ in 0..200 {
        s.step(idle());
    }
    tap(s, with(|i| i.menu.start = true));
    tap(s, with(|i| i.menu.confirm = true)); // Single Player
    tap(s, with(|i| i.menu.confirm = true)); // Arcade
    select::confirm_fighter(s, with(|i| i.menu.confirm = true), tap);
    while s.screen() != "country select" {
        s.step(idle());
    }
    tap(s, with(|i| i.p1.buttons[0] = true));
    while s.screen() != "fight" {
        s.step(idle());
    }
    to_fight_loop(s);
}

fn versus(s: &mut GameSession) {
    for _ in 0..200 {
        s.step(idle());
    }
    tap(s, with(|i| i.menu.start = true));
    tap(s, with(|i| i.p1.directions[DOWN] = true));
    tap(s, with(|i| i.menu.confirm = true)); // Multi Player
    tap(s, with(|i| i.menu.confirm = true)); // Local
    select::confirm_fighter(s, with(|i| i.p1.buttons[0] = true), tap);
    select::confirm_fighter(s, with(|i| i.p2.buttons[0] = true), tap);
    while s.screen() != "country select" {
        s.step(idle());
    }
    tap(s, with(|i| i.p1.buttons[0] = true));
    while s.screen() != "fight" {
        s.step(idle());
    }
    to_fight_loop(s);
}

fn training(s: &mut GameSession) {
    for _ in 0..200 {
        s.step(idle());
    }
    tap(s, with(|i| i.menu.start = true));
    tap(s, with(|i| i.menu.confirm = true)); // Single Player
    tap(s, with(|i| i.p1.directions[DOWN] = true));
    tap(s, with(|i| i.menu.confirm = true)); // Training
    tap(s, with(|i| i.menu.confirm = true)); // CPU
    select::confirm_fighter(s, with(|i| i.menu.confirm = true), tap);
    select::confirm_fighter(s, with(|i| i.menu.confirm = true), GameSession::step);
    to_fight_loop(s);
}

#[test]
fn quitting_any_fight_stops_its_music_and_starts_the_menus() {
    if assets().is_none() {
        return;
    }
    type Start = fn(&mut GameSession);
    let modes: [(&str, Start, &str); 3] = [
        ("Arcade", arcade, "main menu"),
        ("Versus", versus, "main menu"),
        ("Training", training, "main menu"),
    ];
    for preset in [RulesetPreset::Faithful1987, RulesetPreset::DefinitiveOverhaul] {
        for (name, start, menu) in modes {
            let mut s = session(preset, 0);
            start(&mut s);
            // Some of the fight's own music has played by now.
            for _ in 0..120 {
                s.step(idle());
            }
            let seen = quit_and_listen(&mut s, menu);
            assert_stop_then(&seen, 0x3a, &format!("{name} {preset:?}"));
        }
    }
}

#[test]
fn the_menu_track_saves_loads_and_is_a_jukebox_row() {
    use sf_engine::front::jukebox::{JukeboxScreen, Row};
    use sf_engine::roster::MenuInput;
    // The default writes nothing; each other track round-trips by key.
    assert!(!Settings::default().jukebox.to_toml().contains("menu"));
    for track in 0..MENU_TRACKS.len() {
        let mut settings = Settings::default();
        settings.jukebox.set_menu_index(track);
        let back = Settings::from_toml(&settings.to_toml()).expect("loads");
        assert_eq!(back.jukebox.menu_index(), track, "{}", MENU_TRACKS[track].key);
    }
    assert!(Settings::from_toml("[jukebox]\nmenu = \"nonsense\"\n").is_err());
    // The MENU row sits under the global track and steps through the list, wrapping.
    let mut screen = JukeboxScreen::open(Jukebox::default(), vec![], vec![], vec![]);
    assert_eq!(screen.rows()[1], Row::Menu);
    screen.apply(MenuInput::Down);
    assert_eq!(screen.row(), Row::Menu);
    for track in 1..=MENU_TRACKS.len() {
        screen.apply(MenuInput::Right);
        assert_eq!(screen.jukebox().menu_index(), track % MENU_TRACKS.len());
    }
    assert_eq!(screen.value(Row::Menu), MENU_TRACKS[0].label);
}
