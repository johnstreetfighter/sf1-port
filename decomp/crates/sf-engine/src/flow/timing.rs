//! The timing stages, after the first country and the third: a power meter
//! runs up and down, and a punch at the right moment breaks what the
//! fighter stands before. The fighter, and those who watch, are pictures
//! on the scroll layers, one beside the other; what breaks is eight
//! sprites.
//!
//! The original has the code twice, each copy with its own tables. The
//! second differs only in those.

use super::bonus::{draw_timer, leave, player, BLINKS_AFTER_FIRST, BLINK_FRAMES};
use super::layout::{
    BACKGROUND, BG_PALETTE, FOREGROUND, SCORE_COMPARED, SPRITES, TEXT_LAYER, TITLE_BG_COLOURS,
};
use super::numbers::check_top_score;
use super::objects::clear_all;
use super::state::{GameMode, Scene, SceneKind};
use super::timers::START_SELECT;
use super::{sleep, Flow, Next};
use crate::display::layers::{set_bg_scroll, set_fg_scroll};
use crate::display::state::Sprite;
use crate::display::{
    clear_text_layer, decimal, draw_digits, draw_number, erase_block, gfx_on, request_palette,
    text_block,
};
use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId};
use crate::inputs::buttons::reset_latches;
#[cfg(any(test, feature = "projection"))]
use crate::scheduler::restore::Saved;
use crate::tasks::Io;

/// Which of the two stages: after the first country, or the third.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TimingStage {
    First,
    Second,
}

/// Where a timing stage sleeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Timing {
    /// The background's colours loading.
    Palette,
    /// The prompt is off, or on, with so many blinks left after this one.
    PromptGone {
        left: u16,
    },
    PromptShown {
        left: u16,
    },
    /// The prompt has gone: the buttons count from the next frame on.
    MeterReady,
    /// The meter runs; `next` is the level it goes to next.
    Meter {
        next: u8,
    },
    /// The punch: the next of the fighter's pictures.
    WindUp {
        next: u8,
    },
    /// What was hit comes apart: the next frame of it, and how many are
    /// left after it.
    Breaking {
        frame: u32,
        left: u16,
    },
    /// It is broken; the fighter has shown it; the watchers cheer, down
    /// and up again so many times more.
    Broken,
    Posed,
    CheerDown {
        left: u16,
    },
    CheerUp {
        left: u16,
    },
    /// The points are shown, in two sleeps.
    Counted,
    CountedOn,
    /// It did not break: the watchers laugh, three times.
    Missed,
    Laugh {
        laughed: u8,
    },
    LaughedOut,
}

crate::canonical::canonical_enum!(TimingStage, "TimingStage.v1";
    First => 0,
    Second => 1,
);

crate::canonical::canonical_enum!(Timing, "Timing.v1";
    Palette => 0,
    PromptGone { left } => 1,
    PromptShown { left } => 2,
    MeterReady => 3,
    Meter { next } => 4,
    WindUp { next } => 5,
    Breaking { frame, left } => 6,
    Broken => 7,
    Posed => 8,
    CheerDown { left } => 9,
    CheerUp { left } => 10,
    Counted => 11,
    CountedOn => 12,
    Missed => 13,
    Laugh { laughed } => 14,
    LaughedOut => 15,
);

/// The digits of the power.
const POWER_DIGITS: u32 = 3;

// ---- the stages' tables ------------------------------------------------------------

/// A stage's own tables.
struct Tables {
    /// What stands there to be broken: its place, its attribute, and its
    /// eight sprites.
    target: u32,
    /// The three digits the power spins by, before this address.
    power_step: u32,
    /// For each part of the meter, the least strengths and what each does.
    results: u32,
    /// For each result: how it comes apart and the points; and a sound.
    outcomes: u32,
    sounds: u32,
}

const TABLES: [Tables; 2] = [
    Tables {
        target: 0x412aa,
        power_step: 0x40f18,
        results: 0x410d0,
        outcomes: 0x4110a,
        sounds: 0x4112a,
    },
    Tables {
        target: 0x41f5e,
        power_step: 0x41bea,
        results: 0x41d96,
        outcomes: 0x41dc8,
        sounds: 0x41de0,
    },
];

