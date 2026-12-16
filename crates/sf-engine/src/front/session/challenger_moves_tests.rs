//! #355: a bonus challenger's own move list, Show, Try and combo trials in
//! Training, never his host's: the session's fight, started as each
//! challenger in his native styles, driven by the pad. Local ROMs and the
//! art pack only; each test skips without them.

use super::*;
use crate::era::{Loadout, Revision};
use crate::front::fight::Fight;
use crate::moves::{challenger_kit, InputNotation, MoveEntry};
use crate::roster::BonusChallenger;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use std::path::Path;

const RIGHT: u8 = 1;
const LEFT: u8 = 2;
const DOWN: u8 = 4;
const UP: u8 = 8;
const LP: usize = 0;
const MP: usize = 1;
const HP: usize = 2;
const LK: usize = 3;
const MK: usize = 4;

fn session() -> Option<GameSession> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let (roms, pack) = (root.join("tools/reference/local/roms/sf"), root.join("assets/sf1-port-art"));
    if !roms.is_dir() || !pack.is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return None;
    }
    let assets = sf_video::romset::load_assets(&roms, root.join("tools/reference/rom-manifest.json")).unwrap();
    let recipes = ["ryu", "bison"].map(|f| std::fs::read_to_string(root.join(format!("art/recipes/{f}.json"))).unwrap());
    let reviews = ["ryu", "bison"].map(|f| std::fs::read_to_string(root.join(format!("art/review/{f}.json"))).unwrap());
    let pack = ArtPack::open(&pack).unwrap();
    let art = load_art_from(
        &assets,
        &ArtSources {
            recipes: &recipes.iter().map(String::as_str).collect::<Vec<_>>(),
            reviews: Some(&reviews.iter().map(String::as_str).collect::<Vec<_>>()),
            pack: Ok(&pack),
        },
    )
    .unwrap();
    Some(GameSession::new(assets, MatchConfig::default()).with_player_tables(&art.catalogues))
}

/// `challenger`'s Training fight against a dummy Ken in `revision`'s
/// style, stepped until both stand ready.
fn training(challenger: BonusChallenger, revision: Revision) -> Option<GameSession> {
    let mut s = session()?;
    let config = s.stamped(PlayMode::Training, challenger, TournamentFighter::Ken);
    let setup = FightSetup {
        kind: FightKind::TrainingDummy,
        players: Players::Two,
        config,
        dsw1: FightDips::DSW1,
        dsw2: s.fight_dips().dsw2(),
    };
    s.launch_fight(setup, None, [Some(StylePick::for_revision(revision, Loadout::Standard)), None]);
    for _ in 0..3_000 {
        let fight = s.fight().expect("his Training fight starts");
        let [me, foe] = &fight.fight_read().fighters;
        if crate::front::cabinet::flow_position(fight.machine()) == 0x3eafa && crate::front::show::ready(me) && crate::front::show::ready(foe) {
            return Some(s);
        }
        s.step(FrameInputs::default());
    }
    panic!("{challenger:?}: the fight never reached the fight loop");
}

fn pad(directions: u8, button: Option<usize>) -> PlayerInputs {
    let mut input = PlayerInputs {
        directions: [RIGHT, LEFT, DOWN, UP].map(|bit| directions & bit != 0),
        ..PlayerInputs::default()
    };
    if let Some(button) = button {
        input.buttons[button] = true;
    }
    input
}

fn step(fight: &mut Fight, assets: &Assets, p1: PlayerInputs) {
    fight.step(assets, p1, PlayerInputs::default(), false);
}

fn kit_entries(challenger: BonusChallenger, revision: Revision) -> &'static [MoveEntry] {
    challenger_kit(challenger, revision.family()).expect("a kit in his native style").entries
}

