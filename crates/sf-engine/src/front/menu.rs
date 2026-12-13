//! The Main Menu and its Single Player and Multi Player sub-menus: framed
//! lists with the yellow cursor, items that do not exist yet greyed and
//! skipped. The Main Menu's edition logo stands inside the top of its
//! unbroken frame, with the rows under it.

use sf_video::compositor::{ink, RomFont};
use sf_video::render::{Frame, HEIGHT, WIDTH};

use super::attract::TitleLogo;
use super::title_art::TitleArt;
use super::draw::{fit, framed_at, selected_row, BLACK, FRAME_COL, FRAME_COLS, FRAME_ROW, FRAME_ROWS};
use super::Transition;
use crate::roster::MenuInput;
use crate::version::EDITION_NAME;

/// Every item of the menu tree (design section 5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuItem {
    SinglePlayer,
    MultiPlayer,
    Replays,
    Settings,
    Cabinet1987,
    Exit,
    Arcade,
    Training,
    WorldTour,
    DramaticBattle,
    Local,
    Online,
    LocalCoopDramatic,
    Rematch,
    Reselect,
    Menu,
    TrainingCpu,
    TrainingDummy,
    Resume,
    Overlays,
    /// The pause box's `LOOK`: the player's `CRT LOOK`, stepped live.
    Look,
    GaugeArt,
    GaugeLayout,
    RestartRound,
    /// Training's `RESET POSITIONS`, in `RestartRound`'s place: the round's
    /// start with the fight's present configuration kept.
    ResetPositions,
    QuitToMenu,
    /// Training's pause-box `TRAINING` row: opens the Training settings box.
    TrainingSettings,
    LivePreset,
    /// Training's `HOLD COMBO`: the last combo count stays up.
    HoldCombo,
    /// Training's `FILL METERS`: every era gauge's resource kept full.
    FillMeters,
    TrainingDrill,
    ComboTrial,
    TakeoverP1,
    TakeoverP2,
    RewindBookmark,
    QuitToReplays,
    /// The pause box's `MOVES`: the fighter's move list.
    Moves,
    PowerOn,
    Retry,
    BrowseRomFolder,
    BrowseRomArchive,
    RebindP1,
    RebindP2,
    RebindMenu,
    /// The Video tab's `TUNE CRT LOOK >`: the tuning screen.
    TuneLook,
    /// The Sound tab's `JUKEBOX`: the Jukebox screen.
    Jukebox,
}

