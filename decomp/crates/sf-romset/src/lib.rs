//! The player's ROM set: checked against the reference version and
//! assembled into the regions the game reads.
//!
//! Adapted from sf1-port's `sf-video` romset module and `sf-host` ROM loader
//! (see docs/provenance.md). The manifest (`tools/reference/rom-manifest.json`)
//! mirrors ROM_START(sf) in the pinned MAME source and is embedded, so the
//! check needs nothing but the player's files. No ROM data lives in the repo.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use serde::Deserialize;
use sha1::{Digest, Sha1};

mod archive;

/// The reference version's manifest: every file, its region, offset, size
/// and CRC-32.
pub const MANIFEST: &str = include_str!("../../../tools/reference/rom-manifest.json");

/// Why a ROM set was refused. The message names the first file at fault.
#[derive(Debug)]
pub struct RomsetError(pub String);

impl fmt::Display for RomsetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RomsetError {}

#[derive(Deserialize)]
struct Manifest {
    #[serde(default)]
    rom_set: String,
    #[serde(default)]
    description: String,
    entries: Vec<Entry>,
}

#[derive(Deserialize)]
struct Entry {
    name: String,
    region: String,
    offset: u64,
    size: u64,
    crc32: String,
    sha1: String,
}

/// The graphics regions and the 68000 program region.
pub struct Assets {
    /// 0x000000-0x05ffff, the 68000 program with its tables and records.
    pub maincpu: Vec<u8>,
    /// Background "b" tiles.
    pub gfx1: Vec<u8>,
    /// Background "m" tiles.
    pub gfx2: Vec<u8>,
    /// Sprite tiles.
    pub gfx3: Vec<u8>,
    /// Character (text layer) tiles.
    pub gfx4: Vec<u8>,
    /// The background tilemaps.
    pub tilerom: Vec<u8>,
}

/// A set whose every file matched the manifest, assembled into regions.
pub struct VerifiedRomSet {
    /// How many files matched.
    pub files: usize,
    pub assets: Assets,
    /// The ADPCM Z80's program and samples.
    pub audio2: Vec<u8>,
    /// The music Z80's program.
    pub audiocpu: Vec<u8>,
}

/// Load the reference version from a folder, a `.zip` or a `.7z`.
pub fn load(path: &Path) -> Result<VerifiedRomSet, RomsetError> {
    load_with_manifest(path, MANIFEST)
}

/// [`load`] against another manifest's JSON text.
pub fn load_with_manifest(path: &Path, manifest_json: &str) -> Result<VerifiedRomSet, RomsetError> {
    if path.is_dir() {
        load_verified_set(manifest_json, |name, _| {
            read_named(path, name).ok_or_else(|| RomsetError(format!("{name} is missing")))
        })
    } else if path.is_file() {
        archive::load(path, manifest_json)
    } else if is_archive_name(path) {
        Err(RomsetError("the archive does not exist".to_owned()))
    } else {
        Err(RomsetError("the folder does not exist".to_owned()))
    }
}

fn is_archive_name(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("");
    extension.eq_ignore_ascii_case("zip") || extension.eq_ignore_ascii_case("7z")
}

/// The file `name` in `folder`, in any letter case: a set copied from a
/// Windows disk can arrive as `SF-39.2K` on a case-sensitive file system.
fn read_named(folder: &Path, name: &str) -> Option<Vec<u8>> {
    if let Ok(bytes) = std::fs::read(folder.join(name)) {
        return Some(bytes);
    }
    let found = std::fs::read_dir(folder)
        .ok()?
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .find(|candidate| candidate.eq_ignore_ascii_case(name))?;
    std::fs::read(folder.join(found)).ok()
}

