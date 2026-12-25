//! ROM files from a folder, assembled with `sf_video::romset`'s byte-only
//! functions, which this module re-exports.

use std::path::Path;

pub use sf_video::romset::*;

fn read_file(dir: &Path, name: &str) -> Result<Vec<u8>, RomsetError> {
    std::fs::read(dir.join(name))
        .map_err(|e| RomsetError(format!("{name}: {e} (ROMs stay local; see docs)")))
}

fn read_manifest(path: &Path) -> Result<String, RomsetError> {
    std::fs::read_to_string(path).map_err(|e| RomsetError(format!("{}: {e}", path.display())))
}

/// Assemble one contiguous ROM region by its manifest name (for example
/// `audio2` or `audiocpu`) from a ROM folder.
pub fn load_region(
    rom_dir: impl AsRef<Path>,
    manifest_path: impl AsRef<Path>,
    name: &str,
) -> Result<Vec<u8>, RomsetError> {
    load_region_from_manifest(rom_dir, &read_manifest(manifest_path.as_ref())?, name)
}

/// [`load_region`] with the manifest's JSON text in hand.
pub fn load_region_from_manifest(
    rom_dir: impl AsRef<Path>,
    manifest_json: &str,
    name: &str,
) -> Result<Vec<u8>, RomsetError> {
    assemble_region(manifest_json, name, |n| read_file(rom_dir.as_ref(), n))
}

/// Check every file the manifest lists in `rom_dir`: present, its size,
/// and its CRC-32. Returns how many files matched; the error names the
/// first that did not (or the folder, when it is not there).
pub fn check_set(rom_dir: impl AsRef<Path>, manifest_json: &str) -> Result<usize, RomsetError> {
    let rom_dir = rom_dir.as_ref();
    if !rom_dir.is_dir() {
        return Err(RomsetError("the folder does not exist".to_owned()));
    }
    check_files(manifest_json, |name| {
        std::fs::read(rom_dir.join(name)).map_err(|_| RomsetError(format!("{name} is missing")))
    })
}

/// Assemble the graphics regions and the program region from a ROM folder.
pub fn load_assets(
    rom_dir: impl AsRef<Path>,
    manifest_path: impl AsRef<Path>,
) -> Result<Assets, RomsetError> {
    load_assets_from_manifest(rom_dir, &read_manifest(manifest_path.as_ref())?)
}

/// [`load_assets`] with the manifest's JSON text in hand.
pub fn load_assets_from_manifest(
    rom_dir: impl AsRef<Path>,
    manifest_json: &str,
) -> Result<Assets, RomsetError> {
    assemble_assets(manifest_json, |n| read_file(rom_dir.as_ref(), n))
}

/// Assemble the 68000 program region from a ROM folder.
pub fn load_program_rom(
    rom_dir: impl AsRef<Path>,
    manifest_path: impl AsRef<Path>,
) -> Result<Vec<u8>, RomsetError> {
    let manifest = read_manifest(manifest_path.as_ref())?;
    assemble_program_rom(&manifest, |n| read_file(rom_dir.as_ref(), n))
}
