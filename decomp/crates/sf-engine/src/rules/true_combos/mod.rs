//! True combos (`OptionalFixes::true_combos`): a fighter in a hit reaction
//! on the ground can be hit again. In the ROM every reaction frame cannot
//! be hit and has no hurtbox, so nothing hits him until its stream ends,
//! and the stream's length is the hitstun; a guard costs nothing, and the
//! guarding fighter can act on any frame.
//!
//! With the rule:
//! - A hit that puts a fighter with health left in a reaction on the
//!   ground starts a reaction that can be combo'd: its frames can be hit,
//!   with the hurtboxes measured for them ([`reaction_boxes`]), and it lasts
//!   the hitstun of what struck him ([`stun`]), its first frame held longer
//!   or its stream cut short to fit. A reaction in the air, a knock-out and
//!   the reaction a guarded special gives stay as the ROM has them.
//! - A guarded attack holds a person's guard for its blockstun: he can turn
//!   it high or low, nothing else. The CPU's guards are its own.
//! - A move that has connected hits no more until another begins.
//! - A combo's damage is scaled by its hits ([`scaled`]).
//! - A Hadoken's fireball waits for the reaction its last one gave to end,
//!   so fireballs do not combo into each other.
//! - A fighter in a reaction from a melee hit whose knock-back the stage's
//!   end stops pushes his attacker back by what is left of it.
//!
//! A stun of `n` frames set on frame `h` ends at the start of frame `h + n`:
//! it is counted down once a frame before the inputs, so the fighter can act
//! on frame `h + n`.
//!
//! Copied from sf1-port's `crates/sf-engine/src/combo/mod.rs` and the true
//! combos' gates in its `fighter.rs`.

pub mod reaction_boxes;
mod stun;

pub use stun::{level, scaled, Class, Stun, PROJECTILE};

use crate::fighter::Bus;
use crate::fighter_data::At;
use crate::fighters::data::Step;
use crate::fighters::input::pad;
use crate::fighters::layout::{frame, CALL_SIZE};
use crate::fighters::player::PlayerId;
use crate::fighters::state::{FighterSlot, HitBox};
use crate::fighters::values::{FrameFlags, Move, State};
use crate::flow::state::GameMode;
use crate::read::TournamentFighter;
use crate::state::GameState;
use crate::routines::{Handler, StreamRoutine};

/// The stun of move `mv` at strength `strength` (1 light, 2 medium, 3
/// heavy, or a latched strength) by `fighter`: his row, or else its class's.
pub fn stun(fighter: Option<TournamentFighter>, mv: u8, strength: u8) -> Stun {
    stun::move_stun(fighter, mv, stun::level(strength))
}

/// What struck a fighter, for the hitstun it gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Struck {
    /// An attack of a fighter's own frames.
    Melee,
    /// A projectile, unguarded.
    Projectile,
    /// A guarded special's chip: the ROM's reaction.
    Chip,
}

impl Struck {
    /// A projectile, guarded or not.
    pub(crate) fn projectile(guarded: bool) -> Self {
        if guarded {
            Struck::Chip
        } else {
            Struck::Projectile
        }
    }
}

/// What true combos keep, for P1, P2 and the CPU's fighter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Combo {
    /// Frames left of a reaction that can be combo'd (0: none).
    pub hitstun: [u8; 3],
    /// That reaction's first frame has not loaded yet: it is held longer
    /// when it does, so the reaction's pose lasts the stun.
    pub fresh: [bool; 3],
    /// Frames left of blockstun (0: none).
    pub blockstun: [u8; 3],
    /// The hits on the fighter in the combo running, for its scaling.
    pub hits: [u8; 3],
    /// The fighter's attack has connected, guarded or not, since his move
    /// began.
    pub connected: [bool; 3],
    /// The reaction running came from a melee hit: the stage's end behind
    /// him pushes his attacker back.
    pub melee_reaction: [bool; 3],
    /// It came from a projectile: his thrower's next fireball waits for it.
    pub projectile_reaction: [bool; 3],
}

crate::canonical::canonical_struct!(Combo, "Combo.v1", {
    hitstun, fresh, blockstun, hits, connected, melee_reaction, projectile_reaction,
});

/// The player's place in the rule's state. Both fighters of a fight have
/// one of their own: P1's is 0 and P2's 1, and the CPU takes the one the
/// person beside him leaves free; in a line-up, each player has his own.
/// (The other rules' places, `Bus::place_of`, let the CPU share P2's, as
/// their counts are a person's only.)
pub(crate) fn place(game: &GameState, id: PlayerId) -> usize {
    match (game.lineup, id) {
        (Some(_), _) => id.index(),
        (None, PlayerId::P1) => 0,
        (None, PlayerId::P2) => 1,
        (None, PlayerId::Cpu) => usize::from(game.play.mode != GameMode::P2VsCpu),
    }
}

