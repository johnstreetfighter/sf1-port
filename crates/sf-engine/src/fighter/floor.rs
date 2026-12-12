//! Birdie's Break Time leftovers in play (#279): after Banana Time he drops
//! the peel in front of him, a trap on the floor; after Drink Time he rolls
//! the can forward along the floor. Either one makes the opponent who meets
//! it stumble. A donut leaves nothing.
//!
//! Published (FAT `SFVFrameData.json` and the SuperCombo export, Birdie /
//! Banana Time and Drink Time): both are mid hits (guard H), not
//! projectiles, for 10 of SFV's 1000 health; the peel exists for 200
//! frames. Our own choices, as nothing publishes them: where each lands,
//! the can's speed and life, and the boxes (each set below).
//!
//! The objects live in the era combat state ([`FloorObject`]), so netplay
//! snapshots and replays carry them and the state hash covers them; they
//! clear when a round begins. They exist only where his eating stream
//! plays (Definitive Overhaul outside Dramatic Battle), as the stream's own
//! drop routine makes them.

use super::Bus;
use crate::combo::HitSource;
use crate::era_fight::sf5::BreakFood;
use crate::moves::Dir;

/// Two leftovers a side: his peel and his can. A new one replaces his old.
pub const FLOOR_SLOTS: usize = 4;

/// One leftover on the floor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorObject {
    /// [`PEEL`] or [`CAN`].
    pub kind: u8,
    /// The side whose Birdie left it (0 or 1).
    pub owner: u8,
    /// Its centre on the floor, in the fighters' screen coordinates.
    pub x: i16,
    /// Rolling (the can) toward the left.
    pub facing_left: bool,
    /// Frames on the floor.
    pub age: u16,
}

crate::canonical::canonical_struct!(FloorObject, "FloorObject.v1", { kind, owner, x, facing_left, age });

pub const PEEL: u8 = 1;
pub const CAN: u8 = 2;

/// The peel stays 200 frames (FAT and SuperCombo, Banana Time).
pub const PEEL_FRAMES: u16 = 200;
/// The can rolls about two seconds (our choice; unpublished).
pub const CAN_FRAMES: u16 = 120;
/// The can's roll, in pixels a frame (our choice: slow, a walk's pace).
pub const CAN_SPEED: i16 = 2;
/// Where each lands, ahead of his centre (our choice).
const PEEL_AHEAD: i16 = 40;
const CAN_AHEAD: i16 = 28;
/// Each one's half width on the floor (our choice, from its drawing's size).
pub const PEEL_HALF_WIDTH: i16 = 10;
pub const CAN_HALF_WIDTH: i16 = 6;
/// 10 of SFV's 1000 health, of our 48 points: one point.
const SLIP_DAMAGE: u8 = 1;
/// The reaction a slip plays: the ordinary hit reaction (`0x45c88`, as his
/// Alpha rushes use), a stumble that is not a knockdown.
const SLIP_ENTRY: u32 = 0x45c88;

