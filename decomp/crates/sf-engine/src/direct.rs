//! A fight started directly (sf1-port's SM3, ADR-0039): the caller names
//! who plays, the country and the settings, and the machine begins at the
//! fight, with no coin, start button or select pressed for it.
//!
//! The 1987 game seats Ryu on P1's side and Ken on P2's; nobody picks a
//! fighter. So versus is Ryu against Ken, and one player is P1's Ryu
//! against the country's first opponent, as the 1987 game's own start
//! gives them. [`DirectStart::fighters`] names them. A versus game is
//! fought on the route's first stage, or on the one its start chooses
//! (sf1-port's ADR-0066).
//!
//! A direct start powers the machine on and lets it boot to the attract
//! mode, where a credit would be taken. There it does what the credit, the
//! start button and the country select leave, and runs on through the
//! country's screens to the fight's first frame. Given the random state
//! the coin-and-Start path's select left, its first fight frame is that
//! path's in the read model and in the state the fight plays from, and the
//! two play on alike. What the skipped screens leave behind is not part of
//! the fight: the frame counts, where the sound queue's ring stands, the
//! start screen's blink, the countdowns that are started anew before they
//! are read, and in versus slot 3's count.

use crate::flow::state::GameMode;
use crate::inputs::random::Random;
use crate::read::TournamentFighter;
use crate::scheduler::state::SlotRecord;
use crate::state::GameState;
use crate::tasks::Task;

/// Who sits on a side of a directly started game: one of the twelve of
/// 1987, whose moves the ROM has, or a fighter given from outside the ROM
/// (ADR-0041).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Seat {
    Fighter(TournamentFighter),
    Given(Box<crate::fighter_data::FighterData>),
}

/// A side of the screen, where a fighter starts and whom he fights: the
/// fighters on the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Who drives a fighter: the person at his player's stick, or the CPU.
/// The CPU can drive more than one; the CPU's own player has no stick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Driver {
    Person,
    Cpu,
}

/// One of the three in a fight of more than two (ADR-0043): the fighter
/// seated, his side, and who drives him. A fight's three are given in
/// the order of the players, P1's, P2's, then the CPU's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entrant {
    pub seat: Seat,
    pub side: Side,
    pub driver: Driver,
}

/// Who plays a directly started game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Players {
    /// P1 against the CPU, as P1's start button gives it.
    OnePlayer,
    /// P1 against P2, as P2's start button with two credits gives it.
    Versus,
}

/// The country the game starts from, as the country select takes it. Japan
/// and the USA are in both selects; China and England only when the
/// countries setting gives four, though a direct start takes any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Country {
    Japan,
    China,
    Usa,
    England,
}

impl Country {
    /// The route the select stores for the country.
    pub(crate) fn route(self) -> u8 {
        match self {
            Country::Japan => 0,
            Country::China => 1,
            Country::Usa => 2,
            Country::England => 3,
        }
    }
}

/// The random state a fight plays from: slot 7's eight bytes, and where
/// that task stands in its seven-frame round, which says when they next
/// step. The players' inputs make it random as they play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RandomState {
    bytes: [u8; 8],
    task: Option<Task>,
    slot: SlotRecord,
}

/// The slot of the random state's task.
const RANDOM_SLOT: usize = 7;

impl RandomState {
    pub(crate) fn of(game: &GameState, tasks: &[Option<Task>]) -> Self {
        RandomState {
            bytes: game.inputs.random.0,
            task: tasks[RANDOM_SLOT],
            slot: game.system.slots[RANDOM_SLOT],
        }
    }

    pub(crate) fn put(&self, game: &mut GameState, tasks: &mut [Option<Task>]) {
        game.inputs.random.0 = self.bytes;
        tasks[RANDOM_SLOT] = self.task;
        game.system.slots[RANDOM_SLOT] = self.slot;
    }
}

/// What a fight is started directly from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DirectStart {
    pub players: Players,
    pub country: Country,
    /// The random state the game begins with, as the select leaves it for
    /// the country's screens, or `None` for the one the boot left.
    pub random: Option<RandomState>,
    /// The stage a versus game is fought on, or `None` for the route's
    /// first. A one-player game has none: it goes up the route's stages.
    pub stage: Option<crate::stages::Stage>,
    /// The mirror palette the second player of a versus match is drawn in,
    /// or `None` for his own (sf1-port's ADR-0067).
    pub mirror: Option<crate::mirror::Mirror>,
}

impl DirectStart {
    /// `players`' game from `country`, with the random state the boot
    /// left, on the route's first stage.
    pub const fn new(players: Players, country: Country) -> Self {
        DirectStart { players, country, random: None, stage: None, mirror: None }
    }

    /// The same game, fought on `stage`: for a versus game alone.
    pub const fn on(self, stage: crate::stages::Stage) -> Self {
        DirectStart { stage: Some(stage), ..self }
    }

    /// The same game, its second player drawn in `mirror`: for a versus
    /// game alone.
    pub const fn mirrored(self, mirror: crate::mirror::Mirror) -> Self {
        DirectStart { mirror: Some(mirror), ..self }
    }

    /// The fighters on P1's side and P2's: Ryu and Ken in versus; Ryu and
    /// the country's first opponent for one player.
    pub fn fighters(&self) -> [TournamentFighter; 2] {
        use TournamentFighter::*;
        match (self.players, self.country) {
            (Players::Versus, _) => [Ryu, Ken],
            (Players::OnePlayer, Country::Japan) => [Ryu, Retsu],
            (Players::OnePlayer, Country::China) => [Ryu, Lee],
            (Players::OnePlayer, Country::Usa) => [Ryu, Joe],
            (Players::OnePlayer, Country::England) => [Ryu, Birdie],
        }
    }

