//! Where a sleeping task stands, in the original's terms.
//!
//! The engine holds a sleeping task's place as its continuation. The
//! original holds it as a resume address, the registers the task goes on to
//! read, and what the task has pushed on its stack. [`place`] gives the
//! second for the first, so that the harness can start the original where a
//! continuation stands, run both to the next sleep, and check that the
//! original stands where the engine's next continuation says.

use super::io_of;
use crate::display::screens::{Screen, WIPE_COLUMNS};
use crate::display::TextWriter;
use crate::fighter::{Bus, CPU_STRUCT, P1_STRUCT, P2_STRUCT};
use crate::fighters::player::PlayerId;
use crate::flow::breaking::{Breaking, BreakingStage};
use crate::flow::state::{address::RANKING, GameMode};
use crate::flow::timing::{Timing, TimingStage};
use crate::flow::watch::{Join, Prompt};
use crate::flow::{Flow, RankingReturn};
use crate::inputs::state::Stick;
use crate::power_on::PowerOnMachine;
use crate::scheduler::{Scheduler, Slot};
use crate::state::address::{JOIN_NEXT, PROMPT_NEXT};
use crate::tasks::{Task, Yield};

mod rest;
pub(in crate::seam) use rest::ram_errors_register;
pub use rest::{ending_places, service_places, timing_places, PLAYERS, SERVICE_ENTRIES};

/// A task's place, held by the engine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct At(Task);

/// How a task's step ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// Asleep for this many frames.
    Sleep(u8),
    /// Its own end (`trap #3`).
    Exit,
    /// Anything else: no step of these tasks ends otherwise.
    Other,
}

/// A register the task reads after its sleep: the bits it reads, and the
/// values they can have.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Live {
    /// 0-7 are D0-D7, 8-14 A0-A6.
    pub reg: usize,
    pub mask: u32,
    pub values: Vec<u32>,
}

/// A task's place in the original.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// Where the sleep returns to: one address, or two that come to the
    /// same code.
    pub resume: Vec<u32>,
    pub live: Vec<Live>,
    /// What is on the task's stack above that return address, up to the
    /// stack's top; `None` for a byte the task does not read again.
    pub stack: Vec<Option<u8>>,
    /// What the task reads too soon to be sure of: registers whose value no
    /// sleep before this one checks, and which the program is taken to have
    /// set right.
    pub given: Vec<Live>,
    /// Whether the power meter's count may still be on the stack above all
    /// this, a word that is never popped.
    pub struck: bool,
    /// Another place the same continuation stands for.
    pub other: Option<Box<Place>>,
}

impl Place {
    fn at(resume: u32) -> Place {
        Place {
            resume: vec![resume],
            live: Vec::new(),
            stack: Vec::new(),
            given: Vec::new(),
            struck: false,
            other: None,
        }
    }

    /// The same place from another sleep.
    fn or(mut self, resume: u32) -> Place {
        self.resume.push(resume);
        self
    }

    fn or_place(mut self, other: Place) -> Place {
        self.other = Some(Box::new(other));
        self
    }

    fn given(mut self, reg: usize, mask: u32, value: u32) -> Place {
        let values = vec![value];
        self.given.push(Live { reg, mask, values });
        self
    }

    fn struck(self) -> Place {
        Place {
            struck: true,
            ..self
        }
    }

    fn word(self, reg: usize, value: u16) -> Place {
        self.reads(reg, 0xffff, vec![value as u32])
    }

    fn long(self, reg: usize, value: u32) -> Place {
        self.reads(reg, 0xffff_ffff, vec![value])
    }

    fn reads(mut self, reg: usize, mask: u32, values: Vec<u32>) -> Place {
        self.live.push(Live { reg, mask, values });
        self
    }

    fn push_word(mut self, value: u16) -> Place {
        self.stack.extend(value.to_be_bytes().map(Some));
        self
    }

    fn push_long(mut self, value: u32) -> Place {
        self.stack.extend(value.to_be_bytes().map(Some));
        self
    }

    /// A word pushed in a register's long: its high half is not read.
    fn push_low_word(self, value: u16) -> Place {
        let mut place = self;
        place.stack.extend([None, None]);
        place.push_word(value)
    }

