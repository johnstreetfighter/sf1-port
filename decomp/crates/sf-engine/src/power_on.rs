//! The whole game from power-on: [`PowerOnMachine`] runs the translated
//! program frame by frame from reset, taking cabinet inputs and giving the
//! frame state, sound-latch writes and save states. It holds no file, OS or
//! capture code; `sf-scenario` drives it against recordings.

use crate::fighter::Program;
use crate::fighter::PlayerId;
use crate::machine::MachineState;

/// Last frame of the power-on boot set-up interval:
/// `0x3c112..0x3c204` overruns frame 6 into frame 7 and sleeps 1 frame at
/// `0x3c20a`, so frame 7 is the last verified frame before `0x3c210` in
/// frame 8.
pub const BOOT_SETUP_LAST: u32 = 7;

/// Last frame of the power-on warning screen and attract title
/// interval: `0..=1647` from power-on with no fixture through the
/// warning typewriter, 240-frame hold, join at frame 794, and title loop up
/// to the attract ranking entry `0x4268c` at frame 1648.
pub const WARNING_TITLE_LAST: u32 = 1647;

/// Deterministic full-session state snapshot of a [`PowerOnMachine`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerOnSnapshot {
    pub state: MachineState,
    pub game: crate::state::GameState,
    pub unrecovered: std::collections::BTreeSet<u32>,
    pub effect_stream_calls: std::collections::BTreeSet<u32>,
    pub match_config: crate::config::MatchConfig,
    pub rules: crate::rules::RulesState,
    /// The fighters the fight reads, shared with the machine saved.
    pub book: crate::fighter_data::SharedBook,
    pub scheduler: crate::tasks::Scheduler,
    pub io: crate::tasks::Io,
    pub held_vblank: Option<crate::tasks::HeldVblank>,
    pub latch_writes: Vec<crate::tasks::LatchWrite>,
}

/// The common authoritative state of a live machine and a saved snapshot.
/// Borrowing this view keeps one schema order without cloning live state.
struct PowerOnGameplay<'a> {
    state: &'a MachineState,
    game: &'a crate::state::GameState,
    match_config: &'a crate::config::MatchConfig,
    rules: &'a crate::rules::RulesState,
    book: &'a crate::fighter_data::SharedBook,
    scheduler: &'a crate::tasks::Scheduler,
    io: &'a crate::tasks::Io,
    held_vblank: &'a Option<crate::tasks::HeldVblank>,
}

impl crate::canonical::Canonical for PowerOnGameplay<'_> {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        let Self {
            state, game, match_config, rules, book, scheduler, io, held_vblank,
        } = self;
        out.tag("PowerOnGameplay.v10");
        state.encode(out);
        game.encode(out);
        match_config.encode(out);
        rules.encode(out);
        book.encode(out);
        scheduler.encode(out);
        io.encode(out);
        held_vblank.encode(out);
    }
}

impl PowerOnSnapshot {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn encode_gameplay(&self, out: &mut crate::canonical::CanonicalHasher) {
        use crate::canonical::Canonical;
        let Self {
            state, game, match_config, rules, book, scheduler, io, held_vblank,
            unrecovered: _, effect_stream_calls: _, latch_writes: _,
        } = self;
        PowerOnGameplay {
            state, game, match_config, rules, book, scheduler, io, held_vblank,
        }.encode(out);
        // Untranslated-address sets are diagnostics.
        // latch_writes is emitted audio history; MachineState's actual latch
        // register/timing remain authoritative and are encoded above.
    }
}

#[cfg(test)]
mod canonical_gameplay_tests {
    use super::{PowerOnMachine, PowerOnSnapshot};
    use crate::canonical::CanonicalHasher;

    fn checksum(machine: &PowerOnMachine) -> u64 {
        let mut out = CanonicalHasher::new();
        machine.encode_gameplay(&mut out);
        out.finish()
    }

    #[test]
    fn canonical_gameplay_tracks_machine_frame_and_matches_a_saved_snapshot() {
        let mut machine = PowerOnMachine::new(Vec::new());
        let original = checksum(&machine);
        machine.state.frame = 1;
        assert_ne!(checksum(&machine), original, "the simulation frame changes gameplay state");
        let mut saved = CanonicalHasher::new();
        machine.save_snapshot().encode_gameplay(&mut saved);
        assert_eq!(checksum(&machine), saved.finish(), "live and saved state use the same encoding");
    }

