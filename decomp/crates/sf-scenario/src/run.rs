//! Capture runs: drive the engine over a range of frames and write what it
//! shows as an observation capture.
//!
//! Row/timing convention: the two screen observables sit at different points
//! of the emulated frame pipeline. The driver's frames.tsv hash reads
//! `screen:pixel` — the bitmap scanned out during frame N, rendered from the
//! end-of-(N-1) state — while its checkpoint pixel snapshot
//! (`video:snapshot_pixels`) is the freshly rendered bitmap from the end-of-N
//! state. RAM dumps and the sound-latch read are likewise end-of-N. Verified:
//! the bg_scroll write of frame 2283 appears in checkpoint pixels 2283 but in
//! the hash at 2284; the FIGHT! text written in S_2360 appears in pixels 2360
//! but in the hash at 2361.
//!
//! The loop therefore renders each state once and uses it for both
//! observables at their own lag: row N's hash comes from the render of
//! S_(N-1); row N's checkpoint pixels, RAM dumps, and latch come from S_N.
//! One exception: a palette
//! the vblank loads in frame N (0x3b362, from the request a task made in
//! N-1) is already in the scanout the hash at N reads — the 68000's
//! interrupt handler copies it before the screen is drawn — so when the
//! palette changed, S_(N-1) is rendered again with S_N's palette for the
//! hash (`examples/hash_probe.rs` checks this against a capture's dumps).
//! Row INTERVAL_FIRST is the fixture state: render(end-of-2280) hashes
//! identically to render(end-of-2279) (reference rows 2280/2281 both
//! a5cc9aa9).

use std::io;
use std::path::Path;

use sf_video::render::render_frame;
use sf_video::romset::Assets;

pub use sf_engine::power_on::*;
pub use sf_engine::projection::RESET_CLEAR_FRAME0_END;

use crate::fixture::FightFixture;

/// The power-on machine with its DIP switches taken from a scenario file.
pub trait FromScenario: Sized {
    /// Construct the power-on machine at frame 0 with DIP switches loaded
    /// from `scenario_path` and idle player inputs.
    fn from_scenario(program_rom: Vec<u8>, scenario_path: &Path) -> io::Result<Self>;
}

impl FromScenario for PowerOnMachine {
    fn from_scenario(program_rom: Vec<u8>, scenario_path: &Path) -> io::Result<Self> {
        let (dsw1, dsw2) = scenario_dsw(scenario_path)?;
        Ok(Self::with_io(
            program_rom,
            sf_engine::tasks::Io { dsw1, dsw2, ..sf_engine::tasks::Io::idle() },
        ))
    }
}

use crate::capture::CaptureWriter;
use sf_engine::cpu::{CpuMachine, INTERVAL_FIRST as CPU_FIRST, INTERVAL_LAST as CPU_LAST};
use sf_engine::fight::FightMachine;
use sf_engine::fighter::Program;
use sf_engine::machine::MachineState;
use sf_engine::versus::{
    VersusMachine, CROUCH_INTERVAL_LAST as CROUCH_LAST, INTERVAL_FIRST as VERSUS_FIRST,
    INTERVAL_LAST as VERSUS_LAST, JUMP_INTERVAL_LAST as JUMP_LAST,
    PUNCH_INTERVAL_LAST as PUNCH_LAST,
};

/// A scene machine as the capture loop needs it: frame-addressable state
/// plus a one-frame advance.
/// One player's logical inputs: directions (right, left, down, up) and the
/// six attack buttons (LP, MP, HP, LK, MK, HK), as the machines take them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlayerInputs {
    pub directions: [bool; 4],
    pub buttons: [bool; 6],
}

trait SceneMachine {
    fn state(&self) -> &MachineState;
    fn scene(&self) -> sf_video::scene::SceneState;
    fn dsw(&self) -> (u16, u16);
    fn step(&mut self);
}

impl SceneMachine for FightMachine {
    fn state(&self) -> &MachineState {
        &self.state
    }
    fn scene(&self) -> sf_video::scene::SceneState {
        self.scene()
    }
    fn dsw(&self) -> (u16, u16) {
        FightMachine::dsw(self)
    }
    fn step(&mut self) {
        FightMachine::step(self);
    }
}

/// The MAME 0.289 `sf` driver's frame-0 screen state before `0x3b77e` writes
/// `gfxctrl_w` in frame 1:
/// `sf_state::video_start()` (`sf-mame0289.cpp:266-274`) creates `m_fg_tilemap`
/// and `m_tx_tilemap` enabled (`tilemap_t::m_enable = true`) and
/// `sf_state::machine_reset()` (`sf-mame0289.cpp:745-751`) zeroes `m_active`
/// without calling `enable()`, while `palette_device::device_start()`
/// (`emupal.cpp`) initializes decoded pens to the 8-color RGB cube before any
/// write to `m_paletteram` (`paletteram16_xGGGGGRRRRRBBBBB_word_w`).
fn power_on_frame0_scene(mut scene: sf_video::scene::SceneState) -> sf_video::scene::SceneState {
    scene.active = 0x48;
    for i in 0..1024usize {
        let word: u16 = (((i as u16) & 1) * 0x0f00)
            | ((((i as u16) >> 1) & 1) * 0x00f0)
            | ((((i as u16) >> 2) & 1) * 0x000f);
        let [hi, lo] = word.to_be_bytes();
        scene.paletteram[i * 2] = hi;
        scene.paletteram[i * 2 + 1] = lo;
    }
    scene
}

/// The shared capture loop. `before_step(frame)` runs before producing the
/// end-of-`frame` state (the versus runner uses it to apply the input event
/// scheduled at frame-1, matching the reference driver's frame_done timing).
fn drive<M: SceneMachine>(
    machine: &mut M,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    first: u32,
    last: u32,
    before_step: impl FnMut(&mut M, u32),
) -> io::Result<u64> {
    drive_filtered(
        machine,
        assets,
        out_dir,
        scenario_id,
        first,
        last,
        |_| true,
        before_step,
    )
}