    /// `n` longs the task pops but does not read.
    fn push_unread(mut self, n: usize) -> Place {
        self.stack.extend(vec![None; 4 * n]);
        self
    }

    /// D1 holds the two fighters' entity offsets, in the order the frame
    /// ran them (0x429f2): what goes on reads both.
    fn fighters(self) -> Place {
        self.reads(1, 0xffff_ffff, vec![0x0400_0a00, 0x0a00_0400])
    }
}

const A1: usize = 9;
const A2: usize = 10;
const A3: usize = 11;

/// The top of a slot's stack, as its task sets it (`lea ($322,A5),A7`).
pub fn stack_top(slot: u8) -> u32 {
    0xff82a2 + 0x80 * slot as u32
}

/// Slot 1's return address out of the ranking screens (0x42422), by the
/// place that called them.
fn ranking_caller(bus: &Bus, ret: RankingReturn) -> u32 {
    match ret {
        RankingReturn::VersusCarry => 0x3eec2,
        RankingReturn::CpuMatchLose if bus.game.play.mode == GameMode::P1VsCpu => 0x3ef1e,
        RankingReturn::CpuMatchLose => 0x3ef50,
        RankingReturn::GameOverP1 => 0x3f2e0,
        RankingReturn::GameOverP2 => 0x3f2f0,
        RankingReturn::Attract => 0x3ce54,
    }
}

/// The name entry's stack: the rank it earned, the score's address, and
/// the return.
fn name_entry(place: Place, bus: &Bus, ret: RankingReturn) -> Place {
    let rank = bus.game.ranking.earned_address().wrapping_sub(RANKING) / 16;
    let score = bus
        .game
        .ranking
        .name_entry
        .player
        .map_or(0, PlayerId::structure)
        .wrapping_add(0x22);
    place
        .push_word(rank as u16)
        .push_long(score)
        .push_long(ranking_caller(bus, ret))
        .long(A3, 0x800000)
}

/// The typewriter's sleep (0x3bc10), called from `ret`. The engine's
/// writer has moved on to its next cell; the original has not.
fn typing(writer: &TextWriter, ret: u32) -> Place {
    let w = writer;
    let new_row = !w.finished && w.columns_left == w.columns;
    let (rows, col, row_start, d0) = if new_row {
        let row_start = w.row_start.wrapping_sub(0x80);
        (w.rows + 1, 1, row_start, row_start + 2 * (w.columns - 1))
    } else if w.finished {
        (1, 1, w.row_start, w.cell.wrapping_sub(2))
    } else {
        (
            w.rows,
            w.columns_left + 1,
            w.row_start,
            w.cell.wrapping_sub(2),
        )
    };
    let size = |cols: u16| (rows as u32) << 16 | cols as u32;
    Place::at(0x3bc10)
        .reads(1, 0xffff_ffff, vec![size(col)])
        .word(2, w.attribute)
        .word(4, w.delay as u16)
        .long(8, w.from)
        .long(A1, 0x800000)
        .push_low_word(d0)
        .push_low_word(row_start)
        .push_long(size(w.columns))
        // The caller's D0-D4/A0-A1.
        .push_unread(7)
        .push_long(ret)
}

/// The screen task's typewriter: the caller's A1, the last long its
/// registers saved, is the text, which it erases later.
fn typing_text(writer: &TextWriter, text: u32, ret: u32) -> Place {
    let mut place = typing(writer, ret);
    let a1 = place.stack.len() - 8;
    place.stack[a1..a1 + 4].copy_from_slice(&text.to_be_bytes().map(Some));
    place
}

