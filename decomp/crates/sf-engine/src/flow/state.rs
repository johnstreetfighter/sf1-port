//! What the game keeps of itself: the mode, the scene and the match, the
//! round's timers and tally, the view of the stage, the ranking and the
//! name entry; and where the original keeps each in work RAM, for `load`
//! and `project` alone (ADR-0006).

#[cfg(any(test, feature = "projection"))]
use super::timers::Countdown;
use super::timers::Timers;
use super::watch::WatchPlaces;
#[cfg(any(test, feature = "projection"))]
use super::watch::{Join, Prompt};
use crate::canonical::{canonical_enum, canonical_struct};
use crate::fighters::player::PlayerId;
use crate::inputs::state::Stick;
#[cfg(any(test, feature = "projection"))]
use crate::state::address::{JOIN_NEXT, PROMPT_NEXT};
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// Where the original keeps the state.
#[cfg(any(test, feature = "projection"))]
pub(crate) mod address {
    pub(crate) const TEXT_SOUND: u32 = 0xff868c;
    pub(crate) const TIMER_STARTS: u32 = 0xff8e16;
    pub(crate) const TIME_DIGITS: u32 = 0xff8e18;
    pub(crate) const TIME_FRAMES: u32 = 0xff8e1b;
    /// The four countdowns, 6 bytes each: the seconds' two digits, the
    /// hundredths' two, the passes to the next step, and 1 once it is over.
    pub(crate) const COUNTDOWNS: u32 = 0xff8e1e;
    pub(crate) const COUNTDOWN_SIZE: u32 = 6;
    pub(crate) const EVENT: u32 = 0xff8e36;
    pub(crate) const ROUND_WINNER: u32 = 0xff8e38;
    pub(crate) const TALLY_TIME: u32 = 0xff8e3c;
    pub(crate) const TALLY_VITALITY: u32 = 0xff8e40;
    pub(crate) const TALLY_BONUS: u32 = 0xff8e44;
    pub(crate) const METER_PART: u32 = 0xff8f0e;
    pub(crate) const METER_WAIT: u32 = 0xff8f0f;
    /// Three digits, after a byte unused.
    pub(crate) const POWER: u32 = 0xff8f11;
    pub(crate) const PUNCHER: u32 = 0xff8f14;
    pub(crate) const WON: u32 = 0xff8f18;
    pub(crate) const CURSOR_ROW: u32 = 0xff8e52;
    pub(crate) const CURSOR_COLUMN: u32 = 0xff8e53;
    pub(crate) const CHOSEN_CELL: u32 = 0xff8e54;
    pub(crate) const CHOSEN_TILE: u32 = 0xff8e56;
    pub(crate) const INITIAL_CELL: u32 = 0xff8e58;
    pub(crate) const NEXT_INITIAL: u32 = 0xff8e5a;
    pub(crate) const ENTRY_PLAYER: u32 = 0xff8e5e;
    pub(crate) const ENTRY_INPUT: u32 = 0xff8e62;
    pub(crate) const ENTRY_RANK: u32 = 0xff8e66;
    /// Three initials, and a byte the original clears with them.
    pub(crate) const INITIALS: u32 = 0xff8e6a;
    /// Ten entries, 16 bytes each: the text cells of the score and of the
    /// initials, the mark, the score's digits, the initials.
    pub(crate) const RANKING: u32 = 0xff8e6e;
    pub(crate) const RECORDED_AT: u32 = 0xff8f2a;
    pub(crate) const GAME_MODE: u32 = crate::fighter::GAME_MODE;
    pub(crate) const STAGE: u32 = 0xffc003;
    pub(crate) const FIGHT: u32 = 0xffc004;
    pub(crate) const ROUTE: u32 = 0xffc006;
    pub(crate) const SCENE: u32 = crate::fighter::SCENE_MODE;
    pub(crate) const MATCH_WINNER: u32 = 0xffc009;
    pub(crate) const ROUND: u32 = 0xffc00a;
    pub(crate) const SLOW_MOTION: u32 = 0xffc00b;
    pub(crate) const CAMERA: u32 = 0xffc00c;
    pub(crate) const DRIFT: u32 = 0xffc00e;
    pub(crate) const DRIFT_FRAMES: u32 = 0xffc010;
    pub(crate) const TOP_SCORE: u32 = 0xffc012;
    pub(crate) const BLINK_ERASE: u32 = 0xffc01a;
    pub(crate) const BLINK_DRAW: u32 = 0xffc01b;
    pub(crate) const OPPONENT_TABLES: u32 = 0xffc01c;
    pub(crate) const FG_SCROLL: u32 = 0xffc680;
    pub(crate) const BG_SCROLL: u32 = 0xffc682;
}
#[cfg(any(test, feature = "projection"))]
use address::*;

