//! True combos run in the rules layer (ADR-0042): a fighter in a ground
//! hit reaction can be hit again for the hitstun of the move that hit him,
//! and a guarded attack holds a person's guard for its blockstun. The read
//! model shows both. Ryu's and Ken's numbers are the fighter export's. The
//! fights need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players};
use lifted_engine::fighter::PlayerId;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::TournamentFighter;
use lifted_engine::rules::true_combos::{stun, Stun};
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const EXPORT: &str = "../../../docs/reference/fighter-export";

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

/// What Ken's side shows on a frame: his move's slot, whether he can be
/// hit, his hitstun and his blockstun.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ken {
    slot: u8,
    invulnerable: bool,
    hitstun: u8,
    blockstun: u8,
}

/// Ryu walks up to Ken for 60 frames and jabs; Ken holds back from
/// `guard` on, if at all. Ken's side for the 40 frames after the jab.
fn jab(rom: &[u8], config: MatchConfig, guard: bool) -> Vec<Ken> {
    let mut m = fight(rom, config);
    let mut seen = Vec::new();
    for frame in 0..100 {
        m.set_p1_direction(frame < 60, false, false, false);
        m.set_p1_buttons([(60..62).contains(&frame), false, false, false, false, false]);
        m.set_p2_direction(guard && frame >= 55, false, false, false);
        m.step();
        if frame >= 60 {
            let p2 = *m.read().player(PlayerId::P2).expect("Ken is there");
            seen.push(Ken { slot: p2.current_move.slot, invulnerable: p2.boxes.invulnerable, hitstun: p2.hitstun, blockstun: p2.blockstun });
        }
    }
    seen
}

/// The frames Ken is in his hit reaction (`0x30` on).
fn reacting(seen: &[Ken]) -> Vec<&Ken> {
    seen.iter().filter(|k| (0x30..0x40).contains(&k.slot)).collect()
}

#[test]
fn a_hit_reaction_can_be_hit_for_the_jab_s_hitstun_with_true_combos() {
    let Some(rom) = rom() else { return };
    let combos = jab(&rom, MatchConfig::faithful().with_true_combos(true), false);
    let reaction = reacting(&combos);
    assert!(!reaction.is_empty(), "the jab hits: {combos:?}");
    assert!(reaction.iter().all(|k| !k.invulnerable), "he can be hit all through it: {combos:?}");
    assert_eq!(reaction.first().map(|k| k.hitstun), Some(stun(Some(TournamentFighter::Ryu), 0x0d, 1).hit), "the jab's hitstun, from the hit: {combos:?}");
    assert_eq!(reaction.len(), 9, "it lasts the jab's hitstun: {combos:?}");

    let faithful = jab(&rom, MatchConfig::faithful(), false);
    let reaction = reacting(&faithful);
    assert!(reaction.len() > 20 && reaction.iter().skip(1).all(|k| k.invulnerable && k.hitstun == 0), "1987's reaction is whole: {faithful:?}");
}

#[test]
fn a_guarded_jab_holds_a_person_s_guard_for_its_blockstun_with_true_combos() {
    let Some(rom) = rom() else { return };
    let block = stun(Some(TournamentFighter::Ryu), 0x0d, 1).block;
    // The standard guard: in 1987's, back held walks him away in the middle
    // of his walk, and the jab hits him.
    let guard = MatchConfig::faithful().with_standard_high_low_block(true);
    let combos = jab(&rom, guard.with_true_combos(true), true);
    assert!(reacting(&combos).is_empty(), "he guards: {combos:?}");
    assert_eq!(combos.iter().map(|k| k.blockstun).max(), Some(block), "the jab's blockstun, from the guard: {combos:?}");
    let faithful = jab(&rom, guard, true);
    assert!(reacting(&faithful).is_empty() && faithful.iter().all(|k| k.blockstun == 0), "1987 has none: {faithful:?}");
}

/// Each of Ryu's and Ken's moves the export plays in its Sf1Plus style,
/// the style true combos are tuned for: its slot, its strength, and the
/// hitstun and blockstun it gave the dummy where it shows one.
fn exported(name: &str) -> Vec<(String, u8, u8, Option<u8>, Option<u8>)> {
    let path = Path::new(EXPORT).join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: serde_json::Value = serde_json::from_str(&text).expect("the export is JSON");
    let style = file["styles"].as_array().expect("styles").iter().find(|s| s["revision"] == "Sf1Plus").expect("the Sf1Plus style");
    let number = |v: &serde_json::Value| v.as_u64().map(|n| n as u8);
    style["played"]
        .as_array()
        .expect("played")
        .iter()
        .map(|n| {
            let name = n.as_str().expect("a name");
            let m = &file["moves"][name];
            (name.to_string(), number(&m["slot"]).expect("slot"), number(&m["strength"]).expect("strength"), number(&m["on_hit"]["hitstun"]), number(&m["on_block"]["blockstun"]))
        })
        .collect()
}

#[test]
fn ryu_s_and_ken_s_stun_is_the_export_s() {
    for (name, fighter) in [("ryu", TournamentFighter::Ryu), ("ken", TournamentFighter::Ken)] {
        let mut checked = 0;
        for (mv, slot, strength, hitstun, blockstun) in exported(name) {
            let Stun { hit, block } = stun(Some(fighter), slot, strength);
            // A hitstun of 0 is a hit that leaves the 1987 reaction: one in
            // the air, a knock-down or a projectile's.
            if let Some(h) = hitstun.filter(|&h| h != 0) {
                assert_eq!(hit, h, "{name}'s {mv}: hitstun");
                checked += 1;
            }
            if let Some(b) = blockstun {
                assert_eq!(block, b, "{name}'s {mv}: blockstun");
                checked += 1;
            }
        }
        assert!(checked > 20, "{name}: {checked} numbers checked");
    }
}