impl TimingStage {
    #[cfg(any(test, feature = "projection"))]
    const ALL: [TimingStage; 2] = [TimingStage::First, TimingStage::Second];

    fn tables(self) -> &'static Tables {
        &TABLES[self as usize]
    }
}

/// The meter's bar at each level: the full, half and empty cells, a signed
/// count less one each.
const GAUGE: u32 = 0x414bc;
const GAUGE_SIZE: u32 = 4;
const GAUGE_TILES: [u16; 3] = [0xc2, 0xc1, 0xc0];
/// The colours of the player's fighter, 16 of them, and their place.
const P1_COLOURS: u32 = 0x41518;
const P2_COLOURS: u32 = 0x41538;
const COLOUR_BYTES: usize = 0x20;
const FIGHTER_COLOURS: usize = 0x3e0;
/// The pad strengths' limits, and for each strength the eight numbers one
/// of which is shown as the power, 4 bytes each.
const POWER_LIMITS: u32 = 0x4159e;
const POWER_NUMBERS: u32 = 0x415b4;
/// The punch's pictures: a scroll and the frames it is held, 4 bytes each.
/// The punch starts at the picture of the meter's part.
const WIND_UP: u32 = 0x4107a;
const WIND_UP_SIZE: u32 = 4;
const WIND_UP_END: u16 = 0xffff;
/// The end of a part's list of strengths.
const RESULTS_END: u8 = 0xff;

/// What comes apart: eight sprites, two rows of four, 32 dots apart.
const FIRST_SPRITE: usize = 4;
const SPRITE_COUNT: u32 = 8;
const SPRITE_COLUMNS: u32 = 4;
const SPRITE_STEP: u16 = 0x20;
/// A sprite's code word: the top bit flips it, and is no part of the code.
const FLIPPED: u16 = 0x8000;

// ---- texts, cells and sounds -------------------------------------------------------

const TIME: u32 = 0x14786;
const POWER_LABEL: u32 = 0x147a2;
const METER_LABEL: u32 = 0x147c0;
const PROMPT: u32 = 0x147d2;
const BONUS_POINTS: u32 = 0x147e2;

const TIMER_CELLS: [u32; 2] = [TEXT_LAYER + 0x492, TEXT_LAYER + 0x498];
const POWER_CELL: u32 = TEXT_LAYER + 0x712;
const GAUGE_CELL: u32 = TEXT_LAYER + 0x992;
const POINTS_CELL: u32 = TEXT_LAYER + 0x8c4;
const NUMBER_COLOUR: u16 = 0x3000;

const MUSIC: u16 = 0x3a;
const PUNCH: u16 = 0x8c;
const THUD: u16 = 0x10;
const PRIDE: u16 = 0x8e;
const REGRET: u16 = 0x8d;
const CHEER: u16 = 0xa0;
const LAUGHTER: u16 = 0x9f;

// ---- the pictures' places on the scroll layers -------------------------------------

/// The fighter's.
const READY: u16 = 0xd80;
const TENSE: u16 = 0xf00;
const STRAINED: u16 = 0x1080;
const TRIUMPHANT: u16 = 0x1380;
const BEATEN: u16 = 0x1500;
/// The watchers'.
const WAITING: u16 = 0xc00;
const WATCHING: u16 = 0xd80;
const ARMS_DOWN: u16 = 0xf00;
const ARMS_UP: u16 = 0x1080;
const LAUGHING: u16 = 0x1200;

/// The meter's highest level, and the frames it stays at each.
const TOP_LEVEL: u8 = 12;
/// Where the meter starts again, by a random number of 3 bits: at the top
/// of its first part or of its second. The original has a table of code
/// addresses for each stage, which agree.
const RESTARTS: [u8; 8] = {
    const SECOND: u8 = TOP_LEVEL - 3;
    [
        TOP_LEVEL, SECOND, TOP_LEVEL, SECOND, TOP_LEVEL, SECOND, SECOND, TOP_LEVEL,
    ]
};
const LEVEL_WAIT: u8 = 3;
/// The levels a part starts at, with the fighter's picture in it.
const PARTS: [(u8, u16); 3] = [(12, READY), (9, TENSE), (5, STRAINED)];