/// The bytes of a ranking entry, in the RAM and in the ROM's first table.
pub(crate) const RANK_SIZE: u32 = 16;

/// The digits of a score, one a byte.
pub(crate) type Score = [u8; 8];

/// The game being played.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Play {
    pub(crate) mode: GameMode,
    pub(crate) scene: Scene,
    /// The screen asked of slot 2. It stays after the screen is over.
    pub(crate) event: Event,
    /// The country fought in (0 to 4, and 5 past the last), the fight in it
    /// (0 or 1), and the country the player chose to start from.
    pub(crate) stage: u8,
    pub(crate) fight: u8,
    pub(crate) route: u8,
    /// The chosen route's tables of its opponents, in ROM.
    pub(crate) opponent_tables: [u32; OPPONENT_TABLE_COUNT],
    /// The round (0 to 2), and who won the last one and the match.
    pub(crate) round: u8,
    pub(crate) round_winner: Option<PlayerId>,
    pub(crate) match_winner: Option<PlayerId>,
    /// The fight runs in slow motion. 0xff and 0 are all the code writes
    /// (0x3ff30, 0x3ff42).
    pub(crate) slow_motion: bool,
    /// The sound of each letter the typewriter types; 0 for none.
    pub(crate) text_sound: u16,
    /// How far on the demo's recorded input is, in bytes.
    pub(crate) recorded_at: u16,
    /// The start screen's blinking line: the passes counted to its next
    /// erasing, and to its next drawing.
    pub(crate) blink_erase: u8,
    pub(crate) blink_draw: u8,
}

/// The tables of a route's opponents.
pub(crate) const OPPONENT_TABLE_COUNT: usize = 15;

canonical_struct!(Play, "Play.v1", {
    mode, scene, event, stage, fight, route, opponent_tables, round,
    round_winner, match_winner, slow_motion, text_sound, recorded_at,
    blink_erase, blink_draw,
});

impl Play {
    /// The last round's winner, once a round is won.
    pub(crate) fn last_winner(&self) -> PlayerId {
        self.round_winner.expect("a round won")
    }

    /// The structure of the round's winner; 0 before the first round is won.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn round_winner_structure(&self) -> u32 {
        self.round_winner.map_or(0, PlayerId::structure)
    }
}

/// Who plays the game. The original's byte is 0 while no game is on, 1, 2
/// or 4: all its code writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum GameMode {
    #[default]
    NoGame,
    Versus,
    P1VsCpu,
    P2VsCpu,
}

canonical_enum!(GameMode, "GameMode.v1";
    NoGame => 0, Versus => 1, P1VsCpu => 2, P2VsCpu => 3,
);