/// Where slot 2's screen task stands.
fn screen_place(bus: &Bus, screen: &Screen) -> Place {
    let winner = bus.game.play.round_winner_structure();
    let tally = |resume| Place::at(resume).long(A2, winner);
    match *screen {
        Screen::Poll => Place::at(0x3f7d6),
        Screen::ResultTyping { ref writer, text } => {
            let ret = match winner {
                CPU_STRUCT => 0x3fd40,
                P2_STRUCT => 0x3fd2c,
                _ => 0x3fd0e,
            };
            typing_text(writer, text, ret)
        }
        Screen::ResultHeld { text } => Place::at(0x3fd46).long(A1, text),
        // Also the end of a country's screen skipped before a chosen
        // stage, which the 1987 game never skips: it has no place of its own.
        Screen::ResultSettle => Place::at(0x3fee0),
        Screen::Wipe {
            column,
            cell,
            tile,
            announce,
        } => Place::at(if announce { 0x3fc28 } else { 0x3fcba })
            .word(2, cell.wrapping_add(2))
            .long(3, 0x001b_0000 | (WIPE_COLUMNS - column) as u32)
            .word(4, tile)
            .long(8, 0x800000),
        Screen::AnnounceCleared => Place::at(0x3fbc2),
        Screen::AnnounceHeld => Place::at(0x3fbf8),
        Screen::AnnounceSound { last } => Place::at(if last { 0x3fc58 } else { 0x3fc48 }),
        Screen::SlowMotion { first } => Place::at(if first { 0x3ff3c } else { 0x3ff42 }),
        Screen::ResultTyped { text } => Place::at(0x3fd94).long(A1, text),
        Screen::TallyStart => tally(0x3fdf8),
        Screen::TallyTime => tally(0x3fe62),
        Screen::TallyVitality => tally(0x3fece),
        Screen::WinText { text } => {
            // D1 is the text's place in its mode's table.
            let (resume, table) = match bus.game.play.mode {
                GameMode::P1VsCpu => (0x400fe, 0x4010c),
                GameMode::P2VsCpu => (0x40132, 0x40140),
                _ => (0x40056, 0x40064),
            };
            let of_text = (0..4).filter(|k| bus.rl(table + 4 * k) == text);
            // Nobody's text is the CPU's: either place serves.
            Place::at(resume).reads(1, 0xffff, of_text.map(|k| 4 * k).collect())
        }
        Screen::WinCard { held } => Place::at(if held { 0x401ec } else { 0x401e6 }),
        Screen::WinCardCpu => Place::at(0x4029a),
        Screen::VersusWinCard { shown } => Place::at(if shown { 0x400d4 } else { 0x400c2 }),
        Screen::OpponentIntro { stage: 0 } => Place::at(0x43776).push_long(0x3fb28),
        Screen::OpponentIntro { stage: 1 } => Place::at(0x3fb2e),
        Screen::OpponentIntro { .. } => Place::at(0x3fb34),
        Screen::VersusIntro { stage: 0 } => Place::at(0x3fa46),
        Screen::VersusIntro { stage: 1 } => Place::at(0x3fa4c),
        Screen::VersusIntro { .. } => Place::at(0x43776).push_long(0x3fa52),
        Screen::TravelMapSpawn { plane } => Place::at(0x3f87c).long(A1, plane),
        Screen::TravelMapLoop => Place::at(0x3f890),
        Screen::TravelMapEnd => Place::at(0x3f8a0),
        Screen::CountryIntro { entry, stage: 0 } => {
            Place::at(0x436e6).push_long(0x3f93c).long(A1, entry)
        }
        Screen::CountryIntro { entry, stage: 1 } => Place::at(0x3f95e).long(A1, entry),
        Screen::CountryIntro { entry, .. } => Place::at(0x3f964).long(A1, entry),
        Screen::DrawTyping { ref writer } => typing(writer, 0x3ff08),
        Screen::DrawHeld => Place::at(0x3ff0e),
        Screen::GameOverPalette { next } => Place::at(0x3ff82)
            .word(1, next as u16)
            .word(2, 0x19 - next as u16)
            .long(A1, 0x3ffb8)
            .long(A2, 0xb0_0022),
        Screen::GameOverHeld => Place::at(0x3ffae),
    }
}

