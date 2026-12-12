//! #278: Birdie's SF5 EX Hanging Chain strikes where its chain is drawn, up
//! and forward from his raised fist (`chain_rise`), and not at chest height
//! as the stand-in's two-handed reach did.
//!
//! Driven through both pads on the native fight the measuring run starts:
//! Birdie (SF5 CE) on Player 1, Ryu on Player 2 with no Fair CPU, both
//! placed on the stage. A forward jump at Birdie is hit by the chain; Ryu
//! crouching at the range the stand-in's chest-height reach covered is not.
//! Local ROMs and art only; each test skips without them.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use sf_engine::data_bank::DataBank;
use sf_engine::era::{Loadout, Revision};
use sf_engine::fair_cpu::{perceive, Percept};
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
const U: u8 = 8;
const LK: u8 = 8;
const MK: u8 = 16;
/// SF5's EX Hanging Chain.
const EX_HANGING_CHAIN: u8 = 0x22;
/// One stock of super meter (the engine's `STOCK_AT`), as `stronger_cpu_sf5.rs`.
const STOCK: u8 = 48;
/// Where Birdie stands: his centre on the stage.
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
        assert!(art.catalogue("birdie").and_then(|c| c.pose("chain_rise")).is_some(), "his chain_rise pose loads");
        Some((assets.maincpu.clone(), Arc::new(DataBank::build(&assets.maincpu, &art.catalogues))))
    })
    .as_ref()
}

fn seen(m: &PowerOnMachine) -> Percept {
    perceive(m.state.frame, true, m.work_ram(), &m.state.objectram, Side::P1)
}

/// One frame with Birdie's pad and Ryu's.
fn step(m: &mut PowerOnMachine, (p1_dirs, p1_buttons): (u8, u8), (p2_dirs, p2_buttons): (u8, u8)) {
    let bits = |b: u8| std::array::from_fn(|i| b & (1 << i) != 0);
    m.set_p1_direction(p1_dirs & R != 0, p1_dirs & L != 0, p1_dirs & D != 0, p1_dirs & U != 0);
    m.set_p1_buttons(bits(p1_buttons));
    m.set_p2_direction(p2_dirs & R != 0, p2_dirs & L != 0, p2_dirs & D != 0, p2_dirs & U != 0);
    m.set_p2_buttons(bits(p2_buttons));
    m.step();
}

/// Birdie (SF5 CE) against Ryu, standing apart with Ryu's centre `gap`
/// pixels in front of Birdie's, both pads the test's, and Birdie's meter
/// full enough for an EX move.
fn scene(gap: i16) -> Option<PowerOnMachine> {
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
    m.set_match_config(manual);
    let mut ready = false;
    for _ in 0..3_000 {
        step(&mut m, (0, 0), (0, 0));
        let v = seen(&m);
        if m.task_positions().contains(&(1, 0x3eafa)) && v.me.present && v.foe.present && v.me.move_id == 1 && v.foe.move_id == 1 {
            ready = true;
            break;
        }
        assert!(m.unrecovered().is_empty(), "the native intro starts without an engine stop");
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
    snapshot.toggle_state.era.fighters[0].super_meter = 2 * STOCK;
    m.restore_snapshot(&snapshot);
    for _ in 0..2 {
        step(&mut m, (0, 0), (0, 0));
    }
    let v = seen(&m);
    assert_eq!((v.me.x, v.foe.x), (BIRDIE_X, BIRDIE_X + gap), "placed");
    assert!(!v.me.facing_left && v.foe.facing_left, "they face each other");
    Some(m)
}

/// What happened to Ryu while Birdie threw his EX Hanging Chain `delay`
/// frames into Ryu's own `ryu` inputs: whether the chain came out, whether
/// its attack was seen live, and whether Ryu was hit (lost health or went
/// into a hit reaction) and was off the ground then.
#[derive(Debug, Default)]
struct Outcome {
    chain: bool,
    struck: bool,
    hit: bool,
    airborne_when_hit: bool,
}

fn exchange(start: &PowerOnMachine, ryu: impl Fn(u32) -> (u8, u8), delay: u32) -> Outcome {
    let mut m = start.clone();
    let health = seen(&m).foe.health;
    let ground = seen(&m).foe.y;
    let command = [(D, 0), (D | R, 0), (R, LK | MK), (R, LK | MK)];
    let mut out = Outcome::default();
    for frame in 0..90u32 {
        let birdie = frame.checked_sub(delay).and_then(|i| command.get(i as usize)).copied().unwrap_or((0, 0));
        step(&mut m, birdie, ryu(frame));
        let v = seen(&m);
        out.chain |= v.me.move_id == EX_HANGING_CHAIN;
        out.struck |= v.me.move_id == EX_HANGING_CHAIN && v.me.active;
        if !out.hit && (v.foe.health < health || (0x30..0x48).contains(&v.foe.move_id)) {
            out.hit = true;
            out.airborne_when_hit = v.foe.y != ground;
        }
        assert!(m.unrecovered().is_empty(), "no engine stop");
    }
    out
}

#[test]
fn the_chain_hits_a_forward_jump_where_it_is_drawn() {
    let Some(start) = scene(130) else { return };
    let jump = |frame: u32| if frame < 3 { (U | L, 0) } else { (0, 0) };
    let outcomes: Vec<(u32, Outcome)> = (0..40).map(|delay| (delay, exchange(&start, jump, delay))).collect();
    // The attack flag clears on the frame the chain connects, so a try that
    // hits may never show it live; every try must at least throw the chain.
    assert!(outcomes.iter().all(|(_, o)| o.chain), "every try throws the chain: {outcomes:?}");
    let caught: Vec<u32> = outcomes.iter().filter(|(_, o)| o.hit && o.airborne_when_hit).map(|&(d, _)| d).collect();
    assert!(!caught.is_empty(), "the chain catches Ryu in the air on some timing: {outcomes:?}");
    eprintln!("the chain catches a forward jump thrown {caught:?} frames after it starts");
}

#[test]
fn the_chain_misses_a_crouch_at_chest_height_range() {
    // Ryu crouching just inside the stand-in's chest-height reach.
    for gap in [50, 60, 70, 80] {
        let Some(start) = scene(gap) else { return };
        let crouch = |_: u32| (D, 0);
        let o = exchange(&start, crouch, 4);
        assert!(o.chain && o.struck, "gap {gap}: the chain comes out and strikes: {o:?}");
        assert!(!o.hit, "gap {gap}: the chain's upper reach does not hit a crouch: {o:?}");
    }
}

