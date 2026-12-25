//! The `--lifted` run's game and sound, headless (DF6, #448): the 1987 game
//! on the lifted engine steps from reset to the title screen through the
//! host's inputs, its picture is the lifted engine's own, coins and Start
//! begin a game, and the lifted sound library plays its sound. They need
//! the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::power_on::PowerOnMachine;
use sf_engine::front::FrameInputs;
use sf_host::lifted::{self, LiftedGame, SoundRoms};
use sf_host::lifted_sound::GameSound;

const ROMS: &str = "../../tools/reference/local/roms/sf";

/// The lifted engine reaches the title by this frame (the MAME reference
/// shows it from frame 1647).
const TITLE: u32 = 1700;

fn load() -> Option<(LiftedGame, SoundRoms)> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(lifted::load(Path::new(ROMS)).expect("the local ROM set loads"))
}

fn colours(argb: &[u32]) -> usize {
    let mut seen: Vec<u32> = argb.to_vec();
    seen.sort_unstable();
    seen.dedup();
    seen.len()
}

#[test]
fn the_lifted_game_steps_from_reset_to_the_title_and_draws_the_engines_own_frame() {
    let Some((mut game, _)) = load() else { return };
    let mut bare = PowerOnMachine::new(game.assets().maincpu.clone());
    assert!(game.picture().argb.iter().all(|&p| p == 0xff00_0000), "power-on is black");
    for _ in 0..TITLE {
        game.step(&FrameInputs::default());
        bare.step();
    }
    assert_eq!(game.frame(), TITLE);
    let picture = game.picture();
    assert_eq!(picture.argb.len(), sf_video::render::WIDTH * sf_video::render::HEIGHT);
    let own = lifted_video::render::render_frame(game.assets(), &bare.scene());
    assert!(picture.argb == own.argb, "the host's frame is the lifted engine's, pixel for pixel");
    assert_eq!(game.machine().gameplay_hash(), bare.gameplay_hash());
    let n = colours(&picture.argb);
    assert!(n > 8, "the title screen has {n} colours");
}

#[test]
fn a_coin_and_start_through_the_hosts_inputs_begin_a_game() {
    let Some((mut played, _)) = load() else { return };
    let (mut idle, _) = load().expect("loaded once");
    for f in 1..=TITLE + 300 {
        let mut inputs = FrameInputs::default();
        // Coin 1 for six frames, then Start 1 for six, as a player taps them.
        inputs.cabinet[0] = (TITLE..TITLE + 6).contains(&f);
        inputs.cabinet[2] = (TITLE + 60..TITLE + 66).contains(&f);
        played.step(&inputs);
        idle.step(&FrameInputs::default());
    }
    assert_ne!(played.machine().gameplay_hash(), idle.machine().gameplay_hash(), "the game began");
    assert!(played.picture().argb != idle.picture().argb, "and the picture shows it");
}

#[test]
fn the_lifted_sound_library_plays_the_games_sound() {
    let Some((mut game, roms)) = load() else { return };
    let mut sound = GameSound::power_on(roms.audio2, roms.audiocpu);
    let rate = 48_000.0;
    let (mut t, mut loudest) = (0.0f64, 0.0f32);
    for _ in 0..TITLE {
        sound.push(game.step(&FrameInputs::default()));
        let known = sound.known_until() - 0.01;
        if !sound.wait_ready(known) {
            continue;
        }
        while t + 1.0 / rate <= known {
            t += 1.0 / rate;
            let [l, r] = sound.sample_at(t);
            assert!(l.abs() <= 1.0 && r.abs() <= 1.0);
            loudest = loudest.max(l.abs()).max(r.abs());
        }
    }
    assert!(t > f64::from(TITLE) / 60.0 - 0.5, "the output kept up with the game: {t:.2} s");
    assert!(loudest > 0.01, "the attract has sound (loudest sample {loudest})");
}
