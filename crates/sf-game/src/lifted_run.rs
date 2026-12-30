//! The `--lifted` run (DF6, #448), a developer switch: the 1987 game boots
//! from reset on the lifted engine (`decomp/crates`) in the shipped host.
//! The window, its pacing, the picture path and the player's look are the
//! game's own; the keys and pads come from the player's bindings file; the
//! sound is the lifted sound library's, with no ymfm in the path. There are
//! no menus: the DIP switches are the cabinet's defaults, the optional
//! fixes only sf1-decomp has are off, and holding Esc for one second (or
//! closing the window) quits. The log tells the fight (where the game is,
//! each round and match won) from the engine's read model (SM1, #455).

use std::time::Duration;

use sf_engine::front::settings::Settings;
use sf_host::bindings::BindingsTable;
use sf_host::gpu_window::{Driver, VideoMode, WindowState};
use sf_host::input::{claim_note, frame_inputs, PadClaims};
use sf_host::keys::Keyboard;
use sf_host::lifted::read::ReadModel;
use sf_host::lifted::{fight_notes, LiftedGame};
use sf_host::lifted_sound::{Audio, GameSound};
use sf_host::log::Log;
use sf_host::look::{LookEvent, LookRequest};
use sf_host::pacing::PresentStats;
use sf_host::pads::PadReader;
use sf_video::render::Frame;

/// How long Esc is held to quit, in frames (as the 1987 cabinet's hold).
pub const HOLD_FRAMES: u32 = sf_engine::front::faithful::HOLD_FRAMES;

/// The lifted game behind the window.
pub struct LiftedRun {
    pub game: LiftedGame,
    pub audio: Option<Audio>,
    pub log: Log,
    pub bindings: BindingsTable,
    pub settings: Settings,
    pub pads: PadReader,
    pub claims: PadClaims,
    pub video: VideoMode,
    pub look: Option<LookRequest>,
    pub frame: Frame,
    /// The fight as last read, through the lifted engine's read model
    /// (ADR-0038): the log says what changes in it.
    pub seen: ReadModel,
    /// Frames Esc has been held.
    pub held: u32,
    /// When the last pacing line was logged, and the window's counts then.
    pub paced: Option<(Duration, PresentStats)>,
}

/// How often the log says how the run is paced.
pub const PACING_EVERY: Duration = Duration::from_secs(10);

impl LiftedRun {
    /// Every [`PACING_EVERY`], a log line with the refresh, the pacing and
    /// the game frames a second since the last line.
    fn report_pacing(&mut self, window: &WindowState) {
        let (since, stats) = *self.paced.get_or_insert((window.elapsed, window.stats));
        let seconds = window.elapsed.saturating_sub(since).as_secs_f64();
        if seconds < PACING_EVERY.as_secs_f64() {
            return;
        }
        let fps = (window.stats.frames - stats.frames) as f64 / seconds;
        let presents = (window.stats.presents - stats.presents) as f64 / seconds;
        let refresh = window.refresh_hz.map_or("unknown".to_owned(), |hz| format!("{hz:.2} Hz"));
        self.log.line(
            "pacing",
            &format!(
                "{refresh} ({:?}): {fps:.2} game fps, {presents:.1} presents/s over {seconds:.1} s",
                window.pacing
            ),
        );
        self.paced = Some((window.elapsed, window.stats));
    }

    /// Open the sound device for `sound`, logging why when there is none.
    pub fn open_audio(sound: GameSound, log: &mut Log) -> Option<Audio> {
        match Audio::open(sound) {
            Ok(audio) => {
                log.line("audio", "lifted sound library on the default output device");
                Some(audio)
            }
            Err(e) => {
                log.line("audio", &format!("no sound: {e}"));
                None
            }
        }
    }
}

impl Driver for LiftedRun {
    fn frame_rate(&self) -> sf_host::pacing::FrameRate {
        sf_host::pacing::BOARD_RATE
    }

    fn step(&mut self, keyboard: &mut Keyboard, window: &WindowState) -> bool {
        self.report_pacing(window);
        let pad_frame = self.pads.poll();
        keyboard.take_typed();
        for note in self.pads.take_notes() {
            self.log.line("pads", &note);
        }
        for (side, pad) in self.claims.take_new() {
            let name = self.pads.name(pad).unwrap_or("unnamed pad");
            self.log.line("pads", &claim_note(side, pad, name));
        }
        let inputs = frame_inputs(keyboard, &self.bindings, self.settings.devices, &pad_frame, &mut self.claims);
        self.held = if inputs.menu.back { self.held + 1 } else { 0 };
        if self.held >= HOLD_FRAMES {
            self.log.line("lifted", &format!("Esc held: quitting at frame {}", self.game.frame()));
            return false;
        }
        let latch = self.game.step(&inputs);
        if let Some(audio) = &self.audio {
            audio.push(latch);
        }
        let now = self.game.read();
        for note in fight_notes(&self.seen, &now) {
            self.log.line("fight", &note);
        }
        self.seen = now;
        self.frame = self.game.picture();
        true
    }

    fn frame(&self) -> &Frame {
        &self.frame
    }

    fn video(&self) -> VideoMode {
        self.video
    }

    fn note(&mut self, line: &str) {
        self.log.line("window", line);
    }

    fn look(&self) -> Option<&LookRequest> {
        self.look.as_ref()
    }

    fn look_event(&mut self, event: LookEvent) {
        self.log.line("looks", &format!("{event:?}"));
    }
}
