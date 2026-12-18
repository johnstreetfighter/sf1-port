//! Authoritative era state for the translated fight loop (ADR-0015).

use sf_video::callouts::{CalloutKind, Side};
use sf_video::era_hud::{EraGauge, Fill, GaugeRow, GaugeState};

use crate::config::{EvilRyuPlaytest, MatchConfig};
use crate::data_bank::{ALPHA_SUPER_SECOND_SLOT, ALPHA_SUPER_THIRD_SLOT};
use crate::era::{EraFamily, GaugeMode, Loadout, Revision, StylePick, STOCK_AT};
use crate::fight_reader::player_struct;
use crate::fighter::{Bus, CPU_STRUCT, GAME_MODE, RNG_STATE};
use crate::alpha::Stance;
use crate::moves::{ButtonClass, CHARGE_FRAMES, Dir, MoveKind};
use crate::roster::{BonusChallenger, PlayMode, RosterFighter, TournamentFighter};

pub const SUB_HP_PER_POINT: u16 = 20;
pub const FULL_SUB_HP: u16 = 48 * SUB_HP_PER_POINT;
pub use crate::data_bank::{SF2_SPECIAL_SLOT as SF2_EXTRA_SPECIAL, SF2_SUPER_SLOT as SF2_SUPER};
pub const SUPER_FREEZE_FRAMES: u8 = 28;
pub const ST_RYU_SHINKU_FREEZE: u8 = 18;
pub const ST_KEN_SHORYUREPPA_FREEZE: u8 = 18;
pub const ST_SAGAT_GENOCIDE_FREEZE: u8 = 18;
const PROJECTILE_SLOTS: usize = 12;
const GUARD_POWER_STANDARD: u8 = 60;
const GUARD_POWER_X_ISM: u8 = 72;
const GUARD_CRUSH_FRAMES: u8 = 32;
/// Frames an era style's motion tracker gives a motion from its first
/// direction (or from a full charge) before it lets it go.
pub(crate) const MOTION_WINDOW: u8 = 32;
const GUARD_CRUSH_CAPACITY_LOSS: u8 = 12;
const ALPHA_COUNTER_GUARD_COST: u8 = GUARD_CRUSH_CAPACITY_LOSS;
const GUARD_RECOVERY_DELAY: u8 = 60;
const GUARD_RECOVERY_INTERVAL: u8 = 8;

/// The slot of Evil Ryu's SF4 and Kage's SFV forward + MP Zugaihasatsu, an
/// overhead command normal (BC8, #34). The Alpha kits' Collarbone Breaker
/// uses the same slot.
pub(crate) const ZUGAIHASATSU: u8 = 0x1c;
/// [`EraFighterState::authored_stun`]'s numbers, measured to the
/// published advantage in `tests/evil_ryu_spike.rs`.
const SATSUI_SF4_ZUGAI_STUN: crate::combo::Stun = crate::combo::Stun { hit: 25, block: 15 };
const SATSUI_KAGE_ZUGAI_STUN: crate::combo::Stun = crate::combo::Stun { hit: 27, block: 19 };
/// Kage's Tenmakujinkyaku (BC8, #34): FAT gives +3..+12 on hit and -4..+6
/// on block by the height it meets. From the top of his jump it meets a
/// standing Sagat on its first active frame, the highest, so these give
/// that end's +3 and -4; a lower meeting gains a frame a frame.
pub(crate) const KAGE_TENMA_STUN: crate::combo::Stun = crate::combo::Stun { hit: 22, block: 15 };

pub(crate) const DOUBLE_QUARTER_CIRCLE: &[Dir] = &[
    Dir::Down, Dir::DownForward, Dir::Forward, Dir::Down, Dir::DownForward, Dir::Forward,
];
const DOUBLE_QUARTER_CIRCLE_BACK: &[Dir] = &[
    Dir::Down, Dir::DownBack, Dir::Back, Dir::Down, Dir::DownBack, Dir::Back,
];
pub(crate) const SHORT_DOUBLE_QUARTER_CIRCLE: &[Dir] = &[
    Dir::Down, Dir::DownForward, Dir::Forward, Dir::Down, Dir::DownForward,
];
const ST_SAGAT_GENOCIDE_FINISH_WINDOW: u8 = 12;
// World 940223 adds eight ticks to each draw from the table at 0x08db00.
const ST_SAGAT_GENOCIDE_STAGE_WINDOWS: [u8; 32] = [
    8, 15, 9, 8, 10, 12, 8, 8, 9, 8, 8, 10, 8, 8, 11, 13,
    10, 8, 8, 11, 8, 8, 9, 8, 11, 8, 9, 8, 14, 12, 8, 10,
];
const HALF_CIRCLE: &[Dir] = &[Dir::Back, Dir::DownBack, Dir::Down, Dir::DownForward, Dir::Forward];
const TIGER_KNEE: &[Dir] = &[Dir::Down, Dir::DownForward, Dir::Forward, Dir::UpForward];
pub(crate) const ST_TIGER_KNEE: &[Dir] = &[Dir::Down, Dir::Forward, Dir::UpForward];
const ST_TIGER_KNEE_FINISH_WINDOW: u8 = 12;
// World 940223 uses this table at 0x08dc6c and 0x0a10d6.
const ST_TIGER_KNEE_STAGE_WINDOWS: [u8; 32] = [
    10, 8, 8, 11, 8, 8, 9, 8, 9, 8, 8, 10, 8, 8, 11, 13,
    8, 15, 9, 8, 10, 12, 8, 8, 11, 8, 9, 8, 14, 12, 8, 10,
];
const ALPHA_COUNTER_MOTION: &[Dir] = &[Dir::Back, Dir::DownBack, Dir::Down];

mod alpha_moves;
mod gauge_presentation;
pub(crate) mod sf3;
pub(crate) mod sf4;
mod world_tour;
pub(crate) mod sf5;
pub(crate) mod sf6;
pub(crate) mod what_if;
pub(crate) mod what_if_others;

pub(crate) use alpha_moves::AlphaMove;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum SpecialContext {
    Ground { canceling: bool },
    Airborne,
    /// A rapid-press special may interrupt the normal started by its first tap.
    MashCancel,
}

const ALPHA_MOTION_SLOTS: usize = 10;
const PUNCH_MASK: u8 = 0b000111;
const KICK_MASK: u8 = 0b111000;

pub(crate) mod st_ken_kicks;
pub mod stun;

const ALPHA_REVISIONS: &[Revision] = &[Revision::Sfz1, Revision::Sfz2, Revision::Sfz2A, Revision::Sfz3];
const ALPHA_3: &[Revision] = &[Revision::Sfz3];

const SHINKUU_HADOKEN: AlphaMove =
    AlphaMove::super_combo(SF2_SUPER, "SHINKUU HADOKEN", "SHINKUU HADOKEN!", DOUBLE_QUARTER_CIRCLE, ButtonClass::Punch);
const SHINKUU_TATSUMAKI: AlphaMove =
    AlphaMove::super_combo(ALPHA_SUPER_THIRD_SLOT, "SHINKUU TATSUMAKI", "SHINKUU TATSUMAKI!", DOUBLE_QUARTER_CIRCLE_BACK, ButtonClass::Kick);
const COLLARBONE_BREAKER: AlphaMove =
    AlphaMove::overhead_normal(0x1c, "COLLARBONE BREAKER", ButtonClass::MediumPunch);

const RYU_ALPHA_SUPERS: &[AlphaMove] = &[
    SHINKUU_HADOKEN,
    AlphaMove::super_combo(ALPHA_SUPER_SECOND_SLOT, "METSU SHORYUKEN", "METSU SHORYUKEN!", SHORT_DOUBLE_QUARTER_CIRCLE, ButtonClass::Kick).revision(ALPHA_3).level_three(),
    SHINKUU_TATSUMAKI,
    COLLARBONE_BREAKER,
];

const EVIL_RYU_ALPHA_MOVES: &[AlphaMove] = &[
    SHINKUU_HADOKEN.no_x(),
    AlphaMove::super_combo(
        ALPHA_SUPER_SECOND_SLOT, "MESSATSU GOSHORYU", "MESSATSU GOSHORYU!",
        SHORT_DOUBLE_QUARTER_CIRCLE, ButtonClass::Kick,
    ),
    SHINKUU_TATSUMAKI,
    COLLARBONE_BREAKER,
    {
        let mut entry = AlphaMove::overhead_normal(
            crate::data_bank::EVIL_RYU_ALPHA2_SENPUKYAKU, "SENPUKYAKU", ButtonClass::MediumKick,
        ).no_x();
        entry.overhead = false;
        entry
    },
    {
        let mut move_entry = AlphaMove::special(
            sf3::AIR_TATSU, "AIR TATSUMAKI",
            &[Dir::Jump, Dir::Down, Dir::DownBack, Dir::Back], ButtonClass::Kick,
        );
        move_entry.airborne = true;
        move_entry
    },
    AlphaMove::special(SF2_EXTRA_SPECIAL, "SHAKUNETSU HADOKEN", HALF_CIRCLE, ButtonClass::Punch)
        .revision(ALPHA_3),
];

const KEN_ALPHA_SUPERS: &[AlphaMove] = &[
    AlphaMove::super_combo(SF2_SUPER, "SHORYUREPPA", "SHORYUREPPA!", SHORT_DOUBLE_QUARTER_CIRCLE, ButtonClass::Punch),
    AlphaMove::super_combo(ALPHA_SUPER_SECOND_SLOT, "SHINRYUKEN", "SHINRYUKEN!", DOUBLE_QUARTER_CIRCLE, ButtonClass::Kick),
    AlphaMove::super_combo(ALPHA_SUPER_THIRD_SLOT, "SHIPPU JINRAIKYAKU", "SHIPPU JINRAIKYAKU!", DOUBLE_QUARTER_CIRCLE_BACK, ButtonClass::Kick).revision(ALPHA_3).level_three(),
    AlphaMove::overhead_normal(0x1c, "INAZUMA KAKATO WARI", ButtonClass::MediumKick),
];