/// Check each file once, then assemble the regions from those same bytes.
/// `read` receives each required name and its declared size.
fn load_verified_set(
    manifest_json: &str,
    mut read: impl FnMut(&str, u64) -> Result<Vec<u8>, RomsetError>,
) -> Result<VerifiedRomSet, RomsetError> {
    let manifest = parse_manifest(manifest_json)?;
    let mut files = BTreeMap::new();
    for entry in &manifest.entries {
        let bytes = read(&entry.name, entry.size)?;
        check_entry(entry, &bytes)?;
        files.insert(entry.name.as_str(), bytes);
    }
    let part = |entry: &Entry| files[entry.name.as_str()].as_slice();
    Ok(VerifiedRomSet {
        files: manifest.entries.len(),
        assets: Assets {
            maincpu: program_rom(&manifest.entries, part),
            gfx1: region(&manifest.entries, "gfx1", part),
            gfx2: region(&manifest.entries, "gfx2", part),
            gfx3: region(&manifest.entries, "gfx3", part),
            gfx4: region(&manifest.entries, "gfx4", part),
            tilerom: region(&manifest.entries, "tilerom", part),
        },
        audio2: region(&manifest.entries, "audio2", part),
        audiocpu: region(&manifest.entries, "audiocpu", part),
    })
}

fn region<'a>(entries: &[Entry], name: &str, part: impl Fn(&Entry) -> &'a [u8]) -> Vec<u8> {
    let mut parts: Vec<&Entry> = entries.iter().filter(|e| e.region == name).collect();
    parts.sort_by_key(|e| e.offset);
    let size = parts.iter().map(|e| e.offset + e.size).max().unwrap_or(0) as usize;
    let mut region = vec![0u8; size];
    for entry in parts {
        let bytes = part(entry);
        let start = entry.offset as usize;
        region[start..start + bytes.len()].copy_from_slice(bytes);
    }
    region
}

/// The 68000 program region. ROM_START(sf) loads it with ROM_LOAD16_BYTE:
/// an entry at an even offset supplies the even bytes of each word, an entry
/// at offset+1 the odd bytes.
fn program_rom<'a>(entries: &[Entry], part: impl Fn(&Entry) -> &'a [u8]) -> Vec<u8> {
    let parts: Vec<&Entry> = entries.iter().filter(|e| e.region == "maincpu").collect();
    let size = parts
        .iter()
        .map(|e| (e.offset & !1) + 2 * e.size)
        .max()
        .unwrap_or(0) as usize;
    let mut region = vec![0u8; size];
    for entry in parts {
        let base = (entry.offset & !1) as usize;
        let lane = (entry.offset & 1) as usize;
        for (i, b) in part(entry).iter().enumerate() {
            region[base + 2 * i + lane] = *b;
        }
    }
    region
}

fn parse_manifest(text: &str) -> Result<Manifest, RomsetError> {
    serde_json::from_str(text).map_err(|e| RomsetError(format!("bad manifest: {e}")))
}

fn check_entry(entry: &Entry, bytes: &[u8]) -> Result<(), RomsetError> {
    if bytes.len() as u64 != entry.size {
        return Err(RomsetError(format!(
            "{} is {} bytes, not {}",
            entry.name,
            bytes.len(),
            entry.size
        )));
    }
    let crc = format!("{:08x}", crc32fast::hash(bytes));
    if !crc.eq_ignore_ascii_case(&entry.crc32) {
        return Err(RomsetError(format!(
            "{} has CRC-32 {crc}, not {}",
            entry.name, entry.crc32
        )));
    }
    let sha1 = format!("{:x}", Sha1::digest(bytes));
    if !sha1.eq_ignore_ascii_case(&entry.sha1) {
        return Err(RomsetError(format!(
            "{} has SHA-1 {sha1}, not {}",
            entry.name, entry.sha1
        )));
    }
    Ok(())
}

/// The reference version's set name and description (`sf`, "US set 1 …").
pub fn set_name() -> (String, String) {
    let manifest = parse_manifest(MANIFEST).expect("the embedded manifest parses");
    (manifest.rom_set, manifest.description)
}

/// The files the reference version needs, in manifest order.
pub fn file_names() -> Vec<String> {
    let manifest = parse_manifest(MANIFEST).expect("the embedded manifest parses");
    manifest.entries.into_iter().map(|e| e.name).collect()
}

fn file_sizes(manifest_json: &str) -> Result<Vec<(String, u64)>, RomsetError> {
    Ok(parse_manifest(manifest_json)?
        .entries
        .into_iter()
        .map(|e| (e.name, e.size))
        .collect())
}
