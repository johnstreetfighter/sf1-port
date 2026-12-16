//! CA4 (`#373`): the infinite check. The combo searcher's loop detection
//! runs over every fighter and style in the corner, against a standing
//! and a crouching defender, and the check fails on any infinite not in
//! the maintainer's intended-loops list
//! (`tools/combo_search/intended-loops.json`) or its list of known finds
//! (`known-loops.json`: found, not intended, awaiting the maintainer's
//! review), naming fighter, style and route. Local ROMs and the art pack
//! only.
//!
//! The full check takes about two hours on eight threads, so the suite
//! skips it (the maintainer, 2026-12-15): run it by name with `--ignored`,
//! or run the sweep (`cargo run --release -p sf-host --example
//! infinite_sweep`). The planted-infinite test keeps the check honest in
//! the suite.
//!
//! An infinite is a route whose last presses bring the fight back to the
//! state it had before them, with no meter spent, and whose cycle then
//! combos ten more times repeated (the maintainer's definition, 2026-12-15).

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use sf_engine::combo_search::{self, fighter_name, plant_infinite, style_name, styles, unintended, Budget, IntendedLoop, IntendedLoops, Loop, Meter, Moment, Plant};
use sf_engine::data_bank::DataBank;
use sf_engine::era::{Loadout, Revision};
use sf_engine::roster::{RosterFighter, TournamentFighter};
use sf_engine::route_book::{Reach, Stance};
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::romset::load_assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const INTENDED: &str = include_str!("../../../tools/combo_search/intended-loops.json");
const KNOWN: &str = include_str!("../../../tools/combo_search/known-loops.json");
/// Every fighter's art: a fighter attacks only with his catalogue loaded.
const RECIPES: [&str; 14] = [
    include_str!("../../../art/recipes/adon.json"),
    include_str!("../../../art/recipes/birdie.json"),
    include_str!("../../../art/recipes/bison.json"),
    include_str!("../../../art/recipes/eagle.json"),
    include_str!("../../../art/recipes/evil-ryu.json"),
    include_str!("../../../art/recipes/geki.json"),
    include_str!("../../../art/recipes/gen.json"),
    include_str!("../../../art/recipes/joe.json"),
    include_str!("../../../art/recipes/ken.json"),
    include_str!("../../../art/recipes/lee.json"),
    include_str!("../../../art/recipes/mike.json"),
    include_str!("../../../art/recipes/retsu.json"),
    include_str!("../../../art/recipes/ryu.json"),
    include_str!("../../../art/recipes/sagat.json"),
];
const REVIEWS: [&str; 14] = [
    include_str!("../../../art/review/adon.json"),
    include_str!("../../../art/review/birdie.json"),
    include_str!("../../../art/review/bison.json"),
    include_str!("../../../art/review/eagle.json"),
    include_str!("../../../art/review/evil-ryu.json"),
    include_str!("../../../art/review/geki.json"),
    include_str!("../../../art/review/gen.json"),
    include_str!("../../../art/review/joe.json"),
    include_str!("../../../art/review/ken.json"),
    include_str!("../../../art/review/lee.json"),
    include_str!("../../../art/review/mike.json"),
    include_str!("../../../art/review/retsu.json"),
    include_str!("../../../art/review/ryu.json"),
    include_str!("../../../art/review/sagat.json"),
];

/// The check's budget: states gone on from after each press, per moment.
/// The routes themselves are not measured; only the loops are kept.
const CHECK: Budget = Budget { nodes: 8, prune: true, routes: false };
/// Searches run at once.
const THREADS: usize = 8;

type Style = (Revision, Loadout);

/// The moments the check searches: in the corner, touching, a standing
/// and a crouching defender.
fn moments() -> [Moment; 2] {
    [Stance::Standing, Stance::Crouching].map(|stance| Moment { reach: Reach::Ground, apart: None, corner: true, stance, meter: Meter::Full })
}

fn load() -> Option<(Vec<u8>, Arc<DataBank>)> {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return None;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let art = load_art_from(&assets, &ArtSources { recipes: &RECIPES, reviews: Some(&REVIEWS), pack: Ok(&pack) }).expect("the art loads");
    let data = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
    Some((assets.maincpu, data))
}

/// The check's search over `pairs` (see [`combo_search::find_loops`]).
fn find_loops(rom: &[u8], data: &Arc<DataBank>, pairs: &[(RosterFighter, Style)], moments: &[Moment], plant: Option<Plant>) -> (Vec<(RosterFighter, Style, Vec<Loop>)>, Vec<String>) {
    combo_search::find_loops(rom, data, pairs, moments, CHECK, THREADS, plant)
}