impl GameMode {
    #[cfg(any(test, feature = "projection"))]
    fn load(byte: u8) -> Self {
        match byte {
            1 => GameMode::Versus,
            2 => GameMode::P1VsCpu,
            4 => GameMode::P2VsCpu,
            _ => GameMode::NoGame,
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn byte(self) -> u8 {
        match self {
            GameMode::NoGame => 0,
            GameMode::Versus => 1,
            GameMode::P1VsCpu => 2,
            GameMode::P2VsCpu => 4,
        }
    }

    /// Whether one player plays against the CPU.
    pub(crate) fn one_player(self) -> bool {
        matches!(self, GameMode::P1VsCpu | GameMode::P2VsCpu)
    }
}

/// The match's winner as the original has it.
#[cfg(any(test, feature = "projection"))]
fn match_winner(byte: u8) -> Option<PlayerId> {
    match byte {
        1 => Some(PlayerId::P1),
        2 => Some(PlayerId::P2),
        4 => Some(PlayerId::Cpu),
        _ => None,
    }
}

#[cfg(any(test, feature = "projection"))]
fn match_byte(winner: PlayerId) -> u8 {
    match winner {
        PlayerId::P1 => 1,
        PlayerId::P2 => 2,
        PlayerId::Cpu => 4,
    }
}

/// What the game shows, and whether slot 2 is showing a screen over it.
///
/// The original has a byte of flags. Its code writes one of [`SceneKind`]'s
/// values whole, which ends the wait for a screen too, sets the fight's bit
/// in a bonus stage, and sets and clears the screen's bit by itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Scene {
    pub(crate) kind: SceneKind,
    /// The screen [`Play::event`] is asked for, and not yet over (0x20).
    pub(crate) event: bool,
}

canonical_struct!(Scene, "Scene.v1", { kind, event });

/// What the game shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SceneKind {
    /// Between the scenes below.
    #[default]
    None,
    /// Only P2's buttons count: the name entry after P2's loss.
    P2Alone,
    /// Only P1's buttons count: the name entry after P1's loss, and the
    /// country select, whoever plays.
    P1Alone,
    Continue,
    /// A second player joins the fight.
    Join,
    /// A bonus stage before its time runs, and while it does.
    Bonus,
    BonusFight,
    /// The round's fight runs.
    Fight,
}

canonical_enum!(SceneKind, "SceneKind.v1";
    None => 0, P2Alone => 1, P1Alone => 2, Continue => 3, Join => 4,
    Bonus => 5, BonusFight => 6, Fight => 7,
);

impl Scene {
    pub(crate) const NONE: Scene = Scene::of(SceneKind::None);
    pub(crate) const P2_ALONE: Scene = Scene::of(SceneKind::P2Alone);
    pub(crate) const P1_ALONE: Scene = Scene::of(SceneKind::P1Alone);
    pub(crate) const CONTINUE: Scene = Scene::of(SceneKind::Continue);
    pub(crate) const JOIN: Scene = Scene::of(SceneKind::Join);
    pub(crate) const BONUS: Scene = Scene::of(SceneKind::Bonus);
    pub(crate) const BONUS_FIGHT: Scene = Scene::of(SceneKind::BonusFight);
    pub(crate) const FIGHT: Scene = Scene::of(SceneKind::Fight);

    #[cfg(any(test, feature = "projection"))]
    const EVENT_BIT: u8 = 0x20;

    const fn of(kind: SceneKind) -> Scene {
        Scene { kind, event: false }
    }

    /// Whether a fight runs: a round's, or a bonus stage's while its time
    /// does (the scene's top bit).
    pub(crate) fn fights(self) -> bool {
        matches!(self.kind, SceneKind::Fight | SceneKind::BonusFight)
    }

