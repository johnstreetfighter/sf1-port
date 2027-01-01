//! What the game program works on: [`Bus`] has its state in types
//! ([`GameState`]), reads the program ROM as data (move tables, frame
//! records, damage tables) and writes the text layer (0x800000), both at
//! the original's addresses. The original's RAM is not here: only
//! [`crate::state`] knows where it has what. No original code is executed.
//! [`Program`] holds the ROM and what the program keeps outside the
//! machine's hardware.
//!
//! Which fighter is in which of the two places is not fixed, since a swap
//! (0x3b852) trades them, so a fighter is always found through its player.
//!
//! A branch no translation covers is not guessed: reaching one records its
//! original address in [`Bus::unrecovered`] and the routine returns, so a
//! run can prove it never left the translated paths (the tests assert the
//! set stays empty).

use std::collections::BTreeSet;

pub use crate::fighters::player::{PlayerId, CPU_STRUCT, P1_STRUCT, P2_STRUCT};
pub use crate::fighters::pose_grid_entries;
pub use crate::fighters::state::FighterSlot;
pub use crate::fighters::values::Move;
use crate::fighters::state::Fighters;
use crate::machine::MachineState;
use crate::rom::Rom;
#[cfg(any(test, feature = "projection"))]
pub use crate::state::address::{
    GAME_MODE, OBJ_BASE, SCENE_MODE, WORK_BASE,
};
use crate::state::GameState;

/// The fighters' entity regions at the fixtures' starts (P1 in 0x400, P2 or
/// the CPU in 0xa00); after a slot swap they are exchanged.
pub const RYU: u16 = 0x400;
pub const KEN: u16 = 0xa00;

/// Program data and state for the translated routines, carried by a
/// scene machine next to its machine-visible state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program {
    /// 0x000000-0x05ffff, read as data.
    pub rom: Vec<u8>,
    /// The fighters the ROM gives as typed data, which the fight reads in
    /// place of their records (ADR-0041), and those given it.
    pub book: crate::fighter_data::SharedBook,
    /// The game's state.
    pub game: GameState,
    /// Original addresses of untranslated branches reached so far.
    pub unrecovered: BTreeSet<u32>,
    /// Target addresses of effect `0xff` stream calls (`0x42dd2`) reached so far.
    pub effect_stream_calls: BTreeSet<u32>,
    /// The optional fixes.
    pub match_config: crate::config::MatchConfig,
    /// What our rules keep ([`crate::rules`]).
    pub rules: crate::rules::RulesState,
}

impl Program {
    /// Power-on state: the program region and cleared state.
    pub fn power_on(rom: Vec<u8>) -> Self {
        let book = crate::fighter_data::Book::from_rom(&rom);
        Program {
            unrecovered: book.unloaded.iter().copied().collect(),
            book: crate::fighter_data::SharedBook::new(book),
            rom,
            game: GameState::default(),
            effect_stream_calls: BTreeSet::new(),
            match_config: crate::config::MatchConfig::faithful(),
            rules: crate::rules::RulesState::default(),
        }
    }

    /// From the program region and a reference work dump (0xff8000-based,
    /// 0x8000 bytes, the object RAM its tail).
    #[cfg(any(test, feature = "projection"))]
    pub fn from_fixture(rom: Vec<u8>, work_dump: &[u8]) -> Option<Self> {
        let ram = work_dump.get(0..0x8000)?;
        let book = crate::fighter_data::Book::from_rom(&rom);
        Some(Program {
            unrecovered: book.unloaded.iter().copied().collect(),
            book: crate::fighter_data::SharedBook::new(book),
            rom,
            game: GameState::load(ram),
            effect_stream_calls: BTreeSet::new(),
            match_config: crate::config::MatchConfig::faithful(),
            rules: crate::rules::RulesState::default(),
        })
    }

    /// What the routines work on: this program data and `state`, with
    /// `dsw1` at the pinned baseline's default (`0xdfff`).
    pub fn bus<'a>(&'a mut self, state: &'a mut MachineState) -> Bus<'a> {
        self.bus_with_dsw1(state, crate::tasks::Io::idle().dsw1)
    }

