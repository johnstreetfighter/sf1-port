//! A fighter from outside the ROM (SM9, ADR-0041): a small test fighter,
//! written here as typed data and not loaded from the ROM, plays P1's side
//! of a versus fight started directly, against Ken. He walks, lands a
//! punch, takes one and is knocked out, which ends the round, and the read
//! model shows all of it. Nothing of his is read from the ROM: a place his
//! data lacks would be noted, and the fight would stop there. The rest of
//! the fight is the ROM's. It needs the ROM set, and skips without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{FighterData, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place as Where, ReadModel};
use lifted_engine::tasks::Io;

mod tester;
use tester::*;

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

/// The frames each part of the fight is given before the test fails.
const WITHIN: u32 = 1200;
/// Close enough for his punch to reach Ken, and Ken's to reach him.
const CLOSE: i16 = 36;

struct Fight {
    machine: PowerOnMachine,
    frames: u32,
}

impl Fight {
    fn read(&self) -> ReadModel {
        self.machine.read()
    }

    fn x(&self, who: PlayerId) -> i16 {
        self.read().player(who).expect("in the fight").x
    }

    fn health(&self, who: PlayerId) -> u16 {
        self.read().player(who).expect("in the fight").health
    }

    fn apart(&self) -> i16 {
        (self.x(PlayerId::P2) - self.x(PlayerId::P1)).abs()
    }

    /// A frame with P1's stick and buttons, and P2's: the right and the
    /// light punch each.
    fn step(&mut self, p1: (bool, bool), p2: (bool, bool)) {
        let m = &mut self.machine;
        m.set_p1_direction(p1.0, false, false, false);
        m.set_p1_buttons([p1.1, false, false, false, false, false]);
        m.set_p2_direction(false, p2.0, false, false);
        m.set_p2_buttons([p2.1, false, false, false, false, false]);
        m.step();
        self.frames += 1;
        assert_eq!(self.machine.unrecovered(), Vec::<u32>::new(), "frame {}", self.frames);
    }

    /// Step until `done`, giving each frame's inputs by `inputs`.
    fn until(
        &mut self,
        what: &str,
        mut inputs: impl FnMut(&Fight) -> ((bool, bool), (bool, bool)),
        done: impl Fn(&Fight) -> bool,
    ) {
        let from = self.frames;
        while !done(self) {
            assert!(self.frames - from < WITHIN, "{what}: not within {WITHIN} frames");
            let (p1, p2) = inputs(self);
            self.step(p1, p2);
        }
    }
}

/// A button tapped: held four frames, then let go four.
fn tap(frames: u32) -> bool {
    frames % 8 < 4
}

#[test]
fn a_fighter_from_outside_the_rom_plays_a_fight() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let machine = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, [Some(Seat::Given(Box::new(tester()))), None])
        .expect("the fight begins");
    let mut fight = Fight { machine, frames: 0 };
    let read = fight.read();
    assert_eq!(read.place, Where::Fight);
    let (p1, p2) = (read.player(PlayerId::P1).unwrap(), read.player(PlayerId::P2).unwrap());
    assert_eq!(p1.fighter, None, "he is none of the twelve of 1987");
    assert_eq!(p2.fighter, Some(TournamentFighter::Ken));
    // His frames are counted in his own streams (ADR-0045): his stance's first.
    assert_eq!(p1.current_move.frame, Some(1), "his frames are his data's to count");

    // He walks: holding the stick toward Ken moves him.
    let from = fight.x(PlayerId::P1);
    fight.until("he walks", |_| ((true, false), (false, false)), |f| f.x(PlayerId::P1) > from);
    assert_eq!(fight.read().player(PlayerId::P1).unwrap().current_move.slot, 2);

    // He lands a hit: near enough, his punch takes Ken's health.
    let kens = fight.health(PlayerId::P2);
    fight.until(
        "he lands a hit",
        |f| {
            let near = f.apart() <= CLOSE;
            ((!near, near && tap(f.frames)), (false, false))
        },
        |f| f.health(PlayerId::P2) < kens,
    );
    assert_eq!(fight.health(PlayerId::P2), kens - u16::from(PUNCH_DAMAGE), "his damage");

    // He takes one, and goes on taking them until he is knocked out,
    // which ends the round.
    let his = fight.health(PlayerId::P1);
    fight.until(
        "he takes a hit",
        |f| {
            let near = f.apart() <= CLOSE;
            ((false, false), (!near, near && tap(f.frames)))
        },
        |f| f.health(PlayerId::P1) < his,
    );
    assert!(fight.read().player(PlayerId::P1).unwrap().current_move.slot >= *REACTIONS.start());
    fight.until(
        "he is knocked out, which ends the round",
        |f| {
            let near = f.apart() <= CLOSE;
            ((false, false), (!near, near && tap(f.frames)))
        },
        |f| f.read().round_winner.is_some(),
    );
    let him = fight.read().player(PlayerId::P1).copied().unwrap();
    assert!(him.knocked_out && him.health == 0);
    assert!(KNOCK_OUTS.contains(&him.current_move.slot), "his knock-out");
    assert_eq!(fight.read().round_winner, Some(PlayerId::P2));
}

/// With his damage left out, his punch names an entry he lacks: the fight
/// notes it when the punch lands, which stops every run of the engine.
#[test]
fn a_fighter_without_his_damage_is_noted() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let fighter = FighterData {
        damage: Vec::new(),
        ..tester()
    };
    let mut m = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, [Some(Seat::Given(Box::new(fighter))), None])
        .expect("the fight begins");
    for frame in 0..WITHIN {
        let read = m.read();
        let apart = (read.player(PlayerId::P2).unwrap().x - read.player(PlayerId::P1).unwrap().x).abs();
        m.set_p1_direction(apart > CLOSE, false, false, false);
        m.set_p1_buttons([apart <= CLOSE && tap(frame), false, false, false, false, false]);
        m.step();
        if !m.unrecovered().is_empty() {
            return;
        }
    }
    panic!("his punch landed without his damage being noted");
}

/// He plays P2's side as well (SM10): Ryu walks in and punches him until
/// he is knocked out, which ends the round, with nothing noted.
#[test]
fn a_fighter_from_outside_the_rom_plays_p2() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let seats = [None, Some(Seat::Given(Box::new(tester())))];
    let mut m = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, seats)
        .expect("the fight begins");
    let read = m.read();
    assert_eq!(read.player(PlayerId::P1).unwrap().fighter, Some(TournamentFighter::Ryu));
    assert_eq!(read.player(PlayerId::P2).unwrap().fighter, None);
    for frame in 0..4 * WITHIN {
        let read = m.read();
        if read.round_winner.is_some() {
            break;
        }
        let ahead = read.player(PlayerId::P2).unwrap().x - read.player(PlayerId::P1).unwrap().x;
        // Toward him, wherever he is.
        let walk = ahead.abs() > CLOSE;
        m.set_p1_direction(walk && ahead > 0, walk && ahead < 0, false, false);
        m.set_p1_buttons([!walk && tap(frame), false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {frame}");
    }
    let read = m.read();
    assert_eq!(read.round_winner, Some(PlayerId::P1));
    assert!(read.player(PlayerId::P2).unwrap().knocked_out);
}
