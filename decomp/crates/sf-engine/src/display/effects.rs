//! The effect objects: sparks, projectiles, the map's plane, the game
//! over's pictures. Each has one of the object table's first slots, and a
//! stream in the ROM of the frames it goes through. What a collision does
//! is with the hits ([`crate::hits`]).

use super::state::{Effect, EffectState, Sprite, SLOTS, TEMPLATE_SIZE};
use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, State};
use crate::flow::ranking;
use crate::fighter_data::{EffectAt, EffectEntry, EffectFrame, EffectName, MoveTable};
use crate::routines::{AnimationRoutine, Handler};

/// [`Effect::collides`]'s bits.
pub(crate) const HITS_TARGET: u8 = 0x80;
pub(crate) const MEETS_ATTACKS: u8 = 0x40;
pub(crate) const MEETS_PROJECTILES: u8 = 0x20;

/// A stream's entries: a call (a parameter, then a code address), a jump
/// and the end; anything else is a frame, by how long it lasts.
pub(crate) const CALL: u8 = 0xff;
pub(crate) const JUMP: u8 = 0xfe;
pub(crate) const END: u8 = 0xfd;
const ENTRY_PARAMETER: u32 = 1;
pub(crate) const ENTRY_ADDRESS: u32 = 2;
pub(crate) const CALL_BYTES: u32 = 6;
pub(crate) const FRAME_BYTES: u32 = 8;

/// Where an effect's centre may be; outside, it is freed.
const VISIBLE_X: std::ops::RangeInclusive<u16> = 0x60..=0x1a0;
const VISIBLE_Y: std::ops::RangeInclusive<u16> = 0x10..=0xe8;

/// Where an effect's stream goes on after one of its calls.
enum Next {
    /// At this entry, whatever it is.
    Entry(EffectAt),
    /// At this entry, which another call may not be: it would be taken as
    /// a frame, kept deliberately. No stream in the ROM has one there.
    Jump(EffectAt),
    /// At this entry, taken as a frame.
    Frame(EffectAt),
}

/// An entry of an effect's animation, as the fight takes it.
enum EffectStep {
    Frame(EffectFrame),
    Call(Handler<AnimationRoutine>, u8),
    Jump(EffectAt),
    End,
}

