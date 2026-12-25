//! The runner's config file: where the ROM set is, the window, and the
//! keyboard and gamepad controls. It is TOML, kept beside the runner as
//! `sf-runner.toml`; a missing file is written with the defaults, comments
//! included, so the player has something to edit.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use sf_engine::config::MatchConfig;

use crate::controls::{Bindings, KeyboardBindings, PadBindings};

/// The config file's name, beside the runner.
pub const FILE_NAME: &str = "sf-runner.toml";

/// The defaults, as written to a new config file.
pub const DEFAULT_TEXT: &str = r#"# sf-runner's settings. Delete this file to get the defaults back.
#
# Keys are physical keys, named as winit names them: KeyA to KeyZ, Digit0 to
# Digit9, Numpad0 to Numpad9, ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
# Space, Enter, ShiftLeft, ControlLeft, AltLeft, F1 to F12, Comma, Period,
# Slash, Semicolon and so on. Gamepad buttons are named as gilrs names them:
# South, East, North, West, LeftTrigger, RightTrigger, LeftTrigger2,
# RightTrigger2, Select, Start, Mode, LeftThumb, RightThumb, DPadUp, DPadDown,
# DPadLeft, DPadRight. Each control takes a list, so several keys or buttons
# can do the same thing.

# The ROM set: a folder, a .zip or a .7z. A relative path is relative to this
# file. The --roms flag overrides it.
roms = "roms/sf"

# The window's whole-number scale of the 384x224 picture: 0 picks the largest
# that fits the screen. The picture is always scaled by a whole number, with
# black around it.
scale = 0
fullscreen = false
# Wait for the display's refresh before each picture.
vsync = true

[keyboard.p1]
up = ["KeyW"]
down = ["KeyS"]
left = ["KeyA"]
right = ["KeyD"]
lp = ["KeyU"]
mp = ["KeyI"]
hp = ["KeyO"]
lk = ["KeyJ"]
mk = ["KeyK"]
hk = ["KeyL"]
coin = ["Digit5"]
start = ["Digit1"]

[keyboard.p2]
up = ["ArrowUp"]
down = ["ArrowDown"]
left = ["ArrowLeft"]
right = ["ArrowRight"]
lp = ["Numpad4"]
mp = ["Numpad5"]
hp = ["Numpad6"]
lk = ["Numpad1"]
mk = ["Numpad2"]
hk = ["Numpad3"]
coin = ["Digit6"]
start = ["Digit2"]

[keyboard.cabinet]
service = ["Digit9"]

[keyboard.runner]
quit = ["Escape"]
fullscreen = ["F11"]

# The first gamepad plays P1 and the second P2, each with these buttons. The
# left stick moves too.
[gamepad]
up = ["DPadUp"]
down = ["DPadDown"]
left = ["DPadLeft"]
right = ["DPadRight"]
lp = ["West"]
mp = ["North"]
hp = ["RightTrigger"]
lk = ["South"]
mk = ["East"]
hk = ["RightTrigger2"]
coin = ["Select"]
start = ["Start"]

# Optional fixes. All off is the 1987 game exactly;
# each one changes a quirk of it, described in docs/optional-fixes.md. The
# --fix flag switches one on for a run (--fix NAME, or --fix NAME=VALUE).
[fixes]
# Attacks come out when a button is pressed, not when it is let go.
positive_edge_attacks = false
# With positive_edge_attacks: specials also come out on the release.
negative_edge_specials = false
# Attacks pressed just before recovery ends come out when it does.
recovery_input_buffer = false
recovery_buffer_window = 4
# Longer windows for the special-move motions, and a diagonal Shoryuken.
lenient_command_trackers = false
command_tracker_window = 28
command_release_grace = 8
# Every walk frame can be interrupted; no 16-pixel jump back on a back walk.
interruptible_walk_cycle = false
# Jump attacks any time in the air, not only around the jump's top.
anytime_jump_attacks = false
# With anytime_jump_attacks: a 4-frame pre-jump crouch instead of 9.
fast_prejump_crouch = false
# Back blocks high and jumping attacks, down-back blocks low ones, for both
# players alike.
standard_high_low_block = false
# Evens the fighters out: symmetric P1/P2 priority, blockable Shoryuken,
# lower special damage, normalized chip damage.
balanced_roster = false
# With balanced_roster: chip damage can knock out.
chip_death = false
# No slow motion when a fireball hits, except on the winning KO.
disable_fireball_slowdown = false
# The round timer counts real seconds, and a tied match goes to a decider.
real_second_timer_and_draws = false
# A CPU reaction delay, Retsu's unblockable kick made blockable, and Sagat
# and Adon follow the difficulty setting.
fair_cpu_and_sagat_scaling = false
cpu_reaction_delay = 8
# A knock-out on the last tick of TIME is shown as one, not as TIME OVER.
knockout_before_time_over = false
# Geki aims his shurikens by how far away his opponent is.
aimed_shurikens = false
# The bonus stages of blocks pay all the points they show, not one stack's.
bonus_blocks_pay_in_full = false
"#;

