//! Lee's and Eagle's SF1+ command normals, built as the bank builds them
//! for a player's side (ADR-0064): normal attacks that need a stick
//! direction held with the button, as the translation gives them when no
//! style is seated. Each is seen by
//! the pose it draws, from the copy of his poses in `tests/fighters/`, on
//! the frames his attack can hit. They need the ROM set, and skip without
//! it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Driver, Entrant, Players, Seat, Side};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{build_player, FighterData, Poses, ThrowMoves, TournamentFighter};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::Facing;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };

/// The stick as he faces: forward, back, down, up.
type Stick = [bool; 4];
const NEUTRAL: Stick = [false, false, false, false];
const FORWARD: Stick = [true, false, false, false];
const BACK: Stick = [false, true, false, false];
const UP_FORWARD: Stick = [true, false, false, true];
const DOWN: Stick = [false, false, true, false];
const DOWN_FORWARD: Stick = [true, false, true, false];
const DOWN_BACK: Stick = [false, true, true, false];
/// Both ways across at once, as a keyboard can hold them: forward is held.
const FORWARD_AND_BACK: Stick = [true, true, false, false];

/// His three jumps, by the stick that starts each: straight up, forward
/// and back.
const JUMPS: [(&str, Stick); 3] = [
    ("straight-up", [false, false, false, true]),
    ("forward", [true, false, false, true]),
    ("back", [false, true, false, true]),
];

/// The buttons, by their place in what a player's buttons are set with.
const MP: usize = 1;
const HP: usize = 2;
const MK: usize = 4;
const HK: usize = 5;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn file(fighter: TournamentFighter, kind: &str) -> String {
    let name = format!("{fighter:?}").to_lowercase();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fighters/{name}-{kind}.json"));
    std::fs::read_to_string(path).expect("his copy")
}

fn poses(fighter: TournamentFighter) -> Poses {
    serde_json::from_str(&file(fighter, "poses")).expect("his poses read")
}

/// The first tile of one of his poses.
fn tile(fighter: TournamentFighter, pose: &str) -> u16 {
    poses(fighter)[pose].code
}

fn built(rom: &[u8], fighter: TournamentFighter) -> FighterData {
    let throw: ThrowMoves = serde_json::from_str(&file(fighter, "throw")).expect("his throw reads");
    build_player(rom, fighter, &poses(fighter), &throw).unwrap_or_else(|why| panic!("{fighter:?} builds: {why}"))
}

/// Where he is seated, as P1: on the left of a versus fight, facing
/// right; or on the right of a fight of three (ADR-0043), facing left, with
/// P2's Ken before him and the CPU's Ken behind P2's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Seated {
    Left,
    Right,
}

/// What a press came to: the frames his attack could hit, and how many of
/// them drew the pose looked for.
#[derive(Debug, PartialEq, Eq)]
struct Drawn {
    active: u32,
    posed: u32,
}

/// `data`'s fighter seated as P1 on `seat` under the 1987 rules, with
/// the anytime jump attacks or not: P2's Ken walks back out of reach and
/// stands, then P1 holds what `press` gives for each frame, the stick as
/// he faces and the six buttons, for two seconds. The frames his attack
/// could hit, and how many of them drew the tile `pose`.
fn pressed(rom: &[u8], data: &FighterData, seat: Seated, anytime: bool, pose: u16, press: impl Fn(u32) -> (Stick, [bool; 6])) -> Drawn {
    let mut config = MatchConfig::faithful();
    config.fixes.anytime_jump_attacks = anytime;
    let given = Seat::Given(Box::new(data.clone()));
    let m = match seat {
        Seated::Left => PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), config, &VERSUS, [Some(given), None]),
        Seated::Right => {
            let ken = |side, driver| Entrant { seat: Seat::Fighter(TournamentFighter::Ken), side, driver };
            let him = Entrant { seat: given, side: Side::Right, driver: Driver::Person };
            let entrants = [him, ken(Side::Left, Driver::Person), ken(Side::Left, Driver::Cpu)];
            PowerOnMachine::start_lineup(rom.to_vec(), Io::idle(), config, &VERSUS, entrants)
        }
    };
    let mut m = m.expect("the fight begins");
    let facing = m.read().player(PlayerId::P1).expect("he is in the fight").facing;
    assert_eq!(facing, if seat == Seated::Left { Facing::Right } else { Facing::Left }, "where he starts");
    // The stick as the machine takes it: right, left, down, up.
    let turned = |[forward, back, down, up]: Stick| match facing {
        Facing::Right => [forward, back, down, up],
        Facing::Left => [back, forward, down, up],
    };
    for f in 0..65 {
        let [right, left, down, up] = turned(if f < 35 { FORWARD } else { NEUTRAL });
        m.set_p2_direction(right, left, down, up);
        m.step();
    }
    let mut drawn = Drawn { active: 0, posed: 0 };
    for f in 0..120 {
        let (stick, buttons) = press(f);
        let [right, left, down, up] = turned(stick);
        m.set_p1_direction(right, left, down, up);
        m.set_p1_buttons(buttons);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        if m.read().player(PlayerId::P1).expect("he is in the fight").boxes.attack.is_some() {
            drawn.active += 1;
            drawn.posed += u32::from(m.scene().sprites.iter().any(|s| s.code == pose));
        }
    }
    drawn
}

/// The button `b` pressed on the way up and let go, when its strength
/// counts.
fn on_the_way_up(f: u32, b: usize) -> [bool; 6] {
    std::array::from_fn(|i| i == b && (6..10).contains(&f))
}