    /// What the routines work on: this program data and `state`, carrying
    /// the live `dsw1` port word (`0xc00008`).
    pub fn bus_with_dsw1<'a>(&'a mut self, state: &'a mut MachineState, dsw1: u16) -> Bus<'a> {
        Bus {
            rom: Rom(&self.rom),
            book: &self.book,
            game: &mut self.game,
            video: &mut state.videoram,
            fg_scroll: &mut state.fg_scroll,
            bg_scroll: &mut state.bg_scroll,
            gfxctrl: &mut state.gfxctrl,
            flip_screen: &mut state.flip_screen,
            coin_ctrl: &mut state.coin_ctrl,
            palette: &mut state.paletteram,
            dsw1,
            unrecovered: &mut self.unrecovered,
            effect_stream_calls: &mut self.effect_stream_calls,
            fixes: self.match_config.fixes,
            rules: &mut self.rules,
        }
    }
}

/// In tests, refuse an address in the original's RAM: the state is in types,
/// and a routine that still asked by address would miss it.
#[cfg_attr(not(any(test, feature = "projection")), allow(unused_variables))]
fn refuse_ram(a: u32) {
    #[cfg(any(test, feature = "projection"))]
    if a >= WORK_BASE {
        panic!("{a:#08x} is in the original's RAM: the state is in GameState");
    }
}

/// What the translated routines work on.
pub struct Bus<'a> {
    /// 0x000000-0x05ffff (read-only data).
    pub rom: Rom<'a>,
    /// The fighters as typed data.
    pub book: &'a crate::fighter_data::Book,
    /// The game's state.
    pub game: &'a mut GameState,
    /// 0x800000-0x800fff.
    pub video: &'a mut [u8],
    /// The fg_scroll hardware register (0xc00014, write-only).
    pub fg_scroll: &'a mut u16,
    /// The bg_scroll hardware register (0xc00018, write-only).
    pub bg_scroll: &'a mut u16,
    /// The low byte of the write-only register 0xc0001a (layer enables;
    /// its work-RAM copy is 0xff8682).
    pub gfxctrl: &'a mut u8,
    /// `gfxctrl` bit 2 (`sf_state::gfxctrl_w` -> `flip_screen_set(data & 0x04)`).
    pub flip_screen: &'a mut bool,
    /// The write-only coin-control register 0xc00010 (low byte goes to
    /// MAME's `coin_w` at 0xc00011; its work-RAM copy is 0xff8684).
    pub coin_ctrl: &'a mut u16,
    /// 0xb00000-0xb007ff (the palette, written by the vblank's palette
    /// load).
    pub palette: &'a mut [u8],
    /// Live DSW1 port word (0xc00008), read by the sound-queue filters at
    /// 0x3b7cc / 0x3b7f2.
    pub dsw1: u16,
    /// Original addresses of untranslated branches reached.
    pub unrecovered: &'a mut BTreeSet<u32>,
    /// Target addresses of effect `0xff` stream calls (`0x42dd2`) reached.
    pub effect_stream_calls: &'a mut BTreeSet<u32>,
    /// The active optional fixes.
    pub fixes: crate::config::OptionalFixes,
    /// What our rules keep ([`crate::rules`]).
    pub rules: &'a mut crate::rules::RulesState,
}

