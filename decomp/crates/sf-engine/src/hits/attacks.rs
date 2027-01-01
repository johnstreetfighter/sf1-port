//! The frames' hit functions: what each attack does where it touches. The
//! original has a routine for each, a near-copy of one of the shapes here
//! with its own constants.

use super::damage::{INNER_HIT, STRENGTH_ENTRIES};
use super::{guarded_entries, HitReach, GUARD_SOUND};
use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, FrameFlags, Move};
use crate::rules::Struck;
use crate::rom::Rom;
use crate::routines::AttackRoutine;

/// The Shoryuken's and the Tatsumaki's damage entries, and how much further
/// on the guarded Tatsumaki's is in each country.
pub(crate) const SHORYUKEN_HIT: u32 = 0x45f52;
pub(crate) const TATSUMAKI_HIT: u32 = 0x46012;
const TATSUMAKI_CHIPS: u32 = 0x45fa8;

/// Of the jump's attacks: the punch straight up.

/// The strength above which the crouching punch has its second spark. The
/// buttons' strengths go up to 3.
const STRONG: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Attack {
    Normal(Normal),
    /// It cannot be guarded, and hits again in each of its frames that can,
    /// kept deliberately (the fix is `balanced_roster`).
    Shoryuken {
        spark: u32,
    },
    /// It goes through a fighter already hit, and hurts one that guards.
    Tatsumaki {
        spark: u32,
    },
    /// The CPU's attacks score nothing. One of them has no guard.
    Cpu {
        spark: u32,
        entries: u32,
        guard: Option<Height>,
    },
}

/// Ryu's and Ken's attacks but the specials.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Normal {
    spark: Spark,
    height: Height,
    /// The damage entries: the outer box's and the inner one's; or those
    /// two for each strength.
    entries: u32,
    /// How many strengths have their own entries, from 1: 1 for an attack
    /// whose entries are the same for every strength. The crouching kick
    /// has two; its third strength is the sweep.
    strengths: i32,
    /// Where the attacker's stream goes on if the attack is guarded.
    recoil: Option<u32>,
}

/// Which guard stops an attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Height {
    /// The standing one.
    High,
    /// The crouching one.
    Low,
    /// The standing one: an attack from a jump. The original has no
    /// difference from [`Height::High`]; an optional fix has.
    Jumping,
}

/// The template of the effect an attack leaves where it hits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Spark {
    Same(u32),
    /// Up to [`STRONG`], and above.
    ByStrength(u32, u32),
    /// Of [`Move::PUNCH_JUMPING_UP`], and of the other jumps.
    ByMove(u32, u32),
}

/// Where an attack routine can take a fight, for the check at load
/// ([`crate::known`]). It goes with [`Bus::strike`].
pub(crate) fn reach(rom: Rom<'_>, routine: AttackRoutine) -> HitReach {
    let both_boxes = |entry: u32| [entry, entry + INNER_HIT];
    match attack(routine) {
        Attack::Normal(Normal {
            spark,
            entries,
            strengths,
            recoil,
            ..
        }) => {
            let templates = match spark {
                Spark::Same(template) => vec![template],
                Spark::ByStrength(one, other) | Spark::ByMove(one, other) => vec![one, other],
            };
            let entries = (1..=strengths)
                .map(|strength| entries.wrapping_add_signed((strength - 1) * STRENGTH_ENTRIES))
                .flat_map(both_boxes)
                .collect();
            HitReach {
                templates,
                streams: recoil.into_iter().collect(),
                entries,
                ..HitReach::default()
            }
        }
        Attack::Shoryuken { spark } => HitReach {
            templates: vec![spark],
            entries: vec![SHORYUKEN_HIT],
            ..HitReach::default()
        },
        Attack::Tatsumaki { spark } => HitReach {
            templates: vec![spark],
            entries: std::iter::once(TATSUMAKI_HIT)
                .chain(guarded_entries(rom, TATSUMAKI_CHIPS, TATSUMAKI_HIT))
                .collect(),
            ..HitReach::default()
        },
        Attack::Cpu { spark, entries, .. } => HitReach {
            templates: vec![spark],
            entries: both_boxes(entries).to_vec(),
            ..HitReach::default()
        },
    }
}