    #[cfg(any(test, feature = "projection"))]
    fn load(byte: u8) -> Self {
        let kind = match byte & !Self::EVENT_BIT {
            0x01 => SceneKind::P2Alone,
            0x02 => SceneKind::P1Alone,
            0x08 => SceneKind::Continue,
            0x10 => SceneKind::Join,
            0x40 => SceneKind::Bonus,
            0xc0 => SceneKind::BonusFight,
            0x80 => SceneKind::Fight,
            _ => SceneKind::None,
        };
        let event = byte & Self::EVENT_BIT != 0;
        Scene { kind, event }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn byte(self) -> u8 {
        let kind = match self.kind {
            SceneKind::None => 0,
            SceneKind::P2Alone => 0x01,
            SceneKind::P1Alone => 0x02,
            SceneKind::Continue => 0x08,
            SceneKind::Join => 0x10,
            SceneKind::Bonus => 0x40,
            SceneKind::BonusFight => 0xc0,
            SceneKind::Fight => 0x80,
        };
        kind | if self.event { Self::EVENT_BIT } else { 0 }
    }
}

/// The screens slot 2 shows, by the numbers it is asked with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Event {
    #[default]
    None,
    Country,
    /// The country without the map before it. Nothing asks for it.
    #[cfg_attr(not(any(test, feature = "projection")), allow(dead_code))]
    CountryAlone,
    Opponent,
    Announce,
    Wipe,
    RoundResult,
    Draw,
    /// Not a screen: the fight slowed down after a projectile's hit.
    SlowMotion,
    GameOver,
    MatchResult,
}

canonical_enum!(Event, "Event.v1";
    None => 0, Country => 2, CountryAlone => 3, Opponent => 4, Announce => 5,
    Wipe => 6, RoundResult => 7, Draw => 8, SlowMotion => 9, GameOver => 10,
    MatchResult => 11,
);

impl Event {
    #[cfg(any(test, feature = "projection"))]
    const ALL: [Event; 11] = [
        Event::None,
        Event::Country,
        Event::CountryAlone,
        Event::Opponent,
        Event::Announce,
        Event::Wipe,
        Event::RoundResult,
        Event::Draw,
        Event::SlowMotion,
        Event::GameOver,
        Event::MatchResult,
    ];

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(byte: u8) -> Self {
        let event = Self::ALL.into_iter().find(|event| event.byte() == byte);
        event.unwrap_or_default()
    }

    #[cfg(any(test, feature = "projection"))]
    fn byte(self) -> u8 {
        match self {
            Event::None => 0,
            Event::Country => 2,
            Event::CountryAlone => 3,
            Event::Opponent => 4,
            Event::Announce => 5,
            Event::Wipe => 6,
            Event::RoundResult => 7,
            Event::Draw => 8,
            Event::SlowMotion => 9,
            Event::GameOver => 10,
            Event::MatchResult => 11,
        }
    }
}

/// Where the stage stands behind the fighters.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct View {
    /// The two scrolls as last written: their registers can only be written.
    pub(crate) fg_scroll: u16,
    pub(crate) bg_scroll: u16,
    /// How far along the stage the camera is (0 to 0x180).
    pub(crate) camera: u16,
    /// The background's drift: how far it has gone, and the frames since
    /// its last step.
    pub(crate) drift: u16,
    pub(crate) drift_frames: u8,
}

canonical_struct!(View, "View.v1", { fg_scroll, bg_scroll, camera, drift, drift_frames });

/// The tally after a round, digits all: the TIME left when it ended, the
/// winner's vitality in points, and the points both have made.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    pub(crate) time: [u8; 3],
    pub(crate) vitality: [u8; 4],
    pub(crate) bonus: [u8; 5],
}

canonical_struct!(Tally, "Tally.v1", { time, vitality, bonus });

/// The bonus stages, of which each uses its own part and both the points.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Bonus {
    /// The part of the power meter it is in (0 to 2, the last the highest
    /// power), and the frames to its next level.
    pub(crate) meter_part: u8,
    pub(crate) meter_wait: u8,
    /// The power's digits, which only spin until the punch.
    pub(crate) power: [u8; 3],
    /// Who punches. None before the first timing stage.
    pub(crate) puncher: Option<PlayerId>,
    /// The points won in the stage.
    pub(crate) won: Score,
}

canonical_struct!(Bonus, "Bonus.v1", { meter_part, meter_wait, power, puncher, won });

