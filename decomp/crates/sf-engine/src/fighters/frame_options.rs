//! What the optional fixes change of a move as it begins and of a frame as
//! it loads: `balanced_roster`'s holds, flags and boxes, which each
//! fighter's typed data holds (`crate::fighter_data::Balanced`). The rules
//! have theirs too (`crate::rules`). None of it is the original's.

use super::state::{FighterSlot, HitBox};
use super::values::{FrameFlags, Move};
use crate::fighter::Bus;
use crate::fighter_data::{At, MoveTable};
use crate::fighters::player::PlayerId;

impl Bus<'_> {
    /// What the fixes change of a move just begun.
    pub(super) fn move_started(&mut self, e: FighterSlot, id: PlayerId, moves: MoveTable, mv: Move) {
        // The rules key on the 1987 tables; a fighter given from outside
        // the ROM has none of them.
        let slot = self.place_of(id);
        self.fix_state.dp_connected[slot] = false;
        self.rules_move_begins(e, id, moves.rom().unwrap_or(0), mv);
        if !self.fixes.balanced_roster {
            return;
        }
        let Some(&start) = self.balanced(e).start(mv) else {
            return;
        };
        let fighter = self.fighter_mut(e);
        if let Some(hold) = start.hold {
            fighter.hold = hold;
        }
        if start.safe {
            fighter.flags = fighter.flags.with(FrameFlags::SAFE);
        }
        if let Some(inner) = start.inner {
            fighter.inner = HitBox::of(inner);
        }
        if let Some(outer) = start.outer {
            fighter.outer = HitBox::of(outer);
        }
    }

    /// What the fixes change of a frame just loaded, before the fighter is
    /// turned to where it faces.
    pub(crate) fn frame_loaded(&mut self, e: FighterSlot, frame: At) {
        self.rules_frame_loads(e, frame);
        if self.fixes.balanced_roster {
            self.balance_frame(e, frame);
        }
        self.rules_frame_shows(e, frame);
    }

    /// The balanced roster's frame, as the fighter's data has it: Ken as
    /// fast as Ryu, a Shoryuken that can be hit on its way down, the boxes
    /// and holds; and a Shoryuken or a Tatsumaki that has connected hits no
    /// more.
    fn balance_frame(&mut self, e: FighterSlot, frame: At) {
        let slot = self.place_of(self.player_of(e));
        let connected = self.fix_state.dp_connected[slot];
        let change = self.loaded(e).and_then(|l| l.place_of(frame)).and_then(|p| self.balanced(e).frame(p)).copied();
        let fighter = self.fighter_mut(e);
        if let Some(change) = change {
            if let Some(hold) = change.hold {
                (fighter.hold, fighter.hold_left) = (hold, hold);
            }
            if change.hittable {
                fighter.flags = fighter.flags.without(FrameFlags::SAFE);
            }
            for (own, new) in [
                (&mut fighter.inner, change.inner),
                (&mut fighter.outer, change.outer),
                (&mut fighter.attack, change.attack),
            ] {
                if let Some(new) = new {
                    *own = HitBox::of(new);
                }
            }
            if let Some(front) = change.body_front {
                fighter.reach.front = front;
            }
            fighter.flags = fighter.flags.with(FrameFlags(change.adds_flags));
        }
        if connected && fighter.mv.is_rising_special() {
            fighter.flags = fighter.flags.without(FrameFlags::CAN_HIT);
        }
    }

    /// The hold a frame in the air will have.
    pub(crate) fn hold_in_air(&self, me: FighterSlot, frame: At) -> u8 {
        let change = self.loaded(me).and_then(|l| l.place_of(frame)).and_then(|p| self.balanced(me).frame(p));
        match change.filter(|c| self.fixes.balanced_roster && c.in_air).and_then(|c| c.hold) {
            Some(hold) => hold,
            None => self.frame_ahead(me, frame).0.hold,
        }
    }
}
