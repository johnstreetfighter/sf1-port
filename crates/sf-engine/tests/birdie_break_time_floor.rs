//! #279: Birdie's SF5 Break Time leaves its food in play. Banana Time
//! (back+MP+MK) drops the peel ahead of him, a trap that makes the opponent
//! who steps on it stumble; Drink Time (down+MP+MK) rolls the can forward
//! along the floor with the same stumble; a donut leaves nothing. Both are
//! mid hits a guard holds. The peel lasts 200 frames (FAT and SuperCombo),
//! one per Birdie. They live in the fight state: snapshots carry them, the
//! replay of the same inputs repeats them, and the state hash covers them.
//! They exist only where he visibly eats (Definitive Overhaul).
//!
//! Driven through both pads on the native fight the measuring run starts:
//! Birdie (SF5 CE) on Player 1, Ryu on Player 2 with no Fair CPU. Local
//! ROMs and art only; each test skips without them.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use sf_engine::config::RulesetPreset;
use sf_engine::data_bank::DataBank;
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{perceive, Percept};
use sf_engine::fighter::floor::{FloorObject, CAN, CAN_SPEED, PEEL, PEEL_FRAMES};
use sf_engine::measure::{sparring_machine, MeasureSpec};
use sf_engine::roster::TournamentFighter;
use sf_engine::run::PowerOnMachine;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::callouts::Side;
use sf_video::romset::load_assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const RECIPES: [&str; 2] = [include_str!("../../../art/recipes/ryu.json"), include_str!("../../../art/recipes/birdie.json")];
const REVIEWS: [&str; 2] = [include_str!("../../../art/review/ryu.json"), include_str!("../../../art/review/birdie.json")];

const R: u8 = 1;
const L: u8 = 2;
const D: u8 = 4;
const MP: u8 = 2;
const MK: u8 = 16;
const BIRDIE_X: i16 = 160;

fn data() -> Option<&'static (Vec<u8>, Arc<DataBank>)> {
    static DATA: OnceLock<Option<(Vec<u8>, Arc<DataBank>)>> = OnceLock::new();
    DATA.get_or_init(|| {
        if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
            eprintln!("skipping: local ROM set or art pack not present");
            return None;
        }
        let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
        let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
        let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) })
            .expect("the art loads");
        assert!(art.catalogue("birdie").and_then(|c| c.pose("break_eat")).is_some(), "his eating pose loads");
        Some((assets.maincpu.clone(), Arc::new(DataBank::build(&assets.maincpu, &art.catalogues))))
    })
    .as_ref()
}

fn seen(m: &PowerOnMachine) -> Percept {
    perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P1)
}

fn step(m: &mut PowerOnMachine, (p1_dirs, p1_buttons): (u8, u8), (p2_dirs, p2_buttons): (u8, u8)) {
    let bits = |b: u8| std::array::from_fn(|i| b & (1 << i) != 0);
    m.set_p1_direction(p1_dirs & R != 0, p1_dirs & L != 0, p1_dirs & D != 0, false);
    m.set_p1_buttons(bits(p1_buttons));
    m.set_p2_direction(p2_dirs & R != 0, p2_dirs & L != 0, p2_dirs & D != 0, false);
    m.set_p2_buttons(bits(p2_buttons));
    m.step();
}

fn floor(m: &PowerOnMachine) -> Vec<FloorObject> {
    m.save_snapshot().toggle_state.era.floor().iter().flatten().copied().collect()
}

/// Birdie (SF5 CE) against Ryu standing `gap` pixels apart, both pads the
/// test's, under `preset`.
fn scene(gap: i16, preset: RulesetPreset) -> Option<PowerOnMachine> {
    let (rom, bank) = data()?;
    let spec = MeasureSpec {
        fighters: [TournamentFighter::Birdie, TournamentFighter::Ryu],
        styles: [(Revision::Sf5Ce, Loadout::Skill1Trigger1), (Revision::Sf5Ce, Loadout::Skill1Trigger1)],
        difficulty: [4; 2],
        seed: 1,
        stronger: [false, false],
    };
    let mut m = sparring_machine(rom, Some(bank.clone()), &spec).expect("the native fight starts");
    let mut manual = *m.match_config();
    manual.p2_fair_cpu = false;
    manual.preset = preset;
    m.set_match_config(manual);
    let mut ready = false;
    for _ in 0..3_000 {
        step(&mut m, (0, 0), (0, 0));
        let v = seen(&m);
        if m.task_positions().contains(&(1, 0x3eafa)) && v.me.present && v.foe.present && v.me.move_id == 1 && v.foe.move_id == 1 {
            ready = true;
            break;
        }
    }
    assert!(ready, "the standing fight is reached");
    let v = seen(&m);
    let t = m.diagnostic_telemetry();
    let mut snapshot = m.save_snapshot();
    for (entity, current, target) in [(t.p1.entity_offset, v.me.x, BIRDIE_X), (t.p2.entity_offset, v.foe.x, BIRDIE_X + gap)] {
        let at = usize::from(entity) + 6;
        let x = u16::from_be_bytes([snapshot.state.objectram[at], snapshot.state.objectram[at + 1]]);
        snapshot.state.objectram[at..at + 2].copy_from_slice(&x.wrapping_add(target.wrapping_sub(current) as u16).to_be_bytes());
    }
    m.restore_snapshot(&snapshot);
    step(&mut m, (0, 0), (0, 0));
    assert_eq!((seen(&m).me.x, seen(&m).foe.x), (BIRDIE_X, BIRDIE_X + gap), "placed");
    Some(m)
}

