//! The breaking stages, after the second country and the fourth: ten
//! seconds to break stacks of blocks with the fight's own moves. The
//! stacks are effects ([`crate::hits`] breaks them and counts the points).
//!
//! The original has the code twice; the second copy differs only in the
//! stacks, the scene and the points there are.

use super::bonus::{draw_timer, hold_frames, leave, player, BLINKS_AFTER_FIRST, BLINK_FRAMES};
use super::layout::{
    sound, text, BACKGROUND, BG_PALETTE, FG_PALETTE, FOREGROUND, SCORE_COMPARED, SPRITES,
    TEXT_LAYER, TITLE_BG_COLOURS, TITLE_FG_COLOURS,
};
use super::numbers::{check_top_score, compare};
use super::objects::clear_all;
use super::state::{Scene, SceneKind};
use super::timers::START_BONUS;
use super::{pause, sleep, Flow, Next};
use crate::display::layers::{set_bg_scroll, set_fg_scroll};
use crate::display::{
    clear_text_layer, decimal, draw_number, erase_block, gfx_on, request_palette, text_block,
};
use crate::fighter::Bus;
use crate::inputs::buttons::reset_latches;
#[cfg(any(test, feature = "projection"))]
use crate::scheduler::restore::Saved;
use crate::tasks::Io;
use std::cmp::Ordering;

/// Which of the two stages: after the second country, or the fourth.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BreakingStage {
    First,
    Second,
}

/// Where a breaking stage sleeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Breaking {
    /// The colours loading: the background's, then the foreground's.
    BackgroundPalette,
    ForegroundPalette,
    /// The prompt is off, or on, with so many blinks left after this one.
    PromptGone {
        left: u16,
    },
    PromptShown {
        left: u16,
    },
    /// The countdown starts; then the stage's loop.
    Ready,
    Loop,
    /// It is over, once the fighter's move is; then so many frames more.
    Settle,
    Rest {
        left: u16,
    },
    /// The stage is held as it is, then with the points.
    Held,
    Counted,
}

crate::canonical::canonical_enum!(BreakingStage, "BreakingStage.v1";
    First => 0,
    Second => 1,
);

crate::canonical::canonical_enum!(Breaking, "Breaking.v1";
    BackgroundPalette => 0,
    ForegroundPalette => 1,
    PromptGone { left } => 2,
    PromptShown { left } => 3,
    Ready => 4,
    Loop => 5,
    Settle => 6,
    Rest { left } => 7,
    Held => 8,
    Counted => 9,
);

/// The stacks, effect templates 0x20 bytes apart: the first stage has the
/// first three, the second the last four.
pub(super) const STACKS: [u32; 5] = [0x18e24, 0x18e44, 0x18e64, 0x18e84, 0x18ea4];

impl BreakingStage {
    #[cfg(any(test, feature = "projection"))]
    const ALL: [BreakingStage; 2] = [BreakingStage::First, BreakingStage::Second];

    fn stacks(self) -> &'static [u32] {
        match self {
            BreakingStage::First => &STACKS[..3],
            BreakingStage::Second => &STACKS[1..],
        }
    }

    /// Where the scene is on the foreground layer.
    fn scene(self) -> u16 {
        match self {
            BreakingStage::First => 0x1680,
            BreakingStage::Second => 0x1800,
        }
    }

    /// The first three digits of all the points there are.
    fn most(self) -> u32 {
        match self {
            BreakingStage::First => 0x41936,
            BreakingStage::Second => 0x421ee,
        }
    }
}
const MOST_DIGITS: usize = 3;
const SKY: u16 = 0x1380;

