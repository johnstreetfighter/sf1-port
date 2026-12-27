//! The game flow: slot 1's task, from the attract mode through the start
//! screen, the fights and what lies between them, to the game over
//! (subsystem 3 of docs/lift-plan.md).
//!
//! The task sleeps in one of the places of [`Flow`], and [`run`] takes it
//! from there to its next sleep. The bonus stages and the ending
//! have places of their own.
//!
//! | Module | What it holds |
//! | --- | --- |
//! | [`attract`] | the title, the ranking and the demo, over and over |
//! | [`start`], [`select`] | the start screen, the country select |
//! | [`stage`] | a country, its opponents, a round's set-up |
//! | [`round`], [`outcome`] | the fight's loop, how a round ends |
//! | [`match_end`], [`continuation`] | the match's end, continue, game over |
//! | [`ranking`] | the name entry and the ranking |
//! | [`timing`], [`breaking`], [`bonus`] | the two kinds of bonus stage, and what they share |
//! | [`ending`] | the ending |
//! | [`timers`] | slot 0's timers: TIME and the countdowns |
//! | [`watch`] | slot 3's: INSERT COIN, and a second player's start |
//! | [`objects`], [`numbers`] | clearing objects; decimal numbers |
//!
//! The screens between the fights are slot 2's. The flow asks for one with
//! [`request`] and sleeps until the event's bit is cleared.

mod attract;
mod bonus;
pub(crate) mod breaking;
mod continuation;
pub(crate) mod ending;
pub(crate) mod layout;
mod match_end;
pub(crate) mod numbers;
pub(crate) mod objects;
mod outcome;
pub(crate) mod ranking;
mod round;
mod select;
pub(crate) mod stage;
mod start;
pub(crate) mod state;
pub(crate) mod timers;
pub(crate) mod timing;
pub(crate) mod watch;

use crate::display::{request_event, TextWriter};
use crate::fighter::Bus;
use crate::rom::Rom;
#[cfg(any(test, feature = "projection"))]
use crate::scheduler::restore::Saved;
use crate::scheduler::{speed_sleep_frames, Scheduler};
use crate::tasks::{Io, Yield};
use breaking::{Breaking, BreakingStage};
use ending::Ending;
use state::Event;
use timing::{Timing, TimingStage};

/// Where slot 1 sleeps. The original keeps the place as a return address
/// and registers; [`Scheduler::positions`] gives the address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    /// FIGHT! has gone: the round begins.
    RoundStart,
    /// The fight's loop.
    FightLoop,
    /// A fighter is knocked out.
    KoStart,
    /// The fighters come to rest after it.
    KoSettle,
    /// The winner's pose.
    Victory,
    /// Waiting for the round's result.
    AwaitResult,
    /// Waiting for the wipe before the next round.
    AwaitWipe,
    /// Waiting for the round's announcement; `new_opponent` in a match's
    /// first round.
    AwaitAnnounce {
        new_opponent: bool,
    },
    /// Waiting for the match winner's screen, then for the wipe after it.
    AwaitWinScreen {
        versus: bool,
    },
    AwaitMatchWipe {
        versus: bool,
    },
    /// The colours loading as a versus winner goes on against the CPU: the
    /// stage's, then the country's.
    VersusCarryStagePalette,
    VersusCarryCountryPalette,
    /// Waiting for the screen of the CPU's win, then for the wipe after it.
    AwaitCpuWinScreen,
    AwaitCpuMatchWipe,
    /// The continue's colours loading: the foreground's, the background's.
    ContinuePalette1,
    ContinuePalette2,
    /// The continue's countdown.
    ContinueLoop,
    /// The continue is taken; then its two loads of colours.
    ContinueAccept,
    ContinueCountryPalette,
    ContinueStagePalette,
    /// TIME is at 0.
    TimeOverStart,
    /// TIME OVER, with passes left to show it.
    TimeOverHold {
        left: u16,
    },
    /// Waiting for the draw's screen.
    AwaitDraw,
    /// Both fighters are down and come to rest.
    DoubleKoSettle,
    /// DOUBLE K.O., with passes left to show it.
    DoubleKoHold {
        left: u16,
    },
    /// Waiting for the wipe after a versus match nobody won.
    AwaitGameOverWipe,
    /// The game over's effects: the one shown, the frames to the next, and
    /// how many follow it.
    GameOverCycle {
        index: u16,
        effect_ticks: u16,
        entries_left: u8,
    },
    /// The last of them running out, then the wait for slot 2.
    GameOverDrain,
    GameOverAwaitEvent,
    /// The plain game over: its colours loading, then the screen held.
    GameOverPalette,
    GameOverHold,
    /// A country begins.
    StageStart,
    /// The demo's colours loading: the country's, then the stage's.
    DemoCountryPalette,
    DemoStagePalette,
    /// Waiting for the country's screen, and for the next opponent's.
    AwaitCountryScreen,
    AwaitOpponentIntro,
    /// The fighters walk in.
    Intro,
    /// FIGHT!, with frames left to show it.
    FightShown {
        left: u16,
    },
    /// The attract mode's entry, then its title's start.
    AttractJoin,
    AttractStart,
    /// The title's picture at a position.
    AttractScroll {
        step: u16,
    },
    /// One of the title's texts.
    AttractTitleBlock {
        index: u16,
    },
    /// The logo over the picture, then alone, in two sleeps.
    AttractLogoHold,
    AttractWait300 {
        second_sleep: bool,
    },
    /// The ranking, with no new entry in it.
    AttractRanking,
    /// The start screen's entry, then its loop.
    StartScreenEntry,
    StartScreen,
    /// The select of two countries: its colours loading, then its loop.
    CountrySelectArm,
    CountrySelectLoop {
        first: bool,
    },
    /// The select of four, the marker in one of the map's corners.
    CountrySelect4Arm,
    CountrySelect4Loop {
        first: bool,
        column: u16,
        row: u16,
    },
    /// The challenger's screen: the first text, the second being typed and
    /// held, and the wait for the wipe.
    ChallengerHold1,
    ChallengerTyping {
        writer: TextWriter,
    },
    ChallengerHold2,
    ChallengerWipe,
    /// The name entry: its colours loading, then its loop.
    NameEntryPalette {
        ret: RankingReturn,
    },
    NameEntryLoop {
        ret: RankingReturn,
    },
    /// The ranking with the new entry blinking.
    RankingMarked {
        ret: RankingReturn,
    },

    /// In a timing stage, a breaking stage, or the ending.
    Timing(TimingStage, Timing),
    Breaking(BreakingStage, Breaking),
    Ending(Ending),
}

