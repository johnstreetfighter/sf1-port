//! What an effect hits: the target fighter, its attack, another
//! projectile. Its template names a collision's handler for each.

use super::boxes::Area;
use super::damage::entry;
use crate::display::decimal;
use crate::display::effects::{HITS_TARGET, MEETS_ATTACKS, MEETS_PROJECTILES};
use crate::display::state::{Effect, EffectState};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, FrameFlags};
use crate::flow::numbers;
use crate::flow::state::GameMode;

/// The handlers, by address: Geki's shuriken against a fighter and against
/// its attack (the smoke he leaves has it too); the Hadoken against each of
/// the three; the Tiger Shot against a fighter; and two that only end the
/// effect, the first of which no template names.
const SHURIKEN_HITS: u32 = 0x43348;
const SHURIKEN_STRUCK: u32 = 0x43396;
const HADOKEN_HITS: u32 = 0x433ba;
const HADOKEN_STRUCK: u32 = 0x43490;
const PROJECTILES_MEET: u32 = 0x43476;
const TIGER_SHOT_HITS: u32 = 0x43652;
const ENDS: [u32; 2] = [0x4333a, 0x434d6];

/// The damage entries: the shuriken's; the Hadoken's, and how much further
/// on the guarded one's is in each country; the Tiger Shot's, unguarded
/// and guarded.
const SHURIKEN_HIT: u32 = 0x4338e;
pub(super) const HADOKEN_HIT: u32 = 0x4345e;
const HADOKEN_CHIPS: u32 = 0x4340a;
pub(super) const TIGER_SHOT_HIT: u32 = 0x436a8;
const TIGER_SHOT_GUARDED: u32 = 0x436b0;

/// The countries where an attack of the CPU's puts out a Hadoken: a byte
/// for each, 1 from the third on.
const PUTS_OUT_HADOKEN: u32 = 0x434d0;

/// Templates: an exploding projectile, a shuriken that has hit, and the
/// pieces of a broken block.
const EXPLOSION: u32 = 0x186fc;
const SPENT_SHURIKEN: u32 = 0x18944;
const PIECES: u32 = 0x18ec4;

/// How a struck shuriken goes on: down this fast, back where it came from,
/// for longer than the way to the ground.
const DEFLECTED_FALL: i8 = 4;
const DEFLECTED_FRAMES: u8 = 99;
const DEFLECTED_SOUND: u16 = 0x22;

/// A stack of blocks of a breaking stage: its handler, the stream of
/// what is left of it, and where its points are.
struct Blocks {
    handler: u32,
    broken: u32,
    points: u32,
    /// Whether the points go to the player's score. Only the second stack's
    /// do, kept deliberately (the fix is `bonus_blocks_pay_in_full`): the
    /// others' are shown at the end of the stage, but never paid.
    pays: bool,
}
const BLOCKS: [Blocks; 5] = {
    const fn stack(handler: u32, broken: u32, points: u32, pays: bool) -> Blocks {
        Blocks {
            handler,
            broken,
            points,
            pays,
        }
    }
    [
        stack(0x434e4, 0x1943a, 0x43524, false),
        stack(0x4352c, 0x19456, 0x43572, true),
        stack(0x4357a, 0x19472, 0x435ba, false),
        stack(0x435c2, 0x1948e, 0x43602, false),
        stack(0x4360a, 0x194aa, 0x4364a, false),
    ]
};
/// The digits of the points a block is worth, the first of the eight.
const BONUS_DIGITS: usize = 7;