#[allow(clippy::too_many_arguments)]
fn drive_filtered<M: SceneMachine>(
    machine: &mut M,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    first: u32,
    last: u32,
    mut write_checkpoint: impl FnMut(u32) -> bool,
    mut before_step: impl FnMut(&mut M, u32),
) -> io::Result<u64> {
    let mut writer = CaptureWriter::create(out_dir)?;

    // Row `first`: the fixture state (see module doc for the hash lag). At
    // power-on (first == 0), row 0's screen hash is the pre-screen_update
    // blank bitmap while its checkpoint pixel snapshot renders the frame-0
    // tilemap/palette state before 0x3b77e writes gfxctrl_w in frame 1.
    let mut current = if first == 0 {
        let blank = sf_video::render::Frame {
            argb: vec![0xff00_0000; sf_video::render::WIDTH * sf_video::render::HEIGHT],
        };
        writer.push_frame(
            0,
            &blank,
            machine.state().sound_latch,
            machine.state().latch_cycles,
        );
        let frame0 = render_frame(assets, &power_on_frame0_scene(machine.scene()));
        if write_checkpoint(0) {
            writer.push_checkpoint(0, &frame0, machine.state())?;
        }
        frame0
    } else {
        let current = render_frame(assets, &machine.scene());
        writer.push_frame(
            first,
            &current,
            machine.state().sound_latch,
            machine.state().latch_cycles,
        );
        if write_checkpoint(first) {
            writer.push_checkpoint(first, &current, machine.state())?;
        }
        current
    };

    let mut frames_executed = 1u64;
    for frame in (first + 1)..=last {
        let previous = machine.scene(); // S_(frame-1)
        before_step(machine, frame);
        machine.step(); // S_frame
                        // The frame's hash pixels: render(S_(frame-1)), except that a
                        // palette the vblank loaded this frame (0x3b362) is already in the
                        // scanout the hash reads, so the previous state is rendered with
                        // this frame's palette when it changed.
        let lagged = if machine.state().paletteram != previous.paletteram {
            let mut with_palette = previous;
            with_palette.paletteram = machine.state().paletteram.clone();
            render_frame(assets, &with_palette)
        } else {
            current
        };
        current = render_frame(assets, &machine.scene()); // checkpoint pixels
        writer.push_frame(
            frame,
            &lagged,
            machine.state().sound_latch,
            machine.state().latch_cycles,
        );
        if write_checkpoint(frame) {
            writer.push_checkpoint(frame, &current, machine.state())?;
        }
        frames_executed += 1;
    }
    let (dsw1, dsw2) = machine.dsw();
    writer.finish_with_dsw(frames_executed, scenario_id, dsw1, dsw2)?;
    Ok(frames_executed)
}

/// Run the idle interval and write the native capture.
pub fn run_idle_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
) -> io::Result<u64> {
    // The round-1 intro runs on the one-player machine from its
    // checkpoint: the game-flow task resumes in the intro loop.
    run_cpu_fight_capture(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        IDLE_FIRST,
        IDLE_LAST,
    )
}

/// A uniquely named scratch directory under the system temp directory,
/// removed with its contents when dropped, also when a test panics. The
/// tests write their native captures (hundreds of MB each) into
/// one, so repeated runs do not fill the disk.
pub struct ScratchDir(std::path::PathBuf);

impl ScratchDir {
    /// A fresh directory named `label-<pid>-<nanos>-<count>` (not yet
    /// created; the capture writers create it). The count tells apart
    /// directories made in one process, where the clock can repeat.
    pub fn new(label: &str) -> Self {
        static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let count = MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        ScratchDir(std::env::temp_dir().join(format!("{label}-{}-{nanos}-{count}", std::process::id())))
    }
}

impl std::ops::Deref for ScratchDir {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for ScratchDir {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The idle scene's interval: the round-1 intro of
/// sf-idle-scene-01, from the checkpoint-2280 fixture to one frame before
/// the CPU's first decision.
pub const IDLE_FIRST: u32 = 2280;
pub const IDLE_LAST: u32 = 2388;

/// A frame-indexed logical input change for the native machines, derived
/// from the scenario's `inputs` (press frame and release frame).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct DirectionEvent {
    frame: u32,
    control: Direction,
    /// P2's control (`false` for P1 and cabinet controls).
    p2: bool,
    held: bool,
}

impl DirectionEvent {
    fn input_index(self) -> usize {
        let idx = self.control.index();
        if idx < PER_PLAYER {
            idx + if self.p2 { PER_PLAYER } else { 0 }
        } else {
            PER_PLAYER + idx
        }
    }
}

/// The logical inputs the native machines understand: the four directions,
/// the six attack buttons (light / medium / heavy punch and kick), and the
/// cabinet controls (`coin1`, `coin2`, `start1`, `start2`, `service1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Direction {
    Right,
    Left,
    Down,
    Up,
    LightPunch,
    MediumPunch,
    HeavyPunch,
    LightKick,
    MediumKick,
    HeavyKick,
    Coin1,
    Coin2,
    Start1,
    Start2,
    Service1,
}

impl Direction {
    /// Index into the logical input enum: 0..=3 directions (right, left,
    /// down, up), 4..=9 buttons (LP, MP, HP, LK, MK, HK), 10..=14 cabinet
    /// controls (`coin1`, `coin2`, `start1`, `start2`, `service1`).
    fn index(self) -> usize {
        self as usize
    }
}

/// Number of logical inputs per player.
const PER_PLAYER: usize = 10;
/// Number of cabinet inputs (`coin1`, `coin2`, `start1`, `start2`, `service1`).
const CABINET_INPUTS: usize = 5;
/// Number of logical inputs ([`scenario_input_events`] indices): P1's ten
/// (`0..10`), P2's ten (`10..20`), then the five cabinet controls (`20..25`).
pub const INPUTS: usize = 2 * PER_PLAYER + CABINET_INPUTS;

fn match_player_control(control: &str) -> Option<Direction> {
    Some(match control {
        "right" => Direction::Right,
        "left" => Direction::Left,
        "down" => Direction::Down,
        "up" => Direction::Up,
        // The cabinet's buttons 1-3 are the punches, 4-6 the kicks
        // (sf_fixed_fight_01 names them so).
        "lp" | "button1" => Direction::LightPunch,
        "mp" | "button2" => Direction::MediumPunch,
        "hp" | "button3" => Direction::HeavyPunch,
        "lk" | "button4" => Direction::LightKick,
        "mk" | "button5" => Direction::MediumKick,
        "hk" | "button6" => Direction::HeavyKick,
        _ => return None,
    })
}

/// Pull the input schedule out of a scenario JSON: each `p1_*`, `p2_*`, or
/// cabinet (`coin1`, `coin2`, `start1`, `start2`, `service1`) press expands
/// into a press event at its frame and a release event after `hold_frames` —
/// the same translation the reference driver's generator
/// (`tools/reference/scenario.py`) performs.
fn versus_direction_events(scenario_path: &Path) -> io::Result<Vec<DirectionEvent>> {
    let text = std::fs::read_to_string(scenario_path)?;
    let json: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let inputs = json
        .get("inputs")
        .and_then(|v| v.as_array())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "scenario lacks inputs"))?;
    let mut events = Vec::new();
    for input in inputs {
        let name = input.get("press").and_then(|v| v.as_str()).unwrap_or("");
        let (p2, control) = match name {
            "coin1" => (false, Direction::Coin1),
            "coin2" => (false, Direction::Coin2),
            "start1" => (false, Direction::Start1),
            "start2" => (false, Direction::Start2),
            "service1" => (false, Direction::Service1),
            _ => match name.split_once('_') {
                Some(("p1", c)) => match match_player_control(c) {
                    Some(ctrl) => (false, ctrl),
                    None => continue,
                },
                Some(("p2", c)) => match match_player_control(c) {
                    Some(ctrl) => (true, ctrl),
                    None => continue,
                },
                _ => continue,
            },
        };
        let frame =
            input.get("frame").and_then(|v| v.as_u64()).ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "input event lacks frame")
            })? as u32;
        let hold = input
            .get("hold_frames")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "input event lacks hold_frames")
            })? as u32;
        events.push(DirectionEvent {
            frame,
            control,
            p2,
            held: true,
        });
        events.push(DirectionEvent {
            frame: frame + hold,
            control,
            p2,
            held: false,
        });
    }
    events.sort_by_key(|ev| ev.frame);
    Ok(events)
}

