//! Throws: forward or back with a heavy punch or kick, close to an opponent
//! who can be thrown, throws him ([`OptionalFixes::throws`]). The 1987 game
//! has none: the same press is the standing heavy attack, at any range.
//!
//! - **The throw.** A grounded fighter free to act who holds forward or
//!   back with a heavy punch or kick pressed, and whose special for that
//!   button is not ready, throws an opponent within [`RANGE`] pixels,
//!   middle to middle, who is on the ground, in his move, not safe from
//!   hits, not hit, thrown or getting up, in no stun, and past his throw
//!   invulnerability. The two are set [`GRAB_GAP`] apart, face each
//!   other, and start their throw's two moves, which the fighter's data
//!   holds (ADR-0059). Out of range, the heavy attack comes out as in 1987.
//! - **The crossing.** Ryu, Ken, Geki, Joe, Lee and Eagle carry the one
//!   thrown over to their other side, and so does any throw made with back
//!   held. The arc turns both, and the one thrown travels at
//!   [`CROSS_ARC_SPEED`] a step through the other's body.
//! - **The tech.** In the first frames of his being thrown, forward or back
//!   with a heavy punch or kick pressed breaks the throw: both stand, and
//!   are pushed [`TECH_PUSH`] apart, unhurt.
//! - **The slam, and getting up.** Otherwise he is slammed down for
//!   [`DAMAGE`], which can knock him out. If it does not, he gets up, and
//!   for [`WAKEUP_INVULN`] frames after he cannot be thrown.
//! - **In a line-up** (ADR-0043), a throw takes one target, the opponent
//!   it grabbed. From the grab until each is out of his throw's move, the
//!   two are each other's opponents, whoever else is nearer, even when a
//!   projectile lands. The one carried over passes through every body,
//!   pushing no one, and a throw's frames hit no one.
//!
//! The translation pushes a thrower back out of the corner only under the
//! later styles, so the 1987 style has no corner push.
//!
//! Copied from sf1-port's `crates/sf-engine/src/combo/throw.rs` and the
//! throws' gates in its `fighter.rs`.
//!
//! [`OptionalFixes::throws`]: crate::config::OptionalFixes::throws

use crate::fighter::Bus;
use crate::fighter_data::{At, Header, Place, StreamName, TournamentFighter};
use crate::fighters::input::pad;
use crate::fighters::player::{Button, PlayerId};
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, Facing, FrameFlags, Move, State};
use crate::fighters::Resume;
use crate::routines::Handler;

/// How far apart, middle to middle, the two may be for a throw.
pub(crate) const RANGE: u16 = 48;
/// How far apart the throw sets them.
pub(crate) const GRAB_GAP: u16 = 32;
/// How far across the one thrown goes a step, through the other's body,
/// in a throw that crosses over.
pub(crate) const CROSS_ARC_SPEED: i8 = 4;
/// The frames after the throw in which the one thrown can tech it.
pub(crate) const TECH_WINDOW: u8 = 7;
/// How far a tech pushes the two apart, between them.
pub(crate) const TECH_PUSH: u16 = 28;
/// What the slam takes of his health.
pub(crate) const DAMAGE: u8 = 6;
/// The frames after his getting up in which he cannot be thrown.
pub(crate) const WAKEUP_INVULN: u8 = 13;
/// His throwing's move (ADR-0059).
const THROW_MOVE: Move = Move(crate::fighter_data::THROW_MOVE);
/// His being thrown's move.
const THROWN_MOVE: Move = Move(crate::fighter_data::THROWN_MOVE);
/// His getting up's move, after the slam.
pub(crate) const GET_UP_MOVE: Move = Move(0x28);
/// The middles a throw or a tech sets the two between.
const BOUNDS: (u16, u16) = (0x70, 0x290);
/// The sound of a tech.
const TECH_SOUND: u16 = 6;
/// The sound of the slam.
const SLAM_SOUND: u16 = 9;
/// Where the slam's points are in the table of them.
const SLAM_POINTS: u32 = 0x4637e;
/// A strength latched by a heavy press.
const HEAVY: u8 = 0xfe;
/// The hit reactions' moves.
const REACTIONS: std::ops::RangeInclusive<u8> = 0x30..=0x3f;

/// Each fighter's throw, by his place in the rules' state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ThrowState {
    /// Frames left in which the one thrown can tech it, 0 when none.
    pub tech_window: [u8; 3],
    /// Frames left after his getting up in which he cannot be thrown.
    pub wakeup_invuln: [u8; 3],
    /// The throw on him crosses over to the thrower's other side, from the
    /// grab until the slam or the tech.
    pub crosses: [bool; 3],
}