/// Where the game goes on after a ranking's screens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RankingReturn {
    /// The versus winner's games against the CPU.
    VersusCarry,
    /// The continue, after a match lost to the CPU.
    CpuMatchLose,
    /// P2's own place, then the game over.
    GameOverP1,
    /// The game over.
    GameOverP2,
    /// The demo.
    Attract,
}

// Canonical gameplay schema: explicit tags and exhaustive fields.
crate::canonical::canonical_enum!(Flow, "Flow.v2";
    RoundStart => 0,
    FightLoop => 1,
    KoStart => 2,
    KoSettle => 3,
    Victory => 4,
    AwaitResult => 5,
    AwaitWipe => 6,
    AwaitAnnounce { new_opponent } => 7,
    AwaitWinScreen { versus } => 8,
    AwaitMatchWipe { versus } => 9,
    VersusCarryStagePalette => 10,
    VersusCarryCountryPalette => 11,
    AwaitCpuWinScreen => 12,
    AwaitCpuMatchWipe => 13,
    ContinuePalette1 => 14,
    ContinuePalette2 => 15,
    ContinueLoop => 16,
    ContinueAccept => 17,
    ContinueCountryPalette => 18,
    ContinueStagePalette => 19,
    TimeOverStart => 20,
    TimeOverHold { left } => 21,
    AwaitDraw => 22,
    DoubleKoSettle => 23,
    DoubleKoHold { left } => 24,
    AwaitGameOverWipe => 25,
    GameOverCycle { index, effect_ticks, entries_left } => 26,
    GameOverDrain => 27,
    GameOverAwaitEvent => 28,
    GameOverPalette => 29,
    GameOverHold => 30,
    StageStart => 31,
    DemoCountryPalette => 32,
    DemoStagePalette => 33,
    AwaitCountryScreen => 34,
    AwaitOpponentIntro => 35,
    Intro => 36,
    FightShown { left } => 37,
    AttractJoin => 38,
    AttractStart => 39,
    AttractScroll { step } => 40,
    AttractTitleBlock { index } => 41,
    AttractLogoHold => 42,
    AttractWait300 { second_sleep } => 43,
    AttractRanking => 44,
    StartScreenEntry => 45,
    StartScreen => 46,
    CountrySelectArm => 47,
    CountrySelectLoop { first } => 48,
    CountrySelect4Arm => 49,
    CountrySelect4Loop { first, column, row } => 50,
    ChallengerHold1 => 51,
    ChallengerTyping { writer } => 52,
    ChallengerHold2 => 53,
    ChallengerWipe => 54,
    NameEntryPalette { ret } => 55,
    NameEntryLoop { ret } => 56,
    RankingMarked { ret } => 57,
    Timing(stage, step) => 58,
    Breaking(stage, step) => 59,
    Ending(step) => 60,
);