/// Where `at` stands in the original. `bus` is the memory it sleeps with.
pub fn place(bus: &Bus, at: &At) -> Place {
    let flow = match &at.0 {
        Task::Timer => return Place::at(0x3f7ac),
        Task::Watch { count } => {
            // The blink's count, or the start button waited for: read only
            // where a continuation that uses it is next.
            let read = matches!(bus.game.watch.prompt, Some(Prompt::Shown | Prompt::Erased))
                || matches!(bus.game.watch.join, Some(Join::Credit | Join::Button));
            let place = Place::at(0x3f3a2);
            return if read { place.word(2, *count) } else { place };
        }
        Task::Screen(screen) => return screen_place(bus, screen),
        Task::Flow(flow) => flow,
        other => {
            return rest::service_place(other).unwrap_or_else(|| panic!("no place for {other:?}"))
        }
    };
    let mode = bus.game.play.mode;
    let winner = bus.game.play.match_winner;
    let either = |first: bool, a: u32, b: u32| if first { a } else { b };
    // The event waits: 0x422d0's loop, called from before `ret`.
    let event = |ret: u32| Place::at(0x422e0).push_long(ret);
    let country = |ret: u32| Place::at(0x436e6).push_long(ret);
    let stage = |ret: u32| Place::at(0x43776).push_long(ret);
    let stick = bus.player(PlayerId::P1).stick.map_or(0, Stick::address);
    match *flow {
        Flow::RoundStart => Place::at(0x3ea3e),
        Flow::FightLoop => Place::at(0x3eafa).fighters(),
        Flow::KoStart => Place::at(0x3eb28),
        Flow::KoSettle => Place::at(0x3eb62).fighters(),
        Flow::Victory => Place::at(0x3ec0e)
            .fighters()
            .push_long(bus.game.play.round_winner_structure()),
        Flow::AwaitResult => Place::at(0x3ec2a)
            .fighters()
            .push_long(bus.game.play.round_winner_structure()),
        Flow::AwaitWipe => event(0x3ec58),
        Flow::AwaitAnnounce { new_opponent } => event(either(new_opponent, 0x3e6fa, 0x3e78c)),
        Flow::AwaitWinScreen { versus: true } => {
            event(either(winner == Some(PlayerId::P1), 0x3ee70, 0x3eea2))
        }
        Flow::AwaitWinScreen { versus: false } => event(0x3ef68),
        Flow::AwaitMatchWipe { versus: true } => {
            event(either(winner == Some(PlayerId::P1), 0x3ee7a, 0x3eeac))
        }
        Flow::AwaitMatchWipe { versus: false } => event(0x3ef72),
        Flow::VersusCarryStagePalette => stage(0x3eee6),
        Flow::VersusCarryCountryPalette => country(0x3eeec),
        Flow::AwaitCpuWinScreen => event(either(mode == GameMode::P1VsCpu, 0x3ef04, 0x3ef36)),
        Flow::AwaitCpuMatchWipe => event(either(mode == GameMode::P1VsCpu, 0x3ef0e, 0x3ef40)),
        Flow::ContinuePalette1 => Place::at(0x3f04c),
        Flow::ContinuePalette2 => Place::at(0x3f066),
        Flow::ContinueLoop => Place::at(0x3f162)
            .or(0x3f092)
            .long(A2, 0x800000)
            .long(A3, 0x15ab4),
        Flow::ContinueAccept => Place::at(0x3f172),
        Flow::ContinueCountryPalette => country(0x3f1b2),
        Flow::ContinueStagePalette => stage(0x3f1b8),
        Flow::TimeOverStart => Place::at(0x3ed26).fighters(),
        Flow::TimeOverHold { left } => Place::at(0x3ed96).fighters().push_word(left),
        Flow::AwaitDraw => event(0x3edf2).fighters(),
        Flow::DoubleKoSettle => Place::at(0x3ecca).fighters(),
        Flow::DoubleKoHold { left } => Place::at(0x3ed00).fighters().push_word(left),
        Flow::AwaitGameOverWipe => event(0x3ee58),
        Flow::GameOverCycle {
            index,
            effect_ticks,
            entries_left,
        } => Place::at(0x3f204)
            .word(1, index)
            .word(2, effect_ticks)
            .reads(3, 0xff, vec![entries_left as u32])
            .long(A1, 0x3f278),
        Flow::GameOverDrain => Place::at(0x3f25a),
        Flow::GameOverAwaitEvent => Place::at(0x3f26a),
        Flow::GameOverPalette => Place::at(0x3f32c),
        Flow::GameOverHold => Place::at(0x3f33c),
        Flow::StageStart => Place::at(0x3e59c),
        Flow::DemoCountryPalette => country(0x3e5d6),
        Flow::DemoStagePalette => stage(0x3e704),
        Flow::AwaitCountryScreen => event(0x3e5c2),
        Flow::AwaitOpponentIntro => event(0x3e6ea),
        Flow::Intro => Place::at(0x3ea30),
        Flow::FightShown { left } => Place::at(0x3ea0e).push_word(left),
        Flow::AttractStart => Place::at(0x3ccec),
        Flow::AttractScroll { step } => Place::at(0x3cd50)
            .word(1, step)
            .word(2, 9 - step)
            .long(A2, 0x3cde0),
        Flow::AttractTitleBlock { index } => Place::at(0x3cd86)
            .word(1, index)
            .word(2, 2 - index)
            .word(3, index << 3)
            .long(A2, 0x3cdc8),
        Flow::AttractLogoHold => Place::at(0x3cda8),
        Flow::AttractWait300 {
            second_sleep: false,
        } => Place::at(0x3b588).push_long(0x3cdb8),
        Flow::AttractWait300 { second_sleep: true } => Place::at(0x3cdb8),
        Flow::AttractRanking => Place::at(0x42736).push_long(0x3ce54),
        Flow::StartScreen => Place::at(0x3dfce),
        Flow::CountrySelectArm => Place::at(0x3e0e6),
        Flow::CountrySelectLoop { first } => Place::at(either(first, 0x3e110, 0x3e13a))
            .long(A2, P1_STRUCT)
            .long(A3, stick),
        Flow::CountrySelect4Arm => Place::at(0x3e252),
        Flow::CountrySelect4Loop { first: true, .. } => {
            Place::at(0x3e27c).long(A2, P1_STRUCT).long(A3, stick)
        }
        Flow::CountrySelect4Loop {
            first: false,
            column,
            row,
        } => Place::at(0x3e32c)
            .word(6, column)
            .word(7, row)
            .long(A2, P1_STRUCT)
            .long(A3, stick),
        Flow::ChallengerHold1 => Place::at(0x423de),
        Flow::ChallengerTyping { ref writer } => typing(writer, 0x423ee),
        Flow::ChallengerHold2 => Place::at(0x423f4),
        Flow::ChallengerWipe => event(0x423fc),
        Flow::NameEntryPalette { ret } => name_entry(Place::at(0x42552), bus, ret),
        Flow::NameEntryLoop { ret } => name_entry(Place::at(0x42584), bus, ret),
        Flow::RankingMarked { ret } => {
            let entry = (RANKING..)
                .step_by(16)
                .zip(&bus.game.ranking.entries)
                .find_map(|(at, entry)| entry.new.then_some(at))
                .expect("a marked ranking entry");
            let place = Place::at(0x4275c).long(A2, 0x800000).long(A3, entry);
            let place = match ret {
                RankingReturn::Attract => place,
                _ => place.push_long(0x4267a),
            };
            place.push_long(ranking_caller(bus, ret))
        }
        _ => rest::flow_place(bus, flow).unwrap_or_else(|| panic!("no place for {flow:?}")),
    }
}