impl Bus<'_> {
    /// What the effect touches in this frame. A new one hits only a
    /// fighter.
    ///
    /// ROM: maincpu 0x42d6e..0x42dd2 (pass 2)
    pub(crate) fn effect_collisions(&mut self, s: usize) {
        self.effect_against_fighter(s);
        if self.effect(s).state == EffectState::Live {
            self.effect_against_attack(s);
            self.effect_against_projectile(s);
        }
    }

    /// ROM: maincpu 0x430b6..0x43144 (pass 2)
    fn effect_against_fighter(&mut self, s: usize) {
        if !self.collides_with(s, HITS_TARGET) {
            return;
        }
        let target = self.effect_target(s);
        if !self.fighter(target).flags.has(FrameFlags::SAFE)
            && self
                .effect_box(self.effect(s))
                .overlaps(&self.fighter(target).body())
        {
            self.effect_hits(s, self.effect(s).on_target);
        }
    }

    /// The target's attack box counts whether its frame can hit or not,
    /// kept deliberately.
    ///
    /// ROM: maincpu 0x43144..0x431c6 (pass 2)
    fn effect_against_attack(&mut self, s: usize) {
        if self.collides_with(s, MEETS_ATTACKS)
            && self
                .effect_box(self.effect(s))
                .overlaps(&self.fighter(self.effect_target(s)).attack_area())
        {
            self.effect_hits(s, self.effect(s).on_attack);
        }
    }

    /// Only the first other projectile is looked at.
    ///
    /// ROM: maincpu 0x431c6..0x43234 (pass 2)
    fn effect_against_projectile(&mut self, s: usize) {
        if !self.collides_with(s, MEETS_PROJECTILES) {
            return;
        }
        let Some(other) = self.next_projectile(s) else {
            return;
        };
        if self
            .effect_box(self.effect(s))
            .overlaps_projectile(&self.effect_box(&self.object_as_effect(other)))
        {
            match self.effect(s).on_projectile {
                PROJECTILES_MEET => self.projectiles_meet(s, other),
                handler => self.note(handler),
            }
        }
    }

    fn collides_with(&self, s: usize, what: u8) -> bool {
        self.effect(s).collides & what != 0
    }

    fn effect_box(&self, effect: &Effect) -> Area {
        let (x, y) = effect.centre();
        Area {
            x,
            y,
            half_width: effect.half_width,
            half_height: effect.half_height,
        }
    }

    fn effect_owner(&self, s: usize) -> PlayerId {
        self.effect(s)
            .owner
            .expect("an effect that hits has an owner")
    }

    /// The fighter an effect is aimed at.
    fn effect_target(&self, s: usize) -> FighterSlot {
        let target = self.effect(s).target;
        self.fighter_of(target.expect("an effect that hits has a target"))
    }

    /// ROM: maincpu 0x434d6..0x434e4 (pass 2)
    fn effect_hits(&mut self, s: usize, handler: u32) {
        match handler {
            SHURIKEN_HITS => self.shuriken_hits(s),
            SHURIKEN_STRUCK => self.shuriken_struck(s),
            HADOKEN_HITS => self.hadoken_hits(s),
            HADOKEN_STRUCK => self.hadoken_struck(s),
            TIGER_SHOT_HITS => self.tiger_shot_hits(s),
            handler if ENDS.contains(&handler) => self.end_effect(s),
            handler => match BLOCKS.iter().find(|b| b.handler == handler) {
                Some(blocks) => self.break_blocks(s, blocks),
                None => self.note(handler),
            },
        }
    }

    /// It goes through a fighter who is down. It scores nothing, and has
    /// no guard.
    ///
    /// ROM: maincpu 0x43348..0x4338e (pass 2)
    fn shuriken_hits(&mut self, s: usize) {
        let (me, other) = self.player_entities(self.effect_owner(s));
        if self.fighter(other).state.has_knocked_out_bit() {
            return;
        }
        self.transform_effect(s, SPENT_SHURIKEN);
        if self.guards_shuriken(other) {
            self.queue_sound(super::GUARD_SOUND);
            return;
        }
        self.damage(me, self.rb(SHURIKEN_HIT + entry::DAMAGE), false);
        self.react(me, other, SHURIKEN_HIT);
    }

    /// An attack turns it back; it hits nothing more.
    ///
    /// ROM: maincpu 0x43396..0x433ba (pass 2)
    fn shuriken_struck(&mut self, s: usize) {
        let effect = self.effect_mut(s);
        effect.frames = DEFLECTED_FRAMES;
        effect.turn_step();
        effect.y_step = DEFLECTED_FALL;
        effect.collides = 0;
        self.queue_sound(DEFLECTED_SOUND);
    }

    /// The fighter that threw it need not wait any longer. A guarded one
    /// does harm too, but not in the last country.
    ///
    /// ROM: maincpu 0x433ba..0x4340a (pass 2); maincpu 0x43410..0x4345e (pass 2)
    fn hadoken_hits(&mut self, s: usize) {
        self.transform_effect(s, EXPLOSION);
        let (me, other) = self.player_entities(self.effect_owner(s));
        let guarded = self.fighter(other).action.has(Action::GUARDING);
        let entry = if guarded {
            self.guarded_entry(HADOKEN_CHIPS, HADOKEN_HIT)
        } else {
            Some(HADOKEN_HIT)
        };
        let Some(entry) = entry else { return };
        self.end_hold(me);
        self.score_hit(me, entry);
        numbers::check_top_score(self, self.player_of(me));
        self.damage(me, self.entry_damage(entry, guarded), guarded);
        if !guarded {
            self.slow_down(me);
        }
        self.react(me, other, entry);
    }

    /// An attack of the CPU's puts it out in the later countries.
    ///
    /// ROM: maincpu 0x43490..0x434d0 (pass 2)
    fn hadoken_struck(&mut self, s: usize) {
        if self.game.play.mode != GameMode::Versus
            && self.rb(PUTS_OUT_HADOKEN + self.game.play.stage as u32) == 1
        {
            self.transform_effect(s, EXPLOSION);
            self.end_hold(self.fighter_of(self.effect_owner(s)));
        }
    }

    fn end_hold(&mut self, fighter: FighterSlot) {
        self.fighter_mut(fighter).hold_left = 0;
        self.fighter_mut(fighter).hold = 0;
    }

    /// The first explodes, the other is gone.
    ///
    /// ROM: maincpu 0x43476..0x43490 (pass 2)
    fn projectiles_meet(&mut self, s: usize, other: usize) {
        self.transform_effect(s, EXPLOSION);
        self.end_projectile(other);
    }

    /// Sagat's. It scores nothing.
    ///
    /// ROM: maincpu 0x43652..0x436a8 (pass 2)
    fn tiger_shot_hits(&mut self, s: usize) {
        self.transform_effect(s, EXPLOSION);
        let (me, other) = self.player_entities(self.effect_owner(s));
        let guarded = self.fighter(other).action.has(Action::GUARDING);
        let entry = if guarded {
            TIGER_SHOT_GUARDED
        } else {
            TIGER_SHOT_HIT
        };
        self.damage(me, self.entry_damage(entry, guarded), guarded);
        if !guarded {
            self.slow_down(me);
        }
        self.react(me, other, entry);
    }

    /// ROM: maincpu 0x434e4..0x4364a (pass 2)
    fn break_blocks(&mut self, s: usize, blocks: &Blocks) {
        self.spawn_effect(self.effect_target(s), PIECES);
        let effect = self.effect_mut(s);
        effect.stream = blocks.broken;
        effect.frames = 0;
        effect.collides = 0;
        let points: [u8; BONUS_DIGITS] = self.digits(blocks.points);
        decimal::add(&mut self.game.bonus.won[..BONUS_DIGITS], &points);
        if blocks.pays && !self.fixes.bonus_blocks_pay_in_full {
            let player = self.effect(s).target.expect("the blocks have a target");
            decimal::add(&mut self.player_mut(player).score[..BONUS_DIGITS], &points);
        }
    }
}
