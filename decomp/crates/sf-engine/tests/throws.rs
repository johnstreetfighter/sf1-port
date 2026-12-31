//! Throws run in the rules layer (ADR-0042): forward or back with a heavy
//! press, close to an opponent who can be thrown, throws him, from the
//! moves his typed data holds (ADR-0059). The fights need the ROM set, and
//! skip without it.

use std::path::Path;

use lifted_engine::config::{MatchConfig, Preset};
use lifted_engine::direct::{Country, DirectStart, Driver, Entrant, Players, Seat, Side};
use lifted_engine::fighter_data::TournamentFighter;
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::PlayerReading;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

const HEAVY_PUNCH: u8 = 0x10;
const THROW: u8 = 0x27;
const GET_UP: u8 = 0x28;
const THROWN: u8 = 0x3e;
const STANCE: u8 = 1;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn fight(rom: &[u8], config: MatchConfig) -> PowerOnMachine {
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    let mut m = PowerOnMachine::start_fight(rom.to_vec(), Io::idle(), config, &start).expect("the fight begins");
    for _ in 0..3000 {
        if m.read().player(PlayerId::P1).is_some_and(|p| p.current_move.name == Some("stance")) {
            return m;
        }
        m.step();
    }
    panic!("P1 does not stand");
}

/// Each frame: P1's move, P2's, and P2's health.
type Look = (u8, u8, u16);

fn look(m: &PowerOnMachine) -> Look {
    let read = m.read();
    let (a, b) = (read.player(PlayerId::P1).expect("Ryu"), read.player(PlayerId::P2).expect("Ken"));
    (a.current_move.slot, b.current_move.slot, b.health)
}

/// What a side holds on a frame: forward, back, and the heavy punch.
#[derive(Clone, Copy, Default)]
struct Hold {
    forward: bool,
    back: bool,
    heavy: bool,
}

/// Ryu walks to Ken for `walk` frames, then presses a heavy punch for two,
/// holding forward until his walk lets him act on it; Ken does as `ken`
/// says on each frame after. Each frame's look, from the press on.
fn throw_at(rom: &[u8], config: MatchConfig, walk: u32, ken: impl Fn(u32) -> Hold) -> Vec<Look> {
    let mut m = fight(rom, config);
    let mut looks = Vec::new();
    for frame in 0..walk + 200 {
        let press = (walk..walk + 2).contains(&frame);
        m.set_p1_direction(frame < walk + HELD, false, false, false);
        m.set_p1_buttons([false, false, press, false, false, false]);
        let k = if frame >= walk { ken(frame - walk) } else { Hold::default() };
        // Ken faces left: his forward is the stick's left.
        m.set_p2_direction(k.back, k.forward, false, false);
        m.set_p2_buttons([false, false, k.heavy, false, false, false]);
        m.step();
        if frame >= walk {
            looks.push(look(&m));
        }
    }
    looks
}

fn first(looks: &[Look], what: impl Fn(&Look) -> bool) -> Option<usize> {
    looks.iter().position(what)
}

fn throws() -> MatchConfig {
    MatchConfig::faithful().with_throws(true)
}

/// Ryu walks into Ken for this long: close enough to throw him.
const CLOSE: u32 = 60;
/// Forward is held this long from the press: the walk's cycle holds him
/// to its end, two frames on, before the press is acted on.
const HELD: u32 = 6;

#[test]
fn forward_and_a_heavy_punch_close_throws_slams_and_he_gets_up() {
    let Some(rom) = rom() else { return };
    let looks = throw_at(&rom, throws(), CLOSE, |_| Hold::default());
    let grab = first(&looks, |l| l.0 == THROW && l.1 == THROWN).expect("Ryu throws Ken");
    let health = looks[grab].2;
    let slam = first(&looks, |l| l.2 < health).expect("the slam hurts Ken");
    assert_eq!(health - looks[slam].2, 6, "the slam takes 6");
    let up = first(&looks[slam..], |l| l.1 == GET_UP).expect("Ken gets up");
    assert!(first(&looks[slam + up..], |l| l.1 == STANCE).is_some(), "and stands");
}

#[test]
fn without_throws_the_same_press_is_the_heavy_punch() {
    let Some(rom) = rom() else { return };
    let looks = throw_at(&rom, MatchConfig::faithful(), CLOSE, |_| Hold::default());
    assert!(first(&looks, |l| l.0 == THROW || l.1 == THROWN).is_none(), "1987 has no throw");
    assert!(first(&looks, |l| l.0 == HEAVY_PUNCH).is_some(), "the heavy punch comes out");
}

#[test]
fn out_of_range_the_heavy_punch_comes_out() {
    let Some(rom) = rom() else { return };
    let looks = throw_at(&rom, throws(), 0, |_| Hold::default());
    assert!(first(&looks, |l| l.0 == THROW).is_none(), "too far to throw");
    assert!(first(&looks, |l| l.0 == HEAVY_PUNCH).is_some(), "the heavy punch comes out");
}