    #[test]
    fn canonical_gameplay_tracks_state_outside_machine_ram() {
        let mut machine = PowerOnMachine::new(Vec::new());
        let original = machine.save_snapshot();
        let expected = checksum(&machine);
        let changes: [(&str, fn(&mut PowerOnSnapshot)); 20] = [
            ("state in types", |s| s.game.inputs.credits.digits[3] ^= 1),
            ("numeric rules", |s| s.match_config.fixes.recovery_buffer_window += 1),
            ("an SF1+ rule", |s| s.match_config.sf1plus.untechable_sf2_throws = true),
            ("a connected rising special", |s| s.rules.rising_special_connected[0] = true),
            ("a player's style", |s| s.game.players.p1.style = crate::style::Style::ARCADE_1987),
            ("a fighter kept at one sub-HP", |s| s.rules.kept_at_one_sub_hp[1] = true),
            ("rules state", |s| s.rules.recovery_buffer[0] = Some(crate::rules::KeptButton { punch: 0x20, kick: 0, held: 0, commands_done: [false; crate::fighter_data::MOST_COMMANDS], age: 1, special_press: None })),
            ("a cancel window", |s| s.rules.cancels.left[0] = 4),
            ("a throw's tech window", |s| s.rules.throws.tech_window[0] = 4),
            ("a release mark", |s| s.rules.release_marks[0] = true),
            ("a command's release age", |s| s.rules.tracker_release_age[0][2] = 1),
            ("an attack's frames", |s| s.rules.attack_frames[0] = 3),
            ("a reaction's hitstun", |s| s.rules.combo.hitstun[1] = 9),
            ("a guard's blockstun", |s| s.rules.combo.blockstun[0] = 3),
            ("a jump attack's way", |s| {
                s.rules.air_corrections[0][0] = crate::config::AirCorrection { frames: 2, pixels: 8 };
            }),
            ("typed fighters", |s| {
                let mut book = crate::fighter_data::Book::default();
                book.unloaded.push(0x1234);
                s.book = crate::fighter_data::SharedBook::new(book);
            }),
            ("a third fighter", |s| s.game.fighters.third = Some(Default::default())),
            ("input I/O", |s| s.io.in1 ^= 1),
            ("held vblank", |s| s.held_vblank = Some(crate::tasks::HeldVblank { cycles: 1, at: crate::tasks::VblankRead::Freeze })),
            ("scheduler continuation", |s| {
                let mut work = vec![0; 0x8000];
                let slot = (crate::tasks::slot_address(1) - 0xff8000) as usize;
                work[slot] = 8;
                work[slot + 8..slot + 12].copy_from_slice(&0xff9000u32.to_be_bytes());
                work[0x1000 + 60..0x1000 + 64].copy_from_slice(&0x3b5a8u32.to_be_bytes());
                work[0x1000 + 64..0x1000 + 68].copy_from_slice(&0x3eafa_u32.to_be_bytes());
                s.scheduler = crate::tasks::Scheduler::from_fixture(&work).expect("a sleeping fight-loop task");
            }),
        ];
        for (name, change) in changes {
            let mut changed = original.clone();
            change(&mut changed);
            machine.restore_snapshot(&changed);
            assert_ne!(checksum(&machine), expected, "{name} affects future gameplay");
            let mut saved = CanonicalHasher::new();
            changed.encode_gameplay(&mut saved);
            assert_eq!(checksum(&machine), saved.finish(), "{name}: live and saved encoding agree");
        }
    }

    #[test]
    fn canonical_gameplay_ignores_local_diagnostics_and_delivered_audio() {
        let mut machine = PowerOnMachine::new(Vec::new());
        let original = checksum(&machine);
        let mut saved = machine.save_snapshot();
        saved.unrecovered.insert(0x1234);
        saved.effect_stream_calls.insert(0x5678);
        saved.latch_writes.push(crate::tasks::LatchWrite { value: 8, cycles: 10 });
        machine.restore_snapshot(&saved);
        assert_eq!(checksum(&machine), original);
        let mut out = CanonicalHasher::new();
        saved.encode_gameplay(&mut out);
        assert_eq!(out.finish(), original, "saved state excludes the same peer-local fields");
        machine.state.sound_latch = 8;
        assert_ne!(checksum(&machine), original, "the authoritative latch register is not delivery history");
    }
}

