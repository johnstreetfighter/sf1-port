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