/// The settings, read and checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The ROM set, resolved against the config file's folder.
    pub roms: PathBuf,
    /// The window's whole-number scale, 0 for the largest that fits.
    pub scale: u32,
    pub fullscreen: bool,
    pub vsync: bool,
    pub bindings: Bindings,
    /// The optional fixes ([`crate::fixes`]); all off is the 1987 game.
    pub fixes: MatchConfig,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    roms: PathBuf,
    scale: u32,
    fullscreen: bool,
    vsync: bool,
    keyboard: KeyboardFile,
    gamepad: PadPlayerFile,
    #[serde(default)]
    fixes: toml::Table,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct KeyboardFile {
    p1: PlayerFile,
    p2: PlayerFile,
    cabinet: CabinetFile,
    runner: RunnerFile,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlayerFile {
    up: Vec<String>,
    down: Vec<String>,
    left: Vec<String>,
    right: Vec<String>,
    lp: Vec<String>,
    mp: Vec<String>,
    hp: Vec<String>,
    lk: Vec<String>,
    mk: Vec<String>,
    hk: Vec<String>,
    coin: Vec<String>,
    start: Vec<String>,
}

type PadPlayerFile = PlayerFile;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CabinetFile {
    service: Vec<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunnerFile {
    quit: Vec<String>,
    fullscreen: Vec<String>,
}

impl PlayerFile {
    /// The controls in the order of [`crate::controls::PLAYER_CONTROLS`].
    fn lists(&self) -> [(&'static str, &[String]); 12] {
        [
            ("up", &self.up),
            ("down", &self.down),
            ("left", &self.left),
            ("right", &self.right),
            ("lp", &self.lp),
            ("mp", &self.mp),
            ("hp", &self.hp),
            ("lk", &self.lk),
            ("mk", &self.mk),
            ("hk", &self.hk),
            ("coin", &self.coin),
            ("start", &self.start),
        ]
    }
}

impl Config {
    /// Read the config text. `folder` is the config file's folder, which a
    /// relative ROM path is resolved against.
    pub fn parse(text: &str, folder: &Path) -> Result<Config, String> {
        let file: File = toml::from_str(text).map_err(|e| e.to_string())?;
        let mut keyboard = KeyboardBindings::default();
        for (player, section, name) in [(0, &file.keyboard.p1, "keyboard.p1"), (1, &file.keyboard.p2, "keyboard.p2")] {
            for (i, (control, names)) in section.lists().into_iter().enumerate() {
                keyboard.players[player][i] = crate::controls::keys(names)
                    .map_err(|bad| format!("[{name}] {control}: unknown key \"{bad}\""))?;
            }
        }
        keyboard.service = crate::controls::keys(&file.keyboard.cabinet.service)
            .map_err(|bad| format!("[keyboard.cabinet] service: unknown key \"{bad}\""))?;
        keyboard.quit = crate::controls::keys(&file.keyboard.runner.quit)
            .map_err(|bad| format!("[keyboard.runner] quit: unknown key \"{bad}\""))?;
        keyboard.fullscreen = crate::controls::keys(&file.keyboard.runner.fullscreen)
            .map_err(|bad| format!("[keyboard.runner] fullscreen: unknown key \"{bad}\""))?;
        let mut pad = PadBindings::default();
        for (i, (control, names)) in file.gamepad.lists().into_iter().enumerate() {
            pad.controls[i] = crate::controls::pad_buttons(names)
                .map_err(|bad| format!("[gamepad] {control}: unknown button \"{bad}\""))?;
        }
        let mut fixes = MatchConfig::faithful();
        for (name, value) in &file.fixes {
            let value = match value {
                toml::Value::Boolean(b) => b.to_string(),
                toml::Value::Integer(i) => i.to_string(),
                other => return Err(format!("[fixes] {name}: expected true, false or a number, got {other}")),
            };
            crate::fixes::set(&mut fixes, name, &value).map_err(|e| format!("[fixes] {e}"))?;
        }
        crate::fixes::check(&fixes).map_err(|e| format!("[fixes] {e}"))?;
        Ok(Config {
            roms: folder.join(file.roms),
            scale: file.scale,
            fullscreen: file.fullscreen,
            vsync: file.vsync,
            bindings: Bindings { keyboard, pad },
            fixes,
        })
    }

    /// The defaults, with the ROM path resolved against `folder`.
    pub fn defaults(folder: &Path) -> Config {
        Config::parse(DEFAULT_TEXT, folder).expect("the default config parses")
    }

    /// Read the config file at `path`, writing the defaults there first if
    /// it is missing. Returns the settings and whether the file was written.
    pub fn load_or_write(path: &Path) -> Result<(Config, bool), String> {
        let folder = path.parent().unwrap_or(Path::new("."));
        let (text, written) = match std::fs::read_to_string(path) {
            Ok(text) => (text, false),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                std::fs::create_dir_all(folder)
                    .and_then(|()| std::fs::write(path, DEFAULT_TEXT))
                    .map_err(|e| format!("cannot write the default config to {}: {e}", path.display()))?;
                (DEFAULT_TEXT.to_owned(), true)
            }
            Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
        };
        let config = Config::parse(&text, folder).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok((config, written))
    }
}

/// The config file beside the runner's executable (or in the current folder
/// when the executable's path is unknown).
pub fn default_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(FILE_NAME)))
        .unwrap_or_else(|| PathBuf::from(FILE_NAME))
}
