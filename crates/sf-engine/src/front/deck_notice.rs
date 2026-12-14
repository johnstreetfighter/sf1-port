//! The Steam Deck notice (ticket #357). Steam's Desktop action set turns
//! the Deck's built-in controls into keys, so the menus move but a fight
//! gets no moves. The game cannot switch Steam's action set itself, so it
//! says how: a box at the foot of the title screen, the menus and the
//! fight's pause screen, in the ROM font inside the gold frame, while the
//! host reports the Desktop set ([`DeckNotice::DesktopMode`]). With
//! `SteamDeck=1` the same advice shows once on the title screen at the
//! first launch ([`DeckNotice::FirstLaunchTip`]).

use sf_video::compositor::{ink, RomFont};
use sf_video::render::Frame;

use super::draw::boxed;

/// The box: the screen's width but a cell each side, five rows tall. On the
/// title screen it takes the screen's last five rows, under the logo; on
/// the menus and the pause screen its first five, over the logo or the
/// fight's gauges, so it never hides a row the cursor can reach.
pub const BOX_COL: usize = 1;
pub const BOX_COLS: usize = 46;
pub const BOX_ROWS: usize = 5;
pub const BOX_ROW_TITLE: usize = 23;
pub const BOX_ROW_MENUS: usize = 0;

/// Which box is up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckNotice {
    /// The host sees Steam's Desktop action set driving the controls.
    DesktopMode,
    /// The first launch on a Steam Deck, before anything is known.
    FirstLaunchTip,
}

impl DeckNotice {
    /// The box's three lines.
    pub const fn lines(self) -> [&'static str; 3] {
        match self {
            DeckNotice::DesktopMode => [
                "STEAM DECK: CONTROLS ARE IN DESKTOP MODE.",
                "PRESS THE STEAM BUTTON, OPEN CONTROLLER",
                "SETTINGS AND CHOOSE THE GAMEPAD ACTION SET.",
            ],
            DeckNotice::FirstLaunchTip => [
                "STEAM DECK: IF A FIGHT IGNORES THE CONTROLS,",
                "PRESS THE STEAM BUTTON, OPEN CONTROLLER",
                "SETTINGS AND CHOOSE THE GAMEPAD ACTION SET.",
            ],
        }
    }
}

/// Where the session is on a frame, as far as the box cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// The attract's title screen.
    Title,
    /// The rest of the attract.
    Attract,
    /// Any front-end screen.
    Menu,
    /// The fight's pause screen.
    Pause,
    /// A fight being fought, or its other boxes.
    Fight,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tip {
    /// Not on a Deck, or shown at an earlier launch.
    #[default]
    Off,
    /// To show at the next title screen.
    Waiting,
    /// Up on the title screen, until the player leaves the attract.
    Showing,
    /// Shown this launch.
    Done,
}

/// The box's state across frames.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeckState {
    desktop: bool,
    tip: Tip,
    shown: Option<DeckNotice>,
    /// The box's top row on the last frame.
    row: usize,
}

impl DeckState {
    pub(crate) fn set_desktop(&mut self, on: bool) {
        self.desktop = on;
    }

    /// `deck`: `SteamDeck=1`; `already_shown`: the settings' flag.
    pub(crate) fn set_steam_deck(&mut self, deck: bool, already_shown: bool) {
        self.tip = if deck && !already_shown { Tip::Waiting } else { Tip::Off };
    }

    /// One frame at `place`. Returns true on the frame the tip first shows,
    /// when the settings should record it.
    pub(crate) fn frame(&mut self, place: Place) -> bool {
        let first = self.tip == Tip::Waiting && place == Place::Title;
        if first {
            self.tip = Tip::Showing;
        } else if self.tip == Tip::Showing && matches!(place, Place::Menu | Place::Pause | Place::Fight) {
            self.tip = Tip::Done;
        }
        self.shown = if self.desktop && matches!(place, Place::Title | Place::Menu | Place::Pause) {
            Some(DeckNotice::DesktopMode)
        } else if self.tip == Tip::Showing && place == Place::Title {
            Some(DeckNotice::FirstLaunchTip)
        } else {
            None
        };
        self.row = if place == Place::Title { BOX_ROW_TITLE } else { BOX_ROW_MENUS };
        first
    }

    /// The box drawn on the last frame.
    pub(crate) fn shown(&self) -> Option<DeckNotice> {
        self.shown
    }

    /// The box's top row on the last frame.
    pub(crate) fn row(&self) -> usize {
        self.row
    }
}

/// `notice`'s box over `frame` from text row `row`: black inside the gold
/// frame, its lines centred in yellow, as the pause box writes a lost
/// pad's notice.
pub fn draw(font: &RomFont<'_>, frame: &mut Frame, notice: DeckNotice, row: usize) {
    boxed(frame, font, BOX_COL, row, BOX_COLS, BOX_ROWS);
    let inner = BOX_COLS - 2;
    for (i, line) in notice.lines().into_iter().enumerate() {
        let col = BOX_COL + 1 + (inner - line.chars().count().min(inner)) / 2;
        font.text(&mut frame.argb, col, row + 1 + i, line, ink::YELLOW);
    }
}
