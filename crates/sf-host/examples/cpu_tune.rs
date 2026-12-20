//! The Fair CPU tuner (CA6, `#375`): CMA-ES moves CA5's knobs for one
//! fighter's matches and writes what it finds as a ladder version. What the
//! search and its goals are is in `sf_engine::tuner`; how to run and rate a
//! tuning is in `tools/ladder/README.md`.
//!
//! `cargo run -p sf-host --release --example cpu_tune -- <out-folder> <name> <start.json> <field.json> <fighter> <generations> <rounds> <seed> <threads> [--target <elo> --pull <elo>] [--sigma <s>] [--lambda <n>]`
//!
//! Each generation's candidates are the start version (its level, delays
//! and knobs) with the knobs the search proposes. Each plays `<fighter>`
//! against the field version playing every other fighter, `<rounds>`
//! rounds, both ways round (22 matches a round in SF1+), all of a
//! generation on the same seeds. A candidate's fitness is its rating
//! against the field: the highest, or with `--target`, the nearest the
//! target plus `--pull` Elo for each whole range its knobs move on average
//! from the level's shipped values (so a search continued from a tuned
//! version still keeps near them). The distribution's mean, as a version
//! named `<name>`, is written to `<out-folder>/<name>.json` every
//! generation, and each generation's line to `<out-folder>/<name>.tsv`.
//! The same seed gives the same search on any number of threads.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use sf_engine::data_bank::DataBank;
use sf_engine::fair_cpu::Tuning;
use sf_engine::fair_cpu::Level;
use sf_engine::ladder::{play, scores, subject_schedule, Version};
use sf_engine::roster::TournamentFighter;
use sf_engine::tuner::{elo_of, generation_seed, Cmaes, Goal, KnobSpace};
use sf_host::log::Log;
use sf_video::romset::load_assets;

const ROMS: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const USAGE: &str = "cpu_tune <out-folder> <name> <start.json> <field.json> <fighter> <generations> <rounds> <seed> <threads> [--target <elo> --pull <elo>] [--sigma <s>] [--lambda <n>]";

fn number<T: std::str::FromStr>(text: Option<&String>, what: &str) -> Result<T, String> {
    let text = text.ok_or_else(|| format!("missing {what}\n{USAGE}"))?;
    text.parse().map_err(|_| format!("{what} {text:?} is not a number\n{USAGE}"))
}