/// A power-on Street Fighter machine built from the program ROM alone, with
/// zeroed RAM in every region and no checkpoint fixture.
#[derive(Clone)]
pub struct PowerOnMachine {
    pub state: MachineState,
    program: Program,
    scheduler: crate::tasks::Scheduler,
    io: crate::tasks::Io,
    held_vblank: Option<crate::tasks::HeldVblank>,
    latch_writes: Vec<crate::tasks::LatchWrite>,
}

impl PowerOnMachine {
    pub(crate) fn encode_gameplay(&self, out: &mut crate::canonical::CanonicalHasher) {
        use crate::canonical::Canonical;
        let Self {
            state, program, scheduler, io, held_vblank,
            latch_writes: _,
        } = self;
        let crate::fighter::Program {
            game, match_config, rules, book,
            rom: _, unrecovered: _, effect_stream_calls: _,
        } = program;
        PowerOnGameplay {
            state, game, match_config, rules, book, scheduler, io, held_vblank,
        }.encode(out);
        // The ROM is not rehashed here on every frame, and the typed fighters
        // are hashed by their digest, taken once. Local diagnostics and audio
        // history are excluded.
    }
    /// Construct the power-on machine at frame 0 with default idle cabinet
    /// inputs and DIP switches (`dsw1 = 0xdfff`, `dsw2 = 0xffff`).
    pub fn new(program_rom: Vec<u8>) -> Self {
        Self::with_io(program_rom, crate::tasks::Io::idle())
    }

    /// Construct the power-on machine at frame 0 with the given cabinet I/O
    /// words.
    pub fn with_io(program_rom: Vec<u8>, io: crate::tasks::Io) -> Self {
        let mut state = MachineState::new(
            vec![0; 0x1000],
            vec![0; 0x800],
            0,
            0,
            0,
            false,
            0x00,
            0,
        );
        state.frame = 0;
        PowerOnMachine {
            state,
            program: Program::power_on(program_rom),
            scheduler: crate::tasks::Scheduler::new(),
            io,
            held_vblank: None,
            latch_writes: Vec::new(),
        }
    }

    /// Set P1's logical direction inputs (`IN1` bits 0–3, active low).
    pub fn set_p1_direction(&mut self, right: bool, left: bool, down: bool, up: bool) {
        self.io.in1 |= 0x000f;
        for (held, bit) in [(right, 0), (left, 1), (down, 2), (up, 3)] {
            if held {
                self.io.in1 &= !(1 << bit);
            }
        }
    }

    /// Set P1's six attack-button levels (`LP`, `MP`, `HP`, `LK`, `MK`, `HK`).
    pub fn set_p1_buttons(&mut self, [lp, mp, hp, lk, mk, hk]: [bool; 6]) {
        self.io.in1 |= 0x00f0;
        for (held, bit) in [(lp, 4), (mp, 5), (lk, 6), (mk, 7)] {
            if held {
                self.io.in1 &= !(1 << bit);
            }
        }
        self.io.in0 |= 0x0204;
        for (held, mask) in [(hp, 0x0200), (hk, 0x0004)] {
            if held {
                self.io.in0 &= !mask;
            }
        }
    }

    /// Set P2's logical direction inputs (`IN1` bits 8–11, active low).
    pub fn set_p2_direction(&mut self, right: bool, left: bool, down: bool, up: bool) {
        self.io.in1 |= 0x0f00;
        for (held, bit) in [(right, 8), (left, 9), (down, 10), (up, 11)] {
            if held {
                self.io.in1 &= !(1 << bit);
            }
        }
    }

    /// Set P2's six attack-button levels (`LP`, `MP`, `HP`, `LK`, `MK`, `HK`).
    pub fn set_p2_buttons(&mut self, [lp, mp, hp, lk, mk, hk]: [bool; 6]) {
        self.io.in1 |= 0xf000;
        for (held, bit) in [(lp, 12), (mp, 13), (lk, 14), (mk, 15)] {
            if held {
                self.io.in1 &= !(1 << bit);
            }
        }
        self.io.in0 |= 0x0500;
        for (held, mask) in [(hp, 0x0400), (hk, 0x0100)] {
            if held {
                self.io.in0 &= !mask;
            }
        }
    }

