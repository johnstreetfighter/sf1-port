//! The runner's game, sound and command line, without a window. Tests that
//! need the ROM set skip when `tools/reference/local/roms/sf` is absent.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::process::Command;

use sf_audio::live::{LatchFeed, LatchFrame, LiveMusic};
use sf_audio::ym2151;
use sf_audio::{LatchTimeline, FRAME_HZ};
use sf_audio_check::run_music_from_power_on;
use sf_engine::config::MatchConfig;
use sf_runner::controls::{Inputs, COIN, START};
use sf_audio::music::RunsOff;
use sf_runner::game::{load_roms, Game, SoundRoms};
use sf_runner::sound::GameSound;

fn rom_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/reference/local/roms/sf")
}

fn roms() -> Option<(Game, SoundRoms)> {
    let dir = rom_dir();
    if !dir.is_dir() {
        eprintln!("skipping: no ROM set at {}", dir.display());
        return None;
    }
    Some(load_roms(&dir, MatchConfig::faithful()).expect("the local ROM set loads"))
}

/// Power on, insert a coin and press start (the country select follows):
/// the frames' latch writes through `last`.
fn coin_and_start(game: &mut Game, last: u32) -> Vec<LatchFrame> {
    let mut frames = Vec::new();
    while game.frame() < last {
        let f = game.frame() + 1;
        let mut inputs = Inputs::default();
        inputs.players[0][COIN] = (1700..1706).contains(&f);
        inputs.players[0][START] = (1760..1766).contains(&f);
        frames.push(game.step(&inputs));
    }
    frames
}

/// A feed handing over frames from a list, keeping the output (the test's
/// stand-in for the runner's music thread and channel).
struct ListFeed {
    frames: VecDeque<LatchFrame>,
    left: Vec<f32>,
    right: Vec<f32>,
    first: Option<u64>,
}

impl LatchFeed for ListFeed {
    fn flush(&mut self, first: u64, left: &mut Vec<f32>, right: &mut Vec<f32>) {
        self.first.get_or_insert(first);
        assert_eq!(first, self.first.unwrap() + self.left.len() as u64, "samples handed over in order");
        self.left.append(left);
        self.right.append(right);
    }
    fn next(&mut self) -> Option<LatchFrame> {
        self.frames.pop_front()
    }
}

/// A feed that shares its output with the test through a pointer it owns.
struct SharedFeed(std::rc::Rc<std::cell::RefCell<ListFeed>>);

impl LatchFeed for SharedFeed {
    fn flush(&mut self, first: u64, left: &mut Vec<f32>, right: &mut Vec<f32>) {
        self.0.borrow_mut().flush(first, left, right);
    }
    fn next(&mut self) -> Option<LatchFrame> {
        self.0.borrow_mut().next()
    }
}

fn batch_timeline(frames: &[LatchFrame]) -> LatchTimeline {
    let mut latch = LatchTimeline::default();
    for f in frames {
        for &(value, cycles) in &f.writes {
            latch.push_frame(f.frame, value, cycles, f.latency);
        }
    }
    latch
}

#[test]
fn the_live_music_cpu_matches_the_batch_run_sample_for_sample() {
    let Some((mut game, roms)) = roms() else { return };
    let last = 2400;
    let frames = coin_and_start(&mut game, last);
    let count = ((last as f64 - 1.0) / FRAME_HZ as f64 * ym2151::RATE as f64) as u64;
    let batch = run_music_from_power_on(roms.audiocpu.clone(), batch_timeline(&frames), count);
    let loud = batch.left.iter().filter(|v| v.abs() > 0.01).count();
    assert!(loud > ym2151::RATE as usize, "the run plays music ({loud} loud samples)");

    let feed = std::rc::Rc::new(std::cell::RefCell::new(ListFeed {
        frames: frames.into(),
        left: Vec::new(),
        right: Vec::new(),
        first: None,
    }));
    let mut live = LiveMusic::power_on(roms.audiocpu, 1, Box::new(SharedFeed(feed.clone())));
    // In uneven steps, as a live player asks for output.
    let end = (count as f64 / ym2151::RATE as f64 * ym2151::CLOCK as f64) as u64;
    let mut t = 0;
    let mut k = 0u64;
    while t < end {
        k += 1;
        t = (t + 9_000 + (k * 7_919) % 40_000).min(end);
        live.run_to(t);
    }
    assert!(live.ran_off().is_empty(), "the music ran off its program: {:?}", live.ran_off());
    let feed = feed.borrow();
    assert_eq!(feed.first, Some(0));
    let n = (count as usize).min(feed.left.len());
    assert!(n + 2 >= count as usize, "the live run covers the batch run ({n} of {count})");
    let first_difference = (0..n).find(|&i| feed.left[i] != batch.left[i]);
    assert_eq!(first_difference, None, "the first sample that differs");
}

