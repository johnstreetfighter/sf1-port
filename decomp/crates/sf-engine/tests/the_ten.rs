//! The CPU's ten as the bank builds them for a player's side (ADR-0050),
//! from a copy of their poses and their throws' moves in
//! `tests/fighters/`: the shipped art's, which sf-sameness keeps the
//! same. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{build_player, Entry, FighterData, OwnCall, Poses, StreamName, ThrowMoves, TournamentFighter, THROWN_MOVE, THROW_MOVE};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::FULL_HEALTH;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const VERSUS: DirectStart = DirectStart { players: Players::Versus, country: Country::Japan, random: None };

/// The most frames he walks in for, and how near he walks: inside the
/// blast's reach, about 110 pixels from his centre.
const WALK_IN: u32 = 300;
const IN_REACH: i16 = 80;

/// The Kiai Shot's damage on a hit, as the bank builds it.
const KIAI_DAMAGE: u16 = 14;

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_scenario::romset::load_assets(ROMS, MANIFEST).expect("the local ROM set loads").maincpu)
}

fn retsu_s_poses() -> Poses {
    poses("retsu")
}

/// A fighter's copy of his poses, by his file's name.
fn poses(name: &str) -> Poses {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fighters/{name}-poses.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("his poses")).expect("his poses read")
}

/// A fighter's copy of his throw's moves, as his art has them.
fn throw_moves(fighter: TournamentFighter) -> ThrowMoves {
    let name = format!("{fighter:?}").to_lowercase();
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fighters/{name}-throw.json"));
    serde_json::from_str(&std::fs::read_to_string(path).expect("his throw")).expect("his throw reads")
}

/// One of the ten, built from `poses` and his throw's moves.
fn built(rom: &[u8], fighter: TournamentFighter, poses: &Poses) -> Result<FighterData, String> {
    build_player(rom, fighter, poses, &throw_moves(fighter))
}

/// `fighter`, built, as P1 against the ROM's Ken.
fn fight_with(rom: &[u8], fighter: TournamentFighter) -> PowerOnMachine {
    let built = built(rom, fighter, &poses(&format!("{fighter:?}").to_lowercase())).unwrap_or_else(|why| panic!("{fighter:?} builds: {why}"));
    let seats = [Some(Seat::Given(Box::new(built))), None];
    PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), MatchConfig::faithful(), &VERSUS, seats).expect("the fight begins")
}

/// P1 walks in until he is `reach` pixels from Ken, or for [`WALK_IN`]
/// frames; the gap left.
fn walk_in(m: &mut PowerOnMachine, reach: i16) -> i16 {
    let gap = |m: &PowerOnMachine| {
        let read = m.read();
        let x = |who| read.player(who).expect("in the fight").x;
        x(PlayerId::P2) - x(PlayerId::P1)
    };
    for _ in 0..WALK_IN {
        if gap(m) <= reach {
            break;
        }
        m.set_p1_direction(true, false, false, false);
        m.step();
    }
    gap(m)
}

/// A special's motion, by a frame of its two seconds: the stick (forward, back,
/// down, up) and a light punch. The button's attack starts as it is let
/// go, so the stick stays on the command's last direction past it.
type Motion = fn(u32) -> ([bool; 4], bool);

/// Down, down-forward, forward and a punch: the Hadoken's.
fn quarter_circle_forward(t: u32) -> ([bool; 4], bool) {
    ([(2..16).contains(&t), false, t < 4, false], (4..6).contains(&t))
}

/// The Shoryuken's command with down-forward held on to frame 24. Adon,
/// given it let go of at frame 16, walks and jabs instead.
fn forward_down_down_forward_held(t: u32) -> ([bool; 4], bool) {
    ([t < 2 || (4..24).contains(&t), false, (2..24).contains(&t), false], (4..6).contains(&t))
}

/// Forward, down, down-forward and a punch: the Shoryuken's.
fn forward_down_down_forward(t: u32) -> ([bool; 4], bool) {
    ([t < 2 || (4..16).contains(&t), false, (2..16).contains(&t), false], (4..6).contains(&t))
}

/// What came of P1 doing `motion` every two seconds for ten.
#[derive(Debug)]
struct Outcome {
    /// The moves he was in, each as it began.
    slots: Vec<u8>,
    /// A projectile of his flew.
    flew: bool,
    /// The damage Ken took first, and the move P1 was in then.
    first_hit: Option<(u16, u8)>,
    /// P1's score as the first hit landed.
    score: u32,
}

