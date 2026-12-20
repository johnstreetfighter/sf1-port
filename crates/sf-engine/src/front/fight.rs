//! A fight under the front end (ADR-0004): a faithful machine powered on
//! with the play mode's DIP words and configuration, carried to the real
//! country-select screen by the cabinet driver behind a black frame, then
//! shown and played on the real engine until the match ends or an
//! untranslated branch stops it.
//!
//! The DIP words are decoded once, at boot (`0x3c132..0x3c184`), so a
//! fight's difficulty and round time take effect only on a machine that
//! powers on with them; the attract's machine keeps the factory words and
//! is never driven.

use std::collections::VecDeque;
use std::sync::Arc;

use sf_video::announcer::AnnouncerLine;
use sf_video::background_bank::BackgroundBank;
use sf_video::callouts::{draw, draw_strip, draw_strip_inputs, regions, CalloutBoard, CalloutEvent, CalloutFrame, CalloutKind, Side, Strip};
use sf_video::compositor::{present, present_with_move_effects, AfterimageTrail, EraHud, OverhaulScene, PaletteTint, PresentMode, RomFont, SurfaceImpactBurst};
use sf_video::era_hud::{EraGauge, Fill, GaugeArt, GaugeLayout, GaugeRow, GaugeState};
use sf_video::render::{
    capture_sprite_pose_with_art, render_frame, render_frame_edited, render_frame_staged_with_art,
    render_frame_staged_with_motion, render_frame_staged_with_tints, Frame, SpriteArt, SpriteArtOverride, SpriteTint, TextEdits, TextSpan,
};
use sf_video::scene::SceneState;
use sf_video::romset::Assets;

use super::cabinet::{
    at_country_select, chosen_country, drive_to_country_select, flow_position, pick_country,
    DriveError, Players, STAGE_START,
};
use super::coach::{Coach, Outcome};
use super::session::PlayerInputs;
use super::show::{practice_contact, PracticeContact, Show};
use super::sound;
use crate::config::{MatchConfig, RulesetPreset};
use crate::canonical::{canonical_enum, canonical_struct, Canonical, CanonicalHasher};
use crate::data_bank::DataBank;
use crate::era::StylePick;
use crate::fight_reader::{ComboCounter, FightRead, FightReader, FighterRead, RoundMoments};
use crate::fight_reader::FIGHTER_SLOTS;
use crate::fighter::{CPU_STRUCT, DEMON_SPARK_MARKER, GAME_MODE, P1_STRUCT, P2_STRUCT};
use crate::moves::{InputNotation, MachineRead, MoveEntry};
use crate::roster::{PlayMode, TournamentFighter};
use crate::overlay::{draw_boxes, gauge_lift, render_diagnostic_overlay_parts};
use crate::run::{PowerOnMachine, PowerOnSnapshot};
use crate::tasks::Io;
use crate::utility::{ComboTrialSpec, Drill, DrillController, RosterFighter, TrialController, TrialFrame};

use crate::impact::{ImpactCue, ImpactFighter};

mod gauge_effects;
mod lifebar;
mod move_effects;
mod round_motion;
mod timer_motion;

use gauge_effects::{Corner as GaugeCorner, GaugeEffects, Spends};
use lifebar::LifebarTrails;
use move_effects::MoveEffects;
use round_motion::{HudKo, HudRound, HudWins, RoundMotion};

/// The game flow's round start (`0x3ea3e`): Training's restart point.
const ROUND_START: u32 = 0x3ea3e;
/// The fight loop (`0x3eafa`): the flow position while a round is fought.
const FIGHT_LOOP: u32 = 0x3eafa;
/// The continue countdown's loop (`0x3f092..0x3f162`).
const CONTINUE_LOOP: u32 = 0x3f162;
/// The credit count's low byte (`0xff865d`; `0xff865a..0xff865d`).
const CREDITS_LOW: u32 = 0xff865d;
/// 0 in the attract and its demo, `0xff` in a game (`0xff8003`).
const MODE_DEMO: u32 = 0xff8003;
/// The match winner byte: 1 Player 1, 2 Player 2, 4 the CPU, 0 none.
const MATCH_WINNER: u32 = 0xffc009;

/// Whether P1's fighter faces right, from its entity's facing byte (+0x37:
/// bit 2 set is left, as the engine tests it at `0x4444a`; 2 is right,
/// `docs/reference/adon.md`). The entity is the fighter slot P1's struct
/// points at; with none, facing right.
fn p1_facing_right(machine: &PowerOnMachine) -> bool {
    let ram = machine.work_ram();
    let at = (P1_STRUCT + 0x10 - 0xff8000) as usize;
    let entity = u16::from_be_bytes([ram[at], ram[at + 1]]);
    if !FIGHTER_SLOTS.contains(&entity) {
        return true;
    }
    machine.state.objectram.get(usize::from(entity) + 0x37).is_none_or(|&facing| facing & 4 == 0)
}

/// The text layer's width in cells.
const TEXT_COLS: usize = 64;
/// The ROM's TIME on the fight screen (`0x800e1c`, the label from
/// `0x14f1c`): row 28, the label's four letters and a gap, then three
/// digits, in columns 9 to 16; its first cell is the letter T.
const TIME_ROW: usize = 28;
const TIME_COLS: (usize, usize) = (9, 16);
const TIME_FIRST_CODE: u16 = 0x1d;
/// The ROM's score row (`round_hud`): P1, HI and P2 with their digits, row
/// 3, columns 10 to 53.
const SCORE_ROW: usize = 3;
const SCORE_COLS: (usize, usize) = (10, 53);
/// The ROM's health-bar labels: each label's text row, the word's cells
/// from column 22 (the bar starts at column 29) and the player structure
/// whose fighter the bar is. `PLAYER1` sits over P1's bar on row 5;
/// `PLAYER2`, or `ENEMY` for the CPU, over the other on row 7.
const LABEL_COL: usize = 22;
const LABEL_CELLS: usize = 7;
const LABELS: [(usize, &str, u32); 3] = [(5, "PLAYER1", 0xff86b0), (7, "PLAYER2", 0xff86da), (7, "ENEMY", 0xffc664)];
/// A player structure's move-table pointer (`+0x12`), which names its fighter.
const MOVE_TABLE: u32 = 0x12;
/// The round result's line (event 7, `docs/reference/round-result.md`):
/// text row 10, typed from column 21 for a player (`RYU WON THE 1ST ROUND`,
/// or `KEN WON …`, attribute 0x9000) or column 20 for the CPU (`ENEMY WON …`,
/// 0x5000), centred on column 31; the name's first column, the name, the
/// line's cells, the attribute and the winner's player structure.
const RESULT_ROW: usize = 10;
const RESULTS: [(usize, &str, usize, u16, u32); 3] = [
    (21, "RYU", 21, 0x9000, 0xff86b0),
    (21, "KEN", 21, 0x9000, 0xff86da),
    (20, "ENEMY", 23, 0x5000, 0xffc664),
];
/// The column wipe's tile (event 6, `docs/reference/round-transition.md`):
/// a wiped cell is the wipe's black, never hidden or moved.
const WIPE_TILE: u16 = 0x4a;
/// Where the overhaul layout draws TIME: eight tiles centred on the health
/// block (the PLAYER labels and bars, x 112 to 280), the top a little below
/// the bars' bottom edge (y 48).
const TIME_X: i32 = 196 - 32;
const TIME_Y: i32 = 52;
/// The text cells the drawn TIME covers (x 160 to 232, y 48 to 64): rows
/// 8 and 9, columns 28 to 36. The bonus tally after a won round writes
/// `ROUND BONUS` on row 9 (`docs/reference/match-win.md`); TIME gives way
/// to any ROM text there.
const UNDER_TIME_ROWS: (usize, usize) = (8, 9);
const UNDER_TIME_COLS: (usize, usize) = (28, 36);
/// The text layer's blank tile.
const BLANK_TILE: u16 = 0x3c;
/// The round-win markers (`round_markers`, `0x3bed2`): each side's two
/// 2 x 2 slots, two text rows of four cells from the video offset at its
/// player structure's `+0xc`, drawn empty by `round_hud` (tiles `0x102`,
/// `0x103`, `0x112`, `0x113`) and filled for each win (`0x100`, `0x101`,
/// `0x110`, `0x111`).
const MARKER_OFFSET: u32 = 0xc;
const MARKER_ROWS: usize = 2;
const MARKER_COLS: usize = 4;

/// Frames of black shown for the hidden drive (a cabinet reset's blink).
pub const DRIVE_BLACK_FRAMES: u32 = 15;
/// Hidden-drive frame budgets: power-on to the country select, and the
/// flag to the stage start.
const DRIVE_BUDGET: u32 = 4_000;
const PICK_BUDGET: u32 = 600;

/// The Gameplay tab's `DIFFICULTY` (1 Easy, 2 Normal, 3 Difficult, 4 Very
/// Difficult) and `ROUND TIME` (100, 150, 200, 250), which reach a fight as
/// its DSW2 bits (`docs/reference/dip-switches.md`); every other switch
/// stays at its factory setting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FightDips {
    pub difficulty: u8,
    pub round_time: u16,
}

impl Default for FightDips {
    /// The factory settings: Normal, 100.
    fn default() -> Self {
        FightDips {
            difficulty: 2,
            round_time: 100,
        }
    }
}

impl FightDips {
    pub(crate) fn from_dsw2(dsw2: u16) -> Self {
        Self {
            difficulty: match dsw2 & 0x60 { 0x40 => 1, 0x60 => 2, 0x20 => 3, _ => 4 },
            round_time: match dsw2 & 0x18 { 0x18 => 100, 0x10 => 150, 0x08 => 200, _ => 250 },
        }
    }
    /// The factory DSW1 (`Io::idle`): demo sounds and attract music on,
    /// normal speed, no flip, freeze or service mode.
    pub const DSW1: u16 = 0xdfff;

    /// DSW2 with these settings in bits 5-6 (difficulty) and 3-4 (round
    /// time), the factory continuation, buy-in and countries elsewhere.
    pub fn dsw2(self) -> u16 {
        let difficulty = match self.difficulty {
            1 => 0x40,
            3 => 0x20,
            4 => 0x00,
            _ => 0x60,
        };
        let round_time = match self.round_time {
            150 => 0x10,
            200 => 0x08,
            250 => 0x00,
            _ => 0x18,
        };
        (0xffff & !0x0078) | difficulty | round_time
    }
}

/// What kind of fight: which machine it keeps, who drives the P2 side, and
/// where it stops.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FightKind {
    /// Two players; stops at the match end.
    Local,
    /// One player on the 1987 ladder; runs until the ROM's game over
    /// returns to its attract.
    Arcade,
    /// One player against a CPU opponent: under Faithful 1987 Capcom's CPU
    /// with the opponent the flag brings, under an overhaul preset the fair
    /// CPU on Player 2's pad (SP21); stops at the match end.
    TrainingCpu,
    /// A two-player fight whose P2 side never moves; stops at the match end.
    TrainingDummy,
    /// Two allies share the stage against the same CPU boss.
    Dramatic { co_op: bool },
    /// A one-player World Tour mission driven through the native two-pad fight.
    WorldTour,
}

impl FightKind {
    /// The kinds that stop at the match end with the after-match box.
    fn stops_at_match_end(self) -> bool {
        self != FightKind::Arcade
    }
}

/// The CPU's move table at the first fight from each flag of the
/// four-flag screen (0..=3), the same on all four difficulties
/// (`front_end_training.rs` checks them). Training against a CPU offers
/// these opponents, and the driver picks their flag.
pub const FIRST_OPPONENT_TABLES: [u32; 4] = [0x16e6c, 0x175bc, 0x1734c, 0x17a9c];

/// The flag whose first CPU opponent is `fighter`, if any.
pub fn first_opponent_flag(fighter: TournamentFighter) -> Option<u8> {
    FIRST_OPPONENT_TABLES
        .iter()
        .position(|&t| t == fighter.move_table())
        .map(|flag| flag as u8)
}

/// The diagnostic overlay's modes, as the pause box's `OVERLAYS` row
/// cycles them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverlayMode {
    #[default]
    Off,
    Hitboxes,
    FrameMeter,
    Both,
}

impl OverlayMode {
    /// What the mode draws: the hitbox viewer, and the telemetry boxes with
    /// the frame meter.
    pub fn parts(self) -> (bool, bool) {
        match self {
            OverlayMode::Off => (false, false),
            OverlayMode::Hitboxes => (true, false),
            OverlayMode::FrameMeter => (false, true),
            OverlayMode::Both => (true, true),
        }
    }

    pub fn next(self) -> Self {
        match self {
            OverlayMode::Off => OverlayMode::Hitboxes,
            OverlayMode::Hitboxes => OverlayMode::FrameMeter,
            OverlayMode::FrameMeter => OverlayMode::Both,
            OverlayMode::Both => OverlayMode::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            OverlayMode::Off => "OFF",
            OverlayMode::Hitboxes => "HITBOXES",
            OverlayMode::FrameMeter => "FRAME METER",
            OverlayMode::Both => "BOTH",
        }
    }
}

/// Everything a fight is started from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FightSetup {
    pub kind: FightKind,
    pub players: Players,
    /// The active preset's configuration with the chosen fighters stamped.
    pub config: MatchConfig,
    pub dsw1: u16,
    pub dsw2: u16,
}

canonical_enum!(FightKind, "fight-kind/v2"; Local => 0, Arcade => 1, TrainingCpu => 2, TrainingDummy => 3, Dramatic { co_op } => 4, WorldTour => 5);
canonical_enum!(Players, "fight-players/v1"; One => 0, Two => 1);
canonical_struct!(FightSetup, "fight-setup/v1", { kind, players, config, dsw1, dsw2 });
canonical_struct!(PlayerInputs, "player-inputs/v1", { directions, buttons });
canonical_struct!(FighterRead, "show-fighter-read/v1", {
    present, health, move_id, state, blockstun, getting_up, attack_active,
});

/// The text layer's code for a character of the ROM font: the digits,
/// then the letters; anything else is the blank.
fn text_code(b: u8) -> u16 {
    match b {
        b'0'..=b'9' => u16::from(b - b'0'),
        b'A'..=b'Z' => 10 + u16::from(b - b'A'),
        // The ROM font's period, for M. Bison's name (#344).
        b'.' => 0x27,
        _ => BLANK_TILE,
    }
}

/// What a fight frame ended in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FightEvent {
    /// The match ended (Local and Training): the flow waits on its wipe,
    /// before the original carries the winner on or brings the next
    /// opponent.
    MatchOver,
    /// The machine reached original branches the translation lacks.
    Untranslated { frame: u32, addresses: Vec<u32> },
    /// Arcade: the ROM's game-over flow returned to its attract
    /// (`0xff8003` back to 0).
    ReturnedToAttract,
}

impl From<DriveError> for FightEvent {
    fn from(e: DriveError) -> Self {
        match e {
            DriveError::Untranslated { frame, addresses } => FightEvent::Untranslated { frame, addresses },
            DriveError::OutOfBudget { frame, position } => FightEvent::Untranslated {
                frame,
                addresses: vec![position],
            },
        }
    }
}

/// A match's native theme and its position in the applicable rotation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MatchTheme {
    pub id: crate::theme::ThemeId,
    pub phase: u8,
}

impl MatchTheme {
    pub(crate) const fn single(id: crate::theme::ThemeId) -> Self {
        Self { id, phase: 0 }
    }
}