    pub(crate) fn mode(&self) -> GameMode {
        match self.players {
            Players::OnePlayer => GameMode::P1VsCpu,
            Players::Versus => GameMode::Versus,
        }
    }
}

/// The frame by which a machine powered on stands in the attract mode (it
/// joins at 794), with room to spare.
pub(crate) const READY_BY: u32 = 1200;
/// The frames a direct start's country screens and walk-in take to the
/// fight (about 525), with room to spare.
pub(crate) const FIGHT_BY: u32 = 1200;

/// Whether the booted machine stands in the attract mode with the random
/// state's task running: where a credit would start a game.
pub(crate) fn ready(game: &GameState, tasks: &[Option<Task>]) -> bool {
    matches!(tasks[1], Some(Task::Flow(_)))
        && matches!(tasks[RANDOM_SLOT], Some(Task::Random(Random::Pass | Random::Coins)))
        && game.system.mode == crate::scheduler::state::Mode::Attract
}

/// For the direct start's tests alone (behind the test-only `projection`
/// feature): what the comparison with a coin-and-Start path leaves out, and
/// the routes' opponents as the ROM lists them.
#[cfg(feature = "projection")]
pub mod proof {
    use super::Country;
    use crate::power_on::PowerOnSnapshot;
    use crate::read::TournamentFighter;
    use crate::tasks::Task;

    /// `s` with `like`'s values where the fight does not play from them:
    /// the frame counts, which nothing reads; where the sound queue's ring
    /// stands, as the two paths left it at the first fight frame, the words
    /// waiting in it kept in their order; the start screen's blink; in
    /// versus slot 3's count, which only a one-player game reads; and the
    /// countdowns of the select, the continue, the name entry and the
    /// ranking, each started anew before it is read. A countdown is left
    /// out only while neither game has started it since its `first`
    /// snapshot, the first fight frame's: its time and whether it has run
    /// out are as they were there. A run-out countdown still counts its
    /// passes, which nothing reads.
    pub fn without_leftovers(
        mut s: PowerOnSnapshot,
        like: &PowerOnSnapshot,
        first: [&PowerOnSnapshot; 2],
    ) -> PowerOnSnapshot {
        s.state.frame = like.state.frame;
        let (system, from) = (&mut s.game.system, &like.game.system);
        (system.frame_byte, system.frame_word) = (from.frame_byte, from.frame_word);
        // The ring turned by the places the two paths left it at the first
        // fight frame, so a sound one game sends and the other does not
        // still shows. A sent word is freed, so the words waiting are all it
        // holds.
        let (queue, ring) = (&mut system.sounds, crate::scheduler::state::SOUND_RING);
        let (own, theirs) = (first[0].game.system.sounds.read, first[1].game.system.sounds.read);
        let turn = (usize::from(theirs) + ring - usize::from(own)) % ring;
        queue.ring.rotate_right(turn);
        queue.read = ((usize::from(queue.read) + turn) % ring) as u8;
        queue.write = ((usize::from(queue.write) + turn) % ring) as u8;
        let (play, from) = (&mut s.game.play, &like.game.play);
        (play.blink_erase, play.blink_draw) = (from.blink_erase, from.blink_draw);
        let countdowns = |t: &crate::flow::timers::Timers| [t.continuation, t.name, t.ranking, t.select];
        let (own_first, like_first) = (countdowns(&first[0].game.timers), countdowns(&first[1].game.timers));
        let theirs = countdowns(&like.game.timers);
        let t = &mut s.game.timers;
        for (k, c) in [&mut t.continuation, &mut t.name, &mut t.ranking, &mut t.select].into_iter().enumerate() {
            let unstarted = |c: &crate::flow::timers::Countdown, then: &crate::flow::timers::Countdown| {
                (c.seconds, c.hundredths, c.done) == (then.seconds, then.hundredths, then.done)
            };
            if unstarted(c, &own_first[k]) && unstarted(&theirs[k], &like_first[k]) {
                *c = theirs[k];
            }
        }
        if s.game.play.mode == crate::flow::state::GameMode::Versus {
            if let (Some(Task::Watch { count }), Some(Task::Watch { count: from })) =
                (&mut s.scheduler.tasks[3], like.scheduler.tasks[3])
            {
                *count = from;
            }
        }
        s
    }

    /// The canonical hash of a snapshot's gameplay state.
    pub fn gameplay(s: &PowerOnSnapshot) -> u64 {
        let mut out = crate::canonical::CanonicalHasher::new();
        s.encode_gameplay(&mut out);
        out.finish()
    }

    /// The lines of two snapshots' game state that differ, for a failure's
    /// message.
    pub fn differences(a: &PowerOnSnapshot, b: &PowerOnSnapshot) -> Vec<String> {
        let (a, b) = (format!("{:#?}", a.game), format!("{:#?}", b.game));
        a.lines().zip(b.lines()).filter(|(x, y)| x != y).map(|(x, y)| format!("{x} | {y}")).collect()
    }

    /// The ten opponents of the country's route, in its order, as the read
    /// model names their move tables in `rom`.
    pub fn route_opponents(rom: &[u8], country: Country) -> Vec<Option<TournamentFighter>> {
        use crate::flow::layout::{ROUTE_CODE, ROUTE_STORE_POINTER};
        let long = |at: u32| crate::read::rom_long(rom, at).expect("in the ROM");
        let stores = long(ROUTE_CODE + 4 * u32::from(country.route()));
        let moves = long(stores + ROUTE_STORE_POINTER);
        (0..10).map(|k| TournamentFighter::of_moves(long(moves + 4 * k))).collect()
    }
}
