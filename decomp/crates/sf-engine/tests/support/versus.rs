//! A versus match played to its end: won by P1, and a challenger who
//! joins the winner's carry-on. Shared by the stage and palette tests.

use lifted_engine::fighter::PlayerId::{P1, P2};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::Place;

/// The frames a match or a game takes to its end, with room to spare:
/// three rounds of about 2600 each.
pub const GAME_BY: u32 = 12_000;

/// Run on, idle, until `done`; panic as `what` if it takes past `by`.
pub fn idle_until(m: &mut PowerOnMachine, by: u32, what: &str, done: impl Fn(&PowerOnMachine) -> bool) {
    let begun = m.state.frame;
    while !done(m) {
        assert!(m.state.frame < begun + by, "{what}");
        m.step();
    }
}

/// P1's Hadoken thrown at P2, who stands idle, and the frames it takes to
/// land.
fn p1_hadoken(m: &mut PowerOnMachine) {
    for frame in 0..200 {
        let (down, toward) = match frame {
            0..3 => (true, false),
            3..5 => (true, true),
            5..8 => (false, true),
            _ => (false, false),
        };
        m.set_p1_direction(toward, false, down, false);
        m.set_p1_buttons([(6..8).contains(&frame), false, false, false, false, false]);
        m.step();
    }
}

/// The versus match `m` stands in, won by P1's Ryu, who lands a Hadoken
/// in each round and wins it on time (under Definitive Overhaul, whose
/// command is read as the test makes it), up to the carry-on's fight.
pub fn won_by_p1(m: &mut PowerOnMachine) {
    for round in 1..=2 {
        let stand = |m: &PowerOnMachine, who| m.read().player(who).is_some_and(|p| p.current_move.name == Some("stance"));
        let begun = |m: &PowerOnMachine| m.read().round == round && m.read().place == Place::Fight && stand(m, P1) && stand(m, P2);
        idle_until(m, GAME_BY, "the round begins", begun);
        p1_hadoken(m);
        assert!(m.read().player(P2).is_some_and(|p| p.health < 48), "round {round}: the Hadoken lands");
        let won = |m: &PowerOnMachine| if round == 1 { m.read().round_winner == Some(P1) } else { m.read().match_winner == Some(P1) };
        idle_until(m, GAME_BY, "P1 wins", won);
    }
    idle_until(m, GAME_BY, "the carry-on's fight", |m| m.read().place == Place::Fight);
}

/// A challenger joins the carry-on `m` is fighting, with a coin and P2's
/// start, up to the new versus fight.
pub fn challenger_joins(m: &mut PowerOnMachine) {
    let mut left = false;
    for f in 0..GAME_BY {
        m.set_cabinet_inputs((10..16).contains(&f), false, false, (40..46).contains(&f), false);
        m.step();
        left |= m.read().place != Place::Fight;
        if left && m.read().place == Place::Fight {
            break;
        }
    }
    let read = m.read();
    let humans = read.players.iter().flatten().filter(|p| p.who == P2).count();
    assert_eq!((read.place, humans), (Place::Fight, 1), "the challenger's fight");
}
