//! The effects' state: a slot for each of the sprites that sparks,
//! projectiles, the map's plane and the like are drawn with.

use super::effects::MEETS_PROJECTILES;
use crate::canonical::{canonical_enum, canonical_struct};
use crate::fighter_data::{EffectAt, EffectName, EffectTemplate, OnAttack, OnProjectile, OnTarget};
use crate::routines::{EffectRoutine, Handler, MeetingRoutine};
#[cfg(any(test, feature = "projection"))]
use crate::fighter::OBJ_BASE;
use crate::fighters::player::PlayerId;
#[cfg(any(test, feature = "projection"))]
use crate::state::image;
pub(crate) use sf_video::scene::Sprite;

canonical_struct!(Sprite, "Sprite.v1", { code, attribute, y, x });

/// The bytes of an object, and of the part of it a template gives.
pub(crate) const OBJECT_SIZE: usize = 0x40;
pub(crate) const TEMPLATE_SIZE: usize = 0x20;
/// A template's bytes, as [`Effect::from_bytes`] reads them: what it
/// collides with, its stream, and what it does against the fighter it is
/// aimed at, that fighter's attack, and another projectile.
pub(crate) mod template {
    pub(crate) const COLLIDES: u32 = 0xe;
    pub(crate) const STREAM: u32 = 0x10;
    pub(crate) const ON_TARGET: u32 = 0x14;
    pub(crate) const ON_ATTACK: u32 = 0x18;
    pub(crate) const ON_PROJECTILE: u32 = 0x1c;
}
/// The objects before the effects', and the effects' slots.
const PLAIN: usize = 4;
pub(crate) const SLOTS: usize = 12;
#[cfg(any(test, feature = "projection"))]
const EFFECTS_AT: u32 = OBJ_BASE + (PLAIN * OBJECT_SIZE) as u32;
#[cfg(any(test, feature = "projection"))]
const END: u32 = EFFECTS_AT + (SLOTS * OBJECT_SIZE) as u32;

/// How far an effect is. The code tells 0 and 1 from the rest, and writes
/// 0 and 2; the templates' is 1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum EffectState {
    /// The slot is free.
    #[default]
    Free,
    /// Waiting for its first frame.
    New,
    Live,
}

canonical_enum!(EffectState, "EffectState.v1"; Free => 0, New => 1, Live => 2);

impl EffectState {
    fn of(byte: u8) -> Self {
        match byte {
            0 => EffectState::Free,
            1 => EffectState::New,
            _ => EffectState::Live,
        }
    }
}

/// An effect. A slot that is free keeps what its last one left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Effect {
    pub(crate) sprite: Sprite,
    pub(crate) state: EffectState,
    /// The frames left of the stream's current frame, and what it moves by
    /// in each.
    pub(crate) frames: u8,
    pub(crate) y_step: i8,
    pub(crate) x_step: i8,
    /// Half its collision box.
    pub(crate) half_height: u8,
    pub(crate) half_width: u8,
    /// What it collides with, a bit each: the target, its attack, another
    /// projectile.
    pub(crate) collides: u8,
    /// The sound it starts with, 0 for none.
    pub(crate) sound: u8,
    /// The next entry of its stream: the ROM's address, or a place in a
    /// given fighter's animations (ADR-0047).
    pub(crate) stream: EffectAt,
    /// What handles a collision with each of the three.
    pub(crate) on_target: Handler<EffectRoutine>,
    pub(crate) on_attack: Handler<EffectRoutine>,
    pub(crate) on_projectile: Handler<MeetingRoutine>,
    /// What a fighter's own effect does where it is no routine of the
    /// game's (ADR-0049), or scores when its routine lands.
    pub(crate) own: OwnHandling,
    /// The player it belongs to, and the one it is aimed at. An effect that
    /// hits nothing leaves the ones its slot had; none before the first
    /// that does.
    pub(crate) owner: Option<PlayerId>,
    pub(crate) target: Option<PlayerId>,
    /// The stream's loop: the passes left, and its first entry.
    pub(crate) loops: u8,
    pub(crate) loop_start: EffectAt,
}

