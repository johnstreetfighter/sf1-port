//! The lifted engine's true combos have the translation's numbers: its
//! reaction boxes, which the translation's own test measures from what the
//! ROM's reaction frames draw, and every fighter's stun (ADR-0056).

use lifted_engine::read::TournamentFighter as Lifted;
use lifted_engine::rules::true_combos::{reaction_boxes::REACTION_BOXES, stun};
use sf_engine::combo::{level, move_stun, reaction_boxes::REACTION_BOXES as OLD_BOXES};
use sf_engine::roster::TournamentFighter as Old;

#[test]
fn the_reaction_boxes_are_the_translation_s() {
    assert_eq!(REACTION_BOXES, OLD_BOXES);
}

#[test]
fn every_fighter_s_stun_is_the_translation_s() {
    let pairs: Vec<(Lifted, Old)> = Lifted::ALL
        .into_iter()
        .map(|lifted| {
            let old = Old::ALL.into_iter().find(|old| format!("{old:?}") == format!("{lifted:?}"));
            (lifted, old.expect("the same twelve"))
        })
        .collect();
    let fighters = pairs.into_iter().map(|(l, o)| (Some(l), Some(o))).chain([(None, None)]);
    for (lifted, old) in fighters {
        for mv in 0..=0x3f {
            for strength in 0..=3 {
                let (new, was) = (stun(lifted, mv, strength), move_stun(old, mv, level(strength)));
                assert_eq!((new.hit, new.block), (was.hit, was.block), "{lifted:?} move {mv:#04x} strength {strength}");
            }
        }
    }
}

/// The balanced roster's own stun for the second strike of a move, for
/// every fighter, move and stream place, is the translation's.
#[test]
fn the_balanced_roster_s_second_hit_stun_is_the_translation_s() {
    for (lifted, old) in Lifted::ALL.into_iter().zip(Old::ALL) {
        assert_eq!(format!("{lifted:?}"), format!("{old:?}"));
        for mv in 0..0x40u8 {
            for stream in (0x0e000..0x0f000u32).step_by(2) {
                let ours = lifted_engine::balanced_roster::second_hit_stun(Some(lifted), mv, stream).map(|s| (s.hit, s.block));
                let theirs = sf_engine::balanced_roster::second_hit_stun(Some(old), mv, stream).map(|s| (s.hit, s.block));
                assert_eq!(ours, theirs, "{lifted:?} {mv:#x} {stream:#x}");
            }
        }
    }
}