impl MenuItem {
    /// The row's text, in the ROM font's character set.
    pub const fn label(self) -> &'static str {
        match self {
            MenuItem::SinglePlayer => "SINGLE PLAYER",
            MenuItem::MultiPlayer => "MULTI PLAYER",
            MenuItem::Replays => "REPLAYS",
            MenuItem::Settings => "SETTINGS",
            MenuItem::Cabinet1987 => "1987",
            MenuItem::Exit => "EXIT",
            MenuItem::Arcade => "ARCADE MODE",
            MenuItem::Training => "TRAINING",
            MenuItem::WorldTour => "WORLD TOUR",
            MenuItem::DramaticBattle => "DRAMATIC BATTLE",
            MenuItem::Local => "LOCAL",
            MenuItem::Online => "ONLINE",
            MenuItem::LocalCoopDramatic => "LOCAL CO-OP DRAMATIC",
            MenuItem::Rematch => "REMATCH",
            MenuItem::Reselect => "RESELECT",
            MenuItem::Menu => "MENU",
            MenuItem::TrainingCpu => "CPU",
            MenuItem::TrainingDummy => "DUMMY",
            MenuItem::Resume => "RESUME",
            MenuItem::Overlays => "OVERLAYS",
            MenuItem::Look => "LOOK",
            MenuItem::GaugeArt => "GAUGE ART",
            MenuItem::GaugeLayout => "GAUGE LAYOUT",
            MenuItem::RestartRound => "RESTART ROUND",
            MenuItem::ResetPositions => "RESET POSITIONS",
            MenuItem::QuitToMenu => "QUIT TO MENU",
            MenuItem::TrainingSettings => "TRAINING",
            MenuItem::LivePreset => "PRESET",
            MenuItem::HoldCombo => "HOLD COMBO",
            MenuItem::FillMeters => "FILL METERS",
            MenuItem::TrainingDrill => "DRILL",
            MenuItem::ComboTrial => "TRIAL",
            MenuItem::TakeoverP1 => "TAKEOVER P1",
            MenuItem::TakeoverP2 => "TAKEOVER P2",
            MenuItem::RewindBookmark => "REWIND TO BOOKMARK",
            MenuItem::QuitToReplays => "QUIT TO REPLAYS",
            MenuItem::Moves => "MOVES",
            MenuItem::PowerOn => "POWER ON",
            MenuItem::Retry => "RETRY",
            MenuItem::BrowseRomFolder => "BROWSE FOLDER",
            MenuItem::BrowseRomArchive => "BROWSE ARCHIVE",
            MenuItem::RebindP1 => "REBIND P1",
            MenuItem::RebindP2 => "REBIND P2",
            MenuItem::RebindMenu => "REBIND MENU",
            MenuItem::TuneLook => "TUNE CRT LOOK",
            MenuItem::Jukebox => "JUKEBOX",
        }
    }

    /// Whether the item exists yet. Greyed items are drawn dim and skipped
    /// by the cursor. World Tour stays greyed until its project.
    pub const fn available(self) -> bool {
        matches!(
            self,
            MenuItem::SinglePlayer
                | MenuItem::MultiPlayer
                | MenuItem::Replays
                | MenuItem::Settings
                | MenuItem::Cabinet1987
                | MenuItem::PowerOn
                | MenuItem::Retry
                | MenuItem::BrowseRomFolder
                | MenuItem::BrowseRomArchive
                | MenuItem::RebindP1
                | MenuItem::RebindP2
                | MenuItem::RebindMenu
                | MenuItem::Exit
                | MenuItem::Local
                | MenuItem::Online
                | MenuItem::DramaticBattle
                | MenuItem::WorldTour
                | MenuItem::LocalCoopDramatic
                | MenuItem::Arcade
                | MenuItem::Training
                | MenuItem::TrainingCpu
                | MenuItem::TrainingDummy
                | MenuItem::Resume
                | MenuItem::Overlays
                | MenuItem::Look
                | MenuItem::GaugeArt
                | MenuItem::GaugeLayout
                | MenuItem::RestartRound
                | MenuItem::ResetPositions
                | MenuItem::QuitToMenu
                | MenuItem::TrainingSettings
                | MenuItem::LivePreset
                | MenuItem::HoldCombo
                | MenuItem::FillMeters
                | MenuItem::TrainingDrill
                | MenuItem::ComboTrial
                | MenuItem::TakeoverP1
                | MenuItem::TakeoverP2
                | MenuItem::RewindBookmark
                | MenuItem::QuitToReplays
                | MenuItem::Moves
                | MenuItem::Rematch
                | MenuItem::Reselect
                | MenuItem::Menu
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuKind {
    Main,
    SinglePlayer,
    MultiPlayer,
    Training,
}

const MAIN: &[MenuItem] = &[
    MenuItem::SinglePlayer,
    MenuItem::MultiPlayer,
    MenuItem::Replays,
    MenuItem::Settings,
    MenuItem::Cabinet1987,
    MenuItem::Exit,
];
const SINGLE: &[MenuItem] = &[
    MenuItem::Arcade,
    MenuItem::Training,
    MenuItem::WorldTour,
    MenuItem::DramaticBattle,
];
const MULTI: &[MenuItem] = &[
    MenuItem::Local,
    MenuItem::Online,
    MenuItem::LocalCoopDramatic,
];
const TRAINING: &[MenuItem] = &[MenuItem::TrainingCpu, MenuItem::TrainingDummy];

/// The first item's row; items follow every second row.
const FIRST_ROW: usize = 8;
const ROW_STEP: usize = 2;
/// Give the full-size logo a tile of space below the top border.
const MAIN_FRAME_ROW: usize = FRAME_ROW - 1;
/// The logo's descenders reach y=111: the subtitle stands four pixels clear.
const EDITION_SUBTITLE_Y: usize = 116;
/// Fit all six choices, close together, low between the subtitle and the
/// notice row.
const MAIN_FIRST_ITEM_Y: usize = 132;
const MAIN_ITEM_STEP: usize = 11;
/// The row of a one-line notice (an untranslated branch, say).
pub const NOTICE_ROW: usize = 21;
/// The Main Menu's notice row: the one free row under its last item (the
/// layout without title pieces; with them the notice stands in RISING's band).
const MAIN_NOTICE_ROW: usize = 25;
/// The longest notice, in letters, that fits RISING's band between the frame's
/// sides with room to spare; a longer one is cut with `..`.
const MAIN_TITLED_NOTICE_CELLS: usize = 34;
/// The row of a question above the items (Training's `OPPONENT`).
pub const PROMPT_ROW: usize = 5;

/// A framed list menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuScreen {
    kind: MenuKind,
    /// The cursor's item, or None when every item is greyed.
    cursor: Option<usize>,
    overhaul_modes_enabled: bool,
    cursor_moved_at: Option<u32>,
}

impl MenuScreen {
    pub fn main() -> Self {
        Self::open(MenuKind::Main)
    }

    pub fn single_player() -> Self {
        Self::open(MenuKind::SinglePlayer)
    }

    pub fn multi_player() -> Self {
        Self::open(MenuKind::MultiPlayer)
    }

    /// Training's first question: `OPPONENT`, `CPU` or `DUMMY`.
    pub fn training() -> Self {
        Self::open(MenuKind::Training)
    }

    fn open(kind: MenuKind) -> Self {
        let mut screen = MenuScreen {
            kind,
            cursor: None,
            overhaul_modes_enabled: true,
            cursor_moved_at: None,
        };
        screen.cursor = screen.items().iter().position(|&item| screen.item_available(item));
        screen
    }

    pub(super) fn with_overhaul_modes(mut self, enabled: bool) -> Self {
        self.overhaul_modes_enabled = enabled;
        self.cursor = self.cursor.filter(|&row| self.item_available(self.items()[row]))
            .or_else(|| self.items().iter().position(|&item| self.item_available(item)));
        self
    }

    fn item_available(&self, item: MenuItem) -> bool {
        item.available() && (self.overhaul_modes_enabled
            || !matches!(item, MenuItem::WorldTour | MenuItem::DramaticBattle | MenuItem::LocalCoopDramatic))
    }

    /// The menu with its cursor on row `row`, when that row exists and is
    /// live (a saved position); otherwise on its first live row.
    pub fn at(mut self, row: u8) -> Self {
        let row = row as usize;
        if self.items().get(row).is_some_and(|&item| self.item_available(item)) {
            self.cursor = Some(row);
        }
        self
    }

    /// Which of the four menus this is, as the settings file counts them:
    /// Main Menu, Single Player, Multi Player, Training.
    pub fn slot(&self) -> usize {
        match self.kind {
            MenuKind::Main => 0,
            MenuKind::SinglePlayer => 1,
            MenuKind::MultiPlayer => 2,
            MenuKind::Training => 3,
        }
    }

    /// Main Menu saved positions predate the Replays row.
    pub(super) fn at_saved(self, row: u8) -> Self {
        if self.kind == MenuKind::Main {
            self.at(match row {
                2..=4 => row + 1,
                5 => 2,
                _ => row,
            })
        } else {
            self.at(row)
        }
    }

    pub(super) fn saved_position(&self) -> Option<u8> {
        self.cursor().map(|(row, _)| {
            if self.kind == MenuKind::Main {
                match row {
                    2 => 5,
                    3..=5 => row - 1,
                    _ => row,
                }
            } else {
                row
            }
        })
    }

    /// The cursor's row and item, if any row is live.
    pub fn cursor(&self) -> Option<(u8, MenuItem)> {
        self.cursor.map(|at| (at as u8, self.items()[at]))
    }

    /// The screen's name, as the session reports it.
    pub fn name(&self) -> &'static str {
        match self.kind {
            MenuKind::Main => "main menu",
            MenuKind::SinglePlayer => "single player",
            MenuKind::MultiPlayer => "multi player",
            MenuKind::Training => "training",
        }
    }

    /// The header in the frame's top edge; the Main Menu has none.
    fn header(&self) -> &'static str {
        match self.kind {
            MenuKind::Main => "",
            MenuKind::SinglePlayer => "SINGLE PLAYER",
            MenuKind::MultiPlayer => "MULTI PLAYER",
            MenuKind::Training => "TRAINING",
        }
    }

    /// The items, top to bottom.
    pub fn items(&self) -> &'static [MenuItem] {
        match self.kind {
            MenuKind::Main => MAIN,
            MenuKind::SinglePlayer => SINGLE,
            MenuKind::MultiPlayer => MULTI,
            MenuKind::Training => TRAINING,
        }
    }

    /// The top pixel row of item `index`. The Main Menu that draws `title`
    /// (an edition's title pieces, which stand its logo and rows where the
    /// whole stack fits the frame) has its rows lower; `None` is the layout
    /// without them.
    pub fn item_y_with(&self, index: usize, title: Option<&TitleArt>) -> usize {
        if self.kind == MenuKind::Main {
            title.map_or(MAIN_FIRST_ITEM_Y, TitleArt::menu_first_item_y) + MAIN_ITEM_STEP * index
        } else {
            (FIRST_ROW + ROW_STEP * index) * 8
        }
    }

    /// The first pixel column of `item`'s label. List menus centre their
    /// labels to the pixel on the screen, which is the gold frame's own
    /// centre (the frame runs from x 40 to 343): a label of an odd number of
    /// letters does not stand on the 8-pixel column grid.
    pub fn item_x(item: MenuItem) -> usize {
        (WIDTH - item.label().chars().count() * 8) / 2
    }

    /// Apply one input edge. Up and down move among the items that exist,
    /// wrapping; confirm or Start chooses; back leaves.
    pub fn apply(&mut self, input: MenuInput) -> Option<Transition> {
        match input {
            MenuInput::Up | MenuInput::Down => {
                let at = self.cursor?;
                let n = self.items().len();
                let step = if input == MenuInput::Down { 1 } else { n - 1 };
                let mut next = at;
                loop {
                    next = (next + step) % n;
                    if self.item_available(self.items()[next]) || next == at {
                        break;
                    }
                }
                (next != at).then(|| {
                    self.cursor = Some(next);
                    Transition::CursorMoved
                })
            }
            MenuInput::Confirm | MenuInput::Start => {
                self.cursor.map(|at| Transition::Choose(self.items()[at]))
            }
            MenuInput::Back => Some(Transition::Back),
            _ => None,
        }
    }

    pub(super) fn apply_at(&mut self, input: MenuInput, frame: u32) -> Option<Transition> {
        let transition = self.apply(input)?;
        match transition {
            Transition::CursorMoved if matches!(self.kind, MenuKind::Main | MenuKind::MultiPlayer) => {
                self.cursor_moved_at = Some(frame);
            }
            // A menu left on the stack returns with its saved selection already settled.
            Transition::Choose(_) | Transition::Back => self.cursor_moved_at = None,
            _ => {}
        }
        Some(transition)
    }

    /// The framed menu: header (on the Main Menu, the title `logo` instead),
    /// rows (cursor yellow with the ROM's arrow, greyed rows dim), and a
    /// one-line `notice` if any.
    pub fn render(&self, font: &RomFont<'_>, logo: Option<&TitleLogo>, notice: Option<&str>) -> Frame {
        self.render_menu(font, logo, notice, None, 0, None)
    }

    pub(super) fn render_at(
        &self,
        font: &RomFont<'_>,
        logo: Option<&TitleLogo>,
        notice: Option<&str>,
        frame: u32,
        title_offset: usize,
        title: Option<&TitleArt>,
    ) -> Frame {
        let cursor_age = self.cursor_moved_at.map(|start| frame.wrapping_sub(start));
        self.render_menu(font, logo, notice, cursor_age, title_offset, title)
    }

    fn render_menu(
        &self,
        font: &RomFont<'_>,
        logo: Option<&TitleLogo>,
        notice: Option<&str>,
        cursor_age: Option<u32>,
        title_offset: usize,
        title: Option<&TitleArt>,
    ) -> Frame {
        let title = title.filter(|_| self.kind == MenuKind::Main && logo.is_some());
        let mut frame = if self.kind == MenuKind::Main {
            let mut argb = vec![BLACK; WIDTH * HEIGHT];
            if let (Some(logo), Some(art)) = (logo, title) {
                // The edition's own stack: the word behind the logo, the
                // subtitle under it (a notice takes its place while one is
                // up), all lifted together. Nothing of it reaches above the
                // frame's interior, so it needs no clip.
                let y = art.menu_logo_y() - title_offset;
                art.draw(&mut argb, y, &logo.ink(font, y), notice.is_none());
                logo.draw_at(font, &mut argb, y);
            } else if let Some(logo) = logo {
                logo.draw_at(font, &mut argb, 16 - title_offset);
                if let Some((prime, subtitle)) = edition_branding(EDITION_NAME) {
                    if prime {
                        draw_prime(&mut argb, title_offset);
                    }
                    draw_edition_subtitle(font, &mut argb, subtitle, title_offset);
                }
                // Clip the title's lift to the frame interior.
                argb[(16 - title_offset) * WIDTH..16 * WIDTH].fill(BLACK);
            }
            font.gold_frame(
                &mut argb,
                FRAME_COL,
                MAIN_FRAME_ROW,
                FRAME_COLS,
                FRAME_ROW + FRAME_ROWS - MAIN_FRAME_ROW,
                0..0,
            );
            Frame { argb }
        } else {
            framed_at(font, self.header(), "", title_offset)
        };
        if self.kind == MenuKind::Training {
            font.text_centred(&mut frame.argb, PROMPT_ROW, "OPPONENT", ink::BLUE);
        }
        if let Some(notice) = notice {
            if let (Some(art), Some(_)) = (title, logo) {
                // Where RISING stands, centred in its band, lifted with it.
                let (top, height) = art.subtitle_band(art.menu_logo_y() - title_offset);
                let notice = fit(notice, MAIN_TITLED_NOTICE_CELLS);
                let x = (WIDTH - notice.chars().count() * 8) / 2;
                font.text_px(&mut frame.argb, x, top + (height - 8) / 2, &notice, ink::YELLOW);
            } else {
                let row = if self.kind == MenuKind::Main { MAIN_NOTICE_ROW } else { NOTICE_ROW };
                font.text_centred(&mut frame.argb, row, notice, ink::YELLOW);
            }
        }
        for (i, item) in self.items().iter().enumerate() {
            let (x, y) = (Self::item_x(*item), self.item_y_with(i, title));
            let color = if !self.item_available(*item) {
                ink::DIM
            } else if self.cursor == Some(i) {
                selected_row(font, &mut frame.argb, x, y, item.label(), cursor_age);
                continue;
            } else {
                ink::BLUE
            };
            font.text_px(&mut frame.argb, x, y, item.label(), color);
        }
        frame
    }
}

