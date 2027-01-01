//! Milestone 0's closing audit: only the 1987 game remains, its core
//! fixes are there and off, and the game library has no file or OS code.
//!
//! The name scan reads every file under `crates/`, `docs/` and `tools/`
//! (not `tools/reference/local/` or build output) and the top-level docs.
//! Each term below was a name for part of sf1-port's expanded content. A
//! file may mention one only through an entry in `EXCEPTIONS`, which says
//! why; an exception that no longer matches fails too, so the list stays
//! true.

use std::path::{Path, PathBuf};

use sf_engine::config::MatchConfig;

/// Names of sf1-port's expanded content. `word` terms match whole words only.
const TERMS: &[(&str, bool)] = &[
    // Netplay, rooms, recorded matches and the relay.
    ("netplay", false),
    ("rollback", true),
    ("lobby", true),
    ("sf-relay", false),
    ("sf_relay", false),
    ("rooms", true),
    ("replays", true),
    // The front end.
    ("front end", false),
    ("front-end", false),
    ("frontend", false),
    ("menus", true),
    ("main menu", false),
    ("shader", false),
    ("jukebox", false),
    // Eras, styles and modes.
    ("era", true),
    ("eras", true),
    ("training", true),
    ("dramatic", true),
    ("world tour", false),
    ("world_tour", false),
    ("satsui", false),
    ("ladder", true),
    // The expanded roster and other games.
    ("roster", true),
    ("evil ryu", false),
    ("evilryu", false),
    ("evil_ryu", false),
    ("kage", true),
    ("bison", true),
    ("guile", true),
    ("chun-li", false),
    ("dhalsim", false),
    ("zangief", false),
    ("blanka", false),
    ("akuma", false),
    ("gouki", false),
    ("cammy", false),
    ("super turbo", false),
    ("super-turbo", false),
    ("st-turbo", false),
    ("sf2", true),
    ("sfz", true),
    ("sf3", true),
    ("sf4", true),
    ("sf5", true),
    ("sf6", true),
    ("world tournament", false),
    // sf-video's expanded art.
    ("overhaul", false),
    ("art pack", false),
    ("art_pack", false),
    ("asset pack", false),
    ("asset_pack", false),
    ("sprite_bank", false),
    ("background_bank", false),
    ("move_effects", false),
    ("callout", false),
    ("announcer", false),
    ("era_hud", false),
];

/// Phrases removed before the scan: the optional fix "Balanced roster" is one
/// of sf1-port's optional fixes for the 1987 game's own fighters, and the
/// ruleset preset "Definitive Overhaul" is a bundle of those fixes.
const ALLOWED_PHRASES: &[&str] = &[
    "balanced_roster",
    "balanced roster",
    "definitive_overhaul",
    "definitive overhaul",
    "definitiveoverhaul",
];

/// `(file, term, why)`: the mentions that stay.
const EXCEPTIONS: &[(&str, &str, &str)] = &[
    ("docs/provenance.md", "*", "records what was copied and what each step removed"),
    ("docs/reference/milestone-0-captures.md", "*", "records the reruns after each removal"),
    ("crates/sf-scenario/tests/milestone0_audit.rs", "*", "this audit's own term list"),
    ("GLOSSARY.md", "front end", "an _Avoid_ entry: the word the glossary steers away from"),
    ("README.md", "announcer", "the 0.2.0 row says the copy left the announcer out"),
    ("crates/sf-engine/tests/damage_timer_and_ai_fixes.rs", "dramatic", "plain English: the slowdown's dramatic pause"),
    ("crates/sf-runner/src/window.rs", "shader", "wgpu's term for the program that draws the sharp picture; no looks"),
    ("crates/sf-engine/src/fighter_data/bank/mike.rs", "bison", "Mike's own special, the Bison Rush, by its name in the export"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/")
}

fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let r = rel(root, &path);
        if r == "tools/reference/local" || r.ends_with("/target") || r.ends_with("__pycache__") {
            continue;
        }
        if path.is_dir() {
            walk(root, &path, out);
        } else {
            out.push(path);
        }
    }
}

fn scanned_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for dir in ["crates", "docs", "tools"] {
        walk(root, &root.join(dir), &mut files);
    }
    for f in ["README.md", "GLOSSARY.md", "AGENTS.md", "workspace-v1.2.0.toml"] {
        files.push(root.join(f));
    }
    files.sort();
    files
}

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn mentions(text: &str, term: &str, word: bool) -> usize {
    let bytes = text.as_bytes();
    text.match_indices(term)
        .filter(|(at, _)| {
            !word
                || ((*at == 0 || !is_word(bytes[at - 1]))
                    && bytes.get(at + term.len()).is_none_or(|&b| !is_word(b)))
        })
        .count()
}

