//! Snapshots and the hash, fit for going back and playing again (SM13,
//! ADR-0044). A fight of three, with a rule on and a fighter from outside
//! the ROM, is saved part way. Restored, into the machine it came from or
//! into another one, and
//! replayed with the same inputs, it is the unbroken run, frame for frame,
//! through the read model, the hash and the sound latch. Two machines that
//! differ in anything the fight reads hash apart, and equal ones hash the
//! same. A fight whose seats are in styles (ADR-0065) keeps them through a
//! restore. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::{MatchConfig, Preset};
use lifted_engine::direct::{Country, DirectStart, Driver, Entrant, Players, Seat, Side};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{FighterData, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, ReadModel};
use lifted_engine::style::Style;
use lifted_engine::tasks::Io;

mod tester;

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

/// The frames the fight is given to begin.
const WITHIN: u32 = 6000;
/// The frames played after the fight begins, and the one saved at.
const PLAYED: u32 = 900;
const SAVED_AT: u32 = 300;
const WINDOW: u8 = 3;
const ALL: [PlayerId; 3] = [PlayerId::P1, PlayerId::P2, PlayerId::Cpu];

fn config() -> MatchConfig {
    MatchConfig::faithful()
        .with_recovery_input_buffer(true)
        .with_recovery_buffer_window(WINDOW)
}

fn start() -> DirectStart {
    DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    }
}

/// Ryu, a person's, alone on the left; on the right the test fighter, the
/// other person's, and `third`, the CPU's.
fn three_with(rom: &[u8], given: FighterData, third: TournamentFighter) -> PowerOnMachine {
    let entrants = [
        Entrant { seat: Seat::Fighter(TournamentFighter::Ryu), side: Side::Left, driver: Driver::Person },
        Entrant { seat: Seat::Given(Box::new(given)), side: Side::Right, driver: Driver::Person },
        Entrant { seat: Seat::Fighter(third), side: Side::Right, driver: Driver::Cpu },
    ];
    PowerOnMachine::start_lineup(rom.to_vec(), Io::idle(), config(), &start(), entrants)
        .expect("the fight begins")
}

fn three(rom: &[u8], given: FighterData) -> PowerOnMachine {
    three_with(rom, given, TournamentFighter::Retsu)
}

/// Ryu against Ken under Definitive Overhaul, which seats styles, the
/// people's named as `styles` says.
fn styled(rom: &[u8], styles: [Option<Style>; 2]) -> PowerOnMachine {
    let config = MatchConfig::from_preset(Preset::DefinitiveOverhaul);
    PowerOnMachine::start_fight_styled(rom.to_vec(), Io::idle(), config, &start(), [None, None], styles)
        .expect("the fight begins")
}

/// The people's inputs at a frame, the same however often it is played:
/// both walk in and press their punches, the stick let go now and then.
fn press(m: &mut PowerOnMachine, frame: u32) {
    let walking = frame % 90 < 60;
    let mut buttons = [false; 6];
    buttons[usize::from(frame.is_multiple_of(3))] = frame % 12 < 2;
    m.set_p1_direction(walking, false, false, false);
    m.set_p1_buttons(buttons);
    m.set_p2_direction(false, walking, frame % 45 > 40, false);
    m.set_p2_buttons(buttons);
    m.step();
}

fn until_the_fight(m: &mut PowerOnMachine) {
    for _ in 0..WITHIN {
        let read = m.read();
        if read.place == Place::Fight && ALL.iter().all(|&who| read.player(who).is_some()) {
            return;
        }
        m.step();
    }
    panic!("the fight with all three begins");
}

/// What one frame gives: the reading, the hash, the sound latch's writes,
/// and the people whose press the rule keeps.
#[derive(Debug, PartialEq)]
struct Seen {
    read: ReadModel,
    hash: u64,
    latch: Vec<(u8, u32)>,
    kept: usize,
}

fn seen(m: &PowerOnMachine) -> Seen {
    Seen {
        read: m.read(),
        hash: m.gameplay_hash(),
        latch: m.latch_writes().iter().map(|w| (w.value, w.cycles)).collect(),
        kept: m.save_snapshot().rules.recovery_buffer.iter().flatten().count(),
    }
}

fn replay(m: &mut PowerOnMachine) -> Vec<Seen> {
    (SAVED_AT..PLAYED)
        .map(|frame| {
            press(m, frame);
            seen(m)
        })
        .collect()
}

fn compare(what: &str, unbroken: &[Seen], replayed: &[Seen]) {
    assert_eq!(unbroken.len(), replayed.len());
    for (i, (a, b)) in unbroken.iter().zip(replayed).enumerate() {
        assert_eq!(a, b, "{what}: frame {} after the save is the unbroken run's", i + 1);
    }
}

