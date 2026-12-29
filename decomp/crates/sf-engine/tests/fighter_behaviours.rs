//! What a fighter's own streams and effects can do that no routine of the
//! ROM's does (ADR-0049): a projectile of his own that lands his own
//! damage and breaks up into his own frames, one his button's strength
//! picks, a teleport to a gap in front of the other fighter, and a ROM
//! projectile's hit that scores for him. The test fighter does each, from
//! his typed data. They need the ROM set, and skip without it.

mod tester;

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{EffectName, EffectRoutine, FighterData, OnTarget, OwnCall, Picks};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::FULL_HEALTH;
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

fn fight(rom: &[u8], p1: FighterData, p2: Option<FighterData>) -> PowerOnMachine {
    let seats = [Some(Seat::Given(Box::new(p1))), p2.map(|p2| Seat::Given(Box::new(p2)))];
    PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), MatchConfig::faithful(), &VERSUS, seats).expect("the fight begins")
}

/// The light punch, pressed for 4 frames every 2 seconds.
fn punches(f: u32) -> [bool; 6] {
    [f % 120 < 4, false, false, false, false, false]
}

/// What a fight shows over `frames`: Ken's health when it first falls,
/// the boxes of the projectiles in flight, and whether a tile was drawn.
struct Seen {
    first_hit: Option<u16>,
    boxes: std::collections::BTreeSet<(u8, u8)>,
    tile_shown: bool,
}

fn watch(m: &mut PowerOnMachine, frames: u32, tile: u16, p2_back: bool) -> Seen {
    let mut seen = Seen { first_hit: None, boxes: Default::default(), tile_shown: false };
    for f in 0..frames {
        m.set_p1_buttons(punches(f));
        m.set_p2_direction(p2_back, false, false, false);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        let read = m.read();
        for p in read.projectiles() {
            seen.boxes.insert((p.half_width, p.half_height));
        }

        let ken = read.player(PlayerId::P2).expect("Ken").health;
        if seen.first_hit.is_none() && ken < FULL_HEALTH {
            seen.first_hit = Some(ken);
        }
        seen.tile_shown |= m.scene().sprites.iter().any(|s| s.code == tile);
    }
    seen
}

/// His own blast flies with its own box, lands his own damage on Ken, and
/// breaks up into its own frames where it was.
#[test]
fn his_own_blast_lands_his_damage_and_breaks_up() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, tester::blaster(), None);
    let seen = watch(&mut m, 600, tester::BREAK_UP_TILE, false);
    let half = tester::BLAST_HALF;
    assert_eq!(seen.boxes, [(half, half)].into(), "only his blast flies, at its own size");
    assert_eq!(seen.first_hit, Some(FULL_HEALTH - u16::from(tester::BLAST_DAMAGE)), "his blast's own damage");
    assert!(seen.tile_shown, "it breaks up into his own frames");
}

/// Guarded, it takes his chip.
#[test]
fn his_own_blast_guarded_takes_his_chip() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, tester::blaster(), None);
    let seen = watch(&mut m, 600, tester::BREAK_UP_TILE, true);
    assert_eq!(seen.first_hit, Some(FULL_HEALTH - u16::from(tester::BLAST_CHIP)), "his blast's own chip");
    assert!(seen.tile_shown, "it breaks up guarded too");
}

/// The frames two fighters walk apart for.
const WALK_APART: u32 = 150;

/// Two blasts that meet break up: neither reaches its fighter. The two
/// walk apart first, so that each has room to fly.
#[test]
fn two_blasts_that_meet_break_up() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, tester::blaster(), Some(tester::blaster()));
    let x = |m: &PowerOnMachine, who| m.read().player(who).expect("in the fight").x;
    for f in 0..WALK_APART {
        m.set_p1_direction(false, true, false, false);
        m.set_p2_direction(true, false, false, false);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
    }
    let apart = x(&m, PlayerId::P2) - x(&m, PlayerId::P1);
    assert!(apart > 100, "they walk apart: {apart}");
    let (mut both_fly, mut broke) = (false, false);
    for f in 0..100 {
        let pressed = punches(f);
        m.set_p1_direction(false, false, false, false);
        m.set_p2_direction(false, false, false, false);
        m.set_p1_buttons(pressed);
        m.set_p2_buttons(pressed);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        both_fly |= m.read().projectiles().count() == 2;
        broke |= m.scene().sprites.iter().any(|s| s.code == tester::BREAK_UP_TILE);
        for who in [PlayerId::P1, PlayerId::P2] {
            assert_eq!(m.read().player(who).expect("in the fight").health, FULL_HEALTH, "{who:?} is not hit, frame {f}");
        }
    }
    assert!(both_fly, "both blasts fly");
    assert!(broke, "they break up where they meet");
}


