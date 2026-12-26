//! The fighter export (DF8, #450; spec #442): each of the twelve fighters
//! as the translation builds him, in every era style he has, from the
//! tables walked as data and from the game run, compared
//! (`sf_engine::fighter_export`). The committed files are in
//! `docs/reference/fighter-export/`; `README.md` there says how to read
//! them and what they cannot show.
//!
//! - `UPDATE_FIGHTER_EXPORT=1` writes the files afresh; without it the test
//!   fails when one no longer matches what the translation builds.
//! - It lives here, not in sf-engine, because the export is made from the
//!   data bank the shipped game builds: from the ROM and the art pack, with
//!   the recipes and reviews the game embeds ([`sf_host::art`]).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use sf_engine::data_bank::DataBank;
use sf_engine::era::{Loadout, Revision};
use sf_engine::fighter_export::{
    export_fighter, export_style, program_image, styles, to_json, FighterExport,
};
use sf_engine::roster::TournamentFighter;
use sf_video::art::{load_art_from, ArtSources};
use sf_video::art_pack::ArtPack;
use sf_video::romset::{load_assets, Assets};

const ROMS: &str = "../../tools/reference/local/roms/sf";
const PACK: &str = "../../assets/sf1-port-art";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";
const OUT: &str = "../../docs/reference/fighter-export";

/// The ROM set and the shared data bank the game builds from it, or why not.
fn game_data() -> Option<(Assets, Arc<DataBank>)> {
    if !Path::new(ROMS).is_dir() || !Path::new(PACK).is_dir() {
        eprintln!("skipping: local ROM set or art pack not present");
        return None;
    }
    let assets = load_assets(ROMS, MANIFEST).expect("the ROM set loads");
    let pack = ArtPack::open(Path::new(PACK)).expect("the art pack opens");
    let art = load_art_from(
        &assets,
        &ArtSources {
            recipes: &sf_host::art::RECIPES,
            reviews: Some(&sf_host::art::REVIEWS),
            pack: Ok(&pack),
        },
    )
    .expect("the art builds");
    let bank = Arc::new(DataBank::build(&assets.maincpu, &art.catalogues));
    Some((assets, bank))
}

/// The file a fighter's export is in: `docs/reference/fighter-export/ryu.json`.
fn file_for(fighter: TournamentFighter) -> PathBuf {
    Path::new(OUT).join(format!("{}.json", fighter.name().to_lowercase()))
}

/// Threads for the export: half the machine, at most four, so the test
/// shares the machine with the rest of the suite.
fn threads() -> usize {
    std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4))
}

/// No bank, ROM, routine or tile address: no hex written as the code
/// writes it (`0x`, `$`), no field named for an address, and no number as
/// large as an address in the program's space (every value the export
/// holds, a box, a tick count, damage or a slot, is far smaller).
fn assert_no_addresses(fighter: &str, json: &str) {
    assert!(
        !json.to_lowercase().contains("0x"),
        "{fighter}: the export holds 0x hex"
    );
    assert!(!json.contains('$'), "{fighter}: the export holds $ hex");
    fn walk(fighter: &str, at: &str, value: &serde_json::Value) {
        match value {
            serde_json::Value::Number(n) => {
                let big = n.as_i64().is_none_or(|n| n.unsigned_abs() >= 0x1_0000);
                assert!(!big, "{fighter}: {at} holds {n}, as large as an address");
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| walk(fighter, at, v)),
            serde_json::Value::Object(map) => {
                for (key, v) in map {
                    let k = key.to_lowercase();
                    for word in ["addr", "header", "stream", "routine", "pointer", "offset"] {
                        assert!(!k.contains(word), "{fighter}: a field is named {key}");
                    }
                    walk(fighter, key, v);
                }
            }
            _ => {}
        }
    }
    walk(
        fighter,
        "the file",
        &serde_json::from_str(json).expect("the export is JSON"),
    );
}

fn assert_covers(fighter: TournamentFighter, export: &FighterExport) {
    let want = styles(fighter);
    assert_eq!(
        export.styles.len(),
        want.len(),
        "{}: every style he has is exported",
        fighter.name()
    );
    for style in &export.styles {
        assert!(
            style.notes.is_empty(),
            "{} in {}: {:?}",
            fighter.name(),
            style.style,
            style.notes
        );
        assert!(
            style.played.len() >= 20,
            "{} in {}: only {} moves played",
            fighter.name(),
            style.style,
            style.played.len()
        );
        assert!(
            !style.table.is_empty(),
            "{} in {}: no table walked",
            fighter.name(),
            style.style
        );
        for mv in &style.played {
            assert!(
                !mv.name.is_empty() && !mv.frames.is_empty(),
                "{} in {}: {mv:?}",
                fighter.name(),
                style.style
            );
        }
    }
}

#[test]
fn every_fighter_exports_as_the_committed_files_hold_him() {
    let Some((assets, bank)) = game_data() else {
        return;
    };
    let update = std::env::var("UPDATE_FIGHTER_EXPORT").is_ok_and(|v| v == "1");
    assert_eq!(
        TournamentFighter::ALL.len(),
        12,
        "the twelve tournament fighters"
    );
    let mut stale = Vec::new();
    for fighter in TournamentFighter::ALL {
        let export = export_fighter(&assets.maincpu, bank.clone(), fighter, threads());
        assert_covers(fighter, &export);
        let json = to_json(&export);
        assert_no_addresses(fighter.name(), &json);
        let path = file_for(fighter);
        if update {
            std::fs::create_dir_all(OUT).expect("the export folder");
            std::fs::write(&path, &json).expect("the export file is written");
        } else if std::fs::read_to_string(&path).ok().map(|text| text.replace("\r\n", "\n")).as_deref() != Some(json.as_str()) {
            stale.push(path.display().to_string());
        }
    }
    assert!(stale.is_empty(), "the fighter export no longer matches {stale:?}: read the change, then rerun with UPDATE_FIGHTER_EXPORT=1");
}

/// The export is the same on two runs: one style each of a fighter on his
/// ROM table and one on a bank table, exported twice from fresh machines.
#[test]
fn the_export_is_the_same_on_two_runs() {
    let Some((assets, bank)) = game_data() else {
        return;
    };
    let program = program_image(&assets.maincpu, &bank);
    for (fighter, style) in [
        (TournamentFighter::Ryu, (Revision::St, Loadout::Standard)),
        (
            TournamentFighter::Birdie,
            styles(TournamentFighter::Birdie)[0],
        ),
    ] {
        let run = || {
            let (rom, program, bank) = (assets.maincpu.clone(), program.clone(), bank.clone());
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn(move || export_style(&rom, &program, bank, fighter, style))
                .expect("an export thread starts")
                .join()
                .expect("the export runs")
        };
        let (first, second) = (run(), run());
        assert!(!first.played.is_empty(), "{} played", fighter.name());
        assert_eq!(
            first,
            second,
            "{} in {:?}: two runs agree",
            fighter.name(),
            style
        );
    }
}
