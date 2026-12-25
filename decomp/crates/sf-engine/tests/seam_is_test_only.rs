//! The 68000 seam (`sf_engine::seam`, the register-level view
//! of the translation that the differential harness checks) is reachable
//! only from the harness. It is behind `sf-engine`'s `seam` feature; only
//! `sf-m68k-diff` turns it on, and nothing depends on that crate
//! (`crates/sf-m68k-diff/tests/dependencies.rs`). Read from the manifests
//! and the sources, so it needs no ROM set.

use std::path::{Path, PathBuf};

/// The crates that make up the game and its runner.
const PRODUCT: [&str; 5] = [
    "sf-audio",
    "sf-engine",
    "sf-video",
    "sf-runner",
    "sf-romset",
];

fn crates() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir("..").unwrap() {
        let dir = e.unwrap().path();
        let manifest = dir.join("Cargo.toml");
        if manifest.is_file() {
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            out.push((name, std::fs::read_to_string(manifest).unwrap()));
        }
    }
    out.sort();
    out
}

#[test]
fn only_the_harness_turns_the_seam_on() {
    let on: Vec<String> = crates()
        .into_iter()
        .filter(|(_, m)| {
            m.lines()
                .map(str::trim_start)
                .filter(|l| l.starts_with("sf-engine ") || l.starts_with("sf-engine="))
                .any(|l| l.contains("\"seam\""))
        })
        .map(|(n, _)| n)
        .collect();
    assert_eq!(on, ["sf-m68k-diff"], "the crates that turn on the seam");
}

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() {
            rust_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// In sf-engine the module is behind its feature, and the other product
/// crates never name it.
#[test]
fn the_product_never_reaches_the_seam() {
    let lib = std::fs::read_to_string("src/lib.rs").unwrap();
    let lines: Vec<&str> = lib.lines().collect();
    let at = lines
        .iter()
        .position(|l| l.trim_start() == "pub mod seam;")
        .expect("lib.rs declares the seam");
    assert_eq!(
        lines[at - 1].trim(),
        "#[cfg(feature = \"seam\")]",
        "the seam is behind its feature"
    );
    for product in PRODUCT.iter().filter(|&&p| p != "sf-engine") {
        let mut files = Vec::new();
        rust_files(&Path::new("..").join(product).join("src"), &mut files);
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            assert!(
                !text.contains("sf_engine::seam"),
                "{} names it",
                f.display()
            );
        }
    }
}