crate::canonical::canonical_struct!(ThrowState, "ThrowState.v1", { tech_window, wakeup_invuln, crosses });

/// Whether `thrower`'s throw carries the other over to his other side:
/// with back held, every one does.
const fn crosses_over(thrower: Option<TournamentFighter>, back: bool) -> bool {
    use TournamentFighter::*;
    back || matches!(thrower, Some(Ryu | Ken | Geki | Joe | Lee | Eagle))
}

/// Whether the facing is to the right, as the original tests it: below the
/// left's value, a turn's bit and all.
fn faces_right(facing: Facing) -> bool {
    (facing.0 as i8) < Facing::LEFT.0 as i8
}

impl Bus<'_> {
    fn forget_strengths(&mut self, id: PlayerId) {
        for button in Button::BOTH {
            *self.player_mut(id).strength_mut(button) = 0;
        }
    }

    fn throw_place(&self, e: FighterSlot) -> usize {
        crate::rules::true_combos::place(&self.game, self.player_of(e))
    }

    /// A frame of the fight's inputs begins: the windows count down.
    pub(super) fn count_down_throws(&mut self) {
        if !self.fixes.throws {
            return;
        }
        let t = &mut self.rules.throws;
        for left in t.tech_window.iter_mut().chain(&mut t.wakeup_invuln) {
            *left = left.saturating_sub(1);
        }
    }

    /// The player walks forward or back, `toward`, before his buttons pick
    /// his attack: whether he throws the other. A heavy press whose special
    /// is `ready`, punch's and kick's, throws nothing.
    pub(super) fn walk_throws(
        &mut self,
        id: PlayerId,
        me: FighterSlot,
        other: FighterSlot,
        toward: u8,
        ready: [bool; 2],
    ) -> bool {
        if !self.fixes.throws || !matches!(toward, pad::RIGHT | pad::LEFT) {
            return false;
        }
        let heavy = Button::BOTH.map(|b| self.player(id).strength(b) == HEAVY);
        if !heavy.contains(&true) || (0..2).any(|k| heavy[k] && ready[k]) {
            return false;
        }
        if !self.can_throw(me, other) {
            return false;
        }
        let (Some(mine), Some(theirs)) = (self.throw_of(me), self.throw_of(other)) else {
            return false;
        };
        let facing_right = faces_right(self.fighter(me).facing);
        let back = (facing_right && toward == pad::LEFT) || (!facing_right && toward == pad::RIGHT);
        let thrower = self.loaded(me).and_then(|l| l.data.fighter);
        self.start_throw(id, me, other, mine.0, theirs.1, crosses_over(thrower, back));
        true
    }

    /// His throw's two headers, each with its stream: his throwing, and
    /// his being thrown.
    fn throw_of(&self, e: FighterSlot) -> Option<((Header, At), (Header, At))> {
        let loaded = self.loaded(e)?;
        let throws = loaded.data.throws.as_ref()?;
        let at = |h: &Header| h.stream.map_or(At::Rom(0), |place| loaded.at(place));
        Some(((throws.throw, at(&throws.throw)), (throws.thrown, at(&throws.thrown))))
    }

    /// Whether `me` can throw `other` now: `me` stands on the ground,
    /// and `other` is not rising.
    fn can_throw(&self, me: FighterSlot, other: FighterSlot) -> bool {
        let (mine, theirs) = (self.fighter(me), self.fighter(other));
        let rising_or_falling = |a: Action| a.only(Action::RISING.with(Action::FALLING));
        if rising_or_falling(mine.action) != Action::FALLING || rising_or_falling(theirs.action) == Action::RISING {
            return false;
        }
        let s = self.throw_place(other);
        let combo = &self.rules.combo;
        let mv = theirs.mv;
        let open = theirs.state == State::RUNNING
            && !theirs.flags.has(FrameFlags::SAFE)
            && !REACTIONS.contains(&mv.0)
            && mv != THROW_MOVE
            && mv != GET_UP_MOVE
            && combo.hitstun[s] == 0
            && combo.blockstun[s] == 0
            && self.rules.throws.wakeup_invuln[s] == 0;
        open && mine.centre_x().abs_diff(theirs.centre_x()) <= RANGE
    }

    /// `me` throws `other`: their places, their facings, their moves.
    fn start_throw(
        &mut self,
        id: PlayerId,
        me: FighterSlot,
        other: FighterSlot,
        (throw, throw_at): (Header, At),
        (thrown, thrown_at): (Header, At),
        crosses: bool,
    ) {
        self.clear_commands(id);
        self.forget_strengths(id);
        self.clear_recovery_buffer(id);
        let them = self.player_of(other);
        if them.is_person() {
            self.clear_commands(them);
            self.clear_recovery_buffer(them);
        }
        let (left, right) = BOUNDS;
        let (my_x, their_x) = (self.fighter(me).centre_x(), self.fighter(other).centre_x());
        let to_right = their_x >= my_x;
        let (mine, theirs) = if to_right {
            let mine = my_x.clamp(left, right - GRAB_GAP);
            (mine, (mine + GRAB_GAP).min(right))
        } else {
            let mine = my_x.clamp(left + GRAB_GAP, right);
            (mine, mine.saturating_sub(GRAB_GAP).max(left))
        };
        let (my_facing, their_facing) = if to_right { (Facing::RIGHT, Facing::LEFT) } else { (Facing::LEFT, Facing::RIGHT) };
        self.fighter_mut(me).facing = my_facing;
        self.fighter_mut(other).facing = their_facing;
        if self.game.lineup.is_some() {
            // Each is the other's opponent until the throw is over, whoever
            // else is nearer (ADR-0043). In a fight of two they already are.
            self.aim(me, other);
            self.aim(other, me);
        }
        self.start_header_at(me, id, throw.mv, &throw, Handler::NeverCalled(0), throw_at, mine);
        self.start_header_at(other, them, thrown.mv, &thrown, Handler::NeverCalled(0), thrown_at, theirs);
        let s = self.throw_place(other);
        self.rules.throws.tech_window[s] = TECH_WINDOW + 1;
        self.rules.throws.crosses[s] = crosses;
    }

    /// The player's input, before whether his fighter can act: whether he
    /// techs the throw on him, forward or back with a heavy press.
    pub(super) fn throw_teched(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot, held: u8) -> bool {
        if !self.fixes.throws {
            return false;
        }
        let s = self.throw_place(me);
        let fighter = self.fighter(me);
        if self.rules.throws.tech_window[s] == 0 || fighter.mv != THROWN_MOVE || !fighter.is_busy() {
            return false;
        }
        let heavy = Button::BOTH.iter().any(|&b| self.player(id).strength(b) == HEAVY);
        if !matches!(held, pad::RIGHT | pad::LEFT) || !heavy {
            return false;
        }
        self.tech_throw(id, me, other);
        self.rules_has_acted(id);
        true
    }

    /// The one thrown, `me`, techs the throw of `other`.
    fn tech_throw(&mut self, id: PlayerId, me: FighterSlot, other: FighterSlot) {
        self.rules.throws.tech_window = [0; 3];
        self.rules.throws.crosses = [false; 3];
        let them = self.player_of(other);
        for (who, also) in [(id, true), (them, them.is_person())] {
            if also {
                self.forget_strengths(who);
                self.clear_recovery_buffer(who);
            }
        }
        for (e, who) in [(me, id), (other, them)] {
            self.start_move(e, who, Move::STANCE);
            self.end_move(e);
        }
        let half = TECH_PUSH / 2;
        let (left, right) = BOUNDS;
        let (my_x, their_x) = (self.fighter(me).centre_x(), self.fighter(other).centre_x());
        let (mine, theirs) = if my_x <= their_x {
            (my_x.saturating_sub(half).max(left), (their_x + half).min(right))
        } else {
            ((my_x + half).min(right), their_x.saturating_sub(half).max(left))
        };
        self.fighter_mut(me).shift_x(mine.wrapping_sub(my_x));
        self.fighter_mut(other).shift_x(theirs.wrapping_sub(their_x));
        self.queue_sound(TECH_SOUND);
    }

    /// A call of the one thrown, `me`, by `other`'s throw (ADR-0059): how
    /// his move goes on.
    pub(super) fn throw_call(&mut self, me: FighterSlot, other: FighterSlot, call: crate::fighter_data::OwnCall) -> Option<Resume> {
        use crate::fighter_data::OwnCall;
        if !matches!(call, OwnCall::ThrowArc | OwnCall::ThrowSlam | OwnCall::ThrowGetUp) {
            return None;
        }
        if !self.fixes.throws {
            return Some(Resume::Load);
        }
        Some(match call {
            OwnCall::ThrowArc => {
                if self.rules.throws.crosses[self.throw_place(me)] {
                    self.turn_for_crossing(other, me);
                }
                Resume::Load
            }
            OwnCall::ThrowSlam => {
                self.slam(me, other);
                Resume::Load
            }
            OwnCall::ThrowGetUp => {
                if self.fighter(me).is_knocked_out() {
                    self.end_move(me);
                    return Some(Resume::Restart);
                }
                self.fighter_mut(me).mv = GET_UP_MOVE;
                Resume::Load
            }
            _ => unreachable!("only the throw's calls are a throw's"),
        })
    }

    /// The arc begins: both turn, neither moving, and the one thrown is
    /// carried over through the other's body.
    fn turn_for_crossing(&mut self, thrower: FighterSlot, victim: FighterSlot) {
        let origins = [thrower, victim].map(|e| self.fighter(e).middle());
        let was_right = faces_right(self.fighter(thrower).facing);
        let back = self.shows_turned_away(thrower, self.fighter(thrower).stream.before(crate::fighters::layout::frame::SIZE));
        let (t, v) = if was_right { (Facing::LEFT, Facing::RIGHT) } else { (Facing::RIGHT, Facing::LEFT) };
        self.fighter_mut(thrower).facing = t;
        if was_right == back {
            self.fighter_mut(thrower).face_right();
        } else {
            self.fighter_mut(thrower).face_left();
        }
        self.fighter_mut(victim).facing = v;
        if was_right {
            self.fighter_mut(victim).face_right();
        } else {
            self.fighter_mut(victim).face_left();
        }
        for (e, origin) in [thrower, victim].into_iter().zip(origins) {
            let now = self.fighter(e).middle();
            self.fighter_mut(e).shift_x(origin.wrapping_sub(now));
        }
    }

    /// The slam: the points, the damage, and a knock-out if he has no
    /// health left.
    fn slam(&mut self, victim: FighterSlot, thrower: FighterSlot) {
        let s = self.throw_place(victim);
        self.rules.throws.crosses[s] = false;
        self.queue_sound(SLAM_SOUND);
        let by = self.player_of(thrower);
        if matches!(by, PlayerId::P1 | PlayerId::P2) {
            let points = self.rb(SLAM_POINTS);
            self.score_points(thrower, points);
            crate::flow::numbers::check_top_score(self, by);
        }
        self.damage(thrower, DAMAGE, false);
        if !self.has_health(self.player_of(victim)) {
            let fighter = self.fighter_mut(victim);
            fighter.state = State::KNOCKED_OUT;
            fighter.mv = crate::hits::FIRST_KNOCK_OUT;
        }
    }

    /// Whether the frame at `frame` is one of the throw's drawn turned away
    /// from the other, which the fighter shows mirrored.
    pub(super) fn shows_turned_away(&self, e: FighterSlot, frame: At) -> bool {
        if !self.fixes.throws || self.fighter(e).mv != THROW_MOVE {
            return false;
        }
        let Some(loaded) = self.loaded(e) else { return false };
        let Some(throws) = loaded.data.throws.as_ref() else { return false };
        let Some(stream) = loaded.data.streams.iter().position(|s| s.name == StreamName::Throw) else {
            return false;
        };
        let entries = loaded.data.streams[stream].entries.len();
        (0..entries).any(|entry| {
            let place = Place { stream: stream as u16, entry: entry as u16 };
            loaded.at(place) == frame && entry < 64 && throws.back_turned >> entry & 1 != 0
        })
    }

    /// A frame `e` loads: one of his being thrown, in a throw that crosses
    /// over, steps him through the other's body.
    pub(super) fn throw_frame_loads(&mut self, e: FighterSlot) {
        if self.fixes.throws && self.fighter(e).mv == THROWN_MOVE && self.rules.throws.crosses[self.throw_place(e)] {
            self.fighter_mut(e).x_step = -CROSS_ARC_SPEED;
        }
    }

    /// Whether the two pass through each other's bodies: one is thrown
    /// over, and in a line-up passes through every body, pushing no one.
    pub(super) fn carried_over(&self, me: FighterSlot, other: FighterSlot) -> bool {
        self.fixes.throws
            && [me, other].into_iter().any(|e| self.fighter(e).mv == THROWN_MOVE && self.rules.throws.crosses[self.throw_place(e)])
    }

    /// Whether `me` is in a throw, throwing or thrown: he keeps the
    /// opponent it holds him to.
    pub(super) fn held_in_throw(&self, me: FighterSlot) -> bool {
        self.fixes.throws && [THROW_MOVE, THROWN_MOVE].contains(&self.fighter(me).mv)
    }

    /// A move of `me`'s ends: his getting up's leaves him safe from a throw
    /// a while.
    pub(super) fn throw_move_ends(&mut self, me: FighterSlot) {
        if self.fixes.throws && self.fighter(me).mv == GET_UP_MOVE {
            let s = self.throw_place(me);
            self.rules.throws.wakeup_invuln[s] = WAKEUP_INVULN + 1;
        }
    }
}