/// Resolve the scenario's DIP switch words `(dsw1, dsw2)` (defaulting to
/// `(0xdfff, 0xffff)` when `machine.dipswitches` is omitted or set to a
/// default preset).
pub fn scenario_dsw(scenario_path: &Path) -> io::Result<(u16, u16)> {
    let text = std::fs::read_to_string(scenario_path)?;
    let json: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
    let raw = json.get("machine").and_then(|m| m.get("dipswitches"));
    sf_compare::scenario::parse_dipswitches(raw)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))
}

/// The scenario's input schedule as (frame, input index, held) triples.
/// Index 0..=3 = P1 right, left, down, up; 4..=9 = P1 LP, MP, HP, LK, MK,
/// HK; 10..=19 the same for P2; 20..=24 = `coin1`, `coin2`, `start1`,
/// `start2`, `service1`.
pub fn scenario_input_events(scenario_path: &Path) -> io::Result<Vec<(u32, usize, bool)>> {
    Ok(versus_direction_events(scenario_path)?
        .into_iter()
        .map(|ev| (ev.frame, ev.input_index(), ev.held))
        .collect())
}

/// Apply one frame's logical inputs of both players and the cabinet (see
/// [`scenario_input_events`]).
pub fn apply_inputs(machine: &mut FightMachine, held: &[bool; INPUTS]) {
    machine.set_p1_direction(held[0], held[1], held[2], held[3]);
    machine.set_p1_buttons([held[4], held[5], held[6], held[7], held[8], held[9]]);
    machine.set_p2_direction(held[10], held[11], held[12], held[13]);
    machine.set_p2_buttons([held[14], held[15], held[16], held[17], held[18], held[19]]);
    machine.set_cabinet_inputs(held[20], held[21], held[22], held[23], held[24]);
}

/// Versus compatibility wrapper around the shared fight capture path.
fn run_versus_scene(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
    last: u32,
) -> io::Result<u64> {
    run_fight_capture(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        Some(scenario_path),
        VERSUS_FIRST,
        last,
    )
}

/// Run any versus-fixture scenario from the checkpoint-2450 fixture through
/// `last` and write the native capture (the wrappers below fix
/// their intervals).
pub fn run_versus_interval_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
    last: u32,
) -> io::Result<u64> {
    run_versus_scene(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        scenario_path,
        last,
    )
}

/// The versus fixture's round timer (TIME 99 at 2450, a tick every 19
/// frames from 2449) reaches zero at this frame, where the time-over path
/// (0x3ed20) judges the round by health.
pub const VERSUS_TIME_OVER: u32 = 2449 + 99 * 19;

/// The memory the translated routines own in the versus fixture, compared
/// byte for byte by [`compare_versus_ram`]: (name, first address, end).
pub const VERSUS_RAM_REGIONS: &[(&str, u32, u32)] = &[
    ("effect slots", 0xffe100, 0xffe400),
    ("Ryu entity", 0xffe400, 0xffea00),
    ("Ken entity", 0xffea00, 0xfff000),
    ("P1 struct (latches, pointers, health, trackers, score)", 0xff86b0, 0xff86da),
    ("P2 struct", 0xff86da, 0xff8704),
    ("Tatsumaki loop counts and starts", 0xff8704, 0xff8710),
    ("boot counter", 0xff8622, 0xff8624),
    ("sound queue", 0xff865e, 0xff8682),
    ("gfxctrl copy", 0xff8682, 0xff8683),
    ("button latches", 0xff8690, 0xff86b0),
    ("IN1 copy", 0xff868e, 0xff8690),
    ("random state", 0xff8e4a, 0xff8e52),
    ("ranking table", 0xff8e6e, 0xff8f0e),
    ("camera", 0xffc00c, 0xffc00e),
    ("top score", 0xffc012, 0xffc01a),
    ("start-screen blink counters", 0xffc01a, 0xffc01c),
    ("opponent AI table pointers", 0xffc01c, 0xffc050),
    ("scroll copies", 0xffc680, 0xffc684),
    ("scheduler: vblank flag, current slot, frame counters", 0xff8000, 0xff8006),
    ("frame-done and palette flags", 0xff8632, 0xff8634),
    ("coin slots, credits", 0xff863a, 0xff865e),
    ("coin-control copy", 0xff8684, 0xff8686),
    ("text sound", 0xff868c, 0xff868e),
    ("round-timer task (flags, TIME, frame counter, tallies)", 0xff8e16, 0xff8e36),
    ("watch continuation, difficulty copy", 0xff8f20, 0xff8f29),
    ("screen-event request", 0xff8e36, 0xff8e37),
    ("round result: winner, TIME copy, vitality and bonus digits", 0xff8e38, 0xff8e49),
    ("ranking check and name entry state", 0xff8e52, 0xff8e6e),
    ("game state: free play, mode, stage, fight, country, difficulty, scene, winner, round, slow motion", 0xffc000, 0xffc00c),
    ("palette request: flag, source, offset", 0xff8633, 0xff863a),
];

/// Each task slot's state and sleep-count bytes (0xff8006 + 0x10k, +0 and
/// +1), compared with the regions; the saved SR / PC / USP words and the
/// tasks' stacks are not reproduced (see `tasks`).
fn slot_bytes() -> impl Iterator<Item = u32> {
    (0..16u32).flat_map(|k| [0xff8006 + 0x10 * k, 0xff8007 + 0x10 * k])
}

/// Replay a versus-fixture scenario natively and compare, after every frame
/// through `last`, the memory the translated routines own
/// ([`VERSUS_RAM_REGIONS`]) with the reference capture's work-RAM dump of
/// that frame. Returns the number of frames compared, or a description of
/// the first differing byte (or of an untranslated branch reached).
pub fn compare_versus_ram(
    reference: &Path,
    program_rom: Vec<u8>,
    scenario_path: &Path,
    last: u32,
) -> io::Result<Result<u32, String>> {
    let mut m = VersusMachine::from_checkpoint_2450_with_program(reference, program_rom)
        .map_err(|e| io::Error::other(format!("checkpoint-2450 fixture: {e}")))?;
    let (dsw1, dsw2) = scenario_dsw(scenario_path)?;
    m.set_dsw(dsw1, dsw2);
    let events = scenario_input_events(scenario_path)?;
    let (mut next, mut held, mut compared) = (0, [false; INPUTS], 0);
    while m.state.frame < last {
        let frame = m.state.frame + 1;
        while next < events.len() && events[next].0 < frame {
            held[events[next].1] = events[next].2;
            next += 1;
        }
        apply_inputs(&mut m, &held);
        m.step();
        let unrecovered = m.unrecovered();
        if !unrecovered.is_empty() {
            return Ok(Err(format!(
                "frame {frame}: untranslated branches {unrecovered:05x?} reached after {compared} matching frames"
            )));
        }
        let work_path = reference.join(format!("ram_{frame:06}_work.bin"));
        if !work_path.exists() {
            continue;
        }
        let work = std::fs::read(work_path)?;
        let projected = m.project();
        let slots = slot_bytes().map(|a| ("task slot state / sleep", a, a + 1));
        for (name, a, b) in VERSUS_RAM_REGIONS.iter().copied().chain(slots) {
            for addr in a..b {
                let i = (addr - 0xff8000) as usize;
                let native = projected.byte(addr);
                if work[i] != native {
                    return Ok(Err(format!(
                        "frame {frame}: {name} differs first at 0x{addr:06x}: reference {:02x}, native {native:02x}",
                        work[i]
                    )));
                }
            }
        }
        compared += 1;
    }
    let unrecovered = m.unrecovered();
    if !unrecovered.is_empty() {
        return Ok(Err(format!(
            "run reached untranslated or unverified branches {unrecovered:05x?}"
        )));
    }
    Ok(Ok(compared))
}

