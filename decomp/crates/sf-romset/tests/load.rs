//! A player's ROM set loads from a folder, a .zip or a .7z, and anything that
//! does not match the manifest is refused with a message naming the file.
//!
//! These tests use a small made-up manifest and made-up bytes, so they need
//! no Capcom data and run anywhere.

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

use sf_romset::load_with_manifest;
use sha1::{Digest, Sha1};

struct Scratch(PathBuf);

impl Scratch {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("sf-romset-{label}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Program bytes split across an even and an odd file, one sound ROM per
/// sound CPU, and one graphics ROM per region the game draws from.
fn files() -> Vec<(&'static str, &'static str, u64, Vec<u8>)> {
    vec![
        ("prog.even", "maincpu", 0, vec![0x11, 0x33]),
        ("prog.odd", "maincpu", 1, vec![0x22, 0x44]),
        ("music.rom", "audiocpu", 0, vec![0xa0, 0xa1, 0xa2]),
        ("samples.rom", "audio2", 0, vec![0xb0, 0xb1]),
        ("gfx1.rom", "gfx1", 0, vec![1]),
        ("gfx2.rom", "gfx2", 0, vec![2]),
        ("gfx3.rom", "gfx3", 0, vec![3]),
        ("gfx4.rom", "gfx4", 0, vec![4]),
        ("tiles.rom", "tilerom", 0, vec![5]),
    ]
}

fn manifest() -> String {
    manifest_with_sha1(|_, bytes| format!("{:x}", Sha1::digest(bytes)))
}

/// The made-up manifest, with each entry's SHA-1 chosen by `sha1`.
fn manifest_with_sha1(sha1: impl Fn(&str, &[u8]) -> String) -> String {
    let entries: Vec<String> = files()
        .iter()
        .map(|(name, region, offset, bytes)| {
            format!(
                r#"{{"name":"{name}","region":"{region}","offset":{offset},"size":{},"crc32":"{:08x}","sha1":"{}"}}"#,
                bytes.len(),
                crc32fast::hash(bytes),
                sha1(name, bytes)
            )
        })
        .collect();
    format!(
        r#"{{"rom_set":"test","description":"made-up set","entries":[{}]}}"#,
        entries.join(",")
    )
}

fn write_folder(folder: &Path) {
    fs::create_dir_all(folder).unwrap();
    for (name, _, _, bytes) in files() {
        fs::write(folder.join(name), bytes).unwrap();
    }
}

fn write_zip(destination: &Path, prefix: &str) {
    let mut zip = zip::ZipWriter::new(File::create(destination).unwrap());
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, _, _, bytes) in files() {
        zip.start_file(format!("{prefix}{name}"), options).unwrap();
        zip.write_all(&bytes).unwrap();
    }
    zip.finish().unwrap();
}

#[test]
fn a_folder_loads_and_its_regions_are_assembled() {
    let scratch = Scratch::new("folder");
    write_folder(&scratch.0);
    let set = load_with_manifest(&scratch.0, &manifest()).expect("the made-up set matches");
    assert_eq!(set.files, 9);
    assert_eq!(
        set.assets.maincpu,
        [0x11, 0x22, 0x33, 0x44],
        "even and odd files interleave"
    );
    assert_eq!(set.audiocpu, [0xa0, 0xa1, 0xa2]);
    assert_eq!(set.audio2, [0xb0, 0xb1]);
    assert_eq!(set.assets.gfx1, [1]);
    assert_eq!(set.assets.tilerom, [5]);
}

#[test]
fn a_folder_of_upper_case_names_loads() {
    let scratch = Scratch::new("case");
    for (name, _, _, bytes) in files() {
        fs::write(scratch.0.join(name.to_uppercase()), bytes).unwrap();
    }
    load_with_manifest(&scratch.0, &manifest()).expect("names are matched in any letter case");
}

#[test]
fn a_zip_loads_with_top_level_or_sf_folder_entries() {
    let scratch = Scratch::new("zip");
    let folder = Scratch::new("zip-folder");
    write_folder(&folder.0);
    let expected = load_with_manifest(&folder.0, &manifest()).unwrap();
    for prefix in ["", "sf/"] {
        let zip = scratch.0.join("sf.zip");
        write_zip(&zip, prefix);
        let set = load_with_manifest(&zip, &manifest())
            .unwrap_or_else(|e| panic!("prefix {prefix:?}: {e}"));
        assert_eq!(set.assets.maincpu, expected.assets.maincpu);
        assert_eq!(set.audio2, expected.audio2);
    }
}

#[test]
fn a_solid_7z_loads() {
    let scratch = Scratch::new("7z");
    let folder = scratch.0.join("sf");
    write_folder(&folder);
    let archive = scratch.0.join("sf.7z");
    let mut writer = sevenz_rust2::ArchiveWriter::new(File::create(&archive).unwrap()).unwrap();
    writer.push_source_path(&folder, |_| true).unwrap();
    writer.finish().unwrap();
    let set = load_with_manifest(&archive, &manifest()).expect("the 7z loads");
    assert_eq!(set.assets.maincpu, [0x11, 0x22, 0x33, 0x44]);
}

#[test]
fn a_missing_file_is_named() {
    let scratch = Scratch::new("missing");
    write_folder(&scratch.0);
    fs::remove_file(scratch.0.join("samples.rom")).unwrap();
    let problem = load_with_manifest(&scratch.0, &manifest()).err().unwrap();
    assert_eq!(problem.to_string(), "samples.rom is missing");
}

#[test]
fn a_changed_file_is_named_with_its_crc() {
    let scratch = Scratch::new("crc");
    write_folder(&scratch.0);
    fs::write(scratch.0.join("music.rom"), [0xa0, 0xa1, 0xff]).unwrap();
    let problem = load_with_manifest(&scratch.0, &manifest())
        .err()
        .unwrap()
        .to_string();
    assert!(problem.starts_with("music.rom has CRC-32 "), "{problem}");
}

#[test]
fn a_file_of_the_wrong_size_is_named() {
    let scratch = Scratch::new("size");
    write_folder(&scratch.0);
    fs::write(scratch.0.join("gfx3.rom"), [3, 3]).unwrap();
    let problem = load_with_manifest(&scratch.0, &manifest()).err().unwrap();
    assert_eq!(problem.to_string(), "gfx3.rom is 2 bytes, not 1");
}

#[test]
fn a_changed_file_inside_a_zip_is_refused() {
    let scratch = Scratch::new("zip-crc");
    let zip = scratch.0.join("sf.zip");
    let mut writer = zip::ZipWriter::new(File::create(&zip).unwrap());
    for (name, _, _, mut bytes) in files() {
        if name == "prog.odd" {
            bytes[0] ^= 1;
        }
        writer
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        writer.write_all(&bytes).unwrap();
    }
    writer.finish().unwrap();
    let problem = load_with_manifest(&zip, &manifest())
        .err()
        .unwrap()
        .to_string();
    assert!(problem.starts_with("prog.odd has CRC-32 "), "{problem}");
}

#[test]
fn a_path_that_is_not_there_says_what_is_missing() {
    let scratch = Scratch::new("absent");
    let folder = load_with_manifest(&scratch.0.join("nowhere"), &manifest())
        .err()
        .unwrap();
    assert_eq!(folder.to_string(), "the folder does not exist");
    let archive = load_with_manifest(&scratch.0.join("sf.zip"), &manifest())
        .err()
        .unwrap();
    assert_eq!(archive.to_string(), "the archive does not exist");
}

#[test]
fn a_file_that_is_not_an_archive_is_refused() {
    let scratch = Scratch::new("other");
    let notes = scratch.0.join("notes.txt");
    fs::write(&notes, b"hello").unwrap();
    let problem = load_with_manifest(&notes, &manifest()).err().unwrap();
    assert_eq!(
        problem.to_string(),
        "choose a ROM folder, a .zip archive, or a .7z archive"
    );
}

#[test]
fn a_file_whose_sha1_differs_is_named() {
    let scratch = Scratch::new("sha1");
    write_folder(&scratch.0);
    let manifest = manifest_with_sha1(|name, bytes| {
        let digest = format!("{:x}", Sha1::digest(bytes));
        if name == "tiles.rom" {
            "0".repeat(40)
        } else {
            digest
        }
    });
    let problem = load_with_manifest(&scratch.0, &manifest)
        .err()
        .unwrap()
        .to_string();
    assert!(problem.starts_with("tiles.rom has SHA-1 "), "{problem}");
    assert!(
        problem.ends_with(&format!("not {}", "0".repeat(40))),
        "{problem}"
    );
}