/// Ken presses back and a heavy punch on the frames from `at` on.
fn tech_on(at: u32) -> impl Fn(u32) -> Hold {
    move |frame| Hold { back: true, heavy: (at..at + 2).contains(&frame), ..Hold::default() }
}

#[test]
fn a_tech_in_the_window_breaks_the_throw_unhurt() {
    let Some(rom) = rom() else { return };
    let looks = throw_at(&rom, throws(), CLOSE, tech_on(3));
    let grab = first(&looks, |l| l.1 == THROWN).expect("Ryu throws Ken");
    let health = looks[grab].2;
    let broken = first(&looks[grab..], |l| l.1 != THROWN).expect("the throw is broken") + grab;
    assert!(broken <= grab + 8, "broken in the window, on frame {broken} of a grab on {grab}");
    assert_ne!(looks[broken].0, THROW, "Ryu's throw ends too");
    assert!(looks.iter().all(|l| l.2 == health), "Ken is unhurt");
}

#[test]
fn a_tech_after_the_window_is_too_late() {
    let Some(rom) = rom() else { return };
    let looks = throw_at(&rom, throws(), CLOSE, tech_on(12));
    let grab = first(&looks, |l| l.1 == THROWN).expect("Ryu throws Ken");
    let health = looks[grab].2;
    assert!(first(&looks, |l| l.2 < health).is_some(), "Ken is slammed");
}

/// Ryu throws Ken, then presses again `after` frames from Ken's first
/// standing frame on: the frames on which Ryu is in his throw from then.
fn throw_again(rom: &[u8], after: u32) -> Vec<bool> {
    let mut m = fight(rom, throws());
    let mut last = None;
    let mut stood: Option<u32> = None;
    let mut throwing = Vec::new();
    for frame in 0..500u32 {
        let again = stood.map(|at| at + after);
        let press = (CLOSE..CLOSE + 2).contains(&frame) || again.is_some_and(|at| (at..at + 2).contains(&frame));
        let held = frame < CLOSE + HELD || again.is_some_and(|at| (at..at + HELD).contains(&frame));
        m.set_p1_direction(held, false, false, false);
        m.set_p1_buttons([false, false, press, false, false, false]);
        m.step();
        let now = look(&m);
        if stood.is_none() && last.is_some_and(|l: Look| l.1 == GET_UP) && now.1 == STANCE {
            stood = Some(frame + 1);
        }
        if stood.is_some() {
            throwing.push(now.0 == THROW);
        }
        last = Some(now);
    }
    assert!(stood.is_some(), "Ken gets up");
    throwing
}

#[test]
fn just_up_he_cannot_be_thrown_again() {
    let Some(rom) = rom() else { return };
    assert!(!throw_again(&rom, 0).contains(&true), "Ryu cannot throw Ken as he rises");
    assert!(throw_again(&rom, 20).contains(&true), "but can once his throw invulnerability is over");
}

#[test]
fn definitive_overhaul_throws_and_the_others_do_not() {
    for (preset, on) in [
        (Preset::DefinitiveOverhaul, true),
        (Preset::Custom, true),
        (Preset::ClassicCompetitive, false),
        (Preset::PureFootsies1987Plus, false),
        (Preset::Faithful1987, false),
    ] {
        assert_eq!(MatchConfig::from_preset(preset).fixes.throws, on, "{preset:?}");
    }
}


/// Ryu throws Ken again and again, walking to him and pressing once Ken has
/// stood long enough to be thrown, until he cannot.
#[test]
fn a_slam_that_takes_his_last_health_knocks_him_out_and_he_stays_down() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, throws());
    let mut standing = 0u32;
    let mut slams = 0;
    let mut ko = None;
    let mut last = look(&m);
    for frame in 0..6000u32 {
        let read = m.read();
        let (ryu, ken) = (read.player(PlayerId::P1).expect("Ryu"), read.player(PlayerId::P2).expect("Ken"));
        let right = ken.x > ryu.x;
        let close = ryu.x.abs_diff(ken.x) <= 40;
        standing = if ken.current_move.slot == STANCE { standing + 1 } else { 0 };
        let press = close && standing >= 20 && frame % 4 < 2;
        m.set_p1_direction(right, !right, false, false);
        m.set_p1_buttons([false, false, press, false, false, false]);
        m.step();
        let now = look(&m);
        if now.2 < last.2 {
            assert_eq!(last.2 - now.2, 6, "frame {frame}: only slams hurt him");
            slams += 1;
        }
        if m.read().player(PlayerId::P2).expect("Ken").knocked_out {
            ko = Some((frame, now));
            break;
        }
        last = now;
    }
    let (frame, now) = ko.expect("the slams knock Ken out");
    assert_eq!(now.2, 0, "on frame {frame}, after {slams} slams, he has no health");
    let mut down = m;
    for _ in 0..60 {
        down.step();
        assert_ne!(look(&down).1, GET_UP, "a knocked-out Ken does not get up");
    }
}

