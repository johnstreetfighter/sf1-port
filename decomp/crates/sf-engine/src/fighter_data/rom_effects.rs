//! The ROM as a loader of a fighter's effects (ADR-0047): each template his
//! calls start, and each that those become, typed with its animation. The
//! layout beside them says where in the ROM each template and entry is,
//! and what bytes a template has in a routine's place where the typed one
//! names none, so that the state keeps the original's bytes. The check at
//! load walks the same typed effects ([`crate::known`]).

use super::effects::{Animation, EffectEntry, EffectFrame, EffectName, EffectPlace, EffectTemplate, OnAttack, OnProjectile, OnTarget};
use crate::display::effects::{CALL, CALL_BYTES, END, ENTRY_ADDRESS, FRAME_BYTES, HITS_TARGET, JUMP, MEETS_ATTACKS, MEETS_PROJECTILES};
use crate::display::state::{template, TEMPLATE_SIZE};
use crate::rom::Rom;
use crate::routines::{AnimationRoutine, EffectRoutine, Routine};
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::ops::Range;

/// The byte of a call that is its parameter.
const PARAMETER: u32 = 1;
/// The state a template's effect starts in: new.
const NEW: u8 = 1;
/// The most entries an animation may have: none of 1987's comes near it.
const MOST_ENTRIES: usize = 256;

/// Where a fighter's effects are in the ROM.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct EffectLayout {
    /// Each template's name, by its address, and the bytes it has in each
    /// routine's place: what it does on the target, on its attack and on
    /// another projectile.
    pub(crate) templates: HashMap<u32, (EffectName, [u32; 3])>,
    /// The entry at each address. An address two animations both run
    /// through has the place of the first.
    pub(crate) places: HashMap<u32, EffectPlace>,
    /// Each place's address, for the state.
    pub(crate) addresses: Vec<Vec<u32>>,
    /// A call whose bytes name no routine, by its address: the bytes and
    /// the parameter. The typed animation ends there.
    pub(crate) unnamed_calls: HashMap<u32, (u32, u8)>,
    /// The ROM's bytes the effects were read from.
    pub(crate) sources: Vec<Range<u32>>,
}

/// A fighter's effects, typed, and where they are in the ROM.
#[derive(Debug, Default)]
pub(crate) struct LoadedEffects {
    pub(crate) templates: BTreeMap<EffectName, EffectTemplate>,
    pub(crate) animations: Vec<Animation>,
    pub(crate) layout: EffectLayout,
    /// Each of his own effects that lands his own damage, with its hit and
    /// chip damage entries' addresses, which the loader puts in his
    /// damage and the template then names by place.
    pub(crate) lands: Vec<(EffectName, u32, u32)>,
    /// Each of his own effects whose hit is the game's routine scoring as
    /// another entry: the routine, and that entry.
    pub(crate) scores: Vec<(EffectName, EffectRoutine, u32)>,
}

/// A template's routine for what it collides with: none for what it does
/// not, nor where its bytes name none, which the layout keeps.
fn routine<R: Routine>(collides: u8, bit: u8, bytes: u32) -> Option<R> {
    if collides & bit != 0 {
        R::of_address(bytes)
    } else {
        None
    }
}