#[test]
fn the_runners_sound_thread_matches_the_batch_run() {
    let Some((mut game, roms)) = roms() else { return };
    let last = 2400;
    let frames = coin_and_start(&mut game, last);
    let count = ((last as f64 - 1.0) / FRAME_HZ as f64 * ym2151::RATE as f64) as u64;
    let batch = run_music_from_power_on(roms.audiocpu.clone(), batch_timeline(&frames), count);

    let mut sound = GameSound::power_on(roms.audio2, roms.audiocpu);
    for f in frames {
        sound.push(f);
    }
    let t = (count as f64 - 4.0) / ym2151::RATE as f64;
    assert!(sound.wait_ready(t), "the sound is ready through the last frame pushed");
    let (base, left, right) = sound.ym_samples();
    assert_eq!(base, 0, "nothing was played, so nothing was dropped");
    let n = (count as usize - 4).min(left.len());
    let first_difference = (0..n).find(|&i| left[i] != batch.left[i]);
    assert_eq!(first_difference, None, "the first sample that differs");
    assert!(right.iter().any(|v| v.abs() > 0.01), "the right channel plays too");
    assert!(sound.newly_ran_off().is_empty());
    // The mix is audible over the run.
    let mut loud = 0;
    let mut s = 0.0;
    while s < t {
        let [l, r] = sound.sample_at(s);
        loud += usize::from(l.abs() > 0.01 || r.abs() > 0.01);
        s += 1.0 / 48_000.0;
    }
    assert!(loud > 48_000, "the mix is audible ({loud} loud samples)");
}

#[test]
fn the_runners_game_draws_the_title_and_counts_frames() {
    let Some((mut game, _)) = roms() else { return };
    let black = game.picture().argb.iter().all(|&p| p & 0x00ff_ffff == 0);
    assert!(black, "power-on is black");
    for _ in 0..1700 {
        game.step(&Inputs::default());
    }
    assert_eq!(game.frame(), 1700);
    let colours: std::collections::HashSet<u32> = game.picture().argb.iter().copied().collect();
    assert!(colours.len() > 8, "the attract draws a picture ({} colours)", colours.len());
}

#[test]
fn the_default_keys_insert_a_coin_and_start_a_game() {
    let Some((mut idle, _)) = roms() else { return };
    let Some((mut played, _)) = roms() else { return };
    let bindings = sf_runner::config::Config::defaults(Path::new(".")).bindings;
    let press = |key| -> std::collections::HashSet<_> { [key].into_iter().collect() };
    use winit::keyboard::KeyCode;
    for f in 1..=1900u32 {
        let keys = match f {
            1700..=1705 => press(KeyCode::Digit5),
            1760..=1765 => press(KeyCode::Digit1),
            _ => Default::default(),
        };
        played.step(&bindings.inputs(&keys, &[]));
        idle.step(&Inputs::default());
        if f == 1759 {
            assert_ne!(played.picture().argb, idle.picture().argb, "the coin shows a credit");
        }
    }
    assert_ne!(played.machine().gameplay_hash(), idle.machine().gameplay_hash(), "the start key started a game");
}

