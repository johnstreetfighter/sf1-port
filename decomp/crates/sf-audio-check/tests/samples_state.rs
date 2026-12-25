//! The ADPCM program's state, through the RAM projection,
//! matches MAME's at the start of every recorded interrupt of the four
//! service sound-test runs, and a fault in the translation's state is
//! caught at its interrupt.

use std::path::Path;

use sf_audio_check::{compare_projection, latch_timeline, read_samples_state, read_taps};

const CAPTURES: &str = "../../tools/reference/local/captures";
const ROMS: &str = "../../tools/reference/local/roms/sf";
const RUNS: [&str; 4] = [
    "sound-test-01",
    "sound-test-02",
    "sound-test-03",
    "sound-test-04",
];

fn capture(run: &str, take: &str) -> std::path::PathBuf {
    Path::new(CAPTURES).join(format!("{run}-audio-{take}"))
}

/// The ROM set and every run's state recording, or None (with the reason).
fn present() -> Option<Vec<u8>> {
    let missing: Vec<String> = RUNS
        .iter()
        .flat_map(|r| ["a", "b"].map(|t| capture(r, t).join("samples_state.tsv")))
        .filter(|p| !p.is_file())
        .map(|p| p.display().to_string())
        .collect();
    if !Path::new(ROMS).is_dir() || !missing.is_empty() {
        eprintln!(
            "skipping: the ROM set or a samples-state recording is not present ({missing:?})"
        );
        return None;
    }
    Some(
        sf_romset::load(Path::new(ROMS))
            .expect("the ROM set loads")
            .audio2,
    )
}

#[test]
fn the_two_recordings_of_each_run_agree() {
    if present().is_none() {
        return;
    }
    for run in RUNS {
        let a = std::fs::read(capture(run, "a").join("samples_state.tsv")).unwrap();
        let b = std::fs::read(capture(run, "b").join("samples_state.tsv")).unwrap();
        assert!(a == b, "{run}: the two samples-state recordings differ");
    }
}

#[test]
fn the_samples_cpu_state_matches_through_the_projection() {
    let Some(audio2) = present() else { return };
    for run in RUNS {
        let dir = capture(run, "a");
        let log = read_taps(&dir.join("audio_taps.tsv")).unwrap();
        let rows = read_samples_state(&dir.join("samples_state.tsv"), &log.writes).unwrap();
        assert!(rows.len() > 100_000, "{run}: only {} rows", rows.len());
        let count = compare_projection(audio2.clone(), latch_timeline(&log, None), &rows)
            .unwrap_or_else(|e| panic!("{run}: {e}"));
        assert_eq!(count, rows.len());
        let channels: std::collections::BTreeSet<u8> =
            rows.iter().map(|(_, _, p)| p.machine.main.e & 1).collect();
        assert_eq!(
            channels.len(),
            2,
            "{run}: the rows cover both channels' sets"
        );
        println!("{run}: {count} interrupts match");
    }
}

/// A reference state changed in one register fails at that row, naming it.
#[test]
fn an_altered_state_fails_at_its_interrupt() {
    let Some(audio2) = present() else { return };
    let dir = capture("sound-test-04", "a");
    let log = read_taps(&dir.join("audio_taps.tsv")).unwrap();
    let mut rows = read_samples_state(&dir.join("samples_state.tsv"), &log.writes).unwrap();
    let at = rows.len() / 2;
    rows[at].2.machine.alt.h ^= 0x01;
    rows.truncate(at + 10);
    let err = compare_projection(audio2, latch_timeline(&log, None), &rows)
        .expect_err("the altered row must differ");
    println!("{err}");
    let tick = rows[at].0;
    assert!(
        err.contains(&format!("start of interrupt {tick} ")),
        "{err}"
    );
    assert!(err.contains("H' "), "{err}");
}
