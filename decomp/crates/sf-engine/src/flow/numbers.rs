//! Decimal numbers, one digit a byte with the most significant first:
//! their comparison and their count-downs; and the top score.

use crate::fighters::player::PlayerId;
use std::cmp::Ordering;

use super::layout::SCORE_COMPARED;
use super::state::Score;
use crate::display::hud::draw_top_score;
use crate::fighter::Bus;
use crate::inputs::decimal;
use crate::scheduler::state::Mode;

/// Compare the first digits of `number` with as many of `with`. The
/// original has entries for 3, 7 and 15 digits (nothing calls the last)
/// and one for any count.
///
/// ROM: maincpu 0x3baf6..0x3bb34 (pass 2)
pub(crate) fn compare(number: &[u8], with: &[u8]) -> Ordering {
    number.cmp(with)
}

/// A player's score.
pub(crate) fn score(bus: &Bus, player: PlayerId) -> Score {
    bus.player(player).score
}

/// Clear a player's score.
pub(crate) fn clear_score(bus: &mut Bus, player: PlayerId) {
    bus.player_mut(player).score = Score::default();
}

/// Count a number down by one. (The callers test for 0 first: the original
/// has nothing to mark a number's first digit, so a number at 0 would
/// borrow from the bytes before it.)
pub(crate) fn count_down(number: &mut [u8]) {
    decimal::count_down(number.iter_mut().rev());
}

/// Count a number down `times` times; 0 counts 256 times, kept
/// deliberately. No caller asks for 0.
///
/// ROM: maincpu 0x3bb48..0x3bb5c (pass 2)
pub(crate) fn count_down_times(number: &mut [u8], times: u8) {
    let times = if times == 0 { 256 } else { times as u32 };
    for _ in 0..times {
        count_down(number);
    }
}

/// Make the score of `player` the top score and draw it, if it
/// is higher; never in the attract mode's demo. The CPU's side is not
/// skipped, kept deliberately. It never shows: the CPU's score stays 0.
///
/// ROM: maincpu 0x3ba84..0x3bac2 (pass 2)
pub(crate) fn check_top_score(bus: &mut Bus, player: PlayerId) {
    if take_top_score(bus, player) {
        draw_top_score(bus);
    }
}

/// [`check_top_score`] without the drawing: whether there is a new one.
pub(crate) fn take_top_score(bus: &mut Bus, player: PlayerId) -> bool {
    if bus.game.system.mode == Mode::Attract {
        return false;
    }
    let score = score(bus, player);
    let top = &mut bus.game.ranking.top_score;
    let beaten = compare_scores(&score, top) == Ordering::Greater;
    if beaten {
        *top = score;
    }
    beaten
}

/// Compare two scores, but for the last digit, which is always 0.
pub(crate) fn compare_scores(score: &Score, with: &Score) -> Ordering {
    let compared = ..SCORE_COMPARED as usize;
    compare(&score[compared], &with[compared])
}
