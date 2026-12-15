//! The infinite sweep (CA4, `#373`): the combo searcher's loop detection
//! over every fighter and style, from every moment, at a bigger budget
//! than the suite's check (`crates/sf-engine/tests/infinites.rs`). It runs
//! for hours; its finds are for the maintainer to review: an intended loop goes in
//! `tools/combo_search/intended-loops.json`, a known one awaiting review
//! in `known-loops.json`.
//!
//! `cargo run -p sf-host --release --example infinite_sweep -- <out.txt> [threads] [nodes]`
//!
//! `threads` (default 12) searches that many moments at once; `nodes`
//! (default 30) is how many states the search goes on from after each
//! press. Every loop found goes to `<out.txt>`, the new ones (neither
//! intended nor known) first, with the run time and any search the engine
//! panicked in.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use sf_engine::combo_search::{find_loops, styles, unintended, Budget, IntendedLoops, Moment};
use sf_video::art_pack::ArtPack;
use sf_engine::data_bank::DataBank;
use sf_host::log::Log;
use sf_video::romset::load_assets;

const ROMS: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const INTENDED: &str = "tools/combo_search/intended-loops.json";
const KNOWN: &str = "tools/combo_search/known-loops.json";
const PACK: &str = "assets/sf1-port-art";
/// Evil Ryu's drawings, which the game's own art list leaves out: a
/// fighter attacks only with his catalogue loaded.
const EVIL_RYU: (&str, &str) = (include_str!("../../../art/recipes/evil-ryu.json"), include_str!("../../../art/review/evil-ryu.json"));
const USAGE: &str = "infinite_sweep <out.txt> [threads] [nodes]";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().ok_or(USAGE)?);
    let threads: usize = args.get(1).map_or(Ok(12), |t| t.parse().map_err(|_| USAGE.to_string()))?;
    let nodes: usize = args.get(2).map_or(Ok(30), |t| t.parse().map_err(|_| USAGE.to_string()))?;
    let read = |path: &str| -> Result<IntendedLoops, String> {
        serde_json::from_str(&std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?).map_err(|e| format!("{path}: {e}"))
    };
    let mut passing = read(INTENDED)?;
    passing.loops.extend(read(KNOWN)?.loops);

    let assets = load_assets(ROMS, MANIFEST).map_err(|e| e.to_string())?;
    let mut log = Log::create(&out.with_extension("log"));
    let recipes: Vec<&str> = sf_host::art::RECIPES.iter().copied().chain([EVIL_RYU.0]).collect();
    let reviews: Vec<&str> = sf_host::art::REVIEWS.iter().copied().chain([EVIL_RYU.1]).collect();
    let pack = ArtPack::open(Path::new(PACK)).map_err(|e| format!("{PACK}: {e}"));
    let art = sf_host::art::load_from(&assets, &recipes, &reviews, pack, &mut log).ok_or("the art did not load")?;
    let data = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
    let budget = Budget { nodes, routes: false, ..Budget::default() };
    let pairs = styles();
    let moments = Moment::all();
    let started = Instant::now();
    let (found, problems) = find_loops(&assets.maincpu, &data, &pairs, &moments, budget, threads, None);
    let new = unintended(&found, &passing);
    let all = unintended(&found, &IntendedLoops::default());
    let mut report = vec![format!(
        "infinite sweep: {} fighters and styles, {} moments each, {nodes} nodes a press, {threads} threads: {:.0} s",
        pairs.len(),
        moments.len(),
        started.elapsed().as_secs_f64()
    )];
    report.push(format!("searches that could not run ({}):", problems.len()));
    report.extend(problems.iter().map(|f| format!("  {f}")));
    report.push(format!("new: neither intended nor known ({}):", new.len()));
    report.extend(new.iter().map(|f| format!("  {f}")));
    report.push(format!("every loop found ({}):", all.len()));
    report.extend(all.iter().map(|f| format!("  {f}")));
    let text = report.join("\n") + "\n";
    print!("{text}");
    std::fs::write(&out, &text).map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