    /// Set the live DIP switch words (`DSW1`, `DSW2`).
    pub fn set_dsw(&mut self, dsw1: u16, dsw2: u16) {
        self.io.dsw1 = dsw1;
        self.io.dsw2 = dsw2;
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
        self.io.in0 |= 0x0003;
        for (held, mask) in [(coin1, 0x0001), (coin2, 0x0002)] {
            if held {
                self.io.in0 &= !mask;
            }
        }
        self.io.system |= 0x0007;
        for (held, mask) in [(start1, 0x0001), (start2, 0x0002), (service1, 0x0004)] {
            if held {
                self.io.system &= !mask;
            }
        }
    }

    /// Sound-latch writes produced by the current frame, in bus order.
    pub fn latch_writes(&self) -> &[crate::tasks::LatchWrite] {
        &self.latch_writes
    }

    /// Advance the machine by one 60 Hz frame.
    ///    /// One 60 Hz frame of the machine.
    ///
    /// Frame 0's vblank occurs while the reset's 6,144-longword RAM clear
    /// (`0x3b018..0x3b01a`, 184,412 cycles > 133,333 1/3 cycles/frame) is
    /// still running with interrupts masked (`SR = $2700`), so MAME's
    /// `irq1_line_hold` holds vblank 0 until `0x3b04a: move #$2000, SR` in
    /// frame 1.
    pub fn step(&mut self) {
        self.state.frame += 1;
        let frame = self.state.frame;
        self.latch_writes.clear();
        let io = self.io;
        let scheduler = &mut self.scheduler;
        let mut bus = self.program.bus_with_dsw1(&mut self.state, io.dsw1);
        let vblank = if frame == 1 {
            crate::tasks::reset(scheduler, &mut bus, &io)
        } else if io.dsw1 & 0x8000 == 0 && frame < crate::tasks::SERVICE_RAM_TEST_DONE_FRAME {
            None
        } else if io.dsw1 & 0x8000 == 0 && frame == crate::tasks::SERVICE_RAM_TEST_DONE_FRAME {
            Some(crate::service::ram_test::finish(scheduler, &mut bus, &io))
        } else {
            let v = crate::tasks::vblank_frame(&mut bus, &io, self.held_vblank);
            if v.held.is_none() {
                scheduler.run(&mut bus, &io);
            }
            Some(v)
        };
        let latch = match vblank {
            Some(v) => {
                self.held_vblank = v.held;
                self.latch_writes = v.latches;
                self.latch_writes.last().copied()
            }
            None => None,
        };
        if latch.is_none() {
            self.state.latch_cycles = 0;
        }
        if let Some(latch) = latch {
            self.state.sound_latch = latch.value;
            self.state.latch_cycles = latch.cycles;
        }
    }

    /// The RAM projection: the work and object RAM in the original's
    /// layout, for the comparisons with MAME. Test code only.
    #[cfg(feature = "projection")]
    pub fn project(&self) -> crate::projection::Projection {
        self.program.project()
    }

    /// The horizontal camera position in stage pixels.
    pub fn camera_x(&self) -> u16 {
        self.program.game.view.camera
    }

    /// The program ROM, for the readers that look up its tables.
    pub fn program_rom(&self) -> &[u8] {
        &self.program.rom
    }

    /// Current DIP switch words (`DSW1`, `DSW2`).
    pub fn dsw(&self) -> (u16, u16) {
        (self.io.dsw1, self.io.dsw2)
    }

    /// The task asleep in `slot`, for the differential harness. Test code
    /// only.
    #[cfg(feature = "seam")]
    pub(crate) fn sleeping_task(&self, slot: crate::scheduler::Slot) -> Option<crate::tasks::Task> {
        let state = self.program.game.system.slots[slot.index()].state;
        let asleep = state == crate::scheduler::state::SlotState::Sleeping;
        self.scheduler.tasks[slot.index()].filter(|_| asleep)
    }

    /// The renderer's view of the current state.
    pub fn scene(&self) -> sf_video::scene::SceneState {
        self.state.scene(&self.program.game)
    }

    /// The RAM (0xff8000-0xffffff), for the differential harness. Test code
    /// only.
    #[cfg(feature = "seam")]
    pub fn ram(&self) -> Vec<u8> {
        self.program.game.ram_image()
    }