impl Bonus {
    /// The last digits of the points, which are the ones shown.
    pub(crate) fn won_shown(&self) -> &[u8] {
        &self.won[4..]
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        Bonus {
            meter_part: image::byte(work, METER_PART),
            meter_wait: image::byte(work, METER_WAIT),
            power: image::bytes(work, POWER),
            puncher: PlayerId::of_structure(image::long(work, PUNCHER)),
            won: image::bytes(work, WON),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        let puncher = self.puncher.map_or(0, PlayerId::structure);
        image::set(work, METER_PART, &[self.meter_part, self.meter_wait, 0]);
        image::set(work, POWER, &self.power);
        image::set(work, PUNCHER, &puncher.to_be_bytes());
        image::set(work, WON, &self.won);
    }

    /// Whether this is what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        (METER_PART..WON + 8).contains(&address)
    }
}

/// The entries of the ranking.
pub(crate) const RANKS: usize = 10;
pub(crate) const INITIAL_COUNT: usize = 3;

/// The best scores, and who is entering a name for one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Ranking {
    pub(crate) top_score: Score,
    pub(crate) entries: [RankEntry; RANKS],
    pub(crate) name_entry: NameEntry,
}

canonical_struct!(Ranking, "Ranking.v1", { top_score, entries, name_entry });

/// An entry of the ranking.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct RankEntry {
    /// The text cells its score and its initials are drawn in.
    pub(crate) score_cell: u16,
    pub(crate) initials_cell: u16,
    /// It has just been made, and blinks. 0xff and 0 are all the code
    /// writes.
    pub(crate) new: bool,
    pub(crate) score: Score,
    /// The letters' codes.
    pub(crate) initials: [u8; INITIAL_COUNT],
}

canonical_struct!(RankEntry, "RankEntry.v1", {
    score_cell, initials_cell, new, score, initials,
});

impl RankEntry {
    /// The entry in the 16 bytes the original has for it, in ROM or RAM.
    pub(crate) fn from_bytes(bytes: [u8; RANK_SIZE as usize]) -> Self {
        let word = |at: usize| u16::from_be_bytes([bytes[at], bytes[at + 1]]);
        RankEntry {
            score_cell: word(0),
            initials_cell: word(2),
            new: bytes[4] == Self::NEW,
            score: std::array::from_fn(|k| bytes[5 + k]),
            initials: std::array::from_fn(|k| bytes[13 + k]),
        }
    }

    /// The mark of a new entry.
    const NEW: u8 = 0xff;
}

/// The name entry. What it holds stays until the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NameEntry {
    /// The cursor in the letters' grid.
    pub(crate) row: u8,
    pub(crate) column: u8,
    /// The text cell a chosen letter was blanked in, and what it held.
    pub(crate) chosen_cell: u16,
    pub(crate) chosen_tile: u16,
    /// Who enters a name, the address of their input byte, and the ranking
    /// entry earned. None before the first name entry.
    pub(crate) player: Option<PlayerId>,
    pub(crate) input: Option<Stick>,
    pub(crate) rank: Option<u8>,
    /// The initials (letters' codes), and how many are entered. The
    /// original keeps the next one's address and text cell instead, and
    /// steps the two together (0x42976 and 0x42990, 0x429b2 and 0x429ca).
    pub(crate) initials: [u8; INITIAL_COUNT],
    pub(crate) entered: Option<u8>,
}

canonical_struct!(NameEntry, "NameEntry.v1", {
    row, column, chosen_cell, chosen_tile, player, input, rank, initials, entered,
});

/// The first initial's text cell.
pub(crate) const INITIALS_CELL: u16 = 0x0444;