impl Bus<'_> {
    /// His eating stream's drop (`ROUTINE_BREAK_DROP`): the peel or the
    /// can his Break Time's command picked, ahead of him; nothing for a
    /// donut. `me` is his entity.
    pub(super) fn floor_drop(&mut self, me: u16) {
        let Some(side) = self.era_side(self.el(me, 0x38)) else { return };
        if side > 1 {
            return;
        }
        let kind = match self.toggle_state.era.fighters[side].sf5.break_food() {
            BreakFood::Donut => return,
            BreakFood::Banana => PEEL,
            BreakFood::Can => CAN,
        };
        let facing_left = self.ew(me, 2) & 0x100 != 0;
        let ahead = if kind == PEEL { PEEL_AHEAD } else { CAN_AHEAD };
        let x = self.center_x(me) as i16 + if facing_left { -ahead } else { ahead };
        let slot = side * 2 + usize::from(kind - 1);
        self.toggle_state.era.floor[slot] = Some(FloorObject { kind, owner: side as u8, x, facing_left, age: 0 });
    }

    /// The camera scrolled by `d3`: the leftovers move with the stage, as
    /// the effect objects do (0x4302c).
    pub(super) fn floor_scroll(&mut self, d3: u16) {
        for object in self.toggle_state.era.floor.iter_mut().flatten() {
            object.x = object.x.wrapping_sub(d3 as i16);
        }
    }

    /// One frame of every leftover: age it, roll the can, and trip an
    /// opponent standing on it.
    pub(super) fn run_floor(&mut self) {
        for slot in 0..FLOOR_SLOTS {
            let Some(mut object) = self.toggle_state.era.floor[slot] else { continue };
            object.age += 1;
            if object.kind == CAN {
                object.x += if object.facing_left { -CAN_SPEED } else { CAN_SPEED };
            }
            let life = if object.kind == PEEL { PEEL_FRAMES } else { CAN_FRAMES };
            // Off the stage's visible floor, as an effect object leaves play
            // (0x43d9c's 0x60..=0x1a0).
            let gone = object.age >= life || !(0x60..=0x1a0).contains(&object.x);
            self.toggle_state.era.floor[slot] = (!gone).then_some(object);
            if !gone && self.floor_contact(object) {
                self.toggle_state.era.floor[slot] = None;
            }
        }
    }

    /// Each leftover as drawn: its kind, its foot on the floor in screen
    /// pixels, and its facing.
    pub(super) fn collect_floor(&self, flipped: bool) -> [Option<crate::fight_reader::FighterAccent>; FLOOR_SLOTS] {
        use sf_video::move_effects::accent::AccentKind::{BirdieFloorCan, BirdieFloorPeel};
        self.toggle_state.era.floor.map(|object| {
            let object = object?;
            let kind = if object.kind == PEEL { BirdieFloorPeel } else { BirdieFloorCan };
            let (x, y) = self.effect_screen_point(i32::from(object.x), crate::data_bank::GROUND - 1);
            Some((kind, x, y, object.facing_left ^ flipped))
        })
    }

    /// Whether `object` met its owner's opponent this frame, and if so the
    /// stumble (or the guard) is played.
    fn floor_contact(&mut self, object: FloorObject) -> bool {
        let Some(Some(owner_ps)) = self.era_player_slots().get(usize::from(object.owner)).copied() else { return false };
        let (me, other) = self.player_entities(owner_ps);
        if !matches!(self.eb(other, 8), 1 | 2) || self.era_airborne(other) || self.eb(other, 0xa) >= 0x30 {
            return false;
        }
        if !self.defender_alive(self.el(other, 0x38)) {
            return false;
        }
        // His feet on it: the loose body box's span over the object's.
        let body_x = self.center_x(other) as i16 + i16::from(self.eb(other, 0x20) as i8);
        let body_half = i16::from(self.eb(other, 0x21));
        let half = if object.kind == PEEL { PEEL_HALF_WIDTH } else { CAN_HALF_WIDTH };
        if (body_x - object.x).abs() >= body_half + half {
            return false;
        }
        // A mid hit: a guard holds it, standing or crouching. Nothing in
        // object RAM tells his handler to raise one, so holding back (or
        // down-back) while free to guard (standing, walking, crouching or
        // already guarding: moves up to 8) counts as a guard too.
        let other_ps = self.el(other, 0x38);
        let back = self.relative_directions(other, self.pad_directions(other_ps)) & Dir::Back.bits() != 0;
        if self.eb(other, 9) & 0x20 != 0 || (back && self.eb(other, 0xa) <= 8) {
            self.block_contact(other);
            return true;
        }
        self.damage_with_source(me, SLIP_DAMAGE, false, None);
        self.react_projectile(me, other, SLIP_ENTRY, HitSource::projectile(false), false);
        true
    }
}
