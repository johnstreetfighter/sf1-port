//! The pause box: a small gold frame over the dimmed fight. Its rows run
//! from what the player does in the fight, to how it is shown, to leaving:
//! `RESUME`; `MOVES`, which opens the fighter's move list (spec #226);
//! `RESTART ROUND`; then `OVERLAYS` (off, hitboxes, frame meter, both),
//! `LOOK` (the player's `CRT LOOK`), `GAUGE ART` (ruled, blocks, plate) and
//! `GAUGE LAYOUT` (classic, compact; #237), each saved as a Settings
//! change; and `QUIT TO MENU` last, which asks `QUIT?` with `NO` chosen
//! before it leaves, as the replay viewer's `QUIT TO REPLAYS` does, so a
//! slip of the thumb does not end a fight. Training has `RESET POSITIONS` in
//! `RESTART ROUND`'s place (it keeps the fight's present settings, spec
//! #238) and a `TRAINING` row above it, which opens the Training settings
//! box in the pause box's place: a `PRESET` row cycling the overhaul presets,
//! `HOLD COMBO`, which keeps the last combo count up, and `FILL METERS`,
//! which keeps every era gauge's resource full (both saved in
//! `settings.toml`). Local and Training fights pause while the box is up;
//! an online caller keeps stepping and passes its current frame to the
//! same renderer.

use sf_video::compositor::{ink, RomFont};
use sf_video::era_hud::{GaugeArt, GaugeLayout};
use sf_video::render::Frame;

use super::draw::{boxed, dimmed};
use super::menu::MenuItem;
use super::value_motion::{ValueCue, ValueDirection, ValueMotion};
use super::Transition;
use crate::config::RulesetPreset;
use crate::roster::MenuInput;

/// The box's cells.
const BOX_COL: usize = 10;
const BOX_ROW: usize = 5;
const BOX_COLS: usize = 28;
const BOX_ROWS: usize = 17;
/// The screen's text rows.
const SCREEN_ROWS: usize = 28;
/// The notice line (a pad disconnect, say) and the first item's row.
const NOTICE_ROW: usize = 7;
const FIRST_ROW: usize = 9;
/// Where labels start and values end.
const LABEL_COL: usize = 13;
const VALUE_END_COL: usize = 36;

/// The Training settings box's cells: a smaller box inside the pause box's,
/// its title in the 2x2 header font under the top edge.
const SETTINGS_COL: usize = 11;
const SETTINGS_ROW: usize = 8;
const SETTINGS_COLS: usize = 26;
const SETTINGS_SLOTS: usize = 5;
const SETTINGS_TITLE: &str = "TRAINING";
/// Where its labels start (the arrow is two cells before) and its values end.
const SETTINGS_LABEL_COL: usize = SETTINGS_COL + 3;
const SETTINGS_VALUE_END_COL: usize = SETTINGS_COL + SETTINGS_COLS - 2;

/// The overhaul presets the live `PRESET` row cycles: never Faithful 1987,
/// which would unbind a boss on the human side mid-fight.
pub const LIVE_PRESETS: [RulesetPreset; 3] = [
    RulesetPreset::DefinitiveOverhaul,
    RulesetPreset::ClassicCompetitive,
    RulesetPreset::PureFootsies1987Plus,
];

/// The live preset after `preset`.
pub fn next_live_preset(preset: RulesetPreset) -> RulesetPreset {
    let at = LIVE_PRESETS.iter().position(|&p| p == preset);
    LIVE_PRESETS[at.map_or(0, |i| (i + 1) % LIVE_PRESETS.len())]
}

/// The most cells a `LOOK` value takes: the label's four and a gap are
/// left of it in the box's 28.
pub const LOOK_CELLS: usize = VALUE_END_COL - LABEL_COL - 5;

/// A look's name short enough for the box: upper-case, and past
/// [`LOOK_CELLS`] cut with `..`.
pub fn short_look_name(name: &str) -> String {
    super::draw::fit(&name.to_ascii_uppercase(), LOOK_CELLS)
}