const TIME: u32 = 0x14832;
const TEN_SECONDS: u32 = 0x1484e;
const PROMPT: u32 = 0x14802;
const BONUS_POINTS: u32 = 0x14812;
const TIMER_CELLS: [u32; 2] = [TEXT_LAYER + 0x3c0, TEXT_LAYER + 0x3c6];
const TIMER_COLOUR: u16 = 0xa000;
const POINTS_CELL: u32 = TEXT_LAYER + 0x5bc;
const POINTS_COLOUR: u16 = 0x8000;
const MUSIC: u16 = 0x3b;
/// The frames the stage goes on once the fighter has come to rest.
const REST_FRAMES: u16 = 10;

fn at(stage: BreakingStage, frames: u8, next: Breaking) -> Next {
    sleep(frames, Flow::Breaking(stage, next))
}

/// Begin a stage.
///
/// ROM: maincpu 0x41740..0x418ac (pass 2); maincpu 0x41fe6..0x422ba (pass 2)
pub(super) fn start(bus: &mut Bus, stage: BreakingStage) -> Next {
    clear_text_layer(bus);
    clear_all(bus);
    bus.game.play.scene = Scene::BONUS;
    let player = player(bus);
    bus.place_bonus_player(player);
    bus.player_mut(player).clear_strengths();
    let other = bus.player(player).other_fighter;
    for &stack in stage.stacks() {
        bus.spawn_effect_absolute(stack, other);
        bus.run_effects();
    }
    bus.dispatch_fighters();
    text_block(bus, TIME);
    text_block(bus, TEN_SECONDS);
    set_fg_scroll(bus, stage.scene());
    set_bg_scroll(bus, SKY);
    request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
    at(stage, 1, Breaking::BackgroundPalette)
}

/// From one sleep of a stage to the next.
pub(super) fn step(bus: &mut Bus, io: &Io, stage: BreakingStage, from: Breaking) -> Next {
    match from {
        Breaking::BackgroundPalette => {
            request_palette(bus, TITLE_FG_COLOURS, FG_PALETTE);
            at(stage, 1, Breaking::ForegroundPalette)
        }
        Breaking::ForegroundPalette => {
            gfx_on(bus, SPRITES | FOREGROUND | BACKGROUND);
            bus.queue_sound(MUSIC);
            prompt(bus, stage, BLINKS_AFTER_FIRST)
        }
        Breaking::PromptGone { left } => prompt(bus, stage, left),
        Breaking::PromptShown { left } => {
            erase_block(bus, PROMPT);
            match left {
                0 => arm(bus, stage),
                _ => at(stage, BLINK_FRAMES, Breaking::PromptGone { left: left - 1 }),
            }
        }
        Breaking::Ready => frame(bus, io, stage),
        Breaking::Loop if all_broken(bus, stage) => settle(bus, io, stage),
        Breaking::Loop => frame(bus, io, stage),
        Breaking::Settle => {
            if bus.fighter(bus.fighter_of(player(bus))).is_busy() {
                return settle(bus, io, stage);
            }
            rest(bus, io, stage, REST_FRAMES)
        }
        Breaking::Rest { left: 1 } => at(stage, hold_frames(bus), Breaking::Held),
        Breaking::Rest { left } => rest(bus, io, stage, left.wrapping_sub(1)),
        Breaking::Held => {
            erase_block(bus, text::TIME_OVER);
            text_block(bus, BONUS_POINTS);
            let bonus = bus.game.bonus;
            draw_number(bus, bonus.won_shown(), POINTS_CELL, POINTS_COLOUR);
            if bus.fixes.bonus_blocks_pay_in_full {
                pay(bus, &bonus.won);
            }
            at(stage, hold_frames(bus), Breaking::Counted)
        }
        Breaking::Counted => leave(bus, io),
    }
}

/// The optional fix `bonus_blocks_pay_in_full`: the points shown go to the
/// score, as a timing stage's do. The original pays only the second stack's,
/// when it breaks.
fn pay(bus: &mut Bus, won: &[u8]) {
    let player = player(bus);
    let added = SCORE_COMPARED as usize;
    decimal::add(&mut bus.player_mut(player).score[..added], won);
    check_top_score(bus, player);
}

