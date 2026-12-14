//! Ticket #357: the Steam Deck notice and first-launch tip. When the host
//! reports Steam's Desktop action set, a boxed notice in the ROM font and
//! the gold frame sits at the foot of the title screen and at the top of
//! the menus and the fight's pause screen, and goes as soon as the host clears it. With
//! `SteamDeck=1` the same advice shows once on the title screen at the
//! first launch, and the settings record that it was shown. The settings
//! tests run anywhere; the session tests need the local ROMs and skip
//! without them.

#[path = "support/select.rs"]
mod select;

use std::path::Path;

use sf_engine::config::{MatchConfig, RulesetPreset};
use sf_engine::front::deck_notice::{self, DeckNotice, BOX_COL, BOX_COLS, BOX_ROWS, BOX_ROW_MENUS, BOX_ROW_TITLE};
use sf_engine::front::settings::Settings;
use sf_engine::front::{FrameInputs, FrameOutput, GameSession, Transition};
use sf_video::compositor::{drawable, RomFont, TEXT_COLS, TEXT_ROWS};
use sf_video::render::{Frame, HEIGHT, WIDTH};
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const FIGHT_LOOP: u32 = 0x3eafa;
const DOWN: usize = 2;

#[test]
fn the_notice_and_the_tip_fit_inside_their_box_in_the_rom_font() {
    for row in [BOX_ROW_TITLE, BOX_ROW_MENUS] {
        assert!(BOX_COL + BOX_COLS <= TEXT_COLS && row + BOX_ROWS <= TEXT_ROWS, "the box is on the screen");
    }
    for notice in [DeckNotice::DesktopMode, DeckNotice::FirstLaunchTip] {
        let lines = notice.lines();
        assert_eq!(lines.len(), BOX_ROWS - 2, "a line a row inside the frame");
        for line in lines {
            assert!(line.chars().count() <= BOX_COLS - 2, "{line:?} fits inside the frame");
            assert!(line.chars().all(drawable), "{line:?} is all in the ROM font");
        }
    }
    assert_eq!(
        DeckNotice::DesktopMode.lines().join(" "),
        "STEAM DECK: CONTROLS ARE IN DESKTOP MODE. PRESS THE STEAM BUTTON, OPEN CONTROLLER SETTINGS AND CHOOSE THE GAMEPAD ACTION SET.",
    );
}

#[test]
fn the_tip_flag_round_trips_and_older_files_load_without_it() {
    assert!(!Settings::default().deck_tip_shown);
    let fresh = Settings::default().to_toml();
    assert!(!fresh.contains("deck_tip_shown"), "a file that never showed the tip carries no line for it");
    assert_eq!(Settings::from_toml(&fresh), Ok(Settings::default()), "an older file loads with the tip not shown");
    let shown = Settings { deck_tip_shown: true, ..Settings::default() };
    assert!(shown.to_toml().contains("\ndeck_tip_shown = true\n"));
    assert_eq!(Settings::from_toml(&shown.to_toml()), Ok(shown));
    assert!(Settings::from_toml("deck_tip_shown = yes\n").is_err());
}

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

fn tap(s: &mut GameSession, input: FrameInputs) -> FrameOutput {
    let out = s.step(input);
    s.step(idle());
    out
}

/// The box's cells of `frame`, from text row `row`.
fn box_area(frame: &Frame, row: usize) -> Vec<u32> {
    (row * 8..(row + BOX_ROWS) * 8)
        .flat_map(|y| (BOX_COL * 8..(BOX_COL + BOX_COLS) * 8).map(move |x| frame.argb[y * WIDTH + x]))
        .collect()
}

/// The box `notice` draws, alone: it covers its cells, so a frame that
/// shows it holds these pixels there whatever is underneath.
fn expected(a: &Assets, notice: DeckNotice, row: usize) -> Vec<u32> {
    let font = RomFont::new(&a.gfx4, &a.maincpu);
    let mut frame = Frame { argb: vec![0xff12_3456; WIDTH * HEIGHT] };
    deck_notice::draw(&font, &mut frame, notice, row);
    box_area(&frame, row)
}

/// Step until the title screen shows: the session draws the tip or the
/// notice only there on the attract.
fn to_title(s: &mut GameSession) -> FrameOutput {
    for _ in 0..3_000 {
        let out = s.step(idle());
        if s.deck_notice().is_some() {
            return out;
        }
    }
    panic!("the title screen never showed the box");
}

