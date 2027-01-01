//! How a round ends: a knock-out, a double one, or time over; the winner's
//! pose; and what comes after it.

use super::layout::{sound, text, ROUNDS, WINS};
use super::state::{Event, Scene};
use super::{attract, match_end, objects, pause, request, stage, Flow, Next};
use crate::display::hud::{draw_time_digits, round_markers};
use crate::direct::{Driver, Side};
use crate::display::layers::drift_stage;
use crate::lineup::Lineup;
use crate::display::{erase_block, text_block};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::fighters::state::FighterSlot;
use crate::fighters::values::Move;
use crate::scheduler::state::Mode;
use crate::scheduler::Scheduler;
use crate::tasks::Io;

/// The passes TIME OVER and DOUBLE K.O. are shown for: this less one.
const TEXT_PASSES: u16 = 130;

/// Whether either fighter is still in a move.
fn fighters_busy(bus: &Bus) -> bool {
    bus.slots_in_fight().any(|f| bus.fighter(f).is_busy())
}

/// Keep TIME as it stands, for the bonus.
fn keep_time(bus: &mut Bus) {
    bus.game.tally.time = bus.game.timers.time;
}

/// The fighters' work, without the players' input.
fn move_fighters(bus: &mut Bus) {
    drift_stage(bus);
    bus.dispatch_fighters();
    bus.run_effects();
    bus.resolve_camera();
}

/// The same with TIME drawn, for time over and the double knock-out.
///
/// ROM: maincpu 0x3ed72..0x3ed98 (pass 2)
fn move_fighters_and_time(bus: &mut Bus) {
    move_fighters(bus);
    draw_time_digits(bus);
}

fn settle(bus: &mut Bus, io: &Io, next: Flow) -> Next {
    move_fighters(bus);
    pause(bus, io, next)
}

pub(super) fn knock_out(bus: &mut Bus, io: &Io) -> Next {
    bus.game.play.scene = Scene::NONE;
    draw_time_digits(bus);
    keep_time(bus);
    settle(bus, io, Flow::KoSettle)
}

/// Let both fighters come to rest, then find the winner: the one standing.
///
/// ROM: maincpu 0x3eb44..0x3eba0 (pass 2)
pub(super) fn settle_knock_out(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    if fighters_busy(bus) {
        return settle(bus, io, Flow::KoSettle);
    }
    if let Some(lineup) = bus.game.lineup {
        // The side still in wins; with both out it is a double knock-out.
        let [left, right] = lineup.leads();
        return match Side::BOTH.map(|side| bus.side_is_out(lineup, side)) {
            [true, true] => double_knock_out(bus, io),
            [true, false] => win_round(scheduler, bus, io, right),
            _ => win_round(scheduler, bus, io, left),
        };
    }
    if !bus.fighter(FighterSlot::First).is_knocked_out() {
        let winner = bus.player_of(FighterSlot::First);
        return win_round(scheduler, bus, io, winner);
    }
    let opponent = bus.opponent_of(FighterSlot::First);
    if bus.fighter(bus.fighter_of(opponent)).is_knocked_out() {
        return double_knock_out(bus, io);
    }
    win_round(scheduler, bus, io, opponent)
}

/// `winner` takes the round: the count, the result's text (slot 2's), and
/// the pose. The attract mode's demo ends here.
fn win_round(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, winner: PlayerId) -> Next {
    if bus.game.system.mode == Mode::Attract {
        return attract::end_demo(scheduler, bus);
    }
    if let Some(lineup) = bus.game.lineup {
        return win_lineup_round(bus, io, lineup, winner);
    }
    let wins = &mut bus.player_mut(winner).wins;
    *wins = wins.wrapping_add(1);
    round_markers(bus, winner);
    bus.game.play.scene.event = true;
    bus.game.play.event = Event::RoundResult;
    bus.game.play.round_winner = Some(winner);
    let fighter = bus.fighter_of(winner);
    bus.start_move(fighter, winner, Move::VICTORY);
    if winner != PlayerId::Cpu {
        bus.input_handler(winner);
    }
    settle(bus, io, Flow::Victory)
}

/// A line-up's round goes to the side of its lead `winner`: each on the
/// side has the win, and each of them standing takes the pose (ADR-0043).
fn win_lineup_round(bus: &mut Bus, io: &Io, lineup: Lineup, winner: PlayerId) -> Next {
    let side = lineup.side(winner);
    for id in lineup.on(side) {
        let wins = &mut bus.player_mut(id).wins;
        *wins = wins.wrapping_add(1);
    }
    round_markers(bus, winner);
    bus.game.play.scene.event = true;
    bus.game.play.event = Event::RoundResult;
    bus.game.play.round_winner = Some(winner);
    for id in lineup.on(side) {
        let fighter = bus.fighter_of(id);
        if !bus.fighter(fighter).is_knocked_out() {
            bus.start_move(fighter, id, Move::VICTORY);
        }
        if lineup.driver(id) == Driver::Person {
            bus.input_handler(id);
        }
    }
    settle(bus, io, Flow::Victory)
}

pub(super) fn pose(bus: &mut Bus, io: &Io) -> Next {
    if fighters_busy(bus) {
        return settle(bus, io, Flow::Victory);
    }
    pause(bus, io, Flow::AwaitResult)
}