/// What a hit function does: its spark, its damage entries, its guard. Of
/// two in a row alike the first is Ryu's and the second Ken's.
fn attack(routine: AttackRoutine) -> Attack {
    use Height::{High, Jumping, Low};
    use Spark::{ByMove, ByStrength, Same};
    let normal = |spark, height, entries, strengths, recoil| {
        Attack::Normal(Normal {
            spark,
            height,
            entries,
            strengths,
            recoil,
        })
    };
    let high = |spark, entries| normal(spark, High, entries, 1, None);
    let low = |spark, entries| normal(spark, Low, entries, 1, None);
    let recoiling = |spark, entries, recoil| normal(spark, High, entries, 1, Some(recoil));
    let low_by_strength = |spark, entries, strengths| normal(spark, Low, entries, strengths, None);
    let jumping = |spark, entries| normal(spark, Jumping, entries, 3, None);
    let cpu = |spark, entries, guard| Attack::Cpu {
        spark,
        entries,
        guard,
    };
    use AttackRoutine::*;
    match routine {
        // A light punch.
        RyuLightPunch => high(Same(0x184fc), 0x45b6e),
        KenLightPunch => high(Same(0x1875c), 0x45b6e),
        // Move 0xe, a punch no button picks.
        RyuPunchNoButtonPicks => high(Same(0x1851c), 0x45bfc),
        KenPunchNoButtonPicks => high(Same(0x1877c), 0x45bfc),
        // A medium punch.
        RyuMediumPunch => high(Same(0x1853c), 0x45c88),
        KenMediumPunch => high(Same(0x1879c), 0x45c88),
        // A heavy punch.
        RyuHeavyPunch => high(Same(0x1853c), 0x45d16),
        KenHeavyPunch => high(Same(0x1879c), 0x45d16),
        // The crouching punches.
        RyuCrouchingPunch => low_by_strength(ByStrength(0x1855c, 0x1857c), 0x45de0, 3),
        KenCrouchingPunch => low_by_strength(ByStrength(0x187bc, 0x187dc), 0x45de0, 3),
        // The punches in a jump.
        RyuJumpPunch => jumping(ByMove(0x1859c, 0x185bc), 0x45eca),
        KenJumpPunch => jumping(ByMove(0x187fc, 0x1881c), 0x45eca),
        // The Shoryuken.
        RyuShoryuken => Attack::Shoryuken { spark: 0x1853c },
        KenShoryuken => Attack::Shoryuken { spark: 0x1879c },
        // The Tatsumaki.
        RyuTatsumaki => Attack::Tatsumaki { spark: 0x186bc },
        KenTatsumaki => Attack::Tatsumaki { spark: 0x1891c },
        // A light kick.
        RyuLightKick => high(Same(0x185bc), 0x460a8),
        KenLightKick => high(Same(0x1881c), 0x460a8),
        // A medium kick.
        RyuMediumKick => recoiling(Same(0x185dc), 0x46154, 0xf4a),
        KenMediumKick => recoiling(Same(0x1883c), 0x46154, 0x3028),
        // A heavy kick's two frames, Ryu's and then Ken's.
        RyuHeavyKick => recoiling(Same(0x1861c), 0x46240, 0x10b4),
        RyuHeavyKickLater => recoiling(Same(0x185fc), 0x46240, 0x1094),
        KenHeavyKick => recoiling(Same(0x1887c), 0x46240, 0x3192),
        KenHeavyKickLater => recoiling(Same(0x1885c), 0x46240, 0x3172),
        // The light and medium crouching kicks.
        RyuCrouchingKick => low_by_strength(Same(0x1863c), 0x462e0, 2),
        KenCrouchingKick => low_by_strength(Same(0x1889c), 0x462e0, 2),
        // The sweep.
        RyuSweep => low(Same(0x1865c), 0x4637e),
        KenSweep => low(Same(0x188bc), 0x4637e),
        // The kicks in a jump.
        RyuJumpKickUp => jumping(Same(0x1867c), 0x46462),
        KenJumpKickUp => jumping(Same(0x188dc), 0x46462),
        RyuJumpKickUpLater => jumping(Same(0x1869c), 0x46462),
        KenJumpKickUpLater => jumping(Same(0x188fc), 0x46462),
        RyuJumpKickAcross => jumping(Same(0x186bc), 0x46462),
        KenJumpKickAcross => jumping(Same(0x1891c), 0x46462),
        // Geki's.
        Geki1 => cpu(0x18984, 0x464f0, Some(High)),
        Geki2 => cpu(0x18984, 0x4655e, Some(Low)),
        Geki3 => cpu(0x18984, 0x465cc, Some(High)),
        Geki4 => cpu(0x18b04, 0x4663a, Some(High)),
        // Retsu's.
        Retsu1 => cpu(0x18984, 0x466a8, Some(High)),
        Retsu2 => cpu(0x18964, 0x46716, Some(High)),
        Retsu3 => cpu(0x18a24, 0x46784, Some(High)),
        Retsu4 => cpu(0x18a44, 0x467f2, Some(High)),
        Retsu5 => cpu(0x18ac4, 0x46860, Some(High)),
        Retsu6 => cpu(0x18b04, 0x468ce, Some(High)),
        Retsu7 => cpu(0x18aa4, 0x4691e, None),
        // Mike's.
        Mike1 => cpu(0x18964, 0x4698c, Some(High)),
        Mike2 => cpu(0x18984, 0x469fa, Some(Low)),
        Mike3 => cpu(0x18984, 0x46a68, Some(High)),
        Mike4 => cpu(0x18984, 0x46ad6, Some(High)),
        // Joe's.
        Joe1 => cpu(0x18984, 0x46b44, Some(High)),
        Joe2 => cpu(0x18984, 0x46bb2, Some(High)),
        Joe3 => cpu(0x18984, 0x46c20, Some(Low)),
        Joe4 => cpu(0x18984, 0x46c8e, Some(High)),
        Joe5 => cpu(0x18a24, 0x46cfc, Some(Low)),
        Joe6 => cpu(0x18a44, 0x46d6a, Some(High)),
        Joe7 => cpu(0x18ac4, 0x46dd8, Some(High)),
        Joe8 => cpu(0x18b04, 0x46e46, Some(High)),
        // Lee's.
        Lee1 => cpu(0x18944, 0x46eb4, Some(High)),
        Lee2 => cpu(0x18984, 0x46f22, Some(High)),
        Lee3 => cpu(0x18984, 0x46f90, Some(High)),
        Lee4 => cpu(0x18a24, 0x46ffe, Some(High)),
        Lee5 => cpu(0x18a44, 0x4706c, Some(High)),
        Lee6 => cpu(0x18ac4, 0x470da, Some(High)),
        Lee7 => cpu(0x18b04, 0x47148, Some(High)),
        Lee8 => cpu(0x18b04, 0x471b6, Some(High)),
        Lee9 => cpu(0x18aa4, 0x47224, Some(Low)),
        // Gen's.
        Gen1 => cpu(0x18984, 0x47292, Some(High)),
        Gen2 => cpu(0x18984, 0x47300, Some(High)),
        Gen3 => cpu(0x189a4, 0x4736e, Some(Low)),
        Gen4 => cpu(0x18984, 0x473dc, Some(High)),
        Gen5 => cpu(0x18ac4, 0x4744a, Some(High)),
        Gen6 => cpu(0x18b04, 0x474b8, Some(High)),
        Gen7 => cpu(0x18b04, 0x47526, Some(High)),
        Gen8 => cpu(0x18aa4, 0x47594, Some(Low)),
        // Birdie's.
        Birdie1 => cpu(0x18964, 0x47602, Some(High)),
        Birdie2 => cpu(0x18984, 0x47670, Some(High)),
        Birdie3 => cpu(0x18984, 0x476de, Some(Low)),
        Birdie4 => cpu(0x18964, 0x4774c, Some(Low)),
        Birdie5 => cpu(0x18984, 0x477ba, Some(High)),
        Birdie6 => cpu(0x18a04, 0x47828, Some(High)),
        Birdie7 => cpu(0x18a04, 0x47896, Some(High)),
        Birdie8 => cpu(0x18ac4, 0x47904, Some(High)),
        // Eagle's.
        Eagle1 => cpu(0x18984, 0x47972, Some(High)),
        Eagle2 => cpu(0x18984, 0x479e0, Some(High)),
        Eagle3 => cpu(0x18964, 0x47a4e, Some(Low)),
        Eagle4 => cpu(0x18984, 0x47abc, Some(High)),
        Eagle5 => cpu(0x18ac4, 0x47b2a, Some(High)),
        Eagle6 => cpu(0x18a04, 0x47b98, Some(High)),
        Eagle7 => cpu(0x189c4, 0x47c06, Some(Low)),
        // Adon's.
        Adon1 => cpu(0x18984, 0x47c74, Some(High)),
        Adon2 => cpu(0x18964, 0x47ce2, Some(Low)),
        Adon3 => cpu(0x18984, 0x47d50, Some(High)),
        Adon4 => cpu(0x18964, 0x47dbe, Some(High)),
        Adon5 => cpu(0x18ac4, 0x47e2c, Some(High)),
        Adon6 => cpu(0x189c4, 0x47e9a, Some(Low)),
        // Sagat's.
        Sagat1 => cpu(0x18984, 0x47f08, Some(High)),
        Sagat2 => cpu(0x18984, 0x47f76, Some(High)),
        Sagat3 => cpu(0x18964, 0x47fe4, Some(Low)),
        Sagat4 => cpu(0x18984, 0x48052, Some(High)),
        Sagat5 => cpu(0x18ac4, 0x480c0, Some(High)),
        Sagat6 => cpu(0x18a04, 0x4812e, Some(High)),
    }
}