canonical_struct!(Effect, "Effect.v3", {
    sprite, state, frames, y_step, x_step, half_height, half_width, collides,
    sound, stream, on_target, on_attack, on_projectile, own, owner, target, loops,
    loop_start,
});

/// What a fighter's own effect does in a routine's place, on the target,
/// an attack box and a projectile (ADR-0049); none for the game's own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct OwnHandling {
    /// Where it lands its own damage, and what it becomes.
    pub(crate) lands: Option<Lands>,
    /// The points its routine's hit scores: a damage entry's, by its place.
    pub(crate) scores: Option<u16>,
    /// What it breaks up into against an attack box, and a projectile.
    pub(crate) attack_breaks: Option<EffectName>,
    pub(crate) projectile_breaks: Option<EffectName>,
}

/// A projectile's own hit: its damage entries' places, what it becomes,
/// and whether it cuts its thrower's hold short.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Lands {
    pub(crate) hit: u16,
    pub(crate) chip: u16,
    pub(crate) becomes: EffectName,
    pub(crate) ends_hold: bool,
}

canonical_struct!(OwnHandling, "OwnHandling.v1", { lands, scores, attack_breaks, projectile_breaks });
canonical_struct!(Lands, "Lands.v1", { hit, chip, becomes, ends_hold });

impl OwnHandling {
    fn of(template: &EffectTemplate) -> OwnHandling {
        OwnHandling {
            lands: match template.on_target {
                Some(OnTarget::Lands { hit, chip, becomes, ends_hold }) => Some(Lands { hit, chip, becomes, ends_hold }),
                _ => None,
            },
            scores: match template.on_target {
                Some(OnTarget::Scores { score, .. }) => Some(score),
                _ => None,
            },
            attack_breaks: match template.on_attack {
                Some(OnAttack::BreaksUp(name)) => Some(name),
                _ => None,
            },
            projectile_breaks: match template.on_projectile {
                Some(OnProjectile::BreaksUp(name)) => Some(name),
                _ => None,
            },
        }
    }
}

impl Effect {
    /// The effect in the original's bytes.
    pub(crate) fn from_bytes(bytes: &[u8; OBJECT_SIZE]) -> Self {
        let long = |at: usize| u32::from_be_bytes([0, 1, 2, 3].map(|i| bytes[at + i]));
        Effect {
            sprite: Sprite::from_bytes(bytes),
            state: EffectState::of(bytes[8]),
            frames: bytes[9],
            y_step: bytes[0xa] as i8,
            x_step: bytes[0xb] as i8,
            half_height: bytes[0xc],
            half_width: bytes[0xd],
            collides: bytes[0xe],
            sound: bytes[0xf],
            stream: EffectAt::Rom(long(0x10)),
            on_target: Handler::of(long(0x14)),
            on_attack: Handler::of(long(0x18)),
            on_projectile: Handler::of(long(0x1c)),
            own: OwnHandling::default(),
            owner: PlayerId::of_structure(long(0x20)),
            target: PlayerId::of_structure(long(0x24)),
            loops: bytes[0x28],
            loop_start: EffectAt::Rom(long(0x2a)),
        }
    }

    /// Become the effect of a template. The players and the loop are not
    /// in one, and stay.
    pub(crate) fn take_template(&mut self, template: &[u8; TEMPLATE_SIZE]) {
        let mut bytes = [0; OBJECT_SIZE];
        bytes[..TEMPLATE_SIZE].copy_from_slice(template);
        self.take(Effect::from_bytes(&bytes));
    }

    /// Become the effect of a typed template (ADR-0047), whose animation is
    /// kept at `stream`. Where it names no routine, the template's bytes
    /// there, `fillers`, are kept, as the original has them.
    pub(crate) fn take_typed(&mut self, template: &EffectTemplate, stream: EffectAt, fillers: [u32; 3]) {
        let named = |routine: Option<EffectRoutine>, bytes| routine.map_or(Handler::of(bytes), Handler::Named);
        self.take(Effect {
            sprite: template.sprite,
            state: EffectState::New,
            frames: template.frames,
            y_step: template.y_step,
            x_step: template.x_step,
            half_height: template.half_height,
            half_width: template.half_width,
            collides: template.collides,
            sound: template.sound,
            stream,
            on_target: named(template.on_target.and_then(OnTarget::routine), fillers[0]),
            on_attack: named(template.on_attack.and_then(OnAttack::routine), fillers[1]),
            on_projectile: (template.on_projectile.and_then(OnProjectile::routine)).map_or(Handler::of(fillers[2]), Handler::Named),
            own: OwnHandling::of(template),
            ..Effect::default()
        });
    }