/// One presented fight frame.
pub struct FightFrame {
    pub frame: Frame,
    pub sound_latch: u8,
    pub latch_cycles: u32,
    pub theme: Option<crate::theme::ThemeCue>,
    /// Native fight frame on which the theme was latched.
    pub theme_frame: Option<u32>,
    pub(crate) theme_event: Option<u32>,
    /// The announcer's lines asked for on this frame, in order (ADR 0011):
    /// none under the Faithful 1987 preset.
    pub announcements: Vec<AnnouncerLine>,
    pub impacts: Vec<ImpactCue>,
    pub(crate) clear_impacts: bool,
    pub event: Option<FightEvent>,
}

/// A latch awaiting presentation after rollback or spectator catch-up.
#[derive(Clone, Copy)]
pub(crate) struct FightLatch {
    command: u8,
    cycles: u32,
    theme: Option<crate::theme::ThemeCue>,
    theme_frame: Option<u32>,
}

impl FightFrame {
    pub(crate) fn take_latch(&mut self) -> FightLatch {
        self.theme_event = None;
        FightLatch {
            command: std::mem::replace(&mut self.sound_latch, sound::IDLE),
            cycles: std::mem::take(&mut self.latch_cycles),
            theme: self.theme.take(),
            theme_frame: self.theme_frame.take(),
        }
    }

    pub(crate) fn put_latch(&mut self, latch: FightLatch) {
        self.sound_latch = latch.command;
        self.latch_cycles = latch.cycles;
        self.theme = latch.theme;
        self.theme_frame = latch.theme_frame;
    }
}

/// A running fight.
#[derive(Clone)]
pub struct Fight {
    machine: PowerOnMachine,
    setup: FightSetup,
    /// Locked Style card picks, immutable for this fight. The machine owns
    /// the corresponding authoritative round state.
    selected_styles: [StylePick; 2],
    /// The flag, once the country select has been left.
    country: Option<u8>,
    black: u32,
    sounds: VecDeque<u8>,
    over: bool,
    /// Arcade's free continue: frames into the coin and Start pulses fed
    /// after the player's Start on the continue countdown.
    continuing: Option<u32>,
    overlay: OverlayMode,
    /// The active gauge art from Settings or the pause box.
    gauge_art: GaugeArt,
    /// Where and how large the gauges are drawn (the `GAUGE LAYOUT` setting).
    gauge_layout: GaugeLayout,
    gauge_effects: GaugeEffects,
    /// Short presentation cues indexed by displayed lifebar.
    lifebar_trails: LifebarTrails,
    round_motion: RoundMotion,
    timer_motion: timer_motion::TimerMotion,
    impact_visuals: [Option<ImpactCue>; 3],
    screen_shake: bool,
    /// The machine at the start of the current round (`0x3ea3e`).
    round_start: Option<PowerOnSnapshot>,
    last_flow: u32,
    /// The era HUD's call-outs (spec #216), drawn over the overhaul layout.
    callouts: CalloutBoard,
    /// Call-out events for the next stepped frame.
    pending_callouts: Vec<CalloutEvent>,
    /// Finished combos' lines for the next stepped frame.
    pending_combos: Vec<AnnouncerLine>,
    /// The fight reader, its last frame, and the combo counts it feeds.
    reader: FightReader,
    read: FightRead,
    /// Reads that stand in for the reader's on the next stepped frames.
    fed_reads: VecDeque<FightRead>,
    combo: ComboCounter,
    /// The round's FIRST ATTACK, REVERSAL and PERFECT, from the same reads.
    moments: RoundMoments,
    /// Training's `HOLD COMBO`: the last count stays up until the next.
    hold_combo: bool,
    /// The preview gauges supplied through the renderer's test hook.
    era_hud: EraHud,
    trails: [AfterimageTrail; 3],
    /// The arcade's own sparks in place of the new move effects: a
    /// comparison hook for tests, never a player's choice.
    stock_move_effects: bool,
    move_effects: MoveEffects,
    satsui_art: Option<Arc<SatsuiArt>>,
    /// Training's Show of a move (ticket #230): its input stands in for the
    /// player's pad until the move ends.
    show: Option<Show>,
    /// Training's Try of a move (ticket #231): the coach watches the
    /// player's fighter attempt it, from a show's end or the move's row,
    /// until the pause box opens or another move is picked.
    coach: Option<Coach>,
    /// P1's saved meter while Training supplies it for Show and Try.
    practice_meters: Option<PracticeMeters>,
    drill: Option<DrillController>,
    trial: Option<TrialController>,
    /// How the coach's fixes write a direction (the Settings value `MOVE
    /// INPUTS`, ticket #232, ML6): a player's own choice, set by the session
    /// when a Show or Try starts.
    notation: InputNotation,
}

pub(crate) struct SatsuiArt {
    pub body: SpriteArt,
    pub fire: SpriteArt,
}

/// Complete mutable fight state at a pre-step netplay frame (NP1).
///
/// ROM, data and graphics banks stay on the receiving fight. Restore into
/// a fight with the same immutable banks; NP3 checks their compatibility.
/// Local overlay, gauge-art and input-notation choices are not rolled back.
/// Output/read queues are saved even though they are not gameplay checksum
/// inputs: resimulation must reconstruct the same per-frame events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FightSnapshot {
    pub frame: u32,
    pub machine: PowerOnSnapshot,
    pub setup: FightSetup,
    pub country: Option<u8>,
    pub black: u32,
    pub sounds: VecDeque<u8>,
    pub over: bool,
    /// Arcade-only continue pulses; always None in an online Local fight.
    pub continuing: Option<u32>,
    pub round_start: Option<PowerOnSnapshot>,
    pub last_flow: u32,
    pub callouts: CalloutBoard,
    pub(crate) gauge_effects: GaugeEffects,
    lifebar_trails: LifebarTrails,
    round_motion: RoundMotion,
    timer_motion: timer_motion::TimerMotion,
    impact_visuals: [Option<ImpactCue>; 3],
    pub pending_callouts: Vec<CalloutEvent>,
    pub pending_combos: Vec<AnnouncerLine>,
    pub reader: FightReader,
    pub read: FightRead,
    pub fed_reads: VecDeque<FightRead>,
    pub combo: ComboCounter,
    pub moments: RoundMoments,
    pub hold_combo: bool,
    pub era_hud: EraHud,
    pub trails: [AfterimageTrail; 3],
    move_effects: MoveEffects,
    /// Training-only input driver and observer; both None in Local.
    pub show: Option<Show>,
    pub coach: Option<Coach>,
    pub practice_meters: Option<PracticeMeters>,
    drill: Option<DrillController>,
    trial: Option<TrialController>,
}

/// Meter amounts replaced for a single Training Show or Try.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PracticeMeters {
    slot: u8,
    super_meter: Option<u8>,
    revenge: Option<u16>,
    v_gauge: Option<(u8, u16, u16)>,
    drive: Option<(u16, bool)>,
}

canonical_struct!(PracticeMeters, "training-practice-meters/v1", {
    slot, super_meter, revenge, v_gauge, drive,
});

impl PracticeMeters {
    fn capture(entry: &MoveEntry, state: &crate::era_fight::EraFighterState, mode: crate::era::GaugeMode) -> Option<Self> {
        use crate::era::EraFamily::{Sf4, Sf5, Sf6, SfZ};
        use crate::era_fight::{sf5, sf6};
        use crate::moves::{ButtonClass, MoveKind, Recognizer};
        let family = state.style.family;
        let later = entry.recognizer == Recognizer::FamilyMove;
        let super_move = entry.kind == MoveKind::Super;
        let pair = matches!(entry.input.button, ButtonClass::PairPunch | ButtonClass::PairKick);
        let uses_super_meter = super_move
            || (family == SfZ && entry.produces == crate::data_bank::ALPHA_COUNTER_SLOT)
            || (later && family != Sf6 && pair)
            || (later && family == Sf4 && (entry.input.button == ButtonClass::RedFocus || entry.name == "ANGRY SCAR"));
        let revenge = (later && family == Sf4 && super_move)
            .then(|| state.sf4_revenge_points()).flatten();
        let v_gauge = (later && family == Sf5 && matches!(
            entry.produces, sf5::TRIGGER | sf5::TRIGGER_ATTACK | sf5::TRIGGER_FORWARD
                | sf5::COUNTER_STRIKE | sf5::REVERSAL | sf5::SHIFT | sf5::SHIFT_BREAK
        )).then(|| state.sf5_practice_points()).flatten();
        let drive = (later && family == Sf6 && (pair || matches!(
            entry.produces, sf6::RUSH | sf6::PARRY | sf6::REVERSAL | sf6::IMPACT
        ))).then(|| state.sf6_drive_points().map(|points| (points, state.sf6_burnout()))).flatten();
        let unified_secondary = mode == crate::era::GaugeMode::Unified && (v_gauge.is_some() || drive.is_some());
        let super_meter = (uses_super_meter || unified_secondary).then_some(state.super_meter);
        (super_meter.is_some() || revenge.is_some() || v_gauge.is_some() || drive.is_some())
            .then_some(Self { slot: entry.produces, super_meter, revenge, v_gauge, drive })
    }

    fn fill(self, state: &mut crate::era_fight::EraFighterState) {
        if self.super_meter.is_some() {
            state.set_super_meter(None);
        }
        if self.revenge.is_some() {
            state.set_sf4_practice_revenge(None);
        }
        if self.v_gauge.is_some() {
            state.fill_sf5_practice(self.slot);
        }
        if self.drive.is_some() {
            state.set_sf6_practice_drive(None);
        }
    }

    fn restore(self, state: &mut crate::era_fight::EraFighterState) {
        if let Some(points) = self.super_meter {
            state.set_super_meter(Some(points));
        }
        if let Some(points) = self.revenge {
            state.set_sf4_practice_revenge(Some(points));
        }
        if let Some(points) = self.v_gauge {
            state.set_sf5_practice_points(points);
        }
        if let Some((points, burnout)) = self.drive {
            state.restore_sf6_practice_drive(points, burnout);
        }
    }
}

impl Fight {
    /// Canonical gameplay identity, independent of local presentation/delivery.
    ///
    /// The native machine, setup and wrapper flow determine future simulation.
    /// HUD readers/counts/call-outs, Coach advice, gauge drawings, pending sound
    /// delivery and diagnostic history are snapshotted for output replay but
    /// do not enter this hash. An active Training Show does drive future pad
    /// inputs, so its state and current/queued fighter observations are hashed.
    /// The external netplay frame is owned by NP2.
    pub fn state_checksum(&self) -> u64 {
        // Keep the checksum audit exhaustive as wrapper state evolves, too.
        let Self {
            machine, setup, country, black, over, continuing, round_start,
            last_flow, show, read, fed_reads,
            sounds: _, overlay: _, gauge_art: _, gauge_layout: _, gauge_effects: _, impact_visuals: _, screen_shake: _, callouts: _, pending_callouts: _,
            lifebar_trails: _, round_motion: _, timer_motion: _,
            pending_combos: _, reader: _, combo: _, moments: _, hold_combo: _,
            era_hud: _, trails: _, stock_move_effects: _, move_effects: _, satsui_art: _,
            coach, notation: _, selected_styles: _, practice_meters,
            drill, trial: _,
        } = self;
        let mut out = CanonicalHasher::new();
        out.tag("sf1-port/fight-gameplay/v2");
        machine.encode_gameplay(&mut out);
        setup.encode(&mut out);
        country.encode(&mut out);
        black.encode(&mut out);
        over.encode(&mut out);
        continuing.encode(&mut out);
        last_flow.encode(&mut out);
        practice_meters.encode(&mut out);
        if let Some(drill) = drill {
            drill.encode(&mut out);
        }
        if self.trial_dummy_crouches() {
            out.tag("trial-2/crouching-dummy");
        }
        coach.as_ref().and_then(|coach| practice_contact(coach.entry()))
            .map(|contact| contact as u8).encode(&mut out);
        match round_start {
            None => 0u8.encode(&mut out),
            Some(start) => {
                1u8.encode(&mut out);
                start.encode_gameplay(&mut out);
            }
        }
        match show {
            None => 0u8.encode(&mut out),
            Some(show) => {
                1u8.encode(&mut out);
                show.encode_gameplay(&mut out);
                read.fighters.encode(&mut out);
                fed_reads.len().encode(&mut out);
                for read in fed_reads {
                    read.fighters.encode(&mut out);
                }
            }
        }
        out.finish()
    }

    /// Save before stepping netplay frame `net_frame`, including frame 0.
    pub fn save_netplay_snapshot(&self, net_frame: u32) -> FightSnapshot {
        // Exhaustive destructuring makes new wrapper fields require an audit.
        let Self {
            machine, setup, country, black, sounds, over, continuing,
            overlay: _, gauge_art: _, gauge_layout: _, gauge_effects, impact_visuals, screen_shake: _, selected_styles: _, round_start, last_flow, callouts,
            lifebar_trails, round_motion, timer_motion,
            pending_callouts, pending_combos, reader, read, fed_reads,
            combo, moments, hold_combo, era_hud, trails, stock_move_effects: _, move_effects,
            satsui_art: _, show, coach, practice_meters, notation: _,
            drill, trial,
        } = self;
        FightSnapshot {
            frame: net_frame,
            machine: machine.save_snapshot(),
            setup: *setup,
            country: *country,
            black: *black,
            sounds: sounds.clone(),
            over: *over,
            continuing: *continuing,
            round_start: round_start.clone(),
            last_flow: *last_flow,
            callouts: callouts.clone(),
            gauge_effects: *gauge_effects,
            lifebar_trails: *lifebar_trails,
            round_motion: *round_motion,
            timer_motion: *timer_motion,
            impact_visuals: *impact_visuals,
            pending_callouts: pending_callouts.clone(),
            pending_combos: pending_combos.clone(),
            reader: reader.clone(),
            read: *read,
            fed_reads: fed_reads.clone(),
            combo: combo.clone(),
            moments: moments.clone(),
            hold_combo: *hold_combo,
            era_hud: *era_hud,
            trails: trails.clone(),
            move_effects: move_effects.clone(),
            show: show.clone(),
            coach: coach.clone(),
            practice_meters: *practice_meters,
            drill: *drill,
            trial: trial.clone(),
        }
    }

    /// Restore the machine and wrapper while keeping current local choices.
    ///
    /// The caller owns the netplay frame counter; use `snap.frame` to rewind
    /// it together with the fight. That counter is not the cabinet's frame.
    pub fn restore_netplay_snapshot(&mut self, snap: &FightSnapshot) {
        let FightSnapshot {
            frame: _, machine, setup, country, black, sounds, over, continuing,
            round_start, last_flow, callouts, gauge_effects, impact_visuals, pending_callouts, pending_combos,
            lifebar_trails, round_motion, timer_motion,
            reader, read, fed_reads, combo, moments, hold_combo, era_hud, trails, move_effects,
            show, coach, practice_meters, drill, trial,
        } = snap;
        self.machine.restore_snapshot(machine);
        self.setup = *setup;
        self.country = *country;
        self.black = *black;
        self.sounds.clone_from(sounds);
        self.over = *over;
        self.continuing = *continuing;
        self.round_start.clone_from(round_start);
        self.last_flow = *last_flow;
        self.callouts.clone_from(callouts);
        self.gauge_effects = *gauge_effects;
        self.lifebar_trails = *lifebar_trails;
        self.round_motion = *round_motion;
        self.timer_motion = *timer_motion;
        self.impact_visuals = *impact_visuals;
        self.pending_callouts.clone_from(pending_callouts);
        self.pending_combos.clone_from(pending_combos);
        self.reader.clone_from(reader);
        self.read = *read;
        self.fed_reads.clone_from(fed_reads);
        self.combo.clone_from(combo);
        self.moments.clone_from(moments);
        self.hold_combo = *hold_combo;
        self.era_hud = *era_hud;
        self.trails.clone_from(trails);
        self.move_effects.clone_from(move_effects);
        self.show.clone_from(show);
        self.coach.clone_from(coach);
        self.practice_meters = *practice_meters;
        self.drill = *drill;
        self.trial.clone_from(trial);
    }

