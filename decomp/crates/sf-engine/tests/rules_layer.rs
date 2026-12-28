//! The rules layer (SM11, ADR-0042): our rules run where the engine calls
//! them, at named points. Its first rule is the recovery input buffer: a
//! press made while the fighter cannot act comes out on his first free
//! frame, inside its window, and one kept at a round's end does not fire in
//! the next round. With the rule off the press is lost, as in 1987. Each is
//! seen through the read model. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::PlayerReading;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(
        sf_scenario::romset::load_assets(ROMS, MANIFEST)
            .expect("the local ROM set loads")
            .maincpu,
    )
}

/// The frames a part of a test is given before it fails.
const WITHIN: u32 = 3000;
/// The buffer's window in these tests.
const WINDOW: u8 = 3;
/// The first move a person's buttons pick.
const FIRST_ATTACK: u8 = 13;
/// The medium punch: the light one is over within the window.
const PUNCH: usize = 1;
const LIGHT_KICK: usize = 3;
/// Close enough for the punch to reach.
const CLOSE: i16 = 36;

fn fight(rom: &[u8], buffer: bool) -> PowerOnMachine {
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let config = MatchConfig::faithful()
        .with_recovery_input_buffer(buffer)
        .with_recovery_buffer_window(WINDOW);
    PowerOnMachine::start_fight(rom.to_vec(), Io::idle(), config, &start).expect("the fight begins")
}

fn p1(m: &PowerOnMachine) -> PlayerReading {
    *m.read().player(PlayerId::P1).expect("P1 fights")
}

/// A frame with P1 pressing `button`, if any, and the stick let go.
fn step(m: &mut PowerOnMachine, button: Option<usize>) {
    let mut buttons = [false; 6];
    if let Some(b) = button {
        buttons[b] = true;
    }
    m.set_p1_direction(false, false, false, false);
    m.set_p1_buttons(buttons);
    m.step();
    assert_eq!(m.unrecovered(), Vec::<u32>::new(), "nothing is noted");
}

/// Wait for P1 to stand free, then begin his punch: its move.
fn begin_a_punch(m: &mut PowerOnMachine) -> u8 {
    for _ in 0..WITHIN {
        if p1(m).current_move.name == Some("stance") {
            break;
        }
        step(m, None);
    }
    for _ in 0..2 {
        step(m, Some(PUNCH));
    }
    for _ in 0..4 {
        if p1(m).current_move.name != Some("stance") {
            break;
        }
        step(m, None);
    }
    let punch = p1(m).current_move;
    assert!(punch.slot >= FIRST_ATTACK, "the punch begins: {punch:?}");
    punch.slot
}

/// The frames until P1's move is no longer `slot`, pressing `button` for
/// two frames once `press_at` frames have gone. Returns the frames, and
/// the move that follows.
fn until_it_ends(m: &mut PowerOnMachine, slot: u8, press_at: Option<u32>) -> (u32, Option<&'static str>) {
    for frame in 0..WITHIN {
        let pressing = press_at.is_some_and(|at| (at..at + 2).contains(&frame));
        step(m, pressing.then_some(LIGHT_KICK));
        let now = p1(m).current_move;
        if now.slot != slot {
            return (frame, now.name);
        }
    }
    panic!("the move does not end");
}

#[test]
fn a_press_in_recovery_comes_out_on_the_first_free_frame() {
    let Some(rom) = rom() else { return };
    // How long the punch lasts, with nothing pressed in it.
    let mut m = fight(&rom, true);
    let punch = begin_a_punch(&mut m);
    let (lasts, after) = until_it_ends(&mut m, punch, None);
    assert_eq!(after, Some("stance"), "with nothing pressed he stands");
    assert!(lasts > u32::from(WINDOW) + 3, "the punch outlasts the window: {lasts}");

    // Pressed inside the window: the kick begins on the first free frame.
    let mut m = fight(&rom, true);
    let punch = begin_a_punch(&mut m);
    let press_at = lasts - u32::from(WINDOW);
    assert_eq!(until_it_ends(&mut m, punch, Some(press_at)), (lasts, Some("LK")));

    // Pressed before it: the press is too old, and he stands.
    let mut m = fight(&rom, true);
    let punch = begin_a_punch(&mut m);
    assert_eq!(until_it_ends(&mut m, punch, Some(0)), (lasts, Some("stance")));

    // With the rule off, a press in the attack is lost, as in 1987.
    let mut m = fight(&rom, false);
    let punch = begin_a_punch(&mut m);
    assert_eq!(until_it_ends(&mut m, punch, Some(press_at)), (lasts, Some("stance")));
}

/// P1 walks to Ken and punches until Ken is knocked out; as the last
/// punch lands he presses the kick, which the buffer keeps through the
/// screens between the rounds. It does not fire in the next round.
#[test]
fn a_press_kept_at_a_round_s_end_does_not_fire_in_the_next() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, true);
    let ken = |m: &PowerOnMachine| *m.read().player(PlayerId::P2).expect("Ken fights");
    let mut frames = 0;
    while !ken(&m).knocked_out {
        assert!(frames < WITHIN, "Ken is not knocked out");
        let apart = ken(&m).x - p1(&m).x;
        let tap = frames % 8 < 4 && apart.abs() <= CLOSE;
        let toward = apart.abs() > CLOSE;
        m.set_p1_direction(toward && apart > 0, toward && apart < 0, false, false);
        let mut buttons = [false; 6];
        buttons[PUNCH] = tap;
        m.set_p1_buttons(buttons);
        m.step();
        frames += 1;
    }
    assert!(p1(&m).current_move.slot >= FIRST_ATTACK, "the knock-out lands in P1's punch");
    step(&mut m, Some(LIGHT_KICK));
    step(&mut m, Some(LIGHT_KICK));
    assert!(m.rules().recovery_buffer[0].is_some(), "the kick is kept");
    let round = m.read().round;
    let mut frames = 0;
    while m.read().round == round {
        assert!(frames < WITHIN, "the next round does not begin");
        assert!(m.rules().recovery_buffer[0].is_some(), "the kick is kept until the round begins");
        step(&mut m, None);
        frames += 1;
    }
    // P1 presses nothing in the next round: no attack of his begins.
    for frame in 0..600 {
        let now = p1(&m).current_move;
        assert!(now.slot < FIRST_ATTACK, "frame {frame} of the next round: the kept press fires {now:?}");
        step(&mut m, None);
    }
}
