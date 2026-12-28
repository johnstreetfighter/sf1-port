//! What the optional fixes change of a move as it begins and of a frame as
//! it loads: `standard_high_low_block`'s boxes, and `balanced_roster`'s
//! holds, flags and boxes. None of it is the original's. The moves and
//! frames are named here by where the ROM has them.

use super::layout::*;
use super::state::{FighterSlot, HitBox};
use super::values::{FrameFlags, Move};
use crate::balanced_roster::{self, JOE_STANDING_LOOSE, JOE_STANDING_TIGHT};
use crate::fighter::Bus;
use crate::fighter_data::{At, MoveTable};
use crate::fighters::player::PlayerId;

/// The boxes of a fighter that stands: the inner and the outer.
type Standing = [HitBox; 2];
const LEE_STANDING: Standing = [HitBox::of([32, 8, -8, 8]), HitBox::of([-4, 44, -16, 16])];
const BIRDIE_STANDING: Standing = [HitBox::of([24, 8, 0, 8]), HitBox::of([-4, 60, -8, 16])];
const ADON_STANDING: Standing = [HitBox::of([24, 8, 0, 8]), HitBox::of([0, 48, -8, 16])];

/// The frames of their guards, and of what a guarded attack does to them.
const LEE_GUARD: u32 = 0x0f236;
const BIRDIE_GUARD: u32 = 0x1138c;
const ADON_GUARD: [u32; 2] = [0x1324c, 0x1326c];

/// Geki's inner box in his walk forward, the size of the one he stands with.
const GEKI_WALK: HitBox = HitBox::of([16, 8, 8, 8]);

/// Ken's standing medium kick; and the hold of its start, a frame less
/// than Ryu's.
const MEDIUM_KICK: Move = Move(0x15);
const MEDIUM_KICK_HOLD: u8 = 13;

/// The hold of the crouch before a jump: 4 frames, for the original's 9.
const FAST_CROUCH_HOLD: u8 = 3;

/// The fourth frame of Ken's forward jump's kick.
const KEN_JUMP_KICK: u32 = 0x03b30;
/// Ken's frames that last longer or shorter than Ryu's, which the
/// original's do, kept deliberately (the fix is `balanced_roster`): each
/// with Ryu's hold.
const KEN_HOLDS: [(u32, u8); 7] = {
    const MEDIUM_KICK_START: u32 = 0x02f40;
    const HADOKEN_RECOVERY: u32 = 0x034a6;
    const TATSUMAKI_LANDING: [u32; 2] = [0x03620, 0x03640];
    const HEAVY_JUMP_KICK_LANDING: [u32; 2] = [0x03a8e, 0x03aae];
    [
        (MEDIUM_KICK_START, 2),          // 8
        (HADOKEN_RECOVERY, 4),           // 16
        (TATSUMAKI_LANDING[0], 9),       // 3
        (TATSUMAKI_LANDING[1], 0),       // 2
        (HEAVY_JUMP_KICK_LANDING[0], 9), // 3
        (HEAVY_JUMP_KICK_LANDING[1], 0), // 2
        (KEN_JUMP_KICK, 3),              // 2
    ]
};

/// The first and the last frame of a Shoryuken's fall and landing.
const RYU_SHORYUKEN_FALL: [u32; 2] = [0x012c0, 0x01340];
const KEN_SHORYUKEN_FALL: [u32; 2] = [0x0339e, 0x0341e];

/// Ryu's hold of a frame of Ken's that has another.
fn even_hold(frame: u32) -> Option<u8> {
    let (_, hold) = KEN_HOLDS.into_iter().find(|&(ken, _)| ken == frame)?;
    Some(hold)
}

/// Whether the frame is one of a Shoryuken's on its way down.
fn falls_from_shoryuken(frame: u32) -> bool {
    [RYU_SHORYUKEN_FALL, KEN_SHORYUKEN_FALL]
        .iter()
        .any(|&[first, last]| (first..=last).contains(&frame))
}

/// The boxes a fighter's guard should have, by its table of moves.
fn guard_boxes(moves: u32) -> Option<Standing> {
    match moves {
        LEE_MOVES => Some(LEE_STANDING),
        BIRDIE_MOVES => Some(BIRDIE_STANDING),
        ADON_MOVES => Some(ADON_STANDING),
        _ => None,
    }
}

/// The same by the frame, for the frames that have smaller ones.
fn guard_frame_boxes(frame: u32) -> Option<Standing> {
    match frame {
        LEE_GUARD => Some(LEE_STANDING),
        BIRDIE_GUARD => Some(BIRDIE_STANDING),
        _ if ADON_GUARD.contains(&frame) => Some(ADON_STANDING),
        _ => None,
    }
}