    /// Whether the wrapper stopped after a match end or untranslated path.
    pub fn is_over(&self) -> bool {
        self.over
    }

    /// The current local notation choice, retained across netplay restores.
    pub fn move_inputs(&self) -> InputNotation {
        self.notation
    }

    /// Power on a machine for `setup` and drive it, hidden, to the country
    /// select; with `flag` that flag is picked too and the fight is handed
    /// over at the stage start (a rematch, or Training's CPU opponent). The
    /// machine holds `backgrounds`, the extended background bank, when given
    /// (an overhaul fight's; ADR-0009).
    pub fn start(
        program_rom: &[u8],
        setup: FightSetup,
        flag: Option<u8>,
        backgrounds: Option<Arc<BackgroundBank>>,
    ) -> Result<Fight, FightEvent> {
        Self::start_banked(program_rom, setup, flag, backgrounds, None)
    }

    /// [`Self::start`] with the extended data bank too (ADR-0014): the
    /// bosses' 1987 player tables, given only to an overhaul fight.
    pub fn start_banked(
        program_rom: &[u8],
        mut setup: FightSetup,
        flag: Option<u8>,
        backgrounds: Option<Arc<BackgroundBank>>,
        data: Option<Arc<DataBank>>,
    ) -> Result<Fight, FightEvent> {
        setup.config.world_tour = setup.config.world_tour.filter(|rules| {
            let boss = matches!(rules.mission, crate::world_tour::native::MissionKind::DramaticBoss { .. });
            match setup.kind {
                FightKind::WorldTour => !boss,
                FightKind::Dramatic { co_op: false } => boss,
                _ => false,
            }
        });
        // The stronger play reads the route books: parsed before the fight,
        // not on the first route it takes (SC23, `#215`).
        if setup.config.stronger_cpu {
            crate::route_book::warm();
        }
        let mut machine = PowerOnMachine::with_io(
            program_rom.to_vec(),
            Io {
                dsw1: setup.dsw1,
                dsw2: setup.dsw2,
                ..Io::idle()
            },
        )
        .with_match_config(setup.config);
        if let Some(bank) = backgrounds {
            machine = machine.with_background_bank(bank);
        }
        if let Some(bank) = data {
            machine = machine.with_data_bank(bank);
        }
        let drive = drive_to_country_select(&mut machine, setup.players, DRIVE_BUDGET)?;
        let mut sounds: VecDeque<u8> = [sound::STOP_ALL, sound::STOP_SAMPLES].into();
        sounds.extend(drive.latches);
        if let Some(country) = flag {
            let pick = pick_country(&mut machine, program_rom, country, PICK_BUDGET)?;
            sounds.extend(pick.latches);
        }
        let last_flow = flow_position(&machine);
        Ok(Fight {
            country: flag,
            machine,
            setup,
            selected_styles: [StylePick::for_preset(setup.config.preset); 2],
            black: DRIVE_BLACK_FRAMES,
            sounds,
            over: false,
            continuing: None,
            overlay: OverlayMode::Off,
            gauge_art: GaugeArt::default(),
            gauge_layout: GaugeLayout::default(),
            gauge_effects: GaugeEffects::default(),
            lifebar_trails: LifebarTrails::default(),
            round_motion: RoundMotion::default(),
            timer_motion: timer_motion::TimerMotion::default(),
            impact_visuals: [None; 3],
            screen_shake: true,
            round_start: None,
            last_flow,
            callouts: CalloutBoard::new(),
            pending_callouts: Vec::new(),
            pending_combos: Vec::new(),
            reader: FightReader::new(),
            read: FightRead::default(),
            fed_reads: VecDeque::new(),
            combo: ComboCounter::new(),
            moments: RoundMoments::new(),
            hold_combo: false,
            era_hud: EraHud::NONE,
            trails: Default::default(),
            stock_move_effects: false,
            move_effects: MoveEffects::default(),
            satsui_art: None,
            show: None,
            coach: None,
            practice_meters: None,
            drill: None,
            trial: None,
            notation: InputNotation::default(),
        })
    }

    pub(crate) fn set_satsui_art(&mut self, art: Option<Arc<SatsuiArt>>) {
        self.satsui_art = art;
    }

    /// Whether this is a Training fight.
    pub fn training(&self) -> bool {
        matches!(self.setup.kind, FightKind::TrainingCpu | FightKind::TrainingDummy)
    }

    pub(crate) fn select_theme(&mut self, theme: Option<MatchTheme>) {
        self.machine.select_theme(theme);
    }

    pub fn selected_theme(&self) -> Option<MatchTheme> {
        self.machine.toggle_state().selected_theme
    }

    /// Take the stage tune command a stand-in fight fell back to when Ryu's
    /// extended theme was missing (SP15, `#267`).
    pub fn take_missing_ryu_theme(&mut self) -> Option<u16> {
        self.machine.take_missing_ryu_theme()
    }

    /// Whether reference playback feeds P2 an internally generated pad.
    pub(crate) fn replay_automated_p2(&self) -> bool {
        if let Some(rules) = self.setup.config.dramatic {
            return !rules.co_op;
        }
        let config = &self.setup.config;
        if config.preset == RulesetPreset::Faithful1987 && self.setup.players == Players::One {
            return false;
        }
        if self.machine.stronger_arcade_cpu_uses_p1() {
            return false;
        }
        let fair_cpu = config.p2_fair_cpu && (self.setup.players == Players::Two
            || config.stronger_arcade_cpu()
            || self.machine.era_fighters()[1].style.family != crate::era::EraFamily::Sf1987);
        self.drill.is_some() || self.practice_opponent().is_some()
            || fair_cpu || self.setup.kind == FightKind::TrainingDummy
    }

    /// In Dramatic Battle the second pad controls Ally 2. The normal fight
    /// reader reports the boss in the opponent slot.
    pub(crate) fn replay_fighter_read(&self, side: usize) -> FighterRead {
        if side == 1 && self.setup.config.dramatic.is_some() {
            let state = &self.machine.toggle_state().dramatic;
            let entity = usize::from(crate::fighter::DRAMATIC_ALLY2);
            let obj = &self.machine.state.objectram[entity..];
            return FighterRead {
                present: obj[8] != 0,
                health: state.health[2],
                state: obj[9],
                move_id: obj[0xa],
                blockstun: self.machine.toggle_state().combo.blockstun[2] != 0,
                getting_up: obj[0xa] == crate::combo::throw::GET_UP_MOVE && obj[9] & 0x80 != 0,
                ..FighterRead::default()
            };
        }
        self.read.fighters[side]
    }

    /// The fight reader's read of the last stepped frame.
    pub fn fight_read(&self) -> &FightRead {
        &self.read
    }

    /// Reads that stand in for the fight reader's on the next stepped
    /// frames, one a frame, so a test can show any sequence of reads: a
    /// fight under the classic rules has no true combos (its fighters are
    /// invulnerable for their whole hit reaction), and under true combos
    /// (SP17) a long string is hard to set up by inputs. The machine never
    /// sees them; the reader still reads every frame.
    pub fn feed_reads(&mut self, reads: &[FightRead]) {
        self.fed_reads.extend(reads.iter().copied());
    }

    pub fn hold_combo(&self) -> bool {
        self.hold_combo
    }

    /// Training's `HOLD COMBO`; outside Training a count always clears.
    pub fn set_hold_combo(&mut self, hold: bool) {
        self.hold_combo = hold;
    }

    /// Training's `FILL METERS`: the fight's configuration takes it, and
    /// the live machine with it, as [`Self::set_preset`] pushes a preset.
    /// Outside Training it stays off.
    pub fn set_fill_meters(&mut self, on: bool) {
        self.setup.config.fill_meters = on && self.training();
        self.machine.set_match_config(self.setup.config);
    }

    pub fn setup(&self) -> &FightSetup {
        &self.setup
    }

    pub fn set_selected_styles(&mut self, styles: [Option<StylePick>; 2]) {
        if self.setup.config.dramatic.is_some() && self.setup.config.world_tour.is_none() {
            return;
        }
        let fixed = StylePick::for_preset(self.setup.config.preset);
        self.selected_styles = styles.map(|pick| pick.unwrap_or(fixed));
        self.machine.set_era_styles(self.selected_styles);
    }

    pub(crate) fn replay_styles(&self) -> [StylePick; 2] {
        self.selected_styles
    }

    /// The selected style for a side. Arcade's second side follows the current
    /// ladder opponent and is absent before a country is picked.
    pub fn fighter_style(&self, side: usize) -> Option<StylePick> {
        if let Some(rules) = self.setup.config.dramatic {
            if side == 0 && self.setup.config.world_tour.is_some() {
                return Some(self.selected_styles[0]);
            }
            let slot = *[0, 2].get(side)?;
            return Some(crate::dramatic::DramaticRules::style_pick(rules.styles[slot]));
        }
        if side == 1 && self.setup.kind == FightKind::Arcade {
            let opponent = self.machine.arcade_opponent()?;
            return Some(self.selected_styles[0].arcade_opponent(
                opponent,
                self.setup.config.roster.what_if_styles,
                self.machine.arcade_ladder_step(),
            ));
        }
        self.selected_styles.get(side).copied()
    }

    pub(super) fn pad_era_state(&self, side: usize) -> &crate::era_fight::EraFighterState {
        let slot = if side == 1 && self.setup.config.dramatic.is_some() { 2 } else { side };
        &self.era_combatants()[slot]
    }

    /// The roster fighters on the two local or network pads: a bonus
    /// challenger as himself, not his host.
    pub fn player_roster_fighter(&self, side: usize) -> RosterFighter {
        let roster = self.setup.config.roster;
        if side == 0 {
            roster.p1
        } else {
            self.setup.config.dramatic.map_or(roster.p2, |rules| rules.ally2.into())
        }
    }

    /// Whether `side`'s fighter has a move list, with Show and the combo
    /// trials: the twelve, and a bonus challenger with his own kit in the
    /// style he plays (#355), never his host's.
    pub fn has_move_list(&self, side: usize) -> bool {
        match self.player_roster_fighter(side) {
            RosterFighter::Tournament(_) => true,
            RosterFighter::Bonus(_) => !self.trial_move_entries(side).is_empty(),
        }
    }

