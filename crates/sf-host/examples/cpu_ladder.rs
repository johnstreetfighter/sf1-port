//! The rating ladder (CA1, `#370`): Fair CPU versions play the standard
//! pairing set against each other headless and are rated. What the
//! versions, the pairing set and the ratings are is in `sf_engine::ladder`;
//! how to add a version is in `tools/ladder/README.md`.
//!
//! `cargo run -p sf-host --release --example cpu_ladder -- <out.txt> <rounds> <seed> <threads> [--compare <candidate> <current>] [--subject <fighter> --field <version>] <version.json or folder>...`
//!
//! Every version named (a folder gives each `.json` file in it, in name
//! order) plays every other `<rounds>` times over the standard pairing set:
//! 264 matches a pair a round. The same seed gives the same report. The
//! report gives each version's rating (the first version at 0) with its
//! standard error, the score of each against each, and for `--compare`
//! whether the candidate is stronger than the current version (its rating
//! difference's one-sided 95% lower bound is above 0). It is written to
//! `<out.txt>` and printed; every match's result goes to a `.tsv` beside it,
//! and the art pack's loading notes to a `.log`.
//!
//! With `--subject` (CA6, `#375`), the `--field` version is rated 0 and
//! each other version plays only that fighter against the field playing
//! the other 11, both ways round: 22 matches a version a round. This rates
//! one fighter's tuning ([`sf_engine::ladder::subject_schedule`]).

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

use sf_engine::data_bank::DataBank;
use sf_engine::ladder::{check, play, rate, schedule, standard_pairings, subject_schedule, verdict, Version};
use sf_engine::roster::TournamentFighter;
use sf_host::log::Log;
use sf_video::romset::load_assets;

const ROMS: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const USAGE: &str = "cpu_ladder <out.txt> <rounds> <seed> <threads> [--compare <candidate> <current>] [--subject <fighter> --field <version>] <version.json or folder>...";

fn number<T: std::str::FromStr>(text: Option<&String>, what: &str) -> Result<T, String> {
    let text = text.ok_or_else(|| format!("missing {what}\n{USAGE}"))?;
    text.parse().map_err(|_| format!("{what} {text:?} is not a number\n{USAGE}"))
}