impl Bus<'_> {
    /// The attack of the fighter `me` against `other`, if its frame can
    /// hit: where its box touches the outer one of the other's body, the
    /// frame's hit function runs, and the frame hits no more. A hit in the
    /// inner box as well has a damage entry of its own.
    ///
    /// Kept deliberately, in the ROM's frames (the fix is `balanced_roster`):
    /// a Shoryuken cannot be hit as it falls and lands, and Ryu's not in its
    /// first frame either, which Ken's can.
    ///
    /// ROM: maincpu 0x43e82..0x43fa8 (pass 2)
    pub(crate) fn strike(&mut self, me: FighterSlot, other: FighterSlot) {
        let (attacker, target) = (self.fighter(me), self.fighter(other));
        if !attacker.flags.has(FrameFlags::CAN_HIT) || target.flags.has(FrameFlags::SAFE) {
            return;
        }
        let area = attacker.attack_area();
        if !area.touches(&target.body()) {
            return;
        }
        let depth = if area.touches(&target.inner_body()) {
            INNER_HIT
        } else {
            0
        };
        let Some(routine) = self.routine(attacker.hit_function) else {
            return;
        };
        match attack(routine) {
            Attack::Normal(attack) => self.land_normal(me, other, attack, depth),
            Attack::Shoryuken { spark } => self.land_shoryuken(me, other, spark),
            Attack::Tatsumaki { spark } => self.land_tatsumaki(me, other, spark),
            Attack::Cpu {
                spark,
                entries,
                guard,
            } => {
                if self.guards_against_cpu(me, other, guard) {
                    self.queue_sound(GUARD_SOUND);
                    self.rules_attack_guarded(me, other);
                } else {
                    let entry = entries + depth;
                    let damage = self.cpu_damage(me, routine, entry, depth == INNER_HIT);
                    self.land_cpu(me, other, spark, entry, damage);
                }
            }
        }
        let flags = &mut self.fighter_mut(me).flags;
        *flags = flags.without(FrameFlags::CAN_HIT);
        self.rules_attack_connects(me);
    }

    /// ROM: maincpu 0x45af0..0x45d16 (pass 2); maincpu 0x45d26..0x45eca (pass 2); maincpu 0x4602a..0x460a8 (pass 2); maincpu 0x460b8..0x46240 (pass 2); maincpu 0x46250..0x46462 (pass 2)
    fn land_normal(&mut self, me: FighterSlot, other: FighterSlot, attack: Normal, depth: u32) {
        if self.guards(other, attack.height) {
            if let Some(stream) = attack.recoil {
                self.fighter_mut(me).stream = self.picked_stream(me, stream);
            }
            self.queue_sound(GUARD_SOUND);
            self.rules_attack_guarded(me, other);
            return;
        }
        let strength = self.fighter(me).strength;
        let mut entry = attack.entries + depth;
        if attack.strengths > 1 {
            entry = entry.wrapping_add_signed((strength as i8 as i32 - 1) * STRENGTH_ENTRIES);
        }
        let spark = match attack.spark {
            Spark::Same(template) => template,
            Spark::ByStrength(weak, _) if strength <= STRONG => weak,
            Spark::ByStrength(_, strong) => strong,
            Spark::ByMove(up, _) if self.fighter(me).mv == Move::PUNCH_JUMPING_UP => up,
            Spark::ByMove(_, across) => across,
        };
        self.land(me, other, spark, entry, false);
    }

    /// ROM: maincpu 0x45efa..0x45f52 (pass 2)
    fn land_shoryuken(&mut self, me: FighterSlot, other: FighterSlot, spark: u32) {
        self.rules_rising_special_connects(me);
        if self.rules_guards_shoryuken(other) {
            self.queue_sound(GUARD_SOUND);
            self.rules_attack_guarded(me, other);
        } else {
            self.land(me, other, spark, SHORYUKEN_HIT, false);
        }
    }

    /// ROM: maincpu 0x45f5a..0x46012 (pass 2)
    fn land_tatsumaki(&mut self, me: FighterSlot, other: FighterSlot, spark: u32) {
        match self
            .fighter(other)
            .action
            .only(Action::HIT.with(Action::GUARDING))
        {
            Action::HIT => {}
            Action::GUARDING => {
                self.rules_rising_special_connects(me);
                match self.guarded_entry(TATSUMAKI_CHIPS, TATSUMAKI_HIT) {
                    Some(entry) => self.land(me, other, spark, entry, true),
                    None => self.queue_sound(GUARD_SOUND),
                }
            }
            _ => {
                self.rules_rising_special_connects(me);
                self.land(me, other, spark, TATSUMAKI_HIT, false);
            }
        }
    }

    /// ROM: maincpu 0x46492..0x4663a (pass 2); maincpu 0x4664a..0x4691e (pass 2); maincpu 0x4692e..0x46ad6 (pass 2); maincpu 0x46ae6..0x46e46 (pass 2); maincpu 0x46e56..0x47224 (pass 2); maincpu 0x47234..0x47594 (pass 2); maincpu 0x475a4..0x47904 (pass 2); maincpu 0x47914..0x47c06 (pass 2); maincpu 0x47c16..0x47e9a (pass 2); maincpu 0x47eaa..0x4812e (pass 2)
    fn land_cpu(
        &mut self,
        me: FighterSlot,
        other: FighterSlot,
        spark: u32,
        entry: u32,
        damage: u8,
    ) {
        self.damage(me, damage, false);
        self.react(me, other, entry, Struck::Melee);
        self.spawn_effect(me, spark);
    }
}