/// Each punch's strength throws its own projectile: light, medium, heavy.
#[test]
fn his_button_s_strength_picks_his_projectile() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, tester::by_strength(), None);
    let mut thrown = Vec::new();
    for button in 0..3 {
        let mut first = None;
        for f in 0..180u32 {
            let mut pressed = [false; 6];
            pressed[button] = f < 4;
            m.set_p1_buttons(pressed);
            m.step();
            assert_eq!(m.unrecovered(), Vec::<u32>::new(), "button {button}, frame {f}");
            if first.is_none() {
                first = m.read().projectiles().next().map(|p| p.half_width);
            }
        }
        thrown.push(first.expect("a projectile is thrown"));
    }
    assert_eq!(thrown, tester::BY_STRENGTH_HALVES, "light, medium and heavy");
}

/// The gap he comes out at, in front of Ken.
const GAP: u16 = 64;

/// He comes out of his teleport the gap in front of Ken, on his own side.
#[test]
fn he_teleports_to_a_gap_in_front_of_the_other() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, tester::calling(OwnCall::Teleport { gap: GAP }), None);
    let apart = |m: &PowerOnMachine| {
        let read = m.read();
        let x = |who| read.player(who).expect("in the fight").x;
        x(PlayerId::P2) - x(PlayerId::P1)
    };
    let before = apart(&m);
    assert!(before > GAP as i16 + 16, "they begin further apart: {before}");
    let mut gaps = Vec::new();
    for f in 0..30 {
        m.set_p1_buttons([f < 4, false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        gaps.push(apart(&m));
    }
    assert!(gaps.contains(&(GAP as i16)), "he comes out {GAP} in front of Ken: {gaps:?}");
    assert!(gaps.iter().all(|&g| g > 0), "on his own side: {gaps:?}");
}

/// How far his shift moves him up.
const SHIFT: i16 = 24;

/// His shift moves his grid up or down in the frame it runs, and he
/// stays where it put him.
#[test]
fn he_shifts_his_grid_as_his_call_says() {
    let Some(rom) = rom() else { return };
    let mut m = fight(&rom, tester::calling(OwnCall::Shift { down: -SHIFT, sound: 0 }), None);
    let y = |m: &PowerOnMachine| m.read().player(PlayerId::P1).expect("in the fight").y;
    let before = y(&m);
    let mut ys = Vec::new();
    for f in 0..30 {
        m.set_p1_buttons([f < 4, false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {f}");
        ys.push(y(&m));
    }
    assert!(ys.contains(&(before - SHIFT)), "he goes {SHIFT} up: from {before}, {ys:?}");
    assert_eq!(ys.last(), Some(&(before - SHIFT)), "and stays there: {ys:?}");
}

/// A ROM projectile's hit that scores nothing (a shuriken's) scores for
/// him with the points his data names, when it lands.
#[test]
fn a_rom_hit_scores_for_him_when_it_lands() {
    let Some(rom) = rom() else { return };
    let star = |on_target| {
        let mut data = tester::calling(OwnCall::Spawn { effect: EffectName::Own(0), sound: 0 });
        data.animations = tester::blaster().animations;
        data.templates = [(EffectName::Own(0), tester::own_template(8, tester::HITS_TARGET, 0, Some(on_target), None, None))].into();
        data.effects = [(EffectRoutine::ShurikenHits, Picks { damage: vec![tester::PUNCH; 4], streams: vec![] })].into();
        data
    };
    let score = |on_target| {
        let mut m = fight(&rom, star(on_target), None);
        let seen = watch(&mut m, 300, 0, false);
        assert!(seen.first_hit.is_some(), "the star lands");
        m.read().player(PlayerId::P1).expect("in the fight").score
    };
    let plain = score(OnTarget::Rom(EffectRoutine::ShurikenHits));
    let scoring = score(OnTarget::Scores { routine: EffectRoutine::ShurikenHits, score: tester::PUNCH });
    assert_eq!(plain, 0, "a shuriken scores nothing");
    assert!(scoring > 0, "his scores: {scoring}");
}
