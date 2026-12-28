//! The ROM tables and texts the game flow reads, and what it knows of the
//! players and the fighters. Its own state is in [`super::state`].

use super::state::GameMode;
use crate::fighters::player::PlayerId;

// ---- the game -----------------------------------------------------------------

/// The countries, and the fights in each.
pub(crate) const STAGES: u8 = 5;
pub(crate) const FIGHTS_PER_STAGE: u8 = 2;
/// The orders the opponents come in (the game's `route`): one for each
/// country a game can start in.
pub(crate) const ROUTES: u32 = 4;
/// The rounds of a match, and the wins it takes.
pub(crate) const ROUNDS: u8 = 3;
pub(crate) const WINS: u8 = 2;

// ---- players and fighters -------------------------------------------------------

/// How many of a score's eight digits a comparison reads: the last one is
/// always 0.
pub(crate) const SCORE_COMPARED: u32 = 7;
/// A full health bar.
pub(crate) const FULL_QUARTERS: u8 = 4;
pub(crate) const FULL_CELLS: u8 = 0xb;

/// The state of a fighter who is down for good.

/// The players of a game mode, the left one first.
pub(crate) fn players(mode: GameMode) -> [PlayerId; 2] {
    match mode {
        GameMode::P1VsCpu => [PlayerId::P1, PlayerId::Cpu],
        GameMode::P2VsCpu => [PlayerId::P2, PlayerId::Cpu],
        _ => [PlayerId::P1, PlayerId::P2],
    }
}

/// The players in the fight: the mode's two, or all three when a line-up
/// seats a third (ADR-0043).
pub(crate) fn in_fight(game: &crate::state::GameState) -> &'static [PlayerId] {
    if game.lineup.is_some() {
        return &PlayerId::ALL;
    }
    match game.play.mode {
        GameMode::P1VsCpu => &[PlayerId::P1, PlayerId::Cpu],
        GameMode::P2VsCpu => &[PlayerId::P2, PlayerId::Cpu],
        _ => &[PlayerId::P1, PlayerId::P2],
    }
}

// ---- the other slots' tasks -------------------------------------------------------

/// Slot 2's screens between the fights, and slot 3's watch.
pub(crate) const SCREEN_SLOT: u8 = 2;
pub(crate) const SCREEN_ENTRY: u32 = 0x3f7b0;
pub(crate) const WATCH_SLOT: u8 = 3;
pub(crate) const WATCH_ENTRY: u32 = 0x3f374;

// ---- ROM tables -------------------------------------------------------------------

/// The attract mode's title: ten positions (the foreground's and the
/// background's scroll, the frames, a sound), then three texts (a block,
/// the frames, a sound), 8 bytes each.
pub(crate) const TITLE_SCROLL: u32 = 0x3cde0;
pub(crate) const TITLE_SCROLLS: u16 = 10;
pub(crate) const TITLE_TEXTS: u32 = 0x3cdc8;
pub(crate) const TITLE_TEXT_COUNT: u16 = 3;
/// The start screen's five text blocks: with one credit, with more.
pub(crate) const START_TEXTS_1P: u32 = 0x3e024;
pub(crate) const START_TEXTS_2P: u32 = 0x3e038;
pub(crate) const START_TEXT_COUNT: u32 = 5;
/// The four-country select: the country in each corner, and each
/// country's marker (a text block).
pub(crate) const CORNER_COUNTRIES: u32 = 0x3e2ea;
pub(crate) const COUNTRY_MARKERS: u32 = 0x3e316;
/// Per route, the code that stores the opponents' tables. Each store is 8
/// bytes, the pointer 2 bytes in.
pub(crate) const ROUTE_CODE: u32 = 0x3e38a;
pub(crate) const ROUTE_STORE_BYTES: u32 = 8;
pub(crate) const ROUTE_STORE_POINTER: u32 = 2;
/// Per route, the stages' music: a word for each fight.
pub(crate) const STAGE_MUSIC: u32 = 0x42358;
/// The game over's effects, 8 bytes each: a template, the frames to the
/// next (a word), and the layers it switches off (a word).
pub(crate) const GAME_OVER_EFFECTS: u32 = 0x3f278;
/// The TIME settings, 4 bytes each: three digits and a 0.
pub(crate) const TIME_SETTINGS: u32 = 0x3f544;
/// The continue's big digits: 2 x 2 tiles each, a long a row.
pub(crate) const BIG_DIGITS: u32 = 0x15ab4;
/// The name entry's letters (3 rows of 10), its cursor's effect, and the
/// stream the cursor loops in.
pub(crate) const LETTERS: u32 = 0x14638;
pub(crate) const CURSOR_EFFECT: u32 = 0x1845c;
pub(crate) const CURSOR_LOOP: u32 = 0x18ee4;
/// The cursor's steps by the stick's direction, 4 bytes each: the y and x
/// it moves by, then the rows and columns.
pub(crate) const CURSOR_STEPS: u32 = 0x4280a;

