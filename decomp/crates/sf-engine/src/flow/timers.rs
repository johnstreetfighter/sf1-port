//! Slot 0's timers: the round's TIME and four countdowns the screens use.
//! A screen starts one by its bit in [`Timers::starts`]; slot 0 runs a
//! pass of them each frame.

use super::layout::{RANKING_TIMER_FRAMES, TIME_SETTINGS};
use super::numbers::{count_down, count_down_times};
use crate::canonical::canonical_struct;
use crate::fighter::Bus;

/// The timers' bits in [`Timers::starts`]. The last countdown has two: 5
/// seconds for the country select, 10 for the bonus stages.
pub(crate) const START_ROUND: u8 = 0x01;
pub(crate) const START_NAME: u8 = 0x04;
pub(crate) const START_RANKING: u8 = 0x08;
pub(crate) const START_SELECT: u8 = 0x10;
pub(crate) const START_BONUS: u8 = 0x20;
const START_CONTINUE: u8 = 0x02;

/// TIME counts down every 19th pass: when this many have been counted. Three
/// times a second, kept deliberately (the fix is
/// `real_second_timer_and_draws`).
const TIME_STEP: u8 = 0x12;
/// With the real-seconds fix, every 60th.
const TIME_STEP_SECONDS: u8 = 59;

/// The timers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Timers {
    /// The timers to start, a bit each; slot 0 clears them as it does.
    pub(crate) starts: u8,
    /// The round's TIME, its three digits, and the frames counted towards
    /// its next step.
    pub(crate) time: [u8; 3],
    pub(crate) time_frames: u8,
    pub(crate) continuation: Countdown,
    pub(crate) name: Countdown,
    pub(crate) ranking: Countdown,
    /// The country select's, and the bonus stages'.
    pub(crate) select: Countdown,
}

canonical_struct!(Timers, "Timers.v1", {
    starts, time, time_frames, continuation, name, ranking, select,
});

/// A countdown in seconds and hundredths, counted down 3 hundredths every
/// second frame, so its seconds are a little long.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Countdown {
    /// Two digits each. The hundredths are always a multiple of 3.
    pub(crate) seconds: [u8; 2],
    pub(crate) hundredths: [u8; 2],
    /// The passes to its next step.
    pub(crate) passes: u8,
    /// It has run out. 1 and 0 are all the code writes.
    pub(crate) done: bool,
}

canonical_struct!(Countdown, "Countdown.v1", { seconds, hundredths, passes, done });

/// The passes from one step to the next, and the hundredths it takes.
const STEP_PASSES: u8 = 2;
const STEP_HUNDREDTHS: u8 = 3;
const NINETY_NINE: [u8; 2] = [9, 9];
const THIRTY_THREE: [u8; 2] = [3, 3];
const THREE_SECONDS: [u8; 2] = [0, 3];
const FIVE_SECONDS: [u8; 2] = [0, 5];
const TEN_SECONDS: [u8; 2] = [1, 0];
const THIRTY_SECONDS: [u8; 2] = [3, 0];

impl Countdown {
    /// Whether the hundredths are at 99 (a text that blinks with the
    /// countdown is drawn) or at 33 (it is erased).
    pub(crate) fn blinks_on(&self) -> bool {
        self.hundredths == NINETY_NINE
    }

    pub(crate) fn blinks_off(&self) -> bool {
        self.hundredths == THIRTY_THREE
    }

    /// Stop it at 0.
    pub(crate) fn clear(&mut self) {
        self.seconds = [0; 2];
        self.hundredths = [0; 2];
    }

    fn start(&mut self, seconds: [u8; 2], passes: u8) {
        *self = Countdown {
            seconds,
            hundredths: [0; 2],
            passes,
            done: false,
        };
    }

    /// One pass. A countdown that has run out keeps counting its passes,
    /// kept deliberately: they wrap, and nothing reads them.
    fn step(&mut self) {
        self.passes = self.passes.wrapping_sub(1);
        if self.passes != 0 {
            return;
        }
        if self.hundredths != [0; 2] {
            count_down_times(&mut self.hundredths, STEP_HUNDREDTHS);
        } else if self.seconds != [0; 2] {
            count_down(&mut self.seconds);
            self.hundredths = NINETY_NINE;
        } else {
            self.done = true;
            return;
        }
        self.passes = STEP_PASSES;
    }
}

impl Timers {
    /// Take a timer's start bit: whether it was set.
    fn take_start(&mut self, bit: u8) -> bool {
        let set = self.starts & bit != 0;
        self.starts &= !bit;
        set
    }

    /// Whether TIME is at 0.
    pub(crate) fn time_is_up(&self) -> bool {
        self.time == [0; 3]
    }

    /// A pass of the round's TIME, a step of which is `step` frames after
    /// the last. Only the exact count steps it, kept deliberately: one past
    /// it would go on to 255 and round again.
    fn step_time(&mut self, step: u8) {
        if self.time_frames == step {
            self.time_frames = 0;
            count_down(&mut self.time);
        } else {
            self.time_frames = self.time_frames.wrapping_add(1);
        }
    }
}

/// One pass of slot 0's timers.
///
/// ROM: maincpu 0x3f4de..0x3f7b0 (pass 2)
pub fn run_timers(bus: &mut Bus) {
    let round_time: [u8; 3] = bus.digits(TIME_SETTINGS + 4 * bus.game.settings.round_time as u32);
    let ranking_passes = bus.rom.byte(RANKING_TIMER_FRAMES);
    let time_step = if bus.fixes.real_second_timer_and_draws {
        TIME_STEP_SECONDS
    } else {
        TIME_STEP
    };
    let timers = &mut bus.game.timers;
    if timers.take_start(START_ROUND) {
        timers.time = round_time;
    } else if !timers.time_is_up() {
        timers.step_time(time_step);
    }
    if timers.take_start(START_CONTINUE) {
        timers.continuation.start(TEN_SECONDS, STEP_PASSES);
    } else {
        timers.continuation.step();
    }
    if timers.take_start(START_NAME) {
        timers.name.start(THIRTY_SECONDS, STEP_PASSES);
    } else {
        timers.name.step();
    }
    if timers.take_start(START_RANKING) {
        timers.ranking.start(THREE_SECONDS, ranking_passes);
    } else {
        timers.ranking.step();
    }
    let starts = timers.starts;
    if starts & (START_SELECT | START_BONUS) != 0 {
        // Any other bit beside the select's makes it the bonus stage's
        // time, kept deliberately: the original tests the whole byte.
        let seconds = if starts == START_SELECT {
            FIVE_SECONDS
        } else {
            TEN_SECONDS
        };
        timers.select.start(seconds, STEP_PASSES);
        timers.starts = starts & 0x0f;
    } else {
        timers.select.step();
    }
}