    /// `side`'s bonus challenger's own kit in the style he plays (#355),
    /// if he is one and has a kit there.
    pub fn challenger_kit(&self, side: usize) -> Option<&'static crate::moves::ChallengerKit> {
        let challenger = self.player_roster_fighter(side).bonus()?;
        crate::moves::challenger_kit(challenger, self.pad_era_state(side).style.family)
    }

    /// Fighters assigned to the two local or network pads, a bonus
    /// challenger as his host (walk-in, stun rows, theme, Training CPU):
    /// not for anything that names or lists his moves.
    pub fn player_fighter(&self, side: usize) -> TournamentFighter {
        let roster = self.setup.config.roster;
        if side == 0 {
            roster.p1_host()
        } else {
            self.setup.config.dramatic.map_or(roster.p2_host(), |rules| rules.ally2)
        }
    }

    /// Seed the Dramatic boss's and solo Ally 2's CPUs from `seed`, each
    /// with random numbers of its own, as a fight the session launches is.
    pub fn seed_dramatic_cpu(&mut self, seed: u64) {
        self.machine.seed_dramatic_cpu(seed);
    }

    pub(super) fn seed_utility_cpu(&mut self, seed: u64) {
        self.machine.seed_utility_cpu(seed);
    }

    /// Latest contact per fighter and its age in native simulation frames.
    /// The renderer uses this history from the corrected fight state.
    pub fn impact_visuals(&self) -> impl Iterator<Item = (ImpactCue, u32)> + '_ {
        let frame = self.machine.state.frame;
        self.impact_visuals.iter().flatten().map(move |&cue| (cue, frame - cue.frame))
    }

    pub fn machine(&self) -> &PowerOnMachine {
        &self.machine
    }

    /// The Fair CPU on `side`'s pad plays `style` whatever the fight's mode
    /// and CPU STYLE rows say ([`PowerOnMachine::force_cpu_style`], PS8
    /// `#394`): for developer tools and tests, never set in play.
    pub fn force_cpu_style(&mut self, side: usize, style: Option<Option<crate::fair_cpu::PlayStyle>>) {
        self.machine.force_cpu_style(side, style);
    }

    /// The tests' salt for the fight's Fair CPUs
    /// ([`PowerOnMachine::salt_fair_cpus`]): never called in play, and only
    /// with the `test-seams` feature.
    #[cfg(feature = "test-seams")]
    #[doc(hidden)]
    pub fn salt_fair_cpus(&mut self, salt: u64) {
        self.machine.salt_fair_cpus(salt);
    }

    /// The tests' seat for Player 2's Fair CPU before it first plays
    /// ([`PowerOnMachine::seat_fair_cpu`]), and only with the `test-seams`
    /// feature.
    #[cfg(feature = "test-seams")]
    #[doc(hidden)]
    pub fn seat_fair_cpu(&mut self) {
        self.machine.seat_fair_cpu();
    }

    /// The flag picked, once known.
    pub fn country(&self) -> Option<u8> {
        self.country
    }

    /// Who won the match that just ended, from the original's winner byte
    /// (`0xffc009`: 1 Player 1, 2 Player 2, 4 the CPU, 0 no winner):
    /// `Some(0)` for Player 1, `Some(1)` for Player 2 or the CPU, `None`
    /// for a draw. Meaningful once the fight reported `MatchOver`. Counting
    /// the CPU (4) as Player 2 is right only where the human is Player 1,
    /// as in Local; Arcade never reaches the after-match box, and Training
    /// fights never end (ADR-0013), so the other case does not arise today.
    pub fn match_winner(&self) -> Option<usize> {
        match self.machine.work_ram()[(MATCH_WINNER - 0xff8000) as usize] {
            1 => Some(0),
            0 => None,
            _ => Some(1),
        }
    }

    pub(super) fn start_world_tour_ending(&mut self) {
        self.machine.start_world_tour_ending();
        self.over = false;
    }

    /// The screen's name: the hidden drive's black, the real country
    /// select, the continue countdown, or the fight.
    pub fn name(&self) -> &'static str {
        if self.black > 0 {
            "drive"
        } else if at_country_select(&self.machine) {
            "country select"
        } else if self.in_continue() {
            "continue"
        } else {
            "fight"
        }
    }

    /// Whether the hidden drive's black is still showing.
    pub fn driving(&self) -> bool {
        self.black > 0
    }

    pub fn overlay(&self) -> OverlayMode {
        self.overlay
    }

    pub fn set_overlay(&mut self, mode: OverlayMode) {
        self.overlay = mode;
    }

    pub fn gauge_art(&self) -> GaugeArt {
        self.gauge_art
    }

    /// Set the local presentation preference without changing the match.
    pub fn set_screen_shake(&mut self, enabled: bool) {
        self.screen_shake = enabled;
    }

    pub fn set_gauge_art(&mut self, art: GaugeArt) {
        self.gauge_art = art;
    }

    /// The gauge layout this fight is drawn in.
    pub fn gauge_layout(&self) -> GaugeLayout {
        self.gauge_layout
    }

    /// A presentation setting like the gauge art: it is not fight state.
    pub fn set_gauge_layout(&mut self, layout: GaugeLayout) {
        self.gauge_layout = layout;
    }

    /// Whether the new move effects are drawn: always under Definitive
    /// Overhaul outside Dramatic Battle (the maintainer, 2026-11-17: no option).
    /// A fighter in the 1987 style keeps the arcade's own, since the engine
    /// raises no cues for it (ADR-0015).
    pub fn move_effects_on(&self) -> bool {
        self.setup.config.preset == RulesetPreset::DefinitiveOverhaul
            && self.setup.config.dramatic.is_none()
            && !self.stock_move_effects
    }

    /// Draw the arcade's own sparks instead, so a test can compare the two.
    pub fn set_stock_move_effects(&mut self, stock: bool) {
        self.stock_move_effects = stock;
    }

    /// The machine at the current round's start, if one has started.
    pub fn round_start(&self) -> Option<&PowerOnSnapshot> {
        self.round_start.as_ref()
    }

    /// Put the machine back to the current round's start, bit for bit.
    pub fn restart_round(&mut self) -> bool {
        let Some(snap) = &self.round_start else {
            return false;
        };
        self.machine.restore_snapshot(snap);
        self.last_flow = flow_position(&self.machine);
        self.reader.reset();
        self.combo.cut();
        self.moments.new_round();
        // The abandoned attempt's words go with it.
        self.callouts = CalloutBoard::new();
        self.gauge_effects = GaugeEffects::default();
        self.lifebar_trails = LifebarTrails::default();
        self.round_motion = RoundMotion::default();
        self.timer_motion = timer_motion::TimerMotion::default();
        self.move_effects = MoveEffects::default();
        self.impact_visuals.fill(None);
        self.pending_callouts.clear();
        self.show = None;
        self.coach = None;
        self.practice_meters = None;
        self.drill = self.drill.map(|drill| DrillController::new(drill.drill()));
        if let Some(index) = self.active_trial() {
            self.set_combo_trial(Some(index));
        }
        true
    }

    /// Training's `RESET POSITIONS`: the round's start, as [`Self::restart_round`]
    /// puts it back, with the fight's present configuration in the machine.
    /// The snapshot holds the configuration the round began under, so a
    /// preset changed since would otherwise be undone in the machine while
    /// `setup` still names it.
    pub fn reset_positions(&mut self) -> bool {
        if !self.restart_round() {
            return false;
        }
        self.machine.set_match_config(self.setup.config);
        true
    }

    /// Switch the live preset (Training), keeping the play mode, the chosen
    /// fighters, which stay bound, and `FILL METERS`, which is the player's
    /// and no preset's.
    pub fn set_preset(&mut self, preset: RulesetPreset) {
        let mut config = MatchConfig::from_preset(preset);
        config.p1_scheme = self.setup.config.p1_scheme;
        config.p2_scheme = self.setup.config.p2_scheme;
        config.roster.mode = self.setup.config.roster.mode;
        config.roster.p1 = self.setup.config.roster.p1;
        config.roster.p2 = self.setup.config.roster.p2;
        config.fill_meters = self.setup.config.fill_meters;
        // Who plays P2's pad, and the match settings, are the fight's.
        config.p2_fair_cpu = self.setup.config.p2_fair_cpu;
        config.difficulty = self.setup.config.difficulty;
        config.round_time = self.setup.config.round_time;
        config.roster.full_cast = true;
        // The picked stage stays under the overhaul presets; Faithful 1987
        // closes its gates from the next stage set-up on.
        if preset != RulesetPreset::Faithful1987 {
            config.roster.stage = self.setup.config.roster.stage;
        }
        self.setup.config = config;
        self.machine.set_match_config(config);
        if self.active_drill().is_some_and(|drill| !self.drill_available(drill)) {
            self.set_drill(None);
        }
        self.gauge_effects = GaugeEffects::default();
        self.lifebar_trails = LifebarTrails::default();
        self.round_motion = RoundMotion::default();
        self.timer_motion = timer_motion::TimerMotion::default();
        self.move_effects = MoveEffects::default();
        self.impact_visuals.fill(None);
    }

    pub(crate) fn try_alpha2_feint(&mut self, input: PlayerInputs) -> bool {
        !self.over && flow_position(&self.machine) == FIGHT_LOOP
            && self.machine.try_alpha2_feint(input.directions)
    }

    /// Whether a round is being fought: the hidden drive is over and the
    /// ROM is in its fight loop, where the round timer runs. Not the
    /// walk-in, the round call, the knockout or the victory pose.
    pub fn round_live(&self) -> bool {
        !self.over && !self.driving() && flow_position(&self.machine) == FIGHT_LOOP
    }

    /// Whether the ROM's continue countdown is running (`0x3f162`).
    pub fn in_continue(&self) -> bool {
        flow_position(&self.machine) == CONTINUE_LOOP
    }

    /// Sets preview gauges for screenshots and renderer tests.
    pub fn set_era_hud(&mut self, hud: EraHud) {
        self.era_hud = hud;
    }

    fn shared_ally_gauge(&self) -> bool {
        self.setup.config.dramatic.is_some_and(|rules| {
            rules.lifebar == crate::dramatic::LifebarMode::Shared
        })
    }

    /// Era gauges driven by the current native fighter state.
    pub fn era_hud(&self) -> EraHud {
        if self.era_hud != EraHud::NONE {
            return self.era_hud;
        }
        let [p1, p2] = self.machine.era_fighters();
        let left = if self.shared_ally_gauge() {
            let mut team = p1.team_gauge();
            let ally2 = &self.machine.dramatic_era_fighters()[2];
            // Both views hold the shared reserve, but a running Custom
            // Combo's countdown belongs to the ally who activated it.
            if ally2.team_gauge().is_some_and(|gauge| matches!(gauge.main,
                GaugeRow::Stock { state: GaugeState::Draining, .. }))
            {
                if let Some(gauge) = &mut team {
                    if matches!(gauge.main, GaugeRow::Stock { .. }) {
                        gauge.main = gauge.main.with_state(GaugeState::Draining);
                    }
                }
            }
            team
        } else {
            p1.gauge()
        };
        EraHud {
            p1: left,
            p2: p2.gauge(),
        }
    }

    fn independent_ally_lifebars(&self) -> bool {
        self.setup.config.dramatic.is_some_and(|rules| {
            rules.lifebar == crate::dramatic::LifebarMode::Independent
        })
    }

    fn ally2_lifebar_fill(&self) -> u8 {
        let maximum = crate::dramatic::ALLY_SUB_HP;
        let health = self.machine.toggle_state().dramatic.health[2].min(maximum);
        (u32::from(health) * u32::from(lifebar::FILL_POINTS)).div_ceil(u32::from(maximum)) as u8
    }

    fn round_marker_players(&self) -> [u32; 2] {
        let ram = self.machine.work_ram();
        match ram[(GAME_MODE - 0xff8000) as usize] {
            2 => [P1_STRUCT, CPU_STRUCT],
            4 => [P2_STRUCT, CPU_STRUCT],
            _ => [P1_STRUCT, P2_STRUCT],
        }
    }

    fn hud_round(&self) -> HudRound {
        let state = &self.machine.state;
        if self.over || self.training() || self.setup.config.preset == RulesetPreset::Faithful1987
            || self.name() != "fight" || state.gfxctrl & 0x08 == 0
            || (self.setup.config.evil_ryu_playtest.is_some()
                && self.machine.toggle_state().raging_demon.blackout_frames.is_some())
        {
            return HudRound::default();
        }
        let ram = self.machine.work_ram();
        let markers = self.round_marker_players().map(|player| {
            let player = (player - 0xff8000) as usize;
            let base = u16::from_be_bytes([ram[player + MARKER_OFFSET as usize], ram[player + MARKER_OFFSET as usize + 1]]);
            Some(HudWins::read(ram[player + 8], usize::from(base), &state.videoram))
        });
        let knockout = self.machine.settling_knockout().then(|| {
            let native_empty = lifebar::ROWS.map(|row| lifebar::native_fill(&state.videoram, row) == Some(0));
            let dramatic_health = self.setup.config.dramatic.is_some()
                .then_some(self.machine.toggle_state().dramatic.health);
            HudKo::read(native_empty, dramatic_health)
        });
        HudRound { knockout, markers }
    }

    fn displayed_lifebars(&self, in_fight: bool) -> [Option<u8>; 3] {
        if !in_fight || self.over || self.setup.config.preset == RulesetPreset::Faithful1987
            || (self.setup.config.evil_ryu_playtest.is_some()
                && self.machine.toggle_state().raging_demon.blackout_frames.is_some())
        {
            return [None; 3];
        }
        let state = &self.machine.state;
        let [first, second] = if state.gfxctrl & 0x08 != 0 {
            lifebar::ROWS.map(|row| lifebar::native_fill(&state.videoram, row))
        } else {
            [None; 2]
        };
        [first, second, self.independent_ally_lifebars().then(|| self.ally2_lifebar_fill())]
    }

    fn ally2_gauge(&self) -> Option<EraGauge> {
        if !self.independent_ally_lifebars() {
            return None;
        }
        self.machine.dramatic_era_fighters()[2].gauge()
    }

    fn gauge_corners(&self, hud: EraHud, ally2: Option<EraGauge>) -> [Option<GaugeCorner>; 3] {
        use crate::world_tour::native::{MissionKind, RuleModifier};

        let shared = self.shared_ally_gauge();
        let moves_disabled = self.setup.config.world_tour.is_some_and(|rules| {
            rules.mission == MissionKind::RuleModifierTrial(RuleModifier::PureFootsies)
        });
        let fighters = self.era_combatants();
        let corner = |side: usize, gauge: Option<EraGauge>, show_timer: bool| {
            let gauge = gauge?;
            let mut presentation = fighters.get(side)?.gauge_presentation(show_timer)?;
            if moves_disabled {
                presentation.main.ready = Fill::EMPTY;
                if let Some(second) = &mut presentation.second {
                    second.ready = Fill::EMPTY;
                }
            }
            Some(GaugeCorner { gauge, presentation })
        };
        // Test and development fixtures supply untyped gauge rows.
        let native_hud = self.era_hud == EraHud::NONE;
        let mut p1 = if native_hud { corner(0, hud.p1, !shared) } else { None };
        let p2 = if native_hud { corner(1, hud.p2, true) } else { None };
        if let Some(team) = p1.as_mut().filter(|_| shared && !moves_disabled) {
            if let Some(partner) = fighters[2].gauge_presentation(false) {
                team.share_readiness(partner);
            }
        }
        [p1, p2, corner(2, ally2, true)]
    }

    fn current_gauge_corners(&self) -> [Option<GaugeCorner>; 3] {
        self.gauge_corners(self.era_hud(), self.ally2_gauge())
    }

    fn era_combatants(&self) -> &[crate::era_fight::EraFighterState] {
        if self.setup.config.dramatic.is_some() {
            self.machine.dramatic_era_fighters()
        } else {
            self.machine.era_fighters()
        }
    }

    /// Call-out events that arrive with the next stepped frame. They change
    /// only the presented frame: the machine and its inputs never see them,
    /// and the Faithful 1987 preset never shows them.
    pub fn push_callouts(&mut self, events: &[CalloutEvent]) {
        self.pending_callouts.extend_from_slice(events);
    }

    /// A combo of `hits` has ended, on either side (a CPU side's as a
    /// human's): from five hits the announcer calls it with the next
    /// stepped frame ("Five hit combo!"). He says nothing while it runs.
    pub fn finish_combo(&mut self, hits: u16) {
        self.pending_combos.extend(AnnouncerLine::for_combo(hits));
    }

    /// Have the player's fighter perform `entry` (Training's Show, ticket
    /// #230): once the fighter is free and standing the entry's input is fed
    /// to P1 in place of the pad's, until the move ends. Outside Training it
    /// does nothing. A show already running is replaced.
    pub fn show(&mut self, entry: MoveEntry) {
        if self.training() {
            self.drill = None;
            self.trial = None;
            self.begin_meter_practice(&entry);
            self.show = Some(Show::new(entry));
            self.coach = None;
        }
    }

    /// Have the coach watch the player try `entry` (Training's Try, ticket
    /// #231): nothing is fed, the pad is the player's. It runs until
    /// [`Self::stop_try`] or another move is picked, and a Show of the same
    /// move that finishes starts it too. Outside Training it does nothing.
    pub fn try_move(&mut self, entry: MoveEntry) {
        if self.training() {
            self.drill = None;
            self.trial = None;
            self.begin_meter_practice(&entry);
            self.coach = Some(Coach::new(entry));
            self.show = None;
        }
    }

    /// How the coach writes the direction in a fix: the player's `MOVE
    /// INPUTS` choice.
    pub fn set_move_inputs(&mut self, notation: InputNotation) {
        self.notation = notation;
    }

    pub fn active_drill(&self) -> Option<Drill> {
        self.drill.map(|d| d.drill())
    }

    pub fn drill_completed(&self) -> Option<u8> {
        self.drill.map(|d| d.completed())
    }

    pub fn active_trial(&self) -> Option<u8> {
        self.trial.as_ref().map(TrialController::index)
    }

    /// The active trial's steps: it is passed when its progress gets there.
    pub fn trial_steps(&self) -> Option<usize> {
        self.trial.as_ref().map(TrialController::steps)
    }

    pub fn trial_progress(&self) -> Option<usize> {
        self.trial.as_ref().map(TrialController::progress)
    }

    pub fn trial_strip(&self) -> Option<Strip> {
        self.trial.as_ref().map(|trial| {
            trial.strip(self.notation, p1_facing_right(&self.machine))
        })
    }

    pub(super) fn drill_available(&self, drill: Drill) -> bool {
        if drill != Drill::ThrowTech {
            return true;
        }
        use crate::era::EraFamily;
        let config = &self.setup.config;
        let era_rules = crate::era_fight::EraRules::from(*config);
        let styles = [self.fighter_style(0), self.fighter_style(1)];
        let throws = styles.map(|style| match style.filter(|_| era_rules.enabled).map(|style| style.family) {
            Some(EraFamily::Sf1987) => false,
            Some(EraFamily::Sf1Plus) | None => config.toggles.throws,
            Some(_) => true,
        });
        // SF KESSEN throws with the fighter's Super Turbo moves.
        let sf2_throw = styles[1].is_some_and(|style| era_rules.enabled && style.moveset().family == EraFamily::Sf2);
        let roster = config.roster;
        let fighters = match config.dramatic {
            Some(rules) => [roster.p1, rules.ally2.into()],
            None => [roster.p1, roster.p2],
        };
        let has_tables = self.machine.data_bank().is_some_and(|bank| {
            fighters.into_iter().all(|fighter| bank.roster_throw_entry(fighter).is_some())
        });
        throws == [true; 2] && has_tables && !(sf2_throw && config.sf1plus.untechable_sf2_throws)
    }

    pub fn set_drill(&mut self, drill: Option<Drill>) {
        if !self.training() { return; }
        let drill = drill.filter(|&drill| self.drill_available(drill));
        self.drill = drill.map(DrillController::new);
        if drill.is_some() {
            self.trial = None;
            self.show = None;
            self.coach = None;
            self.end_meter_practice();
        }
    }

    /// `side`'s moves as the fight plays them: a bonus challenger's own
    /// (#355), never his host's.
    pub(crate) fn trial_move_entries(&self, side: usize) -> Vec<MoveEntry> {
        if let RosterFighter::Bonus(challenger) = self.player_roster_fighter(side) {
            return crate::moves::live_move_list(challenger, self.setup.config.preset, true, self.pad_era_state(side));
        }
        let era = &self.machine.era_fighters()[side];
        let fighter = era.fighter.unwrap_or_else(|| self.player_fighter(side));
        let banked = self.machine.data_bank().is_some_and(|bank| bank.table(fighter).is_some());
        crate::moves::live_move_list(fighter, self.setup.config.preset, banked, era)
    }

    pub fn set_combo_trial(&mut self, index: Option<u8>) {
        if !self.training() { return; }
        let index = index.filter(|_| self.has_move_list(0));
        self.trial = index.filter(|index| (1..=5).contains(index)).map(|index| {
            let fighter = if self.setup.config.evil_ryu_playtest.is_some() {
                RosterFighter::Bonus(crate::roster::BonusChallenger::EvilRyu)
            } else if let RosterFighter::Bonus(challenger) = self.player_roster_fighter(0) {
                challenger.into()
            } else {
                self.player_fighter(0).into()
            };
            let style = self.fighter_style(0).unwrap_or_default();
            TrialController::new(ComboTrialSpec::for_fighter_era(fighter, style.family, index),
                style, &self.trial_move_entries(0))
        });
        if self.trial.is_some() {
            self.drill = None;
            self.show = None;
            self.coach = None;
            self.end_meter_practice();
        }
    }

    fn drill_pad(&mut self, in_fight: bool) -> Option<PlayerInputs> {
        let drill = self.active_drill()?;
        let mode = self.machine.work_ram()[(GAME_MODE - crate::fighter::WORK_BASE) as usize];
        let cpu = if mode == 2 { CPU_STRUCT } else { P2_STRUCT };
        let view = crate::fair_cpu::perceive_fighters(
            self.machine.state.frame, in_fight, self.machine.work_ram(), &self.machine.state.objectram,
            cpu, P1_STRUCT,
        );
        let special = if drill == Drill::Survival {
            self.trial_move_entries(1).into_iter().find(|entry| entry.kind == crate::moves::MoveKind::Special)
        } else { None };
        self.drill.as_mut().map(|drill| drill.input(view, special))
    }

    fn trial_dummy_crouches(&self) -> bool {
        self.setup.kind == FightKind::TrainingDummy && self.active_trial() == Some(2)
    }

    /// Claim the separate native CPU pad on this branch only.
    pub(crate) fn claim_replay_baseline_cpu_pad(&mut self, pad: crate::run::ReplayCpuPad) -> bool {
        if !self.machine.claim_replay_baseline_cpu_pad(pad) { return false }
        self.setup.config.stronger_cpu = true;
        self.setup.config.p2_fair_cpu = true;
        true
    }

    /// Return both pads to direct input for a live replay branch.
    pub(crate) fn release_training_pads(&mut self) {
        self.show = None;
        self.coach = None;
        self.drill = None;
        self.trial = None;
        self.end_meter_practice();
    }

    pub(crate) fn try_active(&self) -> bool {
        self.coach.is_some()
    }

    /// Stop the Try (the pause box opened).
    pub fn stop_try(&mut self) {
        if self.coach.take().is_some() {
            self.end_meter_practice();
        }
    }

    fn begin_meter_practice(&mut self, entry: &MoveEntry) {
        self.end_meter_practice();
        self.practice_meters = PracticeMeters::capture(entry, &self.machine.era_fighters()[0], self.setup.config.gauge_mode);
        if let (Some(saved), Some(state)) = (self.practice_meters, self.machine.training_era_fighter_mut()) {
            saved.fill(state);
        }
    }

    fn end_meter_practice(&mut self) {
        if let (Some(saved), Some(state)) = (self.practice_meters.take(), self.machine.training_era_fighter_mut()) {
            saved.restore(state);
            self.gauge_effects.clear_side(0);
        }
    }

    /// Advance the other side and give the player an attack to guard or evade.
    fn practice_opponent(&self) -> Option<PlayerInputs> {
        let entry = self.show.as_ref().map(Show::entry)
            .or_else(|| self.coach.as_ref().map(Coach::entry))?;
        let contact = practice_contact(entry)?;
        if self.last_flow != FIGHT_LOOP || self.setup.players != Players::Two {
            return None;
        }

        let [me, opponent] = &self.read.fighters;
        let mut pad = PlayerInputs::default();
        if !me.present || !opponent.present || me.locked() || me.reacting() || me.attacking()
            || opponent.locked() || opponent.reacting() || opponent.attacking()
        {
            return Some(pad);
        }
        let positions = self.machine.diagnostic_telemetry();
        let gap = positions.p1.center_x - positions.p2.center_x;
        // Wider fighters can stop the dummy outside the usual attack distance.
        let reach = (positions.p1.pushbox.half_w + positions.p2.pushbox.half_w + 3).max(38) as u32;
        if gap.unsigned_abs() > reach {
            pad.directions = [gap > 0, gap < 0, false, false];
        } else {
            // V-Shift Break needs a strike that reaches the fighter as they step back.
            let long_strike = contact == PracticeContact::Guard
                || entry.input.button == crate::moves::ButtonClass::ShiftPair;
            let button = match entry.input.button {
                crate::moves::ButtonClass::DirectionOnly => 0,
                _ if long_strike => 5,
                _ => 1,
            };
            pad.buttons[button] = true;
        }
        Some(pad)
    }

    /// The coach, while a Try runs.
    pub fn coach(&self) -> Option<&Coach> {
        self.coach.as_ref()
    }

    /// The show in progress, if any.
    pub fn showing(&self) -> Option<&Show> {
        self.show.as_ref()
    }

    /// The call-outs showing.
    pub fn callouts(&self) -> &CalloutBoard {
        &self.callouts
    }

    /// The machine, for the attract once an Arcade run has returned to it.
    pub fn into_machine(self) -> PowerOnMachine {
        self.machine
    }

    /// The cabinet switches for Arcade's free continue: the player's
    /// `start` on the countdown feeds a coin, then, once it is credited,
    /// `start1`; the ROM's own continue limit still applies. Nothing
    /// otherwise: no coin is left in the machine when the countdown runs
    /// out.
    fn continue_switches(&mut self, start: bool) -> (bool, bool) {
        if self.continuing.is_none() && start && self.in_continue() {
            self.continuing = Some(0);
        }
        let Some(t) = self.continuing else {
            return (false, false);
        };
        let credited = self.machine.work_ram()[(CREDITS_LOW - 0xff8000) as usize] != 0;
        let (coin, start1) = (t < 12, t >= 12 && credited && t < 40);
        self.continuing = (t < 60).then_some(t + 1);
        (coin, start1)
    }

    /// The name over `player`'s bar and in the round result: a bonus
    /// challenger's own from his roster slot (BC3a, #338), Ryu's as his
    /// awakened or playtest form.
    fn fighter_display_name(&self, player: u32, fighter: RosterFighter) -> &'static str {
        if fighter == RosterFighter::Tournament(TournamentFighter::Ryu) {
            if self.machine.satsui_awakening().is_some_and(|form| form.side.fighter_struct() == player) {
                return "Evil Ryu";
            }
            if let Some(playtest) = self.setup.config.evil_ryu_playtest.filter(|_| player == P1_STRUCT) {
                return playtest.display_name();
            }
        }
        fighter.name()
    }

    fn visible_timer_digits(&self) -> Option<[u8; 3]> {
        let state = &self.machine.state;
        if self.name() != "fight" || self.over || self.training()
            || self.setup.config.preset == RulesetPreset::Faithful1987
            || state.flip_screen || state.gfxctrl & 0x08 == 0
            || (self.setup.config.evil_ryu_playtest.is_some()
                && self.machine.toggle_state().raging_demon.blackout_frames.is_some())
        {
            return None;
        }
        timer_motion::digits(&state.videoram)
    }

    /// The overhaul fight layout, as edits to the presented text layer:
    /// the ROM's TIME tiles hidden and drawn again centred under the health
    /// bars (not while the ROM has text there, such as the bonus tally's
    /// ROUND BONUS), the P1 / HI / P2 scores hidden outside Arcade, and the
    /// fighters named where the ROM writes PLAYER1, PLAYER2 or ENEMY over the
    /// bars and RYU, KEN or ENEMY in the round result; cells the round's
    /// column wipe has reached are left to the wipe. Training has
    /// no rounds (ADR-0013, ticket #240): its TIME is hidden and not drawn
    /// again, and both sides' round-win markers are hidden too; under the
    /// Faithful 1987 preset only those three are, the rest of the 1987
    /// screen kept. Outside Arcade the score row is hidden under every
    /// preset (#358). `None` for Faithful 1987 Arcade, off the fight screen
    /// and for a flipped screen. The machine's RAM and text
    /// layer are only read.
    fn layout(&self, scene: &SceneState) -> Option<TextEdits> {
        let faithful = self.setup.config.preset == RulesetPreset::Faithful1987;
        // Faithful 1987 outside Training keeps its whole 1987 screen except
        // the score row, which only a one-player Arcade run shows (#358).
        let faithful_plain = faithful && !self.training();
        if (faithful_plain && self.setup.kind == FightKind::Arcade) || scene.flip_screen || self.name() != "fight" {
            return None;
        }
        let cell = |col: usize, row: usize| {
            let i = row * TEXT_COLS + col;
            u16::from_be_bytes([scene.videoram[2 * i], scene.videoram[2 * i + 1]])
        };
        let wiped = |col: usize, row: usize| cell(col, row) & 0x3ff == WIPE_TILE;
        let mut edits = TextEdits::default();
        // Hides `row`'s cells in `cols` except those the wipe has reached,
        // so the wipe's black covers the whole screen as it crosses.
        let mut hide = |row: usize, cols: (usize, usize)| {
            for col in (cols.0..=cols.1).filter(|&col| !wiped(col, row)) {
                match edits.hidden.last_mut() {
                    Some(span) if span.row == row && span.col_last + 1 == col => span.col_last = col,
                    _ => edits.hidden.push(TextSpan { row, col_first: col, col_last: col }),
                }
            }
        };
        // Only where the ROM drew TIME: Arcade's other screens (the bonus
        // stages, the ending, name entry) keep whatever they put there.
        let time = cell(TIME_COLS.0, TIME_ROW) & 0x3ff == TIME_FIRST_CODE;
        if time && !faithful_plain {
            hide(TIME_ROW, TIME_COLS);
        }
        if self.setup.kind != FightKind::Arcade {
            hide(SCORE_ROW, SCORE_COLS);
        }
        let ram = self.machine.work_ram();
        let rw = |at: u32| {
            let at = (at - 0xff8000) as usize;
            u16::from_be_bytes([ram[at], ram[at + 1]])
        };
        if self.training() {
            // Both sides' marker cells, from the two player structures
            // `round_hud` lays out for the game mode; only where a slot or
            // a marker is drawn.
            for player in self.round_marker_players() {
                let offset = usize::from(rw(player + MARKER_OFFSET));
                let (row, first) = (offset / 0x80, offset % 0x80 / 2);
                for row in (row..row + MARKER_ROWS).filter(|&row| row < 32) {
                    for col in (first..first + MARKER_COLS).filter(|&col| col < TEXT_COLS) {
                        if matches!(cell(col, row) & 0x3ff, 0x100..=0x103 | 0x110..=0x113) {
                            hide(row, (col, col));
                        }
                    }
                }
            }
        }
        // Faithful 1987 keeps the 1987 labels and lettering.
        if faithful {
            return Some(edits);
        }
        // Each bar's fighter by name, in the label's place and colours: a
        // name of up to seven letters from where the label starts, a longer
        // one ending where it ends. A label the ROM did not draw, or whose
        // table is no roster fighter's, stays as it is.
        let mut names = Vec::new();
        for (row, label, player) in LABELS {
            let shown = label.bytes().enumerate().filter(|&(i, _)| !wiped(LABEL_COL + i, row)).count();
            let matches = label
                .bytes()
                .enumerate()
                .all(|(i, b)| wiped(LABEL_COL + i, row) || cell(LABEL_COL + i, row) & 0x3ff == text_code(b));
            if shown == 0 || !matches {
                continue;
            }
            let at = (player + MOVE_TABLE - 0xff8000) as usize;
            let table = u32::from_be_bytes([ram[at], ram[at + 1], ram[at + 2], ram[at + 3]]);
            let Some(fighter) = RosterFighter::from_move_table(table) else {
                continue;
            };
            hide(row, (LABEL_COL, LABEL_COL + label.len() - 1));
            let colour = (LABEL_COL..LABEL_COL + label.len()).find(|&col| !wiped(col, row)).map_or(0, |col| cell(col, row) & !0x3ff);
            let name = self.fighter_display_name(player, fighter).to_ascii_uppercase();
            names.push((row, name, colour));
        }
        // The round result names its winner: the ROM's name swapped for the
        // fighter's, the rest of the line as typed so far, centred again; a
        // name still being typed shows as far through as the ROM's is.
        let mut result = Vec::new();
        for (first, word, cells, attr, player) in RESULTS {
            let ours = |col: usize| cell(col, RESULT_ROW) & !0x3ff == attr && cell(col, RESULT_ROW) & 0x3ff != BLANK_TILE;
            let Some(typed) = (first..first + cells).rev().find(|&col| ours(col)).map(|col| col + 1 - first) else {
                continue;
            };
            let name_typed = typed.min(word.len());
            if !word.bytes().take(name_typed).enumerate().all(|(i, b)| ours(first + i) && cell(first + i, RESULT_ROW) & 0x3ff == text_code(b)) {
                continue;
            }
            let at = (player + MOVE_TABLE - 0xff8000) as usize;
            let table = u32::from_be_bytes([ram[at], ram[at + 1], ram[at + 2], ram[at + 3]]);
            let Some(fighter) = RosterFighter::from_move_table(table) else {
                continue;
            };
            let name = self.fighter_display_name(player, fighter).to_ascii_uppercase();
            if name == word {
                break;
            }
            hide(RESULT_ROW, (first, first + typed - 1));
            let start = (63 - (name.len() + cells - word.len())) / 2;
            let shown = (name_typed * name.len()).div_ceil(word.len());
            for (i, b) in name.bytes().take(shown).enumerate() {
                result.push((start + i, attr | text_code(b)));
            }
            for col in first + word.len()..first + typed {
                if cell(col, RESULT_ROW) & 0x3ff != BLANK_TILE {
                    result.push((start + name.len() + col - first - word.len(), cell(col, RESULT_ROW)));
                }
            }
            break;
        }
        let under_time_clear = (UNDER_TIME_ROWS.0..=UNDER_TIME_ROWS.1)
            .all(|row| (UNDER_TIME_COLS.0..=UNDER_TIME_COLS.1).all(|col| matches!(cell(col, row) & 0x3ff, BLANK_TILE | WIPE_TILE)));
        if time && !self.training() && under_time_clear {
            // The same tiles, as the ROM draws them, under the health bars;
            // a wiped tile leaves its place there to the screen beneath, and
            // so does one the wipe has reached there (it straddles two
            // columns), so none is left over the wipe's black.
            let accent = self.timer_motion.accent(self.visible_timer_digits(), self.machine.state.frame);
            let under_wipe = |i: usize| {
                let first = (TIME_X as usize + 8 * i + 64) / 8;
                (first..=first + 1).any(|col| wiped(col, UNDER_TIME_ROWS.0))
            };
            for (i, col) in (TIME_COLS.0..=TIME_COLS.1).enumerate()
                .filter(|&(i, col)| !wiped(col, TIME_ROW) && !under_wipe(i))
            {
                let tile = (TIME_X + 8 * i as i32, TIME_Y, cell(col, TIME_ROW));
                if let Some(tile) = accent.and_then(|accent| accent.tile(i, tile)) {
                    edits.inked.push(tile);
                } else {
                    edits.added.push(tile);
                }
            }
        }
        for (col, code) in result {
            edits.added.push((8 * col as i32 - 64, 8 * RESULT_ROW as i32 - 16, code));
        }
        for (row, name, colour) in names {
            let first = if name.len() <= LABEL_CELLS { LABEL_COL } else { LABEL_COL + LABEL_CELLS - name.len() };
            for (i, b) in name.bytes().enumerate().filter(|&(i, _)| !wiped(first + i, row)) {
                let (x, y) = (8 * (first + i) as i32 - 64, 8 * row as i32 - 16);
                edits.added.push((x, y, colour | text_code(b)));
            }
        }
        Some(edits)
    }

    /// The machine's frame through the faithful hardware path (the overhaul
    /// layout applied to the presented frame), the call-outs over it through
    /// the overhaul present path, and the overlay's chosen parts. The hitbox
    /// viewer draws under the era HUD, so its fills never cover a word or a
    /// gauge; the frame meter and telemetry, which never meet it, draw last.
    pub fn render(&self, assets: &Assets) -> Frame {
        if self.setup.config.evil_ryu_playtest.is_some()
            && self.machine.toggle_state().raging_demon.blackout_frames.is_some()
        {
            return self.render_demon_blackout(assets);
        }
        let mut frame = self.render_scene(assets);
        self.draw_ally_lifebar(&mut frame, assets);
        if self.last_flow == FIGHT_LOOP {
            let strip = self.drill.map(DrillController::strip).or_else(|| self.trial_strip());
            if let Some(strip) = strip {
                let font = RomFont::new(&assets.gfx4, &assets.maincpu);
                draw_strip(&mut frame.argb, &strip, Some(&font));
                if self.setup.config.preset == RulesetPreset::Faithful1987 {
                    draw(&mut frame.argb, &self.callouts.frame().with_static_words(), Some(&font));
                }
            }
        }
        // Training's Show strip, under the health block in every preset.
        if let Some(show) = &self.show {
            let font = RomFont::new(&assets.gfx4, &assets.maincpu);
            draw_strip(&mut frame.argb, &show.strip(), Some(&font));
        }
        // And the Try's, with the call-out for a move that came out; the
        // overhaul path draws the call-outs, so under Faithful 1987 (which
        // never does) the Try's own words are drawn here.
        if let Some(coach) = self.coach.as_ref().filter(|_| self.last_flow == FIGHT_LOOP) {
            let font = RomFont::new(&assets.gfx4, &assets.maincpu);
            draw_strip(&mut frame.argb, &coach.strip(), Some(&font));
            // After a miss, the player's last inputs under it.
            if let Some(inputs) = coach.shown_inputs() {
                draw_strip_inputs(&mut frame.argb, inputs, Some(&font));
            }
            if self.setup.config.preset == RulesetPreset::Faithful1987 {
                let board = self.callouts.frame();
                let mut words = CalloutFrame { drop: board.drop, ..CalloutFrame::NONE };
                for (slot, word) in board.side(Side::P1).words.iter().enumerate() {
                    words.sides[Side::P1.index()].words[slot] = word.filter(|kind| matches!(kind, CalloutKind::Move { .. } | CalloutKind::Fix { .. }));
                }
                draw(&mut frame.argb, &words, Some(&font));
            }
        }
        frame
    }

    /// Keep the cabinet's sprite drawing for the Demon sparks. Disable the
    /// other layers and park unrelated objects on this copy of the scene.
    fn render_demon_blackout(&self, assets: &Assets) -> Frame {
        const OBJECT_BYTES: usize = 0x40;
        let mut scene = self.machine.state.scene();
        scene.active = 0x80;
        scene.paletteram[..2].fill(0);
        let kage = self.setup.config.evil_ryu_playtest == Some(crate::config::EvilRyuPlaytest::KageII);
        let mut tints = Vec::new();
        for (slot, object) in scene.objectram.chunks_exact_mut(OBJECT_BYTES).enumerate() {
            let offset = slot * OBJECT_BYTES;
            let demon_spark = (0x100..0x400).contains(&offset)
                && object[8] != 0
                && object[DEMON_SPARK_MARKER] == 1;
            if !demon_spark {
                object[..8].fill(0);
            } else if kage {
                tints.push(SpriteTint {
                    entries: offset..offset + OBJECT_BYTES,
                    tint: PaletteTint { color: 0xffff3038, strength: 128 },
                });
            }
        }
        let frame = if tints.is_empty() {
            render_frame(assets, &scene)
        } else {
            render_frame_staged_with_tints(assets, &scene, &TextEdits::default(), &tints).0
        };
        let sparks = self.demon_move_effect_sparks();
        if !sparks.is_empty() {
            return present_with_move_effects(PresentMode::Overhaul, &frame, &OverhaulScene::EMPTY, &sparks);
        }
        frame
    }

    /// The move effects' own Demon sparks the blackout draws over the ROM
    /// ones this frame; empty when the move effects are off.
    pub fn demon_move_effect_sparks(&self) -> Vec<sf_video::compositor::IndexedSprite> {
        if self.move_effects_on() { self.move_effects.demon_sparks() } else { Vec::new() }
    }

    fn draw_ally_lifebar(&self, frame: &mut Frame, assets: &Assets) {
        use sf_video::render::{HEIGHT, VISAREA_X, VISAREA_Y, WIDTH};

        if self.last_flow != FIGHT_LOOP || !self.independent_ally_lifebars() {
            return;
        }
        // The cabinet's Ally 1 bar begins at text-RAM offset 0x2bc.
        let (left, top) = (30 * 8 - VISAREA_X, 5 * 8 - VISAREA_Y + 10);
        let points = self.ally2_lifebar_fill();
        let fill = usize::from(points);
        let trail = self.lifebar_trails.ally2_view(points, self.machine.state.frame).map(|trail| {
            let font = RomFont::new(&assets.gfx4, &assets.maincpu);
            (trail, font)
        });
        let flip = self.machine.state.flip_screen;
        for row in 0..4 {
            for col in 0..50 {
                let (x, y) = if flip {
                    (WIDTH - 1 - left - col, HEIGHT - 1 - top - row)
                } else {
                    (left + col, top + row)
                };
                frame.argb[y * WIDTH + x] = match (row, col) {
                    (0 | 3, _) | (_, 0 | 49) => 0xffd5c49a,
                    (_, col) if col <= fill => 0xffe6b948,
                    (_, col) => trail.as_ref().and_then(|(trail, font)| {
                        let (color, pen) = trail.ally_ink(row, col - fill)?;
                        Some(font.pen(color, pen))
                    }).unwrap_or(0xff392626),
                };
            }
        }
    }

    fn era_sprite_tints(&self, scene: &SceneState) -> Vec<SpriteTint> {
        const OBJECT_STRIDE: usize = 0x40;
        let mut tints = Vec::new();
        let freeze = self.machine.era_super_freeze();
        if freeze != 0 {
            let telemetry = self.machine.diagnostic_telemetry();
            for fighter in [Some(telemetry.p1), Some(telemetry.p2), telemetry.ally2].into_iter().flatten() {
                if !fighter.active || fighter.move_id != crate::data_bank::SF2_SUPER_SLOT {
                    continue;
                }
                let start = usize::from(fighter.entity_offset);
                let Some(grid) = scene.objectram.get(start + 0xc..start + 0xe) else { continue };
                let cells = ((usize::from(grid[0]) + 1) * (usize::from(grid[1]) + 1)).min(24);
                tints.push(SpriteTint {
                    entries: start..start + cells * OBJECT_STRIDE,
                    tint: PaletteTint { color: 0xffffe9a6, strength: if freeze & 4 == 0 { 144 } else { 76 } },
                });
            }
        }
        let states = self.era_combatants();
        let burn_tints = [0, 1, 2].map(|side| {
            (side < 2 && self.move_effects_on())
                .then(|| self.move_effects.burn_tint(side))
                .flatten()
        });
        if burn_tints.iter().any(Option::is_some) || states.iter().any(|state| state.fighter_tint().is_some()) {
            let telemetry = self.machine.diagnostic_telemetry();
            let fighters = [Some(telemetry.p1), Some(telemetry.p2), telemetry.ally2];
            for (side, (state, fighter)) in states.iter().zip(fighters.into_iter().flatten()).enumerate() {
                let Some(tint) = burn_tints[side].or_else(|| state.fighter_tint()).filter(|_| fighter.active) else { continue };
                let start = usize::from(fighter.entity_offset);
                let Some(grid) = scene.objectram.get(start + 0xc..start + 0xe) else { continue };
                let cells = ((usize::from(grid[0]) + 1) * (usize::from(grid[1]) + 1)).min(24);
                tints.push(SpriteTint { entries: start..start + cells * OBJECT_STRIDE, tint });
            }
        }
        // M. Bison's flash inside his Crusher flame, era fight or not.
        let flashes = [0, 1].map(|side| self.move_effects_on().then(|| self.move_effects.crusher_flash(side)).flatten());
        if flashes.iter().any(Option::is_some) {
            let telemetry = self.machine.diagnostic_telemetry();
            for (tint, fighter) in flashes.into_iter().zip([telemetry.p1, telemetry.p2]) {
                let Some(tint) = tint.filter(|_| fighter.active) else { continue };
                let start = usize::from(fighter.entity_offset);
                let Some(grid) = scene.objectram.get(start + 0xc..start + 0xe) else { continue };
                let cells = ((usize::from(grid[0]) + 1) * (usize::from(grid[1]) + 1)).min(24);
                tints.retain(|t| t.entries.start != start);
                tints.push(SpriteTint { entries: start..start + cells * OBJECT_STRIDE, tint });
            }
        }
        for (index, effect) in self.machine.toggle_state().era.projectiles().iter().enumerate() {
            if (effect.crimson || effect.unblockable) && effect.hits_remaining > 0 {
                let start = 0x100 + index * OBJECT_STRIDE;
                tints.push(SpriteTint {
                    entries: start..start + OBJECT_STRIDE,
                    tint: PaletteTint { color: if effect.unblockable { 0xff52dff9 } else { 0xffff351b }, strength: 144 },
                });
            }
        }
        tints
    }

    fn satsui_sprite_art(&self, scene: &SceneState) -> Vec<SpriteArtOverride<'_>> {
        const OBJECT_STRIDE: usize = 0x40;
        let Some(art) = &self.satsui_art else { return Vec::new() };
        let Some(awakening) = self.machine.satsui_awakening() else { return Vec::new() };
        let owner = awakening.side.fighter_struct();
        let at = (owner + 0x10 - 0xff8000) as usize;
        let ram = self.machine.work_ram();
        let entity = u16::from_be_bytes([ram[at], ram[at + 1]]);
        let mut overrides = Vec::new();
        if FIGHTER_SLOTS.contains(&entity) {
            let start = usize::from(entity);
            overrides.push(SpriteArtOverride { entries: start..start + 24 * OBJECT_STRIDE, art: &art.body });
        }
        for (index, effect) in scene.objectram[0x100..0x400].chunks_exact(OBJECT_STRIDE).enumerate() {
            if effect[8] != 0 && effect[3] & 0xf == 14 && effect[0x20..0x24] == owner.to_be_bytes() {
                let start = 0x100 + index * OBJECT_STRIDE;
                overrides.push(SpriteArtOverride { entries: start..start + OBJECT_STRIDE, art: &art.fire });
            }
        }
        overrides
    }

    fn update_era_trails(&mut self, assets: &Assets) {
        let mut colors = [None; 3];
        for (color, state) in colors.iter_mut().zip(self.era_combatants()) {
            *color = state.trail_color();
        }
        for (trail, color) in self.trails.iter_mut().zip(colors) {
            if color.is_none() {
                trail.clear();
            }
        }
        let zanei = self.move_effects.zanei_rush();
        let tick = self.machine.state.frame;
        let record_era = colors != [None; 3] && tick % 4 == 0;
        let record_zanei = zanei.contains(&true) && tick % 2 == 0;
        if !record_era && !record_zanei {
            return;
        }
        let scene = self.machine.state.scene();
        let telemetry = self.machine.diagnostic_telemetry();
        let satsui_owner = self.machine.satsui_awakening().map(|awakening| awakening.side.fighter_struct());
        let satsui_art = self.satsui_art.as_ref().map(|art| &art.body);
        let fighters = [Some(telemetry.p1), Some(telemetry.p2), telemetry.ally2];
        for (index, fighter) in fighters.into_iter().flatten().enumerate() {
            let color = colors[index].filter(|_| record_era);
            let zanei = record_zanei && zanei.get(index).copied().unwrap_or(false);
            if !fighter.active || (color.is_none() && !zanei) {
                continue;
            }
            let start = usize::from(fighter.entity_offset);
            let Some(grid) = scene.objectram.get(start + 0xc..start + 0xe) else { continue };
            let cells = ((usize::from(grid[0]) + 1) * (usize::from(grid[1]) + 1)).min(24);
            let art = satsui_art.filter(|_| satsui_owner == Some(fighter.player_struct));
            let pose = capture_sprite_pose_with_art(assets, &scene, start, cells, art);
            if zanei {
                self.move_effects.zanei_trails[index].record_colored(pose.clone(), 0xffa286e8);
            }
            if let Some(color) = color {
                self.trails[index].record_colored(pose, color);
            }
        }
    }

    fn impact_screen_point(&self, cue: ImpactCue, flip: bool) -> (i32, i32) {
        use sf_video::render::{VISAREA_X, VISAREA_Y};

        let x = i32::from(cue.x) - i32::from(self.machine.camera_x());
        let y = i32::from(cue.y);
        let (x, y) = if flip { (512 - x, 256 - y) } else { (x, y) };
        (x - VISAREA_X as i32, y - VISAREA_Y as i32)
    }

    fn surface_impacts(&self, flip: bool, preview: bool) -> ([i32; 2], Vec<SurfaceImpactBurst>) {
        use crate::impact::{ImpactDirection, ImpactKind};

        const MAT: [i32; 10] = [8, 6, 3, -2, -3, -2, 1, 1, 0, 0];
        const WALL: [i32; 10] = [9, 7, 4, -2, -3, -2, 1, 1, 0, 0];
        let flip_sign = if flip { -1 } else { 1 };
        let mut offset = [0_i32, 0_i32];
        let mut bursts = Vec::new();
        for (cue, age) in self.impact_visuals() {
            if age >= MAT.len() as u32 {
                continue;
            }
            let wall_direction = match cue.kind {
                ImpactKind::HeavyStrike => continue,
                ImpactKind::MatSlam => 0,
                ImpactKind::WallSlam => if cue.direction == ImpactDirection::Left { -flip_sign } else { flip_sign },
            };
            let jolt = if wall_direction == 0 {
                [0, MAT[age as usize] * flip_sign]
            } else {
                [WALL[age as usize] * wall_direction, 0]
            };
            // Strict comparison keeps stable fighter order on equal jolts.
            if self.screen_shake && jolt[0].abs() + jolt[1].abs() > offset[0].abs() + offset[1].abs() {
                offset = jolt;
            }
            if preview && self.move_effects.replaces_impact(cue) {
                continue;
            }
            let (x, y) = self.impact_screen_point(cue, flip);
            // Keep the contact at the visible stage edge when the camera has
            // scrolled up to the boundary.
            let x = if wall_direction == 0 {
                x
            } else {
                x.clamp(0, sf_video::render::WIDTH as i32 - 1)
            };
            bursts.push(SurfaceImpactBurst { x, y, age, wall_direction });
        }
        for burst in &mut bursts {
            burst.x += offset[0];
            burst.y += offset[1];
        }
        (offset, bursts)
    }

    fn heavy_impact_sparks(&self, scene: &mut SceneState, offset: [i32; 2], preview: bool) -> Vec<sf_video::compositor::HeavyImpactSpark> {
        use crate::impact::{ImpactDirection, ImpactFighter, ImpactKind};
        use sf_video::compositor::HeavyImpactSpark;
        const RECOIL: [i16; 6] = [4, 3, 2, 1, 0, 0];
        const OBJECT_BYTES: usize = 0x40;
        let mut sparks = Vec::new();
        let mut telemetry = None;
        for (cue, age) in self.impact_visuals() {
            if cue.kind != ImpactKind::HeavyStrike || age >= RECOIL.len() as u32 {
                continue;
            }
            if !preview || !self.move_effects.replaces_impact(cue) {
                let (x, y) = self.impact_screen_point(cue, scene.flip_screen);
                sparks.push(HeavyImpactSpark { x: x + offset[0], y: y + offset[1], age });
            }

            let fighters = telemetry.get_or_insert_with(|| self.machine.diagnostic_telemetry());
            let player = match cue.fighter {
                ImpactFighter::P1 => Some(fighters.p1),
                ImpactFighter::P2 => Some(fighters.p2),
                ImpactFighter::Ally2 => fighters.ally2,
            };
            let Some(player) = player.filter(|player| player.active) else { continue };
            let start = usize::from(player.entity_offset);
            let Some(grid) = scene.objectram.get(start + 0xc..start + 0xe) else { continue };
            let cells = ((usize::from(grid[0]) + 1) * (usize::from(grid[1]) + 1)).min(24);
            let offset = match cue.direction {
                ImpactDirection::Left => -RECOIL[age as usize],
                ImpactDirection::Right => RECOIL[age as usize],
                ImpactDirection::Down => 0,
            };
            let Some(grid) = scene.objectram.get_mut(start..start + cells * OBJECT_BYTES) else { continue };
            for entry in grid.chunks_exact_mut(OBJECT_BYTES) {
                let x = u16::from_be_bytes([entry[6], entry[7]]);
                entry[6..8].copy_from_slice(&x.wrapping_add_signed(offset).to_be_bytes());
            }
        }
        sparks
    }

    fn render_scene(&self, assets: &Assets) -> Frame {
        /// Puts the round's column wipe back over what the overhaul
        /// presenter drew: the ROM's black is its top layer, so the Era
        /// Gauges, call-outs and trails leave with the life bars as the wipe
        /// crosses and stay away under the round card. `scene` is unflipped.
        fn restore_round_wipe(presented: &mut Frame, hardware: &Frame, scene: &SceneState) {
            use sf_video::render::{HEIGHT, VISAREA_X, VISAREA_Y, WIDTH};
            for row in VISAREA_Y / 8..(VISAREA_Y + HEIGHT) / 8 {
                for col in VISAREA_X / 8..(VISAREA_X + WIDTH) / 8 {
                    let i = row * TEXT_COLS + col;
                    let cell = u16::from_be_bytes([scene.videoram[2 * i], scene.videoram[2 * i + 1]]);
                    if cell & 0x3ff != WIPE_TILE {
                        continue;
                    }
                    let x = col * 8 - VISAREA_X;
                    for y in row * 8 - VISAREA_Y..row * 8 - VISAREA_Y + 8 {
                        let line = y * WIDTH + x..y * WIDTH + x + 8;
                        presented.argb[line.clone()].copy_from_slice(&hardware.argb[line]);
                    }
                }
            }
        }

        let mut scene = self.machine.state.scene();
        let mut layout = self.layout(&scene);
        let mut native_edits = TextEdits::default();
        let preview = layout.is_some() && self.move_effects_on();
        let move_effects = if preview {
            self.move_effects.hide_native_sparks(&mut scene.objectram);
            self.move_effects.sprites(self.machine.state.frame)
        } else {
            Vec::new()
        };
        let (world_offset, surface_impacts) = self.surface_impacts(scene.flip_screen, preview);
        let heavy_impacts = self.heavy_impact_sparks(&mut scene, world_offset, preview);
        let impact_active = world_offset != [0, 0] || !heavy_impacts.is_empty() || !surface_impacts.is_empty();
        let quarter_dim = self.machine.era_fighters().map(|state| state.is_sf2());
        let ally2_quarter_dim = self.era_combatants().get(2).is_some_and(|state| state.is_sf2());
        let callouts = self.callouts.frame_with_ally2_quarter_dim(quarter_dim, ally2_quarter_dim);
        // The round card's black is the stage switched off (`gfxctrl`'s bg
        // and fg enables), which the wipe leaves before the stage and the
        // life bars are back: no gauge is drawn over it.
        let staged = scene.active & 0x60 != 0;
        let era_hud = if staged { self.era_hud() } else { EraHud::NONE };
        let ally2_gauge = self.ally2_gauge().filter(|_| staged);
        let tints = self.era_sprite_tints(&scene);
        let sprite_art = self.satsui_sprite_art(&scene);
        let (boxes, meter) = self.overlay.parts();
        let telemetry = || self.machine.diagnostic_telemetry();
        if self.last_flow == FIGHT_LOOP && self.setup.config.preset != RulesetPreset::Faithful1987 {
            self.lifebar_trails.paint_native(
                layout.as_mut().unwrap_or(&mut native_edits), &scene.videoram,
                self.machine.state.frame, scene.flip_screen,
            );
        }
        if self.name() == "fight" && self.setup.config.preset != RulesetPreset::Faithful1987 {
            self.round_motion.paint(
                assets, layout.as_mut().unwrap_or(&mut native_edits), &scene,
                self.machine.state.frame, self.screen_shake,
            );
        }
        let text_edits = layout.as_ref().unwrap_or(&native_edits);
        let base = match &layout {
            // Faithful 1987 Training's edits only hide cells: the hardware
            // path, as every Faithful 1987 frame.
            Some(edits)
                if self.setup.config.preset != RulesetPreset::Faithful1987
                    && (!callouts.is_empty() || era_hud != EraHud::NONE || ally2_gauge.is_some()
                        || !tints.is_empty() || !sprite_art.is_empty() || !move_effects.is_empty() || impact_active
                        || (preview && self.move_effects.zanei_rush().contains(&true))) =>
            {
                let (mut hardware, stage) = render_frame_staged_with_motion(assets, &scene, edits, &tints, &sprite_art, world_offset);
                if boxes {
                    draw_boxes(&mut hardware, &telemetry(), world_offset);
                }
                let font = RomFont::new(&assets.gfx4, &assets.maincpu);
                let [p1, p2, ally2] = self.gauge_corners(era_hud, ally2_gauge);
                let mut hud = present_with_move_effects(
                    PresentMode::Overhaul,
                    &hardware,
                    &OverhaulScene {
                        heavy_impacts: &heavy_impacts,
                        surface_impacts: &surface_impacts,
                        world_offset,
                        callouts,
                        hud: era_hud,
                        gauge_presentation: [
                            p1.map(|corner| self.gauge_effects.present(0, corner)),
                            p2.map(|corner| self.gauge_effects.present(1, corner)),
                        ],
                        ally2_gauge: ally2_gauge.map(|gauge| self.callouts.ally2_gauge(gauge)),
                        ally2_gauge_presentation: ally2.map(|corner| self.gauge_effects.present(2, corner)),
                        gauge_art: self.gauge_art,
                        gauge_layout: self.gauge_layout,
                        hud_lift: gauge_lift(meter),
                        stage: Some(&stage),
                        afterimages: [0, 1].map(|side| Some(if preview && self.move_effects.zanei_rush()[side] {
                            &self.move_effects.zanei_trails[side]
                        } else {
                            &self.trails[side]
                        })),
                        ally2_afterimages: self.setup.config.dramatic.is_some().then_some(&self.trails[2]),
                        font: Some(&font),
                        ..OverhaulScene::EMPTY
                    },
                    &move_effects,
                );
                restore_round_wipe(&mut hud, &hardware, &scene);
                if !meter {
                    return hud;
                }
                return render_diagnostic_overlay_parts(&hud, &telemetry(), false, true);
            }
            _ if impact_active => {
                let (mut hardware, _) = render_frame_staged_with_motion(
                    assets, &scene, text_edits, &tints, &sprite_art, world_offset,
                );
                if boxes {
                    draw_boxes(&mut hardware, &telemetry(), world_offset);
                }
                let frame = present(PresentMode::Overhaul, &hardware, &OverhaulScene {
                    heavy_impacts: &heavy_impacts,
                    surface_impacts: &surface_impacts,
                    ..OverhaulScene::EMPTY
                });
                return if meter { render_diagnostic_overlay_parts(&frame, &telemetry(), false, true) } else { frame };
            }
            _ if !sprite_art.is_empty() => {
                render_frame_staged_with_art(assets, &scene, text_edits, &[], &sprite_art).0
            }
            _ => render_frame_edited(assets, &scene, text_edits),
        };
        if !boxes && !meter {
            return base;
        }
        render_diagnostic_overlay_parts(&base, &telemetry(), boxes, meter)
    }

    /// One frame: black (and the drive's sound commands) while the hidden
    /// drive's blink lasts, then the machine stepped with both players'
    /// inputs (a Training dummy's P2 side held still) and no cabinet
    /// switches but Arcade's free continue. Stops stepping once the match
    /// is over (Local, Training) or the run has returned to the attract
    /// (Arcade).
    pub fn step(&mut self, assets: &Assets, p1: PlayerInputs, p2: PlayerInputs, start: bool) -> FightFrame {
        self.step_with_pad_override(assets, [p1, p2], start, [false; 2], [false; 2], false)
    }

    pub(crate) fn step_with_pad_override(
        &mut self,
        assets: &Assets,
        [p1, p2]: [PlayerInputs; 2],
        start: bool,
        bypass: [bool; 2],
        override_pads: [bool; 2],
        native_p1_override_only: bool,
    ) -> FightFrame {
        let [override_p1, override_p2] = override_pads;
        if self.black > 0 {
            self.black -= 1;
            return FightFrame {
                frame: Frame {
                    argb: vec![0xff00_0000; sf_video::render::WIDTH * sf_video::render::HEIGHT],
                },
                sound_latch: self.sounds.pop_front().unwrap_or(sound::IDLE),
                latch_cycles: 0,
                theme: None,
                theme_frame: None,
                theme_event: None,
                announcements: Vec::new(),
                impacts: Vec::new(),
                clear_impacts: false,
                event: None,
            };
        }
        let was_over = self.over;
        let mut impacts = Vec::new();
        let mut clear_impacts = false;
        let mut event = None;
        let mut ally2_events = [None; 5];
        let mut combo_grew = [false; 2];
        let mut combo_finished = [None; 2];
        if !self.over {
            // A Training dummy's pad is held still, and the fair CPU plays
            // P2's in the machine (SP21), so the pad's never reaches it.
            // In native mode 4 the baseline CPU borrows P1 instead, so the
            // human's second pad reaches the game unchanged.
            let cpu_owns_p1 = self.machine.stronger_arcade_cpu_uses_p1();
            let cpu_owns_p2 = self.setup.config.p2_fair_cpu && !cpu_owns_p1;
            let p2 = if !override_p2 && (self.setup.kind == FightKind::TrainingDummy || cpu_owns_p2) {
                PlayerInputs::default()
            } else {
                p2
            };
            // A show feeds P1 the move's input in place of the pad's, the
            // way a pad's would reach the machine; its end gives the pad back.
            let in_fight = self.last_flow == FIGHT_LOOP;
            let showing = self.show.is_some();
            let p1 = match self.show.as_mut().map(|show| {
                let facing = p1_facing_right(&self.machine);
                let input = show.input(&self.read.fighters[0], &self.read.fighters[1], facing, p1, in_fight);
                // Custom Combo cannot be activated again until its install expires.
                if input.is_none() && show.completed()
                    && show.entry().input.button == crate::moves::ButtonClass::SameStrength
                    && self.machine.era_fighters()[0].custom_combo_active()
                {
                    Some(PlayerInputs::default())
                } else {
                    input
                }
            }) {
                Some(Some(fed)) => fed,
                Some(None) => {
                    // A show that ran its course goes on as a Try of the same move.
                    let finished = self.show.take().filter(Show::completed);
                    if finished.is_none() {
                        self.end_meter_practice();
                    }
                    self.coach = finished.map(|show| Coach::new(*show.entry()));
                    p1
                }
                None => p1,
            };
            let (coin, start1) = if self.setup.kind == FightKind::Arcade {
                self.continue_switches(start)
            } else {
                (false, false)
            };
            let me = self.read.fighters[0];
            if let Some(saved) = self.practice_meters.filter(|saved| me.move_id != saved.slot
                && (super::show::gate_free(&me) || me.blockstun)
                && !self.machine.era_fighters()[0].custom_combo_active())
            {
                if let Some(state) = self.machine.training_era_fighter_mut() {
                    saved.fill(state);
                }
            }
            let scripted_p2 = self.drill_pad(in_fight)
                .or_else(|| self.practice_opponent())
                .or_else(|| (in_fight && self.trial_dummy_crouches()).then_some(PlayerInputs {
                    directions: [false, false, true, false],
                    ..PlayerInputs::default()
                }));
            let p2 = scripted_p2.unwrap_or(p2);
            let p1 = self.machine.translate_player_controls(0, p1, bypass[0] || showing || !in_fight || (cpu_owns_p1 && !override_p1));
            let p2 = self.machine.translate_player_controls(1, p2, bypass[1] || scripted_p2.is_some()
                || !in_fight || (!override_p2 && cpu_owns_p2));
            if let Some(coach) = &mut self.coach {
                coach.input(p1, p1_facing_right(&self.machine));
            }
            let before_gauges = if in_fight { self.current_gauge_corners() } else { [None; 3] };
            let before_lifebars = self.displayed_lifebars(in_fight);
            let before_timer = if in_fight { self.visible_timer_digits() } else { None };
            let before_round = self.hud_round();
            let previous_read = self.read;
            let previous_tech = self.machine.toggle_state().throw.tech_window[0];
            let m = &mut self.machine;
            let [r, l, d, u] = p1.directions;
            m.set_p1_direction(r, l, d, u);
            m.set_p1_buttons(p1.buttons);
            let [r, l, d, u] = p2.directions;
            m.set_p2_direction(r, l, d, u);
            m.set_p2_buttons(p2.buttons);
            m.set_cabinet_inputs(coin, false, start1, false, false);
            // In the new baseline mode4 branch, live human P2 is not an
            // override of the native CPU. Leave recorded Capcom dispatch
            // running until P1 is supplied by a live/reference/fallback pad.
            if native_p1_override_only {
                m.step_with_cpu_input_policy(scripted_p2.is_some() || override_p1, true);
            } else {
                m.step_with_training_pad(scripted_p2.is_some() || override_p2 || override_p1);
            }
            for (slot, (fighter, contact)) in ImpactFighter::SLOTS.into_iter()
                .zip(m.toggle_state().impact_contacts).enumerate()
            {
                if let Some(contact) = contact {
                    let cue = contact.cue(m.state.frame, fighter);
                    self.impact_visuals[slot] = Some(cue);
                    impacts.push(cue);
                }
            }
            let spends = Spends {
                drive: m.take_gauge_drive_spends(),
                v_trigger: m.take_gauge_v_trigger_spends(),
            };
            for (side, kind) in Side::BOTH.into_iter().zip(m.take_era_style_callouts()) {
                if let Some(kind) = kind {
                    self.pending_callouts.push(CalloutEvent::new(side, kind));
                }
            }
            for (side, fighter) in Side::BOTH.into_iter().zip(m.take_era_super_events()) {
                if let Some(fighter) = fighter {
                    let name = crate::era::super_label(fighter);
                    self.pending_callouts.push(CalloutEvent::new(side, CalloutKind::Super { name }));
                }
            }
            for (side, name) in Side::BOTH.into_iter().zip(m.take_alpha_super_events()) {
                if let Some(name) = name {
                    self.pending_callouts.push(CalloutEvent::new(side, CalloutKind::Super { name }));
                }
            }
            for (side, counter) in Side::BOTH.into_iter().zip(m.take_alpha_counter_events()) {
                if counter {
                    self.pending_callouts.push(CalloutEvent::new(side, CalloutKind::AlphaCounter));
                }
            }
            for (side, crushed) in Side::BOTH.into_iter().zip(m.take_guard_crush_events()) {
                if crushed {
                    self.pending_callouts.push(CalloutEvent::new(side, CalloutKind::Move { word: "GUARD CRUSH" }));
                }
            }
            if self.setup.config.dramatic.is_some() {
                ally2_events = m.take_dramatic_ally_era_events();
            }
            let flow = flow_position(m);
            if in_fight && self.setup.config.preset == RulesetPreset::DefinitiveOverhaul
                && self.setup.config.dramatic.is_none()
            {
                self.move_effects.step(m.move_effect_cues(), &impacts);
            } else if self.setup.config.preset == RulesetPreset::DefinitiveOverhaul && m.settling_knockout() {
                self.move_effects.settle_knockout(m.move_effect_cues(), &impacts);
            } else if flow != FIGHT_LOOP {
                if self.setup.config.preset == RulesetPreset::DefinitiveOverhaul && self.setup.config.dramatic.is_none() {
                    // The intro's thrown capes fly before the fight loop.
                    self.move_effects.intro(m.move_effect_cues());
                } else {
                    self.move_effects = MoveEffects::default();
                }
            }
            if self.country.is_none() && flow == STAGE_START {
                self.country = Some(chosen_country(m));
            }
            if flow == ROUND_START && self.last_flow != ROUND_START {
                self.round_start = Some(m.save_snapshot());
                self.move_effects = self.move_effects.keep_capes();
                self.impact_visuals.fill(None);
                clear_impacts = true;
                self.moments.new_round();
            }
            self.last_flow = flow;
            let addresses = m.unrecovered();
            if !addresses.is_empty() {
                self.over = true;
                event = Some(FightEvent::Untranslated {
                    frame: m.state.frame,
                    addresses,
                });
            } else if (self.setup.kind.stops_at_match_end() || self.setup.config.evil_ryu_playtest.is_some()) && m.match_over() {
                self.over = true;
                event = Some(FightEvent::MatchOver);
            } else if m.work_ram()[(MODE_DEMO - 0xff8000) as usize] == 0 {
                self.over = true;
                event = Some(FightEvent::ReturnedToAttract);
            }
            if self.over {
                self.move_effects = MoveEffects::default();
                self.impact_visuals.fill(None);
            }
            let after_gauges = if flow == FIGHT_LOOP { self.current_gauge_corners() } else { [None; 3] };
            self.gauge_effects.step(before_gauges, after_gauges, spends);
            let after_lifebars = self.displayed_lifebars(flow == FIGHT_LOOP);
            let after_timer = if flow == FIGHT_LOOP { self.visible_timer_digits() } else { None };
            let after_round = self.hud_round();
            self.timer_motion.step(before_timer, after_timer, self.machine.state.frame);
            self.round_motion.step(before_round, after_round, self.machine.state.frame);
            let shared_lifebar = self.setup.config.dramatic.is_some() && !self.independent_ally_lifebars();
            let right_player_only = self.machine.work_ram()[(GAME_MODE - 0xff8000) as usize] == 4;
            let heavy_hits = lifebar::heavy_hits(&impacts, right_player_only, shared_lifebar);
            self.lifebar_trails.step(before_lifebars, after_lifebars, heavy_hits, self.machine.state.frame);
            // The fight reader reads the stepped frame; the counts it feeds
            // show in every overhaul fight, with their damage in Training.
            // In Training it reads the gate's hit record too, so hits the
            // health floor cut short count in full.
            let m = &self.machine;
            let training = (m.match_config().roster.mode == PlayMode::Training).then(|| m.training());
            let reads_blockstun = m.match_config().toggles.true_combos
                || m.era_fighters().iter().any(|era| era.alpha_counter_enabled());
            let combo = reads_blockstun.then(|| m.toggle_state().combo);
            let mut read = self.reader.read_with_combos(m.work_ram(), &m.state.objectram, m.data_bank(), training, combo.as_ref());
            read.blocked = m.toggle_state().era.guard_contacts;
            self.read = self.fed_reads.pop_front().unwrap_or(read);
            // The coach reads the player's fighter and the move's recognizer
            // on the stepped frame, and a move that came out is called.
            if let Some(coach) = &mut self.coach {
                let machine = MachineRead { rom: self.machine.program_rom(), work: self.machine.work_ram(), obj: &self.machine.state.objectram, bank: self.machine.data_bank() };
                let toggles = &self.setup.config.toggles;
                let fighter = &self.machine.era_fighters()[0];
                let view = coach.entry().live_recognizer(machine, P1_STRUCT, toggles, fighter);
                let matches_variant = fighter.what_if_variant_matches(coach.entry());
                // The recovery input buffer can bring the move out a few
                // frames after the tracker is gone: a miss is held that long.
                let settle = if toggles.recovery_input_buffer { u32::from(toggles.recovery_buffer_window) + 1 } else { 0 };
                if let Some(Outcome::Success) = coach.observe_command(&view, &self.read, flow == FIGHT_LOOP, settle, matches_variant) {
                    let word = coach.entry().call_out;
                    self.pending_callouts.push(CalloutEvent::new(Side::P1, CalloutKind::Move { word }));
                }
                // After a miss, the fix, worded in the chosen notation.
                if let Some(fix) = coach.take_fix() {
                    let text = fix.text(self.notation);
                    self.pending_callouts.push(CalloutEvent::new(Side::P1, CalloutKind::fix(&text)));
                }
            }
            let previous_combos = Side::BOTH.map(|side| self.combo.live_hits(side));
            combo_finished = self.combo.step(&self.read, self.hold_combo && self.training());
            combo_grew = Side::BOTH.map(|side| self.combo.live_hits(side) > previous_combos[side.index()]);
            // A finished combo of five hits and up is the announcer's too.
            for hits in combo_finished.into_iter().flatten() {
                self.pending_combos.extend(AnnouncerLine::for_combo(hits));
            }
            if in_fight && flow == FIGHT_LOOP {
                let tech = self.machine.toggle_state().throw.tech_window[0];
                let era = &self.machine.era_fighters()[0];
                let frame = TrialFrame {
                    read: self.read,
                    hits: self.combo.shown(Side::P1, false).map_or(1, |combo| combo.hits),
                    strength: crate::combo::level(self.machine.state.objectram[FIGHTER_SLOTS[0] as usize + 0x34]),
                    custom_combo: era.custom_combo_active(),
                    focus_dash: era.sf4_dash_trail(),
                    v_trigger: spends.v_trigger[0],
                };
                let parries = self.machine.toggle_state().era.player_parry_contacts;
                let random = self.machine.work_ram()[(crate::fighter::RNG_STATE - crate::fighter::WORK_BASE) as usize];
                let fix = self.drill.as_mut().and_then(|drill| drill.observe(previous_read, self.read, previous_tech, tech, parries, random))
                    .or_else(|| self.trial.as_mut().and_then(|trial| trial.observe(previous_read, frame)));
                if let Some(fix) = fix {
                    self.pending_callouts.push(CalloutEvent::new(Side::P1, CalloutKind::fix(fix)));
                }
            }
            // FIRST ATTACK, REVERSAL and PERFECT arrive with this frame, as pushed
            // call-outs do, so the announcer calls them too; a CPU side
            // earns them as a human one. The 1987 preset shows none.
            // PERFECT shows on the knockout frame: the ROM's round-end text
            // (the result at y 64..72, the bonus block at y 56..120) stays
            // within x 104..256, clear of PERFECT's box at either screen
            // edge (x 8..64 or 320..376), so it never waits for the text.
            let moments = self.moments.step(&self.read);
            if self.setup.config.preset != RulesetPreset::Faithful1987 {
                self.pending_callouts.extend(moments);
            }
        }
        let overhaul = self.setup.config.preset != RulesetPreset::Faithful1987;
        for side in Side::BOTH {
            let shown = self.combo.shown(side, self.training()).filter(|_| overhaul);
            self.callouts.set_combo_with_motion(
                side, shown, combo_grew[side.index()], combo_finished[side.index()].is_some_and(|hits| hits >= 5),
            );
            self.callouts.set_greyed(side, self.machine.era_fighters()[side.index()].sf6_burnout());
        }
        let events = std::mem::take(&mut self.pending_callouts);
        // A Training Try's strip has a second line, so its call-out columns sit
        // lower; every other fight keeps the era HUD's layout.
        self.callouts.set_drop(if self.coach.is_some() { regions::TRY_DROP } else { 0 });
        let independent = self.independent_ally_lifebars();
        self.callouts.step_with_ally2(&events, ally2_events.into_iter().flatten(), independent);
        // The announcer says the word on screen (never a move's name), then
        // any finished combo's count; the 1987 preset has no announcer.
        let mut announcements: Vec<AnnouncerLine> = events.iter()
            .map(|event| event.kind)
            .chain(ally2_events.into_iter().flatten())
            .filter_map(AnnouncerLine::for_callout)
            .collect();
        announcements.append(&mut self.pending_combos);
        if self.setup.config.preset == RulesetPreset::Faithful1987 {
            announcements.clear();
        }
        let queued = self.sounds.pop_front();
        let music = (queued.is_none() && !was_over)
            .then_some(self.machine.toggle_state().latched_theme).flatten();
        let sound_latch = queued.or_else(|| music.map(|music| music.legacy))
            .unwrap_or(self.machine.state.sound_latch);
        let theme = music.and_then(|music| music.cue);
        self.update_era_trails(assets);
        FightFrame {
            frame: self.render(assets),
            sound_latch,
            latch_cycles: self.machine.state.latch_cycles,
            theme,
            theme_frame: theme.map(|_| self.machine.state.frame),
            theme_event: music.map(|music| music.event),
            announcements,
            impacts,
            clear_impacts,
            event,
        }
    }
}

