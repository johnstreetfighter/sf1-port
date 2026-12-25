//! The game's state is in types, and the game's code never
//! names it by the original's addresses (ADR-0006). This scans the engine's
//! source for them.
//!
//! The addresses belong in the code that reads the types from an image of
//! the original's RAM and writes them to one, and in the test-only modules.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The original's RAM.
const RAM: std::ops::RangeInclusive<u32> = 0xff_8000..=0xff_ffff;

/// The files with the addresses: each group's type beside its `load` and
/// `project` (`state.rs`), the state's own module, what starts from a
/// recording, and the tests' projection and seam.
fn has_addresses(path: &Path) -> bool {
    path.ends_with("state.rs")
        || path.ends_with("scheduler/restore.rs")
        || path.ends_with("src/projection.rs")
        || path.components().any(|c| {
            let name = c.as_os_str();
            name == "state" || name == "seam"
        })
}

/// The files that name a base: `fighter` passes them on to the tests and
/// refuses the RAM by them; the other two have a type's `load` and `project`,
/// and the ROM's tables name a player by its structure.
const BASE_USERS: [&str; 3] = ["src/fighter.rs", "fighters/player.rs", "opponent/range.rs"];

/// The three addresses that are the ROM's own names for the players: its
/// table of the order the fighters run in holds them.
const ROM_NAMES: [&str; 3] = [
    "pub const P1_STRUCT: u32 = 0xff86b0;",
    "pub const P2_STRUCT: u32 = 0xff86da;",
    "pub const CPU_STRUCT: u32 = 0xffc664;",
];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The RAM addresses in a line of code, its comment left out.
fn ram_addresses(line: &str) -> Vec<u32> {
    let code = line.split("//").next().unwrap();
    let hex = |rest: &str| {
        let digits: String = rest
            .chars()
            .take_while(|c| c.is_ascii_hexdigit() || *c == '_')
            .filter(|c| *c != '_')
            .collect();
        u32::from_str_radix(&digits, 16).ok()
    };
    let literals = code.split("0x").skip(1).filter_map(hex);
    literals.filter(|a| RAM.contains(a)).collect()
}

/// The lines of a file before its unit tests, which start from images.
fn game_code(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let lines: Vec<&str> = text.lines().collect();
    let tests = lines
        .windows(2)
        .position(|w| w[0].trim() == "#[cfg(test)]" && w[1].starts_with("mod "));
    let end = tests.unwrap_or(lines.len());
    (1..).zip(lines.into_iter().take(end))
}

#[test]
fn the_game_code_names_no_ram_address() {
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    let mut found = Vec::new();
    let mut scanned = 0;
    for file in files.iter().filter(|f| !has_addresses(f)) {
        scanned += 1;
        let text = std::fs::read_to_string(file).unwrap();
        for (n, line) in game_code(&text) {
            // The 68000's address bus has 24 bits.
            let addresses = ram_addresses(line);
            if file.ends_with("fighters/player.rs") && ROM_NAMES.contains(&line) {
                continue;
            }
            if addresses.iter().any(|&a| a != 0xff_ffff) {
                found.push(format!("{}:{n}: {}", file.display(), line.trim()));
            }
        }
    }
    assert!(scanned > 50, "only {scanned} files scanned");
    assert!(
        found.is_empty(),
        "RAM addresses in the game code:\n{}",
        found.join("\n")
    );
}

/// The bases and structures the state's module names, which the game's code
/// must not add offsets to.
#[test]
fn the_game_code_takes_no_ram_base() {
    let bases = [
        "WORK_BASE",
        "OBJ_BASE",
        "GAME_MODE",
        "SCENE_MODE",
        "P1_STRUCT",
        "P2_STRUCT",
        "CPU_STRUCT",
    ];
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    let mut found = Vec::new();
    for file in files.iter().filter(|f| !has_addresses(f)) {
        let text = std::fs::read_to_string(file).unwrap();
        if BASE_USERS.iter().any(|user| file.ends_with(user)) {
            continue;
        }
        for (n, line) in game_code(&text) {
            let code = line.split("//").next().unwrap();
            if bases.iter().any(|b| code.contains(b)) {
                found.push(format!("{}:{n}: {}", file.display(), line.trim()));
            }
        }
    }
    assert!(found.is_empty(), "RAM bases:\n{}", found.join("\n"));
}

/// The words of a piece of code.
fn words(code: &str) -> impl Iterator<Item = &str> {
    code.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .filter(|word| !word.is_empty())
}