/// A preset's name short enough for the box.
pub fn short_preset_name(preset: RulesetPreset) -> &'static str {
    match preset {
        RulesetPreset::DefinitiveOverhaul => "DEFINITIVE",
        RulesetPreset::Faithful1987 => "FAITHFUL",
        RulesetPreset::ClassicCompetitive => "COMPETITIVE",
        RulesetPreset::PureFootsies1987Plus => "FOOTSIES",
        RulesetPreset::Custom => "CUSTOM",
    }
}

/// The Training settings box: the settings only Training has, in a small
/// gold box over the pause box. Up and down move; left, right and confirm
/// choose a row (each cycles its value); back returns to the pause box and
/// Start resumes the fight.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrainingBox {
    cursor: usize,
}

impl TrainingBox {
    /// The rows, top to bottom.
    pub fn items() -> &'static [MenuItem] {
        const ITEMS: &[MenuItem] = &[MenuItem::LivePreset, MenuItem::HoldCombo, MenuItem::FillMeters,
            MenuItem::TrainingDrill, MenuItem::ComboTrial];
        ITEMS
    }

    /// The text row of item `index`.
    pub fn item_row(index: usize) -> usize {
        SETTINGS_ROW + 3 + 2 * index
    }

    /// The label column.
    pub fn label_col() -> usize {
        SETTINGS_LABEL_COL
    }

    /// The cell after a value's last character.
    pub fn value_end_col() -> usize {
        SETTINGS_VALUE_END_COL
    }

    /// The text row of the box's bottom edge.
    pub fn bottom_row() -> usize {
        Self::item_row(SETTINGS_SLOTS)
    }

    /// The first cell of the title's 2x2 letters.
    pub fn title_cell() -> (usize, usize) {
        (SETTINGS_COL + (SETTINGS_COLS - 2 * SETTINGS_TITLE.len()) / 2, SETTINGS_ROW + 1)
    }

    fn apply(&mut self, input: MenuInput) -> Option<Transition> {
        let items = Self::items();
        match input {
            MenuInput::Up => {
                self.cursor = (self.cursor + items.len() - 1) % items.len();
                Some(Transition::CursorMoved)
            }
            MenuInput::Down => {
                self.cursor = (self.cursor + 1) % items.len();
                Some(Transition::CursorMoved)
            }
            MenuInput::Confirm | MenuInput::Left | MenuInput::Right => Some(Transition::Choose(items[self.cursor])),
            MenuInput::Back => Some(Transition::Back),
            MenuInput::Start => Some(Transition::Choose(MenuItem::Resume)),
            _ => None,
        }
    }

    /// The box drawn over `frame`: the title, the rows (the cursor's yellow
    /// with the arrow) and the preset, hold and fill values.
    fn render(&self, font: &RomFont<'_>, frame: &mut Frame, preset: RulesetPreset, hold_combo: bool, fill_meters: bool,
        drill: Option<crate::utility::Drill>, trial: Option<u8>, cues: &[Option<(MenuItem, ValueCue)>]) {
        let rows = Self::bottom_row() - SETTINGS_ROW + 1;
        boxed(frame, font, SETTINGS_COL, SETTINGS_ROW, SETTINGS_COLS, rows);
        let (col, row) = Self::title_cell();
        font.header(&mut frame.argb, col, row, SETTINGS_TITLE, ink::BLUE);
        for (i, item) in Self::items().iter().enumerate() {
            let row = Self::item_row(i);
            let color = if i == self.cursor {
                font.text(&mut frame.argb, SETTINGS_LABEL_COL - 2, row, ">", ink::YELLOW);
                ink::YELLOW
            } else {
                ink::BLUE
            };
            font.text(&mut frame.argb, SETTINGS_LABEL_COL, row, item.label(), color);
            let trial_label = trial.map(|index| format!("TRIAL {index}"));
            let value = match item {
                MenuItem::LivePreset => short_preset_name(preset),
                MenuItem::HoldCombo if hold_combo => "ON",
                MenuItem::HoldCombo => "OFF",
                MenuItem::FillMeters if fill_meters => "ON",
                MenuItem::FillMeters => "OFF",
                MenuItem::TrainingDrill => drill.map_or("OFF", crate::utility::Drill::label),
                MenuItem::ComboTrial => trial_label.as_deref().unwrap_or("OFF"),
                _ => continue,
            };
            draw_value(font, frame, (*item, value, color), row, (SETTINGS_LABEL_COL, SETTINGS_VALUE_END_COL), cues);
        }
    }
}

