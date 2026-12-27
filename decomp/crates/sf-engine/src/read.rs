//! The read model (sf1-port's ADR-0038): what the engine tells the rest of
//! the game about a fight, by name. Each player's health, place on the
//! screen and facing, the rounds won, the round and its TIME, who won, and
//! where the game is.
//!
//! [`crate::power_on::PowerOnMachine::read`] makes a [`ReadModel`] from the
//! state in types. Reading it takes the machine by shared reference, so it
//! changes nothing, and a run that reads it every frame plays as one that
//! never does. Nothing outside the engine needs an address to answer these
//! questions. Only the proof's own harnesses (the projection and the
//! differential harness's `seam`) still read the original's RAM.

use crate::fighter::PlayerId;
use crate::flow::layout::{players as sides_of, FULL_CELLS, FULL_QUARTERS};
use crate::flow::Flow;
use crate::scheduler::state::Mode;
use crate::state::GameState;
use crate::tasks::Task;
use sf_video::render::{VISAREA_X, VISAREA_Y};

/// A full health bar, in quarters of a cell: the 1987 game's 48.
pub const FULL_HEALTH: u16 = FULL_CELLS as u16 * FULL_QUARTERS as u16 + FULL_QUARTERS as u16;

/// Where the object layer's pixel that is the screen's top left is, as
/// the board shows it.
const SCREEN_ORIGIN: (u16, u16) = (VISAREA_X as u16, VISAREA_Y as u16);

/// What the game is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The power-on, the warning, the title, the ranking and the demo
    /// fights: no game is being played. The demo's fighters can be read.
    Attract,
    /// A credit is in and the game waits for Start.
    StartScreen,
    /// The country select.
    Select,
    /// A round's fight runs: the fighters can move and the TIME counts.
    Fight,
    /// The screens between the rounds and the fights: the country and the
    /// opponent, ROUND and FIGHT!, the KO and the round's result, the
    /// match's result, a time over or a draw, a new challenger.
    BetweenRounds,
    /// A bonus stage.
    Bonus,
    /// The continue's countdown.
    Continue,
    /// The name entry and the ranking that shows it.
    NameEntry,
    /// The ending, after the last match is won.
    Ending,
    /// The game over.
    GameOver,
    /// The service mode.
    Service,
}

/// Which way a fighter faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

/// One player in the fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerReading {
    /// Who this is: P1, P2, or the CPU.
    pub who: PlayerId,
    /// The health left, in quarters of a cell, from 0 to [`FULL_HEALTH`].
    pub health: u16,
    /// The rounds won in this match.
    pub wins: u8,
    /// The middle of the fighter on the screen, in pixels from its left
    /// edge (0 to 383 on the screen; a fighter may stand partly off it),
    /// leaving out the frame's own shift of its pose.
    pub x: i16,
    /// The middle of the fighter's pose on the screen, in pixels from its
    /// top edge.
    pub y: i16,
    /// Which way the fighter faces.
    pub facing: Facing,
    /// The fighter is down for good: knocked out.
    pub knocked_out: bool,
}

/// The fight at a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadModel {
    /// Where the game is.
    pub place: Place,
    /// The two in the fight, in the game's order: P1's side first (P1, or
    /// P2 when P2 plays the CPU alone), the opponent second. A player has
    /// no reading before its fighter is first set up. Away from the fight
    /// the readings are what the last round left, or what the screens
    /// between the fights drew with the fighters' objects: read them in
    /// [`Place::Fight`] and on the screens straight after it.
    pub players: [Option<PlayerReading>; 2],
    /// The round of the match, from 1.
    pub round: u8,
    /// The round's TIME as the game counts it, three decimal digits: 100
    /// as a round begins with the cabinet's default switches. It keeps its
    /// last value between rounds.
    pub timer: u16,
    /// Who won the last round. Nothing clears it, as in the 1987 game: it
    /// stays until another round is won, into the attract and the next
    /// game too. Check it beside a change in the players' wins.
    pub round_winner: Option<PlayerId>,
    /// Who won the match, from its result until the next fight begins.
    pub match_winner: Option<PlayerId>,
    /// The camera's place along the stage, in pixels (0 to 384).
    pub camera: u16,
}

impl ReadModel {
    /// The reading of `who`, if `who` is in the fight and set up.
    pub fn player(&self, who: PlayerId) -> Option<&PlayerReading> {
        self.players.iter().flatten().find(|p| p.who == who)
    }

