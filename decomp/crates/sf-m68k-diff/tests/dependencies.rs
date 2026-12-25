//! The 68000 emulator is a test oracle (ADR-0002, ADR-0005): only this harness depends
//! on it, and nothing depends on the harness. Read from the lockfile, so it
//! covers every target and needs no ROM set.

use std::collections::BTreeMap;

const LOCK: &str = include_str!("../../../../Cargo.lock");

/// The copied crates of sf1-decomp v1.2.0. The lockfile is sf1-port's, which
/// also holds the translation's crates (its `sf-audio` builds ymfm); these
/// checks cover the packages the copied crates reach (`decomp/COPIED.md`).
const LIFTED: [&str; 12] = [
    "lifted-audio",
    "lifted-compare",
    "lifted-engine",
    "lifted-video",
    "sf-audio-check",
    "sf-ledger",
    "sf-m68k-diff",
    "sf-romset",
    "sf-runner",
    "sf-scenario",
    "sf-ym2151-diff",
    "sf-z80-diff",
];

/// The copied crates and every package they depend on, with their
/// dependencies.
fn packages() -> BTreeMap<String, Vec<String>> {
    let all = lockfile();
    let mut out = BTreeMap::new();
    let mut next: Vec<String> = LIFTED.iter().map(|&n| n.to_owned()).collect();
    while let Some(name) = next.pop() {
        if out.contains_key(&name) {
            continue;
        }
        let deps = all.get(&name).unwrap_or_else(|| panic!("{name} is in the lockfile")).clone();
        next.extend(deps.iter().cloned());
        out.insert(name, deps);
    }
    out
}

/// Each package in the lockfile and the names of its dependencies.
fn lockfile() -> BTreeMap<String, Vec<String>> {
    let mut out = BTreeMap::new();
    for block in LOCK.split("[[package]]").skip(1) {
        let name = block
            .lines()
            .find_map(|l| l.strip_prefix("name = "))
            .expect("a package name")
            .trim_matches('"')
            .to_owned();
        let mut deps = Vec::new();
        if let Some(list) = block.split("dependencies = [").nth(1) {
            for d in list.split(']').next().unwrap().split(',') {
                let d = d.trim().trim_matches('"');
                if let Some(n) = d.split_whitespace().next() {
                    deps.push(n.to_owned());
                }
            }
        }
        out.insert(name, deps);
    }
    out
}

#[test]
fn only_the_harness_depends_on_the_emulator() {
    let p = packages();
    assert!(p.contains_key("m68k"), "the emulator is in the lockfile");
    let users: Vec<&String> = p
        .iter()
        .filter(|(_, d)| d.iter().any(|x| x == "m68k"))
        .map(|(n, _)| n)
        .collect();
    assert_eq!(users, ["sf-m68k-diff"]);
}

#[test]
fn nothing_depends_on_the_harness() {
    let p = packages();
    let users: Vec<&String> = p
        .iter()
        .filter(|(_, d)| d.iter().any(|x| x == "sf-m68k-diff"))
        .map(|(n, _)| n)
        .collect();
    assert!(users.is_empty(), "{users:?} depend on the harness");
    for product in [
        "lifted-audio",
        "lifted-engine",
        "lifted-video",
        "sf-runner",
        "sf-romset",
    ] {
        assert!(p.contains_key(product), "{product}");
    }
}
