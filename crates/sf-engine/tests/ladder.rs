//! CA1 (`#370`): the rating ladder plays real matches. Local ROMs only.
//!
//! A small schedule of Ryu and Ken (who need no art pack) is played twice
//! from one seed and gives the same results, on any number of threads; and
//! a version's own numbers reach its matches.

use std::path::Path;
use std::sync::Arc;

use sf_engine::data_bank::DataBank;
use sf_engine::ladder::{play, schedule, Game, Version};
use sf_engine::roster::TournamentFighter;
use sf_video::romset::load_assets;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn rom() -> Option<(Vec<u8>, Arc<DataBank>)> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("local ROM set assembles");
    let data = Arc::new(DataBank::build(&assets.maincpu, &[]));
    Some((assets.maincpu, data))
}

const SHOTOS: [[TournamentFighter; 2]; 2] = [[TournamentFighter::Ryu, TournamentFighter::Ken], [TournamentFighter::Ken, TournamentFighter::Ryu]];

fn run(rom: &[u8], data: &Arc<DataBank>, versions: &[Version], seed: u64, threads: usize) -> Vec<Game> {
    let slots = schedule(versions.len(), &SHOTOS, 1, seed);
    play(rom, data.clone(), versions, &slots, threads, &|_| {}).expect("the matches run")
}

#[test]
fn the_same_seed_gives_the_same_results_on_any_number_of_threads() {
    let Some((rom, data)) = rom() else { return };
    let versions = [Version::shipped(2), Version::shipped(4)];
    let a = run(&rom, &data, &versions, 11, 4);
    assert_eq!(a.len(), 4);
    assert_eq!(run(&rom, &data, &versions, 11, 1), a, "one thread, the same results");
    assert!(a.iter().all(|g| [0.0, 0.5, 1.0].contains(&g.score)));
}

#[test]
fn a_versions_own_numbers_reach_its_matches() {
    let Some((rom, data)) = rom() else { return };
    let shipped = Version::shipped(4);
    // A CPU that never guards and reacts very late plays other matches.
    let weak: Version = serde_json::from_str(r#"{"name":"weak","level":4,"delays":[40,50],"knobs":{"guard":0,"anticipate":0}}"#).unwrap();
    let twin = Version { name: "twin".into(), ..Version::shipped(4) };
    let base = run(&rom, &data, &[shipped.clone(), twin], 3, 4);
    let other = run(&rom, &data, &[shipped, weak], 3, 4);
    assert_ne!(base, other, "the weak version's numbers changed its matches");
}

/// Every version checked in under `tools/ladder` loads, and the league and
/// each candidate can all meet.
#[test]
fn the_checked_in_league_and_candidates_load_and_can_meet() {
    let read = |dir: &str| -> Vec<Version> {
        let mut files: Vec<_> = std::fs::read_dir(Path::new("../../tools/ladder").join(dir)).unwrap().map(|e| e.unwrap().path()).collect();
        files.sort();
        files.iter().map(|f| serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display()))).collect()
    };
    let league = read("league");
    assert!(league.len() >= 2);
    sf_engine::ladder::check(&league).unwrap();
    for candidate in read("candidates") {
        let mut all = league.clone();
        all.push(candidate);
        sf_engine::ladder::check(&all).unwrap();
    }
}