/// The hit reactions, from move `0x30` up to the knock-outs.
const REACTIONS: std::ops::Range<u8> = 0x30..0x40;
/// A knock-back the stage's end stops is handed on only where the
/// camera cannot scroll: at either end of the stage.
const CAMERA_SPAN: std::ops::RangeInclusive<i32> = 0..=0x180;
/// The longest stream the rule looks along, in entries.
const LONGEST_STREAM: usize = 64;

/// The hurtboxes of reaction frame `frame` ([`reaction_boxes`]), the
/// inner one's and the outer one's, facing right.
fn frame_boxes(frame: u32) -> Option<[u8; 8]> {
    let table = reaction_boxes::REACTION_BOXES;
    table.binary_search_by_key(&frame, |&(at, _)| at).ok().map(|i| table[i].1)
}

/// A box of four of the table's bytes.
fn hit_box(bytes: &[u8]) -> HitBox {
    HitBox::of([bytes[0], bytes[1], bytes[2], bytes[3]].map(|b| b as i8))
}

impl Bus<'_> {
    fn combo_place_of(&self, id: PlayerId) -> usize {
        place(&self.game, id)
    }

    fn combo_place(&self, e: FighterSlot) -> usize {
        self.combo_place_of(self.player_of(e))
    }

    /// Whether the fighter is in a reaction that can be combo'd.
    pub(super) fn combo_reacting(&self, e: FighterSlot) -> bool {
        self.fixes.true_combos && self.rules.combo.hitstun[self.combo_place(e)] != 0
    }

    fn in_reaction(&self, e: FighterSlot) -> bool {
        REACTIONS.contains(&self.fighter(e).mv.0)
    }

    /// The stun of the move the fighter is in.
    fn move_stun_of(&self, me: FighterSlot) -> Stun {
        let loaded = self.loaded(me);
        let fighter = loaded.and_then(|loaded| loaded.data.fighter);
        let f = self.fighter(me);
        let at = loaded.and_then(|loaded| loaded.place_of(f.stream));
        let second = self.balanced(me).second_strike_at(f.mv, at).filter(|_| self.fixes.balanced_roster);
        match second {
            Some(s) => Stun { hit: s.hit, block: s.block },
            None => stun(fighter, f.mv.0, f.strength),
        }
    }

    /// Once a fight frame, before the inputs: each fighter's stun is
    /// counted down, and a reaction whose hitstun has run out ends. A
    /// person's move ends, so he can act this frame; the CPU's stream goes to
    /// its end, where it decides what to do next this frame.
    pub(super) fn count_down_stun(&mut self) {
        if !self.fixes.true_combos {
            return;
        }
        for id in self.sides() {
            let (e, _) = self.player_entities(id);
            let s = self.combo_place_of(id);
            let c = &mut self.rules.combo;
            c.blockstun[s] = c.blockstun[s].saturating_sub(1);
            if c.hitstun[s] == 0 {
                continue;
            }
            c.hitstun[s] -= 1;
            if c.hitstun[s] != 0 {
                continue;
            }
            c.fresh[s] = false;
            if !self.fighter(e).is_busy() || !self.in_reaction(e) {
                continue;
            }
            if id.is_person() {
                self.end_move(e);
            } else {
                let end = self.stream_end(e, self.fighter(e).stream);
                let fighter = self.fighter_mut(e);
                fighter.stream = end;
                fighter.hold_left = 0;
                fighter.repeats = 0;
            }
        }
    }

    /// The entry that ends the stream at `at`: its end, or the CPU's call
    /// to decide what next, which a reaction of the CPU's ends with.
    fn stream_end(&self, me: FighterSlot, mut at: At) -> At {
        for _ in 0..LONGEST_STREAM {
            match self.step_ahead(me, at) {
                Step::End => return at,
                Step::Call { routine, .. } if is_follow_up(routine) => return at,
                Step::GoTo(target) => at = target,
                Step::Call { .. } | Step::Own(_) => at = at.after(CALL_SIZE),
                Step::Frame => at = at.after(frame::SIZE),
            }
        }
        at
    }

    /// The frames the stream at `at` shows, up to its end.
    fn stream_frames(&self, me: FighterSlot, mut at: At) -> u16 {
        let mut frames: u16 = 0;
        for _ in 0..LONGEST_STREAM {
            match self.step_ahead(me, at) {
                Step::End => break,
                Step::Call { routine, .. } if is_follow_up(routine) => break,
                Step::GoTo(target) => at = target,
                Step::Call { .. } | Step::Own(_) => at = at.after(CALL_SIZE),
                Step::Frame => {
                    let (f, _) = self.frame_ahead(me, at);
                    frames = frames.saturating_add(shows(f.hold, f.repeats));
                    at = at.after(frame::SIZE);
                }
            }
        }
        frames
    }

    /// The fighter's stream has come to `step`: a reaction that can be
    /// combo'd holds its last frame through its hitstun.
    pub(super) fn reaction_holds(&self, me: FighterSlot, step: &Step) -> bool {
        let ends = match step {
            Step::End => true,
            Step::Call { routine, .. } => is_follow_up(*routine),
            _ => false,
        };
        ends && self.game.play.scene.fights() && self.combo_reacting(me)
    }

    /// A frame of the fighter's move, loaded at `at`, is about to show. In
    /// a reaction that can be combo'd its frames can be hit, with their own
    /// hurtboxes, and its first is held longer if the stream is shorter than
    /// the hitstun.
    /// A move that has connected hits no more.
    pub(super) fn combo_frame_shows(&mut self, e: FighterSlot, at: At) {
        if !self.fixes.true_combos {
            return;
        }
        let s = self.combo_place(e);
        if self.rules.combo.hitstun[s] != 0 && self.in_reaction(e) {
            let boxes = frame_boxes(at.address());
            if let Some(boxes) = boxes {
                let fighter = self.fighter_mut(e);
                fighter.inner = hit_box(&boxes[..4]);
                fighter.outer = hit_box(&boxes[4..]);
                fighter.flags = fighter.flags.without(FrameFlags::SAFE);
            }
            if self.rules.combo.fresh[s] {
                self.rules.combo.fresh[s] = false;
                let f = self.fighter(e);
                let rest = shows(f.hold, f.repeats).saturating_add(self.stream_frames(e, at.after(frame::SIZE)));
                let left = u16::from(self.rules.combo.hitstun[s]);
                if left > rest {
                    let hold = u16::from(self.fighter(e).hold_left) + (left - rest);
                    self.fighter_mut(e).hold_left = hold.min(0xff) as u8;
                }
            }
        }
        if self.rules.combo.connected[s] {
            let flags = &mut self.fighter_mut(e).flags;
            *flags = flags.without(FrameFlags::CAN_HIT);
        }
    }

    /// A new move has not connected, and the reaction or the blockstun it
    /// was in is over; a guard turned high or low keeps its blockstun.
    pub(super) fn combo_move_begins(&mut self, e: FighterSlot, mv: Move) {
        if !self.fixes.true_combos {
            return;
        }
        let s = self.combo_place(e);
        let c = &mut self.rules.combo;
        c.connected[s] = false;
        c.hitstun[s] = 0;
        c.fresh[s] = false;
        c.melee_reaction[s] = false;
        c.projectile_reaction[s] = false;
        if !matches!(mv, Move::GUARD | Move::LOW_GUARD) {
            c.blockstun[s] = 0;
        }
    }

    /// A move has ended: whatever ended, a reaction is over, and the next
    /// attack has not connected.
    pub(super) fn combo_move_ends(&mut self, e: FighterSlot) {
        if self.fixes.true_combos {
            let s = self.combo_place(e);
            let c = &mut self.rules.combo;
            c.hitstun[s] = 0;
            c.fresh[s] = false;
        }
        self.combo_deed_begins(e);
    }

    /// The CPU begins a deed, which starts no move of a person's: its next
    /// attack has not connected.
    pub(super) fn combo_deed_begins(&mut self, e: FighterSlot) {
        if self.fixes.true_combos {
            let s = self.combo_place(e);
            self.rules.combo.connected[s] = false;
        }
    }

    /// The fighter's attack has touched the other, guarded or not.
    pub(super) fn combo_connects(&mut self, me: FighterSlot) {
        if self.fixes.true_combos {
            let s = self.combo_place(me);
            self.rules.combo.connected[s] = true;
        }
    }

    /// The other is struck by `me` and goes into his reaction. One on the
    /// ground with health left can be combo'd for what struck him; any other
    /// is the ROM's. A hit ends his blockstun.
    pub(super) fn combo_reacts(&mut self, me: FighterSlot, other: FighterSlot, struck: Struck) {
        if !self.fixes.true_combos {
            return;
        }
        let stun = match struck {
            Struck::Melee => self.move_stun_of(me).hit,
            Struck::Projectile => PROJECTILE.hit,
            Struck::Chip => 0,
        };
        let f = self.fighter(other);
        let alive = f.state == State::RUNNING;
        let ground = f.action.0 & 7 != 1;
        let s = self.combo_place(other);
        let combo = alive && ground && stun != 0;
        let c = &mut self.rules.combo;
        c.hitstun[s] = if combo { stun } else { 0 };
        c.fresh[s] = combo;
        c.melee_reaction[s] = combo && struck == Struck::Melee;
        c.projectile_reaction[s] = combo && struck == Struck::Projectile;
        c.blockstun[s] = 0;
    }

    /// The other guards an attack of `me`'s: a person's guard takes the
    /// move's blockstun.
    pub(super) fn combo_guarded(&mut self, me: FighterSlot, other: FighterSlot) {
        if !self.fixes.true_combos || !self.player_of(other).is_person() {
            return;
        }
        let s = self.combo_place(other);
        self.rules.combo.blockstun[s] = self.move_stun_of(me).block;
    }

    /// The player's fighter in blockstun keeps his guard: it turns low with
    /// the stick down and back, high with it back. Whether he is held.
    pub(super) fn combo_holds_guard(&mut self, id: PlayerId, me: FighterSlot, held: u8) -> bool {
        if !self.fixes.true_combos || self.rules.combo.blockstun[self.combo_place_of(id)] == 0 {
            return false;
        }
        let mv = self.fighter(me).mv;
        if matches!(mv, Move::GUARD | Move::LOW_GUARD) {
            let back = if self.fighter(me).faces_left() { pad::RIGHT } else { pad::LEFT };
            let want = if held == back | pad::DOWN {
                Move::LOW_GUARD
            } else if held == back {
                Move::GUARD
            } else {
                mv
            };
            if want != mv {
                self.start_move(me, id, want);
            }
        }
        true
    }

    /// The damage a hit on `target` takes in a combo: the combo's next hit,
    /// if his reaction from the last is running; any other starts a count.
    pub(super) fn combo_damage(&mut self, target: PlayerId, damage: u8) -> u8 {
        if !self.fixes.true_combos {
            return damage;
        }
        let s = self.combo_place_of(target);
        let c = &mut self.rules.combo;
        let n = if c.hitstun[s] != 0 { c.hits[s].saturating_add(1) } else { 1 };
        c.hits[s] = n;
        scaled(damage, n)
    }

    /// Whether the fighter's Hadoken waits to throw: his last fireball's
    /// reaction on the other is still running. His stream then stops where
    /// it is, to throw the next frame.
    pub(super) fn fireball_waits(&mut self, me: FighterSlot, other: FighterSlot, routine: StreamRoutine) -> bool {
        let waits = routine == StreamRoutine::Hadoken
            && self.fighter(me).mv == Move::HADOKEN
            && self.combo_reacting(other)
            && self.rules.combo.projectile_reaction[self.combo_place(other)];
        if waits {
            self.fighter_mut(me).hold_left = 0;
        }
        waits
    }

    /// The fighter was moved `by` off the stage's end, his frame's step being
    /// `step`. In a reaction from a melee hit, what his knock-back could not
    /// go, up to its step, pushes his attacker back, where the camera cannot
    /// scroll.
    pub(super) fn pushed_off_the_end(&mut self, me: FighterSlot, by: i16, step: i8) {
        if by == 0 || step == 0 || !self.combo_reacting(me) || !self.rules.combo.melee_reaction[self.combo_place(me)] {
            return;
        }
        let (own, other) = self.player_entities(self.player_of(me));
        if own != me || other == me {
            return;
        }
        let push = by.signum() * by.abs().min(i16::from(step).abs());
        let camera = i32::from(self.game.view.camera);
        if CAMERA_SPAN.contains(&(camera - i32::from(push))) {
            return;
        }
        self.fighter_mut(other).shift_x(push as u16);
    }
}

/// The frames a frame shows, by its hold and its repeats.
fn shows(hold: u8, repeats: u8) -> u16 {
    (u16::from(hold) + 1) * (u16::from(repeats) + 1)
}

/// Whether a call is the CPU's, to decide what next.
fn is_follow_up(routine: Handler<StreamRoutine>) -> bool {
    routine == Handler::Named(StreamRoutine::CpuFollowUp)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Both fighters of a fight have places of their own, whoever plays
    /// them, so one's stun is never the other's.
    #[test]
    fn the_two_fighters_of_every_mode_have_places_of_their_own() {
        let mut game = GameState::default();
        for (mode, sides) in [
            (GameMode::Versus, [PlayerId::P1, PlayerId::P2]),
            (GameMode::P1VsCpu, [PlayerId::P1, PlayerId::Cpu]),
            (GameMode::P2VsCpu, [PlayerId::P2, PlayerId::Cpu]),
        ] {
            game.play.mode = mode;
            let [one, other] = sides.map(|id| place(&game, id));
            assert_ne!(one, other, "{mode:?}");
        }
    }
}
