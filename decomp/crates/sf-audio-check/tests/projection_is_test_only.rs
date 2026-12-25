//! The RAM projection is reachable only from test code. It is
//! behind `sf-audio`'s `projection` feature (which `seam` turns on), with
//! the timed runs and comparisons (`check`) and the faults and counts of the
//! negative controls. Only the test-support crates turn either on,
//! nothing but a test depends on those crates, and no product source names
//! any of it. Read from the manifests and the sources, so it needs no ROM
//! set.

use std::path::Path;

/// The test-support crates allowed to turn the projection on.
const TEST_SUPPORT: [&str; 3] = ["sf-audio-check", "sf-ym2151-diff", "sf-z80-diff"];
/// The crates that make up the game and its runner.
const PRODUCT: [&str; 6] = [
    "sf-audio",
    "sf-engine",
    "sf-video",
    "sf-runner",
    "sf-romset",
    "sf-scenario",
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
    // read_dir's order is the file system's (unsorted on Linux).
    out.sort();
    out
}

/// Whether a manifest turns on one of sf-audio's test-only features.
fn enables_projection(manifest: &str) -> bool {
    manifest
        .lines()
        .filter(|l| {
            l.trim_start().starts_with("sf-audio ") || l.trim_start().starts_with("sf-audio=")
        })
        .any(|l| l.contains("\"projection\"") || l.contains("\"seam\""))
}

#[test]
fn only_test_support_crates_turn_the_projection_on() {
    let on: Vec<String> = crates()
        .into_iter()
        .filter(|(_, m)| enables_projection(m))
        .map(|(n, _)| n)
        .collect();
    assert_eq!(on, TEST_SUPPORT, "the crates that turn on the projection");
    let (_, audio) = crates().into_iter().find(|(n, _)| n == "sf-audio").unwrap();
    let default = audio
        .lines()
        .find(|l| l.trim_start().starts_with("default"));
    assert!(
        default.is_none(),
        "sf-audio has no default features: {default:?}"
    );
}

#[test]
fn only_tests_depend_on_the_test_support_crates() {
    for (name, manifest) in crates() {
        let mut table = "";
        for line in manifest.lines().map(str::trim) {
            if line.starts_with('[') {
                table = line;
            }
            let named = TEST_SUPPORT.iter().any(|t| line.starts_with(t));
            assert!(
                !named || table == "[dev-dependencies]",
                "{name}: {line} in {table}"
            );
        }
    }
}

/// What the game's own sound code has only behind the feature: each item
/// comes right after its gate.
#[test]
fn the_checks_and_the_faults_are_behind_the_feature() {
    let source = |file: &str| {
        let path = Path::new("../sf-audio/src").join(file);
        std::fs::read_to_string(path).unwrap().replace("\r\n", "\n")
    };
    let gate = "#[cfg(feature = \"projection\")]";
    let gated = |file: &str, item: &str| {
        let text = source(file);
        let lines: Vec<&str> = text.lines().map(str::trim).collect();
        let at: Vec<usize> = (0..lines.len()).filter(|&i| lines[i] == item).collect();
        assert!(!at.is_empty(), "{file} has no `{item}`");
        for i in at {
            let above = lines[..i].iter().rev();
            let mut attributes = above.take_while(|l| l.starts_with('#') || l.starts_with("//"));
            assert!(
                attributes.any(|l| *l == gate),
                "{file}: `{item}` is not gated"
            );
        }
    };
    gated("lib.rs", "pub mod check;");
    gated("music.rs", "pub mod projection;");
    gated("music.rs", "pub struct MusicFault {");
    gated("music.rs", "pub struct MusicObservations {");
    gated("music.rs", "pub fault: MusicFault,");
    gated("music.rs", "pub observations: MusicObservations,");
    gated("timed_chip.rs", "pub(crate) log: Option<ChipLog>,");
    gated("ym2151.rs", "pub enum Part {");
    gated("ym2151.rs", "pub fn disturb(&mut self, part: Part) {");
}

/// sf-audio defines the projection behind its feature, which the compiler
/// holds: the automated builds also build sf-audio and the runner on their
/// own, without it. The other product crates never name it (its modules,
/// `samples::projection` and `music::projection`, `check`, or the seam). The game
/// program's own projection (`sf_engine::projection`) is checked by
/// `crates/sf-engine/tests/projection_is_test_only.rs`.
#[test]
fn no_other_product_source_names_the_projection() {
    fn walk(dir: &Path, hits: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                walk(&p, hits);
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = std::fs::read_to_string(&p).unwrap();
                for (n, line) in text.lines().enumerate() {
                    if line.contains("samples::projection")
                        || line.contains("music::projection")
                        || line.contains("sf_audio::check")
                        || line.contains("seam::")
                    {
                        hits.push(format!("{}:{}", p.display(), n + 1));
                    }
                }
            }
        }
    }
    for product in PRODUCT.iter().filter(|&&p| p != "sf-audio") {
        let mut hits = Vec::new();
        walk(&Path::new("..").join(product).join("src"), &mut hits);
        assert!(hits.is_empty(), "{product} names the projection: {hits:?}");
    }
}
