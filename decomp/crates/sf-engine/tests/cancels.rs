//! Cancels run in the rules layer (ADR-0042): in the window a cancelable
//! normal opens when it connects, a special's command cuts the normal
//! short. Each move's window is in the fighter's typed data, and Ryu's and
//! Ken's are the fighter export's. The fights need the ROM set, and skip
//! without it.

use std::path::Path;

use lifted_engine::config::{MatchConfig, Preset};
use lifted_engine::direct::{Country, DirectStart, Players};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::Book;
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::TournamentFighter;
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const EXPORT: &str = "../../../docs/reference/fighter-export";

const JAB: u8 = 0x0d;
const HADOKEN: u8 = 0x1a;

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

/// Ryu walks toward Ken for `walk` frames, jabs on frame 60, and makes the
/// Hadoken's command with a second jab as the first plays out: the jab
/// begins on frame 62, and against Ken connects on 65 and ends on 69. Ryu's
/// move on each frame from the first jab on.
fn jab_then_hadoken(rom: &[u8], config: MatchConfig, walk: u32) -> Vec<u8> {
    let mut m = fight(rom, config);
    let mut slots = Vec::new();
    for frame in 0..110 {
        let (down, forward) = match frame {
            63..64 => (true, false),
            64..65 => (true, true),
            65..68 => (false, true),
            _ => (false, frame < walk.min(58)),
        };
        m.set_p1_direction(forward, false, down, false);
        let jab = (60..62).contains(&frame) || (64..66).contains(&frame);
        m.set_p1_buttons([jab, false, false, false, false, false]);
        m.step();
        if frame >= 60 {
            slots.push(m.read().player(PlayerId::P1).expect("Ryu").current_move.slot);
        }
    }
    slots
}

/// The frame, from the first jab's, on which Ryu's jab ends and the frame
/// on which his Hadoken begins, if it does.
fn jab_and_hadoken(slots: &[u8]) -> (Option<usize>, Option<usize>) {
    let jab = slots.iter().position(|&s| s == JAB);
    let ends = jab.and_then(|from| slots[from..].iter().position(|&s| s != JAB).map(|n| from + n));
    (ends, slots.iter().position(|&s| s == HADOKEN))
}

#[test]
fn a_hadoken_s_command_cancels_a_jab_that_connects_with_cancels() {
    let Some(rom) = rom() else { return };
    let cancels = MatchConfig::faithful().with_cancels(true);
    let (_, hadoken) = jab_and_hadoken(&jab_then_hadoken(&rom, cancels, 60));
    let (jab_ends, without) = jab_and_hadoken(&jab_then_hadoken(&rom, MatchConfig::faithful(), 60));
    let (hadoken, jab_ends) = (hadoken.expect("the jab is cancelled into the Hadoken"), jab_ends.expect("the jab ends"));
    assert!(hadoken < jab_ends, "the Hadoken on frame {hadoken} cuts the jab, which ends on frame {jab_ends}");
    assert!(without.is_none_or(|w| w >= jab_ends), "1987 starts no Hadoken before the jab ends: {without:?}");
}

#[test]
fn a_jab_that_misses_opens_no_window() {
    let Some(rom) = rom() else { return };
    let cancels = MatchConfig::faithful().with_cancels(true);
    let slots = jab_then_hadoken(&rom, cancels, 0);
    let (jab_ends, hadoken) = jab_and_hadoken(&slots);
    let jab_ends = jab_ends.expect("the jab ends");
    assert!(hadoken.is_none_or(|h| h >= jab_ends), "a whiffed jab is not cancelled: {slots:?}");
}

/// Each of Ryu's and Ken's normals the export plays against its dummy in
/// its Sf1Plus style, the style cancels are tuned for: its slot, its
/// strength, and whether it cancels into a special.
fn exported(name: &str) -> Vec<(String, u8, u8, bool)> {
    let path = Path::new(EXPORT).join(format!("{name}.json"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let file: serde_json::Value = serde_json::from_str(&text).expect("the export is JSON");
    let style = file["styles"].as_array().expect("styles").iter().find(|s| s["revision"] == "Sf1Plus").expect("the Sf1Plus style");
    let specials = ["HADOKEN", "SHORYUKEN", "TATSUMAKI"];
    style["played"]
        .as_array()
        .expect("played")
        .iter()
        .filter_map(|n| {
            let name = n.as_str().expect("a name");
            let m = &file["moves"][name];
            m.get("on_hit")?;
            let slot = m["slot"].as_u64().expect("slot") as u8;
            let cancels = m["cancels_into"].as_array().is_some_and(|into| into.iter().any(|s| specials.contains(&s.as_str().unwrap_or(""))));
            Some((name.to_string(), slot, m["strength"].as_u64().expect("strength") as u8, cancels))
        })
        .filter(|&(_, slot, _, _)| slot < 0x19)
        .collect()
}

#[test]
fn ryu_s_and_ken_s_cancel_windows_are_the_export_s() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    let mut checked = 0;
    for (fighter, name) in [(TournamentFighter::Ryu, "ryu"), (TournamentFighter::Ken, "ken")] {
        let controls = &book.fighter(fighter).expect("in the ROM").controls;
        for (mv, slot, strength, cancels) in exported(name) {
            let window = controls.cancel_window(slot, strength);
            assert_eq!(window != 0, cancels, "{name}'s {mv}: a window of {window}");
            checked += 1;
        }
    }
    assert!(checked > 20, "{checked} normals checked");
}

#[test]
fn the_cpu_s_fighters_have_no_cancels() {
    let Some(rom) = rom() else { return };
    let book = Book::from_rom(&rom);
    for fighter in TournamentFighter::ALL.into_iter().filter(|f| !matches!(f, TournamentFighter::Ryu | TournamentFighter::Ken)) {
        assert!(book.fighter(fighter).expect("in the ROM").controls.cancels.is_empty(), "{fighter:?}");
    }
}


/// Under Definitive Overhaul, Ryu crouches, jabs on frame 60, and makes the
/// Hadoken's command with a second jab as the first plays out. Ken's
/// hitstun and health on each frame from the first jab on.
fn crouching_jab_then_hadoken(rom: &[u8]) -> Vec<(u8, u16)> {
    let mut m = fight(rom, MatchConfig::from_preset(Preset::DefinitiveOverhaul));
    let mut seen = Vec::new();
    for frame in 0..110u32 {
        m.set_p1_direction(frame < 50 || (65..71).contains(&frame), false, (58..66).contains(&frame), false);
        m.set_p1_buttons([(60..62).contains(&frame) || (67..69).contains(&frame), false, false, false, false, false]);
        m.step();
        if frame >= 60 {
            let ken = m.read().player(PlayerId::P2).expect("Ken").clone();
            seen.push((ken.hitstun, ken.health));
        }
    }
    seen
}

#[test]
fn a_crouching_jab_cancelled_into_a_hadoken_combos_under_definitive_overhaul() {
    let Some(rom) = rom() else { return };
    let seen = crouching_jab_then_hadoken(&rom);
    let hits: Vec<usize> = (1..seen.len()).filter(|&f| seen[f].1 < seen[f - 1].1).collect();
    assert_eq!(hits.len(), 2, "the jab and the Hadoken hit: {seen:?}");
    assert!(seen[hits[1] - 1].0 > 0, "Ken is still in the jab's hitstun as the Hadoken hits: {seen:?}");
}
