//! The combo searcher (CA2, `#371`): every combo route the frame data
//! allows for one fighter in one style, found in the real engine. What it
//! searches and records is in `sf_engine::combo_search`.
//!
//! `cargo run -p sf-host --release --example combo_search -- <out.json> <fighter> <style> [threads] [nodes]`
//!
//! A fighter is a tournament fighter or a bonus challenger, named without
//! spaces (`ryu`, `evilryu`, `bison`). A style is a revision, with a
//! loadout after a slash when it is not the first (`sf1plus`, `sf6`,
//! `sf3threes/art2`). `threads` (default 12) searches that many moments at
//! once; `nodes` (default 60) is how many states the search goes on from
//! after each press. The routes go to `<out.json>`; a readable report goes
//! to `<out>.txt` and is printed, with the run time and, for every
//! follow-up press, how often the engine ran it and how often it carried
//! the combo on. The labels use `tools/combo_search/human-model.json`.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use sf_engine::combo_search::{actions, search, Budget, HumanModel, Label, Subject, Tried};
use sf_engine::data_bank::DataBank;
use sf_engine::era::{listed_families, listed_revisions, loadouts, Loadout, Revision};
use sf_engine::roster::{RosterFighter, TournamentFighter};
use sf_host::log::Log;
use sf_video::romset::load_assets;

const ROMS: &str = "tools/reference/local/roms/sf";
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const MODEL: &str = "tools/combo_search/human-model.json";
const USAGE: &str = "combo_search <out.json> <fighter> <style> [threads] [nodes]";

fn plain(text: &str) -> String {
    text.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_lowercase()
}

fn fighter(name: &str) -> Result<RosterFighter, String> {
    RosterFighter::ALL
        .into_iter()
        .find(|f| {
            let debug = format!("{f:?}");
            let inner = debug.split_once('(').map_or(debug.as_str(), |(_, rest)| rest.trim_end_matches(')'));
            plain(inner) == plain(name)
        })
        .ok_or_else(|| format!("no fighter named {name}"))
}

fn style(text: &str) -> Result<(Revision, Loadout), String> {
    let (revision, wanted) = text.split_once('/').unwrap_or((text, ""));
    let ryu = TournamentFighter::Ryu;
    let revision = listed_families(ryu, true)
        .into_iter()
        .flat_map(|family| listed_revisions(ryu, family, true))
        .find(|r| plain(&format!("{r:?}")) == plain(revision))
        .ok_or_else(|| format!("no style {revision}"))?;
    let all = loadouts(revision);
    let loadout = if wanted.is_empty() { all.first().copied() } else { all.iter().copied().find(|l| plain(&format!("{l:?}")) == plain(wanted)) };
    Ok((revision, loadout.ok_or_else(|| format!("{revision:?} has no loadout {wanted}"))?))
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() < 3 {
        return Err(USAGE.into());
    }
    let out = PathBuf::from(&args[0]);
    let who = fighter(&args[1])?;
    let style = style(&args[2])?;
    let threads: usize = args.get(3).map_or(Ok(12), |t| t.parse().map_err(|_| USAGE.to_string()))?;
    let nodes: usize = args.get(4).map_or(Ok(60), |t| t.parse().map_err(|_| USAGE.to_string()))?;
    let model: HumanModel = serde_json::from_str(&std::fs::read_to_string(MODEL).map_err(|e| format!("{MODEL}: {e}"))?).map_err(|e| format!("{MODEL}: {e}"))?;

    let assets = load_assets(ROMS, MANIFEST).map_err(|e| e.to_string())?;
    let mut log = Log::create(&out.with_extension("log"));
    let art = sf_host::art::load_with_fallbacks(&assets, &[Path::new(ROMS)], &[Path::new("assets").to_path_buf()], &mut log)
        .ok_or("the art pack did not load")?;
    let data = Arc::new(DataBank::build_local(&assets.maincpu, &art.catalogues));
    let subject = Subject { program_rom: &assets.maincpu, data, fighter: who, style, defender: Subject::DEFENDER, plant: None };

    let started = Instant::now();
    let searched = search(&subject, &actions(), Budget { nodes, ..Budget::default() }, &model, threads);
    let seconds = started.elapsed().as_secs_f64();

    let mut report = Vec::new();
    report.push(format!("combo search: {who:?} in {:?}/{:?}, {nodes} nodes a press, {threads} threads: {seconds:.0} s", style.0, style.1));
    let (mut run_total, mut pruned_total) = (0u64, 0u64);
    let mut tried: std::collections::BTreeMap<String, Tried> = std::collections::BTreeMap::new();
    let mut all = Vec::new();
    for m in &searched {
        run_total += m.run;
        pruned_total += m.pruned;
        for (name, t) in &m.tried {
            let e = tried.entry(name.clone()).or_default();
            e.run += t.run;
            e.carried += t.carried;
        }
        report.push(String::new());
        match &m.skipped {
            Some(why) => report.push(format!("{}: not searched: {why}", m.moment.name())),
            None => report.push(format!("{}: {} routes ({} branches run, {} waits pruned by the frame data)", m.moment.name(), m.found.len(), m.run, m.pruned)),
        }
        for f in &m.found {
            let label = match &f.label {
                Label::HumanCapable => "human".to_owned(),
                Label::MachineOnly(why) => format!("MACHINE-ONLY: {}", why.join("; ")),
            };
            let moves: Vec<String> = f.moves().iter().map(|(m, s)| format!("{m:#04x}/{s}")).collect();
            report.push(format!(
                "  {:<44} {} hits {:>4} dmg carry {:>4}{}{} | moves {} | windows {} | {label}",
                f.name(),
                f.hits,
                f.damage,
                f.carry,
                if f.knockdown { " knockdown" } else { "" },
                if f.super_spent + f.drive_spent > 0 { " meter" } else { "" },
                moves.join(" "),
                f.steps.iter().skip(1).map(|s| s.window_frames().to_string()).collect::<Vec<_>>().join(","),
            ));
            all.push(f.clone());
        }
    }
    report.push(String::new());
    report.push(format!("{run_total} branches run in the engine, {pruned_total} waits pruned by the frame data"));
    report.push("follow-up presses: run / carried the combo on".into());
    for (name, t) in &tried {
        if t.run > 0 {
            report.push(format!("  {name:<12} {:>7} {:>7}", t.run, t.carried));
        }
    }
    let text = report.join("\n") + "\n";
    print!("{text}");
    std::fs::write(out.with_extension("txt"), &text).map_err(|e| e.to_string())?;
    std::fs::write(&out, serde_json::to_string_pretty(&all).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