/// Load the effects of `names` and every one they become, from the ROM, or
/// from a bank table's scratch beside it (ADR-0050), where `own` has his
/// own effects' templates and gains those they become. None if an
/// animation is past what any of 1987's is, or a bank record is one the
/// loader does not know.
pub(crate) fn of_names(rom: Rom<'_>, names: impl IntoIterator<Item = EffectName>, own: &mut Vec<u32>) -> Option<LoadedEffects> {
    let mut loaded = LoadedEffects::default();
    let mut names: VecDeque<EffectName> = names.into_iter().chain((0..own.len()).map(|n| EffectName::Own(n as u8))).collect();
    while let Some(name) = names.pop_front() {
        if loaded.templates.contains_key(&name) {
            continue;
        }
        let at = match name {
            EffectName::Own(n) => *own.get(usize::from(n))?,
            _ => name.address(),
        };
        let long = |offset: u32| rom.long(at + offset);
        let collides = rom.byte(at + template::COLLIDES);
        // A template's effect is new, as the fight starts it.
        if rom.byte(at + 8) != NEW {
            return None;
        }
        let bytes = [template::ON_TARGET, template::ON_ATTACK, template::ON_PROJECTILE].map(long);
        // A handler the bank wrote is a record of his own rule (ADR-0049).
        let in_bank = [(HITS_TARGET, bytes[0]), (MEETS_ATTACKS, bytes[1]), (MEETS_PROJECTILES, bytes[2])]
            .map(|(bit, at)| (collides & bit != 0 && crate::fighter_data::bank::holds(at)).then_some(at));
        // Each handler is the game's routine, or one the bank's builder
        // wrote; a template may have some of each.
        let (own_target, own_attack, own_projectile) = own_handlers(rom, own, in_bank)?;
        let on_target = match (own_target, in_bank[0]) {
            (Some(OnTarget::Lands { .. }), Some(record)) => {
                loaded.lands.push((name, rom.long(record + 4), rom.long(record + 8)));
                own_target
            }
            (Some(OnTarget::Scores { routine, .. }), Some(record)) => {
                loaded.scores.push((name, routine, rom.long(record + 8)));
                own_target
            }
            (Some(_), _) => own_target,
            (None, _) => routine(collides, HITS_TARGET, bytes[0]).map(OnTarget::Rom),
        };
        let on_attack = own_attack.or_else(|| routine(collides, MEETS_ATTACKS, bytes[1]).map(OnAttack::Rom));
        let on_projectile = own_projectile.or_else(|| routine(collides, MEETS_PROJECTILES, bytes[2]).map(OnProjectile::Rom));
        // What the game's routines become.
        let rom_target = match on_target {
            Some(OnTarget::Rom(r) | OnTarget::Scores { routine: r, .. }) => Some(r),
            _ => None,
        };
        let rom_attack = match on_attack {
            Some(OnAttack::Rom(r)) => Some(r),
            _ => None,
        };
        names.extend(rom_target.into_iter().chain(rom_attack).filter_map(crate::hits::effect_becomes));
        names.extend(matches!(on_projectile, Some(OnProjectile::Rom(_))).then_some(crate::hits::MEETING_BECOMES));
        let animation = loaded.animation(rom, long(template::STREAM))?;
        let digit = |offset: usize| rom.byte(at + offset as u32);
        let mut sprite_bytes = [0; 8];
        for (i, byte) in sprite_bytes.iter_mut().enumerate() {
            *byte = digit(i);
        }
        loaded.templates.insert(
            name,
            EffectTemplate {
                sprite: sf_video::scene::Sprite::from_bytes(&sprite_bytes),
                frames: digit(9),
                y_step: digit(0xa) as i8,
                x_step: digit(0xb) as i8,
                half_height: digit(0xc),
                half_width: digit(0xd),
                collides,
                sound: digit(0xf),
                animation,
                on_target,
                on_attack,
                on_projectile,
            },
        );
        names.extend(loaded.templates[&name].becomes());
        loaded.layout.templates.insert(at, (name, bytes));
        loaded.layout.sources.push(at..at + TEMPLATE_SIZE as u32);
    }
    Some(loaded)
}