#[cfg(test)]
mod arcade_tests;

#[cfg(test)]
mod roster_identity_tests {
    use super::*;
    use crate::roster::BonusChallenger;
    use std::path::Path;

    /// The name drawn over Player 1's bar, read back from the layout.
    fn p1_bar_name(fight: &Fight) -> Vec<u16> {
        let scene = fight.machine().state.scene();
        let edits = fight.layout(&scene).expect("an overhaul fight lays out its text");
        let (row, _, _) = LABELS[0];
        let y = 8 * row as i32 - 16;
        let cols = 8 * (LABEL_COL as i32 - 1) - 64..8 * (LABEL_COL + LABEL_CELLS) as i32 - 64;
        let mut cells: Vec<_> =
            edits.added.iter().filter(|&&(x, ty, _)| ty == y && cols.contains(&x)).map(|&(x, _, code)| (x, code & 0x3ff)).collect();
        cells.sort();
        cells.into_iter().map(|(_, code)| code).collect()
    }

    fn codes(name: &str) -> Vec<u16> {
        name.bytes().map(text_code).collect()
    }

    /// BC3a (#338): a bonus challenger playing a table at his own roster
    /// slot is named over his bar, as the twelve are.
    #[test]
    fn the_bar_names_a_bonus_challenger_from_his_own_slot() {
        if !Path::new("../../tools/reference/local/roms/sf").is_dir() {
            eprintln!("skipping: local ROM set is missing");
            return;
        }
        let (_assets, mut fight) = crate::impact::tests::close_local_fight();
        assert_eq!(p1_bar_name(&fight), codes("RYU"));
        // M. Bison's period is the ROM font's own (#344), not a blank.
        assert_eq!(codes("M. BISON")[1], sf_video::compositor::small_glyph('.').unwrap());
        let at = (LABELS[0].2 + MOVE_TABLE - 0xff8000) as usize;
        for (challenger, name) in [(BonusChallenger::EvilRyu, "EVIL RYU"), (BonusChallenger::Bison, "M. BISON")] {
            let mut snapshot = fight.save_netplay_snapshot(0);
            let table = crate::data_bank::roster_table_address(challenger.into());
            snapshot.machine.work[at..at + 4].copy_from_slice(&table.to_be_bytes());
            fight.restore_netplay_snapshot(&snapshot);
            assert_eq!(p1_bar_name(&fight), codes(name), "{challenger:?}");
        }
    }