/// The pause box.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PauseBox {
    kind: PauseKind,
    cursor: usize,
    notice: Option<String>,
    /// The Training settings box over it, while it shows.
    settings: Option<TrainingBox>,
    value_motion: [Option<(MenuItem, ValueMotion)>; 2],
    /// The fight's gauge layout, as the `GAUGE LAYOUT` row shows it.
    gauge_layout: GaugeLayout,
    /// The quit row is asking `QUIT?`: whether `YES` is the answer chosen.
    quit_asked: Option<bool>,
    /// Whether `MOVES` opens: not for a bonus challenger (#344).
    moves: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PauseKind {
    Fight,
    Training,
    Online,
    Replay { has_bookmark: bool, takeover: [bool; 2] },
}

impl PauseBox {
    /// The box for a fight; `training` gives it Training's rows.
    pub fn open(training: bool) -> Self {
        PauseBox {
            kind: if training { PauseKind::Training } else { PauseKind::Fight },
            cursor: 0,
            notice: None,
            settings: None,
            value_motion: [None; 2],
            gauge_layout: GaugeLayout::Classic,
            quit_asked: None,
            moves: true,
        }
    }

    /// The same box with `MOVES` greyed out unless `offered`: the fighter
    /// it would open for has no move list of his own (#344).
    pub fn offering_moves(mut self, offered: bool) -> Self {
        self.moves = offered;
        self
    }

    /// Whether the quit row is asking `QUIT?`, and if so whether `YES` is
    /// the answer chosen. It always starts on `NO`.
    pub fn asking_to_quit(&self) -> Option<bool> {
        self.quit_asked
    }

    /// The same box showing `layout` on its `GAUGE LAYOUT` row.
    pub fn showing_layout(mut self, layout: GaugeLayout) -> Self {
        self.gauge_layout = layout;
        self
    }

    /// The fight's gauge layout changed while the box is open.
    pub fn set_gauge_layout(&mut self, layout: GaugeLayout) {
        self.gauge_layout = layout;
    }

    /// The local overlay for an online fight: no restart or Training actions.
    pub fn open_online() -> Self {
        Self {
            kind: PauseKind::Online,
            ..Self::open(false)
        }
    }

    pub fn open_replay(has_bookmark: bool, takeover: [bool; 2]) -> Self {
        Self { kind: PauseKind::Replay { has_bookmark, takeover }, ..Self::open(false) }
    }

    pub(crate) fn enabled(&self, item: MenuItem) -> bool {
        match (self.kind, item) {
            (PauseKind::Replay { has_bookmark, .. }, MenuItem::RewindBookmark) => has_bookmark,
            (PauseKind::Replay { takeover, .. }, MenuItem::TakeoverP1) => takeover[0],
            (PauseKind::Replay { takeover, .. }, MenuItem::TakeoverP2) => takeover[1],
            (_, MenuItem::Moves) => self.moves,
            _ => true,
        }
    }

    /// An online overlay opened for a local notice, such as a lost controller.
    pub fn with_online_notice(notice: impl Into<String>) -> Self {
        Self {
            notice: Some(notice.into()),
            ..Self::open_online()
        }
    }