/// Counts the original holds in its instructions. The engine reads these
/// from there, so that a changed ROM changes them: the scenario tests'
/// negative controls patch them. They are the ranking timer's first
/// frames, and the timer the continue starts.
pub(crate) const RANKING_TIMER_FRAMES: u32 = 0x3f6fb;
pub(crate) const CONTINUE_TIMER_START: u32 = 0x3f073;

/// The palettes the screens load, and where in the palette RAM.
pub(crate) const FG_PALETTE: u16 = 0x200;
pub(crate) const BG_PALETTE: u16 = 0;
pub(crate) const TITLE_FG_COLOURS: u32 = 0x1a268;
pub(crate) const TITLE_BG_COLOURS: u32 = 0x1ae68;
pub(crate) const RANKING_COLOURS: u32 = 0x1b868;
pub(crate) const SELECT_COLOURS: u32 = 0x1a468;
pub(crate) const SELECT4_COLOURS: u32 = 0x1a668;
pub(crate) const NAME_COLOURS: u32 = 0x1ac68;

// ---- texts ------------------------------------------------------------------------

/// The text blocks, by what they say or show.
pub(crate) mod text {
    pub(crate) const LOGO: u32 = 0x14afc;
    pub(crate) const COPYRIGHT: u32 = 0x14e9c;
    pub(crate) const INSERT_COIN: u32 = 0x1457a;
    pub(crate) const ONE_PLAYER: u32 = 0x14e2a;
    pub(crate) const ONE_OR_TWO_PLAYERS: u32 = 0x14e4e;
    /// The country select: its map, its two headings (2 x 2 tiles a
    /// letter), the two countries' names and their markers.
    pub(crate) const SELECT_MAP: u32 = 0x15d42;
    pub(crate) const SELECT_HEADING: u32 = 0x15d1e;
    pub(crate) const SELECT_OLD_HEADING: u32 = 0x15cda;
    pub(crate) const JAPAN: u32 = 0x15cb6;
    pub(crate) const USA: u32 = 0x15cc6;
    pub(crate) const JAPAN_MARKER: u32 = 0x15c9a;
    pub(crate) const USA_MARKER: u32 = 0x15ca8;
    /// The round's HUD: the two sides' empty round markers, and the labels
    /// over the scores.
    pub(crate) const LEFT_MARKERS: u32 = 0x14ef0;
    pub(crate) const RIGHT_MARKERS: u32 = 0x14f06;
    pub(crate) const P1_LABEL: u32 = 0x14ed2;
    pub(crate) const TOP_LABEL: u32 = 0x14edc;
    pub(crate) const P2_LABEL: u32 = 0x14ee6;
    pub(crate) const TIME: u32 = 0x14f1c;
    pub(crate) const FIGHT: u32 = 0x14f44;
    pub(crate) const DOUBLE_KO: u32 = 0x14f56;
    pub(crate) const TIME_OVER: u32 = 0x14f74;
    pub(crate) const CHALLENGER: u32 = 0x15ba2;
    pub(crate) const CHALLENGER_COMES: u32 = 0x15c30;
    pub(crate) const CONTINUE: u32 = 0x15b04;
    pub(crate) const RANKING: u32 = 0x14682;
    pub(crate) const NAME: u32 = 0x14656;
    pub(crate) const NAME_TIME: u32 = 0x1466e;
}
/// The name plates: seven letters each, not text blocks.
pub(crate) const PLAYER_1: u32 = 0x14f2c;
pub(crate) const PLAYER_2: u32 = 0x14f34;
pub(crate) const ENEMY: u32 = 0x14f3c;
pub(crate) const NAME_LETTERS: u32 = 7;

/// The sound commands the game flow sends.
pub(crate) mod sound {
    pub(crate) const STOP: u16 = 0x3f;
    pub(crate) const RESET: u16 = 0x80;
    pub(crate) const SELECT: u16 = 0x34;
    pub(crate) const MATCH_WON: u16 = 0x37;
    pub(crate) const NAME_ENTRY: u16 = 0x38;
    pub(crate) const RANKING: u16 = 0x39;
    pub(crate) const CONTINUE: u16 = 0x3c;
    pub(crate) const CHALLENGER: u16 = 0x3e;
    pub(crate) const LETTER: u16 = 0x1b;
    /// The voice: FIGHT!, GAME OVER, TIME OVER.
    pub(crate) const FIGHT: u16 = 0x94;
    pub(crate) const GAME_OVER: u16 = 0x95;
    pub(crate) const TIME_OVER: u16 = 0x96;
}

/// The text layer, and its blank tile.
pub(crate) const TEXT_LAYER: u32 = 0x800000;
pub(crate) const BLANK: u16 = 0x003c;

/// The layers a screen switches, bits of the graphics control.
pub(crate) const TEXT: u8 = 0x08;
pub(crate) const BACKGROUND: u8 = 0x20;
pub(crate) const FOREGROUND: u8 = 0x40;
pub(crate) const SPRITES: u8 = 0x80;