    /// BC3a (#338): a round begun on a bonus challenger's table at his own
    /// slot holds him in the era state, with his max Sub-HP; Player 2 stays
    /// the tournament fighter he was.
    #[test]
    fn the_era_state_holds_a_bonus_challenger_from_his_own_slot() {
        if !Path::new("../../tools/reference/local/roms/sf").is_dir() {
            eprintln!("skipping: local ROM set is missing");
            return;
        }
        let (_assets, mut fight) = crate::impact::tests::close_local_fight();
        let era = |fight: &Fight, side: usize| fight.machine.toggle_state().era.fighters[side];
        let p2 = era(&fight, 1).roster_fighter();
        assert_eq!(era(&fight, 0).roster_fighter(), Some(TournamentFighter::Ryu.into()));
        assert!(p2.is_some_and(|f| f.tournament().is_some()), "{p2:?}");
        let evil = RosterFighter::Bonus(BonusChallenger::EvilRyu);
        fight.machine.with_bus(|bus| {
            bus.wl(P1_STRUCT + MOVE_TABLE, crate::data_bank::roster_table_address(evil));
            bus.era_begin_round();
        });
        let state = era(&fight, 0);
        assert_eq!(state.roster_fighter(), Some(evil));
        assert_eq!(state.fighter, None);
        assert_eq!(state.max_sub_hp, 864);
        assert_eq!(era(&fight, 1).roster_fighter(), p2);
    }
}

