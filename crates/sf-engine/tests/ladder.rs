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

/// PS12 (`#398`): a version's play style reaches its matches, and so do
/// the style numbers it sets: one match of Ryu against Ken at Difficult
/// plays differently with Player 2 in ZONING, and again with ZONING's
/// pressure and aggression set to 100, and the same as HOME with HOME
/// named. ZONING, as Ken's HOME is RUSHDOWN (PS8, `#394`; DF1, `#443`).
#[test]
fn a_versions_style_and_style_knobs_reach_its_matches() {
    use sf_engine::era::{Loadout, Revision};
    use sf_engine::measure::{measure_match_tuned, MeasureSpec};
    let Some((rom, data)) = rom() else { return };
    let spec = MeasureSpec {
        fighters: [TournamentFighter::Ryu, TournamentFighter::Ken],
        styles: [(Revision::Sf1Plus, Loadout::Standard); 2],
        difficulty: [3; 2],
        seed: 5,
        stronger: [true; 2],
    };
    let report = |p2: &str| {
        let version: Version = serde_json::from_str(p2).unwrap();
        let numbers = Some(version.numbers().unwrap());
        std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn({
                let (rom, data) = (rom.clone(), data.clone());
                move || measure_match_tuned(&rom, Some(data), &spec, [Some(Version::shipped(3).numbers().unwrap()), numbers]).unwrap()
            })
            .unwrap()
            .join()
            .unwrap()
    };
    let home = report(r#"{"name":"home","level":3}"#);
    assert_eq!(report(r#"{"name":"home","level":3,"style":"Home"}"#), home);
    let zoning = report(r#"{"name":"zoning","level":3,"style":"Zoning"}"#);
    assert_ne!(zoning, home, "ZONING plays another match");
    let eased = report(r#"{"name":"eased","level":3,"style":"Zoning","style_knobs":{"pressure":100,"aggression":100}}"#);
    assert_ne!(eased, zoning, "its style knobs change its play");
}

/// Every version checked in under `tools/ladder` loads, and the league and
/// each candidate can all meet, and so can each fighter's tuned levels and
/// their field (`tuned/<fighter>`, CA6).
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
    // A fighter's tuned levels (CA6) meet each other and their field.
    let tuned = Path::new("../../tools/ladder/tuned");
    if tuned.is_dir() {
        for fighter in std::fs::read_dir(tuned).unwrap() {
            let dir = format!("tuned/{}", fighter.unwrap().file_name().to_string_lossy());
            let versions = read(&dir);
            assert!(versions.len() >= 2, "{dir}: a field and a version");
            sf_engine::ladder::check(&versions).unwrap_or_else(|e| panic!("{dir}: {e}"));
        }
    }
}

/// PS2 (`#388`): the ladder and tuner files checked in before the round
/// posture's knobs existed (`tuned/ryu` and the rest) still load, and play
/// every posture knob at their level's shipped value: a version names only
/// the knobs it changes.
#[test]
fn versions_saved_before_the_posture_knobs_play_them_at_their_defaults() {
    use sf_engine::fair_cpu::{Level, Tuning, KNOBS};
    let posture = |name: &str| ["posture_", "protect_", "chase_"].iter().any(|p| name.starts_with(p));
    let knobs: Vec<_> = KNOBS.iter().filter(|k| posture(k.name)).collect();
    assert_eq!(knobs.len(), 19, "the posture's knobs");
    let root = Path::new("../../tools/ladder");
    let mut dirs = vec![root.join("league"), root.join("candidates")];
    if let Ok(tuned) = std::fs::read_dir(root.join("tuned")) {
        dirs.extend(tuned.map(|e| e.unwrap().path()));
    }
    let mut checked = 0;
    for dir in dirs {
        for file in std::fs::read_dir(&dir).unwrap() {
            let file = file.unwrap().path();
            let version: Version = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
            assert!(!version.knobs.keys().any(|name| posture(name)), "{}: written before the posture's knobs", file.display());
            let tune = version.numbers().unwrap_or_else(|e| panic!("{}: {e}", file.display())).tune;
            let shipped = Tuning::of(Level::from_difficulty(version.level));
            for knob in &knobs {
                assert_eq!((knob.get)(&tune), (knob.get)(&shipped), "{}: {}", file.display(), knob.name);
            }
            checked += 1;
        }
    }
    assert!(checked >= 8, "{checked} files");
}

/// CA6 (`#375`): a few generations of the tuner, Ryu against Ken (no art
/// pack needed), give the same search on one thread and on four, and the
/// search moves its knobs.
#[test]
fn the_tuner_repeats_its_search_on_any_number_of_threads() {
    use sf_engine::fair_cpu::{Level, Tuning};
    use sf_engine::ladder::{scores, subject_schedule};
    use sf_engine::tuner::{elo_of, generation_seed, Cmaes, Goal, KnobSpace};
    let Some((rom, data)) = rom() else { return };
    let search = |threads: usize| {
        let space = KnobSpace::new(Tuning::of(Level::from_difficulty(4)));
        let start = space.start();
        let mut es = Cmaes::new(start.clone(), 0.1, Some(4), 21);
        let field = Version { name: "field".into(), ..Version::shipped(4) };
        for g in 0..2 {
            let xs = es.ask();
            let mut versions = vec![field.clone()];
            versions.extend(xs.iter().enumerate().map(|(i, x)| Version { name: format!("c{i}"), knobs: space.changed(&space.tuning(x)), ..Version::shipped(4) }));
            let slots = subject_schedule(TournamentFighter::Ryu, &[TournamentFighter::Ken], &[1, 2, 3, 4], 0, 1, generation_seed(21, g));
            let games = play(&rom, data.clone(), &versions, &slots, threads, &|_| {}).expect("the matches run");
            let scored = scores(versions.len(), &games);
            let fitness: Vec<f64> = xs.iter().enumerate().map(|(i, x)| Goal::Strongest.fitness(elo_of(scored[i + 1].0, scored[i + 1].1), x, &start)).collect();
            es.tell(&fitness);
        }
        (es.mean().to_vec(), start)
    };
    let (one, start) = search(1);
    let (four, _) = search(4);
    assert_eq!(one, four, "one thread and four, the same search");
    assert_ne!(one, start, "the search moved its knobs");
}