/// The result has been shown: the match is won, or goes on.
///
/// ROM: maincpu 0x3eba0..0x3ec40 (pass 2)
pub(super) fn after_result(bus: &mut Bus, io: &Io) -> Next {
    let winner = bus.game.play.last_winner();
    if bus.player(winner).wins == WINS {
        return match_end::won_by(bus, io, Some(winner));
    }
    after_round(bus, io)
}

/// The next round, or the count of wins after the third.
///
/// ROM: maincpu 0x3ec40..0x3ec6e (pass 2)
pub(super) fn after_round(bus: &mut Bus, io: &Io) -> Next {
    let round = bus.game.play.round.wrapping_add(1);
    bus.game.play.round = round;
    if round == ROUNDS {
        return count_wins(bus, io);
    }
    request(bus, io, Event::Wipe, Flow::AwaitWipe)
}

pub(super) fn next_round(bus: &mut Bus, io: &Io) -> Next {
    objects::clear_all(bus);
    stage::announce(bus, io, false)
}

/// Three rounds and no two wins: the side with more takes the match. With
/// as many each nobody does, which loses a one-player game to the CPU and
/// ends a versus game for both, kept deliberately (the fix is
/// `real_second_timer_and_draws`).
///
/// ROM: maincpu 0x3ee04..0x3ee26 (pass 2)
fn count_wins(bus: &mut Bus, io: &Io) -> Next {
    let [one, other] = both_players(bus);
    let [wins, other_wins] = [one, other].map(|p| bus.player(p).wins);
    if wins == other_wins && bus.rules_match_tied(ROUNDS - 1) {
        return request(bus, io, Event::Wipe, Flow::AwaitWipe);
    }
    let winner = match wins.cmp(&other_wins) {
        std::cmp::Ordering::Less => Some(other),
        std::cmp::Ordering::Equal => None,
        std::cmp::Ordering::Greater => Some(one),
    };
    match_end::won_by(bus, io, winner)
}

/// The two players: the first fighter's, and that one's opponent; in a
/// line-up the leads, the left one first.
fn both_players(bus: &Bus) -> [PlayerId; 2] {
    if let Some(lineup) = bus.game.lineup {
        return lineup.leads();
    }
    [
        bus.player_of(FighterSlot::First),
        bus.opponent_of(FighterSlot::First),
    ]
}

pub(super) fn time_over(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    bus.game.play.scene = Scene::NONE;
    text_block(bus, text::TIME_OVER);
    draw_time_digits(bus);
    bus.queue_sound(sound::TIME_OVER);
    show_time_over(scheduler, bus, io, TEXT_PASSES)
}

/// TIME OVER is on the screen for `left` more passes. The fighters finish
/// their moves; at rest they stand still.
///
/// ROM: maincpu 0x3ed4a..0x3ed72 (pass 2)
pub(super) fn show_time_over(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, left: u16) -> Next {
    let left = left - 1;
    if left == 0 {
        return judge(scheduler, bus, io);
    }
    if fighters_busy(bus) {
        move_fighters_and_time(bus);
    }
    pause(bus, io, Flow::TimeOverHold { left })
}

/// The one with more health wins; the same health is a draw. Outside a
/// fight of three, while both are seated in a style, their health is
/// weighed in sub-HP (sf1-port's ADR-0065).
///
/// ROM: maincpu 0x3ed98..0x3ee04 (pass 2)
fn judge(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    keep_time(bus);
    erase_block(bus, text::TIME_OVER);
    let [one, other] = both_players(bus);
    let (health, other_health) = match bus.game.lineup {
        // A line-up's sides by all their health (ADR-0043).
        Some(lineup) => (
            bus.side_health(lineup, Side::Left),
            bus.side_health(lineup, Side::Right),
        ),
        // Their health, or while both are seated in a style, their sub-HP.
        None => bus.rules_time_over_health(one, other),
    };
    if health != other_health {
        let winner = if health > other_health { one } else { other };
        return win_round(scheduler, bus, io, winner);
    }
    if bus.game.system.mode == Mode::Attract {
        return attract::end_demo(scheduler, bus);
    }
    request(bus, io, Event::Draw, Flow::AwaitDraw)
}

/// Both are down: a pass, over and over until they are at rest.
fn double_knock_out(bus: &mut Bus, io: &Io) -> Next {
    bus.game.play.scene = Scene::NONE;
    move_fighters_and_time(bus);
    pause(bus, io, Flow::DoubleKoSettle)
}

/// ROM: maincpu 0x3eca2..0x3ecf0 (pass 2)
pub(super) fn settle_double(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io) -> Next {
    if fighters_busy(bus) {
        return double_knock_out(bus, io);
    }
    text_block(bus, text::DOUBLE_KO);
    show_double(scheduler, bus, io, TEXT_PASSES)
}

/// DOUBLE K.O. is on the screen for `left` more passes. Neither side gets
/// the round.
///
/// ROM: maincpu 0x3ecf0..0x3ed4a (pass 2)
pub(super) fn show_double(scheduler: &mut Scheduler, bus: &mut Bus, io: &Io, left: u16) -> Next {
    let left = left - 1;
    if left != 0 {
        return pause(bus, io, Flow::DoubleKoHold { left });
    }
    erase_block(bus, text::DOUBLE_KO);
    if bus.game.system.mode == Mode::Attract {
        return attract::end_demo(scheduler, bus);
    }
    after_round(bus, io)
}
