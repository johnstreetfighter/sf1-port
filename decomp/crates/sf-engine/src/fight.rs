//! The shared versus and one-player fight machine. A captured
//! fight-loop checkpoint supplies the video, palette, object RAM, task stacks
//! and translated program state; the same implementation accepts both
//! players' controls in every mode.
//!
//! Each frame runs the Freeze-aware vblank suffix, then the ready tasks in
//! slot order. The fight loop dispatches both fighters, CPU decisions when
//! present, effects, camera and TIME updates on the translated routines in
//! [`crate::fighter`]. No separate versus or CPU state machine remains.

use crate::fighter::Program;
use crate::fighters::state::FighterSlot;
use crate::machine::MachineState;
use crate::tasks::{self, Io, Scheduler};

/// One fight-loop checkpoint of a recording: its frame, the video, palette
/// and work RAM dumps (work RAM with object RAM at 0x6000), the sound latch
/// at the end of the frame, and the DIP switch words.
pub struct CheckpointDumps {
    pub frame: u32,
    pub videoram: Vec<u8>,
    pub paletteram: Vec<u8>,
    pub work: Vec<u8>,
    pub latch: u8,
    pub dsw: (u16, u16),
}

/// Deterministic full-session state snapshot of a [`FightMachine`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FightSnapshot {
    pub state: MachineState,
    pub game: crate::state::GameState,
    pub unrecovered: std::collections::BTreeSet<u32>,
    pub effect_stream_calls: std::collections::BTreeSet<u32>,
    pub match_config: crate::config::MatchConfig,
    pub fix_state: crate::config::FixState,
    pub rules: crate::rules::RulesState,
    /// The fighters the fight reads, shared with the machine saved.
    pub book: crate::fighter_data::SharedBook,
    pub scheduler: Scheduler,
    pub p1_directions: [bool; 4],
    pub p1_buttons: [bool; 6],
    pub p2_directions: [bool; 4],
    pub p2_buttons: [bool; 6],
    pub coin1: bool,
    pub coin2: bool,
    pub system: u16,
    pub dsw1: u16,
    pub dsw2: u16,
    pub held_vblank: Option<tasks::HeldVblank>,
    pub latch_writes: Vec<tasks::LatchWrite>,
}

/// Versus and one-player play on one machine, including a versus winner's
/// carry-over into the following CPU fight.
#[derive(Clone)]
pub struct FightMachine {
    pub state: MachineState,
    program: Program,
    scheduler: Scheduler,
    /// P1's logical directions (right, left, down, up) and attack buttons
    /// (LP, MP, HP, LK, MK, HK) for the frame about to be produced; all
    /// released unless a scenario sets them.
    p1_directions: [bool; 4],
    p1_buttons: [bool; 6],
    p2_directions: [bool; 4],
    p2_buttons: [bool; 6],
    coin1: bool,
    coin2: bool,
    system: u16,
    dsw1: u16,
    dsw2: u16,
    /// The vblank handler held at a port read (the Freeze spin at 0x3b100,
    /// the palette repeat at 0x3b3a2), with its cycles so far; `None`
    /// outside them.
    held_vblank: Option<tasks::HeldVblank>,
    /// Every sound-latch write in the current frame; empty while frozen and
    /// two entries on release (interrupted suffix, then held vblank).
    latch_writes: Vec<tasks::LatchWrite>,
}

impl FightMachine {
    /// Start from a captured fight-loop checkpoint, in versus or a
    /// one-player mode; both players' inputs are accepted in every mode.
    /// The write-only scroll registers come from their work-RAM copies
    /// (fg_scroll 0xffc680, bg_scroll 0xffc682), gfxctrl from its copy
    /// 0xff8682, coin_ctrl from its copy 0xff8684, and the tasks' positions
    /// from their stacks. `sf-scenario` reads the dumps from a capture.
    pub fn from_checkpoint(dumps: CheckpointDumps, program_rom: Vec<u8>) -> Result<Self, String> {
        let CheckpointDumps { frame, videoram, paletteram, work, latch, dsw: (dsw1, dsw2) } = dumps;
        let program = Program::from_fixture(program_rom, &work).ok_or("short work dump")?;
        let reg = |a: usize| u16::from_be_bytes([work[a], work[a + 1]]);
        let gfxctrl = work[0x682];
        let mut state = MachineState::new(
            videoram,
            paletteram,
            reg(0x4682),
            reg(0x4680),
            gfxctrl,
            gfxctrl & 4 != 0,
            latch,
            frame,
        );
        state.coin_ctrl = reg(0x684);
        Ok(FightMachine {
            state,
            scheduler: Scheduler::from_fixture(&work)?,
            program,
            p1_directions: [false; 4],
            p1_buttons: [false; 6],
            p2_directions: [false; 4],
            p2_buttons: [false; 6],
            coin1: false,
            coin2: false,
            system: Io::idle().system,
            dsw1,
            dsw2,
            held_vblank: None,
            latch_writes: Vec::new(),
        })
    }

    /// Current DIP switch words (`DSW1`, `DSW2`).
    pub fn dsw(&self) -> (u16, u16) {
        (self.dsw1, self.dsw2)
    }