    pub(crate) fn of(game: &GameState, flow_task: Option<Task>) -> Self {
        let play = &game.play;
        let digits = game.timers.time;
        ReadModel {
            place: place(game.system.mode, flow_task),
            players: sides_of(play.mode).map(|who| reading(game, who)),
            round: play.round + 1,
            timer: digits.iter().fold(0, |n, &d| n * 10 + u16::from(d)),
            round_winner: play.round_winner,
            match_winner: play.match_winner,
            camera: game.view.camera,
        }
    }
}

fn reading(game: &GameState, who: PlayerId) -> Option<PlayerReading> {
    let player = match who {
        PlayerId::P1 => &game.players.p1,
        PlayerId::P2 => &game.players.p2,
        PlayerId::Cpu => &game.players.cpu,
    };
    let fighter = &game.fighters[player.fighter?];
    let on_screen = |at: u16, origin: u16| at.wrapping_sub(origin) as i16;
    Some(PlayerReading {
        who,
        health: player.health.points(),
        wins: player.wins,
        x: on_screen(fighter.middle(), SCREEN_ORIGIN.0),
        y: on_screen(fighter.centre_y(), SCREEN_ORIGIN.1),
        facing: if fighter.faces_left() { Facing::Left } else { Facing::Right },
        knocked_out: fighter.is_knocked_out(),
    })
}

/// Where the game is, from the machine's mode and where slot 1, the game's
/// flow, sleeps.
fn place(mode: Mode, flow_task: Option<Task>) -> Place {
    match mode {
        Mode::Attract => return Place::Attract,
        Mode::Service => return Place::Service,
        Mode::Game => {}
    }
    let Some(Task::Flow(flow)) = flow_task else {
        return Place::BetweenRounds;
    };
    match flow {
        Flow::StartScreenEntry | Flow::StartScreen => Place::StartScreen,
        Flow::CountrySelectArm
        | Flow::CountrySelectLoop { .. }
        | Flow::CountrySelect4Arm
        | Flow::CountrySelect4Loop { .. } => Place::Select,
        // The round's fight, and the frame of its KO, while the fight's
        // scene is still on.
        Flow::FightLoop | Flow::KoStart => Place::Fight,
        Flow::Timing(..) | Flow::Breaking(..) => Place::Bonus,
        Flow::Ending(..) => Place::Ending,
        Flow::ContinuePalette1
        | Flow::ContinuePalette2
        | Flow::ContinueLoop
        | Flow::ContinueAccept
        | Flow::ContinueCountryPalette
        | Flow::ContinueStagePalette => Place::Continue,
        Flow::NameEntryPalette { .. } | Flow::NameEntryLoop { .. } | Flow::RankingMarked { .. } => {
            Place::NameEntry
        }
        Flow::AwaitGameOverWipe
        | Flow::GameOverCycle { .. }
        | Flow::GameOverDrain
        | Flow::GameOverAwaitEvent
        | Flow::GameOverPalette
        | Flow::GameOverHold => Place::GameOver,
        Flow::AttractJoin
        | Flow::AttractStart
        | Flow::AttractScroll { .. }
        | Flow::AttractTitleBlock { .. }
        | Flow::AttractLogoHold
        | Flow::AttractWait300 { .. }
        | Flow::AttractRanking
        | Flow::DemoCountryPalette
        | Flow::DemoStagePalette => Place::Attract,
        Flow::RoundStart
        | Flow::KoSettle
        | Flow::Victory
        | Flow::AwaitResult
        | Flow::AwaitWipe
        | Flow::AwaitAnnounce { .. }
        | Flow::AwaitWinScreen { .. }
        | Flow::AwaitMatchWipe { .. }
        | Flow::VersusCarryStagePalette
        | Flow::VersusCarryCountryPalette
        | Flow::AwaitCpuWinScreen
        | Flow::AwaitCpuMatchWipe
        | Flow::TimeOverStart
        | Flow::TimeOverHold { .. }
        | Flow::AwaitDraw
        | Flow::DoubleKoSettle
        | Flow::DoubleKoHold { .. }
        | Flow::StageStart
        | Flow::AwaitCountryScreen
        | Flow::AwaitOpponentIntro
        | Flow::Intro
        | Flow::FightShown { .. }
        | Flow::ChallengerHold1
        | Flow::ChallengerTyping { .. }
        | Flow::ChallengerHold2
        | Flow::ChallengerWipe => Place::BetweenRounds,
    }
}