    /// Active task slots and their current entry addresses.
    #[cfg(any(test, feature = "projection"))]
    pub fn task_positions(&self) -> Vec<(u32, u32)> {
        self.scheduler.positions()
    }

    /// Untranslated or unverified original 68000 addresses reached so far.
    pub fn unrecovered(&self) -> Vec<u32> {
        self.program.unrecovered.iter().copied().collect()
    }

    /// Target addresses of effect `0xff` stream calls (`0x42dd2`) reached so far.
    pub fn effect_stream_calls(&self) -> Vec<u32> {
        self.program.effect_stream_calls.iter().copied().collect()
    }

    /// Whether the game flow has just ended a match and waits on its wipe:
    /// in versus before the winner carries on against the CPU (or, with no
    /// winner, before the game over); in a one-player game before the next
    /// opponent or the continue. Read-only.
    pub fn match_over(&self) -> bool {
        self.scheduler.match_over()
    }

    /// The read model: the fight at a glance, by name (sf1-port's
    /// ADR-0038). Reading it changes nothing.
    pub fn read(&self) -> crate::read::ReadModel {
        crate::read::ReadModel::of(
            &self.program.game,
            self.scheduler.tasks[1],
            &self.program.rom,
            &self.program.book,
            &self.program.rules,
            &self.program.match_config.fixes,
        )
    }

    /// The match configuration: which optional fixes are on.
    pub fn match_config(&self) -> &crate::config::MatchConfig {
        &self.program.match_config
    }

    /// What our rules keep (read only), such as the recovery buffer's kept
    /// press.
    pub fn rules(&self) -> &crate::rules::RulesState {
        &self.program.rules
    }

    /// Mutable access to the active match configuration.
    pub fn match_config_mut(&mut self) -> &mut crate::config::MatchConfig {
        &mut self.program.match_config
    }

    /// Replace the active [`crate::config::MatchConfig`].
    pub fn set_match_config(&mut self, config: crate::config::MatchConfig) {
        self.program.match_config = config;
        self.program.rules.drop_unused(&config.fixes);
    }

    /// Builder: set the active [`crate::config::MatchConfig`].
    pub fn with_match_config(mut self, config: crate::config::MatchConfig) -> Self {
        self.set_match_config(config);
        self
    }

    /// A fight started directly (sf1-port's SM3, ADR-0039): the machine
    /// boots with the cabinet's `io` and the match's `config` to the
    /// attract mode, begins `start`'s game there with no coin, start button
    /// or select, and runs on to the fight's first frame, where it is
    /// returned. No input is held on the way. `None` if it never gets
    /// there, as when the switches put the cabinet in its service mode.
    pub fn start_fight(
        program_rom: Vec<u8>,
        io: crate::tasks::Io,
        config: crate::config::MatchConfig,
        start: &crate::direct::DirectStart,
    ) -> Option<Self> {
        Self::start(program_rom, io, config, start, [None, None, None], [None; 3], None, None)
    }

    /// The same, with the people's sides seated as `seats` says, P1's and
    /// then P2's; `None` keeps a side's 1987 fighter. Either side can play
    /// any of the twelve, the same one on both sides included, or a fighter
    /// given from outside the ROM, which a copy of the book is given
    /// (ADR-0041). Each runs his moves from the moment the game begins. One
    /// player has no P2 to seat: the CPU plays the route's opponents.
    pub fn start_fight_with(
        program_rom: Vec<u8>,
        io: crate::tasks::Io,
        config: crate::config::MatchConfig,
        start: &crate::direct::DirectStart,
        seats: [Option<crate::direct::Seat>; 2],
    ) -> Option<Self> {
        Self::start_fight_styled(program_rom, io, config, start, seats, [None, None])
    }

    /// The same, with the people's styles named as `styles` says, P1's and
    /// then P2's (sf1-port's ADR-0065); `None` keeps SF1+. A style is seated
    /// while the balanced roster is on. One player has no P2 style to name
    /// either: the CPU is seated in the style of the person he fights.
    pub fn start_fight_styled(
        program_rom: Vec<u8>,
        io: crate::tasks::Io,
        config: crate::config::MatchConfig,
        start: &crate::direct::DirectStart,
        seats: [Option<crate::direct::Seat>; 2],
        styles: [Option<crate::style::Style>; 2],
    ) -> Option<Self> {
        let versus = start.players == crate::direct::Players::Versus;
        assert!(versus || seats[1].is_none(), "one player has no P2 to seat");
        assert!(versus || styles[1].is_none(), "one player has no P2 style to name");
        let [p1, p2] = seats;
        let [style1, style2] = styles;
        Self::start(program_rom, io, config, start, [p1, p2, None], [style1, style2, None], None, None)
    }