/// Break Time with `direction` held (Birdie faces right: back is L), then
/// idle until a new leftover is down (one dropped this frame) or `limit`
/// frames pass. The frames waited; Break Time must have started.
fn break_time(m: &mut PowerOnMachine, direction: u8, ryu: (u8, u8), limit: u32) -> u32 {
    let mut entered = Vec::new();
    for frame in 0..limit {
        let pad = if frame < 2 { (direction, MP | MK) } else { (0, 0) };
        step(m, pad, ryu);
        entered.push(seen(m).me.move_id);
        if floor(m).iter().any(|o| o.age <= 1) {
            return frame;
        }
    }
    assert!(entered.contains(&0x2b), "Break Time starts: {entered:x?}");
    limit
}

#[test]
fn banana_time_drops_a_peel_that_trips_an_opponent_walking_onto_it() {
    let Some(mut m) = scene(150, RulesetPreset::DefinitiveOverhaul) else { return };
    let waited = break_time(&mut m, L, (0, 0), 40);
    let peels = floor(&m);
    assert_eq!(peels.len(), 1, "one leftover after Banana Time ({waited} frames): {peels:?}");
    let peel = peels[0];
    assert_eq!((peel.kind, peel.owner), (PEEL, 0));
    assert_eq!(peel.x, BIRDIE_X + 40, "it lands ahead of him");
    for _ in 0..20 {
        step(&mut m, (0, 0), (0, 0));
    }
    // Ryu walks forward (left) onto it.
    let health = seen(&m).foe.health;
    let mut stumble = None;
    for frame in 0..120 {
        step(&mut m, (0, 0), (L, 0));
        let v = seen(&m);
        if v.foe.move_id >= 0x30 {
            assert_eq!(v.foe.health, health - 1, "the slip costs one point (10 of SFV's 1000)");
            assert!(v.foe.move_id < 0x40, "a stumble, not a knockdown: {:#x}", v.foe.move_id);
            assert!(floor(&m).is_empty(), "the peel is used up");
            stumble = Some(frame);
            break;
        }
    }
    let started = stumble.expect("walking onto the peel trips Ryu");
    let mut frames = 0;
    while seen(&m).foe.move_id >= 0x30 && frames < 120 {
        step(&mut m, (0, 0), (0, 0));
        frames += 1;
    }
    eprintln!("Ryu walked onto the peel after {started} frames and stumbled for {frames} frames");
}

#[test]
fn the_peel_lasts_200_frames_and_one_is_out_at_a_time() {
    let Some(mut m) = scene(250, RulesetPreset::DefinitiveOverhaul) else { return };
    break_time(&mut m, L, (0, 0), 40);
    let mut life = 0;
    while !floor(&m).is_empty() && life < 400 {
        step(&mut m, (0, 0), (0, 0));
        life += 1;
    }
    assert_eq!(life + 1, u32::from(PEEL_FRAMES), "the peel stays 200 frames, counting the frame it lands");

    break_time(&mut m, L, (0, 0), 40);
    for _ in 0..30 {
        step(&mut m, (0, 0), (0, 0));
    }
    let first = floor(&m);
    break_time(&mut m, L, (0, 0), 40);
    let second = floor(&m);
    assert_eq!(second.len(), 1, "a second peel replaces the first: {second:?}");
    assert_eq!(second[0].age, 1, "the new one, not the old ({first:?})");
}

