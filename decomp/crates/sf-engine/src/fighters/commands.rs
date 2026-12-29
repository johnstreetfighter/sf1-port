//! The commands of a fighter's specials, and what a button's strength
//! picks: his controls (ADR-0048). Each command is followed by a tracker in
//! the player's structure: three directions in turn, within a set number
//! of frames.

use std::borrow::Cow;

use crate::fighter::Bus;
use crate::fighter_data::controls::STRENGTH_BITS;
use crate::fighter_data::{Command, Controls, Fires, StrengthTable};
use crate::fighters::player::{Button, PlayerId, Tracker};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;
use super::input::pad;

/// The stage of a command whose last direction is held.
pub(crate) const HELD: u8 = 3;

/// The stick's directions: forward, back, down-forward and down-back,
/// facing right and facing left.
pub(crate) const STICK: [[u8; 4]; 2] = [
    [pad::RIGHT, pad::LEFT, pad::DOWN_RIGHT, pad::DOWN_LEFT],
    [pad::LEFT, pad::RIGHT, pad::DOWN_LEFT, pad::DOWN_RIGHT],
];

/// The count a tracker is given up at. Kept deliberately (the rule
/// `lenient_command_trackers` gives its own window): a slower motion is no command.
const TIME_LIMIT: u8 = 18;

/// The stick's directions as the commands have them, forward and back in
/// place of right and left: a table for each way to face.
const FACING_RIGHT_DIRECTIONS: u32 = 0x403be;
const FACING_LEFT_DIRECTIONS: u32 = 0x403c9;

/// A strength table's entries: the least strength, and the move.
const PICK_SIZE: u32 = 2;
const PICK_MOVE: u32 = 1;


impl<'a> Bus<'a> {
    /// The controls of the player's fighter: his data's. A player with no
    /// fighter of the book's, as before a fighter is chosen, has the 1987
    /// handler's, as the book loaded them, or from the ROM if it loaded
    /// none.
    pub(crate) fn controls(&self, id: PlayerId) -> Cow<'a, Controls> {
        let loaded = self.loaded_moves(self.player(id).moves).or_else(|| self.book.first_loaded());
        match loaded {
            Some(loaded) => Cow::Borrowed(&loaded.data.controls),
            None => Cow::Owned(Controls::of_rom(self.rom).map(|(controls, _)| controls).unwrap_or_default()),
        }
    }

    /// The player's commands, each with its tracker's place.
    pub(crate) fn commands(&self, id: PlayerId) -> Vec<(usize, Command)> {
        self.controls(id).commands.iter().copied().enumerate().collect()
    }

    /// Those of his commands that fire with the stick where `fires` says
    /// and are done, in their order.
    pub(super) fn done_firing(&self, id: PlayerId, fires: Fires) -> Vec<(usize, Command)> {
        let commands = self.commands(id).into_iter();
        commands.filter(|&(k, c)| c.fires == fires && self.command_done(id, k)).collect()
    }

    pub(crate) fn tracker(&self, id: PlayerId, k: usize) -> &Tracker {
        &self.player(id).commands[k]
    }

    pub(crate) fn tracker_mut(&mut self, id: PlayerId, k: usize) -> &mut Tracker {
        &mut self.player_mut(id).commands[k]
    }

    /// Follow the player's commands for a frame.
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
        for (k, command) in self.commands(id) {
            if !self.rules_tracks_command(id, k, &command, direction) {
                self.track(id, k, &command, direction);
            }
        }
    }

    /// ROM: maincpu 0x40ae4..0x40b72 (pass 2)
    fn track(&mut self, id: PlayerId, k: usize, command: &Command, direction: u8) {
        let stage = self.tracker(id, k).stage;
        let makes = |n: u8| direction == command.directions[usize::from(n)].code();
        match stage {
            1 | 2 => {
                if makes(stage) {
                    let tracker = self.tracker_mut(id, k);
                    tracker.stage = stage + 1;
                    if tracker.stage == HELD {
                        tracker.done = true;
                    }
                }
                self.count_or_give_up(id, k, TIME_LIMIT);
            }
            HELD if makes(HELD - 1) => self.count_or_give_up(id, k, TIME_LIMIT),
            // Kept deliberately (the same fix): a finished command is gone in
            // the first frame its last direction is let go.
            HELD => self.clear_command(id, k),
            _ => {
                if makes(0) {
                    let tracker = self.tracker_mut(id, k);
                    tracker.stage = stage.wrapping_add(1);
                    tracker.frames = 0;
                }
            }
        }
    }

    /// Kept deliberately: only a count of exactly the limit gives up.
    fn count_or_give_up(&mut self, id: PlayerId, k: usize, limit: u8) {
        let count = self.tracker(id, k).frames;
        if count == limit {
            self.clear_command(id, k);
        } else {
            self.tracker_mut(id, k).frames = count.wrapping_add(1);
        }
    }

    pub(crate) fn clear_command(&mut self, id: PlayerId, k: usize) {
        *self.tracker_mut(id, k) = Tracker::default();
        self.rules_command_ends(id, k);
    }

    /// End his commands that fire with the stick where one of `fires` says.
    pub(crate) fn clear_firing(&mut self, id: PlayerId, fires: &[Fires]) {
        for (k, command) in self.commands(id) {
            if fires.contains(&command.fires) {
                self.clear_command(id, k);
            }
        }
    }

    pub(crate) fn command_done(&self, id: PlayerId, k: usize) -> bool {
        self.tracker(id, k).done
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

    /// The same from a fighter's typed table.
    fn attack_from(&mut self, strength: u8, table: &StrengthTable, me: FighterSlot) -> Option<Move> {
        let (strength, mv) = table.pick(strength)?;
        self.fighter_mut(me).strength = strength;
        Some(mv)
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
        table: &StrengthTable,
        me: FighterSlot,
    ) -> Option<Move> {
        let strength = self.fighter(me).strength;
        let mv = self.attack_from(self.player(id).strength(button), table, me)?;
        *self.player_mut(id).strength_mut(button) = 0;
        if self.has_move(id, mv) {
            return Some(mv);
        }
        self.fighter_mut(me).strength = strength;
        None
    }
}
