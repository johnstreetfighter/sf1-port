//! Our rules: a layer the engine calls at named points, in place of checks
//! inside the 1987 routines (ADR-0042). The layer keeps its own state,
//! saved and hashed with the game's. With no rule on, a point does nothing
//! and the fight is the 1987 fight.
//!
//! The points, each a method here:
//! - a round is set up, each fighter's health full, before the walk-in
//!   ([`Bus::rules_round_set_up`]), and a round's fight begins
//!   ([`Bus::rules_round_begins`]);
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
//! - the round's timer steps ([`Bus::rules_time_step`]), what a time over
//!   weighs each fighter by ([`Bus::rules_time_over_health`]), and the
//!   match is tied after its rounds ([`Bus::rules_match_tied`]);
//! - a frame of the fight's inputs begins ([`Bus::rules_inputs_begin`]),
//!   and whether a player's fighter is held in his guard
//!   ([`Bus::rules_holds_guard`]);
//! - a fighter's stream comes to an entry that may hold it
//!   ([`Bus::rules_stream_holds`]), and whether his fireball waits to be
//!   thrown ([`Bus::rules_throw_waits`]);
//! - a fighter's attack touches the other ([`Bus::rules_attack_connects`]),
//!   the other guards it ([`Bus::rules_attack_guarded`]) or is struck and
//!   goes into his reaction ([`Bus::rules_hit_reacts`]), and what a hit
//!   takes of his health ([`Bus::rules_hit_damage`]);
//! - the CPU begins a deed ([`Bus::rules_cpu_deed`]);
//! - a player's input comes before whether his fighter can act
//!   ([`Bus::rules_input_before_acting`]);
//! - a fighter is moved off the stage's end ([`Bus::rules_pushed_off_the_end`]);
//! - he walks forward or back, before his buttons pick his attack: whether a
//!   rule begins a move in its place ([`Bus::rules_walk_attack`]);
//! - a fighter's stream calls one of his own ([`Bus::rules_own_call`]), and
//!   whether a frame is drawn the other way ([`Bus::rules_frame_mirrored`]);
//! - whether two fighters pass through each other's bodies
//!   ([`Bus::rules_bodies_pass`]);
//! - in a line-up, whether a fighter keeps his opponent, whoever else is
//!   nearer ([`Bus::rules_opponent_held`]);
//! - whether the other guards a Shoryuken ([`Bus::rules_guards_shoryuken`]),
//!   and a Shoryuken or a Tatsumaki connects
//!   ([`Bus::rules_rising_special_connects`]);
//! - what a hit takes from a damage entry ([`Bus::rules_entry_damage`]), a
//!   fighter's own projectile ([`Bus::rules_own_projectile_damage`]) and an
//!   attack of the CPU's ([`Bus::rules_cpu_damage`]), and whether a guarded
//!   special chips the same in every country ([`Bus::rules_chips_alike`]);
//! - a button in the walk with the stick to the left: whether a special
//!   fired back, its command done too, takes over the button's own
//!   ([`Bus::rules_back_special_takes_over`]).
//!
//! A rule is a module here, its state a field of [`RulesState`]. It is
//! switched on by the match's configuration.

mod balance;
mod button_edges;
pub(crate) mod cancels;
mod chip_death;
mod fair_cpu;
mod fireball_slowdown;
mod high_low_block;
mod jump_attacks;
mod lenient_commands;
mod real_second_timer;
mod recovery_buffer;
pub(crate) mod sub_hp;
mod throws;
pub mod true_combos;
mod walk_cancel;

pub use recovery_buffer::KeptButton;
pub use true_combos::Combo;
pub use cancels::{CancelWindows, SpecialPress};
pub use throws::ThrowState;
pub(crate) use true_combos::Struck;

use crate::config::{AirCorrection, OptionalFixes};
use crate::fighter_data::At;
use crate::fighters::data::Step;
use crate::routines::StreamRoutine;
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
    /// The stun, the hits and what connected of true combos
    /// ([`OptionalFixes::true_combos`]).
    pub combo: Combo,
    /// Each fighter's cancel window ([`OptionalFixes::cancels`]).
    pub cancels: CancelWindows,
    /// Each fighter's throw ([`OptionalFixes::throws`]).
    pub throws: ThrowState,
    /// Whether the Shoryuken or the Tatsumaki the fighter is in has
    /// connected, guarded or not, so that it hits no more
    /// ([`OptionalFixes::balanced_roster`]).
    pub rising_special_connected: [bool; 3],
    /// Whether the player, seated in a style, is kept at one sub-HP: a
    /// guarded special the balanced roster kept from knocking him out left
    /// him one, where his health keeps a quarter (`sub_hp`). Each place is
    /// the player's own.
    pub kept_at_one_sub_hp: [bool; 3],
}