fn play(m: &mut PowerOnMachine, motion: Motion) -> Outcome {
    let mut out = Outcome { slots: Vec::new(), flew: false, first_hit: None, score: 0 };
    for f in 0..600 {
        let ([forward, back, down, up], punch) = motion(f % 120);
        m.set_p1_direction(forward, back, down, up);
        m.set_p1_buttons([punch, false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        let read = m.read();
        let me = read.player(PlayerId::P1).expect("P1");
        if out.slots.last() != Some(&me.current_move.slot) {
            out.slots.push(me.current_move.slot);
        }
        out.flew |= read.projectiles().any(|p| p.owner == PlayerId::P1);
        let ken = read.player(PlayerId::P2).expect("Ken").health;
        if out.first_hit.is_none() && ken < FULL_HEALTH {
            out.first_hit = Some((FULL_HEALTH - ken, me.current_move.slot));
            out.score = me.score;
        }
    }
    out
}

/// Retsu, built, on a person's side against the ROM's Ken: his Kiai Shot,
/// on the Hadoken's command, flies from his palm and lands its own damage.
#[test]
fn retsu_on_a_person_s_side_lands_the_kiai_shot() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Retsu);
    // He first walks in to the blast's reach, which is short.
    let gap = walk_in(&mut m, IN_REACH);
    assert!(gap <= IN_REACH, "he walks in: {gap} pixels apart");
    let out = play(&mut m, quarter_circle_forward);
    assert!(out.flew, "his blast flies");
    assert_eq!(out.first_hit.map(|(damage, _)| damage), Some(KIAI_DAMAGE), "the Kiai Shot's own damage, {gap} pixels apart: {out:?}");
}

/// How near a fighter walks for a special that strikes up close.
const CLOSE: i16 = 40;

/// His specials' slots: the Shoryuken's and the Hadoken's.
const SHORYUKEN: u8 = 0x19;
const HADOKEN: u8 = 0x1a;

/// Geki, built, on a person's side: his Shuriken, on the Hadoken's
/// command, throws a star that lands the game's star hit and, as the bank
/// has it, scores, where the CPU's stars score nothing.
#[test]
fn geki_on_a_person_s_side_lands_the_shuriken() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Geki);
    let out = play(&mut m, quarter_circle_forward);
    assert!(out.slots.contains(&HADOKEN) && out.flew, "his star flies: {out:?}");
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(HADOKEN), "{out:?}");
    assert!(out.score > 0, "it scores: {out:?}");
}

/// Joe, built, on a person's side, close in: his Dynamite Straight, on
/// the Shoryuken's command, lands.
#[test]
fn joe_on_a_person_s_side_lands_the_dynamite_straight() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Joe);
    walk_in(&mut m, CLOSE);
    let out = play(&mut m, forward_down_down_forward);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(SHORYUKEN), "{out:?}");
}

/// Mike, built, on a person's side: his rush, on the Hadoken's command,
/// drives across to Ken and lands.
#[test]
fn mike_on_a_person_s_side_lands_his_rush() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Mike);
    walk_in(&mut m, IN_REACH);
    let out = play(&mut m, quarter_circle_forward);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(HADOKEN), "{out:?}");
}

/// His jump punch and jump kick as the bank builds them.
const JUMP_PUNCH: u8 = 0x20;
const JUMP_KICK: u8 = 0x23;

/// Retsu, built, on a person's side: the top of his jump straight up
/// starts his own jump punch, and his own jump kick, with the button
/// pressed on the way up (its strength counts once it is let go).
#[test]
fn retsu_s_jump_tops_start_his_own_jump_attacks() {
    let Some(rom) = rom() else { return };
    let retsu = built(&rom, TournamentFighter::Retsu, &retsu_s_poses()).expect("Retsu builds");
    for (button, attack) in [(0, JUMP_PUNCH), (3, JUMP_KICK)] {
        let seats = [Some(Seat::Given(Box::new(retsu.clone()))), None];
        let mut m = PowerOnMachine::start_fight_with(rom.clone(), Io::idle(), MatchConfig::faithful(), &VERSUS, seats).expect("the fight begins");
        let mut slots = Vec::new();
        for f in 0..90 {
            let mut buttons = [false; 6];
            buttons[button] = (6..10).contains(&f);
            m.set_p1_direction(false, false, false, f < 4);
            m.set_p1_buttons(buttons);
            m.step();
            assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
            let slot = m.read().player(PlayerId::P1).expect("Retsu").current_move.slot;
            if slots.last() != Some(&slot) {
                slots.push(slot);
            }
        }
        assert!(slots.contains(&attack), "his jump starts {attack:#04x}: {slots:x?}");
    }
}