    fn take(&mut self, new: Effect) {
        *self = Effect {
            owner: self.owner,
            target: self.target,
            loops: self.loops,
            loop_start: self.loop_start,
            ..new
        };
    }

    #[cfg(any(test, feature = "projection"))]
    fn to_bytes(self) -> [u8; OBJECT_SIZE] {
        let mut bytes = [0; OBJECT_SIZE];
        let mut set = |at: usize, of: &[u8]| bytes[at..at + of.len()].copy_from_slice(of);
        let structure = |player: Option<PlayerId>| player.map_or(0, PlayerId::structure);
        set(0, &self.sprite.to_bytes());
        set(8, &[self.state as u8, self.frames]);
        set(0xa, &[self.y_step as u8, self.x_step as u8]);
        set(0xc, &[self.half_height, self.half_width]);
        set(0xe, &[self.collides, self.sound]);
        set(0x28, &[self.loops]);
        for (at, long) in [
            (0x10, self.stream.address()),
            (0x14, self.on_target.address()),
            (0x18, self.on_attack.address()),
            (0x1c, self.on_projectile.address()),
            (0x20, structure(self.owner)),
            (0x24, structure(self.target)),
            (0x2a, self.loop_start.address()),
        ] {
            set(at, &long.to_be_bytes());
        }
        bytes
    }

    pub(crate) fn in_use(&self) -> bool {
        self.state != EffectState::Free
    }

    /// Free the slot. What it collides with stays, for the next to
    /// overwrite.
    pub(crate) fn free(&mut self) {
        self.state = EffectState::Free;
        self.sprite.hide();
    }

    /// Whether this is a projectile that another may meet.
    pub(crate) fn is_projectile(&self) -> bool {
        self.in_use() && self.collides & MEETS_PROJECTILES != 0
    }

    /// Half the size of its sprite.
    fn half(&self) -> u16 {
        if self.sprite.is_large() {
            0x10
        } else {
            8
        }
    }

    /// Its centre, x and y.
    ///
    /// ROM: maincpu 0x43234..0x43268 (pass 2)
    pub(crate) fn centre(&self) -> (u16, u16) {
        let half = self.half();
        (
            self.sprite.x.wrapping_add(half),
            self.sprite.y.wrapping_add(half),
        )
    }

    pub(crate) fn move_by(&mut self, x: u16, y: u16) {
        self.sprite.x = self.sprite.x.wrapping_add(x);
        self.sprite.y = self.sprite.y.wrapping_add(y);
    }

    /// Move an effect at a template's offset to that offset from (x, y).
    pub(crate) fn centre_on(&mut self, x: u16, y: u16) {
        let half = self.half();
        self.move_by(x.wrapping_sub(half), y.wrapping_sub(half));
    }

    /// Move by its step.
    pub(crate) fn step(&mut self) {
        self.move_by(self.x_step as u16, self.y_step as u16);
    }

    pub(crate) fn turn_step(&mut self) {
        self.x_step = self.x_step.wrapping_neg();
    }

    /// Turn a template's offset, step and sprite to the other side.
    pub(crate) fn flip(&mut self) {
        self.sprite.x = self.sprite.x.wrapping_neg();
        self.turn_step();
        self.sprite.attribute |= Sprite::FLIP_X;
    }
}

/// The objects before the fighters'.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Effects {
    /// No effect uses the first four; two of them are the first the service
    /// mode's sprite tests draw.
    pub(crate) plain: [Sprite; PLAIN],
    pub(crate) slots: [Effect; SLOTS],
}

canonical_struct!(Effects, "Effects.v1", { plain, slots });

