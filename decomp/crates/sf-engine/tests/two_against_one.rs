//! A third fighter in a fight (SM12, ADR-0043): a fight started directly
//! holds three fighters, two on one side, each seated with his side and
//! who drives him: a person's stick or the CPU, which can drive more than
//! one. The read model gives all three. A side is out of the round when all
//! its fighters are down, and a fighter's attacks never hurt his own side.
//! Nothing is noted on any frame. They need the ROM set, and skip without
//! it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Driver, Entrant, Players, Seat, Side};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::TournamentFighter::{self, *};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, PlayerReading};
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
const WITHIN: u32 = 6000;
/// Close enough for the medium punch to reach.
const CLOSE: i16 = 36;
/// The medium punch.
const PUNCH: usize = 1;
/// The frames the round is watched for after a fighter falls.
const AFTER: u32 = 240;
/// Farther than any attack of the CPU's reaches.
const FAR: i16 = 80;
const ALL: [PlayerId; 3] = [PlayerId::P1, PlayerId::P2, PlayerId::Cpu];

fn entrant(fighter: TournamentFighter, side: Side, driver: Driver) -> Entrant {
    Entrant {
        seat: Seat::Fighter(fighter),
        side,
        driver,
    }
}

fn lineup(rom: &[u8], entrants: [Entrant; 3]) -> PowerOnMachine {
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    PowerOnMachine::start_lineup(rom.to_vec(), Io::idle(), MatchConfig::faithful(), &start, entrants)
        .expect("the fight begins")
}

fn reading(m: &PowerOnMachine, who: PlayerId) -> PlayerReading {
    *m.read().player(who).unwrap_or_else(|| panic!("{who:?} is in the fight"))
}

/// What P1 and P2 do in a frame: walk right or left, and press the medium
/// punch.
#[derive(Clone, Copy, Default)]
struct Does {
    right: bool,
    left: bool,
    punch: bool,
}

fn step(m: &mut PowerOnMachine, p1: Does, p2: Does) {
    let buttons = |d: Does| {
        let mut b = [false; 6];
        b[PUNCH] = d.punch;
        b
    };
    m.set_p1_direction(p1.right, p1.left, false, false);
    m.set_p1_buttons(buttons(p1));
    m.set_p2_direction(p2.right, p2.left, false, false);
    m.set_p2_buttons(buttons(p2));
    m.step();
    assert_eq!(m.unrecovered(), Vec::<u32>::new(), "nothing is noted");
}

/// Walk toward `target` and tap the punch once close.
fn press_on(m: &PowerOnMachine, me: PlayerId, target: PlayerId, frame: u32) -> Does {
    let (me, target) = (reading(m, me), reading(m, target));
    let close = (target.x - me.x).abs() <= CLOSE;
    Does {
        right: !close && target.x > me.x,
        left: !close && target.x < me.x,
        punch: close && frame % 8 < 2,
    }
}

fn until_the_fight(m: &mut PowerOnMachine) {
    for _ in 0..WITHIN {
        if m.read().place == Place::Fight && ALL.iter().all(|&who| m.read().player(who).is_some()) {
            return;
        }
        step(m, Does::default(), Does::default());
    }
    panic!("the fight with all three begins");
}

#[test]
fn two_against_one_is_read_and_ends_when_the_one_is_down() {
    let Some(rom) = rom() else { return };
    let mut m = lineup(
        &rom,
        [
            entrant(Ryu, Side::Left, Driver::Person),
            entrant(Ken, Side::Left, Driver::Cpu),
            entrant(Retsu, Side::Right, Driver::Cpu),
        ],
    );
    until_the_fight(&mut m);
    let read = m.read();
    assert_eq!(read.players.iter().flatten().count(), 3, "the read model gives all three");
    let [ryu, ken, retsu] = ALL.map(|who| reading(&m, who));
    assert_eq!(
        [ryu.fighter, ken.fighter, retsu.fighter],
        [Some(Ryu), Some(Ken), Some(Retsu)]
    );
    assert!(ryu.x < retsu.x && ken.x < retsu.x, "the pair start on the left: {ryu:?} {ken:?} {retsu:?}");
    let round = read.round;
    let full = retsu.health;
    let mut hurt = false;
    let mut ken_acts = false;
    for frame in 0..WITHIN {
        if m.read().round != round {
            break;
        }
        let p1 = press_on(&m, PlayerId::P1, PlayerId::Cpu, frame);
        step(&mut m, p1, Does::default());
        hurt |= reading(&m, PlayerId::Cpu).health < full;
        // The CPU drives him: he leaves his stance.
        ken_acts |= m.read().place == Place::Fight && reading(&m, PlayerId::P2).current_move.slot > 1;
    }
    assert!(hurt, "the lone fighter is hit");
    assert!(ken_acts, "the CPU drives Ken as well as Retsu");
    let read = m.read();
    assert_ne!(read.round, round, "the round ends");
    let winner = read.round_winner.expect("a side won");
    let left = [PlayerId::P1, PlayerId::P2];
    if left.contains(&winner) {
        for who in left {
            assert_eq!(reading(&m, who).wins, 1, "{who:?}'s side won");
        }
        assert_eq!(reading(&m, PlayerId::Cpu).wins, 0);
    } else {
        assert_eq!(winner, PlayerId::Cpu);
        assert_eq!(reading(&m, PlayerId::Cpu).wins, 1);
    }
}

/// Whether `a`'s attack box, if it has one, overlaps `b`'s body.
fn would_land(a: &PlayerReading, b: &PlayerReading) -> bool {
    let Some(attack) = a.boxes.attack else { return false };
    let (x, y) = (a.on_screen(attack), b.on_screen(b.boxes.loose));
    x.left <= y.right && y.left <= x.right && x.top <= y.bottom && y.top <= x.bottom
}