#[test]
fn the_desktop_notice_draws_on_the_title_the_menus_and_the_pause_screen_and_clears() {
    let (Some(a), Some(b)) = (assets(), assets()) else { return };
    let title_box = expected(&b, DeckNotice::DesktopMode, BOX_ROW_TITLE);
    let want = expected(&b, DeckNotice::DesktopMode, BOX_ROW_MENUS);
    let area = |frame: &Frame| box_area(frame, BOX_ROW_MENUS);
    let mut s = GameSession::new(a, MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul));
    s.set_steam_desktop(true);
    let title = to_title(&mut s);
    assert_eq!(s.deck_notice(), Some(DeckNotice::DesktopMode));
    assert!(box_area(&title.frame, BOX_ROW_TITLE) == title_box, "at the foot of the title screen");

    // The Main Menu, then Local's menu.
    let menu = tap(&mut s, with(|i| i.menu.start = true));
    assert_eq!(menu.transition, Some(Transition::OpenMainMenu));
    let out = s.step(idle());
    assert!(area(&out.frame) == want, "on the Main Menu");
    tap(&mut s, with(|i| i.p1.directions[DOWN] = true));
    tap(&mut s, with(|i| i.menu.confirm = true));
    let out = s.step(idle());
    assert!(area(&out.frame) == want, "on {}", out.screen);

    // Cleared at once, with no restart.
    s.set_steam_desktop(false);
    let out = s.step(idle());
    assert_eq!(s.deck_notice(), None);
    assert!(area(&out.frame) != want, "gone from {}", out.screen);
    s.set_steam_desktop(true);

    // A Local fight: no box while it is fought, the box on its pause screen.
    tap(&mut s, with(|i| i.menu.confirm = true));
    select::confirm_fighter(&mut s, with(|i| i.p1.buttons[0] = true), tap);
    select::confirm_fighter(&mut s, with(|i| i.p2.buttons[0] = true), tap);
    while s.screen() != "country select" {
        s.step(idle());
    }
    tap(&mut s, with(|i| i.p1.buttons[0] = true));
    let mut t = 0;
    while s.fight_machine().map(sf_engine::front::cabinet::flow_position) != Some(FIGHT_LOOP) {
        s.step(idle());
        t += 1;
        assert!(t < 3_000, "the fight loop");
    }
    let fought = s.step(idle());
    assert_eq!(s.deck_notice(), None, "not over the fight itself");
    assert!(area(&fought.frame) != want);
    let paused = s.step(with(|i| i.menu.start = true));
    assert_eq!(paused.screen, "pause");
    assert_eq!(s.deck_notice(), Some(DeckNotice::DesktopMode));
    assert!(area(&paused.frame) == want, "on the pause screen");
}

#[test]
fn the_first_launch_tip_shows_once_on_a_deck_and_never_without_one() {
    let (Some(a), Some(b), Some(c), Some(d)) = (assets(), assets(), assets(), assets()) else { return };
    let want = expected(&d, DeckNotice::FirstLaunchTip, BOX_ROW_TITLE);

    // The first launch on a Deck: the tip on the title, recorded.
    let mut s = GameSession::new(a, MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul));
    s.set_steam_deck(true);
    let title = to_title(&mut s);
    assert_eq!(s.deck_notice(), Some(DeckNotice::FirstLaunchTip));
    assert!(box_area(&title.frame, BOX_ROW_TITLE) == want);
    assert!(title.settings_changed, "the settings are saved with the flag");
    assert!(s.settings().deck_tip_shown);
    // Gone once the player leaves the title, and not back on it.
    tap(&mut s, with(|i| i.menu.start = true));
    assert_eq!(s.deck_notice(), None, "not on the menu");
    tap(&mut s, with(|i| i.menu.back = true));
    for _ in 0..3_000 {
        s.step(idle());
        assert_eq!(s.deck_notice(), None, "not on the title again this run");
    }

    // The next launch reads the flag: no tip.
    let saved = s.settings().clone();
    let mut s = GameSession::new(b, MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul)).with_settings(saved);
    s.set_steam_deck(true);
    for _ in 0..3_000 {
        assert!(!s.step(idle()).settings_changed);
        assert_eq!(s.deck_notice(), None, "never again");
    }

    // Without `SteamDeck=1`, never.
    let mut s = GameSession::new(c, MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul));
    for _ in 0..3_000 {
        assert!(!s.step(idle()).settings_changed);
        assert_eq!(s.deck_notice(), None);
    }
    assert!(!s.settings().deck_tip_shown);
}