/// A bank template's handlers, from their records: against a fighter, an
/// attack box and another projectile. A fighter's lands his damage, whose
/// places the loader puts in once his damage is known; each breaks up into
/// the template the record names, one of his own. None for a record the
/// loader does not know.
fn own_handlers(rom: Rom<'_>, own: &mut Vec<u32>, [target, attack, projectile]: [Option<u32>; 3]) -> Option<(Option<OnTarget>, Option<OnAttack>, Option<OnProjectile>)> {
    use crate::fighter_data::bank::{own_effect, ROUTINE_EFFECT_HIT, ROUTINE_EFFECT_ROM_HIT, ROUTINE_EFFECT_VS_ATTACK, ROUTINE_EFFECT_VS_PROJECTILE};
    let on_target = match target {
        Some(at) if rom.byte(at) == ROUTINE_EFFECT_HIT => Some(OnTarget::Lands {
            hit: 0,
            chip: 0,
            becomes: own_effect(own, rom.long(at + 12)),
            ends_hold: rom.byte(at + 1) & 1 != 0,
        }),
        // The game's hit, scoring as the entry the record names.
        Some(at) if rom.byte(at) == ROUTINE_EFFECT_ROM_HIT => {
            Some(OnTarget::Scores { routine: EffectRoutine::of_address(rom.long(at + 4))?, score: 0 })
        }
        Some(_) => return None,
        None => None,
    };
    let breaks_up = |own: &mut Vec<u32>, at: Option<u32>, kind: u8| -> Option<Option<EffectName>> {
        match at {
            Some(at) if rom.byte(at) == kind => Some(Some(own_effect(own, rom.long(at + 4)))),
            Some(_) => None,
            None => Some(None),
        }
    };
    let on_attack = breaks_up(own, attack, ROUTINE_EFFECT_VS_ATTACK)?.map(OnAttack::BreaksUp);
    let on_projectile = breaks_up(own, projectile, ROUTINE_EFFECT_VS_PROJECTILE)?.map(OnProjectile::BreaksUp);
    Some((on_target, on_attack, on_projectile))
}

impl LoadedEffects {
    /// The place of the animation from `address`, walking it and each it
    /// jumps to where they are not yet loaded.
    fn animation(&mut self, rom: Rom<'_>, address: u32) -> Option<EffectPlace> {
        let mut pending = VecDeque::from([address]);
        let mut jumps: Vec<(EffectPlace, u32)> = Vec::new();
        while let Some(start) = pending.pop_front() {
            if self.layout.places.contains_key(&start) {
                continue;
            }
            let index = u16::try_from(self.animations.len()).ok()?;
            let mut entries = Vec::new();
            let mut addresses = Vec::new();
            let mut at = start;
            loop {
                if entries.len() >= MOST_ENTRIES {
                    return None;
                }
                let place = EffectPlace { animation: index, entry: entries.len() as u16 };
                self.layout.places.entry(at).or_insert(place);
                let (entry, size) = match rom.byte(at) {
                    CALL => {
                        let bytes = rom.long(at + ENTRY_ADDRESS);
                        let parameter = rom.byte(at + PARAMETER);
                        match AnimationRoutine::of_address(bytes) {
                            // The ranking's own: they take the next entry
                            // from the ROM's addresses.
                            Some(AnimationRoutine::MoveCursor | AnimationRoutine::ChooseLetter) => return None,
                            Some(routine) => (EffectEntry::Call { routine, parameter }, CALL_BYTES),
                            None => {
                                self.layout.unnamed_calls.insert(at, (bytes, parameter));
                                (EffectEntry::End, CALL_BYTES)
                            }
                        }
                    }
                    JUMP => {
                        let target = rom.long(at + ENTRY_ADDRESS);
                        jumps.push((place, target));
                        pending.push_back(target);
                        (EffectEntry::GoTo(EffectPlace::default()), CALL_BYTES)
                    }
                    END => (EffectEntry::End, 1),
                    _ => {
                        let frame = EffectFrame::of_bytes(std::array::from_fn(|i| rom.byte(at + i as u32)));
                        (EffectEntry::Frame(frame), FRAME_BYTES)
                    }
                };
                self.layout.sources.push(at..at + size);
                let ends = !matches!(entry, EffectEntry::Frame(_) | EffectEntry::Call { .. });
                entries.push(entry);
                addresses.push(at);
                if ends {
                    break;
                }
                at += size;
            }
            self.animations.push(Animation { entries });
            self.layout.addresses.push(addresses);
        }
        for (place, target) in jumps {
            let target = *self.layout.places.get(&target)?;
            self.animations[usize::from(place.animation)].entries[usize::from(place.entry)] = EffectEntry::GoTo(target);
        }
        self.layout.places.get(&address).copied()
    }
}