const CHEERS_AFTER_FIRST: u16 = 14;
const CHEER_FRAMES: u8 = 6;
const POSE_FRAMES: u8 = 30;
const BROKEN_FRAMES: u8 = 90;
const COUNTED_FRAMES: u8 = 120;
const LAUGH_FRAMES: [u8; 3] = [60, 60, 180];

fn at(stage: TimingStage, frames: u8, next: Timing) -> Next {
    sleep(frames, Flow::Timing(stage, next))
}

/// Begin a stage.
///
/// ROM: maincpu 0x40d30..0x40e6e (pass 2); maincpu 0x41a02..0x41f5e (pass 2)
pub(super) fn start(bus: &mut Bus, stage: TimingStage) -> Next {
    bus.game.play.scene = Scene::BONUS;
    bus.game.bonus.puncher = Some(player(bus));
    clear_text_layer(bus);
    for label in [TIME, POWER_LABEL, METER_LABEL] {
        text_block(bus, label);
    }
    draw_gauge(bus, 0);
    clear_all(bus);
    place_target(bus, stage.tables().target);
    set_fg_scroll(bus, READY);
    set_bg_scroll(bus, WAITING);
    request_palette(bus, TITLE_BG_COLOURS, BG_PALETTE);
    at(stage, 1, Timing::Palette)
}

/// From one sleep of a stage to the next.
pub(super) fn step(bus: &mut Bus, io: &Io, stage: TimingStage, from: Timing) -> Next {
    match from {
        Timing::Palette => {
            load_fighter_colours(bus);
            gfx_on(bus, SPRITES | FOREGROUND | BACKGROUND);
            prompt(bus, stage, BLINKS_AFTER_FIRST)
        }
        Timing::PromptGone { left } => prompt(bus, stage, left),
        Timing::PromptShown { left } => {
            erase_block(bus, PROMPT);
            match left {
                0 => arm(bus, stage),
                _ => at(stage, BLINK_FRAMES, Timing::PromptGone { left: left - 1 }),
            }
        }
        Timing::MeterReady => {
            bus.queue_sound(MUSIC);
            bus.game.bonus.meter_wait = 0;
            run_meter(bus, stage, TOP_LEVEL)
        }
        Timing::Meter { next } => run_meter(bus, stage, next),
        Timing::WindUp { next } => wind_up(bus, stage, next),
        Timing::Breaking { frame, left } => break_on(bus, stage, frame, left),
        Timing::Broken => {
            bus.queue_sound(PRIDE);
            set_fg_scroll(bus, TRIUMPHANT);
            at(stage, POSE_FRAMES, Timing::Posed)
        }
        Timing::Posed => {
            set_bg_scroll(bus, ARMS_DOWN);
            bus.queue_sound(CHEER);
            let left = CHEERS_AFTER_FIRST;
            at(stage, CHEER_FRAMES, Timing::CheerDown { left })
        }
        Timing::CheerDown { left } => {
            set_bg_scroll(bus, ARMS_UP);
            at(stage, CHEER_FRAMES, Timing::CheerUp { left })
        }
        Timing::CheerUp { left } => cheer_on(bus, stage, left),
        Timing::Counted => at(stage, COUNTED_FRAMES, Timing::CountedOn),
        Timing::Missed => {
            bus.queue_sound(REGRET);
            set_fg_scroll(bus, BEATEN);
            at(stage, LAUGH_FRAMES[0], Timing::Laugh { laughed: 0 })
        }
        Timing::Laugh { laughed } => laugh(bus, stage, laughed),
        Timing::CountedOn | Timing::LaughedOut => leave(bus, io),
    }
}

fn prompt(bus: &mut Bus, stage: TimingStage, left: u16) -> Next {
    text_block(bus, PROMPT);
    at(stage, BLINK_FRAMES, Timing::PromptShown { left })
}

/// The player whose punch it is.
fn puncher(bus: &Bus) -> PlayerId {
    bus.game.bonus.puncher.expect("a player at the stage")
}