/// The memory the translated routines own in one-player play, compared
/// byte for byte by [`compare_cpu_ram`]: (name, first address, end).
pub const CPU_RAM_REGIONS: &[(&str, u32, u32)] = &[
    ("object RAM (both fighters, effects)", 0xffe000, 0x1000000),
    ("P1 struct", 0xff86b0, 0xff86da),
    ("P2 struct", 0xff86da, 0xff8704),
    ("CPU struct", 0xffc664, 0xffc68e),
    ("Tatsumaki loop counts and starts", 0xff8704, 0xff8710),
    ("AI tables", 0xffc058, 0xffc664),
    ("CPU reaction table pointers", 0xffc050, 0xffc058),
    ("boot counter", 0xff8622, 0xff8624),
    ("sound queue", 0xff865e, 0xff8682),
    ("gfxctrl copy", 0xff8682, 0xff8683),
    ("IN1 copy and button latches", 0xff868e, 0xff86b0),
    ("random state", 0xff8e4a, 0xff8e52),
    ("ranking table", 0xff8e6e, 0xff8f0e),
    ("bonus stage state", 0xff8f0e, 0xff8f20),
    ("camera, drift", 0xffc00c, 0xffc012),
    ("top score", 0xffc012, 0xffc01a),
    ("start-screen blink counters", 0xffc01a, 0xffc01c),
    ("opponent AI table pointers", 0xffc01c, 0xffc050),
    ("scroll copies", 0xffc680, 0xffc684),
    ("scheduler: vblank flag, current slot, frame counters", 0xff8000, 0xff8006),
    ("frame-done flag, palette request (flag, source, offset)", 0xff8632, 0xff863a),
    ("coin slots, credits", 0xff863a, 0xff865e),
    ("coin-control copy", 0xff8684, 0xff8686),
    ("aux-control copy", 0xff8686, 0xff8688),
    ("text sound", 0xff868c, 0xff868e),
    ("service-mode state", 0xff872c, 0xff886c),
    ("watch continuation, difficulty copy", 0xff8f20, 0xff8f29),
    ("round-timer task (flags, TIME, frame counter, tallies)", 0xff8e16, 0xff8e36),
    ("screen-event request", 0xff8e36, 0xff8e37),
    ("round result: winner, TIME copy, vitality and bonus digits", 0xff8e38, 0xff8e49),
    ("ranking check and name entry state", 0xff8e52, 0xff8e6e),
    ("game state: free play, mode, stage, fight, country, difficulty, scene, winner, round, slow motion", 0xffc000, 0xffc00c),
];

/// How far a native one-player run from a fight checkpoint agreed with the
/// reference ([`compare_cpu_ram`]).
#[derive(Debug, PartialEq, Eq)]
pub enum CpuRamOutcome {
    /// Every frame through the last matched.
    Match { frames: u32 },
    /// The run matched for `frames` frames, then reached the listed
    /// untranslated (or unverified) branches at `frame`; that frame and
    /// later ones are not compared.
    Stopped {
        frames: u32,
        frame: u32,
        unrecovered: Vec<u32>,
    },
    /// A byte differed before any untranslated branch was reached.
    Mismatch(String),
}

/// Replay one-player play (P1 idle) natively from the fight checkpoint
/// `first` of a reference capture and compare [`CPU_RAM_REGIONS`] with the
/// reference work-RAM dump after every frame through `last`, stopping at
/// the first untranslated branch.
pub fn compare_cpu_ram(
    reference: &Path,
    program_rom: Vec<u8>,
    first: u32,
    last: u32,
) -> io::Result<CpuRamOutcome> {
    compare_cpu_ram_with_inputs(reference, program_rom, None, first, last)
}

/// Player logical inputs of a scenario's events, applied to the one-player
/// machine before each step (P2's inputs reach `IN1` / `IN0` so `0xff868e`
/// `IN1_COPY` matches MAME when P2 keys are pressed during a 1P session).
struct P1Inputs {
    events: Vec<(u32, usize, bool)>,
    next: usize,
    held: [bool; INPUTS],
    dsw: Option<(u16, u16)>,
    dip_changes: Vec<(u32, u16, u16)>,
    next_dip: usize,
}

impl P1Inputs {
    fn load(scenario: Option<&Path>) -> io::Result<Self> {
        let (events, dsw, dip_changes) = match scenario {
            Some(p) => {
                let scenario = sf_compare::scenario::load_scenario(p)
                    .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?;
                let changes = scenario
                    .dip_changes
                    .iter()
                    .map(|change| (change.frame as u32, change.dsw1, change.dsw2))
                    .collect();
                (
                    scenario_input_events(p)?,
                    Some((scenario.dsw1, scenario.dsw2)),
                    changes,
                )
            }
            None => (Vec::new(), None, Vec::new()),
        };
        Ok(P1Inputs {
            events,
            next: 0,
            held: [false; INPUTS],
            dsw,
            dip_changes,
            next_dip: 0,
        })
    }

    /// Apply the events of frames before `frame` (the input a frame sees
    /// is the one set before its step), then set the machine's inputs. A DIP
    /// write at reference frame-done N is likewise visible to native N+1.
    fn apply(&mut self, m: &mut CpuMachine, frame: u32) {
        while self.next_dip < self.dip_changes.len() && self.dip_changes[self.next_dip].0 < frame {
            let (_, dsw1, dsw2) = self.dip_changes[self.next_dip];
            self.dsw = Some((dsw1, dsw2));
            self.next_dip += 1;
        }
        if let Some((dsw1, dsw2)) = self.dsw {
            m.set_dsw(dsw1, dsw2);
        }
        while self.next < self.events.len() && self.events[self.next].0 < frame {
            let (_, i, held) = self.events[self.next];
            self.held[i] = held;
            self.next += 1;
        }
        let h = &self.held;
        m.set_p1_direction(h[0], h[1], h[2], h[3]);
        m.set_p1_buttons([h[4], h[5], h[6], h[7], h[8], h[9]]);
        m.set_p2_direction(h[10], h[11], h[12], h[13]);
        m.set_p2_buttons([h[14], h[15], h[16], h[17], h[18], h[19]]);
        m.set_cabinet_inputs(h[20], h[21], h[22], h[23], h[24]);
    }

