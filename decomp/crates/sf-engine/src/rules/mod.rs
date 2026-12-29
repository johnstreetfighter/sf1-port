//! Our rules: a layer the engine calls at named points, in place of checks
//! inside the 1987 routines (ADR-0042). The layer keeps its own state,
//! saved and hashed with the game's. With no rule on, a point does nothing
//! and the fight is the 1987 fight.
//!
//! The points, each a method here:
//! - a round's fight begins ([`Bus::rules_round_begins`]);
//! - a button's level is read, before the original's latch acts on it
//!   ([`Bus::rules_button_read`]);
//! - a player's strengths are forgotten ([`Bus::rules_strengths_forgotten`]);
//! - a command is tracked for a frame ([`Bus::rules_tracks_command`]), and
//!   a command ends ([`Bus::rules_command_ends`]), one crouched among them
//!   ([`Bus::rules_crouched_command_ends`]);
//! - a person's commands have been followed for the frame
//!   ([`Bus::rules_commands_followed`]);
//! - a frame in which his fighter cannot act ([`Bus::rules_cannot_act`]);
//! - each frame in which he can, his first free frame among them, before
//!   his stick and buttons are acted on ([`Bus::rules_can_act`]);
//! - a button picks his attack: the special a rule fires in its place
//!   ([`Bus::rules_attack_picked`]);
//! - a move begins from his walk ([`Bus::rules_move_from_walk`]);
//! - he has acted on his stick and buttons ([`Bus::rules_has_acted`]);
//! - his frame's input is done ([`Bus::rules_input_done`]);
//! - a frame in which he is knocked out ([`Bus::rules_knocked_out`]);
//! - a fighter's move begins ([`Bus::rules_move_begins`]), a frame of it is
//!   loaded ([`Bus::rules_frame_loads`]), a frame of it runs
//!   ([`Bus::rules_move_runs`]), and it ends ([`Bus::rules_move_ends`]);
//! - he has moved for the frame ([`Bus::rules_fighter_moved`]);
//! - his way through the air ends ([`Bus::rules_flight_ends`]);
//! - whether he may leave his walk ([`Bus::rules_walk_may_end`]), and he
//!   guards from it ([`Bus::rules_guard_from_walk`]);
//! - whether the other's attack is one to guard from
//!   ([`Bus::rules_attacked_from`]), whether a guard stops it
//!   ([`Bus::rules_guard_stops`]), whether he guards the CPU's
//!   ([`Bus::rules_guards_against_cpu`]) and a shuriken
//!   ([`Bus::rules_guards_shuriken`]);
//! - a fighter's frame runs ([`Bus::rules_fighter_runs`]);
//! - the CPU is set up for a fight ([`Bus::rules_cpu_set_up`]), and whether
//!   it sees the other's attack ([`Bus::rules_cpu_sees_attack`]) or he
//!   guards its attack that has none ([`Bus::rules_guards_unguarded`]);
//! - a guarded special takes health ([`Bus::rules_guarded_damage`]), and
//!   whether the fight slows after a projectile's hit
//!   ([`Bus::rules_fight_slows`]);
//! - the round's timer steps ([`Bus::rules_time_step`]), and the match is
//!   tied after its rounds ([`Bus::rules_match_tied`]).
//!
//! A rule is a module here, its state a field of [`RulesState`]. It is
//! switched on by the match's configuration.

mod button_edges;
mod chip_death;
mod fair_cpu;
mod fireball_slowdown;
mod high_low_block;
mod jump_attacks;
mod lenient_commands;
mod real_second_timer;
mod recovery_buffer;
mod walk_cancel;

pub use recovery_buffer::KeptButton;

use crate::config::{AirCorrection, OptionalFixes};
use crate::fighter::Bus;
use crate::fighter_data::{Command, MOST_COMMANDS};
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::layout::{KEN_MOVES, RYU_MOVES};
use crate::fighters::values::Move;
use crate::hits::attacks::Height;
use crate::inputs::buttons::{ButtonLatch, LatchStep};

/// What the rules keep from frame to frame. Each place is for P1, P2 and
/// the CPU's fighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RulesState {
    /// The press the recovery input buffer keeps
    /// ([`OptionalFixes::recovery_input_buffer`]).
    pub recovery_buffer: [Option<KeptButton>; 3],
    /// Whether the strength pressed, a punch's and a kick's for each, came
    /// from a button's release, kept while attacks on the press are on
    /// ([`OptionalFixes::positive_edge_attacks`]); only specials on the
    /// release mark one ([`OptionalFixes::negative_edge_specials`]).
    pub release_marks: [bool; 6],
    /// The frames since the last direction of a finished command was let
    /// go, in the order of the trackers
    /// ([`OptionalFixes::lenient_command_trackers`]).
    pub tracker_release_age: [[u8; MOST_COMMANDS]; 3],
    /// The way an early or a late jump attack still has to go, in its two
    /// halves ([`OptionalFixes::anytime_jump_attacks`]).
    pub air_corrections: [[AirCorrection; 2]; 3],
    /// The frames the fighter has been in his attack, which the CPU waits
    /// for ([`OptionalFixes::fair_cpu_and_sagat_scaling`]).
    pub attack_frames: [u8; 3],
}