/// Ryu, P2 and the CPU: the order of a fight of three's readings.
const THREE: [PlayerId; 3] = [PlayerId::P1, PlayerId::P2, PlayerId::Cpu];

/// A fight of three (ADR-0043): Ryu, P1, against the CPU's Ken, with P2's
/// Ken on `p2_side`, who walks right to `stand_at` and stays. Ryu walks to
/// `target`, P2 or the CPU, and throws him whenever close. Each frame's
/// readings of Ryu, P2 and the CPU.
fn three(rom: &[u8], p2_side: Side, stand_at: i16, target: PlayerId) -> Vec<[PlayerReading; 3]> {
    use TournamentFighter::{Ken, Ryu};
    let entrant = |f, side, driver| Entrant { seat: Seat::Fighter(f), side, driver };
    let start = DirectStart { players: Players::Versus, country: Country::Japan, random: None };
    let entrants = [
        entrant(Ryu, Side::Left, Driver::Person),
        entrant(Ken, p2_side, Driver::Person),
        entrant(Ken, Side::Right, Driver::Cpu),
    ];
    let mut m = PowerOnMachine::start_lineup(rom.to_vec(), Io::idle(), throws(), &start, entrants).expect("the fight begins");
    let mut seen = Vec::new();
    while seen.len() < 400 {
        let read = m.read();
        let ryu_p2_them = [PlayerId::P1, PlayerId::P2, target].map(|id| read.player(id).copied());
        if let [Some(ryu), Some(p2), Some(them)] = ryu_p2_them {
            let close = (them.x - ryu.x).abs() <= 40;
            m.set_p1_direction(them.x > ryu.x, them.x < ryu.x, false, false);
            m.set_p1_buttons([false, false, close && seen.len() % 4 < 2, false, false, false]);
            m.set_p2_direction(p2.x < stand_at, false, false, false);
        }
        m.step();
        let read = m.read();
        if let [Some(a), Some(b), Some(c)] = THREE.map(|id| read.player(id).copied()) {
            seen.push([a, b, c]);
        }
    }
    seen
}

/// Only `target`, P2 or the CPU, is slammed, each slam is Ryu's, and
/// nothing of the throws touches the one standing by.
fn only_he_is_thrown(seen: &[[PlayerReading; 3]], target: PlayerId) {
    let place = |id| THREE.iter().position(|&p| p == id).expect("one of the three");
    let target = place(target);
    let by = place(if THREE[target] == PlayerId::P2 { PlayerId::Cpu } else { PlayerId::P2 });
    // The frames on which the one thrown loses health: the slams.
    let slams: Vec<usize> = (1..seen.len())
        .filter(|&i| seen[i - 1][target].current_move.slot == THROWN && seen[i][target].health < seen[i - 1][target].health)
        .collect();
    assert!(!slams.is_empty(), "Ryu throws him");
    for &i in &slams {
        let [then, now] = [seen[i - 1], seen[i]];
        assert_eq!(then[target].health - now[target].health, 6, "frame {i}: the slam takes 6");
        assert!(now[0].score > then[0].score, "frame {i}: the slam is Ryu's, who threw");
        assert_eq!(now[by].score, then[by].score, "frame {i}: and not the other's");
    }
    for i in 1..seen.len() {
        let [then, now] = [seen[i - 1], seen[i]];
        assert!(![THROW, THROWN].contains(&now[by].current_move.slot), "frame {i}: the other is not in the throw");
        if then[0].current_move.slot == THROW {
            assert_eq!(now[by].health, then[by].health, "frame {i}: the throw does not hurt the other");
        }
    }
}

#[test]
fn in_a_fight_of_three_a_throw_takes_only_the_one_it_grabbed() {
    let Some(rom) = rom() else { return };
    // P2, at Ryu's side, stands where the CPU's Ken lands, nearer him than
    // Ryu is while he is still thrown: the hold is what keeps the slam Ryu's.
    let seen = three(&rom, Side::Left, 150, PlayerId::Cpu);
    let nearer = seen.iter().any(|[ryu, p2, cpu]| cpu.current_move.slot == THROWN && (cpu.x - p2.x).abs() < (cpu.x - ryu.x).abs());
    assert!(nearer, "P2 is nearer the CPU's Ken than Ryu is during a throw");
    only_he_is_thrown(&seen, PlayerId::Cpu);
    // Two on the other side: Ryu throws P2, the nearer, and the CPU's Ken
    // behind him is neither grabbed nor hurt by it.
    only_he_is_thrown(&three(&rom, Side::Right, 0, PlayerId::P2), PlayerId::P2);
}