/// The countdown starts, and a punch counts from here on.
fn arm(bus: &mut Bus, stage: TimingStage) -> Next {
    bus.game.bonus.meter_part = 0;
    bus.game.timers.starts = START_SELECT;
    let player = puncher(bus);
    bus.player_mut(player).clear_strengths();
    bus.game.play.scene.kind = SceneKind::BonusFight;
    set_bg_scroll(bus, WATCHING);
    reset_latches(bus);
    at(stage, 1, Timing::MeterReady)
}

// ---- the meter ---------------------------------------------------------------------

/// A frame of the meter, up to a punch or the end of the time. The meter
/// falls a level at a time from the top, and then starts again there or at
/// its second part.
///
/// ROM: maincpu 0x40e6e..0x4101e (pass 2)
fn run_meter(bus: &mut Bus, stage: TimingStage, mut next: u8) -> Next {
    loop {
        draw_timer(bus, TIMER_CELLS, NUMBER_COLOUR);
        spin_power(bus, stage);
        let punched = bus.player(puncher(bus)).punch != 0;
        if bus.game.timers.select.done || punched {
            return punch(bus, stage);
        }
        if bus.game.bonus.meter_wait != 0 {
            bus.game.bonus.meter_wait -= 1;
            return at(stage, 1, Timing::Meter { next });
        }
        if let Some(part) = PARTS.iter().position(|&(level, _)| level == next) {
            bus.game.bonus.meter_part = part as u8;
            set_fg_scroll(bus, PARTS[part].1);
        }
        draw_gauge(bus, next);
        next = match next {
            0 => RESTARTS[roll(bus, 1) as usize],
            level => level - 1,
        };
        bus.game.bonus.meter_wait = LEVEL_WAIT;
    }
}

/// The power spins through 000, 111 and so on to 999.
fn spin_power(bus: &mut Bus, stage: TimingStage) {
    let mut power = bus.game.bonus.power;
    if power == [9; 3] {
        decimal::clear(&mut power);
    } else {
        let step: [u8; 3] = bus.digits(stage.tables().power_step);
        decimal::add(&mut power, &step);
    }
    bus.game.bonus.power = power;
    draw_number(bus, &power, POWER_CELL, NUMBER_COLOUR);
}

/// A random number of 3 bits, from one of the random state's bytes.
fn roll(bus: &Bus, byte: usize) -> u32 {
    u32::from(bus.game.inputs.random.nibble(byte)) >> 1
}

/// ROM: maincpu 0x4147e..0x414bc (pass 2)
fn draw_gauge(bus: &mut Bus, level: u8) {
    let counts = GAUGE + GAUGE_SIZE * level as u32;
    let mut cell = GAUGE_CELL;
    for (kind, tile) in (0..).zip(GAUGE_TILES) {
        for _ in 0..=bus.rb(counts + kind) as i8 {
            bus.ww(cell, tile);
            cell += 2;
        }
    }
}

// ---- the punch ---------------------------------------------------------------------

/// The punch, or the end of the time, which is a punch without strength.
///
/// ROM: maincpu 0x4103e..0x4105a (pass 2)
fn punch(bus: &mut Bus, stage: TimingStage) -> Next {
    settle_power(bus);
    bus.queue_sound(PUNCH);
    let part = bus.game.bonus.meter_part;
    wind_up(bus, stage, part)
}

/// The strength of the punch, 0 to 10, and one of its eight numbers shown
/// as the power.
///
/// ROM: maincpu 0x41558..0x4159e (pass 2)
fn settle_power(bus: &mut Bus) {
    let player = puncher(bus);
    let fighter = bus.fighter_of(player);
    let held = bus.fighter_mut(fighter);
    (held.strength, held.held_kick) = (0, 0);
    let limit = bus.pick_by_strength(player, Button::Punch, POWER_LIMITS, fighter);
    let numbers = bus.rl(POWER_NUMBERS + 4 * u32::from(limit.map_or(0, |limit| limit.0)));
    let number = numbers + 4 * roll(bus, 5);
    draw_digits(bus, number, POWER_CELL, NUMBER_COLOUR, POWER_DIGITS);
}

/// ROM: maincpu 0x4105a..0x4107a (pass 2)
fn wind_up(bus: &mut Bus, stage: TimingStage, mut next: u8) -> Next {
    loop {
        let picture = WIND_UP + WIND_UP_SIZE * next as u32;
        let scroll = bus.rw(picture);
        if scroll == WIND_UP_END {
            return land(bus, stage);
        }
        set_fg_scroll(bus, scroll);
        next += 1;
        let frames = bus.rw(picture + 2);
        if frames != 0 {
            return at(stage, frames as u8, Timing::WindUp { next });
        }
    }
}

