//! The bonus challengers' own move lists (#355): each challenger's kit,
//! era style by era style, keyed by roster fighter rather than by his host
//! (Ryu for Evil Ryu, Sagat for M. Bison), whose moves are not his.
//!
//! A kit ([`ChallengerKit`]) is data only: the entries the move list shows,
//! Show performs and Try coaches, each with the input that brings it out on
//! his own table and the move it puts him in; the follow-ups no input
//! describes; which entry each modern-control shortcut starts. A later
//! style's kit (Evil Ryu's in #340, M. Bison's in #346) is one more row of
//! [`KITS`].
//!
//! Every input here is one his table or his fighter code already reads
//! (`data_bank/evil_ryu_slot.rs`, `data_bank/bison.rs`,
//! `fighter/bison_extras.rs`, the Ashura in `fighter.rs`); this list adds
//! no move.

use super::{Availability, ButtonClass, Dir, MoveEntry, MoveInput, MoveKind, Recognizer, Tracker1987, OVERHAUL_PRESETS};
use crate::data_bank::bison::extras;
use crate::data_bank::evil_ryu_slot::{SENPUKYAKU, ZUGAIHASATSU};
use crate::era::EraFamily;
use crate::fighter::{EVIL_RYU_ASHURA_BACK, EVIL_RYU_ASHURA_FORWARD};
use crate::roster::BonusChallenger;

use Dir::*;

/// One challenger's moves in one era style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChallengerKit {
    pub challenger: BonusChallenger,
    pub family: EraFamily,
    /// The list's moves, in the order it shows them: his specials, supers
    /// and command normals, each with its input on his own table.
    pub entries: &'static [MoveEntry],
    /// Moves that follow another, which no input from a free stance
    /// describes: the list names them, Show and Try cannot perform them.
    pub follow_ups: &'static [FollowUp],
    /// The entry each modern-control shortcut starts.
    pub shortcuts: KitShortcuts,
}

impl ChallengerKit {
    /// The entry named `name`.
    pub fn entry(&self, name: &str) -> Option<&'static MoveEntry> {
        self.entries.iter().find(|entry| entry.name == name)
    }
}

/// A move that follows another: its name, the button and when it is
/// pressed (M. Bison's Skull Diver: a punch in the Head Press's bounce).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FollowUp {
    pub name: &'static str,
    pub button: ButtonClass,
    pub when: &'static str,
}

/// Which entry, by name, each modern-control shortcut starts (none where
/// the kit has no such move). The twelve's shortcuts pick by the move a
/// special puts them in (the projectile the Hadoken's `0x1a`, the anti-air
/// the Shoryuken's `0x19`, the advance the Tatsumaki's `0x1b`, the extra
/// the extended slots `0x1f`/`0x20`); a challenger's follow the same slots
/// as his design gives them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KitShortcuts {
    pub projectile: Option<&'static str>,
    pub anti_air: Option<&'static str>,
    pub advance: Option<&'static str>,
    pub extra: Option<&'static str>,
    pub finisher: Option<&'static str>,
}

/// A challenger's entries: no tournament fighter has them, and they are on
/// his own table, in the overhaul presets he plays in.
const HIS: Availability = Availability { fighters: &[], presets: OVERHAUL_PRESETS, player_table: true };

const QCF: &[Dir] = &[Down, DownForward, Forward];
const QCB: &[Dir] = &[Down, DownBack, Back];
const DP: &[Dir] = &[Forward, Down, DownForward];
const RDP: &[Dir] = &[Back, Down, DownBack];
const BACK_FORWARD: &[Dir] = &[ChargeBack, Forward];
const DOWN_UP: &[Dir] = &[ChargeDown, Up];

const fn entry(
    name: &'static str,
    kind: MoveKind,
    motion: &'static [Dir],
    button: ButtonClass,
    recognizer: Recognizer,
    produces: u8,
    call_out: &'static str,
) -> MoveEntry {
    MoveEntry { name, kind, input: MoveInput { motion, button }, recognizer, produces, call_out, available: HIS }
}

/// Evil Ryu's specials on his table (BC3b, #339): Ryu's three 1987 moves
/// with the Satsui overrides, on Ryu's trackers (the heavy Hadoken is the
/// Shakunetsu), and the Ashura Senku his fighter code tracks.
const EVIL_RYU_SPECIALS: [MoveEntry; 6] = [
    entry("HADOKEN", MoveKind::Special, QCF, ButtonClass::LightOrMediumPunch, Recognizer::Tracker(Tracker1987::Hadoken), 0x1a, "HADOKEN!"),
    entry("SHAKUNETSU HADOKEN", MoveKind::Special, QCF, ButtonClass::HeavyPunch, Recognizer::Tracker(Tracker1987::Hadoken), 0x1a, "SHAKUNETSU!"),
    entry("METSU SHORYUKEN", MoveKind::Special, DP, ButtonClass::Punch, Recognizer::Tracker(Tracker1987::Shoryuken), 0x19, "METSU SHORYUKEN!"),
    entry("TATSUMAKI", MoveKind::Special, QCB, ButtonClass::Kick, Recognizer::Tracker(Tracker1987::Tatsumaki), 0x1b, "TATSUMAKI!"),
    entry("ASHURA SENKU FORWARD", MoveKind::Special, DP, ButtonClass::Kick, Recognizer::OwnCommand, EVIL_RYU_ASHURA_FORWARD, "ASHURA SENKU!"),
    entry("ASHURA SENKU BACKWARD", MoveKind::Special, RDP, ButtonClass::Kick, Recognizer::OwnCommand, EVIL_RYU_ASHURA_BACK, "ASHURA SENKU!"),
];