/// His list, in each native style, is his own kit under his own name, in
/// numpad notation for the way he faces at the start (right): his
/// specials and follow-ups, his SF1+ extras and command normals, the
/// normals line. Not one of his host's moves.
#[test]
fn his_list_is_his_own_kit_in_each_native_style() {
    let expected: [(BonusChallenger, Revision, &[&str]); 4] = [
        (BonusChallenger::EvilRyu, Revision::Arcade1987, &[
            "SPECIALS", "HADOKEN 236 LP/MP", "SHAKUNETSU HADOKEN 236 HP", "METSU SHORYUKEN 623 P",
            "TATSUMAKI 214 K", "ASHURA SENKU FORWARD 623 K", "ASHURA SENKU BACKWARD 421 K",
            "NORMALS", crate::moves::NORMALS_LINE,
        ]),
        (BonusChallenger::EvilRyu, Revision::Sf1Plus, &[
            "SPECIALS", "HADOKEN 236 LP/MP", "SHAKUNETSU HADOKEN 236 HP", "METSU SHORYUKEN 623 P",
            "TATSUMAKI 214 K", "ASHURA SENKU FORWARD 623 K", "ASHURA SENKU BACKWARD 421 K",
            "COMMAND NORMALS", "ZUGAIHASATSU 6 MP", "SENPUKYAKU 6 MK",
            "NORMALS", crate::moves::NORMALS_LINE,
        ]),
        (BonusChallenger::Bison, Revision::Arcade1987, &[
            "SPECIALS", "PSYCHO CRUSHER [4]6 P", "DOUBLE KNEE PRESS [4]6 K", "HEAD PRESS [2]8 K", "DEVIL REVERSE [2]8 P",
            "NORMALS", crate::moves::NORMALS_LINE,
        ]),
        (BonusChallenger::Bison, Revision::Sf1Plus, &[
            "SPECIALS", "PSYCHO CRUSHER [4]6 P", "DOUBLE KNEE PRESS [4]6 K", "HEAD PRESS [2]8 K", "DEVIL REVERSE [2]8 P",
            "PSYCHO SHOT 236 P", "PSYCHO BLAST 236 K", "PSYCHO INFERNO 214 P",
            "WARP BEHIND 623 PPP", "WARP IN FRONT 623 KKK", "WARP BACK 421 PPP", "WARP TO THE WALL 421 KKK",
            "SKULL DIVER P IN HEAD PRESS",
            "COMMAND NORMALS", "PSYCHO AXE 6 HP",
            "NORMALS", crate::moves::NORMALS_LINE,
        ]),
    ];
    for (challenger, revision, lines) in expected {
        let Some(s) = training(challenger, revision) else { return };
        let fight = s.fight().unwrap();
        assert!(fight.has_move_list(0), "{challenger:?} {revision:?}: MOVES is offered");
        let list = side_moves(fight, 0, InputNotation::Numpad);
        assert_eq!(list.fighter(), RosterFighter::from(challenger));
        assert_eq!(list.text(), lines.iter().map(|line| line.to_string()).collect::<Vec<_>>(), "{challenger:?} {revision:?}");
        assert_eq!(fight.trial_move_entries(0), kit_entries(challenger, revision), "{challenger:?} {revision:?}");
    }
}

/// Show performs every entry of his SF1+ list on his own table: the move
/// comes out and ends, and the show goes on as a Try. Evil Ryu's
/// Shakunetsu comes out at heavy strength, his Hadoken below it.
#[test]
fn show_performs_each_entry_on_his_own_table() {
    for challenger in [BonusChallenger::EvilRyu, BonusChallenger::Bison] {
        let Some(s) = training(challenger, Revision::Sf1Plus) else { return };
        let assets = s.assets();
        let start = s.fight().unwrap().clone();
        for entry in kit_entries(challenger, Revision::Sf1Plus) {
            let mut fight = start.clone();
            fight.show(*entry);
            let mut came_out = false;
            let mut strength = None;
            for _ in 0..600 {
                if fight.showing().is_none() {
                    break;
                }
                step(&mut fight, assets, PlayerInputs::default());
                let me = fight.fight_read().fighters[0];
                if me.move_id == entry.produces && !came_out {
                    came_out = true;
                    strength = Some(crate::combo::level(fight.machine().state.objectram[crate::fight_reader::FIGHTER_SLOTS[0] as usize + 0x34]));
                }
            }
            assert!(came_out, "{challenger:?}: {} comes out", entry.name);
            assert!(fight.showing().is_none(), "{challenger:?}: {} ends", entry.name);
            assert_eq!(fight.coach().map(|coach| coach.entry().name), Some(entry.name), "{challenger:?}: {} goes on as a Try", entry.name);
            match entry.name {
                "SHAKUNETSU HADOKEN" => assert_eq!(strength, Some(3), "the Shakunetsu is the heavy Hadoken"),
                "HADOKEN" => assert_ne!(strength, Some(3), "his Hadoken is not the Shakunetsu"),
                _ => {}
            }
        }
    }
}