impl Bus<'_> {
    /// What the fixes change of a move just begun.
    pub(super) fn move_started(&mut self, e: FighterSlot, id: PlayerId, moves: MoveTable, mv: Move) {
        // The fixes key on the 1987 tables; a fighter given from outside
        // the ROM has none of them.
        let moves = moves.rom().unwrap_or(0);
        let slot = self.place_of(id);
        self.fix_state.dp_connected[slot] = false;
        self.fix_state.human_attack_frames[slot] = 0;
        self.end_air_corrections(id);
        let fixes = self.fixes;
        let people = id.is_person() && matches!(moves, RYU_MOVES | KEN_MOVES);
        if fixes.interruptible_walk_cycle && mv == Move::WALK_BACK && people {
            // Ryu's and Ken's walk back starts 16 pixels back, which would
            // take an attack begun with the stick held back out of range.
            // (Retsu's moves only by that step, so the CPU keeps it.)
            self.fighter_mut(e).cells[0].x = 0;
        }
        if fixes.standard_high_low_block && mv.is_guard() {
            self.set_boxes(e, guard_boxes(moves));
        }
        if fixes.balanced_roster {
            let fighter = self.fighter_mut(e);
            match (moves, mv) {
                (KEN_MOVES, MEDIUM_KICK) => fighter.hold = MEDIUM_KICK_HOLD,
                // Ryu's cannot be hit as it starts.
                (KEN_MOVES, Move::SHORYUKEN) => {
                    fighter.flags = fighter.flags.with(FrameFlags::SAFE);
                }
                // His standing boxes, as his guard's frame has.
                (JOE_MOVES, Move::GUARD) => {
                    fighter.inner = HitBox::of(JOE_STANDING_TIGHT);
                    fighter.outer = HitBox::of(JOE_STANDING_LOOSE);
                }
                (GEKI_MOVES, Move::WALK_FORWARD) => fighter.inner = GEKI_WALK,
                _ => {}
            }
        }
        if fixes.anytime_jump_attacks && fixes.fast_prejump_crouch && people && mv.is_jump() {
            self.fighter_mut(e).hold = FAST_CROUCH_HOLD;
        }
    }

    /// What the fixes change of a frame just loaded, before the fighter is
    /// turned to where it faces.
    pub(super) fn frame_loaded(&mut self, e: FighterSlot, frame: At) {
        // The fixes key on the 1987 frames; a place is none of them.
        let frame = frame.address();
        if self.fixes.standard_high_low_block {
            self.set_boxes(e, guard_frame_boxes(frame));
        }
        if self.fixes.balanced_roster {
            self.balance_frame(e, frame);
        }
    }

    fn set_boxes(&mut self, e: FighterSlot, boxes: Option<Standing>) {
        if let Some([inner, outer]) = boxes {
            let fighter = self.fighter_mut(e);
            (fighter.inner, fighter.outer) = (inner, outer);
        }
    }

    /// The balanced roster's frame: Ken as fast as Ryu, a Shoryuken that can
    /// be hit on its way down, the table's own boxes and holds; and a
    /// Shoryuken or a Tatsumaki that has connected hits no more.
    fn balance_frame(&mut self, e: FighterSlot, frame: u32) {
        let slot = self.place_of(self.player_of(e));
        let connected = self.fix_state.dp_connected[slot];
        let fighter = self.fighter_mut(e);
        if let Some(hold) = even_hold(frame) {
            (fighter.hold, fighter.hold_left) = (hold, hold);
        }
        if falls_from_shoryuken(frame) {
            fighter.flags = fighter.flags.without(FrameFlags::SAFE);
        }
        if let Some(patch) = balanced_roster::frame_patch(frame) {
            for (own, new) in [
                (&mut fighter.inner, patch.tight),
                (&mut fighter.outer, patch.loose),
                (&mut fighter.attack, patch.attack),
            ] {
                if let Some(new) = new {
                    *own = HitBox::of(new);
                }
            }
            if let Some(front) = patch.body_front {
                fighter.reach.front = front;
            }
            if let Some(hold) = patch.duration {
                (fighter.hold, fighter.hold_left) = (hold, hold);
            }
            fighter.flags = fighter.flags.with(patch.flags_or);
        }
        if connected && fighter.mv.is_rising_special() {
            fighter.flags = fighter.flags.without(FrameFlags::CAN_HIT);
        }
    }

    /// The hold a frame in the air will have.
    pub(super) fn hold_in_air(&self, me: FighterSlot, frame: At) -> u8 {
        if self.fixes.balanced_roster && frame == At::Rom(KEN_JUMP_KICK) {
            even_hold(KEN_JUMP_KICK).expect("one of the even holds")
        } else {
            self.frame_ahead(me, frame).0.hold
        }
    }
}
