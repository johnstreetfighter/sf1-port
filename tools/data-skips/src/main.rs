//! Counts the tests that a nextest run skipped because data was missing.
//!
//! A test that needs the ROM set or a MAME recording prints a line starting
//! `skipping:` and returns, so nextest counts it as a pass. A pass on a
//! machine without the data proves nothing, so this reads the run's JUnit
//! files (`target/nextest/{default,serial}/junit.xml`, written with each
//! passing test's output, as `.config/nextest.toml` sets) and says how many
//! tests did that (DF4, #446).
//!
//! `cargo data-skips` prints the count after `cargo suite-parallel` and
//! `cargo suite-serial`, by package. `--list` names each test and its
//! reason. `--deny` exits with 1 if any test skipped, which makes a skip a
//! failure.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// One test that printed a skip line.
#[derive(Debug, PartialEq)]
struct Skip {
    /// nextest's class name: `package::binary`.
    class: String,
    name: String,
    /// The first skip line, without `skipping:`.
    reason: String,
}

/// The tests in a JUnit file, and the ones among them that skipped.
#[derive(Debug, Default, PartialEq)]
struct Report {
    tests: usize,
    skips: Vec<Skip>,
}

const MARK: &str = "skipping:";

fn attribute(tag: &str, key: &str) -> String {
    let start = format!(" {key}=\"");
    let tag = format!(" {tag}");
    let Some(at) = tag.find(&start) else { return String::new() };
    let rest = &tag[at + start.len()..];
    unescape(&rest[..rest.find('"').unwrap_or(rest.len())])
}

fn unescape(value: &str) -> String {
    value
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// The first skip line in a test's output: one that starts with
/// `skipping:` at the start of a line or right after the output's tag.
fn skip_reason(body: &str) -> Option<String> {
    let mut from = 0;
    while let Some(found) = body[from..].find(MARK) {
        let at = from + found;
        let before = body[..at].trim_end_matches([' ', '\t']);
        if before.ends_with('\n') || before.ends_with("<system-out>") || before.ends_with("<system-err>") {
            let rest = &body[at + MARK.len()..];
            let end = rest.find(['\n', '\r', '<']).unwrap_or(rest.len());
            return Some(unescape(rest[..end].trim()));
        }
        from = at + MARK.len();
    }
    None
}

fn read(junit: &str) -> Report {
    let mut report = Report::default();
    for case in junit.split("<testcase ").skip(1) {
        let case = &case[..case.find("</testsuite>").unwrap_or(case.len())];
        let tag = &case[..case.find('>').unwrap_or(case.len())];
        report.tests += 1;
        let body = &case[tag.len()..];
        if let Some(reason) = skip_reason(body) {
            report.skips.push(Skip {
                class: attribute(tag, "classname"),
                name: attribute(tag, "name"),
                reason,
            });
        }
    }
    report
}

fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target"),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let list = args.iter().any(|a| a == "--list");
    let deny = args.iter().any(|a| a == "--deny");
    if let Some(other) = args.iter().find(|a| *a != "--list" && *a != "--deny") {
        eprintln!("unknown argument {other}; use --list, --deny or neither");
        return ExitCode::from(2);
    }
    let mut skipped = 0;
    let mut read_any = false;
    let mut uncounted = false;
    for pass in ["default", "serial"] {
        let path = target_dir().join("nextest").join(pass).join("junit.xml");
        let Ok(junit) = std::fs::read_to_string(&path) else {
            println!("{pass}: no run ({} is not there)", path.display());
            continue;
        };
        read_any = true;
        let stamp = junit
            .find("<testsuites ")
            .map(|at| attribute(&junit[at..at + junit[at..].find('>').unwrap_or(0)], "timestamp"))
            .unwrap_or_default();
        let report = read(&junit);
        if !junit.contains("<system-out>") && !junit.contains("<system-err>") && report.tests > 0 {
            println!("{pass} (run {stamp}): cannot count: the run kept no output of passing tests (store-success-output, .config/nextest.toml)");
            uncounted = true;
            continue;
        }
        println!(
            "{pass} (run {stamp}): {} of {} tests skipped for missing data",
            report.skips.len(),
            report.tests
        );
        let mut by_package: BTreeMap<&str, usize> = BTreeMap::new();
        for skip in &report.skips {
            let package = skip.class.split("::").next().unwrap_or("");
            *by_package.entry(package).or_default() += 1;
        }
        for (package, count) in &by_package {
            println!("  {package}: {count}");
        }
        if list {
            for skip in &report.skips {
                println!("    {} {}: {}", skip.class, skip.name, skip.reason);
            }
        }
        skipped += report.skips.len();
    }
    if deny && !read_any {
        println!("--deny: no run to check");
        return ExitCode::FAILURE;
    }
    if deny && uncounted {
        println!("--deny: a run could not be counted");
        return ExitCode::FAILURE;
    }
    if deny && skipped > 0 {
        println!("--deny: {skipped} tests skipped for missing data");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUN: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites name="nextest-run" tests="4" timestamp="2026-12-25T08:38:57.009-05:00">
<testsuite name="lifted-video::render" tests="2">
<testcase name="draws_a_frame" classname="lifted-video::render" time="0.01"><system-out></system-out><system-err>skipping: local reference capture not present
</system-err></testcase>
<testcase name="decodes" classname="lifted-video::render" time="0.01"><system-out></system-out><system-err></system-err></testcase>
</testsuite>
<testsuite name="sf-engine::notes" tests="2">
<testcase name="says_the_word" classname="sf-engine::notes" time="0.01"><system-out>a note on skipping: not one
</system-out><system-err></system-err></testcase>
<testcase name="late_skip" classname="sf-engine::notes" time="0.01"><system-out>loaded the program
  skipping: no ROM set in &lt;roms&gt;
</system-out></testcase>
</testsuite>
</testsuites>"#;

    #[test]
    fn a_test_that_printed_a_skip_line_is_counted() {
        let report = read(RUN);
        assert_eq!(report.tests, 4);
        assert_eq!(
            report.skips,
            [
                Skip {
                    class: "lifted-video::render".into(),
                    name: "draws_a_frame".into(),
                    reason: "local reference capture not present".into(),
                },
                Skip {
                    class: "sf-engine::notes".into(),
                    name: "late_skip".into(),
                    reason: "no ROM set in <roms>".into(),
                },
            ]
        );
    }

    #[test]
    fn the_word_inside_a_line_is_not_a_skip() {
        assert_eq!(skip_reason("<system-out>a note on skipping: not one\n"), None);
        assert_eq!(skip_reason("<system-err>skipping: here"), Some("here".into()));
    }

    #[test]
    fn a_run_with_no_tests_skips_none() {
        assert_eq!(read("<testsuites></testsuites>"), Report::default());
    }
}