fn excepted(file: &str, term: &str) -> bool {
    EXCEPTIONS.iter().any(|(f, t, _)| *f == file && (*t == "*" || *t == term))
}

#[test]
fn no_expanded_content_names_remain() {
    let root = root();
    let mut found = Vec::new();
    let mut used = vec![false; EXCEPTIONS.len()];
    for path in scanned_files(&root) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue; // not text
        };
        let file = rel(&root, &path);
        let mut text = text.to_lowercase();
        for phrase in ALLOWED_PHRASES {
            text = text.replace(phrase, "");
        }
        for &(term, word) in TERMS {
            if mentions(&text, term, word) == 0 {
                continue;
            }
            if excepted(&file, term) {
                for (i, (f, t, _)) in EXCEPTIONS.iter().enumerate() {
                    if *f == file && (*t == "*" || *t == term) {
                        used[i] = true;
                    }
                }
            } else {
                found.push(format!("{file}: {term}"));
            }
        }
    }
    assert!(found.is_empty(), "expanded-content names remain:\n{}", found.join("\n"));
    let stale: Vec<_> = EXCEPTIONS
        .iter()
        .zip(&used)
        .filter(|(_, used)| !**used)
        .map(|((f, t, _), _)| format!("{f}: {t}"))
        .collect();
    assert!(stale.is_empty(), "exceptions that no longer match:\n{}", stale.join("\n"));
}

#[test]
fn no_expanded_content_files_remain() {
    let root = root();
    assert!(!root.join("art").exists(), "the art pack folder is back");
    let images: Vec<_> = scanned_files(&root)
        .into_iter()
        .map(|p| rel(&root, &p))
        .filter(|r| {
            let r = r.to_lowercase();
            r.ends_with(".png") || r.ends_with(".ogg") || r.ends_with(".wav")
        })
        .collect();
    assert!(images.is_empty(), "asset files remain: {images:?}");
}

/// The game library: the game program, its renderer and its sound.
const LIBRARY_SOURCES: &[&str] = &["crates/sf-engine/src", "crates/sf-video/src", "crates/sf-audio/src"];

/// What would make the game library reach the OS: files, the network, the
/// environment, processes, threads, clocks and the console.
const OS_CODE: &[&str] = &[
    "std::fs", "std::net", "std::env", "std::process", "std::thread", "std::time", "std::io",
    "std::path", "File::", "println!", "eprintln!", "print!(", "eprint!(", "dbg!(",
];

#[test]
fn the_game_library_has_no_file_or_os_code() {
    let root = root();
    let mut found = Vec::new();
    for dir in LIBRARY_SOURCES {
        let mut files = Vec::new();
        walk(&root, &root.join(dir), &mut files);
        for path in files {
            let text = std::fs::read_to_string(&path).unwrap();
            for (n, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                for needle in OS_CODE {
                    if code.contains(needle) {
                        found.push(format!("{}:{}: {needle}", rel(&root, &path), n + 1));
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "OS or I/O code in the game library:\n{}", found.join("\n"));
    // And none of the tooling crates as a dependency.
    for krate in ["sf-engine", "sf-video", "sf-audio"] {
        let manifest = std::fs::read_to_string(root.join(format!("crates/{krate}/Cargo.toml"))).unwrap();
        let deps = manifest.split("[dependencies]").nth(1).unwrap_or("");
        let deps = deps.split("\n[").next().unwrap_or("");
        for tool in ["sf-scenario", "sf-compare", "clap"] {
            assert!(!deps.contains(tool), "{krate} depends on {tool}");
        }
    }
}

#[test]
fn every_optional_fix_is_off_by_default() {
    assert_eq!(MatchConfig::default(), MatchConfig::faithful());
    let toml = MatchConfig::default().to_toml();
    // The SF1+ rules follow the fixes. They are not fixes of the 1987 game:
    // they act on a fighter seated in a style alone, and by default are
    // Faithful 1987's, which keeps the 1987 damage.
    let (fixes, sf1plus) = toml.split_once("[sf1plus]\n").expect("the SF1+ rules' section");
    let switches: Vec<&str> = fixes.lines().filter(|l| l.ends_with("= true") || l.ends_with("= false")).collect();
    assert_eq!(switches.len(), 19, "the optional fixes' switches:\n{toml}");
    let on: Vec<&&str> = switches.iter().filter(|l| l.ends_with("= true")).collect();
    assert!(on.is_empty(), "fixes on by default: {on:?}");
    let kept: Vec<&str> = sf1plus.lines().filter(|l| l.ends_with("= true")).collect();
    assert_eq!(kept, ["classic_1987_special_damage = true"], "the SF1+ rules Faithful 1987 sets:\n{toml}");
}