#[cfg(test)]
mod impact_tests {
    use super::*;
    use crate::dramatic::{DramaticRules, LifebarMode};
    use crate::era::Revision;
    use crate::impact::{ImpactDirection, ImpactKind};
    use std::path::Path;

    #[test]
    fn simultaneous_dramatic_slams_keep_both_bursts_and_use_one_stable_jolt() {
        let roms = "../../tools/reference/local/roms/sf";
        if !Path::new(roms).is_dir() {
            return;
        }
        let assets = sf_video::romset::load_assets(roms, "../../tools/reference/rom-manifest.json").unwrap();
        let mut config = MatchConfig::definitive();
        config.roster.mode = PlayMode::Versus;
        config.dramatic = Some(DramaticRules {
            co_op: true,
            ally2: TournamentFighter::Ken,
            stage: TournamentFighter::Ryu,
            lifebar: LifebarMode::Independent,
            friendly_fire: false,
            styles: [Revision::Sf1Plus; 3],
            rivalry: None,
        });
        let setup = FightSetup {
            kind: FightKind::Dramatic { co_op: true },
            players: Players::One,
            config,
            dsw1: FightDips::DSW1,
            dsw2: FightDips::default().dsw2(),
        };
        let mut fight = Fight::start(&assets.maincpu, setup, Some(0), None).unwrap();
        let frame = fight.machine.state.frame;
        let contact = |fighter, kind, direction, x| ImpactCue { fighter, kind, direction, x, y: 128, frame };
        let left = contact(ImpactFighter::P1, ImpactKind::WallSlam, ImpactDirection::Left, 300);
        let right = contact(ImpactFighter::Ally2, ImpactKind::WallSlam, ImpactDirection::Right, 100);
        fight.impact_visuals = [Some(left), None, Some(right)];
        let (offset, bursts) = fight.surface_impacts(false, false);
        assert_eq!(offset, [-9, 0], "P1's equal jolt wins in fighter order");
        assert_eq!(bursts.iter().map(|burst| burst.wall_direction).collect::<Vec<_>>(), [-1, 1]);

        let mat = contact(ImpactFighter::P1, ImpactKind::MatSlam, ImpactDirection::Down, 300);
        fight.impact_visuals[0] = Some(mat);
        assert_eq!(fight.surface_impacts(false, false).0, [9, 0], "the stronger wall jolt wins");
        fight.set_screen_shake(false);
        let (offset, bursts) = fight.surface_impacts(false, false);
        assert_eq!(offset, [0, 0]);
        assert_eq!(bursts.len(), 2, "both contacts still produce bursts");
    }
}
