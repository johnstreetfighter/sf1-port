//! What an effect hits: the target fighter, its attack, another
//! projectile. Its template names a collision's handler for each.

use super::boxes::Area;
use super::{guarded_entries, HitReach};
use crate::display::decimal;
use crate::display::effects::{HITS_TARGET, MEETS_ATTACKS, MEETS_PROJECTILES};
use crate::display::state::{Effect, EffectState, Lands};
use crate::fighter_data::EffectName;
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, FrameFlags};
use crate::rules::Struck;
use crate::flow::numbers;
use crate::flow::state::GameMode;
use crate::rom::Rom;
use crate::routines::{EffectRoutine, Handler, MeetingRoutine};

/// The damage entries: the shuriken's; the Hadoken's, and how much further
/// on the guarded one's is in each country; the Tiger Shot's, unguarded
/// and guarded.
const SHURIKEN_HIT: u32 = 0x4338e;
pub(crate) const HADOKEN_HIT: u32 = 0x4345e;
const HADOKEN_CHIPS: u32 = 0x4340a;
pub(crate) const TIGER_SHOT_HIT: u32 = 0x436a8;
const TIGER_SHOT_GUARDED: u32 = 0x436b0;

/// The countries where an attack of the CPU's puts out a Hadoken: a byte
/// for each, 1 from the third on.
const PUTS_OUT_HADOKEN: u32 = 0x434d0;

/// Templates: an exploding projectile, a shuriken that has hit, and the
/// pieces of a broken block.
pub(crate) const EXPLOSION: u32 = 0x186fc;
pub(crate) const SPENT_SHURIKEN: u32 = 0x18944;
const PIECES: u32 = 0x18ec4;
/// The effects a projectile's collisions make, for the check at load
/// ([`crate::known`]): it turns into the first two, and the blocks make
/// the pieces.
pub(crate) const EFFECTS_MADE: [u32; 3] = [EXPLOSION, SPENT_SHURIKEN, PIECES];

/// The effect a projectile becomes when this routine handles its
/// collision, if it becomes one (ADR-0047): it is the fighter's, with his
/// projectile.
pub(crate) fn becomes(routine: EffectRoutine) -> Option<crate::fighter_data::EffectName> {
    use crate::fighter_data::EffectName;
    use EffectRoutine::*;
    match routine {
        HadokenHits | HadokenStruck | TigerShotHits => Some(EffectName::Explosion),
        ShurikenHits => Some(EffectName::SpentShuriken),
        ShurikenStruck | Ends | EndsUnnamed | FirstBlocks | SecondBlocks | ThirdBlocks | FourthBlocks | FifthBlocks => None,
    }
}

/// What two projectiles that meet become: the first explodes.
pub(crate) const MEETING_BECOMES: crate::fighter_data::EffectName = crate::fighter_data::EffectName::Explosion;

/// How a struck shuriken goes on: down this fast, back where it came from,
/// for longer than the way to the ground.
const DEFLECTED_FALL: i8 = 4;
const DEFLECTED_FRAMES: u8 = 99;
const DEFLECTED_SOUND: u16 = 0x22;

/// A stack of blocks of a breaking stage, by its routine's order: the
/// stream of what is left of it, and where its points are.
struct Blocks {
    broken: u32,
    points: u32,
    /// Whether the points go to the player's score. Only the second stack's
    /// do, kept deliberately (the fix is `bonus_blocks_pay_in_full`): the
    /// others' are shown at the end of the stage, but never paid.
    pays: bool,
}
/// Where an effect's routine can take a fight, for the check at load
/// ([`crate::known`]). It goes with [`Bus::effect_hits`].
pub(crate) fn reach(rom: Rom<'_>, routine: EffectRoutine) -> HitReach {
    use EffectRoutine::*;
    let blocks = |blocks: &Blocks| HitReach {
        animations: vec![blocks.broken],
        ..HitReach::default()
    };
    let entries = |entries: Vec<u32>| HitReach {
        entries,
        ..HitReach::default()
    };
    match routine {
        ShurikenHits => entries(vec![SHURIKEN_HIT]),
        HadokenHits => entries(
            std::iter::once(HADOKEN_HIT)
                .chain(guarded_entries(rom, HADOKEN_CHIPS, HADOKEN_HIT))
                .collect(),
        ),
        TigerShotHits => entries(vec![TIGER_SHOT_HIT, TIGER_SHOT_GUARDED]),
        FirstBlocks => blocks(&BLOCKS[0]),
        SecondBlocks => blocks(&BLOCKS[1]),
        ThirdBlocks => blocks(&BLOCKS[2]),
        FourthBlocks => blocks(&BLOCKS[3]),
        FifthBlocks => blocks(&BLOCKS[4]),
        ShurikenStruck | HadokenStruck | Ends | EndsUnnamed => HitReach::default(),
    }
}