impl Bus<'_> {
    // ---- memory -------------------------------------------------------

    /// Clear what the original has in the work RAM.
    pub(crate) fn clear_work_ram(&mut self) {
        *self.game = GameState {
            effects: self.game.effects,
            fighters: Fighters {
                first: self.game.fighters.first,
                second: self.game.fighters.second,
                ..Fighters::default()
            },
            ..GameState::default()
        };
    }

    /// Clear what the original has in the object RAM.
    pub(crate) fn clear_objects(&mut self) {
        self.game.effects = Default::default();
        self.game.fighters.first = Default::default();
        self.game.fighters.second = Default::default();
    }

    pub fn rb(&self, a: u32) -> u8 {
        let a = a & 0xff_ffff;
        match a {
            0..=0x7f_ffff => self.rom.byte(a),
            0x80_0000..=0x80_0fff => self.video[(a - 0x80_0000) as usize],
            _ => {
                refuse_ram(a);
                0xff
            }
        }
    }

    /// The `N` digits, or other bytes, from `a`.
    pub(crate) fn digits<const N: usize>(&self, a: u32) -> [u8; N] {
        std::array::from_fn(|i| self.rb(a + i as u32))
    }

    pub fn wb(&mut self, a: u32, v: u8) {
        let a = a & 0xff_ffff;
        match a {
            0x80_0000..=0x80_0fff => self.video[(a - 0x80_0000) as usize] = v,
            // ROM and unmapped space ignore writes.
            _ => refuse_ram(a),
        }
    }

    pub fn rw(&self, a: u32) -> u16 {
        u16::from_be_bytes([self.rb(a), self.rb(a + 1)])
    }

    pub fn ww(&mut self, a: u32, v: u16) {
        let [h, l] = v.to_be_bytes();
        self.wb(a, h);
        self.wb(a + 1, l);
    }

    pub fn rl(&self, a: u32) -> u32 {
        (self.rw(a) as u32) << 16 | self.rw(a + 2) as u32
    }

    pub fn wl(&mut self, a: u32, v: u32) {
        self.ww(a, (v >> 16) as u16);
        self.ww(a + 2, v as u16);
    }

    /// Record an untranslated original branch reached (for the task
    /// translations outside this module).
    pub(crate) fn note(&mut self, addr: u32) {
        self.unrecovered.insert(addr);
    }

    // ---- the player input handler (0x402f8) ---------------------------------

    /// Whether the human side `id` takes Ken's records of reactions and
    /// knock-outs rather than Ryu's, where the fighter it plays has no
    /// typed data. The 1987 game keys them by side, Ken's on P2.
    pub(crate) fn kens_side(&self, id: PlayerId) -> bool {
        id == PlayerId::P2
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighters::player::Button;

    #[test]
    #[should_panic(expected = "0xff865d is in the original's RAM")]
    fn the_original_ram_cannot_be_read() {
        Ram::new().bus().rb(0xff865d);
    }

    #[test]
    #[should_panic(expected = "0xff8e4a is in the original's RAM")]
    fn the_original_ram_cannot_be_written() {
        Ram::new().bus().ww(0xff8e4a, 1);
    }

    #[test]
    fn an_upside_down_grid_takes_its_rows_from_the_bottom_up() {
        // Two rows of two big cells, upright and upside down.
        let upright = pose_grid_entries(0x100, 0x0400, 1, 1, 10, 20, false);
        let flipped = pose_grid_entries(0x100, 0x0600, 1, 1, 10, 20, false);
        let codes = |e: &[[u16; 4]]| e.iter().map(|e| e[0]).collect::<Vec<_>>();
        let places = |e: &[[u16; 4]]| e.iter().map(|e| (e[2], e[3])).collect::<Vec<_>>();
        assert_eq!(codes(&upright), [0x100, 0x102, 0x120, 0x122]);
        assert_eq!(codes(&flipped), [0x120, 0x122, 0x100, 0x102]);
        assert_eq!(
            places(&flipped),
            places(&upright),
            "the same places on screen"
        );
        assert!(flipped.iter().all(|e| e[1] == 0x0600));
        // Facing left too: each row's columns run backwards as well.
        let left = pose_grid_entries(0x100, 0x0600, 1, 1, 10, 20, true);
        assert_eq!(codes(&left), [0x122, 0x120, 0x102, 0x100]);
    }

    struct Ram {
        rom: Vec<u8>,
        book: crate::fighter_data::Book,
        game: GameState,
        video: Vec<u8>,
        fg: u16,
        bg: u16,
        gfx: u8,
        flip: bool,
        coin_ctrl: u16,
        pal: Vec<u8>,
        unrec: BTreeSet<u32>,
        calls: BTreeSet<u32>,
        fixes: crate::config::OptionalFixes,
        rules: crate::rules::RulesState,
    }

    impl Ram {
        fn new() -> Self {
            Ram {
                rom: vec![0; 0x60000],
                book: Default::default(),
                game: GameState::default(),
                video: vec![0; 0x1000],
                fg: 0,
                bg: 0,
                gfx: 0,
                flip: false,
                coin_ctrl: 0x7070,
                pal: vec![0; 0x800],
                unrec: BTreeSet::new(),
                calls: BTreeSet::new(),
                fixes: crate::config::OptionalFixes::faithful(),
                rules: crate::rules::RulesState::default(),
            }
        }
        fn bus(&mut self) -> Bus<'_> {
            Bus {
                rom: Rom(&self.rom),
                book: &self.book,
                game: &mut self.game,
                video: &mut self.video,
                fg_scroll: &mut self.fg,
                bg_scroll: &mut self.bg,
                gfxctrl: &mut self.gfx,
                flip_screen: &mut self.flip,
                coin_ctrl: &mut self.coin_ctrl,
                palette: &mut self.pal,
                dsw1: crate::tasks::Io::idle().dsw1,
                unrecovered: &mut self.unrec,
                effect_stream_calls: &mut self.calls,
                fixes: self.fixes,
                rules: &mut self.rules,
            }
        }
    }

    /// With true combos, the CPU's jabs that the balanced roster makes live
    /// are, like every other attack, spent once they have connected: the
    /// rule's frame comes after the balanced roster's, as in the translation.
    #[test]
    fn an_attack_the_balanced_roster_makes_live_is_spent_once_it_connects() {
        use crate::config::OptionalFixes;
        use crate::fighter_data::{At, Entry, FighterData, FrameChange, Place};
        use crate::fighters::values::FrameFlags;
        // The test fighter, one of whose frames his data makes live.
        let mut data = FighterData::from_file(include_str!("../tests/fighters/tester.json")).expect("the test fighter");
        let frame = (data.streams.iter().enumerate())
            .find_map(|(s, stream)| {
                let e = stream.entries.iter().position(|entry| matches!(entry, Entry::Frame(f) if f.flags & FrameFlags::CAN_HIT.0 == 0))?;
                Some(Place { stream: s as u16, entry: e as u16 })
            })
            .expect("a frame that cannot hit");
        data.balanced.frames.push(FrameChange { frame, adds_flags: FrameFlags::CAN_HIT.0, ..Default::default() });
        let mut ram = Ram::new();
        let moves = ram.book.give(data);
        ram.fixes = OptionalFixes { balanced_roster: true, true_combos: true, ..OptionalFixes::faithful() };
        let mut bus = ram.bus();
        let e = FighterSlot::Second;
        bus.fighter_mut(e).player = Some(PlayerId::Cpu);
        bus.player_mut(PlayerId::Cpu).moves = moves;
        let place = crate::rules::true_combos::place(&bus.game, PlayerId::Cpu);
        bus.rules_frame_loads(e, At::Place(frame));
        assert!(bus.fighter(e).flags.has(FrameFlags::CAN_HIT), "the frame is made live");
        bus.rules.combo.connected[place] = true;
        bus.rules_frame_loads(e, At::Place(frame));
        assert!(!bus.fighter(e).flags.has(FrameFlags::CAN_HIT), "and is spent once it connects");
        bus.rules.combo.connected[place] = false;
        bus.fixes.balanced_roster = false;
        bus.fighter_mut(e).flags = FrameFlags::NONE;
        bus.rules_frame_loads(e, At::Place(frame));
        assert!(!bus.fighter(e).flags.has(FrameFlags::CAN_HIT), "without the fix it is not made live");
    }

    #[test]
    fn button_latch_writes_the_strength_on_release_only() {
        let mut ram = Ram::new();
        ram.rom[0x3b450..0x3b453].copy_from_slice(&[0x40, 0xe0, 0xfe]);
        let mut bus = ram.bus();
        let latch = crate::inputs::buttons::P1_PUNCH_LATCH;
        latch.step(&mut bus, 1); // press (light)
        assert_eq!(bus.player(PlayerId::P1).punch, 0);
        for _ in 0..11 {
            latch.step(&mut bus, 1); // held
        }
        assert_eq!(bus.player(PlayerId::P1).punch, 0, "nothing while held");
        latch.step(&mut bus, 0); // release
        assert_eq!(
            bus.player(PlayerId::P1).punch,
            0x40,
            "light strength on the release frame"
        );
        assert!(!latch.state(&mut bus).held, "group state cleared");
    }

    #[test]
    fn button_latch_keeps_the_strongest_and_drops_saturated_holds() {
        let mut ram = Ram::new();
        ram.rom[0x3b450..0x3b453].copy_from_slice(&[0x40, 0xe0, 0xfe]);
        let mut bus = ram.bus();
        let latch = crate::inputs::buttons::P1_PUNCH_LATCH;
        latch.step(&mut bus, 1);
        latch.step(&mut bus, 3);
        latch.step(&mut bus, 1);
        latch.step(&mut bus, 0);
        assert_eq!(
            bus.player(PlayerId::P1).punch,
            0xfe,
            "heavy was the strongest"
        );
        bus.player_mut(PlayerId::P1).punch = 0;
        latch.step(&mut bus, 1);
        for _ in 0..300 {
            latch.step(&mut bus, 1);
        }
        latch.step(&mut bus, 0);
        assert_eq!(
            bus.player(PlayerId::P1).punch,
            0,
            "a hold past the 0xff count never fires"
        );
    }

    #[test]
    fn strength_table_picks_light_medium_heavy_moves() {
        let mut ram = Ram::new();
        ram.rom[0x405b6..0x405be]
            .copy_from_slice(&[0x10, 0x0d, 0xd0, 0x0f, 0xf0, 0x10, 0xff, 0x10]);
        let mut bus = ram.bus();
        for (strength, mv, level) in [(0x40u8, 0x0d, 1), (0xe0, 0x0f, 2), (0xfe, 0x10, 3)] {
            bus.player_mut(PlayerId::P1).punch = strength;
            assert_eq!(
                bus.pick_by_strength(PlayerId::P1, Button::Punch, 0x405b6, FighterSlot::First),
                Some(Move(mv))
            );
            assert_eq!(bus.fighter(FighterSlot::First).strength, level);
            assert_eq!(bus.player(PlayerId::P1).punch, 0, "latch consumed");
        }
        bus.player_mut(PlayerId::P1).punch = 0;
        assert_eq!(
            bus.pick_by_strength(PlayerId::P1, Button::Punch, 0x405b6, FighterSlot::First),
            None
        );
    }

    #[test]
    fn sound_queue_pops_one_command_per_vblank() {
        let mut ram = Ram::new();
        ram.game.system.sounds = crate::scheduler::state::SoundQueue::empty();
        ram.game.system.mode = crate::scheduler::state::Mode::Game;
        let mut bus = ram.bus();
        assert_eq!(bus.pop_sound(), 0xff, "empty queue idles the latch");
        bus.queue_sound(0x84);
        bus.queue_sound(0x01);
        assert_eq!(bus.pop_sound(), 0x84);
        assert_eq!(bus.pop_sound(), 0x01);
        assert_eq!(bus.pop_sound(), 0xff);
    }

    #[test]
    fn random_step_folds_the_idle_p2_byte_with_fixed_increments() {
        // Fixture state at 2450 and its first update (observed at 2452).
        let mut ram = Ram::new();
        ram.game.inputs.random.0 = [0xc1, 0xb7, 0x77, 0xd4, 0xb3, 0x73, 0x29, 0xbd];
        ram.game.players.p2.stick = Some(crate::inputs::state::Stick::P2);
        ram.game.inputs.in1 = 0xff00; // P2 idle (active low)
        let mut bus = ram.bus();
        crate::inputs::random::step_random(&mut bus);
        let mut want = [0u8; 8];
        let mut sum = 0u8;
        for (i, (s, a)) in [0xc1u8, 0xb7, 0x77, 0xd4, 0xb3, 0x73, 0x29, 0xbd]
            .iter()
            .zip([3u8, 3, 5, 7, 9, 11, 13, 15])
            .enumerate()
        {
            sum = sum.wrapping_add(*s).wrapping_add(a);
            want[i] = sum;
        }
        let got = bus.game.inputs.random.0;
        assert_eq!(got, want);
        assert_eq!(got[2], 0xfa, "byte 2 matches the reference write at 2452");
    }

    /// P1's fighter against P2 in a versus game under `fixes`, in `mode`,
    /// P2 with `health` quarters of a cell (1 to 4).
    fn p2_at(fixes: crate::config::OptionalFixes, mode: crate::scheduler::state::Mode, health: u8) -> Ram {
        let mut ram = Ram::new();
        ram.fixes = fixes;
        ram.game.system.mode = mode;
        ram.game.play.mode = crate::flow::state::GameMode::Versus;
        let mut bus = ram.bus();
        bus.fighter_mut(FighterSlot::First).opponent = Some(PlayerId::P2);
        bus.player_mut(PlayerId::P2).health = crate::fighters::player::Health { cells: 0, quarters: health };
        ram
    }

    /// P2's health and sub-HP.
    fn p2_left(ram: &Ram) -> (u16, Option<u16>) {
        let health = ram.game.players.p2.health.points();
        (health, crate::rules::sub_hp::of(&ram.game, &ram.fixes, &ram.rules, PlayerId::P2))
    }

    /// The 1987 game's fixes with the balanced roster on.
    fn balanced_fixes() -> crate::config::OptionalFixes {
        crate::config::OptionalFixes { balanced_roster: true, ..crate::config::OptionalFixes::faithful() }
    }

    /// sf1-port keeps a seated fighter's health in sub-HP, and a guarded
    /// special that the balanced roster keeps from knocking him out, with
    /// chip death off, leaves him one (`preserve_one`), where his health
    /// keeps a quarter. A blow that takes health takes the rest.
    #[test]
    fn a_guarded_special_kept_from_a_knock_out_leaves_a_seated_fighter_one_sub_hp() {
        use crate::config::OptionalFixes;
        use crate::scheduler::state::Mode;
        let balanced = balanced_fixes();
        let chip_death = OptionalFixes { chip_death: true, ..balanced };
        let faithful = OptionalFixes::faithful();
        // Each blow's quarters, and whether it is guarded.
        let chip = |quarters| (quarters, true);
        let hit = |quarters| (quarters, false);
        for (what, fixes, mode, health, blows, left) in [
            ("a chip at one quarter", balanced, Mode::Game, 1, vec![chip(1)], (1, Some(1))),
            ("a chip of five at three quarters, cut to two", balanced, Mode::Game, 3, vec![chip(5)], (1, Some(1))),
            ("a chip at two quarters", balanced, Mode::Game, 2, vec![chip(1)], (1, Some(20))),
            ("with chip death", chip_death, Mode::Game, 1, vec![chip(1)], (0, Some(0))),
            ("kept, then a hit", balanced, Mode::Game, 1, vec![chip(1), hit(1)], (0, Some(0))),
            ("kept, then a hit that takes nothing", balanced, Mode::Game, 1, vec![chip(1), hit(0)], (1, Some(1))),
            ("kept, then another chip", balanced, Mode::Game, 1, vec![chip(1), chip(1)], (1, Some(1))),
            ("in the attract demo, which seats nobody", balanced, Mode::Attract, 1, vec![chip(1)], (1, None)),
            ("in the 1987 game", faithful, Mode::Game, 1, vec![chip(1)], (0, None)),
        ] {
            let mut ram = p2_at(fixes, mode, health);
            for &(quarters, guarded) in &blows {
                ram.bus().damage(FighterSlot::First, quarters, guarded);
            }
            assert_eq!(p2_left(&ram), left, "{what}");
        }
        // The demo kept nothing that a game would read.
        let mut ram = p2_at(balanced, Mode::Attract, 1);
        ram.bus().damage(FighterSlot::First, 1, true);
        ram.game.system.mode = Mode::Game;
        assert_eq!(p2_left(&ram), (1, Some(20)), "the demo's chip, read in a game");
    }

    /// The sub-HP kept is forgotten when a round is set up, the health
    /// full again, and when the balanced roster is turned off.
    #[test]
    fn the_kept_sub_hp_is_forgotten_at_a_round_s_set_up_and_without_the_balanced_roster() {
        use crate::config::OptionalFixes;
        use crate::scheduler::state::Mode;
        let balanced = balanced_fixes();
        let mut ram = p2_at(balanced, Mode::Game, 1);
        ram.bus().damage(FighterSlot::First, 1, true);
        assert_eq!(p2_left(&ram), (1, Some(1)), "kept");
        ram.bus().rules_round_set_up();
        assert_eq!(p2_left(&ram), (1, Some(20)), "forgotten at the round's set-up");
        ram.bus().damage(FighterSlot::First, 1, true);
        assert_eq!(p2_left(&ram), (1, Some(1)), "kept again");
        ram.rules.drop_unused(&OptionalFixes::faithful());
        assert_eq!(p2_left(&ram), (1, Some(20)), "forgotten with the balanced roster off");
    }

    /// sf1-port's judge weighs a time over by sub-HP while both are seated,
    /// each one's times the other's full: a fighter kept at one sub-HP loses
    /// to one at a whole quarter, though their health is the same. With no
    /// style seated, the health is weighed.
    #[test]
    fn a_time_over_weighs_sub_hp_while_both_are_seated_and_else_health() {
        use crate::config::OptionalFixes;
        use crate::fighters::player::Health;
        use crate::scheduler::state::Mode;
        let balanced = balanced_fixes();
        let one_quarter = Health { cells: 0, quarters: 1 };
        let mut ram = p2_at(balanced, Mode::Game, 1);
        ram.bus().player_mut(PlayerId::P1).health = one_quarter;
        assert_eq!(ram.bus().rules_time_over_health(PlayerId::P1, PlayerId::P2), (20, 20), "both at a quarter");
        ram.bus().damage(FighterSlot::First, 1, true);
        assert_eq!(p2_left(&ram), (1, Some(1)), "P2 is kept at one sub-HP");
        assert_eq!(ram.bus().rules_time_over_health(PlayerId::P1, PlayerId::P2), (20, 1), "P1 has more");
        let mut ram = p2_at(OptionalFixes::faithful(), Mode::Game, 1);
        ram.bus().player_mut(PlayerId::P1).health = one_quarter;
        assert_eq!(ram.bus().rules_time_over_health(PlayerId::P1, PlayerId::P2), (1, 1), "the 1987 game weighs health");
    }
}