/// The punch lands. The part the meter was in sets the strengths it takes,
/// and each strength reached has its own result.
///
/// ROM: maincpu 0x4108a..0x41158 (pass 2)
fn land(bus: &mut Bus, stage: TimingStage) -> Next {
    let tables = stage.tables();
    let mut result = bus.rl(tables.results + 4 * u32::from(bus.game.bonus.meter_part));
    let strength = bus.fighter(bus.fighter_of(puncher(bus))).strength;
    if strength < bus.rb(result) {
        bus.queue_sound(THUD);
        return at(stage, BROKEN_FRAMES, Timing::Missed);
    }
    while bus.rb(result + 2) != RESULTS_END && strength >= bus.rb(result + 2) {
        result += 2;
    }
    let result = bus.rb(result + 1) as u32;
    bus.queue_sound(bus.rw(tables.sounds + 2 * result));
    let outcome = tables.outcomes + 8 * result;
    bus.game.bonus.won = bus.digits(bus.rl(outcome + 4));
    let frames = bus.rl(outcome);
    show_broken(bus, stage, frames + 2, bus.rw(frames))
}

/// A frame of what comes apart: its eight sprites, and how long it stays.
fn show_broken(bus: &mut Bus, stage: TimingStage, frame: u32, left: u16) -> Next {
    draw_target(bus, frame);
    let frames = frame + 2 * SPRITE_COUNT;
    let next = Timing::Breaking {
        frame: frames + 2,
        left,
    };
    at(stage, bus.rw(frames) as u8, next)
}

/// ROM: maincpu 0x41158..0x411ba (pass 2)
fn break_on(bus: &mut Bus, stage: TimingStage, frame: u32, left: u16) -> Next {
    match left {
        0 => at(stage, BROKEN_FRAMES, Timing::Broken),
        _ => show_broken(bus, stage, frame, left - 1),
    }
}

/// After the last cheer the points are shown, and added to the score.
///
/// ROM: maincpu 0x411ba..0x412aa (pass 2)
fn cheer_on(bus: &mut Bus, stage: TimingStage, left: u16) -> Next {
    set_bg_scroll(bus, ARMS_DOWN);
    if left != 0 {
        return at(stage, CHEER_FRAMES, Timing::CheerDown { left: left - 1 });
    }
    text_block(bus, BONUS_POINTS);
    let bonus = bus.game.bonus;
    draw_number(bus, bonus.won_shown(), POINTS_CELL, NUMBER_COLOUR);
    let player = puncher(bus);
    let added = SCORE_COMPARED as usize;
    decimal::add(&mut bus.player_mut(player).score[..added], &bonus.won);
    check_top_score(bus, player);
    at(stage, COUNTED_FRAMES, Timing::Counted)
}

fn laugh(bus: &mut Bus, stage: TimingStage, laughed: u8) -> Next {
    if laughed == 0 {
        set_bg_scroll(bus, LAUGHING);
    }
    bus.queue_sound(LAUGHTER);
    let frames = LAUGH_FRAMES[laughed as usize];
    let next = match laughed {
        2 => Timing::LaughedOut,
        _ => Timing::Laugh {
            laughed: laughed + 1,
        },
    };
    at(stage, frames, next)
}

// ---- the sprites and the colours ---------------------------------------------------

/// ROM: maincpu 0x4141a..0x41468 (pass 2)
fn place_target(bus: &mut Bus, target: u32) {
    let (y, x) = (bus.rw(target), bus.rw(target + 2));
    let attribute = bus.rw(target + 4);
    for k in 0..SPRITE_COUNT {
        let (row, column) = ((k / SPRITE_COLUMNS) as u16, (k % SPRITE_COLUMNS) as u16);
        let code = bus.rw(target + 6 + 2 * k);
        let flip = if code & FLIPPED != 0 {
            Sprite::FLIP_X
        } else {
            0
        };
        let sprite = Sprite {
            code: code & !FLIPPED,
            attribute: attribute | flip,
            y: y.wrapping_add(SPRITE_STEP * row),
            x: x.wrapping_add(SPRITE_STEP * column),
        };
        *bus.game.sprite_mut(FIRST_SPRITE + k as usize) = sprite;
    }
}