/// The jump `jump`, by the stick that starts it, then `held`, with
/// `button` pressed on the way up.
fn jump_attack(jump: usize, held: Stick, button: usize) -> impl Fn(u32) -> (Stick, [bool; 6]) {
    move |f| (if f < 4 { JUMPS[jump].1 } else { held }, on_the_way_up(f, button))
}

/// Lee's knee-up kick: in a straight-up or a back jump, forward held with
/// a heavy kick, up-forward too, drives his back leg out for 8 frames. In
/// a forward jump the heavy kick stays his flying kick, and with down held
/// as well, or the stick let go, his jump kick. With the anytime jump
/// attacks and without.
#[test]
fn lee_s_knee_up_kick_comes_from_forward_and_a_heavy_kick_in_a_straight_up_or_back_jump() {
    let Some(rom) = rom() else { return };
    let lee = built(&rom, TournamentFighter::Lee);
    let kick = tile(TournamentFighter::Lee, "knee_up_kick");
    let cases: [(usize, Stick, bool); 8] = [
        (0, FORWARD, true),
        (0, UP_FORWARD, true),
        (0, FORWARD_AND_BACK, true),
        (2, FORWARD, true),
        (2, UP_FORWARD, true),
        (1, FORWARD, false),
        (0, DOWN_FORWARD, false),
        (0, NEUTRAL, false),
    ];
    for anytime in [false, true] {
        for (jump, held, wanted) in cases {
            let drawn = pressed(&rom, &lee, Seated::Left, anytime, kick, jump_attack(jump, held, HK));
            let what = format!("anytime {anytime}, {} jump, held {held:?}", JUMPS[jump].0);
            assert!(drawn.active > 0, "{what}: a jump kick");
            if wanted {
                assert_eq!(drawn, Drawn { active: 8, posed: 8 }, "{what}: the knee-up kick, 8 frames out");
            } else {
                assert_eq!(drawn.posed, 0, "{what}: not the knee-up kick ({drawn:?})");
            }
        }
    }
}

/// A dive, in each of his jumps, with the anytime jump attacks and
/// without: down held with `button`, down-forward and down-back too, drives
/// the pose `dive` out on every frame it can hit, all the way down, at
/// least `least` of them; with the stick let go the button stays his jump
/// attack.
fn dives(fighter: TournamentFighter, dive: &str, button: usize, least: u32) {
    let Some(rom) = rom() else { return };
    let data = built(&rom, fighter);
    let dive = tile(fighter, dive);
    for anytime in [false, true] {
        for jump in 0..JUMPS.len() {
            for held in [DOWN, DOWN_FORWARD, DOWN_BACK, NEUTRAL] {
                let drawn = pressed(&rom, &data, Seated::Left, anytime, dive, jump_attack(jump, held, button));
                let what = format!("{fighter:?}, anytime {anytime}, {} jump, held {held:?}", JUMPS[jump].0);
                assert!(drawn.active > 0, "{what}: a jump attack");
                if held == NEUTRAL {
                    assert_eq!(drawn.posed, 0, "{what}: not the dive ({drawn:?})");
                } else {
                    assert!(drawn.posed >= least && drawn.posed == drawn.active, "{what}: the dive, out to the ground ({drawn:?})");
                }
            }
        }
    }
}

/// Lee's dive kick: down held with a medium kick, in any jump, for at
/// least 4 frames, as the translation's test asks.
#[test]
fn lee_s_dive_kick_comes_from_down_and_a_medium_kick_in_any_jump() {
    dives(TournamentFighter::Lee, "dive_kick", MK, 4);
}

/// Eagle's dive thrust: down held with a heavy punch, in any jump, for at
/// least 8 frames, as the translation's test asks.
#[test]
fn eagle_s_dive_thrust_comes_from_down_and_a_heavy_punch_in_any_jump() {
    dives(TournamentFighter::Eagle, "dive_thrust", HP, 8);
}

/// Eagle's two-stick thrust: crouched down-forward, a heavy punch drives
/// both sticks out for 4 frames; a medium punch stays his low thrust.
#[test]
fn eagle_s_two_stick_thrust_comes_from_down_forward_and_a_heavy_punch() {
    let Some(rom) = rom() else { return };
    let eagle = built(&rom, TournamentFighter::Eagle);
    let thrust = tile(TournamentFighter::Eagle, "two_stick_thrust");
    let heavy = pressed(&rom, &eagle, Seated::Left, false, thrust, |f| (DOWN_FORWARD, on_the_way_up(f, HP)));
    assert_eq!(heavy, Drawn { active: 4, posed: 4 }, "the two-stick thrust");
    let medium = pressed(&rom, &eagle, Seated::Left, false, thrust, |f| (DOWN_FORWARD, on_the_way_up(f, MP)));
    assert!(medium.active > 0 && medium.posed == 0, "his low thrust: {medium:?}");
}

/// Facing left, forward is the stick's left: Lee's knee-up kick comes
/// from left held with a heavy kick, and not from right. With the anytime
/// jump attacks and without.
#[test]
fn facing_left_lee_s_knee_up_kick_comes_from_left() {
    let Some(rom) = rom() else { return };
    let lee = built(&rom, TournamentFighter::Lee);
    let kick = tile(TournamentFighter::Lee, "knee_up_kick");
    for anytime in [false, true] {
        let forward = pressed(&rom, &lee, Seated::Right, anytime, kick, jump_attack(0, FORWARD, HK));
        assert_eq!(forward, Drawn { active: 8, posed: 8 }, "anytime {anytime}: the knee-up kick");
        let back = pressed(&rom, &lee, Seated::Right, anytime, kick, jump_attack(0, BACK, HK));
        assert!(back.active > 0 && back.posed == 0, "anytime {anytime}: his jump kick: {back:?}");
    }
}