fn prompt(bus: &mut Bus, stage: BreakingStage, left: u16) -> Next {
    text_block(bus, PROMPT);
    at(stage, BLINK_FRAMES, Breaking::PromptShown { left })
}

/// The countdown starts, with no points won.
fn arm(bus: &mut Bus, stage: BreakingStage) -> Next {
    erase_block(bus, TEN_SECONDS);
    decimal::clear(&mut bus.game.bonus.won);
    bus.game.play.scene.kind = SceneKind::BonusFight;
    bus.game.timers.starts = START_BONUS;
    reset_latches(bus);
    at(stage, 1, Breaking::Ready)
}

/// Whether the points won are all there are. More than that would let the
/// stage run on to the end of its time, kept deliberately.
fn all_broken(bus: &Bus, stage: BreakingStage) -> bool {
    compare(
        &bus.game.bonus.won_shown()[..MOST_DIGITS],
        &bus.digits::<MOST_DIGITS>(stage.most()),
    ) == Ordering::Equal
}

/// A frame of the stage, or the end of its time.
///
/// ROM: maincpu 0x418ac..0x41950 (pass 2)
fn frame(bus: &mut Bus, io: &Io, stage: BreakingStage) -> Next {
    bus.input_handler(player(bus));
    draw_timer(bus, TIMER_CELLS, TIMER_COLOUR);
    if bus.game.timers.select.done {
        text_block(bus, text::TIME_OVER);
        bus.queue_sound(sound::TIME_OVER);
        return settle(bus, io, stage);
    }
    run_objects(bus, io, stage, Breaking::Loop)
}

/// The buttons count no more: the fighter ends the move they are in.
///
/// ROM: maincpu 0x41950..0x41a02 (pass 2)
fn settle(bus: &mut Bus, io: &Io, stage: BreakingStage) -> Next {
    run_objects(bus, io, stage, Breaking::Settle)
}

fn rest(bus: &mut Bus, io: &Io, stage: BreakingStage, left: u16) -> Next {
    run_objects(bus, io, stage, Breaking::Rest { left })
}

fn run_objects(bus: &mut Bus, io: &Io, stage: BreakingStage, next: Breaking) -> Next {
    bus.dispatch_fighters();
    bus.run_effects();
    pause(bus, io, Flow::Breaking(stage, next))
}

// ---- the original's places ---------------------------------------------------------

impl Breaking {
    /// Where the original goes on from this sleep, in each stage's code.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn resume(self, stage: BreakingStage) -> u32 {
        let first = match self {
            Breaking::BackgroundPalette => 0x41814,
            Breaking::ForegroundPalette => 0x4182e,
            Breaking::PromptGone { .. } => 0x4185c,
            Breaking::PromptShown { .. } => 0x4186e,
            Breaking::Ready => 0x418ac,
            Breaking::Loop => 0x4191c,
            Breaking::Settle => 0x41962,
            Breaking::Rest { .. } => 0x419a0,
            Breaking::Held => 0x419b4,
            Breaking::Counted => 0x419ee,
        };
        match stage {
            BreakingStage::First => first,
            BreakingStage::Second => first + 0x8b8,
        }
    }

    /// The sleep of a task the original's memory holds, by where it goes on
    /// and what it has saved.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn saved(resume: u32, task: &Saved) -> Option<(BreakingStage, Breaking)> {
        let places = [
            Breaking::BackgroundPalette,
            Breaking::ForegroundPalette,
            Breaking::PromptGone { left: task.d(1) },
            Breaking::PromptShown { left: task.d(1) },
            Breaking::Ready,
            Breaking::Loop,
            Breaking::Settle,
            Breaking::Rest {
                left: task.pushed_word(0),
            },
            Breaking::Held,
            Breaking::Counted,
        ];
        BreakingStage::ALL.into_iter().find_map(|stage| {
            let at = places.into_iter().find(|at| at.resume(stage) == resume)?;
            Some((stage, at))
        })
    }
}