    /// The same, with Ryu's and Ken's throws drawn as `drawn` gives them,
    /// each one's poses and throw moves (ADR-0059); one it does not give,
    /// or whose throw does not build, keeps the throw the ROM's poses make.
    pub fn start_fight_drawn(
        program_rom: Vec<u8>,
        io: crate::tasks::Io,
        config: crate::config::MatchConfig,
        start: &crate::direct::DirectStart,
        seats: [Option<crate::direct::Seat>; 2],
        drawn: &[(crate::fighter_data::TournamentFighter, &crate::fighter_data::Poses, &crate::fighter_data::ThrowMoves)],
    ) -> Option<Self> {
        assert!(
            start.players == crate::direct::Players::Versus || seats[1].is_none(),
            "one player has no P2 to seat"
        );
        let book = crate::fighter_data::Book::from_rom_with_art(&program_rom, drawn);
        let [p1, p2] = seats;
        Self::start(program_rom, io, config, start, [p1, p2, None], [None; 3], None, Some(book))
    }

    /// A fight of three (ADR-0043), started directly as [`Self::start_fight`]
    /// starts one: `entrants` seats P1's fighter, P2's and the CPU's, each
    /// on his side and driven by a person or by the CPU. Each side has one
    /// at least, and the CPU drives its own player. The game is a versus
    /// game underneath, the country the CPU's tables come from.
    pub fn start_lineup(
        program_rom: Vec<u8>,
        io: crate::tasks::Io,
        config: crate::config::MatchConfig,
        start: &crate::direct::DirectStart,
        entrants: [crate::direct::Entrant; 3],
    ) -> Option<Self> {
        use crate::direct::{Driver, Side};
        assert_eq!(start.players, crate::direct::Players::Versus, "a fight of three is a versus game");
        assert_eq!(entrants[2].driver, Driver::Cpu, "the CPU drives its own player");
        let sides = entrants.each_ref().map(|e| e.side);
        assert!(
            Side::BOTH.iter().all(|side| sides.contains(side)),
            "each side has a fighter"
        );
        let lineup = crate::lineup::Lineup {
            sides,
            drivers: entrants.each_ref().map(|e| e.driver),
            ranges: Default::default(),
        };
        let seats = entrants.map(|e| Some(e.seat));
        Self::start(program_rom, io, config, start, seats, [None; 3], Some(lineup), None)
    }

    #[allow(clippy::too_many_arguments)]
    fn start(
        program_rom: Vec<u8>,
        io: crate::tasks::Io,
        config: crate::config::MatchConfig,
        start: &crate::direct::DirectStart,
        seats: [Option<crate::direct::Seat>; 3],
        styles: [Option<crate::style::Style>; 3],
        lineup: Option<crate::lineup::Lineup>,
        book: Option<crate::fighter_data::Book>,
    ) -> Option<Self> {
        use crate::direct::{ready, FIGHT_BY, READY_BY};
        let versus = start.players == crate::direct::Players::Versus;
        assert!(start.stage.is_none() || versus, "one player has no stage to choose");
        assert!(start.mirror.is_none() || versus, "one player has no mirror");
        let mut machine = Self::with_io(program_rom, io).with_match_config(config);
        if let Some(book) = book {
            machine.program.book = crate::fighter_data::SharedBook::new(book);
        }
        while !ready(&machine.program.game, &machine.scheduler.tasks) {
            if machine.state.frame == READY_BY {
                return None;
            }
            machine.step();
        }
        let begun = machine.state.frame;
        let mut bus = machine.program.bus_with_dsw1(&mut machine.state, io.dsw1);
        let (flow, then) = crate::flow::start_directly(
            &mut machine.scheduler,
            &mut bus,
            &io,
            start.mode(),
            start.country.route(),
        );
        let crate::tasks::Yield::Sleep(frames) = then else {
            unreachable!("the select's leave sleeps");
        };
        machine.scheduler.sleep_task(&mut bus, 1, crate::tasks::Task::Flow(flow), frames);
        machine.seat(seats, styles);
        machine.program.game.chosen_stage = start.stage;
        machine.program.game.mirror = start.mirror;
        if lineup.is_some() {
            let game = &mut machine.program.game;
            game.lineup = lineup;
            game.fighters.third = Some(Default::default());
        }
        if let Some(random) = start.random {
            random.put(&mut machine.program.game, &mut machine.scheduler.tasks);
        }
        while machine.read().place != crate::read::Place::Fight {
            if machine.state.frame == begun + FIGHT_BY {
                return None;
            }
            machine.step();
        }
        Some(machine)
    }