/// His SF1+ command normals (BC3b, #339).
const EVIL_RYU_COMMAND_NORMALS: [MoveEntry; 2] = [
    entry("ZUGAIHASATSU", MoveKind::Normal, &[Forward], ButtonClass::MediumPunch, Recognizer::CommandNormal, ZUGAIHASATSU, "ZUGAIHASATSU!"),
    entry("SENPUKYAKU", MoveKind::Normal, &[Forward], ButtonClass::MediumKick, Recognizer::CommandNormal, SENPUKYAKU, "SENPUKYAKU!"),
];

const EVIL_RYU_SF1: &[MoveEntry] = &EVIL_RYU_SPECIALS;

const EVIL_RYU_SF1_PLUS: &[MoveEntry] = &[
    EVIL_RYU_SPECIALS[0],
    EVIL_RYU_SPECIALS[1],
    EVIL_RYU_SPECIALS[2],
    EVIL_RYU_SPECIALS[3],
    EVIL_RYU_SPECIALS[4],
    EVIL_RYU_SPECIALS[5],
    EVIL_RYU_COMMAND_NORMALS[0],
    EVIL_RYU_COMMAND_NORMALS[1],
];

/// The shortcuts by the twelve's slots: the Hadoken's (its heavy strength
/// the Shakunetsu, as the button would make it), the Shoryuken's, the
/// Tatsumaki's, and the extended slot the design gives his forward Ashura
/// Senku (`0x1f`; his fighter code starts it as its own move).
const EVIL_RYU_SHORTCUTS: KitShortcuts = KitShortcuts {
    projectile: Some("HADOKEN"),
    anti_air: Some("METSU SHORYUKEN"),
    advance: Some("TATSUMAKI"),
    extra: Some("ASHURA SENKU FORWARD"),
    finisher: None,
};

/// M. Bison's 1987 specials, all charges on his table (BC9, #35): the
/// Head Press (`0x19`), Psycho Crusher (`0x1a`), Double Knee Press
/// (`0x1b`) and Devil Reverse (`0x1f`).
const BISON_SPECIALS: [MoveEntry; 4] = [
    entry("PSYCHO CRUSHER", MoveKind::Special, BACK_FORWARD, ButtonClass::Punch, Recognizer::OwnCommand, 0x1a, "PSYCHO CRUSHER!"),
    entry("DOUBLE KNEE PRESS", MoveKind::Special, BACK_FORWARD, ButtonClass::Kick, Recognizer::OwnCommand, 0x1b, "DOUBLE KNEE PRESS!"),
    entry("HEAD PRESS", MoveKind::Special, DOWN_UP, ButtonClass::Kick, Recognizer::OwnCommand, 0x19, "HEAD PRESS!"),
    entry("DEVIL REVERSE", MoveKind::Special, DOWN_UP, ButtonClass::Punch, Recognizer::OwnCommand, 0x1f, "DEVIL REVERSE!"),
];

/// His SF1+ extras (BC4b, #345), which his fighter code tracks: the Psycho
/// Shot, Blast and Inferno, and the Bison Warp, whose three punches and
/// three kicks take him to different places.
const BISON_EXTRAS: [MoveEntry; 7] = [
    entry("PSYCHO SHOT", MoveKind::Special, QCF, ButtonClass::Punch, Recognizer::OwnCommand, extras::SHOT, "PSYCHO SHOT!"),
    entry("PSYCHO BLAST", MoveKind::Special, QCF, ButtonClass::Kick, Recognizer::OwnCommand, extras::BLAST, "PSYCHO BLAST!"),
    entry("PSYCHO INFERNO", MoveKind::Special, QCB, ButtonClass::Punch, Recognizer::OwnCommand, extras::INFERNO, "PSYCHO INFERNO!"),
    entry("WARP BEHIND", MoveKind::Special, DP, ButtonClass::TriplePunch, Recognizer::OwnCommand, extras::WARP_FORWARD, "BISON WARP!"),
    entry("WARP IN FRONT", MoveKind::Special, DP, ButtonClass::TripleKick, Recognizer::OwnCommand, extras::WARP_FORWARD, "BISON WARP!"),
    entry("WARP BACK", MoveKind::Special, RDP, ButtonClass::TriplePunch, Recognizer::OwnCommand, extras::WARP_BACK, "BISON WARP!"),
    entry("WARP TO THE WALL", MoveKind::Special, RDP, ButtonClass::TripleKick, Recognizer::OwnCommand, extras::WARP_BACK, "BISON WARP!"),
];

