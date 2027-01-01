//! Data against data (ADR-0046): a fighter as the lifted engine has him,
//! checked against the translation's export of him as built (DF8,
//! `docs/reference/fighter-export/`), in one of the export's styles.
//!
//! [`check`] compares two things. One is his moves' frames along each
//! stream's primary path, as the export's table walk read them: their boxes,
//! their ticks and how the path ends. The other is his moves as played,
//! game frame by game frame, read through the read model, where the export
//! played them. Each difference is named by fighter, style, move, frame and
//! field, never by address. A difference is either fixed, or written in the
//! list of intended differences (`intended-differences.json` beside the
//! export) with its reason. The check fails on any that is not on the list,
//! and on any listed one it does not find.

mod difference;
mod export;
mod intended;
pub mod played;
pub mod side_by_side;
mod table;

pub use difference::{Difference, Field};
pub use export::Export;
pub use intended::{Entry, Intended};

use lifted_engine::fighter_data::{Book, FighterData, Poses, ThrowMoves, TournamentFighter};
use std::path::PathBuf;

/// The export's 1987 style, by its name.
pub const STYLE: &str = "Arcade1987 / Standard";

/// The export's SF1+ style, by its name.
pub const SF1PLUS: &str = "Sf1Plus / Standard";

/// The shipped host's ROM set, from the repository's root.
const ROMS: &str = "tools/reference/local/roms/sf";
/// What the ROM set is made of, and the art pack.
const MANIFEST: &str = "tools/reference/rom-manifest.json";
const PACK: &str = "assets/sf1-port-art";

/// The repository's root.
pub(crate) fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The program ROM of the set the shipped host loads, loaded and checked as
/// it loads it, if this machine has the set.
pub fn rom() -> Option<Vec<u8>> {
    let path = root().join(ROMS);
    if !path.is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    let (game, _) = sf_host::lifted::load(&path, lifted_engine::config::MatchConfig::faithful()).expect("the local ROM set loads");
    Some(game.assets().maincpu.clone())
}

/// The poses the shipped host's art gives `fighter` (his recipe's name),
/// as the lifted engine takes them (ADR-0050), if this machine has the ROM
/// set the art is built from.
pub fn poses(fighter: &str) -> Option<Poses> {
    let art = art()?;
    Some(sf_host::lifted::poses(&art, named(fighter)).unwrap_or_else(|why| panic!("{why}")))
}

/// The moves of `fighter`'s throw (his recipe's name), as the shipped
/// host's art gives them to the lifted engine (ADR-0059), if this machine
/// has the ROM set the art is built from.
pub fn throw_moves(fighter: &str) -> Option<ThrowMoves> {
    let art = art()?;
    Some(sf_host::lifted::throw_moves(&art, named(fighter)).unwrap_or_else(|why| panic!("{why}")))
}

/// The shipped host's art, if this machine has the ROM set it is built
/// from.
pub fn art() -> Option<sf_video::art::Art> {
    let roms = root().join(ROMS);
    if !roms.is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    let assets = sf_video::romset::load_assets(&roms, &root().join(MANIFEST)).expect("the local ROM set loads");
    let pack = sf_video::art_pack::ArtPack::open(&root().join(PACK)).expect("the art pack opens");
    let sources = sf_video::art::ArtSources { recipes: &sf_host::art::RECIPES, reviews: Some(&sf_host::art::REVIEWS), pack: Ok(&pack) };
    Some(sf_video::art::load_art_from(&assets, &sources).expect("the art loads"))
}

/// One of the twelve, by his recipe's name.
fn named(fighter: &str) -> TournamentFighter {
    TournamentFighter::ALL
        .into_iter()
        .find(|f| format!("{f:?}").to_lowercase() == fighter)
        .unwrap_or_else(|| panic!("{fighter} is one of the twelve"))
}