impl Play {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let byte = |a| image::byte(work, a);
        Play {
            mode: GameMode::load(byte(GAME_MODE)),
            scene: Scene::load(byte(SCENE)),
            event: Event::load(byte(EVENT)),
            stage: byte(STAGE),
            fight: byte(FIGHT),
            route: byte(ROUTE),
            opponent_tables: std::array::from_fn(|k| {
                image::long(work, OPPONENT_TABLES + 4 * k as u32)
            }),
            round: byte(ROUND),
            round_winner: PlayerId::of_structure(image::long(work, ROUND_WINNER)),
            match_winner: match_winner(byte(MATCH_WINNER)),
            slow_motion: byte(SLOW_MOTION) != 0,
            text_sound: image::word(work, TEXT_SOUND),
            recorded_at: image::word(work, RECORDED_AT),
            blink_erase: byte(BLINK_ERASE),
            blink_draw: byte(BLINK_DRAW),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        for (address, byte) in [
            (GAME_MODE, self.mode.byte()),
            (SCENE, self.scene.byte()),
            (EVENT, self.event.byte()),
            (STAGE, self.stage),
            (FIGHT, self.fight),
            (ROUTE, self.route),
            (ROUND, self.round),
            (MATCH_WINNER, self.match_winner.map_or(0, match_byte)),
            (SLOW_MOTION, if self.slow_motion { 0xff } else { 0 }),
            (BLINK_ERASE, self.blink_erase),
            (BLINK_DRAW, self.blink_draw),
        ] {
            image::set(work, address, &[byte]);
        }
        for (address, table) in (OPPONENT_TABLES..).step_by(4).zip(self.opponent_tables) {
            image::set(work, address, &table.to_be_bytes());
        }
        let winner = self.round_winner_structure();
        image::set(work, ROUND_WINNER, &winner.to_be_bytes());
        image::set(work, TEXT_SOUND, &self.text_sound.to_be_bytes());
        image::set(work, RECORDED_AT, &self.recorded_at.to_be_bytes());
    }

    /// Whether this state is what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        const TABLES_END: u32 = OPPONENT_TABLES + 4 * OPPONENT_TABLE_COUNT as u32;
        matches!(
            address,
            GAME_MODE..=FIGHT
                | ROUTE
                | SCENE..=SLOW_MOTION
                | EVENT
                | ROUND_WINNER..=0xff8e3b
                | TEXT_SOUND..=0xff868d
                | RECORDED_AT..=0xff8f2b
                | BLINK_ERASE..TABLES_END
        )
    }
}

impl View {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let word = |a| image::word(work, a);
        View {
            fg_scroll: word(FG_SCROLL),
            bg_scroll: word(BG_SCROLL),
            camera: word(CAMERA),
            drift: word(DRIFT),
            drift_frames: image::byte(work, DRIFT_FRAMES),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        for (address, word) in [
            (FG_SCROLL, self.fg_scroll),
            (BG_SCROLL, self.bg_scroll),
            (CAMERA, self.camera),
            (DRIFT, self.drift),
        ] {
            image::set(work, address, &word.to_be_bytes());
        }
        image::set(work, DRIFT_FRAMES, &[self.drift_frames]);
    }

    /// Whether this state is what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        matches!(address, CAMERA..=DRIFT_FRAMES | FG_SCROLL..=0xffc683)
    }
}

impl Timers {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let countdown = |k: u32| {
            let at = COUNTDOWNS + COUNTDOWN_SIZE * k;
            Countdown {
                seconds: image::bytes(work, at),
                hundredths: image::bytes(work, at + 2),
                passes: image::byte(work, at + 4),
                done: image::byte(work, at + 5) != 0,
            }
        };
        Timers {
            starts: image::byte(work, TIMER_STARTS),
            time: image::bytes(work, TIME_DIGITS),
            time_frames: image::byte(work, TIME_FRAMES),
            continuation: countdown(0),
            name: countdown(1),
            ranking: countdown(2),
            select: countdown(3),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        image::set(work, TIMER_STARTS, &[self.starts]);
        image::set(work, TIME_DIGITS, &self.time);
        image::set(work, TIME_FRAMES, &[self.time_frames]);
        let countdowns = [self.continuation, self.name, self.ranking, self.select];
        for (at, countdown) in (COUNTDOWNS..)
            .step_by(COUNTDOWN_SIZE as usize)
            .zip(countdowns)
        {
            image::set(work, at, &countdown.seconds);
            image::set(work, at + 2, &countdown.hundredths);
            image::set(work, at + 4, &[countdown.passes, countdown.done as u8]);
        }
    }