    /// Seat the players: each a table of the ROM's, or a fighter the book
    /// is given, and in the style named.
    fn seat(&mut self, seats: [Option<crate::direct::Seat>; 3], styles: [Option<crate::style::Style>; 3]) {
        use crate::direct::Seat;
        use crate::fighter_data::MoveTable;
        for (id, style) in PlayerId::ALL.into_iter().zip(styles) {
            if let Some(style) = style {
                self.program.game.players[id].style = style;
            }
        }
        let mut book = None;
        for (id, seat) in PlayerId::ALL.into_iter().zip(seats) {
            let moves = match seat {
                None => continue,
                Some(Seat::Fighter(fighter)) => MoveTable::Rom(fighter.moves()),
                Some(Seat::Given(data)) => book
                    .get_or_insert_with(|| crate::fighter_data::Book::clone(&self.program.book))
                    .give(*data),
            };
            self.program.game.players[id].moves = moves;
        }
        if let Some(book) = book {
            self.program.book = crate::fighter_data::SharedBook::new(book);
        }
    }

    /// The program ROM with these bytes cleared, the typed fighters as they
    /// were loaded: for the proof that a fight reads Ryu and Ken from
    /// their typed data (ADR-0041).
    #[cfg(feature = "projection")]
    pub fn clear_rom(&mut self, ranges: &[std::ops::Range<u32>]) {
        for range in ranges {
            self.program.rom[range.start as usize..range.end as usize].fill(0);
        }
    }

    /// The typed fighters the fight reads, in place of those its ROM gave.
    #[cfg(feature = "projection")]
    pub fn set_book(&mut self, book: crate::fighter_data::Book) {
        self.program.book = crate::fighter_data::SharedBook::new(book);
    }

    /// The random state as it stands, which a direct start can begin its
    /// game with ([`crate::direct::DirectStart::random`]).
    pub fn random_state(&self) -> crate::direct::RandomState {
        crate::direct::RandomState::of(&self.program.game, &self.scheduler.tasks)
    }

    /// A hash of the machine's gameplay state: two machines with the same
    /// hash play on the same.
    pub fn gameplay_hash(&self) -> u64 {
        let mut out = crate::canonical::CanonicalHasher::new();
        self.encode_gameplay(&mut out);
        out.finish()
    }

    /// Save a deterministic full-session state snapshot at the current frame boundary.
    pub fn save_snapshot(&self) -> PowerOnSnapshot {
        PowerOnSnapshot {
            state: self.state.clone(),
            game: self.program.game.clone(),
            unrecovered: self.program.unrecovered.clone(),
            effect_stream_calls: self.program.effect_stream_calls.clone(),
            match_config: self.program.match_config,
            rules: self.program.rules,
            book: self.program.book.clone(),
            scheduler: self.scheduler,
            io: self.io,
            held_vblank: self.held_vblank,
            latch_writes: self.latch_writes.clone(),
        }
    }

    /// Restore a deterministic full-session state snapshot saved by
    /// [`Self::save_snapshot`].
    pub fn restore_snapshot(&mut self, snapshot: &PowerOnSnapshot) {
        self.state = snapshot.state.clone();
        self.program.game.clone_from(&snapshot.game);
        self.program.unrecovered.clone_from(&snapshot.unrecovered);
        self.program
            .effect_stream_calls
            .clone_from(&snapshot.effect_stream_calls);
        self.program.match_config = snapshot.match_config;
        self.program.rules = snapshot.rules;
        self.program.book.clone_from(&snapshot.book);
        self.scheduler = snapshot.scheduler;
        self.io = snapshot.io;
        self.held_vblank = snapshot.held_vblank;
        self.latch_writes.clone_from(&snapshot.latch_writes);
    }
}
