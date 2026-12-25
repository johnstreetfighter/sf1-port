//! The state's round trip over the recordings (ADR-0006): every work RAM
//! dump of every recording in the captures folder, loaded into the types and
//! projected back, gives the bytes the types own. The same dumps show that
//! the bytes the map calls unused are.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use lifted_engine::state::map::{Owner, RAM};
use lifted_engine::state::{GameState, WorkRam};

const CAPTURES: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tools/reference/local/captures"
);
const RAM_LEN: usize = 0x8000;
const RAM_BASE: u32 = 0xff8000;
const READERS: usize = 8;

/// The dumps of every recording, or of those in `SF_CAPTURES`.
fn dumps() -> Vec<PathBuf> {
    let root = std::env::var("SF_CAPTURES").unwrap_or(CAPTURES.into());
    let list = |dir: &Path| -> Vec<PathBuf> {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Vec::new();
        };
        entries.map(|e| e.unwrap().path()).collect()
    };
    let is_dump = |path: &PathBuf| {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        name.starts_with("ram_") && name.ends_with("_work.bin")
    };
    let recordings = list(Path::new(&root)).into_iter().filter(|p| p.is_dir());
    recordings.flat_map(|r| list(&r)).filter(is_dump).collect()
}

/// What is wrong with a dump, if anything.
fn check(dump: &[u8]) -> Result<(), String> {
    let work = &dump[..RAM_LEN];
    let mut back: Vec<u8> = work.iter().map(|b| !b).collect();
    let loaded = WorkRam::load(work);
    loaded.project(&mut back);
    for (i, (was, is)) in work.iter().zip(&back).enumerate() {
        let address = RAM_BASE + i as u32;
        if GameState::owns(address) && was != is {
            return Err(format!("{address:#x} is {was:#04x}, comes back {is:#04x}"));
        }
    }
    if let WorkRam::RamTest(_) = loaded {
        return Ok(());
    }
    for &(first, end, _) in RAM.iter().filter(|r| r.2 == Owner::Unused) {
        let range = (first - RAM_BASE) as usize..((end - RAM_BASE) as usize).min(dump.len());
        if let Some(i) = dump[range].iter().position(|&b| b != 0) {
            return Err(format!("{:#x} is used", first + i as u32));
        }
    }
    Ok(())
}

#[test]
fn every_dump_comes_back_from_the_types() {
    let dumps = dumps();
    if dumps.is_empty() {
        eprintln!("skipping: no recordings present");
        return;
    }
    let next = AtomicUsize::new(0);
    let reader = || {
        let mut wrong = Vec::new();
        while let Some(path) = dumps.get(next.fetch_add(1, Ordering::Relaxed)) {
            let dump = std::fs::read(path).unwrap();
            if let Err(e) = check(&dump) {
                wrong.push(format!("{}: {e}", path.display()));
            }
        }
        wrong
    };
    let mut wrong: Vec<String> = std::thread::scope(|s| {
        let readers: Vec<_> = (0..READERS).map(|_| s.spawn(reader)).collect();
        readers
            .into_iter()
            .flat_map(|r| r.join().unwrap())
            .collect()
    });
    wrong.sort();
    println!("{} dumps, {} wrong", dumps.len(), wrong.len());
    assert!(wrong.is_empty(), "{:#?}", &wrong[..wrong.len().min(40)]);
}
