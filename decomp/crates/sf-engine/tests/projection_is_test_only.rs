//! The game program's RAM projection is reachable only from
//! test code. It is behind `sf-engine`'s `projection` feature; only the
//! test tooling (`sf-scenario`) turns it on, and no product crate depends
//! on that. There is no other view of the RAM: the state is in types, so
//! the comparisons can't read it any other way. Read from the manifests and
//! the sources, so it needs no ROM set.

use std::path::{Path, PathBuf};

/// The crates allowed to turn the projection on.
const TEST_SUPPORT: [&str; 1] = ["sf-scenario"];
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
    // read_dir's order is the file system's (unsorted on Linux).
    out.sort();
    out
}

/// The lines of a manifest's `[dependencies]` table (not dev or build).
fn normal_dependencies(manifest: &str) -> Vec<&str> {
    let mut on = false;
    let mut out = Vec::new();
    for line in manifest.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            on = t == "[dependencies]";
        } else if on {
            out.push(t);
        }
    }
    out
}

#[test]
fn only_the_test_tooling_turns_the_projection_on() {
    let on: Vec<String> = crates()
        .into_iter()
        .filter(|(_, m)| {
            m.lines()
                .map(str::trim_start)
                .filter(|l| l.starts_with("sf-engine ") || l.starts_with("sf-engine="))
                .any(|l| l.contains("\"projection\""))
        })
        .map(|(n, _)| n)
        .collect();
    assert_eq!(on, TEST_SUPPORT, "the crates that turn on the projection");
    let (_, engine) = crates()
        .into_iter()
        .find(|(n, _)| n == "sf-engine")
        .unwrap();
    assert!(
        !engine
            .lines()
            .any(|l| l.trim_start().starts_with("default")),
        "sf-engine has no default features"
    );
}

#[test]
fn no_product_crate_depends_on_the_test_tooling() {
    for (name, manifest) in crates() {
        if !PRODUCT.contains(&name.as_str()) {
            continue;
        }
        for line in normal_dependencies(&manifest) {
            for t in TEST_SUPPORT {
                assert!(!line.starts_with(t), "{name} depends on {t}: {line}");
            }
        }
    }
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

/// In sf-engine, every item that names the projection, writes a group of
/// state back to its layout, or reads one from it (a start from a
/// recording), is behind a test-only feature, and the other product crates
/// never name it.
#[test]
fn the_product_never_reaches_the_projection() {
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    let mut open = Vec::new();
    for f in &files {
        // The modules that are behind the features whole.
        if f.starts_with("src/seam") || WHOLE.iter().any(|whole| f.ends_with(whole)) {
            continue;
        }
        let text = std::fs::read_to_string(f).unwrap();
        open.extend(ungated(&text).map(|n| format!("{}:{n}", f.display())));
    }
    assert!(open.is_empty(), "not behind the feature: {open:?}");
    for product in PRODUCT.iter().filter(|&&p| p != "sf-engine") {
        let mut files = Vec::new();
        rust_files(&Path::new("..").join(product).join("src"), &mut files);
        for f in files {
            let text = std::fs::read_to_string(&f).unwrap();
            assert!(
                !text.contains("sf_engine::projection"),
                "{} names it",
                f.display()
            );
        }
    }
}

/// The modules behind the feature whole, by the gate on their `mod` line.
const WHOLE: [&str; 4] = [
    "projection.rs",
    "state/memory.rs",
    "scheduler/restore.rs",
    "fight.rs",
];

/// The items only tests may reach. A `load` that takes the bus is the
/// game's own.
fn is_test_only(line: &str) -> bool {
    let item = line.trim_start();
    let item = item
        .strip_prefix("pub(crate) ")
        .or_else(|| item.strip_prefix("pub "))
        .unwrap_or(item);
    let modules = [
        "projection",
        "restore",
        "memory",
        "fight",
        "versus",
        "cpu",
        "address",
        "image",
        "map",
    ];
    let named = |name: &str| {
        let module = item.strip_prefix("mod ").and_then(|m| m.strip_prefix(name));
        module.is_some_and(|rest| rest.starts_with([';', ' ']))
    };
    let functions = ["fn project(", "fn from_fixture(", "fn from_checkpoint("];
    modules.iter().any(|name| named(name))
        || functions.iter().any(|f| item.starts_with(f))
        || item.starts_with("fn load(") && !item.contains("bus: &mut Bus")
}

/// The lines, from 1, of a source's test-only items with no gate.
fn ungated(text: &str) -> impl Iterator<Item = usize> + '_ {
    let lines: Vec<&str> = text.lines().collect();
    (0..lines.len())
        .filter(move |&n| is_test_only(lines[n]) && !gated(&lines, n) && !gated_impl(&lines, n))
        .map(|n| n + 1)
}

/// Whether line `n`'s item has the gate among its attributes.
fn gated(lines: &[&str], n: usize) -> bool {
    let above = lines[..n].iter().rev().map(|l| l.trim_start());
    let mut attributes = above.take_while(|l| l.starts_with("#[") || l.starts_with("///"));
    attributes.any(|l| GATES.contains(&l))
}

const GATES: [&str; 2] = [
    "#[cfg(feature = \"projection\")]",
    "#[cfg(any(test, feature = \"projection\"))]",
];

/// Whether line `n` is in an `impl` block that is itself behind the
/// features.
fn gated_impl(lines: &[&str], n: usize) -> bool {
    let start = lines[..n].iter().rposition(|l| l.starts_with("impl "));
    start.is_some_and(|i| gated(lines, i))
}

#[test]
fn the_scan_finds_an_item_with_no_gate() {
    let gate = GATES[1];
    let source = format!(
        "mod restore;\nfn load(bus: &mut Bus) {{\n{gate}\nmod address {{\n\
         impl A {{\n    pub(crate) fn load(work: &[u8]) -> Self {{\n}}\n\
         {gate}\nimpl B {{\n    fn load(work: &[u8]) -> Self {{\n"
    );
    assert_eq!(ungated(&source).collect::<Vec<_>>(), [1, 6]);
}