fn load(path: &Path, into: &mut Vec<Version>) -> Result<(), String> {
    if path.is_dir() {
        let mut files: Vec<PathBuf> = std::fs::read_dir(path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "json"))
            .collect();
        files.sort();
        return files.iter().try_for_each(|f| load(f, into));
    }
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let version: Version = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    version.numbers()?;
    into.push(version);
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().ok_or(USAGE)?);
    let rounds: u32 = number(args.get(1), "rounds")?;
    let seed: u64 = number(args.get(2), "seed")?;
    let threads: usize = number(args.get(3), "threads")?;
    let mut compare = None;
    let (mut subject, mut field) = (None, None);
    let mut versions = Vec::new();
    let mut rest = args.iter().skip(4);
    while let Some(arg) = rest.next() {
        if arg == "--compare" {
            let (Some(c), Some(d)) = (rest.next(), rest.next()) else { return Err(USAGE.into()) };
            compare = Some((c.clone(), d.clone()));
        } else if arg == "--subject" {
            let name = rest.next().ok_or(USAGE)?;
            subject = Some(
                *TournamentFighter::ALL
                    .iter()
                    .find(|f| format!("{f:?}").eq_ignore_ascii_case(name))
                    .ok_or_else(|| format!("no tournament fighter named {name}"))?,
            );
        } else if arg == "--field" {
            field = Some(rest.next().ok_or(USAGE)?.clone());
        } else {
            load(Path::new(arg), &mut versions)?;
        }
    }
    if versions.len() < 2 {
        return Err(format!("a ladder needs two versions or more\n{USAGE}"));
    }
    // With a subject, the field is rated 0 and every other version plays
    // the subject against it.
    match (subject, &field) {
        (Some(_), Some(name)) => {
            let at = versions.iter().position(|v| &v.name == name).ok_or_else(|| format!("--field: no version named {name}"))?;
            let f = versions.remove(at);
            versions.insert(0, f);
        }
        (None, None) => {}
        _ => return Err(format!("--subject and --field go together\n{USAGE}")),
    }
    check(&versions)?;
    let index = |name: &str| versions.iter().position(|v| v.name == name).ok_or_else(|| format!("--compare: no version named {name}"));
    let compare = compare.map(|(c, d)| Ok::<_, String>((index(&c)?, index(&d)?))).transpose()?;

    let assets = load_assets(ROMS, MANIFEST).map_err(|e| e.to_string())?;
    let mut log = Log::create(&out.with_extension("log"));
    let art = sf_host::art::load_with_fallbacks(&assets, &[Path::new(ROMS)], &[Path::new("assets").to_path_buf()], &mut log);
    let Some(art) = art else { return Err("the art pack did not load, and the standard pairing set needs every fighter".into()) };
    let data = Arc::new(DataBank::build(&assets.maincpu, &art.catalogues));

    let pairings = standard_pairings();
    let slots = match subject {
        Some(s) => {
            let opponents: Vec<TournamentFighter> = TournamentFighter::ALL.iter().copied().filter(|&f| f != s).collect();
            subject_schedule(s, &opponents, &(1..versions.len()).collect::<Vec<_>>(), 0, rounds, seed)
        }
        None => schedule(versions.len(), &pairings, rounds, seed),
    };
    eprintln!("{} versions, {} rounds, {} matches on {threads} threads", versions.len(), rounds, slots.len());
    let started = Instant::now();
    let ended = AtomicUsize::new(0);
    let total = slots.len();
    let games = play(&assets.maincpu, data, &versions, &slots, threads, &|_| {
        let n = ended.fetch_add(1, Ordering::Relaxed) + 1;
        if n % 500 == 0 || n == total {
            eprintln!("{n}/{total} matches, {:.0} s", started.elapsed().as_secs_f64());
        }
    })?;
    let seconds = started.elapsed().as_secs_f64();

    let mut tsv = String::from("match\tp1 version\tp2 version\tp1\tp2\tseed\tp1 score\n");
    for (i, (slot, game)) in slots.iter().zip(&games).enumerate() {
        let [a, b] = slot.versions;
        let [f, g] = slot.fighters;
        tsv += &format!("{i}\t{}\t{}\t{f:?}\t{g:?}\t{}\t{}\n", versions[a].name, versions[b].name, slot.seed, game.score);
    }
    std::fs::write(out.with_extension("tsv"), tsv).map_err(|e| e.to_string())?;

    let ratings = rate(versions.len(), &games);
    let mut report = Vec::new();
    report.push(match subject {
        Some(s) => format!(
            "CPU ladder: {} versions, each playing {s:?} against the field ({}) playing the other 11, SF1+, both ways round, {rounds} rounds, seed {seed}",
            versions.len() - 1,
            versions[0].name
        ),
        None => format!("CPU ladder: {} versions, standard pairing set (SF1+, {} pairings, both ways round), {rounds} rounds, seed {seed}", versions.len(), pairings.len()),
    });
    report.push(format!("{} matches in {seconds:.0} s on {threads} threads; {} not won by either side (counted as draws)", games.len(), games.iter().filter(|g| g.score == 0.5).count()));
    report.push(String::new());
    report.push(format!("{:<24} {:>8} {:>7} {:>7} {:>7}  note", "version", "rating", "±se", "played", "score"));
    let mut order: Vec<usize> = (0..versions.len()).collect();
    order.sort_by(|&a, &b| ratings.elo[b].total_cmp(&ratings.elo[a]));
    for &v in &order {
        report.push(format!(
            "{:<24} {:>8.1} {:>7.1} {:>7} {:>6.1}%  {}",
            versions[v].name,
            ratings.elo[v],
            ratings.se(v),
            ratings.played[v],
            100.0 * ratings.score[v] / f64::from(ratings.played[v].max(1)),
            versions[v].note
        ));
    }
    report.push(String::new());
    report.push("score of the row's version against the column's:".into());
    report.push(format!("{:<24} {}", "", order.iter().map(|&v| format!("{:>10.10}", versions[v].name)).collect::<Vec<_>>().join(" ")));
    for &a in &order {
        let cells: Vec<String> = order
            .iter()
            .map(|&b| {
                let (mut won, mut met) = (0.0, 0u32);
                for g in &games {
                    if g.versions == [a, b] {
                        (won, met) = (won + g.score, met + 1);
                    } else if g.versions == [b, a] {
                        (won, met) = (won + 1.0 - g.score, met + 1);
                    }
                }
                if met == 0 { format!("{:>10}", "-") } else { format!("{:>9.1}%", 100.0 * won / f64::from(met)) }
            })
            .collect();
        report.push(format!("{:<24} {}", versions[a].name, cells.join(" ")));
    }
    if let Some((c, d)) = compare {
        let v = verdict(&ratings, c, d);
        report.push(String::new());
        report.push(format!(
            "{} against {}: {:+.1} ± {:.1}; one-sided 95% lower bound {:+.1}: {}",
            versions[c].name,
            versions[d].name,
            v.difference,
            v.se,
            v.lower,
            if v.stronger { "STRONGER" } else { "not shown stronger" }
        ));
    }
    let text = report.join("\n") + "\n";
    print!("{text}");
    let mut file = std::fs::File::create(&out).map_err(|e| format!("{}: {e}", out.display()))?;
    file.write_all(text.as_bytes()).map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