const BLOCKS: [Blocks; 5] = {
    const fn stack(broken: u32, points: u32, pays: bool) -> Blocks {
        Blocks {
            broken,
            points,
            pays,
        }
    }
    [
        stack(0x1943a, 0x43524, false),
        stack(0x19456, 0x43572, true),
        stack(0x19472, 0x435ba, false),
        stack(0x1948e, 0x43602, false),
        stack(0x194aa, 0x4364a, false),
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
        if self.game.lineup.is_some() {
            return self.effect_against_any(s);
        }
        if self.touches(s, self.effect_target(s)) {
            self.effect_lands(s);
        }
    }

    /// What the effect does on its target: a fighter's own projectile's
    /// hit, or its routine's, which may then score for him (ADR-0049).
    fn effect_lands(&mut self, s: usize) {
        let own = self.effect(s).own;
        if let Some(lands) = own.lands {
            return self.own_effect_lands(s, lands);
        }
        let Some(score) = own.scores else {
            return self.effect_hits(s, self.effect(s).on_target);
        };
        let target = self.effect_target(s);
        let before = (self.fighter(target).mv, self.fighter(target).stream);
        self.effect_hits(s, self.effect(s).on_target);
        let after = (self.fighter(target).mv, self.fighter(target).stream);
        if after != before && after.0 >= super::damage::FIRST_REACTION {
            let (me, _) = self.player_entities(self.effect_owner(s));
            if let Some(damage) = self.own_damage(me, score) {
                self.score_points(me, damage.points);
                numbers::check_top_score(self, self.player_of(me));
            }
        }
    }

    /// A fighter's own projectile lands, as the Hadoken does, with his own
    /// damage, into his own effect; it never slows the fight.
    fn own_effect_lands(&mut self, s: usize, lands: Lands) {
        self.transform_into_own(s, lands.becomes);
        let (me, other) = self.player_entities(self.effect_owner(s));
        let guarded = self.fighter(other).action.has(Action::GUARDING);
        let Some(damage) = self.own_damage(me, if guarded { lands.chip } else { lands.hit }) else {
            return;
        };
        if lands.ends_hold {
            self.end_hold(me);
        }
        self.score_points(me, damage.points);
        numbers::check_top_score(self, self.player_of(me));
        let quarters = self.rules_own_projectile_damage(guarded, damage.damage);
        self.damage(me, quarters, guarded);
        self.react_with(me, other, damage, Struck::projectile(guarded));
    }

    /// The damage entry at `place` in the typed data of the fighter at `me`.
    fn own_damage(&self, me: FighterSlot, place: u16) -> Option<crate::fighter_data::Damage> {
        self.loaded(me)?.data.damage.get(usize::from(place)).copied()
    }

    /// Whether an effect touches the body of `target`, and he can be hit.
    fn touches(&self, s: usize, target: FighterSlot) -> bool {
        !self.fighter(target).flags.has(FrameFlags::SAFE)
            && self
                .effect_box(self.effect(s))
                .overlaps(&self.fighter(target).body())
    }

    /// In a line-up an effect hits the first fighter on the other side it
    /// touches, the nearest to its owner first: he becomes its target, and
    /// its owner's opponent (ADR-0043), unless a rule holds the owner to the
    /// one he has, who is his again once it lands.
    fn effect_against_any(&mut self, s: usize) {
        let id = self.effect_owner(s);
        let owner = self.fighter_of(id);
        let held = self.rules_opponent_held(owner).then(|| self.player(id).other_fighter).flatten();
        for target in self.opponents(owner) {
            if self.touches(s, target) {
                self.effect_mut(s).target = Some(self.player_of(target));
                self.aim(owner, target);
                self.effect_lands(s);
                if let Some(held) = held {
                    self.aim(owner, held);
                }
                return;
            }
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
            match self.effect(s).own.attack_breaks {
                Some(name) => self.own_effect_struck(s, name),
                None => self.effect_hits(s, self.effect(s).on_attack),
            }
        }
    }

    /// As the Hadoken's is put out by an attack of the CPU's, into the
    /// fighter's own effect, and his hold left alone.
    fn own_effect_struck(&mut self, s: usize, becomes: EffectName) {
        if self.puts_out_hadoken() {
            self.transform_into_own(s, becomes);
        }
    }

    fn puts_out_hadoken(&self) -> bool {
        self.game.play.mode != GameMode::Versus && self.rb(PUTS_OUT_HADOKEN + self.game.play.stage as u32) == 1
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
            if let Some(name) = self.effect(s).own.projectile_breaks {
                self.transform_into_own(s, name);
                return self.end_projectile(other);
            }
            match self.routine(self.effect(s).on_projectile) {
                Some(MeetingRoutine::HadokenMeets) => self.projectiles_meet(s, other),
                None => {}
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
    fn effect_hits(&mut self, s: usize, handler: Handler<EffectRoutine>) {
        use EffectRoutine::*;
        let Some(routine) = self.routine(handler) else {
            return;
        };
        match routine {
            ShurikenHits => self.shuriken_hits(s),
            ShurikenStruck => self.shuriken_struck(s),
            HadokenHits => self.hadoken_hits(s),
            HadokenStruck => self.hadoken_struck(s),
            TigerShotHits => self.tiger_shot_hits(s),
            Ends | EndsUnnamed => self.end_effect(s),
            FirstBlocks => self.break_blocks(s, &BLOCKS[0]),
            SecondBlocks => self.break_blocks(s, &BLOCKS[1]),
            ThirdBlocks => self.break_blocks(s, &BLOCKS[2]),
            FourthBlocks => self.break_blocks(s, &BLOCKS[3]),
            FifthBlocks => self.break_blocks(s, &BLOCKS[4]),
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
        // The original's shurikens cannot be guarded, kept deliberately (the
        // fix is `standard_high_low_block`).
        if self.rules_guards_shuriken(other) {
            self.queue_sound(super::GUARD_SOUND);
            return;
        }
        let damage = self.damage_entry(me, SHURIKEN_HIT).damage;
        self.damage(me, damage, false);
        self.react(me, other, SHURIKEN_HIT, Struck::Projectile);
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
        let quarters = self.entry_damage(me, entry, guarded);
        self.damage(me, quarters, guarded);
        if !guarded {
            self.slow_down(me);
        }
        self.react(me, other, entry, Struck::projectile(guarded));
    }

    /// An attack of the CPU's puts it out in the later countries.
    ///
    /// ROM: maincpu 0x43490..0x434d0 (pass 2)
    fn hadoken_struck(&mut self, s: usize) {
        if self.puts_out_hadoken() {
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
        let quarters = self.entry_damage(me, entry, guarded);
        self.damage(me, quarters, guarded);
        if !guarded {
            self.slow_down(me);
        }
        self.react(me, other, entry, Struck::projectile(guarded));
    }

    /// ROM: maincpu 0x434e4..0x4364a (pass 2)
    fn break_blocks(&mut self, s: usize, blocks: &Blocks) {
        self.spawn_effect(self.effect_target(s), PIECES);
        let effect = self.effect_mut(s);
        effect.stream = crate::fighter_data::EffectAt::Rom(blocks.broken);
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