    /// Put a one-line notice above the rows of a box already up.
    pub fn set_notice(&mut self, notice: String) {
        self.notice = Some(notice);
    }

    /// The box with a one-line notice above its rows.
    pub fn with_notice(training: bool, notice: String) -> Self {
        PauseBox {
            notice: Some(notice),
            ..Self::open(training)
        }
    }

    pub fn name(&self) -> &'static str {
        "pause"
    }

    pub fn notice(&self) -> Option<&str> {
        self.notice.as_deref()
    }

    /// The rows, top to bottom: what the player does in the fight, then
    /// how it is shown, and leaving last (the maintainer's order,
    /// 2026-11-18).
    pub fn items(&self) -> &'static [MenuItem] {
        const ONLINE: &[MenuItem] = &[
            MenuItem::Resume,
            MenuItem::Moves,
            MenuItem::Overlays,
            MenuItem::Look,
            MenuItem::GaugeArt,
            MenuItem::GaugeLayout,
            MenuItem::QuitToMenu,
        ];
        const FIGHT: &[MenuItem] = &[
            MenuItem::Resume,
            MenuItem::Moves,
            MenuItem::RestartRound,
            MenuItem::Overlays,
            MenuItem::Look,
            MenuItem::GaugeArt,
            MenuItem::GaugeLayout,
            MenuItem::QuitToMenu,
        ];
        const TRAINING: &[MenuItem] = &[
            MenuItem::Resume,
            MenuItem::Moves,
            MenuItem::TrainingSettings,
            MenuItem::ResetPositions,
            MenuItem::Overlays,
            MenuItem::Look,
            MenuItem::GaugeArt,
            MenuItem::GaugeLayout,
            MenuItem::QuitToMenu,
        ];
        const REPLAY: &[MenuItem] = &[
            MenuItem::Resume, MenuItem::TakeoverP1, MenuItem::TakeoverP2,
            MenuItem::RewindBookmark, MenuItem::Overlays, MenuItem::Look, MenuItem::QuitToReplays,
        ];
        match self.kind {
            PauseKind::Online => ONLINE,
            PauseKind::Training => TRAINING,
            PauseKind::Replay { .. } => REPLAY,
            PauseKind::Fight => FIGHT,
        }
    }

    /// The text row of item `index`.
    pub fn item_row(index: usize) -> usize {
        FIRST_ROW + 2 * index
    }

    /// The label column.
    pub fn label_col() -> usize {
        LABEL_COL
    }

    /// Up and down move (wrapping); confirm chooses (`TRAINING` opens the
    /// settings box, which then takes the inputs; a quit row asks `QUIT?`
    /// first, and only `YES` chooses it); left and right on `OVERLAYS`,
    /// `LOOK`, `GAUGE ART` and `GAUGE LAYOUT` choose too (they cycle); back
    /// or Start resumes.
    pub fn apply(&mut self, input: MenuInput) -> Option<Transition> {
        let transition = self.apply_input(input)?;
        if matches!(transition, Transition::CursorMoved | Transition::Back)
            || matches!(transition, Transition::Choose(item) if value_direction(item, input).is_none())
        {
            self.value_motion = [None; 2];
        }
        Some(transition)
    }

    fn apply_input(&mut self, input: MenuInput) -> Option<Transition> {
        if let Some(settings) = self.settings.as_mut() {
            let t = settings.apply(input);
            // Back leaves the settings box; the cursor is still on `TRAINING`.
            if t == Some(Transition::Back) {
                self.settings = None;
            }
            return t;
        }
        let items = self.items();
        let item = items[self.cursor];
        if let Some(yes) = self.quit_asked.take() {
            match input {
                MenuInput::Left | MenuInput::Right => {
                    self.quit_asked = Some(!yes);
                    return Some(Transition::CursorMoved);
                }
                // Only YES leaves. NO, Back and Start take the question away
                // and keep the box up.
                MenuInput::Confirm if yes => return Some(Transition::Choose(item)),
                MenuInput::Confirm | MenuInput::Back | MenuInput::Start => return Some(Transition::CursorMoved),
                // Moving away answers NO and moves.
                MenuInput::Up | MenuInput::Down => {}
                _ => {
                    self.quit_asked = Some(yes);
                    return None;
                }
            }
        }
        match input {
            MenuInput::Up | MenuInput::Down => {
                let step = if input == MenuInput::Down { 1 } else { items.len() - 1 };
                let cursor = (1..items.len())
                    .map(|distance| (self.cursor + step * distance) % items.len())
                    .find(|&index| self.enabled(items[index]))?;
                self.cursor = cursor;
                Some(Transition::CursorMoved)
            }
            MenuInput::Confirm if matches!(item, MenuItem::QuitToMenu | MenuItem::QuitToReplays) => {
                self.quit_asked = Some(false);
                Some(Transition::CursorMoved)
            }
            MenuInput::Confirm if self.enabled(item) => {
                if item == MenuItem::TrainingSettings {
                    self.settings = Some(TrainingBox::default());
                }
                Some(Transition::Choose(item))
            }
            MenuInput::Left | MenuInput::Right if matches!(item, MenuItem::Overlays | MenuItem::Look | MenuItem::GaugeArt | MenuItem::GaugeLayout) => {
                Some(Transition::Choose(item))
            }
            MenuInput::Back | MenuInput::Start => Some(Transition::Choose(MenuItem::Resume)),
            _ => None,
        }
    }

    /// Record feedback after the caller has applied a real displayed change.
    pub(super) fn note_value_change(&mut self, item: MenuItem, input: MenuInput, frame: u32) {
        if let Some(direction) = value_direction(item, input) {
            self.value_motion = [Some((item, ValueMotion::new(frame, direction))), None];
        }
    }

    /// Choosing a drill can also clear a trial, and vice versa.
    pub(super) fn note_related_value_change(&mut self, item: MenuItem, frame: u32) {
        self.value_motion[1] = Some((item, ValueMotion::new(frame, None)));
    }

    pub(super) fn clear_look_motion(&mut self) {
        for cue in &mut self.value_motion {
            if cue.is_some_and(|(item, _)| item == MenuItem::Look) {
                *cue = None;
            }
        }
    }

    /// `last` dimmed, the box over it: the notice, the rows (the cursor's
    /// yellow with the arrow), and the overlay, look and gauge art values;
    /// then the Training settings box, with the preset, hold and fill values,
    /// when it is open. `look` is already short ([`short_look_name`]).
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        &self,
        font: &RomFont<'_>,
        last: &Frame,
        overlay: &str,
        look: &str,
        gauge_art: GaugeArt,
        preset: RulesetPreset,
        hold_combo: bool,
        fill_meters: bool,
    ) -> Frame {
        self.render_box(font, last, overlay, look, gauge_art, preset, hold_combo, fill_meters, None, None, None)
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn render_with_training_at(
        &self, font: &RomFont<'_>, last: &Frame, overlay: &str, look: &str, gauge_art: GaugeArt,
        preset: RulesetPreset, hold_combo: bool, fill_meters: bool, drill: Option<crate::utility::Drill>, trial: Option<u8>,
        frame: u32,
    ) -> Frame {
        self.render_box(font, last, overlay, look, gauge_art, preset, hold_combo, fill_meters, drill, trial, Some(frame))
    }

    #[allow(clippy::too_many_arguments)]
    fn render_box(
        &self, font: &RomFont<'_>, last: &Frame, overlay: &str, look: &str, gauge_art: GaugeArt,
        preset: RulesetPreset, hold_combo: bool, fill_meters: bool, drill: Option<crate::utility::Drill>, trial: Option<u8>,
        frame_no: Option<u32>,
    ) -> Frame {
        let cues = self.value_motion.map(|entry| {
            let (item, motion) = entry?;
            Some((item, motion.at(frame_no?)?))
        });
        let mut frame = dimmed(last);
        // Training's extra rows take the box deeper, to the screen's last row.
        let rows = BOX_ROWS.max(Self::item_row(self.items().len() - 1) + 2 - BOX_ROW + 1).min(SCREEN_ROWS - BOX_ROW);
        boxed(&mut frame, font, BOX_COL, BOX_ROW, BOX_COLS, rows);
        if let Some(notice) = &self.notice {
            let col = BOX_COL + (BOX_COLS - notice.chars().count().min(BOX_COLS)) / 2;
            font.text(&mut frame.argb, col, NOTICE_ROW, notice, ink::YELLOW);
        }
        // The Training settings box stands in the rows' place while it is up.
        let items: &[MenuItem] = if self.settings.is_some() { &[] } else { self.items() };
        for (i, item) in items.iter().enumerate() {
            let row = Self::item_row(i);
            let color = if !self.enabled(*item) {
                ink::DIM
            } else if i == self.cursor {
                if self.quit_asked.is_none() {
                    font.text(&mut frame.argb, LABEL_COL - 2, row, ">", ink::YELLOW);
                }
                ink::YELLOW
            } else {
                ink::BLUE
            };
            if let Some(yes) = self.quit_asked.filter(|_| i == self.cursor) {
                // `QUIT?` and its two answers, the chosen one in yellow, and
                // the only arrow on the row: the answer is all that moves.
                font.text(&mut frame.argb, LABEL_COL, row, "QUIT?", ink::YELLOW);
                let yes_col = VALUE_END_COL - 3;
                let no_col = yes_col - 5;
                font.text(&mut frame.argb, no_col, row, "NO", if yes { ink::BLUE } else { ink::YELLOW });
                font.text(&mut frame.argb, yes_col, row, "YES", if yes { ink::YELLOW } else { ink::BLUE });
                font.text(&mut frame.argb, if yes { yes_col } else { no_col } - 1, row, ">", ink::YELLOW);
                continue;
            }
            font.text(&mut frame.argb, LABEL_COL, row, item.label(), color);
            let value = match item {
                MenuItem::Overlays => overlay,
                MenuItem::Look => look,
                MenuItem::GaugeArt => gauge_art.label(),
                MenuItem::GaugeLayout => self.gauge_layout.label(),
                _ => continue,
            };
            draw_value(font, &mut frame, (*item, value, color), row, (LABEL_COL, VALUE_END_COL), &cues);
        }
        if let Some(settings) = &self.settings {
            settings.render(font, &mut frame, preset, hold_combo, fill_meters, drill, trial, &cues);
        }
        frame
    }
}

/// `None` means the item is an action. A value can also flash on its own.
fn value_direction(item: MenuItem, input: MenuInput) -> Option<Option<ValueDirection>> {
    match item {
        MenuItem::Overlays | MenuItem::Look | MenuItem::GaugeArt | MenuItem::GaugeLayout | MenuItem::LivePreset
        | MenuItem::TrainingDrill | MenuItem::ComboTrial => Some(ValueDirection::from_input(input)),
        MenuItem::HoldCombo | MenuItem::FillMeters => Some(None),
        _ => None,
    }
}

fn draw_value(
    font: &RomFont<'_>, frame: &mut Frame, (item, value, color): (MenuItem, &str, u8), row: usize,
    (label_col, end_col): (usize, usize), cues: &[Option<(MenuItem, ValueCue)>],
) {
    let col = end_col - value.chars().count();
    if let Some((_, cue)) = cues.iter().flatten().find(|(target, _)| *target == item) {
        let start = (label_col + item.label().len()) * 8;
        cue.draw(&mut frame.argb, font, value, (col * 8, row * 8), start..(end_col + 1) * 8);
    } else {
        font.text(&mut frame.argb, col, row, value, color);
    }
}
