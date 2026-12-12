//! The generation ledger (spec #164, AP5): every PixelLab call, kept in a
//! committed file per fighter, `art/generations/<fighter>.json`. A call
//! records its move, references, prompt, canvas, seed and cost, and which
//! of its candidates became which pose, with the packed file's CRC-32 and
//! any touch-ups by hand. A retry keeps the earlier kept candidates in
//! the record, with a note on their fate. A pose made from another
//! fighter's kept one (Ken's from Ryu's) costs nothing and is recorded as
//! derived, with its source and touch-ups. An adapted pose (ADR-0029), taken
//! from a third-party sprite set used with permission, also costs nothing
//! and is recorded with its source frame and what was changed. A drawn pose
//! (ES12) is one of the fighter's own ROM poses with something drawn on it by
//! hand in his pens, such as Birdie's chain: it costs nothing and is recorded
//! with the ROM pose and what was drawn. The pixels stay in the art pack.
//!
//! Nano Banana 3 calls on OpenArt (BC9, 2026-12-11) are recorded the same
//! way with `"unit": "openart-credits"`: their cost is in OpenArt credits,
//! which the maintainer approves round by round, so they never count against
//! the PixelLab cap. Their references may be uploads (a design sheet, a
//! composite of ROM stances) named by what they show.
//!
//! The same model through the Antigravity CLI (`tools/nb3/agy_round.py`,
//! 2026-12-12) runs on the maintainer's Google AI Ultra allowance instead:
//! `"unit": "antigravity-images"`, its cost the images made. Its references
//! are local files, recorded as uploads named by the first 12 hex digits of
//! their SHA-256 and what they show. They count against neither the PixelLab
//! cap nor OpenArt's credits.
//!
//! The plan is 2,000 generations a month, resetting on the 27th. The
//! project first kept to 90% of each month's (design, the builder's call
//! 4); the maintainer lifted that to the whole allowance on 2026-11-07, so the
//! last bosses' sets fit before the reset.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;
use sf_video::art::Grid;

