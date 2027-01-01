//! The end of a match: the winner's screen, and where the game goes: the
//! next opponent or a bonus stage, the continue, or, from a versus match,
//! the winner on against the CPU.

use super::breaking::{self, BreakingStage};
use super::ending;
use super::layout::{sound, FIGHTS_PER_STAGE};
use super::state::{Event, GameMode, Scene};
use super::timing::{self, TimingStage};
use super::{continuation, objects, pause, ranking, request, stage, Flow, Next, RankingReturn};
use crate::display::{request_country_palette, request_stage_palette};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::scheduler::Scheduler;
use crate::tasks::{Io, Task};

/// What follows a country once both its fighters are beaten.
#[derive(Clone, Copy)]
enum AfterCountry {
    Timing(TimingStage),
    Breaking(BreakingStage),
    Ending,
}

/// By the country, in the order they are met. The original has a table of
/// code addresses.
const AFTER_COUNTRY: [AfterCountry; 5] = [
    AfterCountry::Timing(TimingStage::First),
    AfterCountry::Breaking(BreakingStage::First),
    AfterCountry::Timing(TimingStage::Second),
    AfterCountry::Breaking(BreakingStage::Second),
    AfterCountry::Ending,
];

/// Record who won, and end the match.
///
/// ROM: maincpu 0x3ec6e..0x3eca2 (pass 2)
pub(super) fn won_by(bus: &mut Bus, io: &Io, winner: Option<PlayerId>) -> Next {
    bus.game.play.match_winner = winner;
    end(bus, io)
}

/// ROM: maincpu 0x3ee26..0x3ee7a (pass 2)
fn end(bus: &mut Bus, io: &Io) -> Next {
    let mode = bus.game.play.mode;
    let one_player = mode.one_player();
    match bus.game.play.match_winner {
        who @ Some(PlayerId::P1 | PlayerId::P2) if !one_player || who == one_player_of(mode) => {
            bus.queue_sound(sound::MATCH_WON);
            let versus = !one_player;
            let next = Flow::AwaitWinScreen { versus };
            request(bus, io, Event::MatchResult, next)
        }
        // Lost to the CPU, or to nobody in three rounds.
        _ if one_player => request(bus, io, Event::MatchResult, Flow::AwaitCpuWinScreen),
        _ => request(bus, io, Event::Wipe, Flow::AwaitGameOverWipe),
    }
}

/// A one-player mode's player.
fn one_player_of(mode: GameMode) -> Option<PlayerId> {
    Some(if mode == GameMode::P1VsCpu {
        PlayerId::P1
    } else {
        PlayerId::P2
    })
}

pub(super) fn wipe(bus: &mut Bus, io: &Io, next: Flow) -> Next {
    request(bus, io, Event::Wipe, next)
}

/// A match won against the CPU: the next fight, or, after a country's
/// second, what follows the country.
///
/// ROM: maincpu 0x3ef96..0x3efb0 (pass 2)
pub(super) fn beat_opponent(bus: &mut Bus, io: &Io) -> Next {
    bus.queue_sound(sound::STOP);
    bus.game.play.round = 0;
    bus.game.play.match_winner = None;
    let fight = bus.game.play.fight.wrapping_add(1);
    if fight != FIGHTS_PER_STAGE {
        bus.game.play.fight = fight;
        return stage::next_opponent(bus, io);
    }
    bus.game.play.fight = 0;
    match AFTER_COUNTRY[usize::from(bus.game.play.stage)] {
        AfterCountry::Timing(stage) => timing::start(bus, stage),
        AfterCountry::Breaking(stage) => breaking::start(bus, stage),
        AfterCountry::Ending => ending::start(bus),
    }
}

/// A versus match won: the winner goes on alone against the CPU, once the
/// loser has had their place in the ranking. A stage chosen for the match
/// is done with, and so is a mirror (sf1-port's ADR-0066 and ADR-0067):
/// the winner goes up the route, and a challenger who joins fights on the
/// route's stage, in his own palette.
pub(super) fn part(bus: &mut Bus, io: &Io) -> Next {
    bus.game.chosen_stage = None;
    bus.game.mirror = None;
    let (mode, scene, loser) = if bus.game.play.match_winner == Some(PlayerId::P1) {
        (GameMode::P1VsCpu, Scene::P2_ALONE, PlayerId::P2)
    } else {
        (GameMode::P2VsCpu, Scene::P1_ALONE, PlayerId::P1)
    };
    bus.game.play.mode = mode;
    bus.game.play.scene = scene;
    ranking::check(bus, loser, RankingReturn::VersusCarry).unwrap_or_else(|| carry_on(bus, io))
}

/// ROM: maincpu 0x3eec2..0x3ef96 (pass 2)
pub(super) fn carry_on(bus: &mut Bus, io: &Io) -> Next {
    bus.game.play.round = 0;
    bus.game.play.match_winner = None;
    objects::clear_all(bus);
    bus.game.play.scene = Scene::NONE;
    request_stage_palette(bus);
    pause(bus, io, Flow::VersusCarryStagePalette)
}

pub(super) fn carry_country(bus: &mut Bus, io: &Io) -> Next {
    request_country_palette(bus);
    pause(bus, io, Flow::VersusCarryCountryPalette)
}

/// A match lost to the CPU: the ranking, then the continue.
pub(super) fn lose(bus: &mut Bus) -> Next {
    let (loser, scene) = if bus.game.play.mode == GameMode::P1VsCpu {
        (PlayerId::P1, Scene::P1_ALONE)
    } else {
        (PlayerId::P2, Scene::P2_ALONE)
    };
    bus.game.play.scene = scene;
    ranking::check(bus, loser, RankingReturn::CpuMatchLose)
        .unwrap_or_else(|| continuation::open(bus))
}

impl Scheduler {
    /// Whether slot 1 has just ended a match and waits for the wipe after
    /// it: from here the winner goes on, or the game is over.
    ///
    /// ROM: maincpu 0x3ee7a..0x3eec2 (pass 2)
    pub fn match_over(&self) -> bool {
        matches!(
            self.tasks[1],
            Some(Task::Flow(
                Flow::AwaitMatchWipe { .. } | Flow::AwaitCpuMatchWipe | Flow::AwaitGameOverWipe
            ))
        )
    }
}