/// ROM: maincpu 0x41468..0x4147e (pass 2)
fn draw_target(bus: &mut Bus, codes: u32) {
    for k in 0..SPRITE_COUNT {
        let k = k as usize;
        let sprite = Sprite {
            code: bus.rw(codes + 2 * k as u32),
            ..bus.game.sprite(FIRST_SPRITE + k)
        };
        *bus.game.sprite_mut(FIRST_SPRITE + k) = sprite;
    }
}

/// ROM: maincpu 0x414f0..0x41518 (pass 2)
fn load_fighter_colours(bus: &mut Bus) {
    let colours = if bus.game.play.mode == GameMode::P1VsCpu {
        P1_COLOURS
    } else {
        P2_COLOURS
    };
    for i in 0..COLOUR_BYTES {
        bus.palette[FIGHTER_COLOURS + i] = bus.rb(colours + i as u32);
    }
}

// ---- the original's places ---------------------------------------------------------

/// Where the original's code goes on at each of the meter's levels from the
/// top; the last four share one place, with a count on the stack.
#[cfg(any(test, feature = "projection"))]
const METER_CODE: [u32; 10] = [
    0x40f20, 0x40f44, 0x40f56, 0x40f68, 0x40f8e, 0x40fa0, 0x40fb2, 0x40fc4, 0x40fea, 0x40ffe,
];
#[cfg(any(test, feature = "projection"))]
const COUNTED_LEVELS: usize = METER_CODE.len() - 1;

impl TimingStage {
    /// How much further on the second stage's meter is.
    #[cfg(any(test, feature = "projection"))]
    fn meter_shift(self) -> u32 {
        match self {
            TimingStage::First => 0,
            TimingStage::Second => 0xcd2,
        }
    }

    /// The level the meter goes to at a place of the original's.
    #[cfg(any(test, feature = "projection"))]
    fn level_of(self, code: u32, count: u16) -> Option<u8> {
        let at = METER_CODE
            .iter()
            .position(|&c| c + self.meter_shift() == code)?;
        if at == COUNTED_LEVELS {
            return (count as u8).checked_sub(1);
        }
        Some(TOP_LEVEL - at as u8)
    }

    /// The original's place for the meter's next level, and its count.
    #[cfg(feature = "seam")]
    pub(crate) fn meter_code(self, next: u8) -> (u32, Option<u16>) {
        let at = (TOP_LEVEL - next) as usize;
        let count = (at >= COUNTED_LEVELS).then_some(next as u16 + 1);
        (
            METER_CODE[at.min(COUNTED_LEVELS)] + self.meter_shift(),
            count,
        )
    }

    /// For each result, the first frame of what comes apart and how many
    /// follow it.
    #[cfg(feature = "seam")]
    pub(crate) fn breakings(self, bus: &Bus) -> Vec<(u32, u16)> {
        let results = (self.tables().sounds - self.tables().outcomes) / 8;
        let frames = |k| bus.rl(self.tables().outcomes + 8 * k);
        (0..results)
            .map(|k| (frames(k) + 2, bus.rw(frames(k))))
            .collect()
    }
}

/// The bytes of a frame of what comes apart.
#[cfg(feature = "seam")]
pub(crate) const BREAKING_FRAME: u32 = 2 * SPRITE_COUNT + 2;

/// A wind-up's register: past the picture shown.
#[cfg(feature = "seam")]
pub(crate) fn wind_up_register(next: u8) -> u32 {
    WIND_UP + WIND_UP_SIZE * next as u32
}