    fn apply_power_on(&mut self, m: &mut PowerOnMachine, frame: u32) {
        while self.next_dip < self.dip_changes.len() && self.dip_changes[self.next_dip].0 < frame {
            let (_, dsw1, dsw2) = self.dip_changes[self.next_dip];
            self.dsw = Some((dsw1, dsw2));
            self.next_dip += 1;
        }
        if let Some((dsw1, dsw2)) = self.dsw {
            m.set_dsw(dsw1, dsw2);
        }
        while self.next < self.events.len() && self.events[self.next].0 < frame {
            let (_, i, held) = self.events[self.next];
            self.held[i] = held;
            self.next += 1;
        }
        let h = &self.held;
        m.set_p1_direction(h[0], h[1], h[2], h[3]);
        m.set_p1_buttons([h[4], h[5], h[6], h[7], h[8], h[9]]);
        m.set_p2_direction(h[10], h[11], h[12], h[13]);
        m.set_p2_buttons([h[14], h[15], h[16], h[17], h[18], h[19]]);
        m.set_cabinet_inputs(h[20], h[21], h[22], h[23], h[24]);
    }
}

/// Run a versus fight natively from checkpoint 2450 of `fixture_capture`,
/// both players on `scenario`'s input schedule, calling `observe` after
/// every frame produced through `last`. Stops at the first untranslated
/// original branch, before observing that frame. Returns the last frame
/// produced and the branches reached (empty when the run reached `last`).
pub fn observe_versus_fight(
    fixture_capture: &Path,
    program_rom: Vec<u8>,
    scenario: &Path,
    last: u32,
    mut observe: impl FnMut(&VersusMachine),
) -> io::Result<(u32, Vec<u32>)> {
    let mut m = VersusMachine::from_checkpoint_2450_with_program(fixture_capture, program_rom)
        .map_err(|e| io::Error::other(format!("checkpoint-2450 fixture: {e}")))?;
    let (dsw1, dsw2) = scenario_dsw(scenario)?;
    m.set_dsw(dsw1, dsw2);
    let events = scenario_input_events(scenario)?;
    let (mut next, mut held) = (0usize, [false; INPUTS]);
    while m.state.frame < last {
        let frame = m.state.frame + 1;
        while next < events.len() && events[next].0 < frame {
            held[events[next].1] = events[next].2;
            next += 1;
        }
        apply_inputs(&mut m, &held);
        m.step();
        let unrecovered = m.unrecovered();
        if !unrecovered.is_empty() {
            return Ok((m.state.frame, unrecovered));
        }
        observe(&m);
    }
    Ok((m.state.frame, Vec::new()))
}

/// The versus machine's `0xff8000..0xffffff` image, through the RAM
/// projection: the range of the reference's `work` dumps and `ram_crc`.
pub fn versus_work_image(m: &VersusMachine) -> Vec<u8> {
    m.project().image()
}

/// The addresses of that image the translated routines own in versus play
/// ([`VERSUS_RAM_REGIONS`] and the task slots' state bytes), each with its
/// region's name.
pub fn versus_owned_addresses() -> Vec<(&'static str, u32)> {
    let slots = slot_bytes().map(|a| ("task slot state / sleep", a, a + 1));
    VERSUS_RAM_REGIONS
        .iter()
        .copied()
        .chain(slots)
        .flat_map(|(name, a, b)| (a..b).map(move |addr| (name, addr)))
        .collect()
}

/// Run a one-player fight natively from checkpoint `first` of
/// `fixture_capture`, P1 on `scenario`'s input schedule (or idle), calling
/// `observe` after every frame produced through `last` (the milestone
/// audit). Stops at the first untranslated original branch,
/// before observing that frame. Returns the last frame produced and the
/// branches reached (empty when the run reached `last`).
pub fn observe_cpu_fight(
    fixture_capture: &Path,
    program_rom: Vec<u8>,
    scenario: Option<&Path>,
    first: u32,
    last: u32,
    mut observe: impl FnMut(&CpuMachine),
) -> io::Result<(u32, Vec<u32>)> {
    let mut m = CpuMachine::from_fight_checkpoint(fixture_capture, first, program_rom)
        .map_err(|e| io::Error::other(format!("fight checkpoint {first} fixture: {e}")))?;
    let mut inputs = P1Inputs::load(scenario)?;
    while m.state.frame < last {
        let frame = m.state.frame + 1;
        inputs.apply(&mut m, frame);
        m.step();
        let unrecovered = m.unrecovered();
        if !unrecovered.is_empty() {
            return Ok((m.state.frame, unrecovered));
        }
        observe(&m);
    }
    Ok((m.state.frame, Vec::new()))
}

/// The one-player machine's 0xff8000-0xffffff image, through the RAM
/// projection: the range of the reference's `work` dumps and `ram_crc`.
pub fn cpu_work_image(m: &CpuMachine) -> Vec<u8> {
    m.project().image()
}

/// The addresses of that image the translated routines own in one-player
/// play ([`CPU_RAM_REGIONS`] and the task slots' state bytes), each with
/// its region's name.
pub fn cpu_owned_addresses() -> Vec<(&'static str, u32)> {
    let slots = slot_bytes().map(|a| ("task slot state / sleep", a, a + 1));
    CPU_RAM_REGIONS
        .iter()
        .copied()
        .chain(slots)
        .flat_map(|(name, a, b)| (a..b).map(move |addr| (name, addr)))
        .collect()
}

/// The shared fight comparison owns the union of the versus and CPU regions.
/// `CPU_RAM_REGIONS` is already that superset, including 0xff8e52..0xff8f20.
pub const FIGHT_RAM_REGIONS: &[(&str, u32, u32)] = CPU_RAM_REGIONS;

/// The shared machine's complete work/object RAM image, through the RAM
/// projection.
pub fn fight_work_image(m: &FightMachine) -> Vec<u8> {
    m.project().image()
}

/// The shared comparison's addresses, including task state and sleep bytes.
pub fn fight_owned_addresses() -> Vec<(&'static str, u32)> {
    cpu_owned_addresses()
}

/// Replay either fight mode from any captured checkpoint and compare the
/// union of owned RAM after every frame. Both players use the scenario's
/// input schedule when one is supplied.
pub fn compare_fight_ram_with_inputs(
    reference: &Path,
    program_rom: Vec<u8>,
    scenario: Option<&Path>,
    first: u32,
    last: u32,
) -> io::Result<CpuRamOutcome> {
    compare_fight_ram_with_fault(reference, program_rom, scenario, first, last, |_| {})
}