#[test]
fn a_missing_rom_set_is_a_clear_message() {
    let Err(e) = load_roms(Path::new("no/such/folder"), MatchConfig::faithful()) else { panic!("loaded nothing") };
    assert!(e.contains("no/such/folder") && e.contains("the folder does not exist"), "{e}");
    let empty = std::env::temp_dir().join(format!("sf-runner-empty-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    let Err(e) = load_roms(&empty, MatchConfig::faithful()) else { panic!("loaded an empty folder") };
    std::fs::remove_dir_all(&empty).unwrap();
    assert!(e.contains("is missing") && e.contains("US set 1"), "{e}");
}

/// The binary with a fresh config folder: (exit code, stdout, stderr).
fn run_runner(args: &[&str], folder: &Path) -> (Option<i32>, String, String) {
    let config = folder.join("sf-runner.toml");
    let out = Command::new(env!("CARGO_BIN_EXE_sf-runner"))
        .arg("--config")
        .arg(&config)
        .args(args)
        .output()
        .expect("run sf-runner");
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn the_start_check_writes_the_defaults_and_reports_a_missing_rom_set() {
    let folder = std::env::temp_dir().join(format!("sf-runner-check-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (code, _, err) = run_runner(&["--check"], &folder);
    let written = std::fs::read_to_string(folder.join("sf-runner.toml"));
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("wrote the default settings"), "{err}");
    assert!(err.contains("cannot be used") && err.contains("--roms"), "{err}");
    assert_eq!(written.unwrap(), sf_runner::config::DEFAULT_TEXT);
    // A second start reads the file it wrote.
    let (code, _, err) = run_runner(&["--check"], &folder);
    assert_eq!(code, Some(2));
    assert!(!err.contains("wrote the default settings"), "{err}");
    // A config error names the line's control.
    let bad = sf_runner::config::DEFAULT_TEXT.replace("up = [\"KeyW\"]", "up = [\"W\"]");
    std::fs::write(folder.join("sf-runner.toml"), bad).unwrap();
    let (code, _, err) = run_runner(&["--check"], &folder);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("[keyboard.p1] up: unknown key \"W\""), "{err}");
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn the_start_check_passes_with_the_rom_set() {
    let dir = rom_dir();
    if !dir.is_dir() {
        eprintln!("skipping: no ROM set at {}", dir.display());
        return;
    }
    let folder = std::env::temp_dir().join(format!("sf-runner-good-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let (code, out, err) = run_runner(&["--check", "--roms", dir.to_str().unwrap()], &folder);
    std::fs::remove_dir_all(&folder).unwrap();
    assert_eq!(code, Some(0), "{err}");
    assert!(out.contains("are good"), "{out}");
}

#[test]
fn fixes_are_switched_on_in_the_config_file_or_with_the_fix_flag() {
    let folder = std::env::temp_dir().join(format!("sf-runner-fixes-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("sf-runner.toml");
    // All off by default: no line about fixes.
    let (code, _, err) = run_runner(&["--check"], &folder);
    assert_eq!(code, Some(2), "{err}");
    assert!(!err.contains("optional fixes"), "{err}");
    // The flag switches one on, with a setting.
    let (code, _, err) = run_runner(
        &["--check", "--fix", "fair_cpu_and_sagat_scaling", "--fix", "cpu_reaction_delay=12"],
        &folder,
    );
    assert_eq!(code, Some(2), "{err}");
    assert!(err.contains("optional fixes on: fair_cpu_and_sagat_scaling (cpu_reaction_delay 12)"), "{err}");
    // The config file switches one on; the flag can switch it off again.
    let on = sf_runner::config::DEFAULT_TEXT.replace("balanced_roster = false", "balanced_roster = true");
    std::fs::write(&file, on).unwrap();
    let (_, _, err) = run_runner(&["--check"], &folder);
    assert!(err.contains("optional fixes on: balanced_roster\n"), "{err}");
    let (_, _, err) = run_runner(&["--check", "--fix", "balanced_roster=false"], &folder);
    assert!(!err.contains("optional fixes"), "{err}");
    // Mistakes are config errors.
    std::fs::write(&file, sf_runner::config::DEFAULT_TEXT).unwrap();
    let (code, _, err) = run_runner(&["--check", "--fix", "chip_death"], &folder);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("chip_death works only with balanced_roster on"), "{err}");
    let (code, _, err) = run_runner(&["--check", "--fix", "turbo"], &folder);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("unknown fix \"turbo\""), "{err}");
    let bad = sf_runner::config::DEFAULT_TEXT.replace("cpu_reaction_delay = 8", "cpu_reaction_delay = 99");
    std::fs::write(&file, bad).unwrap();
    let (code, _, err) = run_runner(&["--check"], &folder);
    assert_eq!(code, Some(1), "{err}");
    assert!(err.contains("[fixes] cpu_reaction_delay must be in 0..=30"), "{err}");
    std::fs::remove_dir_all(&folder).unwrap();
}

/// The fixes reach the game: the machine plays with them, and all off is
/// the faithful game frame for frame.
#[test]
fn the_game_plays_with_the_fixes_it_was_given() {
    let dir = rom_dir();
    if !dir.is_dir() {
        eprintln!("skipping: no ROM set at {}", dir.display());
        return;
    }
    let mut fixes = MatchConfig::faithful();
    sf_runner::fixes::set(&mut fixes, "real_second_timer_and_draws", "true").unwrap();
    let (game, _) = load_roms(&dir, fixes).unwrap();
    assert_eq!(*game.machine().match_config(), fixes);
    let (mut faithful, _) = load_roms(&dir, MatchConfig::faithful()).unwrap();
    let mut reference = sf_engine::power_on::PowerOnMachine::new(
        sf_romset::load(&dir).unwrap().assets.maincpu,
    );
    for _ in 0..600 {
        faithful.step(&Inputs::default());
        reference.step();
    }
    assert_eq!(faithful.machine().gameplay_hash(), reference.gameplay_hash());
}

/// A command past the table's end, which the game never sends, takes the
/// music program off its code: the runner's sound says so, once.
#[test]
fn the_music_running_off_its_program_is_reported_once() {
    let Some((mut game, roms)) = roms() else { return };
    let mut frames = coin_and_start(&mut game, 360);
    for frame in &mut frames[60..63] {
        for write in &mut frame.writes {
            write.0 = 0x71;
        }
    }
    let mut sound = GameSound::power_on(roms.audio2, roms.audiocpu);
    for f in frames {
        sound.push(f);
    }
    assert!(sound.wait_ready(5.9), "the sound is ready through the last frame pushed");
    assert!(sound.newly_ran_off().contains(&RunsOff::EffectOpcode));
    assert_eq!(sound.newly_ran_off(), []);
}