    /// Sound-latch writes produced by the current frame, in bus order. On a
    /// Freeze release the second write's cycles are cumulative from the
    /// interrupted suffix's cycle origin, so their difference is the full
    /// post-write / held-vblank interval.
    pub fn latch_writes(&self) -> &[tasks::LatchWrite] {
        &self.latch_writes
    }

    /// Active task slots and their current entry addresses.
    pub fn task_positions(&self) -> Vec<(u32, u32)> {
        self.scheduler.positions()
    }

    /// Original addresses of untranslated branches reached so far.
    pub fn unrecovered(&self) -> Vec<u32> {
        self.program.unrecovered.iter().copied().collect()
    }

    /// Target addresses of effect `0xff` stream calls (`0x42dd2`) reached so far.
    pub fn effect_stream_calls(&self) -> Vec<u32> {
        self.program.effect_stream_calls.iter().copied().collect()
    }

    /// The RAM projection: the work and object RAM in the original's
    /// layout, for the comparisons with MAME. Test code only.
    pub fn project(&self) -> crate::projection::Projection {
        self.program.project()
    }

    /// The renderer's view of the current state.
    pub fn scene(&self) -> sf_video::scene::SceneState {
        self.state.scene(&self.program.game)
    }

    /// Write one byte in work RAM (`0xff8000..=0xffdfff`), for branch and
    /// fault-injection tests.
    pub fn set_work_byte(&mut self, addr: u32, val: u8) {
        self.program.set_bytes(&mut self.state, addr, &[val]);
    }

    /// Write bytes of the object RAM, by their offset in it.
    pub fn set_object_bytes(&mut self, offset: usize, bytes: &[u8]) {
        self.program
            .set_object_bytes(&mut self.state, offset, bytes);
    }

    /// Set P1's logical direction inputs for the frame about to be
    /// produced (sampled at its vblank, as on the versus machine).
    pub fn set_p1_direction(&mut self, right: bool, left: bool, down: bool, up: bool) {
        self.p1_directions = [right, left, down, up];
    }

    /// Set P1's six attack-button levels (LP, MP, HP, LK, MK, HK).
    pub fn set_p1_buttons(&mut self, buttons: [bool; 6]) {
        self.p1_buttons = buttons;
    }

    /// Set P2's logical direction inputs (for IN1 readback in 1P sessions).
    pub fn set_p2_direction(&mut self, right: bool, left: bool, down: bool, up: bool) {
        self.p2_directions = [right, left, down, up];
    }

    /// Set P2's six attack-button levels (LP, MP, HP, LK, MK, HK).
    pub fn set_p2_buttons(&mut self, buttons: [bool; 6]) {
        self.p2_buttons = buttons;
    }

    /// Set the live DIP switch words (`DSW1`, `DSW2`) from a scenario.
    pub fn set_dsw(&mut self, dsw1: u16, dsw2: u16) {
        self.dsw1 = dsw1;
        self.dsw2 = dsw2;
    }

    /// Set the cabinet `SYSTEM` port word (`0xc0000c`, active low; bit 0 = P1
    /// start, bit 1 = P2 start, bit 2 = service1).
    pub fn set_system(&mut self, system: u16) {
        self.system = system;
    }

    /// Set the logical cabinet inputs (`IN0` bits 0–1 = `coin1`/`coin2`,
    /// `SYSTEM` bits 0–2 = `start1`/`start2`/`service1`, active low).
    pub fn set_cabinet_inputs(
        &mut self,
        coin1: bool,
        coin2: bool,
        start1: bool,
        start2: bool,
        service1: bool,
    ) {
        self.coin1 = coin1;
        self.coin2 = coin2;
        let mut sys = Io::idle().system;
        for (held, mask) in [(start1, 0x0001), (start2, 0x0002), (service1, 0x0004)] {
            if held {
                sys &= !mask;
            }
        }
        self.system = sys;
    }

    /// This frame's hardware inputs from the logical ones: the active-low
    /// P2 : P1 bytes of IN1 (directions bits 0-3 / 8-11, LP 0x10, MP 0x20,
    /// LK 0x40, MK 0x80) and coin1 / coin2 / HP / HK in IN0.
    fn io(&self) -> Io {
        let [r, l, d, u] = self.p1_directions;
        let [lp, mp, hp, lk, mk, hk] = self.p1_buttons;
        let [r2, l2, d2, u2] = self.p2_directions;
        let [lp2, mp2, hp2, lk2, mk2, hk2] = self.p2_buttons;
        let mut io = Io {
            system: self.system,
            dsw1: self.dsw1,
            dsw2: self.dsw2,
            ..Io::idle()
        };
        for (held, bit) in [
            (r, 0),
            (l, 1),
            (d, 2),
            (u, 3),
            (lp, 4),
            (mp, 5),
            (lk, 6),
            (mk, 7),
            (r2, 8),
            (l2, 9),
            (d2, 10),
            (u2, 11),
            (lp2, 12),
            (mp2, 13),
            (lk2, 14),
            (mk2, 15),
        ] {
            if held {
                io.in1 &= !(1 << bit);
            }
        }
        for (held, mask) in [
            (self.coin1, 0x01),
            (self.coin2, 0x02),
            (hp, 0x200),
            (hk, 0x04),
            (hp2, 0x400),
            (hk2, 0x100),
        ] {
            if held {
                io.in0 &= !mask;
            }
        }
        io
    }