/// The constants of a file that are an address, or are made from one.
fn address_names(text: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for (_, line) in game_code(text) {
        let code = line.split("//").next().unwrap();
        let constant = code
            .split_once("const ")
            .and_then(|(_, c)| c.split_once(" = "));
        let Some((name, value)) = constant else {
            continue;
        };
        if !ram_addresses(value).is_empty() || words(value).any(|word| names.contains(word)) {
            names.insert(words(name).next().unwrap().to_string());
        }
    }
    names
}

/// The paths a file's code writes out, a `use`'s one for each name in it.
fn paths(text: &str) -> Vec<String> {
    let lines = game_code(text).map(|(_, line)| line.split("//").next().unwrap());
    let code = lines.collect::<Vec<_>>().join(" ");
    let mut paths = Vec::new();
    // What stands before each open brace of a path's group.
    let mut groups: Vec<String> = Vec::new();
    let mut path = String::new();
    for c in code.chars() {
        match c {
            '{' if path.ends_with("::") => {
                let before = groups.last().cloned().unwrap_or_default();
                groups.push(before + &path);
                path.clear();
            }
            c if c.is_ascii_alphanumeric() || matches!(c, '_' | ':') => path.push(c),
            '*' if path.ends_with("::") => path.push(c),
            ' ' if path.is_empty() => {}
            _ => {
                let before = groups.last().cloned().unwrap_or_default();
                if !path.is_empty() {
                    paths.push(before + &path);
                }
                path.clear();
                if c == '}' {
                    groups.pop();
                }
            }
        }
    }
    paths.retain(|path| path.contains("::"));
    paths
}

/// The game's code takes no address by its name from where the state's
/// types have them: their files, and the modules `address` and `place`.
fn takes_address(path: &str, names: &BTreeSet<String>) -> bool {
    let mut parts = path.rsplit("::");
    let name = parts.next().unwrap();
    let mut from = parts;
    (name == "*" || names.contains(name))
        && from.any(|part| match part {
            "address" | "place" => true,
            "state" => name != "*",
            _ => false,
        })
}

#[test]
fn the_game_code_takes_no_address_by_name() {
    let mut files = Vec::new();
    rust_files(Path::new("src"), &mut files);
    let (with, without): (Vec<_>, Vec<_>) = files.iter().partition(|f| has_addresses(f));
    let read = |file: &PathBuf| std::fs::read_to_string(file).unwrap();
    let names: BTreeSet<String> = with.iter().flat_map(|f| address_names(&read(f))).collect();
    assert!(names.len() > 50, "only {} names: {names:?}", names.len());
    let mut found = Vec::new();
    for file in without {
        if BASE_USERS.iter().any(|user| file.ends_with(user)) {
            continue;
        }
        let taken = paths(&read(file));
        let hits = taken.iter().filter(|path| takes_address(path, &names));
        found.extend(hits.map(|path| format!("{}: {path}", file.display())));
    }
    assert!(found.is_empty(), "addresses by name:\n{}", found.join("\n"));
}

#[test]
fn the_scan_finds_an_address_by_name() {
    let state = "mod place {\n    pub(crate) const FIRST: u32 = 0xffc058;\n    \
                 pub(crate) const END: u32 = FIRST + 4;\n}\nconst ROLLS: usize = 16;\n";
    let names = address_names(state);
    assert_eq!(names.iter().collect::<Vec<_>>(), ["END", "FIRST"]);
    let game = "use super::state::place::*;\nuse crate::a::{\n    state::{END, ROLLS},\n    \
                text::{self, FIRST},\n};\nlet at = to - state::FIRST;\n";
    let taken = paths(game);
    let hits: Vec<_> = taken.iter().filter(|p| takes_address(p, &names)).collect();
    let all = [
        "super::state::place::*",
        "crate::a::state::END",
        "state::FIRST",
    ];
    assert_eq!(hits, all);
}

#[test]
fn the_scan_finds_an_address() {
    assert_eq!(ram_addresses("bus.wb(0xff8e36, 1);"), [0xff_8e36]);
    assert_eq!(ram_addresses("let a = 0xff_c002 + 4;"), [0xff_c002]);
    assert!(ram_addresses("// 0xff8e36 is the event").is_empty());
    assert!(ram_addresses("x & 0xffff | 0x4_8644 | 0xff00_0000").is_empty());
}