#[test]
fn drink_time_rolls_a_can_that_trips_unless_guarded() {
    for (guard, what) in [((0, 0), "standing still"), ((R, 0), "holding back"), ((D | R, 0), "holding down-back")] {
        let Some(mut m) = scene(180, RulesetPreset::DefinitiveOverhaul) else { return };
        break_time(&mut m, D, (0, 0), 40);
        let cans = floor(&m);
        assert_eq!(cans.len(), 1, "{what}: one leftover after Drink Time: {cans:?}");
        // It goes down ahead of him and rolls the frame it lands.
        assert_eq!((cans[0].kind, cans[0].x, cans[0].age), (CAN, BIRDIE_X + 28 + CAN_SPEED, 1), "{what}: the can goes down ahead of him");
        step(&mut m, (0, 0), (0, 0));
        assert_eq!(floor(&m)[0].x, BIRDIE_X + 28 + 2 * CAN_SPEED, "{what}: and rolls forward");
        let health = seen(&m).foe.health;
        let mut contact = false;
        for _ in 0..120 {
            step(&mut m, (0, 0), guard);
            if floor(&m).is_empty() {
                contact = true;
                break;
            }
        }
        assert!(contact, "{what}: the can reaches Ryu");
        let v = seen(&m);
        if guard == (0, 0) {
            assert_eq!(v.foe.health, health - 1, "{what}: the can costs one point");
            assert!((0x30..0x40).contains(&v.foe.move_id), "{what}: Ryu stumbles: {:#x}", v.foe.move_id);
        } else {
            assert_eq!(v.foe.health, health, "{what}: a guard holds the can, standing or crouching");
            assert!(v.foe.move_id < 0x30, "{what}: no stumble: {:#x}", v.foe.move_id);
        }
    }
}

#[test]
fn a_donut_leaves_nothing_and_nothing_drops_where_he_does_not_eat() {
    let Some(mut m) = scene(200, RulesetPreset::DefinitiveOverhaul) else { return };
    break_time(&mut m, 0, (0, 0), 60);
    assert!(floor(&m).is_empty(), "a donut leaves nothing");

    // Outside Definitive Overhaul his eating stream never plays (Classic
    // Competitive has no SF5 Skill: the command is an ordinary attack), and
    // only that stream drops anything.
    let Some(mut m) = scene(200, RulesetPreset::ClassicCompetitive) else { return };
    for direction in [L, D] {
        for frame in 0..60 {
            step(&mut m, if frame < 2 { (direction, MP | MK) } else { (0, 0) }, (0, 0));
            assert!(floor(&m).is_empty(), "nothing drops where he does not visibly eat");
        }
    }
}

#[test]
fn snapshots_replays_and_the_state_hash_carry_the_peel_and_the_can() {
    let Some(start) = scene(220, RulesetPreset::DefinitiveOverhaul) else { return };
    // Birdie drops a peel, then a can; Ryu walks in.
    let pads = |frame: u32| -> ((u8, u8), (u8, u8)) {
        let birdie = match frame {
            0 | 1 => (L, MP | MK),
            45 | 46 => (D, MP | MK),
            _ => (0, 0),
        };
        (birdie, if frame >= 90 { (L, 0) } else { (0, 0) })
    };
    let run = |m: &mut PowerOnMachine, from: u32, to: u32| -> Vec<(u64, Vec<FloorObject>)> {
        (from..to)
            .map(|frame| {
                let (p1, p2) = pads(frame);
                step(m, p1, p2);
                (m.gameplay_hash(), floor(m))
            })
            .collect()
    };
    let mut a = start.clone();
    let first = run(&mut a, 0, 200);
    assert!(first.iter().any(|(_, f)| f.iter().any(|o| o.kind == PEEL)), "a peel was down");
    assert!(first.iter().any(|(_, f)| f.iter().any(|o| o.kind == CAN)), "a can was down");

    // The same inputs replay the same leftovers and hashes.
    let mut b = start.clone();
    assert_eq!(run(&mut b, 0, 200), first, "a replay repeats them");

    // Rollback: restore a snapshot taken with both down, and re-run.
    let mut c = start.clone();
    let early = run(&mut c, 0, 80);
    assert!(early.last().unwrap().1.len() == 2, "peel and can both down at frame 80: {:?}", early.last());
    let snapshot = c.save_snapshot();
    let tail = run(&mut c, 80, 200);
    c.restore_snapshot(&snapshot);
    assert_eq!(run(&mut c, 80, 200), tail, "a restored snapshot carries them");

    // The hash covers them: the same machine without its leftovers differs.
    let mut with = start.clone();
    with.restore_snapshot(&snapshot);
    let mut without = snapshot.clone();
    without.toggle_state.era.clear_floor();
    let mut bare = start.clone();
    bare.restore_snapshot(&without);
    assert_ne!(with.gameplay_hash(), bare.gameplay_hash(), "the state hash covers the leftovers");
}

