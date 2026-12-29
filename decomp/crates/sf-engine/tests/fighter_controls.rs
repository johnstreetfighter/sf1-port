//! A fighter's controls are his data (ADR-0048): each 1987 fighter has the
//! player handler's commands and strength tables as his own, the test
//! fighter has a command no 1987 fighter has, and a fighter with more
//! than 31 moves starts every one. They need the ROM set, and skip without
//! it.

mod tester;

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{Book, Controls, FighterData, Move, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };

/// Each of the twelve has the 1987 handler's controls as his own, loaded
/// from where the handler has them. Ryu and Ken, on the players' tables,
/// also have the normals cancels let a person cancel (ADR-0057).
#[test]
fn every_1987_fighter_has_the_handler_s_controls() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for fighter in TournamentFighter::ALL {
        let data = book.fighter(fighter).expect("loaded");
        let players = matches!(fighter, TournamentFighter::Ryu | TournamentFighter::Ken);
        assert_eq!(data.controls.cancels.is_empty(), !players, "{fighter:?}'s cancels");
        let handler = Controls { cancels: Vec::new(), ..data.controls.clone() };
        assert_eq!(handler, tester::controls_1987(), "{fighter:?}'s controls");
    }
    let sources = book.sources();
    for at in [0x4038e, 0x403a2, 0x403ba, 0x405b6, 0x405be, 0x40884, 0x4088c, 0x40976, 0x4097e] {
        assert!(sources.iter().any(|r| r.contains(&at)), "{at:#x} is read as typed data");
    }
}

/// The moves P1's fighter is seen in, as his kick is pressed and the
/// frames after, over a fight in which he makes a motion of back, down,
/// forward and a kick, again and again.
fn moves_seen(rom: &[u8], fighter: FighterData) -> std::collections::BTreeSet<u8> {
    let seats = [Some(Seat::Given(Box::new(fighter))), None];
    let mut m = PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), MatchConfig::faithful(), &VERSUS, seats)
        .expect("the fight begins");
    let mut seen = std::collections::BTreeSet::new();
    for f in 0..600u32 {
        let t = f % 60;
        m.set_p1_direction((8..16).contains(&t), t < 4, (4..8).contains(&t), false);
        m.set_p1_buttons([false, false, false, (10..12).contains(&t), false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        if (10..20).contains(&t) {
            seen.insert(m.read().player(PlayerId::P1).expect("P1").current_move.slot);
        }
    }
    seen
}

/// The test fighter's own command, back, down, forward and a kick, starts
/// his 32nd move; without it, the motion never does.
#[test]
fn the_test_fighter_s_own_command_starts_his_move() {
    let Some(rom) = rom() else { return };
    let own = tester::OWN_SPECIAL.0;
    assert!(moves_seen(&rom, tester::tester()).contains(&own), "his own special starts");
    let mut without = tester::tester();
    without.controls.commands.retain(|c| *c != tester::OWN_COMMAND);
    assert!(!moves_seen(&rom, without).contains(&own), "only his command starts it");
}

/// A fighter with 40 moves loads, and a command starts each of them: it
/// is seen as the command fires, where the same motion without the
/// command starts only the kick it picks.
#[test]
fn a_fighter_with_forty_moves_starts_every_one() {
    let Some(rom) = rom() else { return };
    let mut plain = tester::with_moves(40);
    plain.controls.commands.clear();
    let without = moves_seen(&rom, plain);
    let mut unstarted = Vec::new();
    for mv in 0..40u8 {
        let mut fighter = tester::with_moves(40);
        fighter.controls.commands = vec![lifted_engine::fighter_data::Command { special: Move(mv), ..tester::OWN_COMMAND }];
        if !moves_seen(&rom, fighter).contains(&mv) {
            unstarted.push(mv);
        }
    }
    assert_eq!(unstarted, Vec::<u8>::new(), "moves no command started");
    // Only the moves the motion makes anyway (the walks, the stance, the
    // kick it picks) could be seen without the command.
    assert!(without.len() <= 4, "the motion alone starts {without:?}");
}