#[test]
fn a_fighter_does_not_hurt_his_own_side() {
    let Some(rom) = rom() else { return };
    // Ken stands behind Ryu and punches from the round's start, through
    // him toward Retsu, before Retsu comes near.
    let mut m = lineup(
        &rom,
        [
            entrant(Ryu, Side::Left, Driver::Person),
            entrant(Ken, Side::Left, Driver::Person),
            entrant(Retsu, Side::Right, Driver::Cpu),
        ],
    );
    until_the_fight(&mut m);
    let full = reading(&m, PlayerId::P1).health;
    let mut reached = 0;
    for frame in 0..WITHIN {
        let p2 = Does {
            punch: frame % 8 < 2,
            ..Does::default()
        };
        step(&mut m, Does::default(), p2);
        let [ryu, ken, retsu] = ALL.map(|who| reading(&m, who));
        if (retsu.x - ryu.x).abs() < FAR {
            // Retsu can reach him: what follows is not Ken's doing.
            break;
        }
        // A box that can still hit after the frame's strike touched
        // nobody it could hurt.
        reached += u32::from(would_land(&ken, &ryu));
        assert_eq!(ryu.health, full, "Ryu is not hurt by his own side, frame {frame}");
    }
    assert!(reached > 0, "Ken's punches reached Ryu's body");
}

#[test]
fn a_side_is_out_only_when_all_its_fighters_are_down() {
    let Some(rom) = rom() else { return };
    // Ryu steps back behind Ken, who stands; Retsu fights the nearer.
    let mut m = lineup(
        &rom,
        [
            entrant(Ryu, Side::Left, Driver::Person),
            entrant(Ken, Side::Left, Driver::Person),
            entrant(Retsu, Side::Right, Driver::Cpu),
        ],
    );
    until_the_fight(&mut m);
    let round = m.read().round;
    let back = Does {
        left: true,
        ..Does::default()
    };
    let mut fell = None;
    for frame in 0..WITHIN {
        step(&mut m, back, Does::default());
        assert_eq!(m.read().round, round, "the round goes on until Ken falls");
        if reading(&m, PlayerId::P2).knocked_out {
            fell = Some(frame);
            break;
        }
    }
    fell.expect("Retsu knocks Ken out");
    assert!(!reading(&m, PlayerId::P1).knocked_out, "Ryu still stands");
    let timer = m.read().timer;
    for _ in 0..AFTER {
        step(&mut m, back, Does::default());
    }
    let read = m.read();
    let ryu = reading(&m, PlayerId::P1);
    assert_eq!(read.round, round, "the round goes on with Ryu still in");
    if !ryu.knocked_out {
        assert_eq!(read.place, Place::Fight);
        assert!(read.timer < timer, "TIME still runs after Ken falls: {timer} then {}", read.timer);
        assert_eq!(read.round_winner, None, "nobody has won the round");
    }
}

/// The light kick, and the buffer's window in the rules' test.
const LIGHT_KICK: usize = 3;
const WINDOW: u8 = 3;

/// Both people punch from the round's start; once `press_at` frames have
/// gone each presses the light kick for two frames. Returns the frames the
/// punches last, and the move each goes on to.
fn punch_then_kick(rom: &[u8], press_at: Option<u32>) -> (u32, [Option<&'static str>; 2]) {
    let config = MatchConfig::faithful()
        .with_recovery_input_buffer(true)
        .with_recovery_buffer_window(WINDOW);
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let entrants = [
        entrant(Ryu, Side::Left, Driver::Person),
        entrant(Ken, Side::Left, Driver::Person),
        entrant(Retsu, Side::Right, Driver::Cpu),
    ];
    let mut m = PowerOnMachine::start_lineup(rom.to_vec(), Io::idle(), config, &start, entrants)
        .expect("the fight begins");
    until_the_fight(&mut m);
    let people = [PlayerId::P1, PlayerId::P2];
    let punch = Does {
        punch: true,
        ..Does::default()
    };
    step(&mut m, punch, punch);
    step(&mut m, punch, punch);
    for _ in 0..4 {
        if people.iter().all(|&who| reading(&m, who).current_move.slot >= 13) {
            break;
        }
        step(&mut m, Does::default(), Does::default());
    }
    let slots = people.map(|who| reading(&m, who).current_move.slot);
    assert!(slots.iter().all(|&s| s >= 13), "both punch: {slots:?}");
    for frame in 0..WITHIN {
        let pressing = press_at.is_some_and(|at| (at..at + 2).contains(&frame));
        let mut buttons = [false; 6];
        buttons[LIGHT_KICK] = pressing;
        m.set_p1_direction(false, false, false, false);
        m.set_p2_direction(false, false, false, false);
        m.set_p1_buttons(buttons);
        m.set_p2_buttons(buttons);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "nothing is noted");
        let now = people.map(|who| reading(&m, who).current_move);
        if now[0].slot != slots[0] && now[1].slot != slots[1] {
            return (frame, now.map(|mv| mv.name));
        }
    }
    panic!("the punches do not end");
}

#[test]
fn the_rules_layer_keeps_each_person_s_press_in_a_fight_of_three() {
    let Some(rom) = rom() else { return };
    let (lasts, after) = punch_then_kick(&rom, None);
    assert_eq!(after, [Some("stance"); 2], "with nothing pressed both stand");
    let press_at = lasts - u32::from(WINDOW);
    let (_, after) = punch_then_kick(&rom, Some(press_at));
    assert_eq!(after, [Some("LK"); 2], "each one's kick comes out of his own place");
}