fn alpha_super_hit_limit(level: u8) -> u8 {
    match level {
        1 => 2,
        2 => 3,
        3 => 5,
        _ => 1,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct MotionTracker {
    position: u8,
    remaining: u8,
    previous: u8,
    charge_frames: u8,
    spin_direction: i8,
    spin_last: u8,
}

crate::canonical::canonical_struct!(MotionTracker, "EraMotionTracker.v2", {
    position, remaining, previous, charge_frames, spin_direction, spin_last,
});

impl MotionTracker {
    fn step(&mut self, direction: u8, pattern: &[Dir]) {
        self.step_with_finish_window(direction, pattern, 6);
    }

    fn step_with_finish_window(&mut self, direction: u8, pattern: &[Dir], finish_window: u8) {
        let Some(first) = pattern.first().copied() else { return };
        if pattern == alpha_moves::SPIN {
            self.step_spin(direction);
            return;
        }
        if first.is_charge() {
            if direction & first.bits() != 0 && (self.position <= 1 || self.remaining <= 1) {
                self.charge_frames = self.charge_frames.saturating_add(1);
                if self.charge_frames as usize >= CHARGE_FRAMES {
                    self.position = 1;
                    self.remaining = MOTION_WINDOW;
                }
                self.previous = direction;
                return;
            }
            self.charge_frames = 0;
        }
        self.remaining = self.remaining.saturating_sub(1);
        if self.remaining == 0 {
            self.position = 0;
        }
        if self.previous == direction {
            return;
        }
        self.previous = direction;
        let position = usize::from(self.position);
        if pattern.get(position).map(|dir| dir.bits()) == Some(direction) {
            self.position += 1;
            if position == 0 {
                self.remaining = MOTION_WINDOW;
            } else if usize::from(self.position) == pattern.len() {
                self.remaining = finish_window;
            }
        } else if !first.is_charge() && direction == first.bits() {
            self.position = 1;
            self.remaining = MOTION_WINDOW;
        }
    }

    fn step_st_tiger_knee(&mut self, direction: u8, random: u8) {
        if self.position != 0 {
            self.remaining = self.remaining.saturating_sub(1);
            if self.remaining == 0 {
                self.position = 0;
                return;
            }
        }
        if ST_TIGER_KNEE.get(usize::from(self.position)).map(|dir| dir.bits()) == Some(direction) {
            self.position += 1;
            self.remaining = if self.completed(ST_TIGER_KNEE) {
                ST_TIGER_KNEE_FINISH_WINDOW
            } else {
                ST_TIGER_KNEE_STAGE_WINDOWS[usize::from(random & 31)]
            };
        }
    }

    fn st_tiger_knee_ready(self, strength: u8) -> bool {
        self.completed(ST_TIGER_KNEE)
            && self.remaining != 0
            && self.remaining >= (strength - 1) * 2
    }

    fn step_st_sagat_genocide(&mut self, direction: u8, random: u8) {
        if self.position != 0 {
            self.remaining = self.remaining.saturating_sub(1);
            if self.remaining == 0 {
                self.position = 0;
                return;
            }
        }
        if SHORT_DOUBLE_QUARTER_CIRCLE.get(usize::from(self.position)).map(|dir| dir.bits()) == Some(direction) {
            self.position += 1;
            self.remaining = if self.completed(SHORT_DOUBLE_QUARTER_CIRCLE) {
                ST_SAGAT_GENOCIDE_FINISH_WINDOW
            } else {
                ST_SAGAT_GENOCIDE_STAGE_WINDOWS[usize::from(random & 31)] + 8
            };
        }
    }

    fn step_spin(&mut self, direction: u8) {
        self.remaining = self.remaining.saturating_sub(1);
        if self.remaining == 0 {
            self.position = 0;
            self.spin_direction = 0;
        }
        const CARDINALS: [u8; 4] = [1, 4, 2, 8];
        let Some(cardinal) = CARDINALS.iter().position(|&bits| bits == direction) else { return };
        let cardinal = cardinal as u8;
        if self.position == 0 {
            self.position = 1;
            self.spin_last = cardinal;
            self.remaining = MOTION_WINDOW;
        } else if self.position < 4 && self.spin_last != cardinal {
            let turn = (cardinal + 4 - self.spin_last) % 4;
            let spin = match turn {
                1 => 1,
                3 => -1,
                _ => 0,
            };
            if spin == 0 || (self.spin_direction != 0 && self.spin_direction != spin) {
                self.position = 1;
                self.remaining = MOTION_WINDOW;
            } else {
                self.position += 1;
                if self.position == 4 {
                    self.remaining = 6;
                }
            }
            self.spin_direction = spin;
            self.spin_last = cardinal;
        }
    }

    fn completed(self, pattern: &[Dir]) -> bool {
        usize::from(self.position) == pattern.len()
    }

    fn ready(self, pattern: &[Dir]) -> bool {
        self.completed(pattern)
            && (pattern.is_empty() || pattern == alpha_moves::SPIN
                || pattern.last().map(|dir| dir.bits()) == Some(self.previous))
    }

    /// Candidate own stick symbols that complete this command without
    /// advancing the recognizer that the real input path will consume.
    fn completing_directions(self, pattern: &[Dir]) -> u16 {
        if usize::from(self.position) + 1 < pattern.len() {
            return 0;
        }
        (0..16).fold(0, |mask, direction| {
            let mut tracker = self;
            tracker.step(direction, pattern);
            mask | if tracker.ready(pattern) { 1 << direction } else { 0 }
        })
    }

    fn shortcut(pattern: &[Dir]) -> Self {
        Self {
            position: pattern.len() as u8,
            remaining: 1,
            previous: pattern.last().map_or(0, |dir| dir.bits()),
            ..Self::default()
        }
    }
}

/// Frame and damage adjustments over a shared set of translated fighter streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RevisionDelta {
    pub startup: i8,
    pub recovery: i8,
    pub hitstun: i8,
    pub damage_percent: u16,
}

impl RevisionDelta {
    pub fn of(style: StylePick) -> Option<Self> {
        let (startup, recovery, hitstun, damage_percent) = match (style.revision, style.loadout) {
            (Revision::Ww, _) => (1, 1, 2, 100),
            (Revision::Ce, _) => (0, 1, 1, 106),
            (Revision::Hf, _) => (-1, -2, 0, 95),
            (Revision::Super, _) => (0, 0, 0, 103),
            (Revision::St, Loadout::Old) => (0, 1, 4, 120),
            (Revision::St, _) => (0, -1, 0, 105),
            _ => return None,
        };
        Some(Self {
            startup,
            recovery,
            hitstun,
            damage_percent,
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct EraRules {
    pub(crate) enabled: bool,
    pub(crate) gauge_mode: GaugeMode,
    fill_meters: bool,
    pub(crate) untechable_sf2_throws: bool,
    pub(crate) allow_corner_throw_loops: bool,
    pub(crate) classic_1987_special_damage: bool,
    disable_freeze_input_lockout: bool,
    pub(crate) disable_comeback_scaling: bool,
    pub(crate) disable_raw_drive_rush: bool,
}

impl From<MatchConfig> for EraRules {
    fn from(config: MatchConfig) -> Self {
        Self {
            enabled: config.era_select_enabled(),
            gauge_mode: config.gauge_mode,
            fill_meters: config.fill_meters && config.roster.mode == PlayMode::Training,
            untechable_sf2_throws: config.sf1plus.untechable_sf2_throws,
            allow_corner_throw_loops: config.sf1plus.allow_corner_throw_loops,
            classic_1987_special_damage: config.sf1plus.classic_1987_special_damage,
            disable_freeze_input_lockout: config.sf1plus.disable_freeze_input_lockout,
            disable_comeback_scaling: config.disable_comeback_scaling,
            disable_raw_drive_rush: config.disable_raw_drive_rush,
        }
    }
}

/// SFZ3's guard reserve. The maximum contracts for the rest of the round
/// after a crush. The reserve is empty throughout the stagger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GuardPower {
    pub remaining: u8,
    pub maximum: u8,
    pub crush_left: u8,
    recovery_left: u8,
}

crate::canonical::canonical_struct!(GuardPower, "GuardPower.v1", {
    remaining, maximum, crush_left, recovery_left,
});

impl GuardPower {
    fn initial_maximum(loadout: Loadout) -> u8 {
        if loadout == Loadout::XIsm { GUARD_POWER_X_ISM } else { GUARD_POWER_STANDARD }
    }

    fn full(loadout: Loadout) -> Self {
        let maximum = Self::initial_maximum(loadout);
        Self { remaining: maximum, maximum, ..Self::default() }
    }

    fn block(&mut self, loadout: Loadout, pressure: u8) -> bool {
        if self.maximum == 0 || self.crush_left != 0 || pressure == 0 {
            return false;
        }
        self.recovery_left = GUARD_RECOVERY_DELAY;
        self.remaining = self.remaining.saturating_sub(pressure);
        if self.remaining != 0 {
            return false;
        }
        let minimum = (Self::initial_maximum(loadout) / 2).min(self.maximum);
        self.maximum = self.maximum.saturating_sub(GUARD_CRUSH_CAPACITY_LOSS).max(minimum);
        self.crush_left = GUARD_CRUSH_FRAMES;
        true
    }

    fn tick(&mut self, guarding: bool) {
        if self.crush_left != 0 {
            self.crush_left -= 1;
            if self.crush_left == 0 {
                self.remaining = self.maximum;
            }
        } else if self.remaining < self.maximum {
            if guarding {
                self.recovery_left = GUARD_RECOVERY_DELAY;
            } else if self.recovery_left != 0 {
                self.recovery_left -= 1;
            } else {
                self.remaining += 1;
                self.recovery_left = GUARD_RECOVERY_INTERVAL - 1;
            }
        }
    }

    fn gauge_row(self) -> GaugeRow {
        let fill = Fill::of(self.remaining.into(), self.maximum.into());
        let length = Fill::of(self.maximum.into(), GUARD_POWER_X_ISM.into());
        let row = GaugeRow::bar(fill, length);
        if self.crush_left != 0 { row.with_state(GaugeState::Greyed) } else { row }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DeathMark {
    // The native EraCombatState fighter slot that applied the mark.
    source: u8,
    frames: u8,
}

crate::canonical::canonical_struct!(DeathMark, "DeathMark.v1", { source, frames });

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum EvilRyuKit {
    #[default]
    Standard,
    EvilAlpha2 { custom_left: u16 },
    EvilAlpha3A,
    EvilAlpha3V,
    EvilAlpha3X,
    EvilSf4 { metsu_charge: Option<u8> },
    Kage { v: sf5::KageVState },
    EvilSf6,
}

impl crate::canonical::Canonical for EvilRyuKit {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        // Keep the existing checksum layout for the standard kit.
        match self {
            Self::Standard => {}
            Self::EvilAlpha2 { custom_left } => {
                out.tag("EvilRyuAlpha2Kit");
                custom_left.encode(out);
            }
            Self::EvilAlpha3A => out.tag("EvilRyuAlpha3AKit"),
            Self::EvilAlpha3V => out.tag("EvilRyuAlpha3VKit"),
            Self::EvilAlpha3X => out.tag("EvilRyuAlpha3XKit"),
            Self::EvilSf4 { metsu_charge } => {
                // Keep the AE2012 tag. The style separately encodes the SFIV revision.
                out.tag("EvilRyuAe2012Kit");
                metsu_charge.encode(out);
            }
            Self::Kage { v } => {
                out.tag("KageSf5CeKit");
                v.encode(out);
            }
            Self::EvilSf6 => out.tag("EvilRyuSf6Kit"),
        }
    }
}

/// An `SF KESSEN` fighter's own state (ADR-0027). His moves are his Super
/// Turbo ones, so `EraFighterState::style` holds that moveset and this
/// holds what the style card picked on top of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KessenState {
    pub loadout: Loadout,
    /// Versatile stocks held. Granted at the start of a round, never during one.
    pub versatile: u8,
    /// The odd point left over while the Versatile loadout builds Super
    /// meter at half the rate.
    slow_gain_remainder: u8,
    /// The super now playing has taken its stock. Super Turbo needs no
    /// such mark, since its one stock is gone once spent.
    super_paid: bool,
}

crate::canonical::canonical_struct!(KessenState, "KessenState.v1", {
    loadout, versatile, slow_gain_remainder, super_paid,
});

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EraFighterState {
    /// The style whose moves he plays. For `SF KESSEN` that is his Super
    /// Turbo moveset; [`Self::pick`] is what the style card chose.
    pub style: StylePick,
    /// The tournament fighter he is; `None` for a bonus challenger
    /// ([`Self::roster_fighter`] names him).
    pub fighter: Option<TournamentFighter>,
    /// The bonus challenger he is, playing a table at his own roster slot
    /// (BC3a, #338); `None` for the twelve.
    bonus: Option<BonusChallenger>,
    pub sub_hp: u16,
    pub max_sub_hp: u16,
    pub super_meter: u8,
    super_capacity: u8,
    pub(crate) unified_gauge: bool,
    what_if: bool,
    super_motion: MotionTracker,
    extra_motion: MotionTracker,
    st_ken_kick_motions: [MotionTracker; st_ken_kicks::MOTIONS.len()],
    st_ken_heel_requested: bool,
    alpha_counter_motion: MotionTracker,
    custom_frames: u8,
    pub(crate) sf3: sf3::Sf3State,
    pub(crate) sf4: sf4::Sf4State,
    pub(crate) sf5: sf5::VSystem,
    pub(crate) sf6: sf6::DriveState,
    pub(crate) what_if_kit: what_if::WhatIfState,
    alpha_motions: [MotionTracker; ALPHA_MOTION_SLOTS],
    alpha_buttons: u8,
    alpha_previous_buttons: u8,
    punch_taps: u8,
    punch_tap_window: u8,
    pair_held: u8,
    pair_released: bool,
    repeated_kick: bool,
    held_windup_frames: u8,
    gen_crane: bool,
    pub(crate) command_throw_damage: u8,
    sagat_charge: bool,
    pub(crate) charged_tiger_blow: bool,
    death_mark: Option<DeathMark>,
    pub(crate) dizzy_frames: u8,
    active_alpha_slot: u8,
    active_alpha_super_level: u8,
    guard_power: GuardPower,
    pub(crate) move_hits: u8,
    pub(crate) juggle_count: u8,
    pub(crate) st_ryu_air_reaction: bool,
    pub(crate) attack_reached_active: bool,
    tour: world_tour::TourFighter,
    evil_ryu_kit: EvilRyuKit,
    kessen: Option<KessenState>,
    pub(crate) stun: stun::StunState,
}

/// Encoded field by field as `canonical_struct!` would, with the roster
/// fighter ([`EraFighterState::roster_fighter`]) in the tournament
/// fighter's place.
impl crate::canonical::Canonical for EraFighterState {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        let Self {
            fighter: _, bonus: _, style, sub_hp, max_sub_hp, super_meter, super_capacity, unified_gauge,
            what_if, super_motion, extra_motion, st_ken_kick_motions, st_ken_heel_requested,
            alpha_counter_motion, custom_frames, sf3, sf4, sf5, sf6, what_if_kit, alpha_motions,
            alpha_buttons, alpha_previous_buttons, punch_taps, punch_tap_window, pair_held, pair_released,
            repeated_kick, held_windup_frames, gen_crane, command_throw_damage, sagat_charge,
            charged_tiger_blow, death_mark, dizzy_frames, active_alpha_slot, active_alpha_super_level,
            guard_power, move_hits, juggle_count, st_ryu_air_reaction, attack_reached_active, tour,
            evil_ryu_kit, kessen, stun,
        } = self;
        out.tag("EraFighterState.v14");
        style.encode(out);
        // In the place the tournament fighter always had: a tournament
        // fighter encodes as he did before the roster widened (BC3a, #338).
        self.roster_fighter().encode(out);
        sub_hp.encode(out);
        max_sub_hp.encode(out);
        super_meter.encode(out);
        super_capacity.encode(out);
        unified_gauge.encode(out);
        what_if.encode(out);
        super_motion.encode(out);
        extra_motion.encode(out);
        st_ken_kick_motions.encode(out);
        st_ken_heel_requested.encode(out);
        alpha_counter_motion.encode(out);
        custom_frames.encode(out);
        sf3.encode(out);
        sf4.encode(out);
        sf5.encode(out);
        sf6.encode(out);
        what_if_kit.encode(out);
        alpha_motions.encode(out);
        alpha_buttons.encode(out);
        alpha_previous_buttons.encode(out);
        punch_taps.encode(out);
        punch_tap_window.encode(out);
        pair_held.encode(out);
        pair_released.encode(out);
        repeated_kick.encode(out);
        held_windup_frames.encode(out);
        gen_crane.encode(out);
        command_throw_damage.encode(out);
        sagat_charge.encode(out);
        charged_tiger_blow.encode(out);
        death_mark.encode(out);
        dizzy_frames.encode(out);
        active_alpha_slot.encode(out);
        active_alpha_super_level.encode(out);
        guard_power.encode(out);
        move_hits.encode(out);
        juggle_count.encode(out);
        st_ryu_air_reaction.encode(out);
        attack_reached_active.encode(out);
        tour.encode(out);
        evil_ryu_kit.encode(out);
        kessen.encode(out);
        stun.encode(out);
    }
}

impl EraFighterState {
    /// A fresh state for `fighter`.
    pub(crate) fn for_roster_fighter(fighter: Option<RosterFighter>) -> Self {
        EraFighterState {
            fighter: fighter.and_then(RosterFighter::tournament),
            bonus: fighter.and_then(RosterFighter::bonus),
            ..EraFighterState::default()
        }
    }

    /// The roster fighter he is: one of the twelve, or a bonus challenger.
    pub fn roster_fighter(&self) -> Option<RosterFighter> {
        self.fighter.map(RosterFighter::Tournament).or(self.bonus.map(RosterFighter::Bonus))
    }

    /// A native command catch has reserved its slam damage. Ordinary
    /// throws leave this false; the slam consumes the reserved damage.
    pub fn command_throw_pending(&self) -> bool {
        self.command_throw_damage != 0
    }

    /// The style the style card picked. It differs from `style` only for
    /// `SF KESSEN`, whose moves are the fighter's Super Turbo ones.
    pub fn pick(&self) -> StylePick {
        match self.kessen {
            Some(kessen) => StylePick {
                family: EraFamily::Kessen,
                revision: Revision::Kessen,
                loadout: kessen.loadout,
                ..self.style
            },
            None => self.style,
        }
    }

    /// `None` for a fighter in any other style.
    pub fn versatile_stocks(&self) -> Option<u8> {
        self.kessen.map(|kessen| kessen.versatile)
    }

    /// Whether the style card picked `SF KESSEN` for him.
    pub fn is_kessen(&self) -> bool {
        self.kessen.is_some()
    }

    /// The stun he has built (KS17): it empties when its timer runs out,
    /// and a full total dizzies him.
    pub fn stun(&self) -> u8 {
        self.stun.points
    }

    /// The stun that dizzies him now: it rises with each dizzy this match.
    pub fn stun_limit(&self) -> u8 {
        self.stun.limit()
    }

    /// Dizzy: he cannot act until it ends or he is hit.
    pub fn is_dizzy(&self) -> bool {
        self.dizzy_frames != 0
    }

    /// The most Super meter its gauge holds.
    pub(crate) fn super_capacity(&self) -> u8 {
        self.super_capacity
    }

    fn kessen_ration(&self) -> Option<crate::era::KessenRation> {
        self.kessen.and_then(|kessen| kessen.loadout.kessen_ration())
    }

    /// What the Super Turbo super costs: the whole one-stock gauge in
    /// Super Turbo, one stock of a longer gauge in `SF KESSEN`.
    fn st_super_cost(&self) -> u8 {
        if self.kessen.is_some() && !self.unified_gauge { STOCK_AT } else { self.super_capacity }
    }

    /// The Versatile loadout builds Super meter at half the rate; the odd
    /// point is kept for the next gain.
    pub(super) fn kessen_slow_gain(&mut self, gain: u8) -> u8 {
        match &mut self.kessen {
            // A Unified Gauge is not his Super meter and builds as usual.
            Some(kessen) if kessen.loadout == Loadout::Versatile && !self.unified_gauge => {
                let total = gain.saturating_add(kessen.slow_gain_remainder);
                kessen.slow_gain_remainder = total % 2;
                total / 2
            }
            _ => gain,
        }
    }

    pub fn gauge(&self) -> Option<EraGauge> {
        self.gauge_with_trigger_timer(true)
    }

    pub(crate) fn team_gauge(&self) -> Option<EraGauge> {
        self.gauge_with_trigger_timer(false)
    }

    fn gauge_with_trigger_timer(&self, show_trigger_timer: bool) -> Option<EraGauge> {
        if self.super_capacity == 0 {
            return None;
        }
        if let Some(gauge) = self.sf3_gauge() {
            return Some(gauge);
        }
        let mut main = GaugeRow::stock(
            self.super_capacity / STOCK_AT,
            self.super_meter / STOCK_AT,
            Fill::of(u16::from(self.super_meter % STOCK_AT), u16::from(STOCK_AT)),
        );
        if let EvilRyuKit::EvilAlpha2 { custom_left: left @ 1.. } = self.evil_ryu_kit {
            let timer = GaugeRow::bar(Fill::of(left, u16::from(self.super_capacity) * 2), Fill::FULL)
                .with_state(GaugeState::Draining);
            return Some(EraGauge::two(timer, main));
        }
        if let (Some(ration), Some(held)) = (self.kessen_ration(), self.versatile_stocks()) {
            // Unified Gauge replaces the Super meter only; the stocks stay his.
            return Some(EraGauge::two(main, GaugeRow::stock(ration.cap, held, Fill::EMPTY)));
        }
        if !self.unified_gauge {
            if self.custom_frames != 0 {
                main = main.with_state(GaugeState::Draining);
            }
            if self.is_sf6() {
                return Some(EraGauge::two(self.sf6.row(), main));
            }
            if self.is_sf4() {
                return Some(EraGauge::two(main, self.sf4.revenge_row()));
            }
            if let Some(v_gauge) = self.sf5.gauge_row(show_trigger_timer) {
                return Some(EraGauge::two(main, v_gauge));
            }
        }
        Some(if let Some(guard) = self.guard_power().filter(|_| !self.unified_gauge) {
            EraGauge::two(main, guard.gauge_row())
        } else {
            EraGauge::one(main)
        })
    }

    pub fn guard_power(&self) -> Option<GuardPower> {
        (self.guard_power.maximum != 0).then_some(self.guard_power)
    }

    pub(crate) fn is_sf2(&self) -> bool {
        self.max_sub_hp != 0
            && self.style.family == EraFamily::Sf2
            && matches!(
                self.fighter,
                Some(TournamentFighter::Ryu | TournamentFighter::Ken | TournamentFighter::Sagat)
            )
    }

    pub(crate) fn is_alpha(&self) -> bool {
        self.max_sub_hp != 0
            && self.style.family == EraFamily::SfZ
            && self.fighter.is_some_and(|fighter| self.what_if || !crate::era::what_if_sfz(fighter))
    }

    pub(crate) fn evil_ryu_alpha2(&self) -> bool {
        matches!(self.evil_ryu_kit, EvilRyuKit::EvilAlpha2 { .. })
    }

    fn evil_ryu_alpha3(&self) -> bool {
        matches!(self.evil_ryu_kit, EvilRyuKit::EvilAlpha3A | EvilRyuKit::EvilAlpha3V | EvilRyuKit::EvilAlpha3X)
    }

    pub(crate) fn is_evil_ryu_sf4(&self) -> bool {
        matches!(self.evil_ryu_kit, EvilRyuKit::EvilSf4 { .. })
    }

    pub(crate) fn is_kage(&self) -> bool {
        matches!(self.evil_ryu_kit, EvilRyuKit::Kage { .. })
    }

    /// Evil Ryu's SF4 or Kage's SFV Zugaihasatsu is the move in `slot`
    /// (BC8, #34): an overhead that cancels into nothing.
    pub(crate) fn zugaihasatsu_active(&self, slot: u8) -> bool {
        slot == ZUGAIHASATSU && (self.is_evil_ryu_sf4() || self.is_kage()) && self.alpha_move_active(slot)
    }

    /// The hitstun and blockstun of the Satsui command normals (BC8, #34),
    /// set so that their published frame advantage holds: FAT's USF4 Evil
    /// Ryu Zugaihasatsu (+4 on hit, -6 on block, from its second hit) and
    /// SFV Kage Zugaihasatsu (+1, -7). Their stun (dizzy) values, 50 + 50
    /// and 100, have no gauge to go to in these kits.
    pub(crate) fn authored_stun(&self, slot: u8) -> Option<crate::combo::Stun> {
        if let Some(stun) = self.sf6_authored_stun(slot) {
            return Some(stun);
        }
        if !self.zugaihasatsu_active(slot) {
            return None;
        }
        Some(if self.is_kage() { SATSUI_KAGE_ZUGAI_STUN } else { SATSUI_SF4_ZUGAI_STUN })
    }

    pub(crate) fn is_evil_ryu_sf6(&self) -> bool {
        self.evil_ryu_kit == EvilRyuKit::EvilSf6
    }

    pub fn custom_combo_active(&self) -> bool {
        self.custom_frames != 0
            || matches!(self.evil_ryu_kit, EvilRyuKit::EvilAlpha2 { custom_left: 1.. })
    }

    fn clear_custom_combo(&mut self) {
        self.custom_frames = 0;
        if let EvilRyuKit::EvilAlpha2 { custom_left } = &mut self.evil_ryu_kit {
            *custom_left = 0;
        }
    }

    pub(crate) fn trail_color(&self) -> Option<u32> {
        if self.custom_combo_active() {
            Some(0xff426cfe)
        } else if let Some(color) = self.what_if_trail() {
            Some(color)
        } else if self.sf4_dash_trail() {
            Some(0xffded8c5)
        } else if self.sf5_afterimages() {
            Some(0xfff4f4f4)
        } else if self.sf6_evil_ryu_ashura(self.active_alpha_slot) {
            Some(0xffb48edf)
        } else if self.sf6_trail() {
            Some(0xff59d97d)
        } else {
            None
        }
    }

    pub(crate) fn custom_combo_available(&self) -> bool {
        self.is_alpha() && self.super_capacity != 0
            && (self.evil_ryu_alpha2()
                || (self.style.revision == Revision::Sfz3 && self.style.loadout == Loadout::VIsm))
    }

    pub(crate) fn family_move_progress(&self, slot: u8) -> (u8, u8) {
        let what_if = self.what_if_progress(slot);
        if what_if != (0, 0) {
            return what_if;
        }
        match self.style.family {
            EraFamily::Sf2 | EraFamily::Sf3 => self.sf3_progress(slot),
            EraFamily::Sf4 => self.sf4_progress(slot),
            EraFamily::Sf5 => self.sf5_progress(slot),
            EraFamily::Sf6 => self.sf6_progress(slot),
            _ => (0, 0),
        }
    }

    pub(crate) fn family_moves(&self) -> Vec<crate::moves::MoveEntry> {
        let mut moves = match self.style.family {
            EraFamily::Sf2 => self.sf2_air_tatsumaki_entry().into_iter().collect(),
            EraFamily::Sf3 => self.sf3_active_moves(),
            EraFamily::Sf4 => self.sf4_active_moves(),
            EraFamily::Sf5 => self.sf5_active_moves(),
            EraFamily::Sf6 => self.sf6_active_moves(),
            _ => Vec::new(),
        };
        if self.what_if_active() {
            moves.retain(|entry| entry.kind == MoveKind::System);
            moves.extend(self.what_if_moves());
        }
        moves
    }

    pub(crate) fn fighter_tint(&self) -> Option<sf_video::compositor::PaletteTint> {
        if let Some(tint) = self.what_if_tint() {
            return Some(tint);
        }
        match self.style.family {
            EraFamily::Sf3 => self.sf3_tint(),
            EraFamily::Sf4 => self.sf4_tint().map(|(color, strength)| sf_video::compositor::PaletteTint { color, strength }),
            EraFamily::Sf5 => self.sf5_tint(),
            EraFamily::Sf6 => self.sf6_tint(),
            _ => None,
        }
    }

    pub(crate) fn what_if_active(&self) -> bool {
        self.what_if
    }

    /// Mark the style a what-if one, as a fight does for a style the
    /// fighter never had: for unit tests that build a state by hand.
    #[cfg(test)]
    pub(crate) fn set_what_if(&mut self, on: bool) {
        self.what_if = on;
    }

    pub(crate) fn uses_family_bank(&self) -> bool {
        self.what_if_active()
            || self.sf2_air_tatsumaki_available()
            || matches!(self.style.family, EraFamily::Sf3 | EraFamily::Sf4 | EraFamily::Sf5 | EraFamily::Sf6)
    }

    pub(crate) fn is_alpha_x_ism(&self) -> bool {
        self.is_alpha() && self.style.revision == Revision::Sfz3 && self.style.loadout == Loadout::XIsm
    }

    pub(crate) fn gen_stance(&self) -> Stance {
        if self.gen_crane { Stance::Crane } else { Stance::Mantis }
    }

    /// Gen is in his Crane stance (read by fight tests, SC16 `#208`).
    pub fn in_crane(&self) -> bool {
        self.gen_crane
    }

    fn alpha_roster(&self) -> &'static [AlphaMove] {
        if !self.is_alpha() {
            return &[];
        }
        match self.fighter {
            Some(TournamentFighter::Ryu) if self.evil_ryu_kit != EvilRyuKit::Standard => EVIL_RYU_ALPHA_MOVES,
            Some(TournamentFighter::Ryu) => RYU_ALPHA_SUPERS,
            Some(TournamentFighter::Ken) => KEN_ALPHA_SUPERS,
            Some(TournamentFighter::Sagat) => alpha_moves::SAGAT,
            Some(TournamentFighter::Adon) => alpha_moves::ADON,
            Some(TournamentFighter::Birdie) => alpha_moves::BIRDIE,
            Some(TournamentFighter::Eagle) => alpha_moves::EAGLE,
            Some(TournamentFighter::Gen) => alpha_moves::GEN,
            _ => &[],
        }
    }

    pub(crate) fn alpha_moves(&self) -> impl Iterator<Item = AlphaMove> + '_ {
        self.alpha_roster().iter().copied().filter(|entry| entry.available(self, true))
    }

    pub(crate) fn replaces_special(&self, slot: u8) -> bool {
        (self.is_kage() && matches!(slot, 0x19..=0x1b))
            || self.alpha_roster().iter().any(|entry| entry.kind == MoveKind::Special && entry.slot == slot)
            || (self.is_alpha() && match self.fighter {
                Some(TournamentFighter::Eagle) => slot == 0x1b,
                Some(TournamentFighter::Gen) => slot == 0x19,
                _ => false,
            })
    }

    /// The era move playing (a Super Art may play under another move's id),
    /// or none.
    pub(crate) fn active_era_slot(&self) -> Option<u8> {
        Some(self.active_alpha_slot).filter(|&slot| slot != 0)
    }

    pub(crate) fn alpha_move_active(&self, slot: u8) -> bool {
        self.active_alpha_slot == slot && slot != 0
    }

    pub(crate) fn alpha_move_airborne(&self, slot: u8) -> bool {
        self.alpha_move_active(slot) && self.alpha_roster().iter().any(|entry| entry.slot == slot && entry.airborne)
    }

    pub(crate) fn alpha_move_overhead(&self, slot: u8) -> bool {
        self.alpha_move_active(slot) && self.alpha_roster().iter().any(|entry| entry.slot == slot && entry.overhead)
    }

    fn track_alpha_buttons(&mut self) {
        self.punch_tap_window = self.punch_tap_window.saturating_sub(1);
        if self.punch_tap_window == 0 {
            self.punch_taps = 0;
        }
        if (self.alpha_buttons & !self.alpha_previous_buttons & PUNCH_MASK) != 0 {
            self.punch_taps = self.punch_taps.saturating_add(1);
            self.punch_tap_window = 18;
        }
        let held_pair = (self.alpha_buttons & PUNCH_MASK).count_ones() >= 2
            || (self.alpha_buttons & KICK_MASK).count_ones() >= 2;
        self.pair_released = !held_pair && self.pair_held as usize >= CHARGE_FRAMES;
        self.pair_held = if held_pair { self.pair_held.saturating_add(1) } else { 0 };
        if self.fighter == Some(TournamentFighter::Gen) && self.alpha_move_active(0x1b) {
            self.repeated_kick |= self.alpha_buttons & !self.alpha_previous_buttons & KICK_MASK != 0;
        }
    }

    fn alpha_button_fires(&self, button: ButtonClass, strength: [u8; 2]) -> bool {
        use ButtonClass::*;
        let new_buttons = self.alpha_buttons & !self.alpha_previous_buttons;
        match button {
            Punch | Kick | Either => strength[usize::from(button.kick())] != 0
                || (button == Either && strength[1] != 0),
            MashPunch => self.punch_taps >= 4 && new_buttons & PUNCH_MASK != 0,
            TriplePunch => self.alpha_buttons & PUNCH_MASK == PUNCH_MASK && new_buttons & PUNCH_MASK != 0,
            TripleKick => self.alpha_buttons & KICK_MASK == KICK_MASK && new_buttons & KICK_MASK != 0,
            ReleasePair => self.pair_released,
            MediumPunch | MediumKick => button.held(new_buttons),
            _ => false,
        }
    }

    fn alpha_super_cost(&self, level: u8) -> Option<u8> {
        if self.super_capacity == 0 || !(1..=3).contains(&level) {
            return None;
        }
        if self.is_alpha_x_ism() {
            (level == 3).then_some(self.super_capacity)
        } else {
            Some(level * STOCK_AT)
        }
    }

    pub(crate) fn alpha_super_level(&self, move_id: u8) -> u8 {
        if move_id == self.active_alpha_slot {
            self.active_alpha_super_level
        } else {
            0
        }
    }

    pub(crate) fn alpha_move_progress(&self, move_id: u8) -> (u8, u8) {
        self.alpha_roster().iter().enumerate()
            .find(|(_, entry)| entry.slot == move_id && entry.available(self, true))
            .map_or((0, 0), |(index, entry)| {
                let tracker = self.alpha_motions[index];
                let jump = u8::from(entry.input.motion.first() == Some(&Dir::Jump)
                    && tracker.position != 0);
                (tracker.position + jump, tracker.remaining)
            })
    }

    fn st_new(&self) -> bool {
        self.is_sf2()
            && self.style.revision == Revision::St
            && self.style.loadout == Loadout::Standard
    }

    pub(crate) fn set_gauge_mode(&mut self, mode: GaugeMode) {
        self.unified_gauge = mode == GaugeMode::Unified;
        self.sf3_set_gauge_mode(mode);
        self.sf5.configure(self.style, self.fighter, mode);
        self.sf6.configure(mode == GaugeMode::EraDefault && self.is_sf6());
        self.super_capacity = match mode {
            GaugeMode::EraDefault if self.kessen.is_some() => {
                self.kessen_ration().map_or(0, |ration| ration.super_stocks * STOCK_AT)
            }
            GaugeMode::EraDefault if self.st_new() || (self.what_if_active() && self.style.revision == Revision::St) => STOCK_AT,
            GaugeMode::EraDefault if self.is_alpha() => match self.style.loadout {
                // One 48-point stock is exactly half of the V-ISM gauge.
                Loadout::VIsm => 2 * STOCK_AT,
                Loadout::XIsm => STOCK_AT,
                _ => 3 * STOCK_AT,
            },
            GaugeMode::EraDefault if self.is_sf3() => self.sf3_capacity().unwrap_or_default(),
            GaugeMode::EraDefault if self.is_sf4() => 4 * STOCK_AT,
            GaugeMode::EraDefault if sf5::available(self.style, self.fighter) || self.is_sf6() => 3 * STOCK_AT,
            GaugeMode::Unified if self.max_sub_hp != 0 => 3 * STOCK_AT,
            _ => 0,
        };
        self.super_meter = self.super_meter.min(self.super_capacity);
        if let Some(kessen) = self.kessen.as_mut().filter(|_| mode == GaugeMode::NoGauges) {
            // No Gauges removes both meters (ADR-0027): he holds no stocks.
            kessen.versatile = 0;
        }
        if mode == GaugeMode::NoGauges
            || !self.is_alpha()
            || self.style.revision != Revision::Sfz3
            || !matches!(self.style.loadout, Loadout::AIsm | Loadout::VIsm | Loadout::XIsm)
        {
            self.guard_power = GuardPower::default();
        } else if self.guard_power.maximum == 0 {
            self.guard_power = GuardPower::full(self.style.loadout);
        }
        if self.super_capacity == 0 {
            self.alpha_counter_motion = MotionTracker::default();
            self.clear_custom_combo();
        }
    }

    pub(crate) fn alpha_counter_enabled(&self) -> bool {
        self.is_alpha() && self.super_capacity != 0 && self.style.loadout != Loadout::XIsm
    }

    fn alpha_counter_ready(&self) -> bool {
        if !self.alpha_counter_enabled()
            || (self.evil_ryu_alpha2() && self.custom_combo_active())
            || self.guard_power.crush_left != 0
            || self.super_meter < self.meter_cost(STOCK_AT)
        {
            return false;
        }
        if self.evil_ryu_alpha3() {
            let held = self.alpha_buttons;
            let fresh = held & !self.alpha_previous_buttons;
            self.guard_power.maximum >= 2 * ALPHA_COUNTER_GUARD_COST
                && self.guard_power.remaining > ALPHA_COUNTER_GUARD_COST
                && [0x09, 0x12, 0x24].into_iter().any(|pair| held & pair == pair && fresh & pair != 0)
        } else {
            self.alpha_counter_motion.ready(ALPHA_COUNTER_MOTION)
        }
    }

    pub(crate) fn set_super_meter(&mut self, value: Option<u8>) {
        self.super_meter = value
            .unwrap_or(self.super_capacity)
            .min(self.super_capacity);
    }

    fn apply_satsui_surge(&mut self, previous: Self) {
        if self.super_capacity == 0 {
            return;
        }
        if self.unified_gauge {
            self.set_super_meter(Some(self.super_meter.saturating_add(STOCK_AT)));
        } else if self.is_sf4() {
            let half_ultra = sf4::REVENGE_MAX / 2;
            self.sf4.revenge = (previous.sf4.revenge + half_ultra).min(sf4::REVENGE_MAX);
        } else if self.style.family == EraFamily::Sf5 {
            self.sf5.apply_satsui_surge(previous.sf5);
        } else if !self.is_sf6() {
            let stock = self.sf3_stock_cost().unwrap_or(STOCK_AT);
            self.set_super_meter(Some(self.super_meter.saturating_add(stock)));
        }
        // SF6's native round setup already fills all six Drive stocks.
    }

    pub(crate) fn super_ready(&self) -> bool {
        self.super_stock_full() && if self.st_ken() {
            self.st_ken_shoryureppa_motion() && self.super_motion.remaining >= 2
        } else {
            self.super_motion.completed(DOUBLE_QUARTER_CIRCLE)
        }
    }

    fn st_ken(&self) -> bool {
        self.fighter == Some(TournamentFighter::Ken) && self.style.revision == Revision::St
    }

    pub(crate) fn st_new_ken_kicks(&self) -> bool {
        self.st_ken() && self.style.loadout == Loadout::Standard
    }

    pub(crate) fn st_ken_kick_command(&self) -> Option<(u8, u8)> {
        if !self.st_new_ken_kicks() {
            return None;
        }
        let pressed = self.alpha_buttons & !self.alpha_previous_buttons & KICK_MASK;
        let released = self.alpha_previous_buttons & !self.alpha_buttons & KICK_MASK;
        let edges = if pressed == 0 { released } else { pressed };
        if edges == 0 {
            return None;
        }
        let strength = (edges >> 3).trailing_zeros() as u8 + 1;
        self.st_ken_kick_motions.iter().zip(st_ken_kicks::MOTIONS).find_map(|(tracker, (slot, motion))| {
            (tracker.completed(motion) && tracker.remaining >= 2).then_some((slot, strength))
        })
    }

    pub(crate) fn st_ken_kick_progress(&self, motion: &[Dir]) -> (u8, u8) {
        st_ken_kicks::MOTIONS.iter().position(|(_, pattern)| *pattern == motion)
            .map(|i| self.st_ken_kick_motions[i])
            .map_or((0, 0), |tracker| (tracker.position, tracker.remaining))
    }

    pub(crate) fn st_ken_heel_requested(&self) -> bool {
        self.st_ken_heel_requested
    }

    fn st_ken_shoryureppa_motion(&self) -> bool {
        self.st_ken() && self.super_motion.completed(SHORT_DOUBLE_QUARTER_CIRCLE)
    }

    pub(crate) fn st_ken_shoryureppa_fallback(&self) -> bool {
        self.st_ken_shoryureppa_motion()
            && (self.style.loadout == Loadout::Old || self.super_motion.remaining == 1)
            && (self.super_motion.previous == Dir::DownForward.bits()
                || self.super_motion.previous == Dir::Forward.bits())
    }

    pub(crate) fn super_stock_full(&self) -> bool {
        let cost = self.meter_cost(self.st_super_cost());
        self.st_new() && self.super_capacity > 0 && if self.st_sagat() && !self.unified_gauge {
            self.super_meter == cost
        } else {
            self.super_meter >= cost
        }
    }

    pub(crate) fn st_sagat_genocide_strength(&self, kick: bool) -> Option<u8> {
        if !self.st_sagat() || !self.super_stock_full()
            || !self.super_motion.completed(SHORT_DOUBLE_QUARTER_CIRCLE)
            || kick != self.st_sagat_genocide_kick_tick()
        {
            return None;
        }
        let (mask, shift) = if kick { (KICK_MASK, 3) } else { (PUNCH_MASK, 0) };
        let pressed = self.alpha_buttons & !self.alpha_previous_buttons & mask;
        let released = self.alpha_previous_buttons & !self.alpha_buttons & mask;
        let edges = (if pressed == 0 { released } else { pressed }) >> shift;
        (edges != 0).then(|| edges.trailing_zeros() as u8 + 1)
    }

    fn st_sagat_genocide_kick_tick(&self) -> bool {
        self.super_motion.remaining == ST_SAGAT_GENOCIDE_FINISH_WINDOW
    }

    pub(crate) fn st_sagat_genocide_progress(&self, kick: bool) -> (u8, u8) {
        let (stage, remaining) = self.command_progress(true);
        if !self.super_motion.completed(SHORT_DOUBLE_QUARTER_CIRCLE) {
            return (stage, remaining);
        }
        match (kick, self.st_sagat_genocide_kick_tick()) {
            (true, true) => (stage, 1),
            (true, false) => (0, 0),
            (false, true) => (stage, remaining),
            (false, false) => (stage + 1, remaining),
        }
    }

    pub(crate) fn st_sagat_genocide_fallback(&self) -> bool {
        self.st_sagat()
            && self.super_motion.completed(SHORT_DOUBLE_QUARTER_CIRCLE)
            && [Dir::Forward, Dir::DownForward].iter().any(|dir| self.super_motion.previous == dir.bits())
            && (self.style.loadout == Loadout::Old || !self.super_stock_full()
                || self.super_motion.remaining == ST_SAGAT_GENOCIDE_FINISH_WINDOW)
    }

    /// Whether the super now playing has already taken its stock.
    pub(crate) fn super_paid(&self) -> bool {
        self.kessen.is_some_and(|kessen| kessen.super_paid)
    }

    /// The super has ended: the next one pays again.
    pub(crate) fn super_ended(&mut self) {
        if let Some(kessen) = &mut self.kessen {
            kessen.super_paid = false;
        }
    }

    fn spend_super_stock(&mut self) {
        if let Some(kessen) = &mut self.kessen {
            kessen.super_paid = true;
        }
        self.super_meter -= self.meter_cost(self.st_super_cost());
        self.super_motion = MotionTracker::default();
    }

    pub(crate) fn command_progress(&self, super_move: bool) -> (u8, u8) {
        let tracker = if super_move {
            self.super_motion
        } else {
            self.extra_motion
        };
        (tracker.position, tracker.remaining)
    }

    pub(crate) fn alpha_counter_progress(&self) -> (u8, u8) {
        (self.alpha_counter_motion.position, self.alpha_counter_motion.remaining)
    }

    pub(crate) fn extra_ready(&self) -> bool {
        self.fighter == Some(TournamentFighter::Ryu)
            && matches!(self.style.revision, Revision::Super | Revision::St)
            && self.extra_motion.completed(HALF_CIRCLE)
    }

    pub(crate) fn st_sagat(&self) -> bool {
        self.style.revision == Revision::St && self.fighter == Some(TournamentFighter::Sagat)
    }

    pub(crate) fn tiger_knee_ready(&self, strength: u8) -> bool {
        if self.st_sagat() {
            self.extra_motion.st_tiger_knee_ready(strength)
        } else {
            self.extra_motion.completed(TIGER_KNEE)
        }
    }

    pub(crate) fn move_hit_limit(&self, move_id: u8) -> u8 {
        if let Some(limit) = self.sf3_hit_limit(move_id) {
            return limit;
        }
        let alpha_level = self.alpha_super_level(move_id);
        if alpha_level != 0 {
            return alpha_super_hit_limit(alpha_level);
        }
        if self.fighter == Some(TournamentFighter::Gen) && move_id == 0x1b && self.alpha_move_active(move_id) {
            return 8;
        }
        if self.is_evil_ryu_sf4() && self.zugaihasatsu_active(move_id) {
            return 2;
        }
        match (self.fighter, move_id) {
            (Some(TournamentFighter::Ken | TournamentFighter::Sagat), SF2_SUPER) => 3,
            (Some(TournamentFighter::Ken), 0x19)
                if matches!(
                    self.style.revision,
                    Revision::Ce | Revision::Hf | Revision::St
                ) =>
            {
                2
            }
            (Some(TournamentFighter::Sagat), SF2_EXTRA_SPECIAL) => 2,
            _ => 1,
        }
    }

    fn health_points(&self) -> u8 {
        (u32::from(self.sub_hp) * 48).div_ceil(u32::from(self.max_sub_hp)) as u8
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EraCombatState {
    pub(crate) selections: [StylePick; 2],
    /// Authoritative fight-side state exposed in saved snapshots.
    pub fighters: [EraFighterState; 3],
    arcade_step: Option<u16>,
    pub(crate) freeze: u8,
    pub(crate) super_events: [Option<TournamentFighter>; 3],
    pub(crate) alpha_super_events: [Option<&'static str>; 3],
    pub(crate) alpha_counter_events: [bool; 3],
    pub(crate) guard_crush_events: [bool; 3],
    pub(crate) style_callouts: [Option<CalloutKind>; 3],
    pub(crate) gauge_drive_spends: [bool; 3],
    pub(crate) gauge_v_trigger_spends: [bool; 3],
    pub(crate) guard_contacts: [bool; 2],
    pub(crate) player_parry_contacts: u8,
    pub(crate) move_effects: crate::fight_reader::MoveEffectCues,
    pub(crate) pending_slam_dust: [bool; 2],
    /// Whether a side's intro has thrown its cape this round (BC9, #35).
    pub(crate) cape_thrown: [bool; 2],
    pub(crate) signature_projectiles: [Option<sf_video::move_effects::signature::ProjectileKind>; PROJECTILE_SLOTS],
    pub(crate) projectile_sparks: [Option<sf_video::move_effects::signature::ImpactKind>; PROJECTILE_SLOTS],
    projectiles: [EraProjectileState; PROJECTILE_SLOTS],
    /// Birdie's Break Time leftovers on the floor (#279).
    pub(crate) floor: [Option<crate::fighter::floor::FloorObject>; crate::fighter::floor::FLOOR_SLOTS],
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EraProjectileState {
    pub move_id: u8,
    pub hits_remaining: u8,
    pub crimson: bool,
    pub alpha_super_level: u8,
    pub family_hits: u8,
    pub unblockable: bool,
    pub sf4_scale: u8,
    pub(crate) modern_scaled: bool,
    pub(crate) st_ryu_red: Option<StRyuRedHadoken>,
    pub(crate) st_standard_hadoken: Option<StStandardHadoken>,
    pub(crate) st_tiger_shot: Option<StTigerShot>,
    pub(crate) st_ryu_shinku_age: Option<u8>,
    hit_wait: u8,
    clash_wait: u8,
}

crate::canonical::canonical_struct!(EraProjectileState, "EraProjectileState.v9", {
    move_id, hits_remaining, crimson, alpha_super_level, family_hits, unblockable, sf4_scale, modern_scaled,
    st_ryu_red, st_standard_hadoken, st_tiger_shot, st_ryu_shinku_age, hit_wait, clash_wait,
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StStandardHadoken {
    pub fighter: TournamentFighter,
    pub strength: u8,
    pub age: u8,
}

crate::canonical::canonical_struct!(StStandardHadoken, "StStandardHadoken.v1", { fighter, strength, age });

impl StStandardHadoken {
    pub(crate) fn speed(self) -> u16 {
        u16::from(self.strength) + 2
    }

    pub(crate) fn ken_damage(self, blocked: bool) -> Option<u16> {
        if self.fighter != TournamentFighter::Ken {
            return None;
        }
        // World 940223 at full life, on the sampled 104-pixel contact.
        let hp = if blocked { 4 } else { [16, 17, 19][usize::from(self.strength - 1)] };
        Some((hp * FULL_SUB_HP + 72) / 144)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StTigerShot {
    pub(crate) strength: u8,
    pub(crate) low: bool,
    pub(crate) age: u8,
}

crate::canonical::canonical_struct!(StTigerShot, "StTigerShot.v1", { strength, low, age });

impl StTigerShot {
    pub(crate) fn speed(self) -> u16 {
        1 + 2 * u16::from(self.strength)
    }

    pub(crate) fn height(self) -> u16 {
        if self.low { 38 } else { 78 }
    }

    pub(crate) fn damage(self, blocked: bool) -> u16 {
        let index = usize::from(self.strength.saturating_sub(1).min(2));
        let hp = match (self.low, blocked) {
            (false, false) => [16, 17, 19][index],
            (true, false) => [15, 16, 17][index],
            (false, true) => 4,
            (true, true) => [3, 4, 4][index],
        };
        (hp * FULL_SUB_HP + 72) / 144
    }
}

/// Strength and flight age are fixed to the projectile, including when
/// Ryu recovers, moves away or switches sides before the hit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct StRyuRedHadoken {
    pub(crate) strength: u8,
    pub(crate) age: u8,
}

crate::canonical::canonical_struct!(StRyuRedHadoken, "StRyuRedHadoken.v1", { strength, age });

impl EraProjectileState {
    pub(crate) fn hit_limit(self) -> u8 {
        if self.family_hits != 0 {
            self.family_hits
        } else if self.alpha_super_level != 0 {
            alpha_super_hit_limit(self.alpha_super_level)
        } else if self.crimson && self.st_ryu_red.is_none() {
            3
        } else if self.move_id == SF2_SUPER {
            5
        } else {
            1
        }
    }
}

/// The round's max Sub-HP for `fighter` in a style of `family`, before the
/// modes' and playtests' own (Dramatic Battle's carried health, World
/// Tour's gauntlet, Kage, the Evil Ryu profiles). Evil Ryu, from his own
/// slot, has the 864 his profiles have (BC3a, #338); the other bonus
/// challengers the standard.
pub(crate) fn era_max_sub_hp(family: EraFamily, fighter: Option<RosterFighter>) -> u16 {
    use TournamentFighter::{Adon, Birdie, Geki, Gen, Mike, Sagat};
    match (family, fighter) {
        // Evil Ryu (BC3b, #339): the full 960 in the SF1 style, where he
        // takes 1.10 times the damage instead; 864 in every other.
        (EraFamily::Sf1987, Some(RosterFighter::Bonus(BonusChallenger::EvilRyu))) => FULL_SUB_HP,
        (_, Some(RosterFighter::Bonus(BonusChallenger::EvilRyu))) => 864,
        (EraFamily::Sf3 | EraFamily::Sf4 | EraFamily::Sf5 | EraFamily::Sf6, Some(RosterFighter::Tournament(fighter))) => {
            match fighter {
                Gen => 864,
                Adon | Geki => 912,
                Sagat | Mike | Birdie => 1008,
                _ => FULL_SUB_HP,
            }
        }
        _ => FULL_SUB_HP,
    }
}

pub(crate) fn projectile_index(slot: u16) -> Option<usize> {
    let offset = usize::from(slot.checked_sub(0x100)?);
    let index = offset / 0x40;
    (offset % 0x40 == 0 && index < PROJECTILE_SLOTS).then_some(index)
}

impl crate::canonical::Canonical for EraCombatState {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        let Self {
            selections,
            fighters,
            arcade_step,
            freeze,
            super_events: _,
            alpha_super_events: _,
            alpha_counter_events: _,
            guard_crush_events: _,
            style_callouts: _,
            gauge_drive_spends: _,
            gauge_v_trigger_spends: _,
            guard_contacts: _,
            player_parry_contacts: _,
            move_effects: _,
            pending_slam_dust: _,
            cape_thrown: _,
            signature_projectiles: _,
            projectile_sparks: _,
            projectiles,
            floor,
        } = self;
        out.tag("EraCombatState.v3");
        selections.encode(out);
        fighters.encode(out);
        arcade_step.encode(out);
        freeze.encode(out);
        projectiles.encode(out);
        floor.encode(out);
    }
}

impl Bus<'_> {
    pub(crate) fn era_player_slots(&self) -> [Option<u32>; 3] {
        if self.dramatic_rules().is_some() {
            return crate::fighter::DRAMATIC_PLAYERS.map(Some);
        }
        let mode = self.rb(GAME_MODE);
        [Some(player_struct(Side::P1, mode)), Some(player_struct(Side::P2, mode)), None]
    }

    fn era_shared_gauge(&self, index: usize) -> Option<usize> {
        use crate::dramatic::LifebarMode;

        (matches!(index, 0 | 2)
            && self.dramatic_rules().is_some_and(|rules| rules.lifebar == LifebarMode::Shared))
            .then(|| 2 - index)
    }

    pub(crate) fn era_gauge_mode(&self, index: usize) -> GaugeMode {
        if self.era_shared_gauge(index).is_some()
            && self.dramatic_rules().is_some_and(|rules| {
                rules.styles[0].family() != rules.styles[2].family()
            })
        {
            GaugeMode::Unified
        } else {
            self.era_rules.gauge_mode
        }
    }

    /// Keep both views of the shared gauge current before the next fighter
    /// acts. Temporary move effects and motion history stay fighter-local.
    fn era_share_gauge(&mut self, index: usize) {
        if self.era_shared_gauge(index).is_none() {
            return;
        }
        let [ally1, _, ally2] = &mut self.toggle_state.era.fighters;
        let (source, target) = if index == 0 { (ally1, ally2) } else { (ally2, ally1) };
        target.super_meter = source.super_meter;
        if !source.unified_gauge {
            target.sf4.revenge = source.sf4.revenge;
            target.sf5.share_meter(source.sf5);
            target.sf6.share_meter(source.sf6);
        }
    }

    pub(crate) fn era_begin_round(&mut self) {
        use TournamentFighter::Ryu;

        if !self.era_rules.enabled || self.rb(0xff8003) == 0 {
            return;
        }
        let arcade = self.roster.mode == PlayMode::Arcade;
        let dramatic = self.dramatic_rules();
        let tour = self.world_tour_rules();
        let state = self.toggle_state.era;
        let awakening = self.toggle_state.satsui_awakening;
        let step = arcade.then(|| u16::from(self.rb(0xffc003)) * 2 + u16::from(self.rb(0xffc004)));
        let new_match = step != state.arcade_step;
        self.toggle_state.era.arcade_step = step;
        self.toggle_state.era.freeze = 0;
        self.toggle_state.era.pending_slam_dust = [false; 2];
        self.toggle_state.era.super_events = [None; 3];
        self.toggle_state.era.alpha_super_events = [None; 3];
        self.toggle_state.era.alpha_counter_events = [false; 3];
        self.toggle_state.era.guard_crush_events = [false; 3];
        self.toggle_state.era.style_callouts = [None; 3];
        self.toggle_state.era.gauge_drive_spends = [false; 3];
        self.toggle_state.era.gauge_v_trigger_spends = [false; 3];
        self.toggle_state.era.projectiles = [EraProjectileState::default(); PROJECTILE_SLOTS];
        self.toggle_state.era.floor = Default::default();
        for (index, ps) in self.era_player_slots().into_iter().enumerate() {
            let Some(ps) = ps else { continue };
            // A bonus challenger's table at his own slot names him (BC3a,
            // #338); he is none of the twelve.
            let roster = RosterFighter::from_move_table(self.rl(ps + 0x12));
            let fighter = roster.and_then(RosterFighter::tournament);
            let pick = if index == 0 && tour.is_some() {
                state.selections[0]
            } else if let Some(rules) = dramatic {
                crate::dramatic::DramaticRules::style_pick(rules.styles[index])
            } else if arcade {
                let pick = state.selections[0];
                if ps == CPU_STRUCT {
                    fighter.map_or_else(StylePick::default, |opponent| {
                        pick.arcade_opponent(
                            opponent,
                            self.roster.what_if_styles,
                            usize::from(step.unwrap_or(0)),
                        )
                    })
                } else {
                    pick
                }
            } else {
                state.selections[index]
            };
            // SF KESSEN plays the fighter's Super Turbo moves (ADR-0027).
            let style = pick.moveset();
            let previous = state.fighters[index];
            let carried = !new_match && previous.pick() == pick && previous.roster_fighter() == roster;
            let kessen = pick.loadout.kessen_ration().map(|ration| {
                let round = self.rb(crate::tasks::ROUND_NO).saturating_add(1);
                let held = previous.kessen.filter(|_| carried).map_or(0, |kessen| kessen.versatile);
                KessenState {
                    loadout: pick.loadout,
                    versatile: ration.at_round(if carried { round } else { 1 }, held),
                    slow_gain_remainder: 0,
                    super_paid: false,
                }
            });
            let awakened = awakening.filter(|form| form.side.fighter_struct() == ps);
            let profile = awakened.map(|form| form.profile)
                .or_else(|| self.evil_ryu_playtest.filter(|_| ps == crate::fighter::P1_STRUCT))
                .filter(|_| dramatic.is_none() && fighter == Some(Ryu));
            let kage = style.revision == Revision::Sf5Ce && matches!(
                (profile, style.loadout),
                (Some(EvilRyuPlaytest::Kage), Loadout::Skill1Trigger1)
                    | (Some(EvilRyuPlaytest::KageII), Loadout::Skill2Trigger2)
            );
            let hp = if dramatic.is_some() {
                self.toggle_state.dramatic.health[index]
            } else if index == 0 && tour.is_some_and(|rules| matches!(rules.mission, crate::world_tour::native::MissionKind::SurvivalGauntlet { .. })) {
                FULL_SUB_HP
            } else if kage {
                // Champion Edition Kage has 925 of the standard 1000 vitality.
                FULL_SUB_HP * 37 / 40
            } else if profile.is_some() {
                864
            } else {
                era_max_sub_hp(style.family, roster)
            };
            let mut next = EraFighterState {
                style,
                what_if: fighter.is_some_and(|fighter| {
                    !matches!(style.family, EraFamily::Sf1987 | EraFamily::Sf1Plus)
                        && !crate::era::revisions(fighter, style.family).contains(&style.revision)
                }),
                sub_hp: hp,
                max_sub_hp: hp,
                evil_ryu_kit: match (profile, style.revision, style.loadout) {
                    _ if kage => EvilRyuKit::Kage { v: sf5::KageVState::default() },
                    (Some(EvilRyuPlaytest::Sf6), Revision::Sf6, Loadout::Standard) => EvilRyuKit::EvilSf6,
                    (Some(EvilRyuPlaytest::Alpha2), Revision::Sfz2, _) => EvilRyuKit::EvilAlpha2 { custom_left: 0 },
                    (Some(EvilRyuPlaytest::Alpha3A), Revision::Sfz3, Loadout::AIsm) => EvilRyuKit::EvilAlpha3A,
                    (Some(EvilRyuPlaytest::Alpha3V), Revision::Sfz3, Loadout::VIsm) => EvilRyuKit::EvilAlpha3V,
                    (Some(EvilRyuPlaytest::Alpha3X), Revision::Sfz3, Loadout::XIsm) => EvilRyuKit::EvilAlpha3X,
                    (Some(EvilRyuPlaytest::Ae2012 | EvilRyuPlaytest::Ae2012Ultra2), Revision::Ae2012, Loadout::Ultra1 | Loadout::Ultra2)
                    | (Some(EvilRyuPlaytest::Usf4), Revision::Usf4, Loadout::Ultra1 | Loadout::Ultra2 | Loadout::UltraDouble) => {
                        EvilRyuKit::EvilSf4 { metsu_charge: None }
                    }
                    _ => EvilRyuKit::Standard,
                },
                // Evil Ryu has no SF KESSEN kit yet: an awakened Ryu drops the meters.
                kessen: kessen.filter(|_| profile.is_none()),
                // A new round empties the stun; the match's dizzies still
                // raise the limit.
                stun: if carried { previous.stun.next_round() } else { stun::StunState::default() },
                ..EraFighterState::for_roster_fighter(roster)
            };
            next.set_gauge_mode(self.era_gauge_mode(index));
            if index == 0 {
                next.tour.perk = tour.and_then(|rules| rules.bonuses).and_then(|bonuses| bonuses.perk);
            }
            if index == 2 && self.era_shared_gauge(index).is_some() {
                next.super_capacity = self.toggle_state.era.fighters[0].super_capacity;
            }
            next.super_meter = if self.era_rules.fill_meters {
                next.super_capacity
            } else if carried {
                previous.super_meter.min(next.super_capacity)
            } else {
                0
            };
            next.world_tour_start_meter();
            if let Some(form) = awakened.filter(|form| form.surge_pending && profile.is_some()) {
                next.apply_satsui_surge(previous);
                self.toggle_state.satsui_awakening = Some(crate::config::SatsuiAwakening {
                    surge_pending: false,
                    ..form
                });
            }
            self.toggle_state.era.fighters[index] = next;
        }
        self.era_share_gauge(0);
    }

    pub(crate) fn era_reconfigure(&mut self, was_enabled: bool) {
        for (index, ps) in self.era_player_slots().into_iter().enumerate() {
            let Some(ps) = ps else { continue };
            let mode = self.era_gauge_mode(index);
            let native_points = u16::from(self.rb(ps + 7)) * 4 + u16::from(self.rb(ps + 6));
            let fighter = &mut self.toggle_state.era.fighters[index];
            if !self.era_rules.enabled {
                fighter.set_gauge_mode(GaugeMode::NoGauges);
                fighter.super_motion = MotionTracker::default();
                fighter.extra_motion = MotionTracker::default();
                fighter.st_ken_kick_motions.fill(MotionTracker::default());
            } else {
                if !was_enabled && fighter.max_sub_hp != 0 {
                    fighter.sub_hp = (native_points * SUB_HP_PER_POINT).min(fighter.max_sub_hp);
                }
                fighter.set_gauge_mode(mode);
            }
        }
        if self.era_shared_gauge(0).is_some() {
            let [ally1, _, ally2] = &mut self.toggle_state.era.fighters;
            ally2.super_capacity = ally1.super_capacity;
            self.era_share_gauge(0);
        }
        if !self.era_rules.enabled {
            let era = &mut self.toggle_state.era;
            era.freeze = 0;
            era.super_events = [None; 3];
            era.alpha_super_events = [None; 3];
            era.alpha_counter_events = [false; 3];
            era.guard_crush_events = [false; 3];
            era.style_callouts = [None; 3];
            era.gauge_drive_spends = [false; 3];
            era.gauge_v_trigger_spends = [false; 3];
            era.projectiles = [EraProjectileState::default(); PROJECTILE_SLOTS];
            era.floor = Default::default();
        }
    }

    pub(crate) fn era_side(&self, ps: u32) -> Option<usize> {
        if !self.era_rules.enabled {
            return None;
        }
        self.era_player_slots().into_iter().position(|slot| slot == Some(ps))
            .filter(|&index| self.toggle_state.era.fighters[index].max_sub_hp != 0)
    }

    pub(crate) fn era_state(&self, ps: u32) -> Option<&EraFighterState> {
        self.toggle_state.era.fighters.get(self.era_side(ps)?)
    }

    pub(crate) fn era_buttons(&self, ps: u32) -> (u8, u8) {
        self.era_state(ps).map_or((0, 0), |state| {
            (state.alpha_buttons, state.alpha_buttons & !state.alpha_previous_buttons)
        })
    }

    /// Stage only the selected command and its button, then let the regular
    /// era dispatcher enforce meter, stance, and move-specific requirements.
    /// A shortcut that cannot fire must not leave a completed manual motion.
    pub(crate) fn try_modern_era_shortcut(
        &mut self, ps: u32, entity: u16, entry: crate::moves::MoveEntry,
        strength: u8, canceling: bool,
    ) -> bool {
        use crate::moves::Recognizer;

        let Some(side) = self.era_side(ps) else { return false };
        let original = self.toggle_state.era.fighters[side];
        let buttons = crate::control::shortcut_buttons(entry.input.button, strength);
        let mut motion = MotionTracker::shortcut(entry.input.motion);
        let state = &mut self.toggle_state.era.fighters[side];
        state.alpha_buttons = buttons;
        state.alpha_previous_buttons = 0;

        let staged = match entry.recognizer {
            Recognizer::EraMotion { super_move } => {
                if super_move {
                    if state.st_sagat() {
                        motion.position = SHORT_DOUBLE_QUARTER_CIRCLE.len() as u8;
                        motion.remaining = ST_SAGAT_GENOCIDE_FINISH_WINDOW - u8::from(!entry.input.button.kick());
                    }
                    state.super_motion = motion;
                } else {
                    if let Some(index) = st_ken_kicks::MOTIONS.iter().position(|(slot, motion)| {
                        *slot == entry.produces && *motion == entry.input.motion
                    }).filter(|_| state.st_new_ken_kicks()) {
                        motion.remaining = st_ken_kicks::FINISH_WINDOW;
                        state.st_ken_kick_motions[index] = motion;
                    } else {
                        if state.st_sagat() && entry.input.motion == ST_TIGER_KNEE {
                            motion.remaining = ST_TIGER_KNEE_FINISH_WINDOW;
                        }
                        state.extra_motion = motion;
                    }
                }
                true
            }
            Recognizer::Tracker(crate::moves::Tracker1987::Shoryuken) if entry.produces == SF2_EXTRA_SPECIAL => true,
            Recognizer::AlphaMove => {
                if let Some((index, _)) = state.alpha_roster().iter().enumerate().find(|(_, command)| {
                    command.slot == entry.produces && command.input == entry.input && command.available(state, false)
                }) {
                    state.alpha_motions = [MotionTracker::default(); ALPHA_MOTION_SLOTS];
                    state.alpha_motions[index] = motion;
                    if entry.input.button == ButtonClass::MashPunch {
                        state.punch_taps = 4;
                    }
                    true
                } else {
                    false
                }
            }
            Recognizer::FamilyMove if state.what_if_active() => state.modern_what_if(entry, motion),
            Recognizer::FamilyMove => match state.style.family {
                EraFamily::Sf3 => state.modern_sf3(entry, motion),
                EraFamily::Sf4 => state.modern_sf4(entry, motion),
                EraFamily::Sf5 => state.modern_sf5(entry, motion),
                EraFamily::Sf6 => state.modern_sf6(entry, motion),
                _ => false,
            },
            _ => false,
        };
        if !staged {
            *state = original;
            return false;
        }
        let started = self.dispatch_modern_era_shortcut(ps, entity, entry, strength, canceling);
        let state = &mut self.toggle_state.era.fighters[side];
        if started {
            state.alpha_buttons = original.alpha_buttons;
            state.alpha_previous_buttons = original.alpha_previous_buttons;
        } else {
            *state = original;
        }
        started
    }

    pub(crate) fn sf2_state(&self, ps: u32) -> Option<&EraFighterState> {
        let state = &self.toggle_state.era.fighters[self.era_side(ps)?];
        state.is_sf2().then_some(state)
    }

    pub(crate) fn alpha_state(&self, ps: u32) -> Option<&EraFighterState> {
        let state = &self.toggle_state.era.fighters[self.era_side(ps)?];
        state.is_alpha().then_some(state)
    }

    pub(crate) fn chosen_era(&self, ps: u32) -> Option<EraFamily> {
        Some(
            self.toggle_state.era.fighters[self.era_side(ps)?]
                .style
                .family,
        )
    }

    pub(crate) fn era_offense_flag(&self, ps: u32, configured: bool) -> bool {
        match self.chosen_era(ps) {
            Some(EraFamily::Sf1987) => false,
            Some(EraFamily::Sf1Plus) | None => configured,
            Some(_) => true,
        }
    }

    pub(crate) fn era_projectile(&self, slot: u16) -> EraProjectileState {
        projectile_index(slot).map_or_else(EraProjectileState::default, |index| {
            self.toggle_state.era.projectiles[index]
        })
    }

    fn era_projectile_mut(&mut self, slot: u16) -> Option<&mut EraProjectileState> {
        Some(&mut self.toggle_state.era.projectiles[projectile_index(slot)?])
    }

    pub(crate) fn era_clear_projectile(&mut self, slot: u16) {
        if let Some(index) = projectile_index(slot) {
            self.toggle_state.era.projectiles[index] = EraProjectileState::default();
            self.toggle_state.era.signature_projectiles[index] = None;
            self.toggle_state.era.projectile_sparks[index] = None;
        }
    }

    pub(crate) fn era_mark_attack_active(&mut self, ps: u32) {
        if let Some(side) = self.era_side(ps) {
            self.toggle_state.era.fighters[side].attack_reached_active = true;
        }
    }

    pub(crate) fn era_spawn_projectile(&mut self, slot: u16, ps: u32, move_id: u8, strength: u8) {
        self.era_mark_attack_active(ps);
        self.era_clear_projectile(slot);
        if let Some(index) = projectile_index(slot) {
            let kind = self.signature_projectile_kind(ps, move_id);
            self.toggle_state.era.signature_projectiles[index] = kind;
            self.toggle_state.era.projectile_sparks[index] = self.projectile_hit_spark(ps, move_id, strength);
        }
        let modern_scaled = self.modern_scaled_move(ps);
        let Some(era) = self.era_state(ps).filter(|state| modern_scaled || state.is_sf2() || state.is_alpha() || state.uses_family_bank()) else {
            if modern_scaled {
                if let Some(projectile) = self.era_projectile_mut(slot) {
                    projectile.modern_scaled = true;
                }
            }
            return;
        };
        let alpha_super_level = era.alpha_super_level(move_id);
        let sf3 = era.sf3_projectile(move_id);
        let family_hits = sf3.as_ref().map(|projectile| projectile.hits)
            .or_else(|| era.sf6_evil_ryu_projectile_hits(move_id))
            .or_else(|| era.what_if_others_projectile_hits(move_id))
            .or_else(|| era.what_if_projectile_hits(move_id))
            .unwrap_or_else(|| {
                if !era.alpha_move_active(move_id) {
                    return 0;
                }
                match (era.style.family, era.fighter, move_id) {
                    (EraFamily::Sf6, _, 0x24) => 2,
                    (EraFamily::Sf6, _, 0x29) => 4,
                    (EraFamily::Sf5, Some(TournamentFighter::Ryu | TournamentFighter::Ken | TournamentFighter::Sagat),
                        sf5::EX_FORWARD | sf5::EX_LOW_SHOT) => 2,
                    _ => 0,
                }
            });
        let sf4_scale = era.sf4_projectile_scale(move_id);
        let crimson = era.is_sf2() && era.fighter == Some(TournamentFighter::Ryu) && move_id == SF2_EXTRA_SPECIAL;
        let st_ryu_red = (crimson && era.style.revision == Revision::St
            && matches!(era.style.loadout, Loadout::Standard | Loadout::Old)
            && self.evil_ryu_profile(ps).is_none())
            .then_some(StRyuRedHadoken { strength, age: 0 });
        let st_standard_hadoken = era.fighter.filter(|fighter| move_id == 0x1a
            && era.style.revision == Revision::St
            && matches!((fighter, strength), (TournamentFighter::Ryu, 1) | (TournamentFighter::Ken, 1..=3))
            && matches!(era.style.loadout, Loadout::Standard | Loadout::Old)
            && self.evil_ryu_profile(ps).is_none())
            .map(|fighter| StStandardHadoken { fighter, strength, age: 0 });
        let st_ryu_shinku_age = (move_id == SF2_SUPER && era.fighter == Some(TournamentFighter::Ryu)
            && era.st_new() && self.evil_ryu_profile(ps).is_none()).then_some(0);
        let st_tiger_shot = (era.st_sagat()
            && matches!(move_id, 0x1a | 0x1b))
            .then_some(StTigerShot { strength, low: move_id == 0x1b, age: 0 });
        if let Some(state) = self.era_projectile_mut(slot) {
            *state = EraProjectileState {
                move_id,
                crimson,
                alpha_super_level,
                family_hits,
                sf4_scale,
                modern_scaled,
                st_ryu_red,
                st_standard_hadoken,
                st_tiger_shot,
                st_ryu_shinku_age,
                unblockable: sf3.is_some_and(|projectile| projectile.unblockable),
                ..EraProjectileState::default()
            };
            state.hits_remaining = state.hit_limit();
        }
    }

    pub(crate) fn era_projectile_hit(&mut self, slot: u16) -> bool {
        self.record_signature_projectile_contact(slot);
        let Some(state) = self.era_projectile_mut(slot) else {
            return true;
        };
        if state.hits_remaining == 0 {
            return true;
        }
        state.hits_remaining = state.hits_remaining.saturating_sub(1);
        state.hit_wait = if state.st_ryu_shinku_age.is_some() { 10 } else { 3 };
        state.hits_remaining == 0
    }

    pub(crate) fn era_projectile_can_hit(&self, slot: u16) -> bool {
        self.era_projectile(slot).hit_wait == 0
    }

    pub(crate) fn era_projectile_can_clash(&self, slot: u16) -> bool {
        self.era_projectile(slot).clash_wait == 0
    }

    pub(crate) fn era_projectile_clash(&mut self, slot: u16) -> bool {
        let Some(state) = self.era_projectile_mut(slot) else {
            return true;
        };
        if state.hits_remaining == 0 {
            return true;
        }
        state.hits_remaining = state.hits_remaining.saturating_sub(1);
        state.clash_wait = 4;
        state.hits_remaining == 0
    }

    pub(crate) fn era_projectile_frame(&mut self, slot: u16) {
        if let Some(state) = self.era_projectile_mut(slot) {
            state.hit_wait = state.hit_wait.saturating_sub(1);
            state.clash_wait = state.clash_wait.saturating_sub(1);
        }
    }

    pub(crate) fn advance_st_ryu_red(&mut self, slot: u16) -> Option<StRyuRedHadoken> {
        let red = self.era_projectile_mut(slot)?.st_ryu_red.as_mut()?;
        red.age = red.age.saturating_add(1);
        Some(*red)
    }

    pub(crate) fn advance_st_standard_projectile(&mut self, slot: u16) {
        if let Some(projectile) = self.era_projectile_mut(slot) {
            if let Some(shot) = &mut projectile.st_standard_hadoken {
                shot.age = shot.age.saturating_add(1);
            }
            if let Some(shot) = &mut projectile.st_tiger_shot {
                shot.age = shot.age.saturating_add(1);
            }
        }
    }

    pub(crate) fn advance_st_ryu_shinku(&mut self, slot: u16) -> bool {
        let Some(projectile) = self.era_projectile_mut(slot) else { return true };
        let Some(age) = projectile.st_ryu_shinku_age.as_mut() else { return true };
        if projectile.hit_wait != 0 {
            return false;
        }
        *age = age.saturating_add(1);
        true
    }

    pub(crate) fn era_track_motion(&mut self, ps: u32, relative_direction: u8) {
        let Some(index) = self.era_side(ps) else {
            return;
        };
        // Sample the port's deterministic RNG. The CPS2 RNG has a different sequence.
        let random = self.rb(RNG_STATE);
        let state = &mut self.toggle_state.era.fighters[index];
        if state.is_alpha() {
            state.track_alpha_buttons();
            for (index, entry) in state.alpha_roster().iter().enumerate() {
                if entry.available(state, false) {
                    state.alpha_motions[index].step(relative_direction, entry.motion());
                }
            }
            return;
        }
        if !state.is_sf2() {
            return;
        }
        if state.st_new_ken_kicks() {
            for (tracker, (_, pattern)) in state.st_ken_kick_motions.iter_mut().zip(st_ken_kicks::MOTIONS) {
                tracker.step_st_ken_kick(relative_direction, pattern, random);
            }
        }
        let shinku = state.fighter == Some(TournamentFighter::Ryu) && state.st_new()
            && state.evil_ryu_kit == EvilRyuKit::Standard;
        let (motion, window) = if state.st_ken() {
            (SHORT_DOUBLE_QUARTER_CIRCLE, 12)
        } else {
            (DOUBLE_QUARTER_CIRCLE, if shinku { 11 } else { 6 })
        };
        if state.st_sagat() {
            state.super_motion.step_st_sagat_genocide(relative_direction, random);
            state.super_motion.previous = relative_direction;
        } else {
            state.super_motion.step_with_finish_window(relative_direction, motion, window);
        }
        match state.fighter {
            Some(TournamentFighter::Ryu) => {
                state.extra_motion.step(relative_direction, HALF_CIRCLE)
            }
            Some(TournamentFighter::Sagat) if state.st_sagat() => {
                state.extra_motion.step_st_tiger_knee(relative_direction, random)
            }
            Some(TournamentFighter::Sagat) => {
                state.extra_motion.step(relative_direction, TIGER_KNEE)
            }
            _ => {}
        }
    }

    pub(crate) fn era_spend_super(&mut self, ps: u32) {
        self.era_spend_super_with_freeze(ps, SUPER_FREEZE_FRAMES);
    }

    pub(crate) fn era_spend_super_with_freeze(&mut self, ps: u32, freeze: u8) {
        let Some(index) = self.era_side(ps) else {
            return;
        };
        let state = &mut self.toggle_state.era.fighters[index];
        state.spend_super_stock();
        self.toggle_state.era.freeze = freeze;
        self.toggle_state.era.super_events[index] = state.fighter;
        self.era_share_gauge(index);
    }

    pub(crate) fn era_consume_super_motion(&mut self, ps: u32) {
        if let Some(index) = self.era_side(ps) {
            self.toggle_state.era.fighters[index].super_motion = MotionTracker::default();
        }
    }

    pub(crate) fn try_spend_demon_super(&mut self, ps: u32) -> bool {
        let Some(index) = self.era_side(ps) else { return false };
        let profile = self.evil_ryu_profile(ps);
        let state = &mut self.toggle_state.era.fighters[index];
        match (profile, state.evil_ryu_kit) {
            (Some(EvilRyuPlaytest::UltraSf2), _) if state.super_stock_full() => state.spend_super_stock(),
            (Some(EvilRyuPlaytest::KageII), EvilRyuKit::Kage { .. }) => {
                if !state.sf5_spend_kage_demon() {
                    return false;
                }
                self.toggle_state.era.gauge_v_trigger_spends[index] = true;
                self.era_share_gauge(index);
                self.era_emit_callout(ps, CalloutKind::Super { name: "SHUN GOKU SATSU" });
            }
            (Some(EvilRyuPlaytest::Sf6), EvilRyuKit::EvilSf6) => {
                if !state.sf6_spend_evil_ryu_demon(self.era_rules.disable_comeback_scaling) {
                    return false;
                }
                self.era_share_gauge(index);
                self.toggle_state.era.freeze = SUPER_FREEZE_FRAMES;
                self.era_emit_callout(ps, CalloutKind::Super { name: "SHUN GOKU SATSU" });
            }
            (Some(playtest), EvilRyuKit::EvilSf4 { .. }) if playtest.is_sf4() => {
                let cost = state.sf4_super_cost();
                if state.super_meter < cost {
                    return false;
                }
                state.super_meter -= cost;
                state.sf4.reset_command_motions();
            }
            (Some(EvilRyuPlaytest::Alpha2), EvilRyuKit::EvilAlpha2 { custom_left: 0 })
            | (Some(EvilRyuPlaytest::Alpha3A), EvilRyuKit::EvilAlpha3A)
            | (Some(EvilRyuPlaytest::Alpha3X), EvilRyuKit::EvilAlpha3X) => {
                let Some(cost) = state.alpha_super_cost(3).filter(|&cost| state.super_meter >= cost) else {
                    return false;
                };
                state.super_meter -= cost;
                state.alpha_motions = [MotionTracker::default(); ALPHA_MOTION_SLOTS];
            }
            _ => return false,
        }
        true
    }

    pub(crate) fn era_read_buttons(&mut self, ps: u32, buttons: u8) {
        self.bison_read_buttons(ps, buttons);
        if let Some(side) = self.era_side(ps).filter(|&i| {
            let state = &self.toggle_state.era.fighters[i];
            state.is_alpha() || state.uses_family_bank() || state.st_sagat() || state.st_new_ken_kicks()
        }) {
            let state = &mut self.toggle_state.era.fighters[side];
            state.alpha_buttons = buttons;
            state.sf4_keep_metsu_hold(buttons);
            state.sf5_keep_senha_hold(buttons);
        }
    }

    pub(crate) fn era_finish_input(&mut self, ps: u32) {
        if let Some(side) = self.era_side(ps) {
            let state = &mut self.toggle_state.era.fighters[side];
            state.alpha_previous_buttons = state.alpha_buttons;
        }
    }

    pub(crate) fn era_consume_st_ken_kick(&mut self, ps: u32, slot: u8) {
        if let Some(side) = self.era_side(ps) {
            let state = &mut self.toggle_state.era.fighters[side];
            for (tracker, (move_id, _)) in state.st_ken_kick_motions.iter_mut().zip(st_ken_kicks::MOTIONS) {
                if move_id == slot {
                    *tracker = MotionTracker::default();
                }
            }
        }
    }

    pub(crate) fn era_sample_st_ken_heel(&mut self, ps: u32) {
        if let Some(side) = self.era_side(ps) {
            let state = &mut self.toggle_state.era.fighters[side];
            state.st_ken_heel_requested = state.alpha_buttons & KICK_MASK != 0;
        }
    }

    pub(crate) fn era_alpha_command(
        &self, ps: u32, strength: [u8; 2], airborne: bool, normal: bool,
    ) -> Option<(AlphaMove, u8, u8)> {
        let state = self.alpha_state(ps)?;
        let alpha2_custom = state.evil_ryu_alpha2() && state.custom_combo_active();
        state.alpha_roster().iter().enumerate().find_map(|(index, entry)| {
            let tracker = state.alpha_motions[index];
            let direction_ready = if entry.kind == MoveKind::Normal {
                !normal && tracker.previous == Dir::Forward.bits()
            } else {
                tracker.ready(entry.motion())
            };
            if (alpha2_custom && entry.kind == MoveKind::Super)
                || !entry.available(state, false) || entry.airborne != airborne
                || (self.world_tour_trial(crate::world_tour::native::RuleModifier::PureFootsies) && entry.kind != MoveKind::Normal)
                || (normal && entry.input.button != ButtonClass::MashPunch)
                || !state.alpha_button_fires(entry.input.button, strength) || !direction_ready
            {
                return None;
            }
            let requested = if entry.input.button == ButtonClass::Either {
                strength.into_iter().max()?
            } else {
                strength[usize::from(entry.input.button.kick())]
            }.max(1);
            Some((*entry, entry.level(state, requested)?, requested))
        })
    }

    pub(crate) fn era_begin_alpha2_feint(&mut self, ps: u32) {
        let feint = AlphaMove::special(
            crate::data_bank::EVIL_RYU_ALPHA2_FAKE_HADOKEN,
            "HADO NO KAMAE",
            &[Dir::Down, Dir::DownForward, Dir::Forward],
            ButtonClass::DirectionOnly,
        );
        self.era_begin_alpha_move(ps, feint, 0);
    }

    pub(crate) fn era_begin_alpha_move(&mut self, ps: u32, entry: AlphaMove, level: u8) {
        let Some(index) = self.era_side(ps) else { return };
        let state = &mut self.toggle_state.era.fighters[index];
        state.alpha_motions = [MotionTracker::default(); ALPHA_MOTION_SLOTS];
        state.active_alpha_slot = entry.slot;
        state.active_alpha_super_level = level;
        state.punch_taps = 0;
        state.repeated_kick = false;
        state.held_windup_frames = 0;
        state.move_hits = 0;
        if state.fighter == Some(TournamentFighter::Sagat) {
            if entry.slot == 0x2f {
                state.sagat_charge = true;
            } else if entry.slot == SF2_EXTRA_SPECIAL {
                state.charged_tiger_blow = std::mem::take(&mut state.sagat_charge);
            }
        }
        if let Some(stance) = entry.switch_to {
            state.gen_crane = stance == Stance::Crane;
        }
        if level != 0 {
            let cost = state.meter_cost(state.alpha_super_cost(level).expect("recognized Alpha Super"));
            state.super_meter -= cost;
            self.toggle_state.era.freeze = SUPER_FREEZE_FRAMES;
            self.toggle_state.era.alpha_super_events[index] = Some(entry.name);
            self.era_share_gauge(index);
        }
    }

    pub(crate) fn era_emit_callout(&mut self, ps: u32, kind: CalloutKind) {
        if let Some(side) = self.era_side(ps) {
            self.toggle_state.era.style_callouts[side] = Some(kind);
        }
    }

    pub(crate) fn era_begin_custom_combo(&mut self, ps: u32) -> bool {
        let Some(side) = self.era_side(ps) else { return false };
        let unified = self.era_gauge_mode(side) == GaugeMode::Unified;
        let state = &mut self.toggle_state.era.fighters[side];
        let minimum = state.meter_cost(if unified && !state.evil_ryu_alpha2() { 2 * STOCK_AT } else { STOCK_AT });
        if !state.custom_combo_available() || state.custom_combo_active() || state.super_meter < minimum {
            return false;
        }
        if let EvilRyuKit::EvilAlpha2 { custom_left } = &mut state.evil_ryu_kit {
            // Convert the whole charge using the engine's two frames per point.
            *custom_left = u16::from(std::mem::take(&mut state.super_meter)) * 2;
        } else {
            let points = if unified {
                state.super_meter -= minimum;
                minimum
            } else {
                state.super_meter
            };
            state.custom_frames = points * 2;
        }
        state.alpha_motions = [MotionTracker::default(); ALPHA_MOTION_SLOTS];
        self.era_stage_banked_move(ps, crate::data_bank::ALPHA_COUNTER_SLOT, 0, None);
        self.toggle_state.era.freeze = 8;
        self.era_emit_callout(ps, CalloutKind::CustomCombo);
        self.era_share_gauge(side);
        true
    }

    pub(crate) fn era_stage_banked_move(&mut self, ps: u32, slot: u8, level: u8, super_name: Option<&'static str>) {
        let Some(side) = self.era_side(ps) else { return };
        let state = &mut self.toggle_state.era.fighters[side];
        state.active_alpha_slot = slot;
        state.active_alpha_super_level = level;
        state.move_hits = 0;
        state.held_windup_frames = 0;
        if let Some(name) = super_name {
            self.toggle_state.era.freeze = SUPER_FREEZE_FRAMES;
            self.toggle_state.era.alpha_super_events[side] = Some(name);
        }
    }

    pub(crate) fn era_clear_alpha_move(&mut self, ps: u32, next_move: u8) {
        if let Some(side) = self.era_side(ps) {
            let state = &mut self.toggle_state.era.fighters[side];
            if state.active_alpha_slot != next_move {
                state.active_alpha_slot = 0;
                state.active_alpha_super_level = 0;
                state.charged_tiger_blow = false;
            }
        }
    }

    pub(crate) fn era_hold_punch(&mut self, ps: u32, limit: u8) -> bool {
        let Some(side) = self.era_side(ps) else { return false };
        let state = &mut self.toggle_state.era.fighters[side];
        if state.held_windup_frames >= limit || state.alpha_buttons & PUNCH_MASK == 0 {
            return false;
        }
        state.held_windup_frames += 1;
        true
    }

    pub(crate) fn era_take_repeated_kick(&mut self, ps: u32) -> bool {
        self.era_side(ps).is_some_and(|side| {
            std::mem::take(&mut self.toggle_state.era.fighters[side].repeated_kick)
        })
    }

    pub(crate) fn era_dizzy(&self, ps: u32) -> bool {
        self.era_side(ps).is_some_and(|side| self.toggle_state.era.fighters[side].dizzy_frames != 0)
    }

    pub(crate) fn era_alpha_damage_effects(&mut self, owner: u32, target: u32, move_id: u8, level: u8) {
        let Some(target) = self.era_side(target) else { return };
        let mode = self.era_gauge_mode(target);
        let source = self.era_side(owner).filter(|_| {
            move_id == 0x2a && matches!(level, 1..=3)
                && self.alpha_state(owner).is_some_and(|state| state.fighter == Some(TournamentFighter::Gen))
        });
        let states = &mut self.toggle_state.era.fighters;
        states[target].dizzy_frames = 0;
        if states[target].custom_combo_active() {
            states[target].clear_custom_combo();
            if mode != GaugeMode::Unified {
                states[target].super_meter = 0;
            }
        }
        // A clean hit on a marking fighter breaks every mark they own.
        // Other Gen fighters may have live marks in a Dramatic match.
        for state in states.iter_mut() {
            if state.death_mark.is_some_and(|mark| usize::from(mark.source) == target) {
                state.death_mark = None;
            }
        }
        if let Some(source) = source {
            states[target].death_mark = Some(DeathMark { source: source as u8, frames: 240 - 60 * level });
        }
        self.era_share_gauge(target);
    }

    pub(crate) fn era_track_alpha_counter(&mut self, ps: u32, relative_direction: u8) {
        if let Some(index) = self.era_side(ps) {
            let state = &mut self.toggle_state.era.fighters[index];
            if state.alpha_counter_enabled() && !state.evil_ryu_alpha3() {
                state.alpha_counter_motion.step(relative_direction, ALPHA_COUNTER_MOTION);
            }
        }
    }

    pub(crate) fn era_reset_alpha_counter(&mut self, ps: u32) {
        if let Some(index) = self.era_side(ps) {
            self.toggle_state.era.fighters[index].alpha_counter_motion = MotionTracker::default();
        }
    }

    pub(crate) fn era_alpha_counter_ready(&self, ps: u32) -> bool {
        self.alpha_state(ps).is_some_and(EraFighterState::alpha_counter_ready)
    }

    pub(crate) fn era_guard_crushed(&self, ps: u32) -> bool {
        self.era_side(ps).is_some_and(|index| self.toggle_state.era.fighters[index].guard_power.crush_left != 0)
    }

    pub(crate) fn era_guard_contact(&mut self, ps: u32, pressure: u8) -> bool {
        let Some(index) = self.era_side(ps) else { return false };
        let pressure = if self.world_tour_perk(ps, crate::world_tour::native::Perk::GuardMaster) {
            pressure.div_ceil(2)
        } else {
            pressure
        };
        let era = &mut self.toggle_state.era;
        let fighter = &mut era.fighters[index];
        if fighter.sub_hp == 0 || !fighter.guard_power.block(fighter.style.loadout, pressure) {
            return false;
        }
        fighter.alpha_counter_motion = MotionTracker::default();
        era.guard_crush_events[index] = true;
        true
    }

    pub(crate) fn era_spend_alpha_counter(&mut self, ps: u32) -> bool {
        let Some(index) = self.era_side(ps) else { return false };
        let state = &mut self.toggle_state.era.fighters[index];
        if !state.alpha_counter_ready() {
            return false;
        }
        state.super_meter -= state.meter_cost(STOCK_AT);
        if state.evil_ryu_alpha3() {
            state.guard_power.maximum -= ALPHA_COUNTER_GUARD_COST;
            state.guard_power.remaining -= ALPHA_COUNTER_GUARD_COST;
        }
        state.alpha_counter_motion = MotionTracker::default();
        self.toggle_state.era.alpha_counter_events[index] = true;
        self.era_share_gauge(index);
        true
    }

    pub(crate) fn era_use_extra_motion(&mut self, ps: u32) {
        if let Some(index) = self.era_side(ps) {
            self.toggle_state.era.fighters[index].extra_motion = MotionTracker::default();
        }
    }

    pub(crate) fn era_frozen(&self) -> bool {
        self.era_rules.enabled && self.toggle_state.era.freeze != 0
    }

    pub(crate) fn era_freeze_tick(&mut self) -> bool {
        if !self.era_frozen() {
            return self.sf5_slow_tick();
        }
        if !self.era_rules.disable_freeze_input_lockout {
            self.clear_frozen_attack_inputs();
        }
        self.toggle_state.era.freeze -= 1;
        true
    }

    pub(crate) fn era_meter_gain(&mut self, ps: u32, gain: u8) {
        if let Some(index) = self.era_side(ps) {
            let state = &mut self.toggle_state.era.fighters[index];
            if !state.custom_combo_active() {
                state.award_super_meter(gain);
                self.era_share_gauge(index);
            }
        }
    }

    pub(crate) fn era_damage(&mut self, ps: u32, damage: u16, preserve_one: bool) -> bool {
        let Some(index) = self.era_side(ps) else {
            return false;
        };
        if self.dramatic_rules().is_some() {
            let hp = self.toggle_state.dramatic.health[index];
            if hp != 0 {
                self.dramatic_set_health(ps, hp.saturating_sub(damage).max(u16::from(preserve_one)));
            }
            return true;
        }
        // Evil Ryu takes 1.10 times the damage in the SF1 style (BC3b, #339).
        let glass_cannon = self.on_evil_ryu_table(ps)
            && self.toggle_state.era.fighters[index].style.family == EraFamily::Sf1987;
        let damage = if glass_cannon { ((u32::from(damage) * 11 + 5) / 10).min(u32::from(u16::MAX)) as u16 } else { damage };
        let fighter = &mut self.toggle_state.era.fighters[index];
        if fighter.sub_hp != 0 {
            fighter.sub_hp = fighter
                .sub_hp
                .saturating_sub(damage)
                .max(u16::from(preserve_one));
        }
        self.era_sync_health(ps, index);
        true
    }

    pub(crate) fn era_refill_health(&mut self, ps: u32) {
        if let Some(index) = self.era_side(ps) {
            let fighter = &mut self.toggle_state.era.fighters[index];
            fighter.sub_hp = fighter.max_sub_hp;
        }
    }

    pub(crate) fn era_health(&self, ps: u32) -> Option<(u32, u32)> {
        let fighter = self.toggle_state.era.fighters[self.era_side(ps)?];
        Some((u32::from(fighter.sub_hp), u32::from(fighter.max_sub_hp)))
    }

    fn era_reconcile_health(&mut self, ps: u32, index: usize) {
        if self.dramatic_rules().is_some() {
            let hp = self.toggle_state.era.fighters[index].sub_hp;
            if hp != self.toggle_state.dramatic.health[index] {
                self.dramatic_set_health(ps, hp);
            }
        }
    }

    pub(crate) fn era_sync_frame(&mut self) {
        let dramatic = self.dramatic_rules().is_some();
        for ps in self.era_player_slots().into_iter().flatten() {
            if let Some(index) = self.era_side(ps) {
                let gauge_mode = self.era_gauge_mode(index);
                if dramatic {
                    let hp = self.toggle_state.dramatic.health[index];
                    self.toggle_state.era.fighters[index].sub_hp = hp;
                    if hp == 0 { continue; }
                }
                self.era_sf4_tick(ps);
                let tour_player = ps == crate::fighter::P1_STRUCT && self.world_tour_rules().is_some();
                if !dramatic && !tour_player {
                    self.era_sync_health(ps, index);
                }
                let entity = self.rw(ps + 0x10);
                let guarding = self.eb(entity, 9) & 0x20 != 0 || matches!(self.eb(entity, 0xa), 4 | 8);
                let ready = self.eb(entity, 9) & 0xc1 == 0 && self.eb(entity, 8) == 2;
                let neutral = ready && self.eb(entity, 0xa) == 1 && self.pad_directions(ps) == 0;
                self.world_tour_heal_neutral(ps, index, neutral);
                // Shared Drive recovers once per frame and a held parry
                // on either ally pauses that recovery.
                let drive_tick = self.era_shared_gauge(index).map_or(true, |partner| {
                    index == 0 && !self.toggle_state.era.fighters[partner].sf6.parrying()
                });
                let state = &mut self.toggle_state.era.fighters[index];
                state.sf3_tick();
                state.what_if_tick();
                state.sf6.tick(self.era_rules.fill_meters, ready, &mut state.sub_hp, state.max_sub_hp, drive_tick, &mut state.tour);
                state.sf5.tick(self.era_rules.fill_meters, ready, &mut state.sub_hp, state.max_sub_hp);
                if state.is_sf4() && self.era_rules.fill_meters && ready && state.super_capacity != 0 {
                    state.sf4.fill();
                }
                let was_custom = state.custom_combo_active();
                if let EvilRyuKit::EvilAlpha2 { custom_left } = &mut state.evil_ryu_kit {
                    *custom_left = custom_left.saturating_sub(1);
                } else {
                    state.custom_frames = state.custom_frames.saturating_sub(1);
                    if was_custom && state.custom_frames % 2 == 0 && gauge_mode != GaugeMode::Unified {
                        state.super_meter = state.super_meter.saturating_sub(1);
                    }
                }
                state.guard_power.tick(guarding);
                state.stun.tick();
                // A stun dizzy counts down only while he stands in it, so
                // the hit reaction that led to it does not use it up.
                if !state.stun.dizzied || ready {
                    state.dizzy_frames = state.dizzy_frames.saturating_sub(1);
                }
                if state.dizzy_frames == 0 {
                    state.stun.recovered();
                }
                if let Some(mark) = &mut state.death_mark {
                    mark.frames -= 1;
                    if mark.frames == 0 {
                        state.death_mark = None;
                        if state.sub_hp != 0 {
                            state.dizzy_frames = 60;
                        }
                    }
                }
                if self.eb(entity, 9) & 3 != 1 {
                    self.toggle_state.era.fighters[index].juggle_count = 0;
                    self.toggle_state.era.fighters[index].st_ryu_air_reaction = false;
                }
                if self.era_rules.fill_meters && !was_custom
                    && self.eb(entity, 9) & 0xc1 == 0
                    && self.eb(entity, 8) == 2
                {
                    let fighter = &mut self.toggle_state.era.fighters[index];
                    fighter.super_meter = fighter.super_capacity;
                }
                self.era_share_gauge(index);
                self.era_reconcile_health(ps, index);
                if !dramatic && tour_player {
                    self.era_sync_health(ps, index);
                }
            }
        }
    }

    fn era_sync_health(&mut self, ps: u32, index: usize) {
        let points = self.toggle_state.era.fighters[index].health_points();
        // Native life uses the remainder and cell count. The entity's +0x22
        // is a hitbox offset and the player's +0x22 holds score digits.
        let previous = u16::from(self.rb(ps + 7)) * 4 + u16::from(self.rb(ps + 6));
        if previous > u16::from(points) && previous <= 48 {
            self.drain_native_health(ps, previous as u8 - points);
        } else if previous != u16::from(points) {
            let cells = points.saturating_sub(1) / 4;
            let remainder = points - cells * 4;
            self.wb(ps + 6, remainder);
            self.wb(ps + 7, cells);
            self.draw_health(ps);
        }
    }
}

impl EraCombatState {
    /// Birdie's Break Time leftovers on the floor (#279), two slots a side.
    pub fn floor(&self) -> &[Option<crate::fighter::floor::FloorObject>; crate::fighter::floor::FLOOR_SLOTS] {
        &self.floor
    }

    /// Take every leftover off the floor.
    pub fn clear_floor(&mut self) {
        self.floor = Default::default();
    }

    pub fn projectiles(&self) -> &[EraProjectileState; PROJECTILE_SLOTS] {
        &self.projectiles
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn checksum(value: &impl crate::canonical::Canonical) -> u64 {
        let mut out = crate::canonical::CanonicalHasher::new();
        value.encode(&mut out);
        out.finish()
    }

    /// BC3a (#338): a tournament fighter's era state checksums as it did
    /// before the state could hold a roster fighter, so rollback checksums
    /// and replays of the twelve are unchanged. The values were taken before
    /// the widening (`c63c23f`).
    #[test]
    fn era_state_of_the_twelve_checksums_as_before_the_roster_widening() {
        let ryu = EraFighterState {
            style: StylePick::for_revision(Revision::St, Loadout::Standard),
            fighter: Some(TournamentFighter::Ryu),
            sub_hp: 864,
            max_sub_hp: FULL_SUB_HP,
            ..EraFighterState::default()
        };
        let nobody = EraFighterState::default();
        assert_eq!((checksum(&ryu), checksum(&nobody)), (1_536_543_542_727_663_784, 16_069_014_183_650_750_932));
    }

    /// BC3a (#338): the era state can hold a bonus challenger, who is no
    /// tournament fighter and checksums apart from no one and from the twelve.
    #[test]
    fn era_state_holds_a_roster_fighter() {
        use crate::roster::{BonusChallenger, RosterFighter};
        let ryu = EraFighterState { fighter: Some(TournamentFighter::Ryu), ..EraFighterState::default() };
        assert_eq!(ryu.roster_fighter(), Some(RosterFighter::Tournament(TournamentFighter::Ryu)));
        assert_eq!(EraFighterState::default().roster_fighter(), None);

        let evil = EraFighterState::for_roster_fighter(Some(BonusChallenger::EvilRyu.into()));
        assert_eq!(evil.roster_fighter(), Some(RosterFighter::Bonus(BonusChallenger::EvilRyu)));
        assert_eq!(evil.fighter, None, "a bonus challenger is none of the twelve");
        let bison = EraFighterState::for_roster_fighter(Some(BonusChallenger::Bison.into()));
        let sums = [checksum(&evil), checksum(&bison), checksum(&ryu), checksum(&EraFighterState::default())];
        for (i, a) in sums.iter().enumerate() {
            assert!(sums[i + 1..].iter().all(|b| a != b), "{sums:?}");
        }
        assert_eq!(EraFighterState::for_roster_fighter(Some(TournamentFighter::Ryu.into())), ryu);
    }

    /// BC3a (#338): the round's max Sub-HP comes from the roster fighter.
    /// The twelve keep their values in every family; Evil Ryu has the 864
    /// his playtests and the Satsui Awakening give him; the other bonus
    /// challengers have the standard 960 until their styles say otherwise.
    #[test]
    fn max_sub_hp_is_chosen_by_roster_fighter() {
        use crate::roster::{BonusChallenger, RosterFighter};
        use TournamentFighter::*;
        let modern = [EraFamily::Sf3, EraFamily::Sf4, EraFamily::Sf5, EraFamily::Sf6];
        for family in [EraFamily::Sf1987, EraFamily::Sf1Plus, EraFamily::Sf2, EraFamily::SfZ, EraFamily::Kessen].into_iter().chain(modern) {
            for fighter in TournamentFighter::ALL {
                let expected = match fighter {
                    _ if !modern.contains(&family) => FULL_SUB_HP,
                    Gen => 864,
                    Adon | Geki => 912,
                    Sagat | Mike | Birdie => 1008,
                    _ => FULL_SUB_HP,
                };
                assert_eq!(era_max_sub_hp(family, Some(fighter.into())), expected, "{fighter:?} in {family:?}");
            }
            assert_eq!(era_max_sub_hp(family, None), FULL_SUB_HP);
            let evil = if family == EraFamily::Sf1987 { FULL_SUB_HP } else { 864 };
            assert_eq!(era_max_sub_hp(family, Some(BonusChallenger::EvilRyu.into())), evil, "{family:?}");
            for challenger in BonusChallenger::ALL.into_iter().filter(|&c| c != BonusChallenger::EvilRyu) {
                assert_eq!(era_max_sub_hp(family, Some(RosterFighter::Bonus(challenger))), FULL_SUB_HP, "{challenger:?}");
            }
        }
    }

    #[test]
    fn st_tiger_knee_waits_for_exact_directions_and_expires_before_advancing() {
        let mut motion = MotionTracker::default();
        motion.step_st_tiger_knee(Dir::DownForward.bits(), 0);
        assert_eq!(motion.position, 0);

        motion.step_st_tiger_knee(Dir::Down.bits(), 1);
        assert_eq!(motion.remaining, 8);
        for dir in [Dir::Down, Dir::DownForward, Dir::Neutral, Dir::UpForward] {
            motion.step_st_tiger_knee(dir.bits(), 0);
            assert_eq!(motion.position, 1);
        }
        motion.step_st_tiger_knee(Dir::Forward.bits(), 17);
        assert_eq!((motion.position, motion.remaining), (2, 15));
        motion.step_st_tiger_knee(Dir::DownForward.bits(), 0);
        motion.step_st_tiger_knee(Dir::UpForward.bits(), 0);
        assert_eq!((motion.position, motion.remaining), (3, 12));

        let mut motion = MotionTracker::default();
        motion.step_st_tiger_knee(Dir::Down.bits(), 1);
        for _ in 1..8 {
            motion.step_st_tiger_knee(Dir::Down.bits(), 0);
        }
        motion.step_st_tiger_knee(Dir::Forward.bits(), 0);
        assert_eq!((motion.position, motion.remaining), (0, 0));
    }

    #[test]
    fn st_tiger_knee_has_a_strength_specific_kick_window() {
        let mut motion = MotionTracker::default();
        for dir in ST_TIGER_KNEE {
            motion.step_st_tiger_knee(dir.bits(), 0);
        }

        for tick in 0..=12 {
            for (strength, last_tick) in [(1, 11), (2, 10), (3, 8)] {
                assert_eq!(motion.st_tiger_knee_ready(strength), tick <= last_tick);
            }
            motion.step_st_tiger_knee(Dir::Neutral.bits(), 0);
        }
    }

    #[test]
    fn st_tiger_knee_move_list_matches_both_loadouts() {
        use crate::config::RulesetPreset;

        let fighter = TournamentFighter::Sagat;
        for (revision, loadout, pattern) in [
            (Revision::St, Loadout::Standard, ST_TIGER_KNEE),
            (Revision::St, Loadout::Old, ST_TIGER_KNEE),
            (Revision::Super, Loadout::Standard, TIGER_KNEE),
        ] {
            let state = EraFighterState {
                style: StylePick::for_revision(revision, loadout),
                fighter: Some(fighter),
                max_sub_hp: FULL_SUB_HP,
                ..EraFighterState::default()
            };
            let knee = crate::moves::live_move_list(fighter, RulesetPreset::DefinitiveOverhaul, true, &state)
                .into_iter()
                .find(|entry| entry.name == "TIGER KNEE")
                .expect("Sagat's Tiger Knee command is listed");
            assert_eq!(knee.input.motion, pattern);
        }
    }

    #[test]
    fn st_sagat_genocide_button_edges_are_separate_on_the_two_paths() {
        let mut state = EraFighterState {
            style: StylePick::for_revision(Revision::St, Loadout::Standard),
            fighter: Some(TournamentFighter::Sagat),
            max_sub_hp: FULL_SUB_HP,
            super_capacity: STOCK_AT,
            super_meter: STOCK_AT,
            ..EraFighterState::default()
        };
        for direction in SHORT_DOUBLE_QUARTER_CIRCLE {
            state.super_motion.step_st_sagat_genocide(direction.bits(), 0);
        }
        assert_eq!(state.super_motion.remaining, 12);

        // Presses take priority over releases, then light takes priority over
        // medium and heavy among the buttons on the same edge.
        state.alpha_previous_buttons = 0b001000;
        state.alpha_buttons = 0b110001;
        assert_eq!(state.st_sagat_genocide_strength(true), Some(2));
        assert_eq!(state.st_sagat_genocide_strength(false), None);
        assert_eq!(state.st_sagat_genocide_progress(true), (5, 1));
        assert_eq!(state.st_sagat_genocide_progress(false), (5, 12));

        state.alpha_previous_buttons = state.alpha_buttons;
        state.alpha_buttons = 0;
        state.super_motion.step_st_sagat_genocide(Dir::Back.bits(), 0);
        assert_eq!(state.st_sagat_genocide_strength(false), Some(1));
        assert_eq!(state.st_sagat_genocide_strength(true), None);
        assert_eq!(state.st_sagat_genocide_progress(true), (0, 0));
        assert_eq!(state.st_sagat_genocide_progress(false), (6, 11));

        for _ in 1..11 {
            state.super_motion.step_st_sagat_genocide(Dir::Neutral.bits(), 0);
        }
        state.alpha_previous_buttons = 0;
        state.alpha_buttons = 0b000100;
        assert_eq!(state.st_sagat_genocide_strength(false), Some(3));
        state.super_motion.step_st_sagat_genocide(Dir::Forward.bits(), 0);
        assert_eq!(state.st_sagat_genocide_strength(false), None);
    }

    #[test]
    fn st_sagat_genocide_requires_new_sagat_and_full_stock() {
        let mut state = EraFighterState {
            style: StylePick::for_revision(Revision::St, Loadout::Standard),
            fighter: Some(TournamentFighter::Sagat),
            max_sub_hp: FULL_SUB_HP,
            super_capacity: STOCK_AT,
            alpha_buttons: 1,
            ..EraFighterState::default()
        };
        for direction in SHORT_DOUBLE_QUARTER_CIRCLE {
            state.super_motion.step_st_sagat_genocide(direction.bits(), 0);
        }
        state.super_motion.step_st_sagat_genocide(Dir::Forward.bits(), 0);
        state.super_motion.previous = Dir::Forward.bits();

        for stock in [0, STOCK_AT - 1, STOCK_AT, STOCK_AT + 1] {
            state.super_meter = stock;
            assert_eq!(state.st_sagat_genocide_strength(false).is_some(), stock == STOCK_AT);
        }
        state.style.loadout = Loadout::Old;
        state.super_meter = STOCK_AT;
        assert_eq!(state.st_sagat_genocide_strength(false), None);
        assert!(state.st_sagat_genocide_fallback());
    }

    #[test]
    fn st_sagat_genocide_move_list_demonstrates_both_inputs() {
        use crate::config::RulesetPreset;
        use crate::moves::Strength;

        let fighter = TournamentFighter::Sagat;
        let mut state = EraFighterState {
            style: StylePick::for_revision(Revision::St, Loadout::Standard),
            fighter: Some(fighter),
            max_sub_hp: FULL_SUB_HP,
            super_capacity: STOCK_AT,
            ..EraFighterState::default()
        };
        let entries = |state: &EraFighterState| {
            crate::moves::live_move_list(fighter, RulesetPreset::DefinitiveOverhaul, true, state)
                .into_iter()
                .filter(|entry| entry.produces == SF2_SUPER)
                .collect::<Vec<_>>()
        };
        let moves = entries(&state);
        assert_eq!(moves.len(), 2);
        for (entry, kick) in moves.iter().zip([false, true]) {
            assert_eq!(entry.input.button.kick(), kick);
            let frames = entry.input.frames(true, Strength::Medium);
            let start = frames.iter().position(|frame| frame.buttons.iter().any(|&down| down)).unwrap();
            let direction = if kick { Dir::DownForward } else { Dir::Forward };
            assert_eq!(Dir::from_stick(frames[start].directions, true), Some(direction));
            assert_eq!(frames[start - 1].directions == frames[start].directions, !kick);
        }

        state.style.loadout = Loadout::Old;
        assert!(entries(&state).is_empty());
    }

    #[test]
    fn guard_power_recovers_only_after_time_unguarded() {
        let mut guard = GuardPower::full(Loadout::AIsm);
        assert!(!guard.block(Loadout::AIsm, 8));
        let depleted = guard.remaining;
        for _ in 0..2 * GUARD_RECOVERY_DELAY {
            guard.tick(true);
        }
        for _ in 0..GUARD_RECOVERY_DELAY {
            guard.tick(false);
        }
        assert_eq!(guard.remaining, depleted);
        guard.tick(false);
        assert_eq!(guard.remaining, depleted + 1);
        for _ in 0..GUARD_RECOVERY_INTERVAL {
            guard.tick(false);
        }
        assert_eq!(guard.remaining, depleted + 2);
    }

    #[test]
    fn repeated_crushes_refill_at_no_less_than_half_capacity() {
        let loadout = Loadout::XIsm;
        let mut guard = GuardPower::full(loadout);
        for _ in 0..8 {
            assert!(guard.block(loadout, u8::MAX));
            let broken = guard;
            assert!(!guard.block(loadout, u8::MAX));
            assert_eq!(guard, broken);
            for _ in 1..GUARD_CRUSH_FRAMES {
                guard.tick(false);
                assert_eq!(guard.remaining, 0);
            }
            guard.tick(false);
            assert_eq!(guard.crush_left, 0);
            assert_eq!(guard.remaining, guard.maximum);
        }
        assert_eq!(guard.maximum, GUARD_POWER_X_ISM / 2);
    }

    #[test]
    fn shared_sf5_gauge_shows_spendable_meter_during_one_allys_trigger() {
        let mut fighter = EraFighterState {
            style: StylePick::for_revision(Revision::Sf5Ce, Loadout::Skill1Trigger1),
            fighter: Some(TournamentFighter::Ryu),
            sub_hp: FULL_SUB_HP,
            max_sub_hp: FULL_SUB_HP,
            ..EraFighterState::default()
        };
        fighter.set_gauge_mode(GaugeMode::EraDefault);
        fighter.set_sf5_practice_points((STOCK_AT, 30, 40));

        let stock = GaugeRow::stock(2, 1, Fill::of(0, STOCK_AT.into()));
        assert_eq!(fighter.team_gauge().unwrap().second, Some(stock));
        assert_ne!(fighter.gauge().unwrap().second, Some(stock));
    }

    #[test]
    fn dramatic_death_marks_clear_by_source_slot() {
        use crate::config::RulesetPreset;
        use crate::dramatic::{DramaticRules, LifebarMode};
        use crate::fighter::{Program, P1_STRUCT, P2_STRUCT};
        use crate::machine::MachineState;
        use TournamentFighter::{Gen, Retsu, Ryu};

        let mut program = Program::power_on(vec![]);
        program.match_config = MatchConfig::from_preset(RulesetPreset::DefinitiveOverhaul);
        program.match_config.dramatic = Some(DramaticRules {
            co_op: true,
            ally2: Gen,
            stage: Retsu,
            lifebar: LifebarMode::Independent,
            friendly_fire: true,
            styles: [Revision::Sf1Plus, Revision::Sfz3, Revision::Sfz3],
            rivalry: None,
        });
        let mut machine = MachineState::new(vec![], vec![], vec![], 0, 0, 0, false, 0xff, 0);
        let mut bus = program.bus(&mut machine);
        bus.wb(GAME_MODE, 2);
        bus.wb(0xff8003, 1);
        for (index, fighter) in [Ryu, Gen, Gen].into_iter().enumerate() {
            bus.toggle_state.era.fighters[index] = EraFighterState {
                fighter: Some(fighter),
                style: DramaticRules::style_pick(if fighter == Gen { Revision::Sfz3 } else { Revision::Sf1Plus }),
                sub_hp: FULL_SUB_HP,
                max_sub_hp: FULL_SUB_HP,
                ..EraFighterState::default()
            };
        }

        let marks = |bus: &Bus<'_>| bus.toggle_state.era.fighters.map(|state| state.death_mark.map(|mark| mark.source));
        bus.era_alpha_damage_effects(CPU_STRUCT, P1_STRUCT, 0x2a, 3);
        assert_eq!(marks(&bus), [Some(1), None, None]);
        bus.era_alpha_damage_effects(P2_STRUCT, CPU_STRUCT, 0x2a, 3);
        assert_eq!(marks(&bus), [None, Some(2), None]);
        bus.era_alpha_damage_effects(CPU_STRUCT, P1_STRUCT, 0x2a, 3);
        bus.era_alpha_damage_effects(P1_STRUCT, CPU_STRUCT, 0x0e, 0);
        assert_eq!(marks(&bus), [None, Some(2), None]);
        bus.era_alpha_damage_effects(P1_STRUCT, P2_STRUCT, 0x0e, 0);
        assert_eq!(marks(&bus), [None, None, None]);
    }

    #[test]
    fn alpha_guard_power_requires_a_canonical_or_enabled_what_if_style() {
        let mut fighter = EraFighterState {
            style: StylePick::for_revision(Revision::Sfz3, Loadout::AIsm),
            fighter: Some(TournamentFighter::Geki),
            sub_hp: FULL_SUB_HP,
            max_sub_hp: FULL_SUB_HP,
            ..EraFighterState::default()
        };
        fighter.set_gauge_mode(GaugeMode::Unified);
        assert!(fighter.guard_power().is_none());
        assert!(fighter.gauge().unwrap().second.is_none());

        fighter.what_if = true;
        fighter.set_gauge_mode(GaugeMode::EraDefault);
        assert!(fighter.guard_power().is_some());
        assert!(fighter.gauge().unwrap().second.is_some());
    }
}
