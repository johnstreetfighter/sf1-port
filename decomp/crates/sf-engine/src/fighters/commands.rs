//! The commands of the three specials, and what a button's strength picks.
//! Each command is followed by a tracker in the player's structure: three
//! directions in turn, within a set number of frames.

use crate::fighter::Bus;
use crate::fighters::player::{Button, PlayerId, Tracker};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;

/// A special's command: which tracker it has, the ROM's three
/// directions, and the button and the move it is for.
pub(crate) struct Command {
    /// Its tracker's place among the player's.
    pub(super) index: usize,
    pub(super) directions: u32,
    pub(super) button: Button,
    pub(super) special: Move,
}

/// Down, down-back, back.
pub(super) const TATSUMAKI_COMMAND: Command = Command {
    index: 0,
    directions: 0x4038e,
    button: Button::Kick,
    special: Move::TATSUMAKI,
};
/// Forward, down, down-forward: kept deliberately, no other way makes it
/// (the fix `lenient_command_trackers` has two shortcuts).
pub(super) const SHORYUKEN_COMMAND: Command = Command {
    index: 1,
    directions: 0x403a2,
    button: Button::Punch,
    special: Move::SHORYUKEN,
};
/// Down, down-forward, forward.
pub(super) const HADOKEN_COMMAND: Command = Command {
    index: 2,
    directions: 0x403ba,
    button: Button::Punch,
    special: Move::HADOKEN,
};
pub(crate) const COMMANDS: [Command; 3] = [TATSUMAKI_COMMAND, SHORYUKEN_COMMAND, HADOKEN_COMMAND];

/// The stage of a command whose last direction is held.
pub(super) const HELD: u8 = 3;
/// The count a tracker is given up at. Kept deliberately (the fix is
/// `lenient_command_trackers`): a slower motion is no command.
const TIME_LIMIT: u8 = 18;

/// The stick's directions as the commands have them, forward and back in
/// place of right and left: a table for each way to face.
const FACING_RIGHT_DIRECTIONS: u32 = 0x403be;
const FACING_LEFT_DIRECTIONS: u32 = 0x403c9;

/// A strength table's entries: the least strength, and the move.
const PICK_SIZE: u32 = 2;
const PICK_MOVE: u32 = 1;
/// The lowest bit of a strength does not count.
pub(super) const STRENGTH_BITS: u8 = 0xfe;

impl Bus<'_> {
    pub(super) fn tracker(&self, id: PlayerId, command: &Command) -> &Tracker {
        &self.player(id).commands[command.index]
    }

    pub(crate) fn tracker_mut(&mut self, id: PlayerId, command: &Command) -> &mut Tracker {
        &mut self.player_mut(id).commands[command.index]
    }

    /// Follow the player's three commands for a frame.
    ///
    /// Kept deliberately: the tables have 11 entries, and an impossible
    /// direction (left and right at once, say) reads on into what follows.
    ///
    /// ROM: maincpu 0x40360..0x403ba (pass 2)
    pub(super) fn track_commands(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        let directions = if self.fighter(me).faces_left() {
            FACING_LEFT_DIRECTIONS
        } else {
            FACING_RIGHT_DIRECTIONS
        };
        let direction = self.rb(directions + u32::from(held));
        for command in &COMMANDS {
            if self.fixes.lenient_command_trackers {
                self.track_leniently(id, command, direction);
            } else {
                self.track(id, command, direction);
            }
        }
    }

    /// ROM: maincpu 0x40ae4..0x40b72 (pass 2)
    fn track(&mut self, id: PlayerId, command: &Command, direction: u8) {
        let stage = self.tracker(id, command).stage;
        let makes = |n: u8| direction == self.rb(command.directions + u32::from(n));
        match stage {
            1 | 2 => {
                if makes(stage) {
                    let tracker = self.tracker_mut(id, command);
                    tracker.stage = stage + 1;
                    if tracker.stage == HELD {
                        tracker.done = true;
                    }
                }
                self.count_or_give_up(id, command, TIME_LIMIT);
            }
            HELD if makes(HELD - 1) => self.count_or_give_up(id, command, TIME_LIMIT),
            // Kept deliberately (the same fix): a finished command is gone in
            // the first frame its last direction is let go.
            HELD => self.clear_command(id, command),
            _ => {
                if makes(0) {
                    let tracker = self.tracker_mut(id, command);
                    tracker.stage = stage.wrapping_add(1);
                    tracker.frames = 0;
                }
            }
        }
    }

    /// Kept deliberately: only a count of exactly the limit gives up.
    fn count_or_give_up(&mut self, id: PlayerId, command: &Command, limit: u8) {
        let count = self.tracker(id, command).frames;
        if count == limit {
            self.clear_command(id, command);
        } else {
            self.tracker_mut(id, command).frames = count.wrapping_add(1);
        }
    }

    pub(super) fn clear_command(&mut self, id: PlayerId, command: &Command) {
        *self.tracker_mut(id, command) = Tracker::default();
        let slot = self.place_of(id);
        self.fix_state.tracker_release_age[slot][command.index] = 0;
    }

    pub(crate) fn command_done(&self, id: PlayerId, command: &Command) -> bool {
        self.tracker(id, command).done
    }

    /// The move a button of this strength picks from the table, if it is
    /// strong enough for one. The fighter keeps the strength as 1, 2, 3.
    ///
    /// ROM: maincpu 0x40b8e..0x40bd4 (pass 2)
    pub(super) fn attack_for(&mut self, button: u8, table: u32, me: FighterSlot) -> Option<Move> {
        let button = button & STRENGTH_BITS;
        if button <= self.rb(table) {
            return None;
        }
        // The table's last entry is above any strength.
        let mut next = 1;
        while button >= self.rb(table + PICK_SIZE * next) {
            next += 1;
        }
        self.fighter_mut(me).strength = next as u8;
        Some(Move(self.rb(table + PICK_SIZE * (next - 1) + PICK_MOVE)))
    }

    /// The same for a button's latch, which is cleared if it picks a move.
    ///
    /// ROM: maincpu 0x40b72..0x40b8e (pass 2)
    pub(crate) fn pick_by_strength(
        &mut self,
        id: PlayerId,
        button: Button,
        table: u32,
        me: FighterSlot,
    ) -> Option<Move> {
        let mv = self.attack_for(self.player(id).strength(button), table, me)?;
        *self.player_mut(id).strength_mut(button) = 0;
        Some(mv)
    }

    /// Start the move `mv` a person's stick or button picks, if the
    /// player's fighter has it ([`Self::has_move`]); otherwise nothing
    /// starts, and he goes on as he was.
    pub(crate) fn start_own(&mut self, me: FighterSlot, id: PlayerId, mv: Move) {
        if self.has_move(id, mv) {
            self.start_move(me, id, mv);
        }
    }

    /// The attack a person's button picks, as [`Self::pick_by_strength`]
    /// does, if the player's fighter has it. The CPU's fighters have none of
    /// the attacks a person's buttons pick: for one of them the press is
    /// spent and starts nothing, and his strength is as it was.
    pub(crate) fn pick_attack(
        &mut self,
        id: PlayerId,
        button: Button,
        table: u32,
        me: FighterSlot,
    ) -> Option<Move> {
        let strength = self.fighter(me).strength;
        let mv = self.pick_by_strength(id, button, table, me)?;
        if self.has_move(id, mv) {
            return Some(mv);
        }
        self.fighter_mut(me).strength = strength;
        None
    }
}