/// Try coaches his own commands, which no 1987 tracker reads: the pad
/// performing M. Bison's Psycho Crusher (a charge on his table) or his
/// Psycho Shot, or Evil Ryu's Ashura Senku, counts as a success when the
/// move comes out; a lone button is no success.
#[test]
fn try_counts_his_own_commands_when_they_come_out() {
    use crate::moves::Strength;
    for (challenger, name) in [
        (BonusChallenger::Bison, "PSYCHO CRUSHER"),
        (BonusChallenger::Bison, "PSYCHO SHOT"),
        (BonusChallenger::EvilRyu, "ASHURA SENKU FORWARD"),
    ] {
        let Some(s) = training(challenger, Revision::Sf1Plus) else { return };
        let assets = s.assets();
        let entry = *challenger_kit(challenger, Revision::Sf1Plus.family()).unwrap().entry(name).unwrap();
        let mut fight = s.fight().unwrap().clone();
        fight.try_move(entry);
        let mut wrong = fight.clone();
        for input in entry.frames(true, Strength::Medium).into_iter().chain(std::iter::repeat_n(PlayerInputs::default(), 120)) {
            step(&mut fight, assets, input);
        }
        let coach = fight.coach().expect("the Try runs");
        assert_eq!((coach.attempts(), coach.successes()), (1, 1), "{challenger:?}: {name} is a success");
        for input in [pad(0, Some(HP))].into_iter().chain(std::iter::repeat_n(PlayerInputs::default(), 120)) {
            step(&mut wrong, assets, input);
        }
        assert_eq!(wrong.coach().unwrap().successes(), 0, "{challenger:?}: a lone HP is not {name}");
    }
}

fn x_of(fight: &Fight, addr: u32) -> i32 {
    let ram = fight.machine().work_ram();
    let index = (addr + 0x10 - crate::fighter::WORK_BASE) as usize;
    let entity = u16::from_be_bytes([ram[index], ram[index + 1]]) as usize;
    let objects = &fight.machine().state.objectram;
    let coord = i32::from(u16::from_be_bytes([objects[entity + 6], objects[entity + 7]]));
    let cell = if i16::from_be_bytes([objects[entity + 2], objects[entity + 3]]) >= 0x400 { 32 } else { 16 };
    coord + (i32::from(objects[entity + 0x0d]) + 1) * cell / 2
}

/// The camera pinned right, Ken by the corner and P1 `apart` pixels from
/// him, both standing: the positions only, every hit comes from play.
fn place(fight: &mut Fight, assets: &Assets, apart: i32) {
    use crate::fighter::{P1_STRUCT, P2_STRUCT, WORK_BASE};
    let mut snapshot = fight.save_netplay_snapshot(0);
    let camera = (0xffc00c - WORK_BASE) as usize;
    snapshot.machine.work[camera..camera + 2].copy_from_slice(&0x180u16.to_be_bytes());
    for (fighter, center_x) in [(P1_STRUCT, 390 - apart), (P2_STRUCT, 390)] {
        let delta = center_x - x_of(fight, fighter);
        let index = (fighter + 0x10 - WORK_BASE) as usize;
        let work = &snapshot.machine.work;
        let entity = u16::from_be_bytes([work[index], work[index + 1]]) as usize;
        let objects = &mut snapshot.machine.state.objectram;
        let rows = usize::from(objects[entity + 0xc]) + 1;
        let cols = usize::from(objects[entity + 0xd]) + 1;
        for cell in 0..rows * cols {
            let offset = entity + cell * 0x40 + 6;
            let raw_x = &mut objects[offset..offset + 2];
            let left = u16::from_be_bytes(raw_x.try_into().unwrap());
            raw_x.copy_from_slice(&(left.wrapping_add_signed(delta as i16)).to_be_bytes());
        }
    }
    fight.restore_netplay_snapshot(&snapshot);
    for _ in 0..8 {
        step(fight, assets, PlayerInputs::default());
    }
    assert_eq!(x_of(fight, P2_STRUCT) - x_of(fight, P1_STRUCT), apart);
}

/// A route: `(directions, button, frames)` runs, the button pressed on the
/// run's first frame; the run of no frames is held `wait` frames, the gap
/// the player leaves for the link or cancel.
fn route(runs: &[(u8, Option<usize>, u32)], wait: u32) -> Vec<PlayerInputs> {
    let mut frames = Vec::new();
    for &(directions, button, count) in runs {
        let count = if count == 0 { wait } else { count };
        frames.extend((0..count).map(|f| pad(directions, button.filter(|_| f == 0))));
    }
    frames
}