impl Effects {
    /// How many objects these are.
    pub(crate) const OBJECTS: usize = PLAIN + SLOTS;

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(ram: &[u8]) -> Self {
        let object = |k: usize| -> [u8; OBJECT_SIZE] {
            image::bytes(ram, OBJ_BASE + (k * OBJECT_SIZE) as u32)
        };
        Effects {
            plain: std::array::from_fn(|k| Sprite::from_bytes(&object(k))),
            slots: std::array::from_fn(|k| Effect::from_bytes(&object(PLAIN + k))),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, ram: &mut [u8]) {
        for (at, sprite) in (OBJ_BASE..).step_by(OBJECT_SIZE).zip(&self.plain) {
            let mut bytes = [0; OBJECT_SIZE];
            bytes[..8].copy_from_slice(&sprite.to_bytes());
            image::set(ram, at, &bytes);
        }
        for (at, effect) in (EFFECTS_AT..).step_by(OBJECT_SIZE).zip(&self.slots) {
            image::set(ram, at, &effect.to_bytes());
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        (OBJ_BASE..END).contains(&address)
    }

    /// Give every object no state and no position.
    pub(crate) fn clear(&mut self) {
        self.plain.iter_mut().for_each(Sprite::hide);
        self.slots.iter_mut().for_each(Effect::free);
    }

    /// The sprite of the object `k`, if it is one of these.
    pub(crate) fn sprite_mut(&mut self, k: usize) -> Option<&mut Sprite> {
        match k.checked_sub(PLAIN) {
            None => self.plain.get_mut(k),
            Some(slot) => self.slots.get_mut(slot).map(|effect| &mut effect.sprite),
        }
    }

    /// Their sprites, in the order of the objects.
    pub(crate) fn sprites(&self) -> impl Iterator<Item = Sprite> + '_ {
        let slots = self.slots.iter().map(|effect| effect.sprite);
        self.plain.iter().copied().chain(slots)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_effects_go_back_to_the_bytes_they_came_from() {
        let mut ram: Vec<u8> = (0..0x8000u32).map(|i| (i * 7 + i / 256) as u8).collect();
        for k in 0..PLAIN + SLOTS {
            let object = OBJ_BASE + (k * OBJECT_SIZE) as u32;
            // What no code writes: the spare bytes, and all but the sprite
            // of the first four.
            let spare = if k < PLAIN { 8..0x40 } else { 0x2e..0x40 };
            image::set(&mut ram, object + spare.start, &vec![0; spare.len()]);
            if k >= PLAIN {
                image::set(&mut ram, object + 8, &[(k % 3) as u8]);
                image::set(&mut ram, object + 0x29, &[0]);
                let player = PlayerId::ALL[k % 3].structure();
                image::set(&mut ram, object + 0x20, &player.to_be_bytes());
                image::set(&mut ram, object + 0x24, &[0; 4]);
            }
        }
        let mut back: Vec<u8> = ram.iter().map(|b| !b).collect();
        Effects::load(&ram).project(&mut back);
        for (at, (was, is)) in ram.iter().zip(&back).enumerate() {
            let address = 0xff8000 + at as u32;
            let expected = if Effects::owns(address) { *was } else { !was };
            assert_eq!(*is, expected, "{address:#x}");
        }
    }

    #[test]
    fn a_template_leaves_the_players_and_the_loop() {
        let mut effect = Effect {
            owner: Some(PlayerId::P2),
            target: Some(PlayerId::Cpu),
            loops: 3,
            loop_start: EffectAt::Rom(0x18000),
            sound: 9,
            ..Effect::default()
        };
        let mut template = [0; TEMPLATE_SIZE];
        (template[8], template[0xb], template[0xf]) = (1, 0xfe, 4);
        effect.take_template(&template);
        assert_eq!(effect.state, EffectState::New);
        assert_eq!((effect.x_step, effect.sound, effect.loops), (-2, 4, 3));
        assert_eq!(effect.owner, Some(PlayerId::P2));
        assert_eq!(effect.target, Some(PlayerId::Cpu));
        assert_eq!(effect.loop_start, EffectAt::Rom(0x18000));
    }
}