/// The ROM set's regions as the old engine takes them, if this machine has
/// the set.
pub fn assets() -> Option<sf_video::romset::Assets> {
    let roms = root().join(ROMS);
    if !roms.is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(sf_video::romset::load_assets(&roms, root().join(MANIFEST)).expect("the local ROM set loads"))
}

/// The twelve as the lifted engine loads them from that ROM.
pub fn book() -> Option<Book> {
    rom().map(|rom| Book::from_rom(&rom))
}

/// The translation's fighter of the same name as `fighter`.
pub fn translation_fighter(fighter: TournamentFighter) -> sf_engine::roster::TournamentFighter {
    sf_engine::roster::TournamentFighter::ALL
        .into_iter()
        .find(|old| format!("{old:?}") == format!("{fighter:?}"))
        .expect("the same twelve")
}

/// `rom` with `fighter`'s slot written in as the translation's `bank`
/// built it, for the lifted engine's loader to read, and where the slot's
/// table is.
pub fn translation_slot(rom: &[u8], bank: &sf_engine::data_bank::DataBank, fighter: TournamentFighter) -> (Vec<u8>, u32) {
    use sf_engine::data_bank::{table_address, FIGHTER_SPAN};
    let slot = table_address(translation_fighter(fighter));
    let mut image = rom.to_vec();
    image.resize((slot + FIGHTER_SPAN) as usize, 0xff);
    for at in slot..slot + FIGHTER_SPAN {
        image[at as usize] = bank.rb(at);
    }
    (image, slot)
}

/// `fighter`'s poses and throw moves, as `art` gives the host them.
pub fn drawing(art: &sf_video::art::Art, fighter: TournamentFighter) -> (Poses, ThrowMoves) {
    let poses = sf_host::lifted::poses(art, fighter).unwrap_or_else(|why| panic!("{why}"));
    (poses, sf_host::lifted::throw_moves(art, fighter).unwrap_or_else(|why| panic!("{why}")))
}

/// A difference found, and the reason of the intended one that covers it,
/// if one does.
#[derive(Debug)]
pub struct Found {
    pub difference: Difference,
    pub reason: Option<String>,
}

/// What a check compared, and what it found.
#[derive(Debug, Default)]
pub struct Report {
    /// The moves whose frames it compared along their paths.
    pub table: usize,
    /// The moves it played and compared, if it played any.
    pub played: usize,
    /// Every difference.
    pub found: Vec<Found>,
    /// The listed differences it did not find.
    pub unmet: Vec<String>,
}

impl Report {
    /// The differences no intended one covers.
    pub fn unlisted(&self) -> Vec<&Difference> {
        self.found.iter().filter(|f| f.reason.is_none()).map(|f| &f.difference).collect()
    }

    /// Why the check fails, if it does: the first difference no intended
    /// one covers, a listed one not found, or nothing compared.
    pub fn failure(&self) -> Option<String> {
        if self.table == 0 {
            return Some("no move of the export's table was compared".into());
        }
        self.unlisted().first().map(|d| d.to_string()).or_else(|| self.unmet.first().cloned())
    }
}

/// Check `data`, the lifted engine's `fighter`, against the export's
/// `style` of him (by its name, as [`STYLE`]): his frames along each move's
/// path, and, where `played` gives his moves as the lifted engine played
/// them, those.
pub fn check(fighter: TournamentFighter, style: &str, data: &FighterData, played: Option<&[played::Compared]>) -> Report {
    let export = Export::of(fighter);
    let intended = Intended::load();
    let (table, mut all) = table::compare(fighter, style, data, &export);
    let mut compared = Field::TABLE.to_vec();
    let mut report = Report { table, ..Report::default() };
    if let Some(played) = played {
        report.played = played.len();
        all.extend(played.iter().flat_map(|p| p.differences.iter().cloned()));
        compared.extend(Field::PLAYED);
    }
    report.unmet = intended.unmet(fighter, style, &compared, &all);
    report.found = all
        .into_iter()
        .map(|difference| {
            let reason = intended.covering(&difference).map(str::to_owned);
            Found { difference, reason }
        })
        .collect();
    report
}
