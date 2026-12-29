//! The sound follows a restore (SM13, ADR-0044): the frames the sound
//! hears of a fight that is saved, played on, restored and replayed are
//! the unbroken run's, frame for frame, whether the restore goes back past
//! what the sound has heard or not. It needs the ROM set, and skips
//! without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;

use lifted_audio::live::LatchFrame;
use sf_engine::front::FrameInputs;
use sf_host::lifted::direct::{Country, DirectStart, Players};
use sf_host::lifted::{self, LiftedGame};
use sf_host::lifted_sound::LatchHold;

const ROMS: &str = "../../tools/reference/local/roms/sf";

/// The frames the sound waits behind the game, and the frames played.
const HOLD: u32 = 8;
const PLAYED: u32 = 600;
const SAVED_AT: u32 = 200;

fn fight() -> Option<LiftedGame> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    let start = DirectStart {
        players: Players::OnePlayer,
        country: Country::Japan,
        random: None,
    };
    Some(lifted::load_fight(Path::new(ROMS), &start, MatchConfig::faithful()).expect("the fight starts").0)
}

/// P1's inputs at a frame, the same however often it is played.
fn inputs(frame: u32) -> FrameInputs {
    let mut inputs = FrameInputs::default();
    inputs.p1.directions[0] = frame % 80 < 50;
    inputs.p1.buttons[usize::from(frame.is_multiple_of(2))] = frame % 10 < 2;
    inputs
}

/// The frames the sound hears when the game plays `frames` and the hold
/// gives them on.
fn play(game: &mut LiftedGame, hold: &mut LatchHold, frames: std::ops::Range<u32>, heard: &mut Vec<LatchFrame>) {
    for frame in frames {
        heard.extend(hold.push(game.step(&inputs(frame))));
    }
}

fn unbroken() -> Option<Vec<LatchFrame>> {
    let mut game = fight()?;
    let mut hold = LatchHold::new(HOLD);
    let mut heard = Vec::new();
    play(&mut game, &mut hold, 0..PLAYED, &mut heard);
    Some(heard)
}

/// Play to the save, on for `ahead` frames, back to the save, and replay.
fn restored(ahead: u32) -> Vec<LatchFrame> {
    let mut game = fight().expect("the ROM set");
    let mut hold = LatchHold::new(HOLD);
    let mut heard = Vec::new();
    play(&mut game, &mut hold, 0..SAVED_AT, &mut heard);
    let saved = game.save_snapshot();
    play(&mut game, &mut hold, SAVED_AT..SAVED_AT + ahead, &mut heard);
    game.restore_snapshot(&saved);
    hold.restore(game.frame());
    play(&mut game, &mut hold, SAVED_AT..PLAYED, &mut heard);
    heard
}

#[test]
fn after_a_restore_the_sound_hears_the_unbroken_runs_frames() {
    let Some(unbroken) = unbroken() else { return };
    assert!(unbroken.iter().any(|f| !f.writes.is_empty()), "the fight plays sound");
    let numbers: Vec<u32> = unbroken.iter().map(|f| f.frame).collect();
    assert!(numbers.windows(2).all(|w| w[1] == w[0] + 1), "the sound hears each frame once, in order");
    for ahead in [HOLD / 2, HOLD * 6] {
        let heard = restored(ahead);
        assert_eq!(heard.len(), unbroken.len(), "{ahead} frames on and back: as many frames heard");
        for (a, b) in unbroken.iter().zip(&heard) {
            assert_eq!(a, b, "{ahead} frames on and back: frame {} is heard as in the unbroken run", a.frame);
        }
    }
}