/// The task a new slot starts at `entry`, as the scheduler enters it.
pub fn entered(bus: &mut Bus, slot: u8, entry: u32) -> At {
    At(Task::entered(slot, entry, bus).expect("a translated entry"))
}

/// Where the bonus stages come back to the flow (0x3efc4): their last
/// sleeps, each with its address.
pub fn bonus_ends() -> Vec<(u32, At)> {
    let mut ends = Vec::new();
    for stage in [TimingStage::First, TimingStage::Second] {
        for at in [Timing::CountedOn, Timing::LaughedOut] {
            ends.push((at.resume(stage), At(Task::Flow(Flow::Timing(stage, at)))));
        }
    }
    for stage in [BreakingStage::First, BreakingStage::Second] {
        let at = Breaking::Counted;
        ends.push((at.resume(stage), At(Task::Flow(Flow::Breaking(stage, at)))));
    }
    ends
}

/// Every place slot 1 sleeps in the game flow, by name, with each value
/// its counters take (or their ends).
pub fn flow_places(bus: &Bus) -> Vec<(String, At)> {
    use Flow::*;
    let mut all = vec![
        RoundStart,
        FightLoop,
        KoStart,
        KoSettle,
        Victory,
        AwaitResult,
        AwaitWipe,
        AwaitAnnounce { new_opponent: true },
        AwaitAnnounce {
            new_opponent: false,
        },
        AwaitWinScreen { versus: true },
        AwaitWinScreen { versus: false },
        AwaitMatchWipe { versus: true },
        AwaitMatchWipe { versus: false },
        VersusCarryStagePalette,
        VersusCarryCountryPalette,
        AwaitCpuWinScreen,
        AwaitCpuMatchWipe,
        ContinuePalette1,
        ContinuePalette2,
        ContinueLoop,
        ContinueAccept,
        ContinueCountryPalette,
        ContinueStagePalette,
        TimeOverStart,
        AwaitDraw,
        DoubleKoSettle,
        AwaitGameOverWipe,
        GameOverDrain,
        GameOverAwaitEvent,
        GameOverPalette,
        GameOverHold,
        StageStart,
        DemoCountryPalette,
        DemoStagePalette,
        AwaitCountryScreen,
        AwaitOpponentIntro,
        Intro,
        AttractStart,
        AttractLogoHold,
        AttractWait300 {
            second_sleep: false,
        },
        AttractWait300 { second_sleep: true },
        AttractRanking,
        StartScreen,
        CountrySelectArm,
        CountrySelectLoop { first: true },
        CountrySelectLoop { first: false },
        CountrySelect4Arm,
        CountrySelect4Loop {
            first: true,
            column: 0,
            row: 0,
        },
        ChallengerHold1,
        ChallengerHold2,
        ChallengerWipe,
    ];
    all.extend([1, 2, 0x82].map(|left| TimeOverHold { left }));
    all.extend([1, 2, 0x82].map(|left| DoubleKoHold { left }));
    all.extend([1, 2, 0x1e].map(|left| FightShown { left }));
    all.extend((0..10).map(|step| AttractScroll { step }));
    all.extend((0..3).map(|index| AttractTitleBlock { index }));
    for column in 0..2 {
        all.extend((0..2).map(|row| CountrySelect4Loop {
            first: false,
            column,
            row,
        }));
    }
    // The game over's eleven effects: the entry, and how many are left
    // after it.
    for index in 0..10 {
        all.extend([1, 2].map(|effect_ticks| GameOverCycle {
            index,
            effect_ticks,
            entries_left: 9 - index as u8,
        }));
    }
    let returns = [
        RankingReturn::VersusCarry,
        RankingReturn::CpuMatchLose,
        RankingReturn::GameOverP1,
        RankingReturn::GameOverP2,
    ];
    for ret in returns {
        all.extend([
            NameEntryPalette { ret },
            NameEntryLoop { ret },
            RankingMarked { ret },
        ]);
    }
    all.push(RankingMarked {
        ret: RankingReturn::Attract,
    });
    let mut places: Vec<(String, At)> = all
        .into_iter()
        .map(|f| (format!("{f:?}"), At(Task::Flow(f))))
        .collect();
    places.extend(typing_places(bus));
    places
}

