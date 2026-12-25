//! sf-runner's command line: read the config (writing the defaults if it is
//! missing), check the ROM set, start the sound and open the window.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use sf_runner::config::{self, Config};
use sf_runner::sound::{Audio, GameSound};
use sf_runner::window::{self, Settings};

/// Plays the 1987 Street Fighter from your own `sf` ROM set.
#[derive(Parser)]
#[command(name = "sf-runner", version)]
struct Args {
    /// The ROM set: a folder, .zip or .7z (overrides the config file's).
    #[arg(long)]
    roms: Option<PathBuf>,
    /// The config file (default: sf-runner.toml beside the runner).
    #[arg(long)]
    config: Option<PathBuf>,
    /// The window's whole-number scale; 0 picks the largest that fits.
    #[arg(long)]
    scale: Option<u32>,
    /// Start fullscreen.
    #[arg(long)]
    fullscreen: bool,
    /// Do not wait for the display's refresh.
    #[arg(long)]
    no_vsync: bool,
    /// Play without sound.
    #[arg(long)]
    mute: bool,
    /// Check the config and the ROM set, then exit without opening a window.
    #[arg(long)]
    check: bool,
    /// Close the window after this many seconds (a start check).
    #[arg(long, value_name = "SECONDS")]
    quit_after: Option<f64>,
    /// Switch an optional fix on: NAME, or NAME=VALUE to set it or one of
    /// its settings (NAME=false switches off one the config file has on).
    /// Repeat for more. The fixes are in docs/optional-fixes.md.
    #[arg(long, value_name = "NAME[=VALUE]")]
    fix: Vec<String>,
}

/// Why the runner stopped, as its exit code.
const CONFIG_FAILED: u8 = 1;
const ROMS_FAILED: u8 = 2;
const WINDOW_FAILED: u8 = 3;

fn main() -> ExitCode {
    let args = Args::parse();
    let code = run(args);
    if code != ExitCode::SUCCESS {
        hold_console();
    }
    code
}

fn run(args: Args) -> ExitCode {
    let path = args.config.clone().unwrap_or_else(config::default_path);
    let mut config = match Config::load_or_write(&path) {
        Ok((config, written)) => {
            if written {
                eprintln!("sf-runner: wrote the default settings to {}", path.display());
            }
            config
        }
        Err(e) => {
            eprintln!("sf-runner: {e}");
            return ExitCode::from(CONFIG_FAILED);
        }
    };
    if let Some(roms) = args.roms {
        config.roms = roms;
    }
    if let Some(scale) = args.scale {
        config.scale = scale;
    }
    config.fullscreen |= args.fullscreen;
    config.vsync &= !args.no_vsync;
    for fix in &args.fix {
        let (name, value) = fix.split_once('=').unwrap_or((fix, "true"));
        if let Err(e) = sf_runner::fixes::set(&mut config.fixes, name.trim(), value) {
            eprintln!("sf-runner: --fix {fix}: {e}");
            return ExitCode::from(CONFIG_FAILED);
        }
    }
    if let Err(e) = sf_runner::fixes::check(&config.fixes) {
        eprintln!("sf-runner: {e}");
        return ExitCode::from(CONFIG_FAILED);
    }
    let fixes_on = sf_runner::fixes::describe(&config.fixes);
    if !fixes_on.is_empty() {
        eprintln!("sf-runner: optional fixes on: {fixes_on}");
    }

    let (game, roms) = match sf_runner::game::load_roms(&config.roms, config.fixes) {
        Ok(loaded) => loaded,
        Err(e) => {
            eprintln!("sf-runner: {e}");
            eprintln!(
                "Set `roms` in {} or pass --roms <path>.",
                path.display()
            );
            return ExitCode::from(ROMS_FAILED);
        }
    };
    if args.check {
        println!("sf-runner: the config and the ROM set at {} are good", config.roms.display());
        return ExitCode::SUCCESS;
    }

    let audio = if args.mute {
        None
    } else {
        match Audio::open(GameSound::power_on(roms.audio2, roms.audiocpu)) {
            Ok(audio) => Some(audio),
            Err(e) => {
                eprintln!("sf-runner: playing without sound: {e}");
                None
            }
        }
    };
    let settings = Settings {
        title: "Street Fighter".to_owned(),
        scale: config.scale,
        fullscreen: config.fullscreen,
        vsync: config.vsync,
        bindings: config.bindings,
        limit: args.quit_after.map(Duration::from_secs_f64),
    };
    match window::run(settings, game, audio) {
        Ok(played) => {
            if args.quit_after.is_some() {
                match played.since_first_picture {
                    Some((frames, took)) => println!(
                        "sf-runner: played {} frames; {frames} in {:.2} s since the first picture ({:.2} a second)",
                        played.frames,
                        took.as_secs_f64(),
                        frames as f64 / took.as_secs_f64()
                    ),
                    None => println!("sf-runner: played {} frames, none shown", played.frames),
                }
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sf-runner: {e}");
            ExitCode::from(WINDOW_FAILED)
        }
    }
}

/// When the runner was started from Explorer, its console closes as it
/// exits and the message with it: wait for Enter first. From a terminal
/// (which shares the console), or with no keyboard on stdin (a script, the
/// automated builds), it exits at once.
fn hold_console() {
    #[cfg(windows)]
    {
        use std::io::IsTerminal;
        if !std::io::stdin().is_terminal() {
            return;
        }
        let mut ids = [0u32; 2];
        // SAFETY: the buffer holds `ids.len()` process ids.
        let n = unsafe {
            windows_sys::Win32::System::Console::GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32)
        };
        if n == 1 {
            eprintln!("Press Enter to close.");
            let _ = std::io::stdin().read_line(&mut String::new());
        }
    }
}