    /// Advance one frame: produce the end-of-(frame+1) state from the
    /// current logical inputs (released unless set).
    pub fn step(&mut self) {
        self.state.frame += 1;
        self.latch_writes.clear();
        let io = self.io();
        let scheduler = &mut self.scheduler;
        let mut bus = self.program.bus_with_dsw1(&mut self.state, io.dsw1);
        let vblank = tasks::vblank_frame(&mut bus, &io, self.held_vblank);
        self.held_vblank = vblank.held;
        self.latch_writes = vblank.latches;
        if self.held_vblank.is_some() {
            // Still in a holding read (0x3b100 or 0x3b3a2): no new
            // interrupt is accepted, and neither game memory nor the
            // scheduler advances.
            self.state.latch_cycles = 0;
            return;
        }
        scheduler.run(&mut bus, &io);
        match self.latch_writes.last() {
            Some(latch) => {
                self.state.sound_latch = latch.value;
                self.state.latch_cycles = latch.cycles;
            }
            // 0x3b0f0: the handler skipped its work and wrote no latch.
            None => self.state.latch_cycles = 0,
        }
    }

    /// The CPU opponent's entity offset (Retsu).
    pub fn cpu_entity(&self) -> u16 {
        let fighter = self.program.game.players.cpu.fighter;
        fighter.map_or(0, FighterSlot::offset)
    }

    /// The match configuration: which optional fixes are on.
    pub fn match_config(&self) -> &crate::config::MatchConfig {
        &self.program.match_config
    }

    /// Mutable access to the active match configuration.
    pub fn match_config_mut(&mut self) -> &mut crate::config::MatchConfig {
        &mut self.program.match_config
    }

    /// Replace the active [`crate::config::MatchConfig`].
    pub fn set_match_config(&mut self, config: crate::config::MatchConfig) {
        self.program.match_config = config;
        self.program.fix_state.drop_unused(&config.fixes);
        self.program.rules.drop_unused(&config.fixes);
    }

    /// Run a closure with a mutable [`crate::fighter::Bus`] view over the machine's
    /// program ROM, work RAM, and hardware state.
    pub fn with_bus<R>(&mut self, f: impl FnOnce(&mut crate::fighter::Bus<'_>) -> R) -> R {
        let mut bus = self.program.bus_with_dsw1(&mut self.state, self.dsw1);
        f(&mut bus)
    }

    /// Builder: set the active [`crate::config::MatchConfig`].
    pub fn with_match_config(mut self, config: crate::config::MatchConfig) -> Self {
        self.set_match_config(config);
        self
    }

    /// Save a deterministic full-session state snapshot at the current frame boundary.
    pub fn save_snapshot(&self) -> FightSnapshot {
        FightSnapshot {
            state: self.state.clone(),
            game: self.program.game.clone(),
            unrecovered: self.program.unrecovered.clone(),
            effect_stream_calls: self.program.effect_stream_calls.clone(),
            match_config: self.program.match_config,
            fix_state: self.program.fix_state,
            rules: self.program.rules,
            book: self.program.book.clone(),
            scheduler: self.scheduler,
            p1_directions: self.p1_directions,
            p1_buttons: self.p1_buttons,
            p2_directions: self.p2_directions,
            p2_buttons: self.p2_buttons,
            coin1: self.coin1,
            coin2: self.coin2,
            system: self.system,
            dsw1: self.dsw1,
            dsw2: self.dsw2,
            held_vblank: self.held_vblank,
            latch_writes: self.latch_writes.clone(),
        }
    }

    /// Restore a deterministic full-session state snapshot saved by
    /// [`Self::save_snapshot`].
    pub fn restore_snapshot(&mut self, snapshot: &FightSnapshot) {
        self.state = snapshot.state.clone();
        self.program.game.clone_from(&snapshot.game);
        self.program.unrecovered.clone_from(&snapshot.unrecovered);
        self.program
            .effect_stream_calls
            .clone_from(&snapshot.effect_stream_calls);
        self.program.match_config = snapshot.match_config;
        self.program.fix_state = snapshot.fix_state;
        self.program.rules = snapshot.rules;
        self.program.book.clone_from(&snapshot.book);
        self.scheduler = snapshot.scheduler;
        self.p1_directions = snapshot.p1_directions;
        self.p1_buttons = snapshot.p1_buttons;
        self.p2_directions = snapshot.p2_directions;
        self.p2_buttons = snapshot.p2_buttons;
        self.coin1 = snapshot.coin1;
        self.coin2 = snapshot.coin2;
        self.system = snapshot.system;
        self.dsw1 = snapshot.dsw1;
        self.dsw2 = snapshot.dsw2;
        self.held_vblank = snapshot.held_vblank;
        self.latch_writes.clone_from(&snapshot.latch_writes);
    }
}