/// Every sleep of the challenger screen's typewriter (block 0x15c30, a
/// cell every 3 frames).
fn typing_places(bus: &Bus) -> Vec<(String, At)> {
    let place = |(n, writer)| {
        let at = At(Task::Flow(Flow::ChallengerTyping { writer }));
        (format!("ChallengerTyping {n}"), at)
    };
    written(bus, 0x15c30, 3)
        .into_iter()
        .enumerate()
        .map(place)
        .collect()
}

/// The typewriter at each of its sleeps over a block, `delay` frames a
/// cell.
fn written(bus: &Bus, block: u32, delay: u8) -> Vec<TextWriter> {
    let mut video = bus.video.to_vec();
    let mut writer = TextWriter::new(bus, block, delay);
    let mut places = Vec::new();
    // The cells are written to a copy: only the cursor is wanted.
    let mut scratch = Bus {
        rom: bus.rom,
        book: bus.book,
        game: &mut bus.game.clone(),
        video: &mut video,
        fg_scroll: &mut 0,
        bg_scroll: &mut 0,
        gfxctrl: &mut 0,
        flip_screen: &mut false,
        coin_ctrl: &mut 0,
        palette: &mut vec![0; 0x800],
        dsw1: bus.dsw1,
        unrecovered: &mut Default::default(),
        effect_stream_calls: &mut Default::default(),
        fixes: bus.fixes,
        rules: &mut Default::default(),
    };
    while writer.run(&mut scratch).is_some() {
        places.push(writer);
    }
    places
}

