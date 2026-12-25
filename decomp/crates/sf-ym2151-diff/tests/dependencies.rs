//! ymfm is a test's reference: only this crate depends on it or on the bridge
//! to its C++, and nothing depends on this crate. Read from the lockfile, so
//! it covers every target.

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

/// The packages that depend on one.
fn users_of(package: &str) -> Vec<String> {
    let packages = packages();
    assert!(
        packages.contains_key(package),
        "{package} is in the lockfile"
    );
    let uses = |dependencies: &Vec<String>| dependencies.iter().any(|d| d == package);
    let users = packages.into_iter().filter(|(_, d)| uses(d));
    users.map(|(name, _)| name).collect()
}

#[test]
fn only_this_crate_depends_on_ymfm() {
    assert_eq!(users_of("ymfm-sys"), ["sf-ym2151-diff"]);
    assert_eq!(users_of("cxx"), ["sf-ym2151-diff", "ymfm-sys"]);
}

#[test]
fn nothing_depends_on_this_crate() {
    assert!(users_of("sf-ym2151-diff").is_empty());
}