fn version(path: &Path) -> Result<Version, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let v: Version = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    v.numbers()?;
    Ok(v)
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().ok_or(USAGE)?);
    let name = args.get(1).ok_or(USAGE)?.clone();
    let start = version(Path::new(args.get(2).ok_or(USAGE)?))?;
    let mut field = version(Path::new(args.get(3).ok_or(USAGE)?))?;
    let fighter = args.get(4).ok_or(USAGE)?;
    let subject = *TournamentFighter::ALL
        .iter()
        .find(|f| format!("{f:?}").eq_ignore_ascii_case(fighter))
        .ok_or_else(|| format!("no tournament fighter named {fighter}"))?;
    let generations: u64 = number(args.get(5), "generations")?;
    let rounds: u32 = number(args.get(6), "rounds")?;
    let seed: u64 = number(args.get(7), "seed")?;
    let threads: usize = number(args.get(8), "threads")?;
    let (mut target, mut pull, mut sigma, mut lambda) = (None, 0.0, 0.1, None);
    let mut rest = args.iter().skip(9);
    while let Some(arg) = rest.next() {
        match arg.as_str() {
            "--target" => target = Some(number(rest.next(), "--target")?),
            "--pull" => pull = number(rest.next(), "--pull")?,
            "--sigma" => sigma = number(rest.next(), "--sigma")?,
            "--lambda" => lambda = Some(number(rest.next(), "--lambda")?),
            _ => return Err(format!("unknown argument {arg}\n{USAGE}")),
        }
    }
    let goal = match target {
        Some(elo) => Goal::Target { elo, pull },
        None => Goal::Strongest,
    };
    // The field's own name may be the start's; the ladder needs them apart.
    field.name = format!("field: {}", field.name);

    let shipped = KnobSpace::new(Tuning::of(Level::from_difficulty(start.level)));
    let space = KnobSpace::new(start.tuning()?);
    let begin = space.start();
    // The pull is always toward the level's shipped values, so a search
    // continued from a tuned version still keeps near them.
    let home = shipped.start();
    let as_version = |x: &[f64], name: String, note: String| Version {
        name,
        level: start.level,
        stronger: start.stronger,
        delays: start.delays.or(Some({
            let d = start.numbers().expect("the start's numbers").delays;
            [d.reaction, d.unfocused]
        })),
        knobs: shipped.changed(&space.tuning(x)),
        style: start.style,
        style_knobs: start.style_knobs.clone(),
        note,
    };

    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    let assets = load_assets(ROMS, MANIFEST).map_err(|e| e.to_string())?;
    let mut log = Log::create(&out.join(format!("{name}.log")));
    let art = sf_host::art::load_with_fallbacks(&assets, &[Path::new(ROMS)], &[Path::new("assets").to_path_buf()], &mut log);
    let Some(art) = art else { return Err("the art pack did not load, and the field needs every fighter".into()) };
    let data = Arc::new(DataBank::build(&assets.maincpu, &art.catalogues));
    let opponents: Vec<TournamentFighter> = TournamentFighter::ALL.iter().copied().filter(|&f| f != subject).collect();

    let mut es = Cmaes::new(begin.clone(), sigma, lambda, seed);
    let candidates: Vec<usize> = (1..=es.lambda()).collect();
    eprintln!(
        "{name}: {} knobs, {} candidates a generation, {} matches each ({rounds} rounds), {generations} generations, goal {goal:?}",
        space.len(),
        es.lambda(),
        rounds as usize * opponents.len() * 2
    );
    let mut tsv = String::from("generation\tseconds\tsigma\tcondition\tbest elo\tmedian elo\tworst elo\tbest fitness\tmoved\n");
    let started = Instant::now();
    for g in 0..generations {
        let xs = es.ask();
        let mut versions = vec![field.clone()];
        versions.extend(xs.iter().enumerate().map(|(i, x)| as_version(x, format!("candidate {i}"), String::new())));
        let slots = subject_schedule(subject, &opponents, &candidates, 0, rounds, generation_seed(seed, g));
        let games = play(&assets.maincpu, data.clone(), &versions, &slots, threads, &|_| {})?;
        let scored = scores(versions.len(), &games);
        let elos: Vec<f64> = candidates.iter().map(|&c| elo_of(scored[c].0, scored[c].1)).collect();
        let fitness: Vec<f64> = xs.iter().zip(&elos).map(|(x, &elo)| goal.fitness(elo, x, &home)).collect();
        let best = (0..xs.len()).min_by(|&a, &b| fitness[a].total_cmp(&fitness[b])).expect("a generation");
        let mut sorted = elos.clone();
        sorted.sort_by(f64::total_cmp);
        es.tell(&fitness);
        let moved = sf_engine::tuner::moved(es.mean(), &home);
        let line = format!(
            "{}\t{:.0}\t{:.4}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.1}\t{:.3}",
            g + 1,
            started.elapsed().as_secs_f64(),
            es.sigma(),
            es.condition(),
            elos[best],
            sorted[sorted.len() / 2],
            sorted[0],
            fitness[best],
            moved
        );
        eprintln!("{line}");
        tsv += &line;
        tsv.push('\n');
        std::fs::write(out.join(format!("{name}.tsv")), &tsv).map_err(|e| e.to_string())?;
        let mut note = format!("CA6 (#375): {subject:?}'s knobs tuned from {} against {}, ", start.name, field.name.trim_start_matches("field: "));
        match goal {
            Goal::Strongest => note += "as strong as it can be",
            Goal::Target { elo, pull } => {
                let _ = write!(note, "to {elo:+.0} Elo against the field, pull {pull}");
            }
        }
        let _ = write!(note, "; {} generations, {rounds} rounds, seed {seed}", g + 1);
        let mean = as_version(es.mean(), name.clone(), note);
        let json = serde_json::to_string_pretty(&mean).map_err(|e| e.to_string())? + "\n";
        std::fs::write(out.join(format!("{name}.json")), json).map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