#[test]
fn a_restored_fight_of_three_replays_as_the_unbroken_run() {
    let Some(rom) = rom() else { return };
    let mut m = three(&rom, tester::tester());
    until_the_fight(&mut m);
    let whole = m.read().player(PlayerId::P1).expect("Ryu").health;
    for frame in 0..SAVED_AT {
        press(&mut m, frame);
    }
    let saved = m.save_snapshot();
    let at_save = m.gameplay_hash();
    let unbroken = replay(&mut m);

    let hurt = |s: &Seen| {
        ALL.iter()
            .filter(|&&who| s.read.player(who).is_some_and(|p| p.health < whole))
            .count()
    };
    assert!(unbroken.iter().any(|s| hurt(s) > 0), "the fight after the save lands hits");
    assert!(unbroken.iter().any(|s| !s.latch.is_empty()), "and plays sound");
    assert!(unbroken.iter().any(|s| s.kept > 0), "and the rule keeps a press");

    m.restore_snapshot(&saved);
    assert_eq!(m.gameplay_hash(), at_save, "the restored machine hashes as it did at the save");
    compare("restored into its own machine", &unbroken, &replay(&mut m));

    // Another machine, a 1987 fight of two with no rule and no fighter
    // from outside the ROM: the snapshot brings all of it.
    let mut other = PowerOnMachine::start_fight(rom.clone(), Io::idle(), MatchConfig::faithful(), &start())
        .expect("the other fight begins");
    other.restore_snapshot(&saved);
    assert_eq!(other.gameplay_hash(), at_save, "another machine restored hashes as the saved one");
    compare("restored into another machine", &unbroken, &replay(&mut other));
    assert_eq!(other.unrecovered(), Vec::<u32>::new(), "nothing is noted");
}

#[test]
fn the_hash_tells_apart_what_the_fight_reads() {
    let Some(rom) = rom() else { return };
    let (mut a, mut b) = (three(&rom, tester::tester()), three(&rom, tester::tester()));
    assert_eq!(a.gameplay_hash(), b.gameplay_hash(), "two machines started alike hash the same");
    until_the_fight(&mut a);
    until_the_fight(&mut b);
    for frame in 0..60 {
        press(&mut a, frame);
        press(&mut b, frame);
        assert_eq!(a.gameplay_hash(), b.gameplay_hash(), "and go on hashing the same, frame {frame}");
    }

    let plain = three(&rom, tester::tester());
    let mut stronger = tester::tester();
    stronger.damage[0].damage += 1;
    assert_ne!(
        plain.gameplay_hash(),
        three(&rom, stronger).gameplay_hash(),
        "a start that differs only in one number of the given fighter's data hashes apart"
    );
    assert_ne!(
        plain.gameplay_hash(),
        three_with(&rom, tester::tester(), TournamentFighter::Ken).gameplay_hash(),
        "a different third fighter hashes apart"
    );
    let mut off = plain.clone();
    off.set_match_config(MatchConfig::faithful());
    assert_ne!(plain.gameplay_hash(), off.gameplay_hash(), "the rule off hashes apart");
}

#[test]
fn a_restored_fight_keeps_each_seat_s_style() {
    let Some(rom) = rom() else { return };
    let mut m = styled(&rom, [Some(Style::ARCADE_1987), None]);
    for frame in 0..SAVED_AT {
        press(&mut m, frame);
    }
    let saved = m.save_snapshot();
    let at_save = m.gameplay_hash();
    let unbroken = replay(&mut m);

    // Restored into a 1987 fight, which seats nobody and names no style.
    let mut other = PowerOnMachine::start_fight(rom.clone(), Io::idle(), MatchConfig::faithful(), &start())
        .expect("the other fight begins");
    other.restore_snapshot(&saved);
    assert_eq!(other.gameplay_hash(), at_save, "the restored machine hashes as the saved one");
    let style = |m: &PowerOnMachine, who| m.read().player(who).expect("in the fight").style;
    assert_eq!(
        [style(&other, PlayerId::P1), style(&other, PlayerId::P2)],
        [Some(Style::ARCADE_1987), Some(Style::SF1_PLUS)],
        "each seat keeps its style"
    );
    compare("a fight in styles restored into a 1987 one", &unbroken, &replay(&mut other));
}

#[test]
fn the_hash_tells_apart_a_seat_s_style() {
    let Some(rom) = rom() else { return };
    let named_none = styled(&rom, [None, None]);
    assert_eq!(
        named_none.gameplay_hash(),
        styled(&rom, [Some(Style::SF1_PLUS), Some(Style::SF1_PLUS)]).gameplay_hash(),
        "naming SF1+ is naming nothing"
    );
    assert_ne!(
        named_none.gameplay_hash(),
        styled(&rom, [None, Some(Style::ARCADE_1987)]).gameplay_hash(),
        "a start that differs only in one seat's style hashes apart"
    );
}