/// The same with a fault made in the game, for the tests that show the
/// comparison finds one. `fault` is given the machine before each frame.
pub fn compare_fight_ram_with_fault(
    reference: &Path,
    program_rom: Vec<u8>,
    scenario: Option<&Path>,
    first: u32,
    last: u32,
    mut fault: impl FnMut(&mut FightMachine),
) -> io::Result<CpuRamOutcome> {
    let mut m = FightMachine::from_fight_checkpoint(reference, first, program_rom)
        .map_err(|e| io::Error::other(format!("fight checkpoint {first} fixture: {e}")))?;
    let mut inputs = P1Inputs::load(scenario)?;
    let mut frames = 0;
    while m.state.frame < last {
        let frame = m.state.frame + 1;
        inputs.apply(&mut m, frame);
        fault(&mut m);
        m.step();
        let frame = m.state.frame;
        let unrecovered = m.unrecovered();
        if !unrecovered.is_empty() {
            return Ok(CpuRamOutcome::Stopped {
                frames,
                frame,
                unrecovered,
            });
        }
        let work_path = reference.join(format!("ram_{frame:06}_work.bin"));
        if !work_path.exists() {
            continue;
        }
        let work = std::fs::read(work_path)?;
        let projected = m.project();
        let slots = slot_bytes().map(|a| ("task slot state / sleep", a, a + 1));
        for (name, a, b) in FIGHT_RAM_REGIONS.iter().copied().chain(slots) {
            for addr in a..b {
                let i = (addr - 0xff8000) as usize;
                let native = projected.byte(addr);
                if work[i] != native {
                    return Ok(CpuRamOutcome::Mismatch(format!(
                        "frame {frame}: {name} differs first at 0x{addr:06x}: reference {:02x}, native {native:02x}",
                        work[i]
                    )));
                }
            }
        }
        frames += 1;
    }
    Ok(CpuRamOutcome::Match { frames })
}

/// One-player compatibility wrapper for the shared comparison.
pub fn compare_cpu_ram_with_inputs(
    reference: &Path,
    program_rom: Vec<u8>,
    scenario: Option<&Path>,
    first: u32,
    last: u32,
) -> io::Result<CpuRamOutcome> {
    compare_fight_ram_with_inputs(reference, program_rom, scenario, first, last)
}

/// A row read for the CPU's tables: the table's number, and the row's place
/// in the ROM.
pub type OpponentTableRow = (u32, std::ops::Range<u32>);

/// Run the translated CPU-opponent setup (0x44880 / 0x44860,
/// `Bus::setup_cpu_opponent`) over a copy of a reference work-RAM dump for
/// opponent `stage`, `fight`, `difficulty` and starting-country byte
/// `country` (0xffc006, whose bit 1 is the table variant). Returns the work
/// RAM after the setup and the rows it read.
pub fn cpu_opponent_setup(
    program_rom: Vec<u8>,
    work_dump: &[u8],
    stage: u8,
    fight: u8,
    difficulty: u8,
    country: u8,
) -> Option<(Vec<u8>, Vec<OpponentTableRow>)> {
    let mut program = Program::from_fixture(program_rom, work_dump)?;
    let gfx = work_dump[0x682];
    let mut state = MachineState::new(
        vec![0; 0x1000],
        vec![0; 0x800],
        0,
        0,
        gfx,
        gfx & 4 != 0,
        0xff,
        0,
    );
    let mut bus = program.bus(&mut state);
    for (a, v) in [
        (0xffc003, stage),
        (0xffc004, fight),
        (0xffc007, difficulty),
        (0xffc006, country),
    ] {
        bus.poke(a, v);
    }
    let rows = bus.opponent_table_rows();
    bus.setup_cpu_opponent();
    Some((program.project().work, rows))
}

/// The round-timer task's memory (0xff8e16..0xff8e36: flags, TIME digits,
/// frame counter, round-time setting, the four score-tally counters).
pub const TIMER_RAM: (u32, u32) = (0xff8e16, 0xff8e36);

/// One pass of the translated round-timer task (`tasks::round_timer`) over
/// a copy of a reference work-RAM dump; returns the dump with the pass
/// applied. With the dump of frame f-1 this predicts the task's memory at
/// frame f: the task runs first in slot order, so what the other tasks
/// wrote in frame f-1 is what it sees.
pub fn timer_pass(program_rom: Vec<u8>, work_dump: &[u8]) -> Option<Vec<u8>> {
    let mut program = Program::from_fixture(program_rom, work_dump)?;
    let gfx = work_dump[0x682];
    let mut state = MachineState::new(
        vec![0; 0x1000],
        vec![0; 0x800],
        0,
        0,
        gfx,
        gfx & 4 != 0,
        0xff,
        0,
    );
    sf_engine::tasks::round_timer(&mut program.bus(&mut state));
    Some(program.project().work)
}

/// Run the versus movement interval and write the native
/// capture.
pub fn run_versus_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
) -> io::Result<u64> {
    run_versus_scene(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        scenario_path,
        VERSUS_LAST,
    )
}

/// Run the versus crouch interval and write the native capture.
pub fn run_crouch_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
) -> io::Result<u64> {
    run_versus_scene(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        scenario_path,
        CROUCH_LAST,
    )
}

/// Run the versus jump interval and write the native capture.
pub fn run_jump_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
) -> io::Result<u64> {
    run_versus_scene(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        scenario_path,
        JUMP_LAST,
    )
}

/// Run the versus light-punch interval and write the native
/// capture.
pub fn run_punch_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
) -> io::Result<u64> {
    run_versus_scene(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        scenario_path,
        PUNCH_LAST,
    )
}

/// Run one-player play (P1 idle) from a fight checkpoint `first` of a
/// reference capture through `last` and write the native capture. The row of
/// `first` is the fixture state; its screen hash (which the reference takes
/// from the previous frame's render) is not comparable, so comparisons start
/// at `first + 1`.
pub fn run_cpu_fight_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    first: u32,
    last: u32,
) -> io::Result<u64> {
    run_cpu_fight_capture_with_inputs(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        None,
        first,
        last,
    )
}

/// Capture either fight mode on the shared machine from any checkpoint.
pub fn run_fight_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario: Option<&Path>,
    first: u32,
    last: u32,
) -> io::Result<u64> {
    let mut machine =
        FightMachine::from_fight_checkpoint(fixture_capture, first, assets.maincpu.clone())
            .map_err(|e| io::Error::other(format!("fight checkpoint {first} fixture: {e}")))?;
    let mut inputs = P1Inputs::load(scenario)?;
    let scenario_checkpoints: std::collections::BTreeSet<u32> = match scenario {
        Some(p) => sf_compare::scenario::load_scenario(p)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e.to_string()))?
            .checkpoints
            .into_iter()
            .map(|c| c as u32)
            .collect(),
        None => std::collections::BTreeSet::new(),
    };
    let frames = drive_filtered(
        &mut machine,
        assets,
        out_dir,
        scenario_id,
        first,
        last,
        |frame| {
            scenario.is_none()
                || scenario_checkpoints.contains(&frame)
                || fixture_capture
                    .join(format!("ram_{frame:06}_work.bin"))
                    .exists()
        },
        |m, frame| inputs.apply(m, frame),
    )?;
    let unrecovered = machine.unrecovered();
    if !unrecovered.is_empty() {
        return Err(io::Error::other(format!(
            "run reached untranslated original branches: {unrecovered:05x?}"
        )));
    }
    Ok(frames)
}