/// The plan's generations a month.
pub const ALLOWANCE: u32 = 2_000;
/// What the project may spend of it: all of it (the maintainer, 2026-11-07; 90%
/// before).
pub const CAP: u32 = ALLOWANCE;
/// The day of the month the allowance resets.
pub const RESET_DAY: u32 = 27;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ledger {
    pub fighter: String,
    pub calls: Vec<Call>,
    /// Poses made from kept ones, without a call.
    #[serde(default)]
    pub derived: Vec<Derived>,
    /// Adapted poses (ADR-0029): taken from a permitted third-party sprite
    /// set, without a call.
    #[serde(default)]
    pub adapted: Vec<Adapted>,
    /// Drawn poses: one of his ROM poses with something drawn on it by
    /// hand, without a call.
    #[serde(default)]
    pub drawn: Vec<Drawn>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Call {
    /// When it was made, UTC (`2026-11-03T00:33:30Z`).
    pub at: String,
    /// The move it was for.
    #[serde(rename = "move")]
    pub move_: String,
    pub tool: String,
    pub job: String,
    /// What it cost, in `unit`.
    pub cost: u32,
    /// PixelLab generations (the default) or OpenArt credits.
    #[serde(default)]
    pub unit: Unit,
    pub canvas: [u32; 2],
    pub seed: u32,
    /// The colours it was held to.
    pub palette: Vec<String>,
    pub references: Vec<Reference>,
    pub prompt: String,
    /// Candidates it returned.
    pub candidates: u32,
    /// Candidates that became poses.
    #[serde(default)]
    pub kept: Vec<Kept>,
    #[serde(default)]
    pub note: String,
}

/// What a call's cost is counted in.
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Unit {
    /// PixelLab generations, held to the monthly cap.
    #[default]
    Generations,
    /// OpenArt credits, approved per round and outside the cap.
    OpenartCredits,
    /// Images made through the Antigravity CLI on the Ultra allowance,
    /// outside the cap and costing no credits.
    AntigravityImages,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    /// One of the fighter's (or a guide fighter's) ROM poses.
    #[serde(default)]
    pub rom: Option<Grid>,
    #[serde(default)]
    pub fighter: Option<String>,
    /// Or an earlier candidate, `<job>#<index>`.
    #[serde(default)]
    pub candidate: Option<String>,
    /// Or an uploaded picture (OpenArt calls), named by its upload id and
    /// what it shows.
    #[serde(default)]
    pub upload: Option<String>,
    pub usage: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Kept {
    /// Its index among the call's candidates, from 0.
    pub candidate: u32,
    pub pose: String,
    /// The packed file's CRC-32, which the recipe names.
    pub crc32: String,
    /// What was touched up by hand before packing.
    #[serde(default)]
    pub touch_ups: Vec<String>,
    /// What became of it, when a retry replaced it.
    #[serde(default)]
    pub note: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Derived {
    pub pose: String,
    /// The packed file's CRC-32, which the recipe names.
    pub crc32: String,
    /// The kept pose it was made from.
    pub from: KeptPose,
    pub touch_ups: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// A drawn pose: one of the fighter's ROM poses, on its whole grid, with
/// something drawn on it by hand in his own pens.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Drawn {
    pub pose: String,
    /// The packed file's CRC-32, which the recipe names.
    pub crc32: String,
    /// The ROM pose it was drawn on.
    pub rom: Grid,
    /// What was drawn, and where.
    pub touch_ups: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// An adapted pose: a frame of a permitted third-party sprite set mapped to
/// the fighter's pens (ADR-0029).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adapted {
    pub pose: String,
    /// The packed file's CRC-32, which the recipe names.
    pub crc32: String,
    /// The frame it was taken from.
    pub from: AdaptedFrame,
    /// What was changed: the colour mapping and any hand edits.
    pub touch_ups: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// A frame in a third-party sprite set, as its own files name it.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdaptedFrame {
    /// The set and its author (`Falchion22's MUGEN Street Fighter`).
    pub set: String,
    /// The file within it (`A-Mike/sff.sff`).
    pub file: String,
    pub group: u32,
    pub image: u32,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptPose {
    pub fighter: String,
    pub pose: String,
    pub crc32: String,
}

impl Ledger {
    pub fn load(path: &Path) -> Result<Ledger, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Generations spent on each move.
    pub fn by_move(&self) -> BTreeMap<String, u32> {
        let mut out = BTreeMap::new();
        for c in self.calls.iter().filter(|c| c.unit == Unit::Generations) {
            *out.entry(c.move_.clone()).or_default() += c.cost;
        }
        out
    }
}

/// The month of the plan a call falls in, named by the day it began
/// (`2026-10-27`).
pub fn cycle(at: &str) -> Result<String, String> {
    let bad = || format!("{at}: not a UTC time like 2026-11-03T00:33:30Z");
    let num = |r: std::ops::Range<usize>| at.get(r).and_then(|s| s.parse::<u32>().ok()).ok_or_else(bad);
    let (mut year, mut month, day) = (num(0..4)?, num(5..7)?, num(8..10)?);
    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return Err(bad());
    }
    if day < RESET_DAY {
        if month == 1 {
            year -= 1;
            month = 12;
        } else {
            month -= 1;
        }
    }
    Ok(format!("{year:04}-{month:02}-{RESET_DAY}"))
}

/// OpenArt credits spent on each move.
pub fn credits_by_move(l: &Ledger) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    for c in l.calls.iter().filter(|c| c.unit == Unit::OpenartCredits) {
        *out.entry(c.move_.clone()).or_default() += c.cost;
    }
    out
}

/// Antigravity images made for each move.
pub fn antigravity_by_move(l: &Ledger) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    for c in l.calls.iter().filter(|c| c.unit == Unit::AntigravityImages) {
        *out.entry(c.move_.clone()).or_default() += c.cost;
    }
    out
}

/// Generations spent in each month of the plan, over every ledger. OpenArt
/// calls are not counted: they are outside the PixelLab plan.
pub fn by_cycle(ledgers: &[Ledger]) -> Result<BTreeMap<String, u32>, String> {
    let mut out = BTreeMap::new();
    for c in ledgers.iter().flat_map(|l| &l.calls).filter(|c| c.unit == Unit::Generations) {
        *out.entry(cycle(&c.at)?).or_default() += c.cost;
    }
    Ok(out)
}

/// Whether a call in `ledgers` kept `fighter`'s `pose` as the file `crc32`.
pub fn kept(ledgers: &[Ledger], fighter: &str, pose: &str, crc32: &str) -> bool {
    ledgers
        .iter()
        .filter(|l| l.fighter == fighter)
        .flat_map(|l| &l.calls)
        .flat_map(|c| &c.kept)
        .any(|k| k.pose == pose && k.crc32 == crc32)
}

/// Whether `fighter`'s `pose` as the file `crc32` is recorded at all: kept
/// by a call, derived from a kept pose, adapted, or drawn.
pub fn recorded(ledgers: &[Ledger], fighter: &str, pose: &str, crc32: &str) -> bool {
    let mine = || ledgers.iter().filter(|l| l.fighter == fighter);
    kept(ledgers, fighter, pose, crc32)
        || mine().flat_map(|l| &l.derived).any(|d| d.pose == pose && d.crc32 == crc32)
        || mine().flat_map(|l| &l.adapted).any(|a| a.pose == pose && a.crc32 == crc32)
        || mine().flat_map(|l| &l.drawn).any(|d| d.pose == pose && d.crc32 == crc32)
}

/// Every call is fully recorded, every derived pose comes from a kept one,
/// every adapted pose names its source frame and what was changed, every
/// drawn pose says what was drawn, and no month passes the cap.
pub fn check(ledgers: &[Ledger]) -> Result<(), String> {
    for l in ledgers {
        for c in &l.calls {
            let at = format!("{} {} ({})", l.fighter, c.move_, c.job);
            if c.cost == 0 || c.prompt.is_empty() || c.palette.is_empty() || c.references.is_empty() {
                return Err(format!("{at}: its cost, prompt, palette and references must all be recorded"));
            }
            let kinds = |r: &Reference| r.rom.is_some() as u8 + r.candidate.is_some() as u8 + r.upload.is_some() as u8;
            if let Some(r) = c.references.iter().find(|r| kinds(r) != 1) {
                return Err(format!("{at}: a reference ({}) must be a ROM pose or a candidate, or name an upload", r.usage));
            }
            if c.unit == Unit::Generations && c.references.iter().any(|r| r.upload.is_some()) {
                return Err(format!("{at}: only OpenArt and Antigravity calls name uploads; a PixelLab call's references are ROM poses or candidates"));
            }
            if let Some(k) = c.kept.iter().find(|k| k.candidate >= c.candidates) {
                return Err(format!("{at}: candidate {} kept, but it returned {}", k.candidate, c.candidates));
            }
        }
        for d in &l.derived {
            let s = &d.from;
            if !kept(ledgers, &s.fighter, &s.pose, &s.crc32) {
                return Err(format!("{} {}: made from {} {} {}, which no call kept", l.fighter, d.pose, s.fighter, s.pose, s.crc32));
            }
            if d.touch_ups.is_empty() {
                return Err(format!("{} {}: what was changed from {} {} must be recorded", l.fighter, d.pose, s.fighter, s.pose));
            }
        }
        for a in &l.adapted {
            if a.from.set.is_empty() || a.from.file.is_empty() {
                return Err(format!("{} {}: the set and file it was adapted from must be recorded", l.fighter, a.pose));
            }
            if a.touch_ups.is_empty() {
                return Err(format!("{} {}: what was changed from {} must be recorded", l.fighter, a.pose, a.from.file));
            }
        }
        for d in &l.drawn {
            if d.touch_ups.is_empty() {
                return Err(format!("{} {}: what was drawn on his ROM pose {:#06x} must be recorded", l.fighter, d.pose, d.rom.code));
            }
        }
    }
    for (month, spent) in by_cycle(ledgers)? {
        if spent > CAP {
            return Err(format!("the month from {month} spent {spent} generations, past the cap of {CAP}"));
        }
    }
    Ok(())
}