/// What the Main Menu adds to the 1987 logo for an edition: the prime
/// accent (Street Fighter' only) and the subtitle under the logo.
fn edition_branding(edition: &str) -> Option<(bool, &str)> {
    if let Some(subtitle) = edition.strip_prefix("Street Fighter': ") {
        return Some((true, subtitle));
    }
    edition.strip_prefix("Street Fighter: The World Tournament — ").map(|subtitle| (false, subtitle))
}

fn draw_prime(argb: &mut [u32], rise: usize) {
    // The accent sits just above and to the right of the ROM logo's final R.
    const PRIME_X: usize = 304;
    const PRIME_Y: usize = 33;
    const PRIME: [&str; 13] = [
        "       ##",
        "      ###+",
        "     ####+",
        "     ####+",
        "    ####++",
        "    ###++",
        "   ####+",
        "  ####+",
        "  ###+",
        " ###+",
        " ##+",
        "#+",
        "+",
    ];
    for (dy, row) in PRIME.iter().enumerate() {
        for (dx, pixel) in row.bytes().enumerate() {
            let color = match pixel {
                b'#' => 0xffdd_0000,
                b'+' => 0xffdd_9900,
                _ => continue,
            };
            argb[(PRIME_Y - rise + dy) * WIDTH + PRIME_X + dx] = color;
        }
    }
}