impl Bus<'_> {
    // ---- the slots ---------------------------------------------------------------

    pub(crate) fn effect(&self, slot: usize) -> &Effect {
        &self.game.effects.slots[slot]
    }

    pub(crate) fn effect_mut(&mut self, slot: usize) -> &mut Effect {
        &mut self.game.effects.slots[slot]
    }

    /// ROM: maincpu 0x4304c..0x43072 (pass 2)
    pub(crate) fn free_effect_slot(&self) -> Option<usize> {
        self.game.effects.slots.iter().position(|e| !e.in_use())
    }

    /// ROM: maincpu 0x4329c..0x432c4 (pass 2)
    pub(crate) fn live_effect_count(&self) -> u16 {
        let slots = self.game.effects.slots.iter();
        slots.filter(|e| e.in_use()).count() as u16
    }

    /// The first other live projectile after effect `s`. The search goes
    /// round the slots, but not in its first step, kept deliberately: from
    /// the last slot it starts at the fighter's object after them, and
    /// goes on from there.
    ///
    /// ROM: maincpu 0x43072..0x430b6 (pass 2)
    pub(crate) fn next_projectile(&self, s: usize) -> Option<usize> {
        let after = |s: usize| match s + 1 {
            SLOTS => 0,
            next => next,
        };
        std::iter::successors(Some(s + 1), |&s| Some(after(s)))
            .take(SLOTS - 1)
            .find(|&s| self.object_as_effect(s).is_projectile())
    }

    /// The effect in a slot, or the first fighter after them taken for one,
    /// as [`Bus::next_projectile`] does: its pose's size is then the box,
    /// and it is a projectile if its frame's hold has that bit. The objects
    /// after that are the pose's other cells, which are never one.
    pub(crate) fn object_as_effect(&self, s: usize) -> Effect {
        if let Some(effect) = self.game.effects.slots.get(s) {
            return *effect;
        }
        let fighter = self.fighter(FighterSlot::First);
        match s {
            SLOTS if fighter.state != State::NONE => Effect {
                sprite: fighter.cells[0],
                state: EffectState::Live,
                half_height: fighter.rows,
                half_width: fighter.columns,
                collides: fighter.hold,
                ..Effect::default()
            },
            _ => Effect::default(),
        }
    }

    /// Free the projectile [`Bus::next_projectile`] found, its frame over.
    pub(crate) fn end_projectile(&mut self, s: usize) {
        match self.game.effects.slots.get_mut(s) {
            Some(effect) => {
                effect.free();
                effect.frames = 0;
            }
            None => {
                let fighter = self.fighter_mut(FighterSlot::First);
                (fighter.state, fighter.action) = (State::NONE, Action::NONE);
                fighter.cells[0].hide();
            }
        }
    }

    // ---- new effects ---------------------------------------------------------------

    /// Start the effect of `template` where the attack of the fighter `me`
    /// hits, turned as the fighter is; none if every slot is in use.
    ///
    /// ROM: maincpu 0x42e1e..0x42eb4 (pass 2)
    pub fn spawn_effect(&mut self, me: FighterSlot, template: u32) {
        self.spawn_effect_named(me, EffectName::of_address(template), template);
    }

    /// The same for an effect of the fighter's own, by name (ADR-0049).
    pub(crate) fn spawn_own_effect(&mut self, me: FighterSlot, name: EffectName) {
        self.spawn_effect_named(me, Some(name), name.address());
    }

    fn spawn_effect_named(&mut self, me: FighterSlot, name: Option<EffectName>, template: u32) {
        let Some(s) = self.free_effect_slot() else {
            return;
        };
        let whose = self.fighter(me).player.map(|id| self.player(id).moves);
        if !self.take_template(s, whose, name, template) {
            return;
        }
        let fighter = self.fighter(me);
        let (owner, target) = (fighter.player, fighter.opponent);
        let flipped = fighter.cells[0].attribute & Sprite::FLIP_X != 0;
        let hit = fighter.attack_area();
        let effect = self.effect_mut(s);
        (effect.owner, effect.target) = (owner, target);
        if flipped {
            effect.flip();
        }
        effect.centre_on(hit.x, hit.y);
    }

    /// Start a big effect with its centre where `template` says. `owner`
    /// is the fighter it belongs to, if it can hit.
    ///
    /// ROM: maincpu 0x42f1e..0x42f72 (pass 2)
    pub fn spawn_effect_absolute(&mut self, template: u32, owner: Option<FighterSlot>) {
        self.spawn_effect_at(template, owner, 0x10);
    }

    /// The same for a small one.
    ///
    /// ROM: maincpu 0x42f72..0x42fc6 (pass 2)
    pub fn spawn_effect_small(&mut self, template: u32, owner: Option<FighterSlot>) {
        self.spawn_effect_at(template, owner, 8);
    }

    fn spawn_effect_at(&mut self, template: u32, owner: Option<FighterSlot>, half: u16) {
        let Some(s) = self.free_effect_slot() else {
            return;
        };
        let whose = owner.and_then(|f| self.fighter(f).player).map(|id| self.player(id).moves);
        let _ = self.take_template(s, whose, EffectName::of_address(template), template);
        let effect = self.effect_mut(s);
        effect.move_by(half.wrapping_neg(), half.wrapping_neg());
        if effect.sprite.attribute & Sprite::FLIP_X != 0 {
            effect.turn_step();
        }
        if effect.collides & (HITS_TARGET | MEETS_ATTACKS) != 0 {
            let owner = owner.map(|owner| self.fighter(owner));
            let (owner, target) = owner.map_or((None, None), |f| (f.player, f.opponent));
            let effect = self.effect_mut(s);
            (effect.owner, effect.target) = (owner, target);
        }
    }

    /// Turn effect `s` into `template` where it is, turned as it was. What
    /// it becomes is the same fighter's as it is.
    ///
    /// ROM: maincpu 0x42eb4..0x42f1e (pass 2)
    pub(crate) fn transform_effect(&mut self, s: usize, template: u32) {
        self.transform_effect_named(s, EffectName::of_address(template), template);
    }

    /// The same into an effect of its fighter's own, by name (ADR-0049).
    pub(crate) fn transform_into_own(&mut self, s: usize, name: EffectName) {
        self.transform_effect_named(s, Some(name), name.address());
    }

    fn transform_effect_named(&mut self, s: usize, name: Option<EffectName>, template: u32) {
        let effect = self.effect(s);
        let whose = match effect.stream {
            EffectAt::Given { given, .. } => Some(MoveTable::Given(given)),
            EffectAt::Rom(_) => effect.owner.map(|id| self.player(id).moves),
        };
        let effect = self.effect(s);
        let (x, y) = effect.centre();
        let flipped = effect.sprite.attribute & Sprite::FLIP_X != 0;
        if !self.take_template(s, whose, name, template) {
            return;
        }
        let effect = self.effect_mut(s);
        if flipped {
            effect.flip();
        }
        effect.centre_on(x, y);
    }

    /// Make effect `s` the effect of the template at `template`: the
    /// typed one of the same name of the fighter whose it is (`whose`),
    /// where he has one; for a fighter the ROM loaded, any loaded fighter's
    /// with that template; otherwise the ROM's bytes (ADR-0047). One of a
    /// fighter's own (ADR-0049) is only ever his: the check at load makes
    /// sure he has it; without it the slot is left as it was, and this says
    /// so.
    #[must_use]
    fn take_template(&mut self, s: usize, whose: Option<MoveTable>, name: Option<EffectName>, template: u32) -> bool {
        let book = self.book;
        let owner = whose.and_then(|moves| book.of_moves(moves));
        let given = match whose {
            Some(MoveTable::Given(given)) => given,
            _ => 0,
        };
        let typed = name.and_then(|name| {
            let loaded = match owner {
                Some(loaded) if loaded.given || loaded.template(name).is_some() => loaded,
                _ => book.of_template(template)?,
            };
            Some((loaded, loaded.template(name)?))
        });
        if let Some((loaded, (typed, fillers))) = typed {
            let stream = loaded.effect_at(typed.animation, given);
            self.effect_mut(s).take_typed(typed, stream, fillers);
            return true;
        }
        if matches!(name, Some(EffectName::Own(_))) {
            return false;
        }
        let template = self.effect_template(template);
        self.effect_mut(s).take_template(&template);
        true
    }

    fn effect_template(&self, at: u32) -> [u8; TEMPLATE_SIZE] {
        self.digits(at)
    }

    /// The entry of an effect's animation at `at`: from the typed data
    /// whose it is, or the ROM's bytes.
    fn effect_step(&self, at: EffectAt) -> EffectStep {
        if let Some(loaded) = self.book.of_effect(at) {
            if let Some((entry, unnamed)) = loaded.effect_entry(at) {
                if let Some((bytes, parameter)) = unnamed {
                    return EffectStep::Call(Handler::of(bytes), parameter);
                }
                let given = match at {
                    EffectAt::Given { given, .. } => given,
                    EffectAt::Rom(_) => 0,
                };
                return match entry {
                    EffectEntry::Frame(frame) => EffectStep::Frame(frame),
                    EffectEntry::Call { routine, parameter } => EffectStep::Call(Handler::Named(routine), parameter),
                    EffectEntry::GoTo(place) => EffectStep::Jump(loaded.effect_at(place, given)),
                    EffectEntry::End => EffectStep::End,
                };
            }
        }
        let at = at.address();
        match self.rb(at) {
            CALL => EffectStep::Call(Handler::of(self.rl(at + ENTRY_ADDRESS)), self.rb(at + ENTRY_PARAMETER)),
            JUMP => EffectStep::Jump(EffectAt::Rom(self.rl(at + ENTRY_ADDRESS))),
            END => EffectStep::End,
            _ => EffectStep::Frame(EffectFrame::of_bytes(self.digits(at))),
        }
    }

    /// The frame at `at`, which is taken as one whatever it is: the bytes
    /// of another entry there are read as a frame's, kept deliberately. A
    /// given fighter's animation has none there.
    fn effect_frame_at(&self, at: EffectAt) -> EffectFrame {
        match self.effect_step(at) {
            EffectStep::Frame(frame) => frame,
            _ if matches!(at, EffectAt::Given { .. }) => EffectFrame::default(),
            _ => EffectFrame::of_bytes(self.digits(at.address())),
        }
    }

    // ---- a frame -------------------------------------------------------------------

    /// A frame of every effect.
    ///
    /// ROM: maincpu 0x42d22..0x42d46 (pass 2)
    pub fn run_effects(&mut self) {
        for s in 0..SLOTS {
            if self.effect(s).in_use() {
                self.run_effect(s);
            }
        }
    }

    /// A new effect stays where it is for a frame, with its sound. After
    /// that it moves by its step, or takes the next frame of its stream.
    ///
    /// ROM: maincpu 0x42d46..0x42d6e (pass 2); maincpu 0x42dfe..0x42e1e (pass 2)
    fn run_effect(&mut self, s: usize) {
        let effect = self.effect_mut(s);
        if effect.state == EffectState::New {
            effect.state = EffectState::Live;
            let sound = effect.sound;
            if sound != 0 {
                self.queue_sound(sound as u16);
            }
            self.effect_collisions(s);
            return;
        }
        if effect.frames != 0 {
            effect.frames -= 1;
            effect.step();
        } else if let Some(frame) = self.next_effect_frame(s) {
            self.effect_frame(s, frame);
        } else {
            return;
        }
        self.effect_offscreen(s);
        self.effect_collisions(s);
    }

    /// Follow the stream to its next frame. At its end the effect is freed
    /// and there is none; nor is there after a call no name maps, which
    /// is noted ([`Bus::routine`]).
    ///
    /// ROM: maincpu 0x42dd2..0x42dfe (pass 2)
    fn next_effect_frame(&mut self, s: usize) -> Option<EffectAt> {
        let mut next = Next::Entry(self.effect(s).stream);
        loop {
            let at = match next {
                Next::Frame(at) => return Some(at),
                Next::Entry(at) => match self.effect_step(at) {
                    EffectStep::Call(handler, parameter) => {
                        self.effect_stream_calls.insert(handler.address());
                        let routine = self.routine(handler)?;
                        next = self.call_from_stream(s, at, routine, parameter);
                        continue;
                    }
                    _ => at,
                },
                Next::Jump(at) => at,
            };
            return match self.effect_step(at) {
                EffectStep::Jump(target) => Some(target),
                EffectStep::End => {
                    self.effect_mut(s).free();
                    None
                }
                _ => Some(at),
            };
        }
    }

    /// Take a frame of the stream: its frames, the attribute's low byte,
    /// the steps down and across, the box, the tile. It moves at once.
    ///
    /// ROM: maincpu 0x42fc6..0x4302c (pass 2)
    pub(crate) fn effect_frame(&mut self, s: usize, frame: EffectAt) {
        let shown = self.effect_frame_at(frame);
        let effect = self.effect_mut(s);
        effect.frames = shown.frames.wrapping_sub(1);
        effect.sprite.attribute = effect.sprite.attribute & 0xff00 | u16::from(shown.attribute);
        effect.sprite.code = shown.code;
        (effect.y_step, effect.x_step) = (shown.y_step, shown.x_step);
        (effect.half_height, effect.half_width) = (shown.half_height, shown.half_width);
        effect.stream = frame.after(FRAME_BYTES);
        if effect.sprite.attribute & Sprite::FLIP_X != 0 {
            effect.turn_step();
        }
        effect.step();
    }

    /// Free an effect that has left the screen; it hits nothing more.
    ///
    /// ROM: maincpu 0x43268..0x4329c (pass 2)
    pub(crate) fn effect_offscreen(&mut self, s: usize) {
        let effect = self.effect_mut(s);
        let (x, y) = effect.centre();
        if !VISIBLE_X.contains(&x) || !VISIBLE_Y.contains(&y) {
            effect.free();
            effect.collides = 0;
        }
    }

    /// Move every effect across, with the stage.
    ///
    /// ROM: maincpu 0x4302c..0x4304c (pass 2)
    pub(crate) fn shift_effects_x(&mut self, by: u16) {
        for effect in &mut self.game.effects.slots {
            if effect.in_use() {
                effect.move_by(by, 0);
            }
        }
    }

    // ---- the streams' calls ----------------------------------------------------------

    /// Run what the stream's entry at `at` calls, with its parameter.
    ///
    /// ROM: maincpu 0x43306..0x4333a (pass 2)
    fn call_from_stream(&mut self, s: usize, at: EffectAt, routine: AnimationRoutine, parameter: u8) -> Next {
        use AnimationRoutine::*;
        match routine {
            // The ranking's: its streams are the ROM's.
            MoveCursor => Next::Jump(EffectAt::Rom(ranking::move_cursor(self, s, at.address()))),
            ChooseLetter => Next::Jump(EffectAt::Rom(ranking::choose_letter(self, at.address()))),
            LoopStart => self.start_loop(s, at, parameter),
            LoopNext => self.next_loop(s),
            TurnOver => {
                self.effect_mut(s).sprite.attribute |= Sprite::FLIP_Y;
                self.after_call(s)
            }
            PlaySound => {
                self.queue_sound(u16::from(parameter));
                self.after_call(s)
            }
        }
    }

    /// A loop from the next entry on, with the parameter's passes after
    /// the first.
    ///
    /// ROM: maincpu 0x432c4..0x432e0 (pass 2)
    fn start_loop(&mut self, s: usize, at: EffectAt, passes: u8) -> Next {
        self.effect_mut(s).loops = passes;
        self.effect_mut(s).loop_start = at.after(CALL_BYTES);
        Next::Jump(at.after(CALL_BYTES))
    }

    /// The loop's end: back to its start, or on.
    ///
    /// ROM: maincpu 0x432e0..0x43306 (pass 2)
    fn next_loop(&mut self, s: usize) -> Next {
        let effect = self.effect_mut(s);
        if effect.loops == 0 {
            return self.after_call(s);
        }
        effect.loops -= 1;
        Next::Frame(effect.loop_start)
    }

    /// Go on after a call. The place is counted from the effect's own
    /// field, which a loop's start does not move, kept deliberately: such a
    /// call right after it would come round again. No stream in the ROM has
    /// one there.
    fn after_call(&mut self, s: usize) -> Next {
        let effect = self.effect_mut(s);
        effect.stream = effect.stream.after(CALL_BYTES);
        Next::Entry(effect.stream)
    }

    /// A collision that only ends the effect. No template names it.
    ///
    /// ROM: maincpu 0x4333a..0x43348 (pass 2)
    pub(crate) fn end_effect(&mut self, s: usize) {
        self.effect_mut(s).free();
    }
}