crate::canonical::canonical_enum!(RankingReturn, "RankingReturn.v1";
    VersusCarry => 0,
    CpuMatchLose => 1,
    GameOverP1 => 2,
    GameOverP2 => 3,
    Attract => 4,
);

/// Where slot 1 sleeps next, and for how long.
type Next = (Flow, Yield);

/// The effects the flow makes outside a fight: the breaking stages'
/// stacks, the name entry's cursor and the game over's, for the check at
/// load ([`crate::known`]).
pub(crate) fn templates(rom: Rom<'_>) -> Vec<u32> {
    let mut templates = breaking::STACKS.to_vec();
    templates.push(layout::CURSOR_EFFECT);
    templates.extend(continuation::game_over_templates(rom));
    templates
}

/// Sleep for `frames`, to go on at `next`.
fn sleep(frames: u8, next: Flow) -> Next {
    (next, Yield::Sleep(frames))
}

/// Sleep as the fight's loop does, by the speed setting and the slow
/// motion.
fn pause(bus: &Bus, io: &Io, next: Flow) -> Next {
    sleep(speed_sleep_frames(bus, io.dsw1), next)
}

/// Ask slot 2 for a screen and wait for its end, to go on at `next`.
fn request(bus: &mut Bus, io: &Io, event: Event, next: Flow) -> Next {
    request_event(bus, event);
    pause(bus, io, next)
}

/// Whether slot 1 waits here for slot 2 to clear the event's bit.
fn awaits_event(at: Flow) -> bool {
    matches!(
        at,
        Flow::AwaitResult
            | Flow::AwaitWipe
            | Flow::AwaitAnnounce { .. }
            | Flow::AwaitWinScreen { .. }
            | Flow::AwaitMatchWipe { .. }
            | Flow::AwaitCpuWinScreen
            | Flow::AwaitCpuMatchWipe
            | Flow::AwaitDraw
            | Flow::AwaitGameOverWipe
            | Flow::AwaitCountryScreen
            | Flow::AwaitOpponentIntro
            | Flow::ChallengerWipe
    )
}

impl Flow {
    /// The sleep of a task the original's memory holds, if it is in a bonus
    /// stage or the ending.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn saved_after_country(resume: u32, task: &Saved) -> Option<Flow> {
        if let Some((stage, at)) = Timing::saved(resume, task) {
            return Some(Flow::Timing(stage, at));
        }
        if let Some((stage, at)) = Breaking::saved(resume, task) {
            return Some(Flow::Breaking(stage, at));
        }
        Ending::saved(resume, task).map(Flow::Ending)
    }
}

/// Begin a game at its first country with no credit, start screen or
/// select (a direct start, sf1-port's SM3): what a credit in the attract
/// mode, the start button for `mode` and the choice of `route` leave.
/// Returns where slot 1 then sleeps.
pub(crate) fn start_directly(
    scheduler: &mut Scheduler,
    bus: &mut Bus,
    io: &Io,
    mode: state::GameMode,
    route: u8,
) -> Next {
    // As the credit does (inputs/random.rs), which spawns the start screen
    // in slot 1. The difficulty it sets back is still the switch's: no game
    // has been played since the boot.
    scheduler.kill(bus, layout::SCREEN_SLOT);
    scheduler.spawn(bus, 1, crate::inputs::layout::START_SCREEN_ENTRY);
    start::begin_directly(bus, mode);
    select::leave_directly(scheduler, bus, io, route)
}

/// Slot 1's step: from the place `at` to its next sleep.
pub(crate) fn run(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, at: &mut Flow) -> Yield {
    let (next, then) = step(scheduler, bus, io, *at);
    *at = next;
    then
}

