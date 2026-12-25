//! The frames' hit functions: what each attack does where it touches. The
//! original has a routine for each, a near-copy of one of the shapes here
//! with its own constants.

use super::damage::{INNER_HIT, STRENGTH_ENTRIES};
use super::GUARD_SOUND;
use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::{Action, FrameFlags, Move};

/// The Shoryuken's and the Tatsumaki's damage entries, and how much further
/// on the guarded Tatsumaki's is in each country.
pub(super) const SHORYUKEN_HIT: u32 = 0x45f52;
pub(super) const TATSUMAKI_HIT: u32 = 0x46012;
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
    by_strength: bool,
    /// Where the attacker's stream goes on if the attack is guarded.
    recoil: Option<u32>,
}

/// Which guard stops an attack.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Height {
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

/// The attack of the hit function at `function`: its spark, its damage
/// entries, its guard. Of two in a row alike the first is Ryu's and the
/// second Ken's.
fn attack(function: u32) -> Option<Attack> {
    use Height::{High, Jumping, Low};
    use Spark::{ByMove, ByStrength, Same};
    let normal = |spark, height, entries, by_strength, recoil| {
        Attack::Normal(Normal {
            spark,
            height,
            entries,
            by_strength,
            recoil,
        })
    };
    let high = |spark, entries| normal(spark, High, entries, false, None);
    let low = |spark, entries| normal(spark, Low, entries, false, None);
    let recoiling = |spark, entries, recoil| normal(spark, High, entries, false, Some(recoil));
    let low_by_strength = |spark, entries| normal(spark, Low, entries, true, None);
    let jumping = |spark, entries| normal(spark, Jumping, entries, true, None);
    let cpu = |spark, entries, guard| Attack::Cpu {
        spark,
        entries,
        guard,
    };
    Some(match function {
        // A light punch.
        0x45af0 => high(Same(0x184fc), 0x45b6e),
        0x45afa => high(Same(0x1875c), 0x45b6e),
        // Move 0xe, a punch no button picks.
        0x45b7e => high(Same(0x1851c), 0x45bfc),
        0x45b88 => high(Same(0x1877c), 0x45bfc),
        // A medium punch.
        0x45c0c => high(Same(0x1853c), 0x45c88),
        0x45c16 => high(Same(0x1879c), 0x45c88),
        // A heavy punch.
        0x45c98 => high(Same(0x1853c), 0x45d16),
        0x45ca2 => high(Same(0x1879c), 0x45d16),
        // The crouching punches.
        0x45d26 => low_by_strength(ByStrength(0x1855c, 0x1857c), 0x45de0),
        0x45d44 => low_by_strength(ByStrength(0x187bc, 0x187dc), 0x45de0),
        // The punches in a jump.
        0x45e10 => jumping(ByMove(0x1859c, 0x185bc), 0x45eca),
        0x45e2e => jumping(ByMove(0x187fc, 0x1881c), 0x45eca),
        // The Shoryuken.
        0x45efa => Attack::Shoryuken { spark: 0x1853c },
        0x45f04 => Attack::Shoryuken { spark: 0x1879c },
        // The Tatsumaki.
        0x45f5a => Attack::Tatsumaki { spark: 0x186bc },
        0x45f64 => Attack::Tatsumaki { spark: 0x1891c },
        // A light kick.
        0x4602a => high(Same(0x185bc), 0x460a8),
        0x46034 => high(Same(0x1881c), 0x460a8),
        // A medium kick.
        0x460b8 => recoiling(Same(0x185dc), 0x46154, 0xf4a),
        0x460d8 => recoiling(Same(0x1883c), 0x46154, 0x3028),
        // A heavy kick's two frames, Ryu's and then Ken's.
        0x46164 => recoiling(Same(0x1861c), 0x46240, 0x10b4),
        0x46184 => recoiling(Same(0x185fc), 0x46240, 0x1094),
        0x461a4 => recoiling(Same(0x1887c), 0x46240, 0x3192),
        0x461c4 => recoiling(Same(0x1885c), 0x46240, 0x3172),
        // The light and medium crouching kicks.
        0x46250 => low_by_strength(Same(0x1863c), 0x462e0),
        0x4625a => low_by_strength(Same(0x1889c), 0x462e0),
        // The sweep.
        0x46300 => low(Same(0x1865c), 0x4637e),
        0x4630a => low(Same(0x188bc), 0x4637e),
        // The kicks in a jump.
        0x4638e => jumping(Same(0x1867c), 0x46462),
        0x46398 => jumping(Same(0x188dc), 0x46462),
        0x463ae => jumping(Same(0x1869c), 0x46462),
        0x463b8 => jumping(Same(0x188fc), 0x46462),
        0x463ce => jumping(Same(0x186bc), 0x46462),
        0x463d8 => jumping(Same(0x1891c), 0x46462),
        // Geki's.
        0x46492 => cpu(0x18984, 0x464f0, Some(High)),
        0x46500 => cpu(0x18984, 0x4655e, Some(Low)),
        0x4656e => cpu(0x18984, 0x465cc, Some(High)),
        0x465dc => cpu(0x18b04, 0x4663a, Some(High)),
        // Retsu's.
        0x4664a => cpu(0x18984, 0x466a8, Some(High)),
        0x466b8 => cpu(0x18964, 0x46716, Some(High)),
        0x46726 => cpu(0x18a24, 0x46784, Some(High)),
        0x46794 => cpu(0x18a44, 0x467f2, Some(High)),
        0x46802 => cpu(0x18ac4, 0x46860, Some(High)),
        0x46870 => cpu(0x18b04, 0x468ce, Some(High)),
        0x468de => cpu(0x18aa4, 0x4691e, None),
        // Mike's.
        0x4692e => cpu(0x18964, 0x4698c, Some(High)),
        0x4699c => cpu(0x18984, 0x469fa, Some(Low)),
        0x46a0a => cpu(0x18984, 0x46a68, Some(High)),
        0x46a78 => cpu(0x18984, 0x46ad6, Some(High)),
        // Joe's.
        0x46ae6 => cpu(0x18984, 0x46b44, Some(High)),
        0x46b54 => cpu(0x18984, 0x46bb2, Some(High)),
        0x46bc2 => cpu(0x18984, 0x46c20, Some(Low)),
        0x46c30 => cpu(0x18984, 0x46c8e, Some(High)),
        0x46c9e => cpu(0x18a24, 0x46cfc, Some(Low)),
        0x46d0c => cpu(0x18a44, 0x46d6a, Some(High)),
        0x46d7a => cpu(0x18ac4, 0x46dd8, Some(High)),
        0x46de8 => cpu(0x18b04, 0x46e46, Some(High)),
        // Lee's.
        0x46e56 => cpu(0x18944, 0x46eb4, Some(High)),
        0x46ec4 => cpu(0x18984, 0x46f22, Some(High)),
        0x46f32 => cpu(0x18984, 0x46f90, Some(High)),
        0x46fa0 => cpu(0x18a24, 0x46ffe, Some(High)),
        0x4700e => cpu(0x18a44, 0x4706c, Some(High)),
        0x4707c => cpu(0x18ac4, 0x470da, Some(High)),
        0x470ea => cpu(0x18b04, 0x47148, Some(High)),
        0x47158 => cpu(0x18b04, 0x471b6, Some(High)),
        0x471c6 => cpu(0x18aa4, 0x47224, Some(Low)),
        // Gen's.
        0x47234 => cpu(0x18984, 0x47292, Some(High)),
        0x472a2 => cpu(0x18984, 0x47300, Some(High)),
        0x47310 => cpu(0x189a4, 0x4736e, Some(Low)),
        0x4737e => cpu(0x18984, 0x473dc, Some(High)),
        0x473ec => cpu(0x18ac4, 0x4744a, Some(High)),
        0x4745a => cpu(0x18b04, 0x474b8, Some(High)),
        0x474c8 => cpu(0x18b04, 0x47526, Some(High)),
        0x47536 => cpu(0x18aa4, 0x47594, Some(Low)),
        // Birdie's.
        0x475a4 => cpu(0x18964, 0x47602, Some(High)),
        0x47612 => cpu(0x18984, 0x47670, Some(High)),
        0x47680 => cpu(0x18984, 0x476de, Some(Low)),
        0x476ee => cpu(0x18964, 0x4774c, Some(Low)),
        0x4775c => cpu(0x18984, 0x477ba, Some(High)),
        0x477ca => cpu(0x18a04, 0x47828, Some(High)),
        0x47838 => cpu(0x18a04, 0x47896, Some(High)),
        0x478a6 => cpu(0x18ac4, 0x47904, Some(High)),
        // Eagle's.
        0x47914 => cpu(0x18984, 0x47972, Some(High)),
        0x47982 => cpu(0x18984, 0x479e0, Some(High)),
        0x479f0 => cpu(0x18964, 0x47a4e, Some(Low)),
        0x47a5e => cpu(0x18984, 0x47abc, Some(High)),
        0x47acc => cpu(0x18ac4, 0x47b2a, Some(High)),
        0x47b3a => cpu(0x18a04, 0x47b98, Some(High)),
        0x47ba8 => cpu(0x189c4, 0x47c06, Some(Low)),
        // Adon's.
        0x47c16 => cpu(0x18984, 0x47c74, Some(High)),
        0x47c84 => cpu(0x18964, 0x47ce2, Some(Low)),
        0x47cf2 => cpu(0x18984, 0x47d50, Some(High)),
        0x47d60 => cpu(0x18964, 0x47dbe, Some(High)),
        0x47dce => cpu(0x18ac4, 0x47e2c, Some(High)),
        0x47e3c => cpu(0x189c4, 0x47e9a, Some(Low)),
        // Sagat's.
        0x47eaa => cpu(0x18984, 0x47f08, Some(High)),
        0x47f18 => cpu(0x18984, 0x47f76, Some(High)),
        0x47f86 => cpu(0x18964, 0x47fe4, Some(Low)),
        0x47ff4 => cpu(0x18984, 0x48052, Some(High)),
        0x48062 => cpu(0x18ac4, 0x480c0, Some(High)),
        0x480d0 => cpu(0x18a04, 0x4812e, Some(High)),
        _ => return None,
    })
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
        let function = attacker.hit_function;
        match attack(function) {
            None => return self.note(function),
            Some(Attack::Normal(attack)) => self.land_normal(me, other, attack, depth),
            Some(Attack::Shoryuken { spark }) => self.land_shoryuken(me, other, spark),
            Some(Attack::Tatsumaki { spark }) => self.land_tatsumaki(me, other, spark),
            Some(Attack::Cpu {
                spark,
                entries,
                guard,
            }) => {
                if self.guards_against_cpu(me, other, guard) {
                    self.queue_sound(GUARD_SOUND);
                } else {
                    let entry = entries + depth;
                    let damage = self.cpu_damage(function, entry, depth == INNER_HIT);
                    self.land_cpu(me, other, spark, entry, damage);
                }
            }
        }
        let flags = &mut self.fighter_mut(me).flags;
        *flags = flags.without(FrameFlags::CAN_HIT);
    }

    /// ROM: maincpu 0x45af0..0x45d16 (pass 2); maincpu 0x45d26..0x45eca (pass 2); maincpu 0x4602a..0x460a8 (pass 2); maincpu 0x460b8..0x46240 (pass 2); maincpu 0x46250..0x46462 (pass 2)
    fn land_normal(&mut self, me: FighterSlot, other: FighterSlot, attack: Normal, depth: u32) {
        if self.guards(other, attack.height) {
            if let Some(stream) = attack.recoil {
                self.fighter_mut(me).stream = stream;
            }
            self.queue_sound(GUARD_SOUND);
            return;
        }
        let strength = self.fighter(me).strength;
        let mut entry = attack.entries + depth;
        if attack.by_strength {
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
        self.special_connected(me);
        if self.guards_shoryuken(other) {
            self.queue_sound(GUARD_SOUND);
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
                self.special_connected(me);
                match self.guarded_entry(TATSUMAKI_CHIPS, TATSUMAKI_HIT) {
                    Some(entry) => self.land(me, other, spark, entry, true),
                    None => self.queue_sound(GUARD_SOUND),
                }
            }
            _ => {
                self.special_connected(me);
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
        self.react(me, other, entry);
        self.spawn_effect(me, spark);
    }
}
