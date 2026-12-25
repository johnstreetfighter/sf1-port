//! The writes MAME's music CPU made in the four service sound tests, which
//! play all the game's tunes and effects: this project's YM2151 against
//! ymfm's, both outputs. Skipped where the recordings are absent.

use std::path::Path;

use sf_audio::ym2151::CLOCK;
use sf_audio_check::read_taps;
use sf_ym2151_diff::Pair;

fn plays_the_same(recording: &str, music: bool) {
    let captures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/reference/local/captures");
    let taps = captures.join(recording).join("audio_taps.tsv");
    if !taps.exists() {
        println!("skipping: no {recording}");
        return;
    }
    let writes = read_taps(&taps).unwrap().opm;
    let mut pair = Pair::new();
    let mut heard = [0u64; 2];
    for &(time, port, data) in &writes {
        let clock = (time * f64::from(CLOCK)).round() as u64;
        while pair.clock() <= clock {
            let sample = pair.sample().unwrap();
            for side in 0..2 {
                heard[side] += u64::from(sample[side] != 0);
            }
        }
        pair.write_port(clock, port, data).unwrap();
    }
    println!(
        "{} writes, {} samples, heard {heard:?}",
        writes.len(),
        pair.ours.samples()
    );
    assert!(!music || heard.iter().all(|&side| side > pair.ours.samples() / 10));
}

#[test]
fn sound_test_01_plays_the_same() {
    plays_the_same("sound-test-01-audio-a", true);
}

#[test]
fn sound_test_02_plays_the_same() {
    plays_the_same("sound-test-02-audio-a", true);
}

#[test]
fn sound_test_03_plays_the_same() {
    plays_the_same("sound-test-03-audio-a", true);
}

/// The voices, which the YM2151 has no part in.
#[test]
fn sound_test_04_plays_the_same() {
    plays_the_same("sound-test-04-audio-a", false);
}
