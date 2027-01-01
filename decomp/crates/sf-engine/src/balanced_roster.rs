//! Balanced roster tuning.
//!
//! The per-fighter and per-move adjustments the Balanced roster switch
//! applies on top of the 1987 data, as plain tables: the 1987 frames and
//! damage entries by where the ROM has them, the CPU's attacks by their
//! behaviour, and the moves by fighter and move. The loader
//! gives each fighter his own part of them as his typed data
//! ([`crate::fighter_data::Balanced`]), which the fight reads as a move
//! begins, a frame loads and a hit lands. With the switch off none of it is
//! read, so every value is the ROM's.
//!
//! Every row names its reason. "audit" is sf1-port's audit of the ROM's
//! boxes: boxes over nothing, boxes past the drawing, point hurtboxes
//! mid-move, critical boxes outside the hurtbox, dormant CPU attack frames.
//! Damage is set within the bands of a 48-point life bar: lights 3–5,
//! mediums 6–8, heavies 8–11, specials 9–12. Animations and which moves exist are
//! never touched: only boxes, steps, durations, flags and damage.

use crate::fighters::values::{FrameFlags, Move};
use crate::read::TournamentFighter;
use crate::routines::AttackRoutine;
use crate::rules::true_combos::Stun;

/// A box in a frame record's order: `[dy, hh, dx, hw]` (signed bytes,
/// facing right; the engine flips `dx` for a fighter facing left).
pub type Box4 = [i8; 4];

/// What Balanced roster changes in one stream frame record (or the move
/// header of the same pose) once it has loaded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePatch {
    /// Where the ROM has the frame, and whose it is.
    pub frame: u32,
    pub name: &'static str,
    /// The inner of the boxes it can be hit in.
    pub tight: Option<Box4>,
    /// The outer one.
    pub loose: Option<Box4>,
    /// The box its attack hits in.
    pub attack: Option<Box4>,
    /// The body's reach to the front, which keeps the two fighters apart.
    pub body_front: Option<u8>,
    /// The frame's hold, a frame less than it lasts.
    pub duration: Option<u8>,
    /// Flags it has as well as the ROM's.
    pub(crate) flags_or: FrameFlags,
    /// Why, against the audit or the research.
    pub reason: &'static str,
}

const fn patch(frame: u32, name: &'static str, reason: &'static str) -> FramePatch {
    FramePatch {
        frame,
        name,
        tight: None,
        loose: None,
        attack: None,
        body_front: None,
        duration: None,
        flags_or: FrameFlags::NONE,
        reason,
    }
}

impl FramePatch {
    const fn tight(mut self, b: Box4) -> Self {
        self.tight = Some(b);
        self
    }
    const fn loose(mut self, b: Box4) -> Self {
        self.loose = Some(b);
        self
    }
    const fn attack(mut self, b: Box4) -> Self {
        self.attack = Some(b);
        self
    }
    const fn body_front(mut self, w: u8) -> Self {
        self.body_front = Some(w);
        self
    }
    const fn duration(mut self, d: u8) -> Self {
        self.duration = Some(d);
        self
    }
    const fn flags_or(mut self, f: FrameFlags) -> Self {
        self.flags_or = f;
        self
    }
}

/// The boxes of Joe as he stands, which his guard takes.
pub const JOE_STANDING_TIGHT: Box4 = [36, 8, -4, 8];
/// See [`JOE_STANDING_TIGHT`].
pub const JOE_STANDING_LOOSE: Box4 = [0, 40, -8, 16];

const SHOTO_JUMP_BACK: &str = "audit: critical box outside the hurtbox (jump back): the tight box's dx brought inside the hurtbox";
const SHOTO_TATSU: &str = "audit: hurtbox 27 px past the drawing (Tatsumaki / jump HK): trimmed to the drawn body";
const LEE_AIR: &str = "audit: point hurtbox mid-move (Lee's jumping attacks): his standing hurtbox restored";
const LEE_LAND: &str = "audit: critical box at the hurtbox's edge (Lee's jump landing): hurtbox grown to hold it";
const GEN_HW: &str = "audit: hurtbox narrower than the drawing (Gen): half-width 8 -> 16";
const ADON_BODY: &str = "audit: drawing outgrows the hurtbox (Adon): hurtbox moved over the drawn body";