fn step(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, at: Flow) -> Next {
    let event = bus.game.play.scene.event;
    if event && awaits_event(at) {
        return pause(bus, io, at);
    }
    match at {
        Flow::AttractJoin => attract::start(scheduler, bus),
        Flow::AttractStart => attract::show_title(bus),
        Flow::AttractScroll { step } => attract::scroll_title(bus, step + 1),
        Flow::AttractTitleBlock { index } => attract::after_text(bus, index),
        Flow::AttractLogoHold => attract::leave_logo(bus),
        Flow::AttractWait300 {
            second_sleep: false,
        } => attract::hold_logo(),
        Flow::AttractWait300 { second_sleep: true } => attract::show_ranking(bus),
        Flow::AttractRanking => ranking::wait(scheduler, bus, io),

        Flow::StartScreenEntry => start::open(scheduler, bus, io),
        Flow::StartScreen => start::frame(scheduler, bus, io),
        Flow::CountrySelectArm => select::arm(bus, Flow::CountrySelectLoop { first: true }),
        Flow::CountrySelectLoop { .. } => select::frame_two(scheduler, bus, io),
        Flow::CountrySelect4Arm => {
            let corner = Flow::CountrySelect4Loop {
                first: true,
                column: 0,
                row: 0,
            };
            select::arm(bus, corner)
        }
        Flow::CountrySelect4Loop { column, row, .. } => {
            select::frame_four(scheduler, bus, io, column, row)
        }

        Flow::StageStart => stage::begin(bus, io),
        Flow::DemoCountryPalette | Flow::AwaitCountryScreen | Flow::VersusCarryCountryPalette => {
            stage::enter(bus, io)
        }
        Flow::DemoStagePalette => stage::enter_demo(bus, io),
        Flow::ContinueStagePalette => stage::next_opponent(bus, io),
        Flow::AwaitOpponentIntro => stage::announce(bus, io, true),
        Flow::AwaitAnnounce { new_opponent } => stage::enter_ring(bus, io, new_opponent),
        Flow::Intro => stage::walk_in(bus, io),
        Flow::FightShown { left } => stage::show_fight(bus, io, left),

        Flow::RoundStart => round::begin(bus, io),
        Flow::FightLoop => round::after_frame(bus, io),
        Flow::ChallengerHold1 => round::announce_challenger(bus),
        Flow::ChallengerTyping { writer } => round::type_challenger(bus, writer),
        Flow::ChallengerHold2 => round::leave_challenger(bus, io),
        Flow::ChallengerWipe => round::start_versus(bus, io),

        Flow::KoStart => outcome::knock_out(bus, io),
        Flow::KoSettle => outcome::settle_knock_out(scheduler, bus, io),
        Flow::Victory => outcome::pose(bus, io),
        Flow::AwaitResult => outcome::after_result(bus, io),
        Flow::AwaitDraw => outcome::after_round(bus, io),
        Flow::AwaitWipe => outcome::next_round(bus, io),
        Flow::TimeOverStart => outcome::time_over(scheduler, bus, io),
        Flow::TimeOverHold { left } => outcome::show_time_over(scheduler, bus, io, left),
        Flow::DoubleKoSettle => outcome::settle_double(scheduler, bus, io),
        Flow::DoubleKoHold { left } => outcome::show_double(scheduler, bus, io, left),

        Flow::AwaitWinScreen { versus } => {
            match_end::wipe(bus, io, Flow::AwaitMatchWipe { versus })
        }
        Flow::AwaitMatchWipe { versus: true } => match_end::part(bus, io),
        Flow::AwaitMatchWipe { versus: false } => match_end::beat_opponent(bus, io),
        Flow::AwaitCpuWinScreen => match_end::wipe(bus, io, Flow::AwaitCpuMatchWipe),
        Flow::AwaitCpuMatchWipe => match_end::lose(bus),
        Flow::VersusCarryStagePalette => match_end::carry_country(bus, io),

        Flow::ContinuePalette1 => continuation::load_background(bus),
        Flow::ContinuePalette2 => continuation::start_countdown(bus),
        Flow::ContinueLoop => continuation::count_down_frame(bus, io),
        Flow::ContinueAccept => continuation::accept(bus, io),
        Flow::ContinueCountryPalette => {
            crate::display::request_stage_palette(bus);
            pause(bus, io, Flow::ContinueStagePalette)
        }
        Flow::GameOverCycle {
            index,
            effect_ticks,
            entries_left,
        } => continuation::run_effects(bus, index, effect_ticks, entries_left),
        Flow::GameOverDrain => continuation::drain_effects(bus),
        Flow::GameOverAwaitEvent if event => sleep(1, at),
        Flow::GameOverAwaitEvent | Flow::GameOverHold => continuation::reset(scheduler, bus, io),
        Flow::GameOverPalette => continuation::hold_game_over(bus),
        Flow::AwaitGameOverWipe => continuation::game_over(bus),

        Flow::NameEntryPalette { ret } => ranking::start_name_entry(bus, ret),
        Flow::NameEntryLoop { ret } => ranking::name_entry_frame(bus, ret),
        Flow::RankingMarked { ret } => ranking::wait_marked(scheduler, bus, io, ret),

        Flow::Timing(stage, from) => timing::step(bus, io, stage, from),
        Flow::Breaking(stage, from) => breaking::step(bus, io, stage, from),
        Flow::Ending(from) => ending::step(bus, io, from),
    }
}
