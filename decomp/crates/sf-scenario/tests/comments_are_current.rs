//! The source says what is here: no source file or test names a ticket, a
//! label of sf1-port's plan, or a document this repository does not have.
//! Git's history has the tickets.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

/// Every file under `dir` with this extension, but for build output and
/// local reference data.
fn files(dir: &Path, extension: &str, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            if !name.starts_with('.') && name != "target" && name != "local" {
                files(&path, extension, found);
            }
        } else if path.extension().is_some_and(|e| e == extension) {
            found.push(path);
        }
    }
}

/// The document names (`name.md`) in a line.
fn documents(line: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for (end, _) in line.match_indices(".md") {
        if line[end + 3..].starts_with(|c: char| c.is_ascii_alphanumeric()) {
            continue;
        }
        let start = line[..end]
            .rfind(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_'))
            .map_or(0, |at| at + 1);
        if start < end {
            found.push(&line[start..end + 3]);
        }
    }
    found
}

/// A `#12` that is a ticket's: not a 68000 immediate (`move.w #2`), a trap's
/// number, "chip #0" and "match #1", or a format's `{:#06x}`.
fn names_a_ticket(line: &str) -> bool {
    line.match_indices('#').any(|(at, _)| {
        let number = line[at + 1..].starts_with(|c: char| c.is_ascii_digit());
        let before = line[..at].trim_end().to_ascii_lowercase();
        let operand = [
            ".b", ".w", ".l", "move", "trap", "match", "msm5205", "/", ":",
        ];
        // An immediate that wrapped onto its own comment line.
        let operand = operand.iter().any(|o| before.ends_with(o)) || line[at..].contains(",(");
        number && !operand
    })
}

/// sf1-port's plan labelled its tickets F1 to F77 (and others), its checks
/// C-REF and the like. F1 to F12 alone may be the keyboard's.
fn names_a_label(line: &str) -> bool {
    if ["C-REF", "C-NAT", "C-NEG", "C-STOP"]
        .iter()
        .any(|l| line.contains(l))
    {
        return true;
    }
    line.split(|c: char| !c.is_ascii_alphanumeric())
        .any(|word| {
            ["SP", "FE", "NP", "F"].iter().any(|label| {
                word.strip_prefix(label).is_some_and(|n| {
                    (1..=2).contains(&n.len())
                        && n.parse::<u32>()
                            .is_ok_and(|n| *label != "F" || (n > 12 && n != 32 && n != 64))
                })
            })
        })
}

#[test]
fn the_source_names_only_what_is_here() {
    let root = root();
    let mut have = Vec::new();
    files(&root, "md", &mut have);
    let have: BTreeSet<String> = have
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    let mut sources = Vec::new();
    files(&root.join("crates"), "rs", &mut sources);
    assert!(
        sources.len() > 100 && have.contains("lift-plan.md"),
        "the scan sees the repository"
    );

    let mut wrong = Vec::new();
    for path in sources
        .iter()
        .filter(|p| !p.ends_with("tests/comments_are_current.rs"))
    {
        let text = std::fs::read_to_string(path).unwrap();
        for (i, line) in text.lines().enumerate() {
            let ticket = line.to_ascii_lowercase().contains("ticket");
            let missing = documents(line).iter().any(|d| !have.contains(*d));
            if ticket || missing || names_a_ticket(line) || names_a_label(line) {
                let path = path.strip_prefix(&root).unwrap().display().to_string();
                wrong.push(format!("{path}:{}: {}", i + 1, line.trim()));
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} lines:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

#[test]
fn the_scan_tells_a_ticket_from_an_operand() {
    assert!(names_a_ticket("// (#22)") && names_a_ticket("// see #146, and"));
    assert!(!names_a_ticket("// addq.w #2,D0") && !names_a_ticket("// trap #3"));
    assert!(!names_a_ticket("format!(\"{pc:#06x}\")"));
    assert!(names_a_label("// F62's rule") && names_a_label("// `C-REF`: two runs"));
    assert!(!names_a_label("F11, F12, f32, SampleFormat::F32"));
    assert_eq!(
        documents("docs/reference/a-b.md, and `ai.md`"),
        ["a-b.md", "ai.md"]
    );
}

/// The comments of a source text, each run of comment lines as one line.
fn comments(text: &str) -> Vec<String> {
    let mut found = vec![String::new()];
    for line in text.lines() {
        match line.trim_start().strip_prefix("//") {
            Some(comment) => {
                let words = comment.trim_start_matches(['/', '!']).trim();
                let last = found.last_mut().unwrap();
                last.push_str(words);
                last.push(' ');
            }
            None => found.push(String::new()),
        }
    }
    found.retain(|comment| !comment.is_empty());
    found
}

/// Each quirk on the optional fixes' page is one the engine keeps on
/// purpose, and says so where it happens, with the fix's name.
#[test]
fn every_optional_fix_is_named_where_its_quirk_is_kept() {
    let root = root();
    let page = std::fs::read_to_string(root.join("docs/optional-fixes.md")).unwrap();
    let fixes: Vec<&str> = page
        .lines()
        .filter_map(|line| line.strip_prefix("### `")?.strip_suffix('`'))
        .collect();
    assert_eq!(fixes.len(), 13);
    let mut sources = Vec::new();
    files(&root.join("crates/sf-engine/src"), "rs", &mut sources);
    let kept: Vec<String> = sources
        .iter()
        .flat_map(|path| comments(&std::fs::read_to_string(path).unwrap()))
        .filter(|comment| comment.to_ascii_lowercase().contains("kept deliberately"))
        .collect();
    for fix in fixes {
        let name = format!("`{fix}`");
        assert!(
            kept.iter().any(|comment| comment.contains(&name)),
            "no quirk is marked as kept with the fix {name}"
        );
    }
}
