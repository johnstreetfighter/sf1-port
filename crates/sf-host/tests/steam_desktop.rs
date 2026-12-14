//! Ticket #357: on a Steam Deck, Steam's Desktop action set turns the
//! built-in controls into keys (arrows, Enter) and the Steam Virtual Gamepad
//! (vendor 28de) sends nothing. The game notices: a Steam pad connected that
//! has sent no input since the start, while arrows or Enter arrive. The
//! watch is a pure step over the pads' frame, the claims and the keys.

use sf_engine::front::settings::Device;
use sf_host::input::{PadClaims, SteamDesktopWatch, STEAM_DESKTOP_NOTE, STEAM_VENDOR};
use sf_host::pads::{PadButton, PadFrame, PadState};

/// One frame with `pad` as `PAD 1`, made by `vendor`.
fn pad1(pad: PadState, vendor: u16) -> PadFrame {
    PadFrame {
        pads: [Some(pad), None],
        seen: [true, false],
        ids: [Some(0), None],
        vendors: [Some(vendor), None],
        ..PadFrame::default()
    }
}

/// `frames` in order, the claims updated first as the game does; whether
/// the notice is up after each.
fn run(frames: &[(PadFrame, bool)]) -> Vec<bool> {
    let mut claims = PadClaims::default();
    let mut watch = SteamDesktopWatch::default();
    frames
        .iter()
        .map(|(pads, keys)| {
            claims.update([Device::Auto; 2], pads, true);
            watch = watch.step(pads, &claims, *keys);
            watch.notice()
        })
        .collect()
}

#[test]
fn a_silent_steam_pad_with_keys_arriving_turns_the_notice_on() {
    let silent = pad1(PadState::default(), STEAM_VENDOR);
    let up = run(&[(silent, false), (silent, false), (silent, true), (silent, false)]);
    assert_eq!(up, [false, false, true, true], "on with the first key, and it stays on");
}

#[test]
fn a_steam_pad_that_sends_a_press_turns_it_off() {
    let silent = pad1(PadState::default(), STEAM_VENDOR);
    let cross = pad1(PadState::holding(&[PadButton::Cross]), STEAM_VENDOR);
    let up = run(&[(silent, false), (silent, true), (cross, false), (silent, true)]);
    assert_eq!(up, [false, true, false, false], "cleared by the press, and not back with more keys");
    let before = run(&[(silent, false), (cross, false), (silent, true)]);
    assert_eq!(before, [false, false, false], "a pad that has spoken never shows it");
}

#[test]
fn what_a_steam_pad_holds_when_first_seen_is_not_a_press() {
    let held = pad1(PadState::holding(&[PadButton::DpadDown]), STEAM_VENDOR);
    assert_eq!(run(&[(held, false), (held, true)]), [false, true], "the first frame is its baseline");
}

#[test]
fn a_real_keyboard_with_no_steam_pad_never_shows_it() {
    let up = run(&[(PadFrame::default(), true), (PadFrame::default(), true)]);
    assert_eq!(up, [false, false]);
}

#[test]
fn a_silent_pad_that_is_not_steams_never_shows_it() {
    let ds4 = pad1(PadState::default(), 0x054c);
    assert_eq!(run(&[(ds4, false), (ds4, true), (ds4, true)]), [false, false, false]);
}

#[test]
fn a_steam_pad_lost_takes_the_notice_with_it() {
    let silent = pad1(PadState::default(), STEAM_VENDOR);
    let gone = PadFrame { lost: [true, false], seen: [true, false], ..PadFrame::default() };
    assert_eq!(run(&[(silent, false), (silent, true), (gone, true)]), [false, true, false]);
}

#[test]
fn the_log_line_is_written_once_in_a_run() {
    let silent = pad1(PadState::default(), STEAM_VENDOR);
    let cross = pad1(PadState::holding(&[PadButton::Cross]), STEAM_VENDOR);
    let mut claims = PadClaims::default();
    let mut watch = SteamDesktopWatch::default();
    let mut notes = Vec::new();
    for (pads, keys) in [(silent, false), (silent, true), (silent, true), (cross, false), (silent, true)] {
        claims.update([Device::Auto; 2], &pads, true);
        watch = watch.step(&pads, &claims, keys);
        notes.push(watch.take_note());
    }
    assert_eq!(notes, [None, Some(STEAM_DESKTOP_NOTE), None, None, None]);
    assert_eq!(
        STEAM_DESKTOP_NOTE,
        "the Steam Virtual Gamepad sends nothing while keys arrive: Steam's Desktop action set?"
    );
}