/// Lee, built, on a person's side: his Zesshouohken, on the Hadoken's
/// command, a lunging twin-palm thrust, lands.
#[test]
fn lee_on_a_person_s_side_lands_the_zesshouohken() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Lee);
    walk_in(&mut m, IN_REACH);
    let out = play(&mut m, quarter_circle_forward);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(HADOKEN), "{out:?}");
}

/// Gen, built, on a person's side, close in: his Gekiro, on the
/// Shoryuken's command, lands.
#[test]
fn gen_on_a_person_s_side_lands_the_gekiro() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Gen);
    walk_in(&mut m, CLOSE);
    let out = play(&mut m, forward_down_down_forward);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(SHORYUKEN), "{out:?}");
}

/// The Hadoken's command with forward held on. Birdie's ROM walk is
/// rising for its first frames, and the 1987 rules begin no move until it
/// falls; let go of forward first and the done command is dropped.
fn quarter_circle_forward_held(t: u32) -> ([bool; 4], bool) {
    ([(2..24).contains(&t), false, t < 4, false], (4..6).contains(&t))
}

/// Birdie, built, on a person's side, from where the fight starts: his
/// Bull Head, on the Hadoken's command, charges in head first and lands.
#[test]
fn birdie_on_a_person_s_side_lands_the_bull_head() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Birdie);
    let out = play(&mut m, quarter_circle_forward_held);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(HADOKEN), "{out:?}");
}

/// Eagle, built, on a person's side: his Manchester Black, on the
/// Hadoken's command, a barrage of his sticks, lands.
#[test]
fn eagle_on_a_person_s_side_lands_the_manchester_black() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Eagle);
    walk_in(&mut m, IN_REACH);
    let out = play(&mut m, quarter_circle_forward);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(HADOKEN), "{out:?}");
}

/// Adon, built, on a person's side, close in: his Rising Jaguar, on the
/// Shoryuken's command, lands.
#[test]
fn adon_on_a_person_s_side_lands_the_rising_jaguar() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Adon);
    walk_in(&mut m, CLOSE);
    let out = play(&mut m, forward_down_down_forward_held);
    assert_eq!(out.first_hit.map(|(_, slot)| slot), Some(SHORYUKEN), "{out:?}");
}

/// Sagat, built, on a person's side, from where the fight starts: his
/// High Tiger Shot, on the Hadoken's command, flies and lands.
#[test]
fn sagat_on_a_person_s_side_lands_the_high_tiger_shot() {
    let Some(rom) = rom() else { return };
    let mut m = fight_with(&rom, TournamentFighter::Sagat);
    let out = play(&mut m, quarter_circle_forward);
    assert!(out.flew, "his Tiger Shot flies: {out:?}");
    assert!(out.first_hit.is_some() && out.score > 0, "it lands and scores: {out:?}");
}

/// A pose his poses lack is named, and he is not built: nothing draws the
/// tiles of a pose the art does not have.
#[test]
fn a_pose_his_poses_lack_is_named_and_he_is_not_built() {
    let Some(rom) = rom() else { return };
    let mut poses = retsu_s_poses();
    poses.remove("crouching_punch_1");
    let why = built(&rom, TournamentFighter::Retsu, &poses).expect_err("he is not built");
    assert!(why.contains("crouching_punch_1"), "{why}");
}

/// What a fighter's being thrown calls, in order.
fn thrown_calls(data: &FighterData) -> Vec<OwnCall> {
    let throws = data.throws.expect("he has a throw");
    let stream = throws.thrown.stream.expect("his being thrown has frames");
    let thrown = &data.streams[usize::from(stream.stream)];
    assert_eq!(thrown.name, StreamName::Thrown);
    thrown.entries.iter().filter_map(|entry| match entry {
        Entry::Own(call) => Some(*call),
        _ => None,
    }).collect()
}

/// Each of the ten, built as a player's, has his throw (ADR-0059): the
/// move he throws with and his being thrown, whose stream calls the arc,
/// the slam and the getting up, in that order. Written to a file and read
/// back, he is the same.
#[test]
fn the_ten_built_as_a_player_s_have_a_throw() {
    let Some(rom) = rom() else { return };
    for fighter in TournamentFighter::ALL.into_iter().filter(|f| !matches!(f, TournamentFighter::Ryu | TournamentFighter::Ken)) {
        let data = built(&rom, fighter, &poses(&format!("{fighter:?}").to_lowercase())).unwrap_or_else(|why| panic!("{fighter:?} builds: {why}"));
        let throws = data.throws.unwrap_or_else(|| panic!("{fighter:?} has a throw"));
        assert_eq!((throws.throw.mv.0, throws.thrown.mv.0), (THROW_MOVE, THROWN_MOVE), "{fighter:?}");
        let throw = &data.streams[usize::from(throws.throw.stream.expect("his throw has frames").stream)];
        assert_eq!(throw.name, StreamName::Throw, "{fighter:?}");
        assert_eq!(thrown_calls(&data), [OwnCall::ThrowArc, OwnCall::ThrowSlam, OwnCall::ThrowGetUp], "{fighter:?}");
        let file = data.to_file();
        assert_eq!(FighterData::from_file(&file).expect("his file reads"), data, "{fighter:?}");
    }
}