    /// Whether these timers are what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        const COUNTDOWNS_END: u32 = COUNTDOWNS + 4 * COUNTDOWN_SIZE;
        matches!(
            address,
            TIMER_STARTS | TIME_DIGITS..=TIME_FRAMES | COUNTDOWNS..COUNTDOWNS_END
        )
    }
}

impl Tally {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        Tally {
            time: image::bytes(work, TALLY_TIME),
            vitality: image::bytes(work, TALLY_VITALITY),
            bonus: image::bytes(work, TALLY_BONUS),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        image::set(work, TALLY_TIME, &self.time);
        image::set(work, TALLY_VITALITY, &self.vitality);
        image::set(work, TALLY_BONUS, &self.bonus);
    }

    /// Whether this tally is what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        matches!(address, TALLY_TIME..=0xff8e3e | TALLY_VITALITY..=0xff8e48)
    }
}

impl Ranking {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let rank = image::long(work, ENTRY_RANK).wrapping_sub(RANKING);
        let entered = image::long(work, NEXT_INITIAL).wrapping_sub(INITIALS);
        Ranking {
            top_score: image::bytes(work, TOP_SCORE),
            entries: std::array::from_fn(|k| {
                RankEntry::from_bytes(image::bytes(work, RANKING + RANK_SIZE * k as u32))
            }),
            name_entry: NameEntry {
                row: image::byte(work, CURSOR_ROW),
                column: image::byte(work, CURSOR_COLUMN),
                chosen_cell: image::word(work, CHOSEN_CELL),
                chosen_tile: image::word(work, CHOSEN_TILE),
                player: PlayerId::of_structure(image::long(work, ENTRY_PLAYER)),
                input: Stick::of_address(image::long(work, ENTRY_INPUT)),
                rank: (rank < RANK_SIZE * RANKS as u32).then_some((rank / RANK_SIZE) as u8),
                initials: image::bytes(work, INITIALS),
                entered: (entered <= INITIAL_COUNT as u32).then_some(entered as u8),
            },
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        let mut set = |a, bytes: &[u8]| image::set(work, a, bytes);
        set(TOP_SCORE, &self.top_score);
        for (at, entry) in (RANKING..).step_by(RANK_SIZE as usize).zip(&self.entries) {
            set(at, &entry.score_cell.to_be_bytes());
            set(at + 2, &entry.initials_cell.to_be_bytes());
            set(at + 4, &[if entry.new { RankEntry::NEW } else { 0 }]);
            set(at + 5, &entry.score);
            set(at + 13, &entry.initials);
        }
        let name = &self.name_entry;
        set(CURSOR_ROW, &[name.row, name.column]);
        set(CHOSEN_CELL, &name.chosen_cell.to_be_bytes());
        set(CHOSEN_TILE, &name.chosen_tile.to_be_bytes());
        let cell = name.entered.map_or(0, |n| INITIALS_CELL + 2 * u16::from(n));
        set(INITIAL_CELL, &cell.to_be_bytes());
        let next = name.entered.map_or(0, |n| INITIALS + u32::from(n));
        set(NEXT_INITIAL, &next.to_be_bytes());
        let player = name.player.map_or(0, PlayerId::structure);
        set(ENTRY_PLAYER, &player.to_be_bytes());
        let input = name.input.map_or(0, Stick::address);
        set(ENTRY_INPUT, &input.to_be_bytes());
        set(ENTRY_RANK, &self.earned_address().to_be_bytes());
        let [one, two, three] = name.initials;
        set(INITIALS, &[one, two, three, 0]);
    }