fn draw_edition_subtitle(font: &RomFont<'_>, argb: &mut [u32], subtitle: &str, rise: usize) {
    // A shallow shear gives the cream subtitle an italic slant at native resolution.
    const PENS: [u32; 3] = [0xffff_f3cb, 0xff7d_4919, 0xffec_d99c];
    let width = subtitle.chars().count() * 8;
    let left = (WIDTH - width - 3) / 2;
    for (i, ch) in subtitle.chars().enumerate() {
        font.glyph_in(argb, left + i * 8, EDITION_SUBTITLE_Y - rise, ch.to_ascii_uppercase(), PENS);
    }
    for dy in 0..8 {
        let shift = (7 - dy) / 2;
        let start = (EDITION_SUBTITLE_Y - rise + dy) * WIDTH + left;
        argb.copy_within(start..start + width, start + shift);
        argb[start..start + shift].fill(0xff00_0000);
    }
}

#[cfg(test)]
mod tests {
    use super::edition_branding;
    use crate::version::edition_name;

    #[test]
    fn each_edition_brands_the_logo_its_own_way() {
        assert_eq!(edition_branding(edition_name("1.0.0")), None);
        assert_eq!(edition_branding(edition_name("1.5.33")), Some((true, "The World Tournament")));
        assert_eq!(edition_branding(edition_name("2.0.0")), Some((false, "Anniversary Edition")));
        assert_eq!(edition_branding(edition_name("3.0.0")), None);
    }
}