/// Every frame the balanced roster changes.
pub const FRAME_PATCHES: &[FramePatch] = &[
    // ---- Joe's standing guard --------------------------------------------
    patch(0x0e370, "Joe's guard", "play: Joe's block pose's hurtbox covered only his lower two thirds, so standing punches passed over his guard; it takes his standing hurtbox")
        .tight(JOE_STANDING_TIGHT)
        .loose(JOE_STANDING_LOOSE),
    // ---- Geki's normals up close -----------------------------------------
    patch(0x0bb9a, "Geki's front kick", "play: Geki's front kick fell 2 px short of a guarding Ken at the closest spacing; its reach grows to his jab's")
        .attack([12, 8, 36, 16]),
    patch(0x0afd2, "Geki's walk forward, the first frame", "play, audit: Geki's forward walk draws him 24 px ahead of where he stands (x-offset +24), and its body kept that drawing apart from Ken, so he stopped 24 px short and every normal from the closest spacing whiffed a guard; the body's front edge pulls back by the offset, and the 64 px critical box matches his stance")
        .tight([16, 8, 8, 8])
        .body_front(0),
    patch(0x0aff2, "Geki's walk forward, the second frame", "play: the walk's second frame draws him 16 px ahead; its body's front edge pulls back by the offset")
        .body_front(8),
    // ---- audit: attack box over nothing ---------------------------------
    patch(0x01178, "Ryu's sweep", "audit: attack box over nothing (Ryu's sweep): moved onto the drawn leg, reach kept")
        .attack([-16, 8, 24, 16]),
    patch(0x03256, "Ken's sweep", "audit: attack box over nothing (Ken's sweep): moved onto the drawn leg, reach kept")
        .attack([-16, 8, 24, 16]),
    // ---- audit: attack box past the drawing / long reach ------------------
    patch(0x0cc2c, "Retsu's high kick", "audit: attack box 40 px past the drawing (Retsu's high kick): trimmed to the drawn foot")
        .attack([36, 8, 32, 12]),
    // Retsu's jab (audit: 20 px past the drawing) stays as the
    // ROM has it: any trim leaves it short of a standing guard at the
    // spacing his jab-into-Kiai-Shot cancel worked at under sf1-port's
    // cancels rule.
    patch(0x115f2, "Birdie's low kick", "audit: attack box 22 px past the drawing (Birdie's low kick): trimmed to the drawn boot")
        .attack([-24, 16, 26, 12]),
    patch(0x0e792, "Joe's low kick into a straight", "audit: long reach (Joe's low kick into a straight, 104 px): trimmed to 92")
        .attack([32, 8, 36, 8]),
    patch(0x14076, "Sagat's high kick", "audit: long reach (Sagat's high kick, 96 px): trimmed to 88")
        .attack([40, 16, 32, 16]),
    // ---- audit: point hurtbox mid-move ------------------------------------
    patch(0x0ba38, "Geki's crouching claw", "audit: point hurtbox mid-move (Geki's crouching claw): his crouching hurtbox restored")
        .tight([8, 8, 0, 8])
        .loose([0, 40, 0, 16]),
    patch(0x0bb0a, "Geki's crouching claw", "audit: point hurtbox mid-move (Geki's crouching claw): his crouching hurtbox restored")
        .tight([8, 8, 0, 8])
        .loose([0, 40, 0, 16]),
    patch(0x0d99c, "Mike's straight", "audit: point hurtbox mid-move (Mike's straight): his standing hurtbox restored")
        .tight([40, 8, 16, 8])
        .loose([0, 48, 8, 16]),
    patch(0x11542, "Birdie's hammer", "audit: point hurtbox mid-move (Birdie's hammer): his standing hurtbox restored")
        .tight([24, 8, 0, 8])
        .loose([-4, 60, -8, 16]),
    patch(0x11bf4, "Birdie's headbutt", "audit: point hurtbox mid-move (Birdie's headbutt): a hurtbox over his drawn body")
        .loose([-4, 44, 8, 16]),
    patch(0x0f7ae, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    patch(0x0f8da, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    patch(0x0f950, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    patch(0x0fa7c, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    patch(0x0faa2, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    patch(0x0faec, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    patch(0x0fc3e, "a jumping attack of Lee's", LEE_AIR).tight([24, 8, 0, 8]).loose([-4, 44, -8, 16]),
    // ---- audit: critical box outside the hurtbox / hurtbox vs drawing -----
    patch(0x0baa4, "Geki's crouching claw", "audit: critical box 24 px outside the hurtbox (Geki's crouching claw): brought inside")
        .tight([8, 8, -8, 8])
        .loose([0, 24, -8, 16]),
    patch(0x0dba2, "Mike's hook, the recovery", "audit: hurtbox half-height typo (Mike's hook recovery, hh 8 for 44): 84% of the drawing was outside it")
        .loose([-4, 44, 8, 16]),
    patch(0x008da, "Ryu's jump back", SHOTO_JUMP_BACK).tight([16, 8, 0, 8]),
    patch(0x008fa, "Ryu's jump back", SHOTO_JUMP_BACK).tight([16, 8, 0, 8]),
    patch(0x029b8, "Ken's jump back", SHOTO_JUMP_BACK).tight([16, 8, 0, 8]),
    patch(0x029d8, "Ken's jump back", SHOTO_JUMP_BACK).tight([16, 8, 0, 8]),
    patch(0x0f874, "Lee's jump, the landing", LEE_LAND).loose([8, 32, -8, 16]),
    patch(0x0f894, "Lee's jump, the landing", LEE_LAND).loose([8, 32, -8, 16]),
    patch(0x0fa16, "Lee's jump, the landing", LEE_LAND).loose([8, 32, -8, 16]),
    patch(0x0fa36, "Lee's jump, the landing", LEE_LAND).loose([8, 32, -8, 16]),
    patch(0x014d6, "Ryu's Tatsumaki", SHOTO_TATSU).tight([24, 8, 0, 8]).loose([0, 32, 0, 8]),
    patch(0x0196a, "Ryu's heavy jump kick", SHOTO_TATSU).tight([24, 8, 0, 8]).loose([0, 32, 0, 8]),
    patch(0x035b4, "Ken's Tatsumaki", SHOTO_TATSU).tight([24, 8, 0, 8]).loose([0, 32, 0, 8]),
    patch(0x03a48, "Ken's heavy jump kick", SHOTO_TATSU).tight([24, 8, 0, 8]).loose([0, 32, 0, 8]),
    patch(0x11422, "Birdie's jab", "audit: hurtbox narrower than the drawing (Birdie's jab): half-width 8 -> 16")
        .loose([-8, 56, 0, 16]),
    patch(0x10486, "a move of Gen's", GEN_HW).loose([0, 48, 0, 16]),
    patch(0x104f0, "a move of Gen's", GEN_HW).loose([-4, 44, 0, 16]),
    patch(0x10536, "a move of Gen's", GEN_HW).loose([-4, 44, 0, 16]),
    patch(0x105a6, "a move of Gen's", GEN_HW).loose([0, 48, 0, 16]),
    patch(0x1068c, "a move of Gen's", GEN_HW).loose([0, 48, 0, 16]),
    patch(0x1064c, "a move of Gen's", GEN_HW).loose([8, 32, -8, 16]),
    patch(0x1066c, "a move of Gen's", GEN_HW).loose([8, 32, -8, 16]),
    patch(0x133fc, "a move of Adon's", ADON_BODY).loose([-8, 40, -8, 16]),
    patch(0x13442, "a move of Adon's", ADON_BODY).loose([-8, 40, -8, 16]),
    patch(0x13850, "a move of Adon's", ADON_BODY).loose([-8, 40, -8, 16]),
    // ---- audit: dormant CPU attack frames --------------------------------
    patch(0x103d6, "Gen's jab", "audit: dormant attack frame (Gen's CPU jab carries a box and a hit function with its active bit clear): made live")
        .flags_or(FrameFlags::CAN_HIT),
    patch(0x13ec6, "Sagat's jab", "audit: dormant attack frame (Sagat's CPU jab): made live")
        .flags_or(FrameFlags::CAN_HIT),
    // ---- research: startup ----------------------------------------------
    patch(0x144b4, "Sagat's Tiger Shot, the wind-up", "research: Sagat's CPU Tiger Shot spawned on tick 9, under the 12-16 tick projectile range; its wind-up holds 10 ticks so it spawns on tick 12, as the Hadoken")
        .duration(9),
];

/// Ken's frames that last longer or shorter than Ryu's, which the
/// original's do: each with Ryu's hold. Kept deliberately (the fix is
/// `balanced_roster`): with the fix off each keeps the ROM's.
const KEN_HOLDS: [(u32, u8); 7] = {
    const MEDIUM_KICK_START: u32 = 0x02f40;
    const HADOKEN_RECOVERY: u32 = 0x034a6;
    const TATSUMAKI_LANDING: [u32; 2] = [0x03620, 0x03640];
    const HEAVY_JUMP_KICK_LANDING: [u32; 2] = [0x03a8e, 0x03aae];
    [
        (MEDIUM_KICK_START, 2),          // 8
        (HADOKEN_RECOVERY, 4),           // 16
        (TATSUMAKI_LANDING[0], 9),       // 3
        (TATSUMAKI_LANDING[1], 0),       // 2
        (HEAVY_JUMP_KICK_LANDING[0], 9), // 3
        (HEAVY_JUMP_KICK_LANDING[1], 0), // 2
        (KEN_JUMP_KICK, 3),              // 2
    ]
};

/// The fourth frame of Ken's forward jump's kick, whose hold a jump's
/// time in the air takes.
const KEN_JUMP_KICK: u32 = 0x03b30;

/// The first and the last frame of a Shoryuken's fall and landing, which
/// can be hit.
const SHORYUKEN_FALLS: [[u32; 2]; 2] = [[0x012c0, 0x01340], [0x0339e, 0x0341e]];

/// What the balanced roster changes of a 1987 frame as it loads, by where
/// the ROM has it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FrameRow {
    pub inner: Option<Box4>,
    pub outer: Option<Box4>,
    pub attack: Option<Box4>,
    pub body_front: Option<u8>,
    pub hold: Option<u8>,
    pub adds_flags: u8,
    pub hittable: bool,
    pub in_air: bool,
}

/// What the balanced roster changes of the 1987 frame at `frame` as it
/// loads, if anything: a patch's, Ken's hold, a Shoryuken's fall.
pub(crate) fn frame_row(frame: u32) -> Option<FrameRow> {
    let patch = frame_patch(frame);
    let even = KEN_HOLDS.into_iter().find(|&(ken, _)| ken == frame).map(|(_, hold)| hold);
    let hittable = SHORYUKEN_FALLS.iter().any(|&[first, last]| (first..=last).contains(&frame));
    (patch.is_some() || even.is_some() || hittable).then(|| FrameRow {
        inner: patch.and_then(|p| p.tight),
        outer: patch.and_then(|p| p.loose),
        attack: patch.and_then(|p| p.attack),
        body_front: patch.and_then(|p| p.body_front),
        hold: patch.and_then(|p| p.duration).or(even),
        adds_flags: patch.map_or(0, |p| p.flags_or.0),
        hittable,
        in_air: frame == KEN_JUMP_KICK,
    })
}

/// What the balanced roster changes of a move as it begins.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct StartRow {
    pub mv: Move,
    pub hold: Option<u8>,
    pub safe: bool,
    pub inner: Option<Box4>,
    pub outer: Option<Box4>,
}

/// The fighter's moves the balanced roster changes as they begin: Ken's,
/// to be Ryu's, on the ROM's table, and Joe's guard and Geki's walk, on
/// the ROM's table or his built one, as the translation's.
pub(crate) fn move_starts(fighter: TournamentFighter, from_rom: bool) -> impl Iterator<Item = StartRow> {
    use TournamentFighter::*;
    let rows: &[StartRow] = match fighter {
        // Ken's standing medium kick a frame less than Ryu's; his
        // Shoryuken safe as it starts, as Ryu's.
        Ken if from_rom => &[
            StartRow { mv: Move(0x15), hold: Some(13), safe: false, inner: None, outer: None },
            StartRow { mv: Move::SHORYUKEN, hold: None, safe: true, inner: None, outer: None },
        ],
        // His guard takes his standing boxes, as its frame does.
        Joe => &[StartRow { mv: Move::GUARD, hold: None, safe: false, inner: Some(JOE_STANDING_TIGHT), outer: Some(JOE_STANDING_LOOSE) }],
        // His walk forward's inner box, the size of the one he stands with.
        Geki => &[StartRow { mv: Move::WALK_FORWARD, hold: None, safe: false, inner: Some([16, 8, 8, 8]), outer: None }],
        _ => &[],
    };
    rows.iter().copied()
}

/// The health the balanced roster gives a 1987 damage entry's hit, by
/// where the ROM has the entry: the specials' and the Tiger Shot's, and
/// Ryu's and Ken's light attacks'.
pub(crate) fn entry_damage() -> impl Iterator<Item = (u32, u8)> {
    use crate::hits::attacks::{SHORYUKEN_HIT, TATSUMAKI_HIT};
    use crate::hits::projectiles::{HADOKEN_HIT, TIGER_SHOT_HIT};
    let specials = [
        (HADOKEN_HIT, 9),     // 20 in the original
        (SHORYUKEN_HIT, 10),  // 20 a frame
        (TATSUMAKI_HIT, 9),   // 20 a hit
        (TIGER_SHOT_HIT, 10), // 30
    ];
    let lights = [STANDING_PUNCH[0], STANDING_PUNCH[1], CROUCHING_PUNCH, CROUCHING_KICK[0], CROUCHING_KICK[1], JUMPING_PUNCH]
        .into_iter()
        .map(|entry| (entry, shoto_entry_damage(entry).expect("a light attack's")));
    specials.into_iter().chain(lights)
}

/// A move's second strike and its stun, by where the ROM has its first
/// strike's last frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SecondStrikeRow {
    pub mv: Move,
    pub after: u32,
    pub stun: Stun,
}

/// The fighter's move whose second strike has its own stun: Joe's.
pub(crate) fn second_strike(fighter: TournamentFighter) -> Option<SecondStrikeRow> {
    (fighter == TournamentFighter::Joe).then_some(SecondStrikeRow {
        mv: Move(JOE_KICK_INTO_STRAIGHT),
        after: JOE_SECOND_STRIKE_AFTER,
        stun: JOE_SECOND_STRIKE_STUN,
    })
}

/// The patch for the frame at `frame`, if Balanced roster changes it.
pub fn frame_patch(frame: u32) -> Option<&'static FramePatch> {
    FRAME_PATCHES.iter().find(|p| p.frame == frame)
}

/// What an attack of the CPU's takes: the attack by its routine, and the
/// health for a hit in the inner box and for any other.
struct CpuDamage {
    routine: AttackRoutine,
    #[allow(dead_code)] // For the reader.
    name: &'static str,
    inner: u8,
    outer: u8,
}

const fn hit(routine: AttackRoutine, name: &'static str, inner: u8, outer: u8) -> CpuDamage {
    CpuDamage {
        routine,
        name,
        inner,
        outer,
    }
}

/// The research puts a 48-point bar's lights at 3–5, mediums at 6–8,
/// heavies at 8–11 and specials at 9–12; the late bosses' 1987 entries run
/// two to three times that, so each is brought into its band. The ROM's
/// own two numbers are beside each.
#[rustfmt::skip]
const CPU_DAMAGE: &[CpuDamage] = {
    use AttackRoutine::*;
    &[
        // Lights: 3-5.
        hit(Retsu2, "Retsu's jab", 4, 3), // 6, 4
        hit(Mike1, "Mike's jab", 5, 4), // 8, 6
        hit(Joe1, "Joe's jab", 4, 3), // 4, 2
        hit(Joe5, "Joe's low kick", 4, 3), // 6, 4
        hit(Lee1, "Lee's palm", 4, 3), // 6, 4
        hit(Gen1, "Gen's jab", 4, 3), // 8, 6
        hit(Birdie1, "Birdie's jab", 5, 4), // 6, 4
        hit(Eagle7, "Eagle's jab", 5, 4), // 12, 10
        hit(Adon1, "Adon's jab", 4, 3), // 10, 8
        hit(Adon6, "Adon's low kick", 5, 4), // 14, 12
        hit(Sagat1, "Sagat's jab", 5, 4), // 10, 8
        hit(Sagat3, "Sagat's low kick", 6, 5), // 12, 10
        // Mediums: 6-8.
        hit(Geki2, "Geki's crouching claw", 6, 5), // 6, 4
        hit(Geki3, "Geki's front kick", 6, 5), // 4, 3
        hit(Retsu4, "Retsu's high/mid kick", 8, 7), // 12, 10
        hit(Joe2, "Joe's straight", 7, 6), // 10, 8
        hit(Joe3, "Joe's body punch", 7, 6), // 10, 8
        hit(Lee2, "Lee's straight", 7, 6), // 10, 8
        hit(Lee4, "Lee's side kick", 7, 6), // 10, 8
        hit(Gen2, "Gen's straight", 7, 6), // 10, 8
        hit(Gen4, "Gen's front kick", 7, 6), // 10, 8
        hit(Birdie2, "Birdie's hook", 8, 7), // 10, 8
        hit(Birdie4, "Birdie's low kick", 7, 6), // 10, 8
        hit(Eagle3, "Eagle's low thrust", 7, 6), // 12, 10
        // Heavies: 8-11.
        hit(Geki1, "Geki's claw", 9, 7), // 10, 6
        hit(Geki4, "Geki's dive claw", 9, 7), // 10, 6
        hit(Retsu1, "Retsu's palm", 9, 8), // 12, 8
        hit(Retsu7, "Retsu's sweep", 9, 8), // 10, 8
        hit(Mike2, "Mike's ducking punch", 10, 9), // 18, 16
        hit(Mike4, "Mike's straight", 11, 9), // 18, 16
        hit(Joe6, "Joe's high kick", 9, 8), // 10, 8
        hit(Lee5, "Lee's high kick", 9, 8), // 12, 10
        hit(Lee9, "Lee's sweep", 9, 8), // 12, 10
        hit(Gen8, "Gen's sweep", 9, 8), // 14, 12
        hit(Birdie3, "Birdie's hammer", 10, 8), // 12, 10
        hit(Eagle1, "Eagle's sticks", 9, 8), // 14, 12
        hit(Adon2, "Adon's body punch", 9, 8), // 14, 12
        hit(Sagat2, "Sagat's step punch", 10, 8), // 14, 12
        hit(Sagat4, "Sagat's high kick", 10, 8), // 14, 12
    ]
};

/// The frames Balanced roster makes able to hit, which the ROM's flags say
/// cannot.
pub(crate) fn frames_made_to_hit() -> impl Iterator<Item = u32> {
    FRAME_PATCHES
        .iter()
        .filter(|patch| patch.flags_or.has(FrameFlags::CAN_HIT))
        .map(|patch| patch.frame)
}

/// Balanced damage of the attack with this hit function, in the inner box
/// and out of it; `None` keeps the ROM's value under the specials' cap.
pub(crate) fn cpu_damage(routine: AttackRoutine) -> Option<(u8, u8)> {
    let hit = CPU_DAMAGE.iter().find(|hit| hit.routine == routine)?;
    Some((hit.inner, hit.outer))
}

/// The cap every other CPU hit (specials, air attacks) takes.
pub const CPU_DAMAGE_CAP: u8 = 12;

/// The health a guarded special takes: 1, 1/48 of it, the same in every
/// country.
pub const GUARDED_SPECIAL_DAMAGE: u8 = 1;

/// The damage entries of Ryu's and Ken's light attacks, a hit's in the
/// outer box and in the inner one.
const STANDING_PUNCH: [u32; 2] = [0x45b6e, 0x45b76];
const CROUCHING_PUNCH: u32 = 0x45de0;
const CROUCHING_KICK: [u32; 2] = [0x462e0, 0x462e8];
const JUMPING_PUNCH: u32 = 0x45eca;

/// Balanced damage of a damage entry of Ryu's and Ken's: the 1987 light hits
/// take 1 or 2 of 48, under the research's light band.
pub fn shoto_entry_damage(entry: u32) -> Option<u8> {
    const OUTER: u8 = 3;
    const INNER: u8 = 4;
    if [STANDING_PUNCH[1], CROUCHING_KICK[1]].contains(&entry) {
        Some(INNER)
    } else if [STANDING_PUNCH[0], CROUCHING_PUNCH, CROUCHING_KICK[0], JUMPING_PUNCH].contains(&entry) {
        Some(OUTER)
    } else {
        None
    }
}

/// Joe's low kick into a straight (move `0x15`, stream `0x0e706`): with
/// true combos its stun is its first strike's, so a spaced hit on the
/// second strike alone was +6 on hit and +1 guarded. The balanced roster
/// gives the second strike (frames past `0x0e76c`) its own.
pub fn second_hit_stun(fighter: Option<TournamentFighter>, mv: u8, stream: u32) -> Option<Stun> {
    (fighter == Some(TournamentFighter::Joe) && mv == JOE_KICK_INTO_STRAIGHT && stream > JOE_SECOND_STRIKE_AFTER)
        .then_some(JOE_SECOND_STRIKE_STUN)
}

/// The stun of the second strike of Joe's low kick into a straight.
const JOE_SECOND_STRIKE_STUN: Stun = Stun { hit: 19, block: 14 };

/// Joe's low kick into a straight, by its move.
const JOE_KICK_INTO_STRAIGHT: u8 = 0x15;
/// The last frame of its first strike, on the ROM's stream.
const JOE_SECOND_STRIKE_AFTER: u32 = 0x0e76c;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::routines::Routine;

    #[test]
    fn only_joe_s_second_strike_takes_its_own_stun() {
        let joe = Some(TournamentFighter::Joe);
        assert_eq!(second_hit_stun(joe, 0x15, 0x0e7b2), Some(Stun { hit: 19, block: 14 }));
        assert_eq!(second_hit_stun(joe, 0x15, 0x0e726), None);
        assert_eq!(second_hit_stun(joe, 0x16, 0x0e7b2), None);
        assert_eq!(second_hit_stun(Some(TournamentFighter::Ryu), 0x15, 0x0e7b2), None);
    }

    #[test]
    fn each_frame_is_patched_once_and_says_why() {
        for (i, p) in FRAME_PATCHES.iter().enumerate() {
            assert!(!p.reason.is_empty());
            assert!(
                FRAME_PATCHES[i + 1..].iter().all(|q| q.frame != p.frame),
                "{:#07x} twice",
                p.frame
            );
            assert!(
                p.tight.is_some() || p.loose.is_some() || p.attack.is_some() || p.body_front.is_some() || p.duration.is_some() || p.flags_or != FrameFlags::NONE,
                "{:#07x} changes nothing",
                p.frame
            );
        }
    }

    #[test]
    fn the_damage_tables_sit_in_the_researchs_bands() {
        for &f in AttackRoutine::ALL {
            if let Some((crit, other)) = cpu_damage(f) {
                assert!(other <= crit, "{f:?}");
                assert!((3..=11).contains(&other) && (4..=11).contains(&crit), "{f:?}");
            }
        }
        for e in [0x45b6e, 0x45b76, 0x45de0, 0x462e0, 0x462e8, 0x45eca] {
            assert!((3..=5).contains(&shoto_entry_damage(e).unwrap()));
        }
    }
}