impl Timing {
    /// Where the original goes on from this sleep, in each stage's code.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn resume(self, stage: TimingStage) -> u32 {
        let places = match self {
            Timing::Palette => [0x40dd4, 0x41aa6],
            Timing::PromptGone { .. } => [0x40dfc, 0x41ace],
            Timing::PromptShown { .. } => [0x40e0e, 0x41ae0],
            Timing::MeterReady => [0x40e56, 0x41b28],
            Timing::Meter { .. } => [0x40f14, 0x41be6],
            Timing::WindUp { .. } => [0x41078, 0x41d4e],
            Timing::Breaking { .. } => [0x41158, 0x41e0c],
            Timing::Broken => [0x41166, 0x41e1a],
            Timing::Posed => [0x41184, 0x41e38],
            Timing::CheerDown { .. } => [0x411a6, 0x41e5a],
            Timing::CheerUp { .. } => [0x411ba, 0x41e6e],
            Timing::Counted => [0x4120c, 0x41ec0],
            Timing::CountedOn => [0x41212, 0x41ec6],
            Timing::Missed => [0x4123a, 0x41eee],
            Timing::Laugh { laughed: 0 } => [0x41258, 0x41f0c],
            Timing::Laugh { laughed: 1 } => [0x41276, 0x41f2a],
            Timing::Laugh { .. } => [0x41286, 0x41f3a],
            Timing::LaughedOut => [0x41296, 0x41f4a],
        };
        places[stage as usize]
    }

    /// The sleep of a task the original's memory holds, by where it goes on
    /// and what it has saved.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn saved(resume: u32, task: &Saved) -> Option<(TimingStage, Timing)> {
        let left = task.d(1);
        let cheers = task.d(2);
        let (code, count) = (task.pushed_long(0), task.pushed_word(4));
        TimingStage::ALL.into_iter().find_map(|stage| {
            let next = stage.level_of(code, count).unwrap_or(0);
            let picture = task.a(0).wrapping_sub(WIND_UP) / WIND_UP_SIZE;
            [
                Timing::Palette,
                Timing::PromptGone { left },
                Timing::PromptShown { left },
                Timing::MeterReady,
                Timing::Meter { next },
                Timing::WindUp {
                    next: picture as u8,
                },
                Timing::Breaking {
                    frame: task.a(1),
                    left: cheers,
                },
                Timing::Broken,
                Timing::Posed,
                Timing::CheerDown { left: cheers },
                Timing::CheerUp { left: cheers },
                Timing::Counted,
                Timing::CountedOn,
                Timing::Missed,
                Timing::Laugh { laughed: 0 },
                Timing::Laugh { laughed: 1 },
                Timing::Laugh { laughed: 2 },
                Timing::LaughedOut,
            ]
            .into_iter()
            .find(|at| at.resume(stage) == resume)
            .map(|at| (stage, at))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighter::Program;
    use crate::machine::MachineState;

    /// The player who plays on, and their fighter's colours, over a ROM
    /// with nothing else in it.
    #[test]
    fn the_player_and_the_colours_go_by_the_game_mode() {
        let mut rom = vec![0u8; 0x60000];
        for i in 0..COLOUR_BYTES {
            rom[P1_COLOURS as usize + i] = 0x10 + i as u8;
            rom[P2_COLOURS as usize + i] = 0x80 + i as u8;
        }
        // The labels' headers: one line of one tile.
        for label in [TIME, POWER_LABEL, METER_LABEL] {
            rom[label as usize + 2..][..2].copy_from_slice(&[1, 1]);
        }
        rom[GAUGE as usize..][..3].copy_from_slice(&[0xff; 3]);

        let mut program = Program::power_on(rom);
        let mut state = MachineState::new(vec![0; 0x1000], vec![0; 0x800], 0, 0, 0, false, 0xff, 0);
        for stage in TimingStage::ALL {
            for (mode, player, first) in [
                (GameMode::P1VsCpu, PlayerId::P1, 0x10),
                (GameMode::P2VsCpu, PlayerId::P2, 0x80),
            ] {
                let mut bus = program.bus(&mut state);
                bus.game.play.mode = mode;
                let (at, then) = start(&mut bus, stage);
                assert_eq!(at, Flow::Timing(stage, Timing::Palette));
                assert!(matches!(then, crate::tasks::Yield::Sleep(1)));
                assert_eq!(puncher(&bus), player);
                load_fighter_colours(&mut bus);
                let colours: Vec<u8> = (first..).take(COLOUR_BYTES).collect();
                assert_eq!(state.paletteram[FIGHTER_COLOURS..][..COLOUR_BYTES], colours);
            }
        }
    }
}
