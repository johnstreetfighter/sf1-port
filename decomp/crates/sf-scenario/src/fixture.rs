//! Reading recorded checkpoints: the dumps, frame records and DIP switches
//! of a reference capture, and fight machines started from them.

use std::path::Path;

use sf_engine::fight::{CheckpointDumps, FightMachine};

/// The sound-latch byte (a write-only register, not in work RAM) at the end
/// of `frame`, from a reference capture's per-frame record (frames.tsv);
/// None if the capture lacks that row.
pub fn fixture_latch(capture_dir: &Path, frame: u32) -> Option<u8> {
    let text = std::fs::read_to_string(capture_dir.join("frames.tsv")).ok()?;
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next()?.split('\t').collect();
    let col = header.iter().position(|h| *h == "latch")?;
    lines.find_map(|line| {
        let cells: Vec<&str> = line.split('\t').collect();
        (cells.first()?.parse::<u32>().ok()? == frame)
            .then(|| u8::from_str_radix(cells.get(col)?, 16).ok())?
    })
}

/// The DIP switch readback `(dsw1, dsw2)` recorded in a reference capture's
/// `meta.tsv`, falling back to `(0xdfff, 0xffff)` if absent.
pub fn fixture_dsw(capture_dir: &Path) -> (u16, u16) {
    let idle = sf_engine::tasks::Io::idle();
    let Ok(text) = std::fs::read_to_string(capture_dir.join("meta.tsv")) else {
        return (idle.dsw1, idle.dsw2);
    };
    let get = |key: &str| -> Option<u16> {
        let val = text.lines().find_map(|l| {
            l.split_once('\t')
                .filter(|(k, _)| *k == key)
                .map(|(_, v)| v.trim())
        })?;
        u16::from_str_radix(val, 16).ok()
    };
    (
        get("dsw1").unwrap_or(idle.dsw1),
        get("dsw2").unwrap_or(idle.dsw2),
    )
}

/// The dumps of the fight-loop checkpoint at `frame` in a reference
/// capture, with the sound latch from its frame record and its DIP switches.
pub fn checkpoint_dumps(capture_dir: &Path, frame: u32) -> Result<CheckpointDumps, String> {
    let read = |suffix: &str| {
        let path = capture_dir.join(format!("ram_{frame:06}_{suffix}.bin"));
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    Ok(CheckpointDumps {
        frame,
        videoram: read("video")?,
        paletteram: read("palette")?,
        work: read("work")?,
        latch: fixture_latch(capture_dir, frame).ok_or("frames.tsv lacks the fixture frame")?,
        dsw: fixture_dsw(capture_dir),
    })
}

/// Fight machines started from a reference capture's checkpoint.
pub trait FightFixture: Sized {
    /// The checkpoint-2389 dumps of a reference capture of sf-cpu-01.
    fn from_checkpoint_2389(capture_dir: &Path, program_rom: Vec<u8>) -> Result<Self, String>;
    /// Any captured fight-loop checkpoint, in versus or a one-player mode.
    fn from_fight_checkpoint(capture_dir: &Path, frame: u32, program_rom: Vec<u8>) -> Result<Self, String>;
    /// The original checkpoint-2450 versus fixture.
    fn from_checkpoint_2450_with_program(capture_dir: &Path, program_rom: Vec<u8>) -> Result<Self, String>;
}

impl FightFixture for FightMachine {
    fn from_checkpoint_2389(capture_dir: &Path, program_rom: Vec<u8>) -> Result<Self, String> {
        Self::from_fight_checkpoint(capture_dir, 2389, program_rom)
    }
    fn from_fight_checkpoint(capture_dir: &Path, frame: u32, program_rom: Vec<u8>) -> Result<Self, String> {
        FightMachine::from_checkpoint(checkpoint_dumps(capture_dir, frame)?, program_rom)
    }
    fn from_checkpoint_2450_with_program(capture_dir: &Path, program_rom: Vec<u8>) -> Result<Self, String> {
        Self::from_fight_checkpoint(capture_dir, 2450, program_rom)
    }
}