crate::canonical::canonical_struct!(RulesState, "RulesState.v9", {
    recovery_buffer, release_marks, tracker_release_age, air_corrections, attack_frames, combo, cancels, throws,
    rising_special_connected, kept_at_one_sub_hp,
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
        if !fixes.true_combos {
            self.combo = new.combo;
        }
        if !fixes.throws {
            self.throws = new.throws;
        }
        if !fixes.balanced_roster {
            self.rising_special_connected = new.rising_special_connected;
            self.kept_at_one_sub_hp = new.kept_at_one_sub_hp;
        }
        if !fixes.cancels {
            self.cancels = new.cancels;
            for kept in self.recovery_buffer.iter_mut().flatten() {
                kept.special_press = None;
            }
        }
    }
}

impl Bus<'_> {
    /// A round is set up, each fighter's health full again: no one is kept
    /// at one sub-HP.
    pub(crate) fn rules_round_set_up(&mut self) {
        self.rules.kept_at_one_sub_hp = Default::default();
    }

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
        self.crouch_before_jump(e, id, mv);
        self.combo_move_begins(e, mv);
        self.cancel_closes(e);
        self.balance_move_begins(e, id, mv);
    }

    /// A frame of a move is loaded, at `frame`, before the fighter is
    /// turned to where he faces. The balanced roster's boxes, holds and
    /// flags stand over what the guards and the throws made of it, and what
    /// true combos make of it over all of that, as in the translation.
    pub(crate) fn rules_frame_loads(&mut self, e: FighterSlot, frame: At) {
        // The guards key on the 1987 frames; a place is none of them.
        self.guard_frame_keeps_boxes(e, frame.address());
        self.throw_frame_loads(e);
        self.balance_frame(e, frame);
        self.combo_frame_loads(e, frame);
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
        self.combo_move_ends(me);
        self.cancel_closes(me);
        self.throw_move_ends(me);
    }

    /// Whether the fighter, in a frame of his walk the original holds him
    /// to, may leave it.
    pub(crate) fn rules_walk_may_end(&self, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        self.cancels_walk(me) || self.guards_from_walk(me, other, held)
    }

    /// The fighter guards from his walk: whether his commands and buttons
    /// are kept, as a rule keeps them.
    pub(crate) fn rules_guard_from_walk(&self) -> bool {
        self.keeps_commands_in_guard() || self.left_guard_keeps_commands()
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
    pub(crate) fn rules_guarded_damage(&mut self, target: PlayerId, quarters: u8) -> u8 {
        let taken = self.chip(target, quarters);
        self.sub_hp_taken(target, taken, taken < quarters);
        taken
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

    /// A frame of the fight's inputs begins, before any player's.
    pub(crate) fn rules_inputs_begin(&mut self) {
        self.count_down_stun();
        self.count_down_throws();
    }

    /// Whether the player's fighter is held in his guard this frame, his
    /// stick and buttons not acted on, as a frame he cannot act in.
    pub(crate) fn rules_holds_guard(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> bool {
        let holds = self.combo_holds_guard(id, me, held);
        if holds {
            self.rules_cannot_act(id, me, held);
        }
        holds
    }

    /// The fighter's stream has come to `step`: whether a rule holds it
    /// there this frame.
    pub(crate) fn rules_stream_holds(&self, me: FighterSlot, step: &Step) -> bool {
        self.reaction_holds(me, step)
    }

    /// Whether the fighter's stream waits to call `routine`, which throws his
    /// fireball: it stops there, to call it again the next frame.
    pub(crate) fn rules_throw_waits(&mut self, me: FighterSlot, other: FighterSlot, routine: StreamRoutine) -> bool {
        self.fixes.true_combos && self.fireball_waits(me, other, routine)
    }

    /// The fighter's attack has touched the other, guarded or not.
    pub(crate) fn rules_attack_connects(&mut self, me: FighterSlot) {
        self.combo_connects(me);
        self.cancel_opens(me);
    }

    /// The other guards an attack of `me`'s.
    pub(crate) fn rules_attack_guarded(&mut self, me: FighterSlot, other: FighterSlot) {
        self.combo_guarded(me, other);
    }

    /// The other, struck by `me`, has gone into his reaction.
    pub(crate) fn rules_hit_reacts(&mut self, me: FighterSlot, other: FighterSlot, struck: Struck) {
        self.combo_reacts(me, other, struck);
        self.cancel_closes(other);
    }

    /// The player's input, before whether his fighter can act: whether he
    /// techs a throw, or a rule cancels his move into a special, which is
    /// then begun.
    pub(crate) fn rules_input_before_acting(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        self.throw_teched(id, me, other, held) || self.cancel_taken(id, me, other, held)
    }

    /// What a time over weighs each player by: their sub-HP while both are
    /// seated in a style, else their health.
    pub(crate) fn rules_time_over_health(&self, one: PlayerId, other: PlayerId) -> (u32, u32) {
        self.time_over_health(one, other)
    }

    /// What a hit that is not guarded takes of the player's health.
    pub(crate) fn rules_hit_damage(&mut self, target: PlayerId, quarters: u8) -> u8 {
        let taken = self.combo_damage(target, quarters);
        self.sub_hp_taken(target, taken, false);
        taken
    }

    /// The CPU's fighter begins a deed.
    pub(crate) fn rules_cpu_deed(&mut self, me: FighterSlot) {
        self.combo_deed_begins(me);
    }

    /// The fighter was moved `by` off the stage's end, his frame's step
    /// being `step`.
    pub(crate) fn rules_pushed_off_the_end(&mut self, me: FighterSlot, by: i16, step: i8) {
        self.pushed_off_the_end(me, by, step);
    }

    /// The player walks forward or back, `toward`, before his buttons pick
    /// his attack, each button's special `ready` or not: whether a rule
    /// begins a move in its place, a throw.
    pub(crate) fn rules_walk_attack(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, toward: u8, ready: [bool; 2]) -> bool {
        self.walk_throws(id, me, other, toward, ready)
    }

    /// The fighter's stream calls `call`, one of his own: how his move goes
    /// on, where a rule does the call.
    pub(crate) fn rules_own_call(&mut self, me: FighterSlot, other: FighterSlot, call: crate::fighter_data::OwnCall) -> Option<crate::fighters::Resume> {
        self.throw_call(me, other, call)
    }

    /// Whether the frame at `frame` is drawn the other way from the
    /// fighter's facing: a throw's drawn turned away.
    pub(crate) fn rules_frame_mirrored(&self, e: FighterSlot, frame: At) -> bool {
        self.shows_turned_away(e, frame)
    }

    /// Whether the fighter keeps the opponent he has, whoever else on the
    /// other side is nearer: one held in a throw.
    pub(crate) fn rules_opponent_held(&self, me: FighterSlot) -> bool {
        self.held_in_throw(me)
    }

    /// Whether the two pass through each other's bodies, one carried over
    /// the other by a throw.
    pub(crate) fn rules_bodies_pass(&self, me: FighterSlot, other: FighterSlot) -> bool {
        self.carried_over(me, other)
    }

    /// A frame in which the player's fighter is knocked out.
    pub(crate) fn rules_knocked_out(&mut self, id: PlayerId) {
        self.clear_recovery_buffer(id);
    }

    /// Whether the other guards a Shoryuken, which the original's cannot be.
    pub(crate) fn rules_guards_shoryuken(&self, other: FighterSlot) -> bool {
        self.guards_a_shoryuken(other)
    }

    /// A Shoryuken or a Tatsumaki of the fighter's connects, guarded or not.
    /// It is apart from his attack's touching the other
    /// ([`Bus::rules_attack_connects`]): a Tatsumaki that passes through a
    /// fighter already struck touches him without connecting, as in the
    /// translation.
    pub(crate) fn rules_rising_special_connects(&mut self, me: FighterSlot) {
        self.rising_special_connects(me);
    }

    /// What a hit from the damage entry at `entry` of the fighter at `me`'s
    /// takes, guarded or not: `quarters`, the entry's, as a rule has it.
    pub(crate) fn rules_entry_damage(&self, me: FighterSlot, entry: u32, guarded: bool, quarters: u8) -> u8 {
        self.balanced_entry_damage(me, entry, guarded, quarters)
    }

    /// What a hit of a fighter's own projectile takes, guarded or not:
    /// `quarters`, its entry's, as a rule has it.
    pub(crate) fn rules_own_projectile_damage(&self, guarded: bool, quarters: u8) -> u8 {
        self.balanced_own_projectile_damage(guarded, quarters)
    }

    /// What a hit of the CPU's attack with the behaviour `routine` takes,
    /// in the inner box or not: `quarters`, its entry's, as a rule has it.
    pub(crate) fn rules_cpu_damage(&self, me: FighterSlot, routine: crate::routines::AttackRoutine, inner: bool, quarters: u8) -> u8 {
        self.balanced_cpu_damage(me, routine, inner, quarters)
    }

    /// Whether a guarded special chips the same in every country, as the
    /// original's does between two players.
    pub(crate) fn rules_chips_alike(&self) -> bool {
        self.chips_alike()
    }

    /// A button in the walk with the stick to the left: whether a special
    /// fired back, its command done too, takes over the button's own, as
    /// the original's does.
    pub(crate) fn rules_back_special_takes_over(&self) -> bool {
        !self.left_walk_keeps_its_special()
    }
}