    /// Where the original has the ranking entry earned.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn earned_address(&self) -> u32 {
        let rank = self.name_entry.rank;
        rank.map_or(0, |rank| RANKING + RANK_SIZE * u32::from(rank))
    }

    /// Whether this state is what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        const RANKING_END: u32 = RANKING + RANK_SIZE * RANKS as u32;
        matches!(address, CURSOR_ROW..RANKING_END | TOP_SCORE..=0xffc019)
    }
}

impl WatchPlaces {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let prompt = image::long(work, PROMPT_NEXT);
        let join = image::long(work, JOIN_NEXT);
        WatchPlaces {
            prompt: Prompt::ALL.into_iter().find(|&p| p as u32 == prompt),
            join: Join::ALL.into_iter().find(|&j| j as u32 == join),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        let prompt = self.prompt.map_or(0, |p| p as u32);
        let join = self.join.map_or(0, |j| j as u32);
        image::set(work, PROMPT_NEXT, &prompt.to_be_bytes());
        image::set(work, JOIN_NEXT, &join.to_be_bytes());
    }

    /// Whether the places are what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        (PROMPT_NEXT..JOIN_NEXT + 4).contains(&address)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighter::WORK_BASE;

    fn owned(address: u32) -> bool {
        Play::owns(address)
            || View::owns(address)
            || Timers::owns(address)
            || Tally::owns(address)
            || Ranking::owns(address)
    }

    #[test]
    fn the_state_goes_back_to_the_bytes_it_came_from() {
        // Every byte different from its neighbours', but those with a fixed
        // set of values.
        let mut work: Vec<u8> = (0..0x6000u32).map(|i| (i * 7 + i / 256) as u8).collect();
        let mut set = |a, bytes: &[u8]| image::set(&mut work, a, bytes);
        set(GAME_MODE, &[4]);
        set(SCENE, &[0xe0]);
        set(EVENT, &[9]);
        set(MATCH_WINNER, &[4]);
        set(SLOW_MOTION, &[0xff]);
        set(ROUND_WINNER, &PlayerId::P2.structure().to_be_bytes());
        for k in 0..4 {
            set(COUNTDOWNS + COUNTDOWN_SIZE * k + 5, &[(k % 2) as u8]);
        }
        for k in 0..RANKS as u32 {
            let mark = if k == 3 { 0xff } else { 0 };
            set(RANKING + RANK_SIZE * k + 4, &[mark]);
        }
        set(INITIAL_CELL, &(INITIALS_CELL + 4).to_be_bytes());
        set(NEXT_INITIAL, &(INITIALS + 2).to_be_bytes());
        set(INITIALS + 3, &[0]);
        set(ENTRY_PLAYER, &PlayerId::P1.structure().to_be_bytes());
        set(ENTRY_INPUT, &Stick::P1.address().to_be_bytes());
        set(ENTRY_RANK, &(RANKING + 3 * RANK_SIZE).to_be_bytes());

        let mut back: Vec<u8> = work.iter().map(|b| !b).collect();
        Play::load(&work).project(&mut back);
        View::load(&work).project(&mut back);
        Timers::load(&work).project(&mut back);
        Tally::load(&work).project(&mut back);
        Ranking::load(&work).project(&mut back);
        for (at, (was, is)) in work.iter().zip(&back).enumerate() {
            let address = WORK_BASE + at as u32;
            // What the types don't own they leave alone.
            let expected = if owned(address) { *was } else { !was };
            assert_eq!(*is, expected, "{address:#x}");
        }
    }

    #[test]
    fn every_scene_the_program_makes_comes_back() {
        for kind in [0, 0x01, 0x02, 0x08, 0x10, 0x40, 0x80, 0xc0] {
            for byte in [kind, kind | 0x20] {
                assert_eq!(Scene::load(byte).byte(), byte);
            }
        }
    }
}