/// One-player compatibility wrapper for the shared capture path.
pub fn run_cpu_fight_capture_with_inputs(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario: Option<&Path>,
    first: u32,
    last: u32,
) -> io::Result<u64> {
    run_fight_capture(
        fixture_capture,
        assets,
        out_dir,
        scenario_id,
        scenario,
        first,
        last,
    )
}

/// Run the CPU-decision interval and write the native capture.
/// P1 is idle in this scenario, so no input schedule is read.
pub fn run_cpu_capture(
    fixture_capture: &Path,
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
) -> io::Result<u64> {
    let mut machine = CpuMachine::from_checkpoint_2389(fixture_capture, assets.maincpu.clone())
        .map_err(|e| io::Error::other(format!("checkpoint-2389 fixture: {e}")))?;
    let frames = drive(
        &mut machine,
        assets,
        out_dir,
        scenario_id,
        CPU_FIRST,
        CPU_LAST,
        |_, _| {},
    )?;
    let unrecovered = machine.unrecovered();
    if !unrecovered.is_empty() {
        let list: Vec<String> = unrecovered.iter().map(|a| format!("0x{a:05x}")).collect();
        return Err(io::Error::other(format!(
            "run reached untranslated original branches: {}",
            list.join(", ")
        )));
    }
    Ok(frames)
}

impl SceneMachine for PowerOnMachine {
    fn state(&self) -> &MachineState {
        &self.state
    }
    fn scene(&self) -> sf_video::scene::SceneState {
        self.scene()
    }
    fn dsw(&self) -> (u16, u16) {
        PowerOnMachine::dsw(self)
    }
    fn step(&mut self) {
        PowerOnMachine::step(self);
    }
}

/// Run the power-on machine from frame 0 through `last` and write the native
/// capture.
pub fn run_power_on_capture(
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    last: u32,
) -> io::Result<u64> {
    let mut machine = PowerOnMachine::new(assets.maincpu.clone());
    let frames = drive(
        &mut machine,
        assets,
        out_dir,
        scenario_id,
        0,
        last,
        |_, _| {},
    )?;
    let unrecovered = machine.unrecovered();
    if !unrecovered.is_empty() {
        return Err(io::Error::other(format!(
            "run reached untranslated original branches: {unrecovered:05x?}"
        )));
    }
    Ok(frames)
}

/// Run the power-on machine with DIP switches and inputs loaded from
/// `scenario_path` from frame 0 through `last` and write the native capture.
pub fn run_power_on_scenario_capture(
    assets: &Assets,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
    last: u32,
) -> io::Result<u64> {
    let mut machine = PowerOnMachine::from_scenario(assets.maincpu.clone(), scenario_path)?;
    let mut inputs = P1Inputs::load(Some(scenario_path))?;
    let frames = drive(
        &mut machine,
        assets,
        out_dir,
        scenario_id,
        0,
        last,
        |m, frame| inputs.apply_power_on(m, frame),
    )?;
    let unrecovered = machine.unrecovered();
    if !unrecovered.is_empty() {
        return Err(io::Error::other(format!(
            "run reached untranslated original branches: {unrecovered:05x?}"
        )));
    }
    Ok(frames)
}

/// Like [`run_power_on_scenario_capture`], writing checkpoint artifacts only on
/// frames where `reference_capture` has a checkpoint dump (`ram_NNNNNN_work.bin`).
pub fn run_power_on_scenario_capture_for_reference(
    assets: &Assets,
    reference_capture: &Path,
    out_dir: &Path,
    scenario_id: &str,
    scenario_path: &Path,
    last: u32,
) -> io::Result<u64> {
    let mut machine = PowerOnMachine::from_scenario(assets.maincpu.clone(), scenario_path)?;
    let mut inputs = P1Inputs::load(Some(scenario_path))?;
    let frames = drive_filtered(
        &mut machine,
        assets,
        out_dir,
        scenario_id,
        0,
        last,
        |frame| {
            reference_capture
                .join(format!("ram_{frame:06}_work.bin"))
                .exists()
        },
        |m, frame| inputs.apply_power_on(m, frame),
    )?;
    let unrecovered = machine.unrecovered();
    if !unrecovered.is_empty() {
        return Err(io::Error::other(format!(
            "run reached untranslated original branches: {unrecovered:05x?}"
        )));
    }
    Ok(frames)
}

/// Run the power-on machine with DIP switches and inputs loaded from
/// `scenario_path` from frame 0 through `last`, calling `observe` at frame 0
/// and after every frame produced through `last`. Stops at
/// the first untranslated original branch before observing that frame,
/// returning the frame where it stopped and the branches reached.
pub fn observe_power_on_scenario(
    program_rom: Vec<u8>,
    scenario_path: &Path,
    last: u32,
    observe: impl FnMut(&PowerOnMachine),
) -> io::Result<(u32, Vec<u32>)> {
    observe_power_on_scenario_with(PowerOnMachine::from_scenario(program_rom, scenario_path)?, scenario_path, last, observe)
}

/// [`observe_power_on_scenario`] on `m`, a machine at power-on with the
/// scenario's DIP words.
pub fn observe_power_on_scenario_with(
    mut m: PowerOnMachine,
    scenario_path: &Path,
    last: u32,
    mut observe: impl FnMut(&PowerOnMachine),
) -> io::Result<(u32, Vec<u32>)> {
    let mut inputs = P1Inputs::load(Some(scenario_path))?;
    observe(&m);
    while m.state.frame < last {
        let frame = m.state.frame + 1;
        inputs.apply_power_on(&mut m, frame);
        m.step();
        let unrecovered = m.unrecovered();
        if !unrecovered.is_empty() {
            return Ok((m.state.frame, unrecovered));
        }
        observe(&m);
    }
    Ok((m.state.frame, Vec::new()))
}

/// Like [`observe_power_on_scenario`], continuing through `last` when a child
/// task slot hits an untranslated entry so a multi-item scenario can record the
/// exact frame and address of each untranslated entry reached.
pub fn observe_power_on_scenario_through(
    program_rom: Vec<u8>,
    scenario_path: &Path,
    last: u32,
    mut observe: impl FnMut(&PowerOnMachine),
) -> io::Result<(u32, Vec<u32>)> {
    let mut m = PowerOnMachine::from_scenario(program_rom, scenario_path)?;
    let mut inputs = P1Inputs::load(Some(scenario_path))?;
    observe(&m);
    while m.state.frame < last {
        let frame = m.state.frame + 1;
        inputs.apply_power_on(&mut m, frame);
        m.step();
        observe(&m);
    }
    Ok((m.state.frame, m.unrecovered()))
}