/// Ryu and Ken, as the ROM has them, have the throw its poses alone make;
/// the CPU's ten, as the ROM has them, have none.
#[test]
fn ryu_and_ken_have_the_rom_s_throw_and_the_cpu_s_ten_none() {
    let Some(rom) = rom() else { return };
    let book = lifted_engine::fighter_data::Book::from_rom(&rom);
    for fighter in TournamentFighter::ALL {
        let data = book.fighter(fighter).unwrap_or_else(|| panic!("{fighter:?} loads"));
        if matches!(fighter, TournamentFighter::Ryu | TournamentFighter::Ken) {
            assert_eq!(thrown_calls(data), [OwnCall::ThrowArc, OwnCall::ThrowSlam, OwnCall::ThrowGetUp], "{fighter:?}");
        } else {
            assert_eq!(data.throws, None, "{fighter:?}");
        }
    }
}

/// A pose his throw names that his poses lack is named, and he is not
/// built.
#[test]
fn a_throw_pose_his_poses_lack_is_named_and_he_is_not_built() {
    let Some(rom) = rom() else { return };
    let mut poses = retsu_s_poses();
    poses.remove("thrown_2");
    let why = built(&rom, TournamentFighter::Retsu, &poses).expect_err("he is not built");
    assert!(why.contains("thrown_2"), "{why}");
}

/// Each of the ten, built as a player's, can cancel the same normals as Ryu
/// and Ken (ADR-0057).
#[test]
fn the_ten_built_as_a_player_s_have_ryu_s_cancels() {
    let Some(rom) = rom() else { return };
    let ryu = lifted_engine::fighter_data::Book::from_rom(&rom).fighter(TournamentFighter::Ryu).expect("Ryu").controls.cancels.clone();
    assert!(!ryu.is_empty());
    for fighter in TournamentFighter::ALL.into_iter().filter(|f| !matches!(f, TournamentFighter::Ryu | TournamentFighter::Ken)) {
        let built = built(&rom, fighter, &poses(&format!("{fighter:?}").to_lowercase())).unwrap_or_else(|why| panic!("{fighter:?} builds: {why}"));
        assert_eq!(built.controls.cancels, ryu, "{fighter:?}");
    }
}

/// Ken's hitstun as each strike of Joe's low kick into a straight hits him,
/// Joe built as P1 and walked in to `reach`, with true combos.
fn joe_s_kick_stuns(rom: &[u8], balanced_roster: bool, reach: i16) -> Vec<u8> {
    let config = MatchConfig::faithful().with_true_combos(true).with_balanced_roster(balanced_roster);
    let built = built(rom, TournamentFighter::Joe, &poses("joe")).expect("Joe builds");
    let seats = [Some(Seat::Given(Box::new(built))), None];
    let mut m = PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), config, &VERSUS, seats).expect("the fight begins");
    walk_in(&mut m, reach);
    m.set_p1_direction(false, false, false, false);
    let mut health = m.read().player(PlayerId::P2).expect("Ken").health;
    let mut stuns = Vec::new();
    for frame in 0..60 {
        m.set_p1_buttons([false, false, false, false, frame < 2, false]);
        m.step();
        let ken = m.read().player(PlayerId::P2).expect("Ken").clone();
        if ken.health < health {
            stuns.push(ken.hitstun);
        }
        health = ken.health;
    }
    stuns
}

/// A Joe built from the bank runs his low kick into a straight on the ROM's
/// stream, as the translation's does, and takes the balanced roster's
/// changes of it: close in, its first strike keeps its own stun, not the
/// second's; from far, the straight's reach is trimmed (104 px to 92).
#[test]
fn a_built_joe_s_low_kick_into_a_straight_takes_the_balanced_roster_s_changes() {
    let Some(rom) = rom() else { return };
    let close = joe_s_kick_stuns(&rom, true, 56);
    assert_eq!(close, joe_s_kick_stuns(&rom, false, 56), "the first strike keeps its own");
    assert!(!close.is_empty() && !close.contains(&19), "{close:?}");
    assert!(!joe_s_kick_stuns(&rom, false, 108).is_empty(), "the 1987 straight reaches");
    assert!(joe_s_kick_stuns(&rom, true, 108).is_empty(), "the trimmed one does not");
}