/// His SF1+ command normal: forward + HP, the Psycho Axe, which plays in
/// his fierce punch's move (`0x10`).
const BISON_PSYCHO_AXE: MoveEntry =
    entry("PSYCHO AXE", MoveKind::Normal, &[Forward], ButtonClass::HeavyPunch, Recognizer::CommandNormal, 0x10, "PSYCHO AXE!");

const BISON_SF1: &[MoveEntry] = &BISON_SPECIALS;

const BISON_SF1_PLUS: &[MoveEntry] = &[
    BISON_SPECIALS[0],
    BISON_SPECIALS[1],
    BISON_SPECIALS[2],
    BISON_SPECIALS[3],
    BISON_EXTRAS[0],
    BISON_EXTRAS[1],
    BISON_EXTRAS[2],
    BISON_EXTRAS[3],
    BISON_EXTRAS[4],
    BISON_EXTRAS[5],
    BISON_EXTRAS[6],
    BISON_PSYCHO_AXE,
];

/// The Skull Diver: a punch in the Head Press's bounce, SF1+ only.
const BISON_SF1_PLUS_FOLLOW_UPS: &[FollowUp] =
    &[FollowUp { name: "SKULL DIVER", button: ButtonClass::Punch, when: "IN HEAD PRESS" }];

/// His charge specials by the twelve's slots, as their charge fighters'
/// shortcuts start theirs: the Crusher (`0x1a`), the Head Press (`0x19`),
/// the Knee Press (`0x1b`) and the Devil Reverse (`0x1f`).
const BISON_SHORTCUTS: KitShortcuts = KitShortcuts {
    projectile: Some("PSYCHO CRUSHER"),
    anti_air: Some("HEAD PRESS"),
    advance: Some("DOUBLE KNEE PRESS"),
    extra: Some("DEVIL REVERSE"),
    finisher: None,
};

/// Every challenger's kit, style by style. A style with no row here has no
/// list yet.
pub const KITS: &[ChallengerKit] = &[
    ChallengerKit {
        challenger: BonusChallenger::EvilRyu,
        family: EraFamily::Sf1987,
        entries: EVIL_RYU_SF1,
        follow_ups: &[],
        shortcuts: EVIL_RYU_SHORTCUTS,
    },
    ChallengerKit {
        challenger: BonusChallenger::EvilRyu,
        family: EraFamily::Sf1Plus,
        entries: EVIL_RYU_SF1_PLUS,
        follow_ups: &[],
        shortcuts: EVIL_RYU_SHORTCUTS,
    },
    ChallengerKit {
        challenger: BonusChallenger::Bison,
        family: EraFamily::Sf1987,
        entries: BISON_SF1,
        follow_ups: &[],
        shortcuts: BISON_SHORTCUTS,
    },
    ChallengerKit {
        challenger: BonusChallenger::Bison,
        family: EraFamily::Sf1Plus,
        entries: BISON_SF1_PLUS,
        follow_ups: BISON_SF1_PLUS_FOLLOW_UPS,
        shortcuts: BISON_SHORTCUTS,
    },
];

/// `challenger`'s kit in the style `family`, if he has one there.
pub fn challenger_kit(challenger: BonusChallenger, family: EraFamily) -> Option<&'static ChallengerKit> {
    KITS.iter().find(|kit| kit.challenger == challenger && kit.family == family)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kit_names_entries_it_has_and_no_two_rows_share_a_style() {
        for (i, kit) in KITS.iter().enumerate() {
            let KitShortcuts { projectile, anti_air, advance, extra, finisher } = kit.shortcuts;
            for name in [projectile, anti_air, advance, extra, finisher].into_iter().flatten() {
                assert!(kit.entry(name).is_some(), "{:?} {:?}: {name}", kit.challenger, kit.family);
            }
            assert!(KITS[i + 1..].iter().all(|other| (other.challenger, other.family) != (kit.challenger, kit.family)));
            assert!(kit.entries.iter().all(|entry| entry.available.player_table && entry.available.fighters.is_empty()));
            for text in kit.entries.iter().flat_map(|entry| [entry.name, entry.call_out])
                .chain(kit.follow_ups.iter().flat_map(|follow_up| [follow_up.name, follow_up.when]))
            {
                assert!(text.chars().all(|c| sf_video::compositor::small_glyph(c).is_some()), "{text}");
            }
        }
    }

    #[test]
    fn the_sf1_kits_have_no_command_normals_or_sf1_plus_extras() {
        for challenger in [BonusChallenger::EvilRyu, BonusChallenger::Bison] {
            let sf1 = challenger_kit(challenger, EraFamily::Sf1987).unwrap();
            let plus = challenger_kit(challenger, EraFamily::Sf1Plus).unwrap();
            assert!(sf1.entries.iter().all(|entry| entry.kind == MoveKind::Special));
            assert!(sf1.entries.iter().all(|entry| plus.entries.contains(entry)), "{challenger:?}: SF1+ keeps his SF1 kit");
            assert!(plus.entries.iter().any(|entry| entry.kind == MoveKind::Normal));
        }
        assert!(challenger_kit(BonusChallenger::Akuma, EraFamily::Sf1Plus).is_none());
    }
}