/// Run the power-on machine from frame 0 through `last`, calling `observe`
/// at frame 0 and after every frame produced through `last`. Stops at the
/// first untranslated original branch before observing that frame, returning
/// the frame where it stopped and the branches reached.
pub fn observe_power_on(
    program_rom: Vec<u8>,
    last: u32,
    observe: impl FnMut(&PowerOnMachine),
) -> (u32, Vec<u32>) {
    observe_power_on_with_io(program_rom, sf_engine::tasks::Io::idle(), last, observe)
}

/// [`observe_power_on`] with the given cabinet I/O and DIP switch words.
pub fn observe_power_on_with_io(
    program_rom: Vec<u8>,
    io: sf_engine::tasks::Io,
    last: u32,
    mut observe: impl FnMut(&PowerOnMachine),
) -> (u32, Vec<u32>) {
    let mut m = PowerOnMachine::with_io(program_rom, io);
    observe(&m);
    while m.state.frame < last {
        m.step();
        let unrecovered = m.unrecovered();
        if !unrecovered.is_empty() {
            return (m.state.frame, unrecovered);
        }
        observe(&m);
    }
    (m.state.frame, Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Regression: the scenario mapping must not swap the directions —
    /// `p1_right` schedules the machine's right input, `p1_left` the left,
    /// `p1_down` the down input, `p1_up` the up input. (A right/left swap
    /// here shifted the native walk 24px from the reference: the right
    /// frame's +8 became the left frame's -16.)
    #[test]
    fn direction_events_map_press_names_to_their_own_input() {
        let scenario = r#"{
            "inputs": [
                {"press": "p1_right", "frame": 2460, "hold_frames": 70},
                {"press": "p1_left", "frame": 2600, "hold_frames": 450},
                {"press": "p1_down", "frame": 2700, "hold_frames": 120},
                {"press": "p1_up", "frame": 2900, "hold_frames": 12},
                {"press": "coin1", "frame": 1450, "hold_frames": 2}
            ]
        }"#;
        let dir = ScratchDir::new("sf-engine-test-scenario");
        std::fs::create_dir_all(&*dir).unwrap();
        let path = dir.join("scenario.json");
        std::fs::write(&path, scenario).unwrap();
        let events = versus_direction_events(&path).unwrap();
        assert_eq!(events.len(), 10, "press+release per direction and coin1");
        assert_eq!(
            events[0],
            DirectionEvent {
                frame: 1450,
                control: Direction::Coin1,
                p2: false,
                held: true
            },
            "coin1 presses coin1"
        );
        assert_eq!(
            events[1],
            DirectionEvent {
                frame: 1452,
                control: Direction::Coin1,
                p2: false,
                held: false
            },
            "coin1 releases coin1 at frame+hold"
        );
        assert_eq!(
            events[2],
            DirectionEvent {
                frame: 2460,
                control: Direction::Right,
                p2: false,
                held: true
            },
            "p1_right presses right"
        );
        assert_eq!(
            events[3],
            DirectionEvent {
                frame: 2530,
                control: Direction::Right,
                p2: false,
                held: false
            },
            "p1_right releases right at frame+hold"
        );
        assert_eq!(
            events[4],
            DirectionEvent {
                frame: 2600,
                control: Direction::Left,
                p2: false,
                held: true
            },
            "p1_left presses left"
        );
        assert_eq!(
            events[5],
            DirectionEvent {
                frame: 2700,
                control: Direction::Down,
                p2: false,
                held: true
            },
            "p1_down presses down"
        );
        assert_eq!(
            events[6],
            DirectionEvent {
                frame: 2820,
                control: Direction::Down,
                p2: false,
                held: false
            },
            "p1_down releases at frame+hold"
        );
        assert_eq!(
            events[7],
            DirectionEvent {
                frame: 2900,
                control: Direction::Up,
                p2: false,
                held: true
            },
            "p1_up presses up"
        );
        assert_eq!(
            events[8],
            DirectionEvent {
                frame: 2912,
                control: Direction::Up,
                p2: false,
                held: false
            },
            "p1_up releases at frame+hold"
        );
        assert_eq!(
            events[9],
            DirectionEvent {
                frame: 3050,
                control: Direction::Left,
                p2: false,
                held: false
            },
            "p1_left releases left at frame+hold"
        );
    }

    /// Tests in one process make these at the same moment, and the
    /// clock can give them the same reading.
    #[test]
    fn scratch_dirs_made_in_one_process_never_share_a_name() {
        let made: Vec<ScratchDir> = (0..200).map(|_| ScratchDir::new("sf-engine-test-same")).collect();
        for (i, one) in made.iter().enumerate() {
            assert!(made[..i].iter().all(|other| **other != **one), "{} twice", one.display());
        }
    }

    #[test]
    fn scenario_dsw_loads_dip_words_and_queue_sound_filters_read_live_dsw1() {
        let dir = ScratchDir::new("sf-engine-test-dsw");
        std::fs::create_dir_all(&*dir).unwrap();
        let path = dir.join("scenario.json");
        std::fs::write(
            &path,
            r#"{
                "machine": {
                    "set": "sf",
                    "dipswitches": {
                        "Coin A": "2C_1C",
                        "Coin B": "1C_6C",
                        "Number of Countries Selected": "4"
                    }
                }
            }"#,
        )
        .unwrap();
        assert_eq!(scenario_dsw(&path).unwrap(), (0xdfda, 0xfbff));

        let mut program = Program::power_on(vec![0; 0x60000]);
        let mut state = MachineState::new(
            vec![0; 0x1000],
            vec![0; 0x800],
            0,
            0,
            0,
            false,
            0xff,
            0,
        );
        // Attract Music Off (bit 9 = 0 in DSW1): drops 0x28..=0x3e, keeps 0x27 and 0x3f.
        {
            let mut bus = program.bus_with_dsw1(&mut state, 0xdfff & !0x0200);
            bus.poke(0xff8003, 0xff);
            bus.queue_sound(0x28);
            assert_eq!(
                bus.peek_word(0xff8660),
                0,
                "0x28 dropped when Attract Music is Off"
            );
            bus.queue_sound(0x27);
            assert_eq!(bus.peek_word(0xff8660), 2, "0x27 queued when Attract Music is Off");
            bus.queue_sound(0x3f);
            assert_eq!(bus.peek_word(0xff8660), 4, "0x3f queued when Attract Music is Off");
        }
        // Demo Sounds Off (bit 13 = 1 in DSW1): drops commands in demo mode (0xff8003 == 0).
        {
            let mut bus = program.bus_with_dsw1(&mut state, 0xdfff | 0x2000);
            bus.poke(0xff8003, 0);
            bus.queue_sound(0x01);
            assert_eq!(
                bus.peek_word(0xff8660),
                4,
                "0x01 dropped in demo mode when Demo Sounds is Off"
            );
            bus.poke(0xff8003, 0xff);
            bus.queue_sound(0x01);
            assert_eq!(bus.peek_word(0xff8660), 6, "0x01 queued outside demo mode");
        }
    }
}