/// Slot 0's round timer.
pub fn timer() -> At {
    At(Task::Timer)
}

/// Where `slot`'s task stands by a recording's work RAM, as the engine
/// reads one it starts from.
pub fn restored(work: &[u8], slot: u8) -> Result<At, String> {
    let scheduler = Scheduler::from_fixture(work)?;
    scheduler.tasks[slot as usize]
        .map(At)
        .ok_or("no task".into())
}

/// Slot 2's screen task, waiting for an event.
pub fn screens() -> At {
    At(Task::Screen(Screen::Poll))
}

/// Slot 3's task, `count` the start button it waits for or the frames
/// its prompt has left.
pub fn watch(count: u16) -> At {
    At(Task::Watch { count })
}

/// Slot 3's two continuations, which it keeps in RAM: in the attract mode
/// and in a game, each with the places it can go on at.
pub const WATCH_CONTINUATIONS: [(u32, &[u32]); 2] = [
    (
        PROMPT_NEXT,
        &[
            Prompt::Start as u32,
            Prompt::Shown as u32,
            Prompt::Erased as u32,
        ],
    ),
    (
        JOIN_NEXT,
        &[
            Join::Start as u32,
            Join::Credit as u32,
            Join::Button as u32,
            Join::Joined as u32,
        ],
    ),
];

/// The CPU's player structure.
pub const CPU_PLAYER: u32 = CPU_STRUCT;

/// One step of the task `at` in `slot`: from its place to its next stop,
/// which leaves it at the place returned.
pub fn step(bus: &mut Bus, inputs: [u16; 8], slot: u8, at: At) -> (Stop, At) {
    let mut scheduler = Scheduler::new();
    let mut task = at.0;
    scheduler.tasks[slot as usize] = Some(task);
    let stop = match task.run(&mut scheduler, bus, &io_of(inputs)) {
        Yield::Sleep(frames) => Stop::Sleep(frames),
        Yield::Exit => Stop::Exit,
        _ => Stop::Other,
    };
    (stop, At(task))
}

/// Slot `slot`'s task in a running machine, if it sleeps, with the
/// machine's work RAM.
pub fn sleeping(machine: &PowerOnMachine, slot: u8) -> Option<At> {
    machine.sleeping_task(Slot(slot)).map(At)
}

impl At {
    /// Whether the fight's own code runs in this step: the fighters, the
    /// CPU, the effects and the camera, whose state random bytes are not.
    pub fn fights(&self) -> bool {
        matches!(
            self.0,
            Task::Flow(
                Flow::RoundStart
                    | Flow::FightLoop
                    | Flow::KoStart
                    | Flow::KoSettle
                    | Flow::Victory
                    | Flow::AwaitAnnounce { .. }
                    | Flow::Intro
                    | Flow::TimeOverStart
                    | Flow::TimeOverHold { .. }
                    | Flow::DoubleKoSettle
                    | Flow::DemoStagePalette
                    | Flow::AwaitMatchWipe { versus: false }
            )
        )
    }

    /// Whether both fighters are set up here, their round begun.
    pub fn in_round(&self) -> bool {
        matches!(
            self.0,
            Task::Flow(
                Flow::FightLoop
                    | Flow::KoSettle
                    | Flow::Victory
                    | Flow::Intro
                    | Flow::TimeOverHold { .. }
                    | Flow::DoubleKoSettle
            )
        )
    }

    /// Whether slot 2 is between events.
    pub fn waits_for_event(&self) -> bool {
        self.0 == Task::Screen(Screen::Poll)
    }

    /// Whether the ranking is shown with an entry marked.
    pub fn marks_entry(&self) -> bool {
        matches!(self.0, Task::Flow(Flow::RankingMarked { .. }))
    }

    /// Whether the name is still being entered.
    pub fn enters_name(&self) -> bool {
        matches!(
            self.0,
            Task::Flow(Flow::NameEntryPalette { .. } | Flow::NameEntryLoop { .. })
        )
    }

    /// Whether this is the loop that settles a knock-out.
    pub fn settles_ko(&self) -> bool {
        self.0 == Task::Flow(Flow::KoSettle)
    }
}