/// The trials his SF1+ list offers, each performed on his real table by
/// the pad alone from a placed start: some timing of the route passes the
/// trial (its progress reaches its last step), with the strip naming the
/// steps.
#[test]
fn each_of_his_trials_is_performed_and_passes() {
    const DR: u8 = DOWN | RIGHT;
    type Runs = &'static [(u8, Option<usize>, u32)];
    let trials: [(BonusChallenger, u8, &[&str], Runs); 10] = [
        (BonusChallenger::EvilRyu, 1, &["CR.LP", "236 HP"], &[(DOWN, Some(LP), 1), (DOWN, None, 0), (DR, None, 1), (RIGHT, Some(HP), 1)]),
        (BonusChallenger::EvilRyu, 2, &["CR.MK", "236 HP"], &[(DOWN, Some(MK), 1), (DOWN, None, 0), (DR, None, 1), (RIGHT, Some(HP), 1)]),
        (BonusChallenger::EvilRyu, 3, &["ST.MP", "623 P"], &[(0, Some(MP), 1), (0, None, 0), (RIGHT, None, 1), (DOWN, None, 1), (DR, Some(HP), 1)]),
        (BonusChallenger::EvilRyu, 4, &["ST.LK", "623 P"], &[(0, Some(LK), 1), (0, None, 0), (RIGHT, None, 1), (DOWN, None, 1), (DR, Some(HP), 1)]),
        (BonusChallenger::EvilRyu, 5, &["CR.LK", "236 HP"], &[(DOWN, Some(LK), 1), (DOWN, None, 0), (DR, None, 1), (RIGHT, Some(HP), 1)]),
        (BonusChallenger::Bison, 1, &["CR.LP", "CR.MK"], &[(DOWN, Some(LP), 1), (DOWN, None, 0), (DOWN, Some(MK), 1)]),
        (BonusChallenger::Bison, 2, &["ST.LK", "CR.MK"], &[(0, Some(LK), 1), (0, None, 0), (DOWN, Some(MK), 1)]),
        (BonusChallenger::Bison, 3, &["ST.LP", "ST.MP"], &[(0, Some(LP), 1), (0, None, 0), (0, Some(MP), 1)]),
        (BonusChallenger::Bison, 4, &["ST.LP", "CR.MK"], &[(0, Some(LP), 1), (0, None, 0), (DOWN, Some(MK), 1)]),
        (BonusChallenger::Bison, 5, &["ST.LK", "ST.MP"], &[(0, Some(LK), 1), (0, None, 0), (0, Some(MP), 1)]),
    ];
    let mut sessions: Vec<(BonusChallenger, GameSession)> = Vec::new();
    let mut failed = Vec::new();
    for (challenger, index, strip, runs) in trials {
        if !sessions.iter().any(|(c, _)| *c == challenger) {
            let Some(s) = training(challenger, Revision::Sf1Plus) else { return };
            sessions.push((challenger, s));
        }
        let s = &sessions.iter().find(|(c, _)| *c == challenger).unwrap().1;
        let assets = s.assets();
        let mut start = s.fight().unwrap().clone();
        start.set_move_inputs(InputNotation::Numpad);
        start.set_combo_trial(Some(index));
        assert_eq!(start.active_trial(), Some(index), "{challenger:?} trial {index}");
        assert_eq!(
            start.trial_strip(),
            Some(sf_video::callouts::Strip::Input { steps: strip.iter().map(|step| step.to_string()).collect(), lit: 0 }),
            "{challenger:?} trial {index}",
        );
        place(&mut start, assets, 30);
        let steps = start.trial_steps().unwrap();
        let passing: Vec<u32> = (0..24).filter(|&wait| {
            let mut fight = start.clone();
            route(runs, wait).into_iter().chain(std::iter::repeat_n(PlayerInputs::default(), 60)).any(|input| {
                step(&mut fight, assets, input);
                fight.trial_progress() == Some(steps)
            })
        }).collect();
        eprintln!("{challenger:?} trial {index} {strip:?}: passes waiting {passing:?}");
        if passing.is_empty() {
            failed.push(format!("{challenger:?} trial {index} {strip:?}"));
        }
    }
    assert!(failed.is_empty(), "no timing passes: {failed:?}");
}