crate::canonical::canonical_struct!(RulesState, "RulesState.v4", {
    recovery_buffer, release_marks, tracker_release_age, air_corrections, attack_frames,
});

impl RulesState {
    /// Forget what belongs to the rules that are off.
    pub(crate) fn drop_unused(&mut self, fixes: &OptionalFixes) {
        let new = Self::default();
        if !fixes.recovery_input_buffer {
            self.recovery_buffer = new.recovery_buffer;
        }
        if !fixes.positive_edge_attacks {
            self.release_marks = new.release_marks;
        }
        if !fixes.lenient_command_trackers {
            self.tracker_release_age = new.tracker_release_age;
        }
        if !fixes.anytime_jump_attacks {
            self.air_corrections = new.air_corrections;
        }
        if !fixes.fair_cpu_and_sagat_scaling {
            self.attack_frames = new.attack_frames;
        }
    }
}

impl Bus<'_> {
    /// A round's fight begins, as the original forgets the buttons pressed
    /// before it: a kept press is forgotten too.
    pub(crate) fn rules_round_begins(&mut self) {
        self.forget_kept_buttons();
    }

    /// A button's level is read: with attacks on the press, the rule steps
    /// the latch in place of the original.
    pub(crate) fn rules_button_read(&mut self, latch: ButtonLatch, button: u8) -> Option<LatchStep> {
        self.fixes.positive_edge_attacks.then(|| self.step_on_press(latch, button))
    }

    /// A player's strengths are forgotten: so is which a release gave.
    pub(crate) fn rules_strengths_forgotten(&mut self, id: PlayerId) {
        if self.fixes.positive_edge_attacks {
            self.clear_release_marks(id);
        }
    }

    /// A command is tracked for a frame: whether a rule tracked it, in
    /// place of the original.
    pub(crate) fn rules_tracks_command(&mut self, id: PlayerId, k: usize, command: &Command, direction: u8) -> bool {
        if !self.fixes.lenient_command_trackers {
            return false;
        }
        self.track_leniently(id, k, command, direction);
        true
    }

    /// A command ends.
    pub(crate) fn rules_command_ends(&mut self, id: PlayerId, k: usize) {
        if self.fixes.lenient_command_trackers {
            let slot = self.place_of(id);
            self.rules.tracker_release_age[slot][k] = 0;
        }
    }

    /// A crouched command ends: whether a rule ended it, in place of the
    /// original, which keeps its stage.
    pub(crate) fn rules_crouched_command_ends(&mut self, id: PlayerId, k: usize) -> bool {
        if !self.fixes.lenient_command_trackers {
            return false;
        }
        self.clear_command(id, k);
        true
    }

    /// A person's commands have been followed for the frame.
    pub(crate) fn rules_commands_followed(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        self.forget_released_strengths(id, me, held);
    }

    /// A frame in which the player's fighter cannot act.
    pub(crate) fn rules_cannot_act(&mut self, id: PlayerId, me: FighterSlot, held: u8) {
        self.keep_button(id, me, held);
    }

    /// A frame in which the player's fighter can act, before his stick and
    /// buttons are: the stick to act on.
    pub(crate) fn rules_can_act(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> u8 {
        self.forget_released_strengths(id, me, held);
        self.take_kept_button(id, me, held)
    }

    /// A button picks the player's attack: the special a rule fires in its
    /// place, if any.
    pub(crate) fn rules_attack_picked(&self, id: PlayerId, me: FighterSlot, button: Button) -> Option<Move> {
        self.fixes.lenient_command_trackers.then(|| self.lenient_special(id, me, button)).flatten()
    }

    /// A move begins from the player's walk, which ends his commands fired
    /// walking: with lenient commands, his crouched ones too.
    pub(crate) fn rules_move_from_walk(&mut self, id: PlayerId) {
        if self.fixes.lenient_command_trackers {
            self.clear_firing(id, &[crate::fighter_data::Fires::DownForward]);
        }
    }

    /// The player has acted on his stick and buttons.
    pub(crate) fn rules_has_acted(&mut self, id: PlayerId) {
        if self.fixes.positive_edge_attacks {
            self.clear_release_marks(id);
        }
    }

    /// The player's frame of input is done. The original forgets his
    /// strengths when he is in an attack; with attacks on the press, also
    /// when he is hit or held by a guard.
    pub(crate) fn rules_input_done(&mut self, id: PlayerId, me: FighterSlot) {
        if self.fixes.positive_edge_attacks && self.is_in_recovery_or_stun(me) {
            self.clear_latches(id);
        }
    }

    /// A fighter's move begins, by his player's table of moves as the ROM
    /// has it (0 for one from outside the ROM).
    pub(crate) fn rules_move_begins(&mut self, e: FighterSlot, id: PlayerId, moves: u32, mv: Move) {
        self.rules_flight_ends(id);
        self.forget_attack_frames(id);
        let people = id.is_person() && matches!(moves, RYU_MOVES | KEN_MOVES);
        self.walk_back_in_place(e, people, mv);
        self.guard_keeps_boxes(e, moves, mv);
        self.crouch_before_jump(e, people, mv);
    }

    /// A frame of a move is loaded, by its place in the ROM.
    pub(crate) fn rules_frame_loads(&mut self, e: FighterSlot, frame: u32) {
        self.guard_frame_keeps_boxes(e, frame);
    }

    /// A frame of the fighter's move runs: whether a rule ran it, in place
    /// of the original.
    pub(crate) fn rules_move_runs(&mut self, me: FighterSlot, other: FighterSlot) -> bool {
        self.fixes.anytime_jump_attacks && self.try_anytime_jump_attack(me, other)
    }

    /// The fighter has moved for the frame.
    pub(crate) fn rules_fighter_moved(&mut self, me: FighterSlot) {
        self.correct_air_attack(me);
    }

    /// The fighter's way through the air ends: he lands, is hit, or his
    /// move ends or another begins.
    pub(crate) fn rules_flight_ends(&mut self, id: PlayerId) {
        self.end_air_corrections(id);
    }

    /// A fighter's move ends.
    pub(crate) fn rules_move_ends(&mut self, me: FighterSlot) {
        self.guard_ends_without_wait(me);
    }

    /// Whether the fighter, in a frame of his walk the original holds him
    /// to, may leave it.
    pub(crate) fn rules_walk_may_end(&self, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        self.cancels_walk(me) || self.guards_from_walk(me, other, held)
    }

    /// The fighter guards from his walk: whether his commands and buttons
    /// are kept, as a rule keeps them.
    pub(crate) fn rules_guard_from_walk(&self) -> bool {
        self.keeps_commands_in_guard()
    }

    /// Whether the other's attack is one to guard from, standing or low, as
    /// a rule has it.
    pub(crate) fn rules_attacked_from(&self, other: FighterSlot, low: bool) -> Option<bool> {
        self.attacked_by_height(other, low)
    }

    /// Whether a rule's guard stops a player's attack of this height.
    pub(crate) fn rules_guard_stops(&self, other: FighterSlot, height: Height) -> bool {
        self.low_guard_stops(other, height)
    }

    /// Whether the fighter guards against an attack of the CPU's, as a rule
    /// has it.
    pub(crate) fn rules_guards_against_cpu(
        &self,
        me: FighterSlot,
        other: FighterSlot,
        guard: Option<Height>,
    ) -> Option<bool> {
        self.guards_cpu_by_height(me, other, guard)
    }

    /// Whether the fighter guards a shuriken.
    pub(crate) fn rules_guards_shuriken(&self, other: FighterSlot) -> bool {
        self.guards_shuriken_too(other)
    }

    /// A fighter's frame runs.
    pub(crate) fn rules_fighter_runs(&mut self, me: FighterSlot) {
        self.count_attack_frames(me);
    }

    /// The CPU is set up for a fight.
    pub(crate) fn rules_cpu_set_up(&mut self) {
        self.scale_thailand();
    }

    /// Whether the CPU sees that the other attacks: at once, as the
    /// original sees it, or after a rule's delay.
    pub(crate) fn rules_cpu_sees_attack(&self, other: FighterSlot) -> bool {
        self.has_had_time_to_react(other)
    }

    /// Whether the fighter guards an attack of the CPU's that has no guard.
    pub(crate) fn rules_guards_unguarded(&self, other: FighterSlot) -> bool {
        self.guards_the_unguarded(other)
    }

    /// What a guarded special takes of the player's health.
    pub(crate) fn rules_guarded_damage(&self, target: PlayerId, quarters: u8) -> u8 {
        self.chip(target, quarters)
    }

    /// Whether the fight slows down after the fighter's projectile hits.
    pub(crate) fn rules_fight_slows(&self, me: FighterSlot) -> bool {
        self.slows_after_projectile(me)
    }

    /// The round's timer steps: the frames of its unit, less one, as a rule
    /// has it.
    pub(crate) fn rules_time_step(&self) -> Option<u8> {
        self.seconds_step()
    }

    /// The match is tied after its rounds: whether a rule plays it on, from
    /// the round given.
    pub(crate) fn rules_match_tied(&mut self, last_round: u8) -> bool {
        self.decides_tie(last_round)
    }

    /// A frame in which the player's fighter is knocked out.
    pub(crate) fn rules_knocked_out(&mut self, id: PlayerId) {
        self.clear_recovery_buffer(id);
    }
}