#[test]
fn the_intended_and_known_loops_lists_read() {
    let names: Vec<(String, String)> = styles().into_iter().map(|(f, s)| (fighter_name(f), style_name(s))).collect();
    for (file, text) in [("intended-loops.json", INTENDED), ("known-loops.json", KNOWN)] {
        let list: IntendedLoops = serde_json::from_str(text).unwrap_or_else(|e| panic!("{file} reads: {e}"));
        for l in &list.loops {
            assert!(names.contains(&(l.fighter.clone(), l.style.clone())), "{file}: {} in {}: no such fighter and style", l.fighter, l.style);
            assert!(!l.cycle.is_empty() && !l.why.is_empty(), "{file}: {} in {}: a cycle and a why", l.fighter, l.style);
        }
    }
}

#[test]
fn every_fighter_can_be_checked_in_every_style() {
    let pairs = styles();
    let tournament = pairs.iter().filter(|(f, _)| matches!(f, RosterFighter::Tournament(_))).count();
    eprintln!("{} pairs: {tournament} tournament, {} bonus", pairs.len(), pairs.len() - tournament);
    for fighter in TournamentFighter::ALL {
        assert!(pairs.iter().any(|(f, _)| *f == RosterFighter::Tournament(fighter)), "{fighter:?} has styles");
    }
    assert!(pairs.contains(&(RosterFighter::Tournament(TournamentFighter::Ryu), (Revision::Sf1Plus, Loadout::Standard))));
}

#[test]
fn a_planted_infinite_fails_the_check_naming_fighter_style_and_route() {
    let Some((rom, data)) = load() else { return };
    let pair = (RosterFighter::Tournament(TournamentFighter::Ryu), (Revision::Sf1Plus, Loadout::Standard));
    let (found, panics) = find_loops(&rom, &data, &[pair], &moments()[..1], Some(plant_infinite));
    assert!(panics.is_empty(), "{panics:#?}");
    let failures = unintended(&found, &IntendedLoops::default());
    eprintln!("planted: {failures:#?}");
    assert!(!failures.is_empty(), "the planted infinite is found");
    assert!(failures.iter().all(|f| f.starts_with("Ryu in Sf1Plus/Standard: ") && f.contains(", then repeat ")), "{failures:#?}");
    // Marked as intended, the same loops pass.
    let intended = IntendedLoops {
        note: String::new(),
        loops: found[0].2.iter().map(|l| IntendedLoop { fighter: "Ryu".into(), style: "Sf1Plus/Standard".into(), cycle: l.cycle(), why: "planted".into() }).collect(),
    };
    assert!(unintended(&found, &intended).is_empty(), "intended loops pass");
    // The plant made loops the same search without it does not find.
    let (clean, _) = find_loops(&rom, &data, &[pair], &moments()[..1], None);
    let cycles: Vec<_> = clean[0].2.iter().map(Loop::cycle).collect();
    assert!(found[0].2.iter().any(|l| !cycles.contains(&l.cycle())), "the plant made loops");
}

#[test]
#[ignore = "about two hours on eight threads: run it by name with --ignored, or run the infinite_sweep example"]
fn every_fighter_and_style_is_free_of_new_infinites() {
    let Some((rom, data)) = load() else { return };
    let mut intended: IntendedLoops = serde_json::from_str(INTENDED).expect("the intended-loops list reads");
    let known: IntendedLoops = serde_json::from_str(KNOWN).expect("the known-loops list reads");
    intended.loops.extend(known.loops);
    let pairs = styles();
    let started = Instant::now();
    let (found, panics) = find_loops(&rom, &data, &pairs, &moments(), None);
    let loops: usize = found.iter().map(|(_, _, l)| l.len()).sum();
    eprintln!("the infinite check: {} fighters and styles, {} moments each, {loops} loops found, {:.0} s", pairs.len(), moments().len(), started.elapsed().as_secs_f64());
    // Every loop found, listed or not, so the known list can be pruned of
    // the ones a fix has taken away.
    for line in unintended(&found, &IntendedLoops::default()) {
        eprintln!("found: {line}");
    }
    let mut failures = unintended(&found, &intended);
    failures.extend(panics);
    assert!(failures.is_empty(), "{} failures (infinites neither intended nor known, and searches that could not run):\n{}", failures.len(), failures.join("\n"));
}


