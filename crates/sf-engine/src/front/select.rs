//! The portrait select for a play mode, framed like every front-end screen,
//! with each fighter's VS-screen bust in the large frames and a window onto
//! a picture on every tile (pixel art is never resampled).
//!
//! Arcade (one player): the large frame on the left shows the bust under
//! the cursor, the twelve tiles (windows onto the busts' faces) stand in
//! three columns on the right, and the ten bosses are greyed with the
//! caption `SF1+`. Local and Training (two sides, layout B of ADR-0031) are
//! laid out like the 1987 VS screen: P1's bust on the left facing right,
//! P2's on the right facing left, the names and `VS` between them, and the
//! tiles below, each a window onto the fighter's stance pose centred on his
//! head: two rows of six for the twelve, and once a wave of bonus
//! challengers is released, the full-width frame with two rows of seven for
//! fourteen. Tiles follow roster slot order, and `MenuInput::Filter`
//! switches between everyone released and the twelve.
//!
//! In Local both players pick at once and may rest on one tile; Training
//! picks P1's fighter, then the opponent's. The overhaul cursors use blue
//! 1P and red 2P brackets. Their labels stay visible while the borders
//! flash. Confirm opens a side's Style card when era selection is active,
//! then locks the pick; the screen moves on the moment both are locked.
//!
//! Tiles a side may not pick are skipped by its cursor and, when no side
//! may pick them, drawn greyed: the bosses in Arcade, the ban list's
//! fighters, everyone but Ryu and Ken under Faithful 1987 (where the 1987
//! game binds Ryu to P1 and Ken to P2).

use sf_video::busts::Bust;
use sf_video::compositor::{blit_window, darken, fallback_text, ink, outline, RomFont, SelectPortrait};
use sf_video::render::{Frame, HEIGHT, WIDTH};
use sf_video::stances::Stance;

use super::draw::{framed_at, framed_wide_at};
use super::fight::{first_opponent_flag, FightKind};
use super::style_card::{render_badge, StyleCard, StyleLatch};
use super::Transition;
use crate::config::{MatchConfig, RulesetPreset};
use crate::era::{roster_listed_families, EraFamily, StylePick};
use crate::roster::{BonusChallenger, MenuInput, RosterFighter, TournamentFighter};

mod art;
mod cursor;
mod motion;

pub use art::{bonus_colours, pack_bust_faces_right, SelectArt};
use motion::{MoveCue, SideMotion};

/// Where a mode's pieces sit, in pixels inside the gold frame (today's
/// frame spans 40..344 by 16..216, the full-width one 8..376; nothing is
/// drawn on its foot row, 200..208).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Layout {
    /// Grid columns.
    cols: usize,
    /// First tile's outline origin, the step between tiles, a tile's size.
    origin: (usize, usize),
    pitch: (usize, usize),
    tile: (usize, usize),
    /// The large frames' outlines (x, y, w, h): one in Arcade, P1's and
    /// P2's in Local. A bust is at most 98 pixels square, and the frames
    /// keep two pixels for a locked side's double outline, so every bust
    /// fits whole.
    panels: [(usize, usize, usize, usize); 2],
}

/// Arcade: the large frame left, three columns of four tiles right.
const ONE_PLAYER: Layout = Layout {
    cols: 3,
    origin: (168, 32),
    pitch: (56, 40),
    tile: (48, 36),
    panels: [(52, 28, 104, 104), (0, 0, 0, 0)],
};

/// Local and Training with the twelve: P1's and P2's frames on either
/// side, two rows of six tiles below.
const TWO_PLAYERS: Layout = Layout {
    cols: 6,
    origin: (48, 136),
    pitch: (48, 32),
    tile: (46, 30),
    panels: [(48, 28, 102, 102), (234, 28, 102, 102)],
};

/// Local and Training once a wave is released (3.0's 14): the full-width
/// frame, today's 102-pixel frames at its sides, and today's 46×30 tiles
/// in a grid centred under them (`cols` and `origin` follow the tiles
/// shown, [`wide_grid`]).
const WIDE: Layout = Layout {
    cols: 7,
    origin: (25, 136),
    pitch: (48, 32),
    tile: (46, 30),
    panels: [(20, 28, 102, 102), (262, 28, 102, 102)],
};

/// The wide layout's grid area: x, width.
const WIDE_GRID: (usize, usize) = (16, 352);

/// [`WIDE`] with its grid sized for `n` tiles: two rows, centred.
fn wide_grid(n: usize) -> Layout {
    let cols = n.div_ceil(2).max(1);
    let block = (cols - 1) * WIDE.pitch.0 + WIDE.tile.0;
    Layout { cols, origin: (WIDE_GRID.0 + (WIDE_GRID.1 - block) / 2, WIDE.origin.1), ..WIDE }
}

/// Who picks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Picks {
    /// P1 and P2 at once (Local).
    Two,
    /// P1 only.
    One,
    /// Training: P1 picks a fighter, then the opponent (the CPU, or the
    /// dummy) with the same cursor.
    Sequential { cpu: bool },
}

/// The select screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectScreen {
    picks: Picks,
    /// The fighters this screen offers, in roster slot order: the twelve,
    /// then the released bonus challengers.
    roster: Vec<RosterFighter>,
    /// Per side, the roster entries that side may pick (before the mirror
    /// rule).
    allowed: [Vec<bool>; 2],
    /// Per roster entry, the caption drawn on its tile when greyed.
    caption: Vec<&'static str>,
    /// The roster filter shows only the twelve.
    twelve_only: bool,
    /// The filter's binding by name for the hint under the grid, or `None`
    /// while it is unbound.
    filter_hint: Option<String>,
    /// The roster entry under each side's cursor.
    cursors: [usize; 2],
    locked: [Option<RosterFighter>; 2],
    arcade_cursors: bool,
    /// What-If availability when era selection is active.
    styles: Option<bool>,
    dramatic_styles: bool,
    preferred_eras: [EraFamily; 2],
    cards: [Option<StyleCard>; 2],
    motion: [SideMotion; 2],
    /// The cursor that moved last (Arcade's large frame follows P1's).
    last_moved: usize,
}

impl SelectScreen {
    fn open(
        picks: Picks,
        roster: Vec<RosterFighter>,
        allowed: [Vec<bool>; 2],
        caption: Vec<&'static str>,
        config: &MatchConfig,
    ) -> Self {
        let n = roster.len();
        let first = |side: usize, from: usize| (0..n).map(|i| (from + i) % n).find(|&s| allowed[side][s]).unwrap_or(0);
        let cursors = [first(0, 0), first(1, 1)];
        SelectScreen {
            picks,
            roster,
            allowed,
            caption,
            twelve_only: false,
            filter_hint: None,
            cursors,
            locked: [None, None],
            arcade_cursors: config.preset != RulesetPreset::Faithful1987,
            styles: None,
            dramatic_styles: false,
            preferred_eras: [EraFamily::Sf1Plus; 2],
            cards: [None, None],
            motion: [SideMotion::default(); 2],
            last_moved: 0,
        }
    }

    fn with_style_cards(mut self, config: &MatchConfig) -> Self {
        self.styles = config.era_select_enabled().then_some(config.roster.what_if_styles);
        self
    }

    /// The filter's binding by name (`TAB OR TRIANGLE`), for the hint the
    /// grid shows under it while the filter is available; `None` while the
    /// filter is unbound, and no hint.
    pub fn with_filter_hint(mut self, names: Option<String>) -> Self {
        self.filter_hint = names;
        self
    }

    /// Whether the filter can switch the roster: everyone released, beside
    /// the twelve, on a two-sided select.
    fn filter_available(&self) -> bool {
        self.wide() && self.two_sides()
    }

    pub(super) fn with_preferred_eras(mut self, eras: [EraFamily; 2]) -> Self {
        self.preferred_eras = eras;
        self
    }

    pub(super) fn preferred_eras(&self) -> [EraFamily; 2] {
        self.preferred_eras
    }

    /// The fighters a two-sided select offers: the twelve, then those of
    /// `bonus` the configuration shows, in roster slot order. `bonus` is
    /// the bonus challengers whose wave is released and whose roster slot
    /// is built; they show only with bonus challengers on, and never under
    /// Faithful 1987 or a preset without the full cast.
    fn roster_with(config: &MatchConfig, bonus: &[BonusChallenger]) -> Vec<RosterFighter> {
        let shown = config.roster.bonus_challengers && config.roster.full_cast && config.preset != RulesetPreset::Faithful1987;
        let mut roster: Vec<RosterFighter> = TournamentFighter::ALL.into_iter().map(RosterFighter::from).collect();
        if shown {
            roster.extend(RosterFighter::ALL[12..].iter().copied().filter(|f| f.bonus().is_some_and(|b| bonus.contains(&b))));
        }
        roster
    }

    /// Per side, what `config` and `player_tables` let that side pick of
    /// `roster`: the ban list, the extended data bank's 1987 player tables
    /// (ADR-0014: a boss needs the art pack's poses), and under a preset
    /// without the full cast (Faithful 1987) the 1987 game's own binding,
    /// Ryu for P1 and Ken for P2. A bonus challenger in `roster` has his
    /// table at his own slot already.
    fn allowed(config: &MatchConfig, player_tables: &[TournamentFighter], roster: &[RosterFighter]) -> [Vec<bool>; 2] {
        std::array::from_fn(|side| {
            roster
                .iter()
                .map(|&fighter| match fighter {
                    RosterFighter::Tournament(f) => Self::fighter_available(config, player_tables, side, f),
                    RosterFighter::Bonus(_) => {
                        config.roster.full_cast
                            && config.roster.ban.allows_roster(fighter, side as u8, config.toggles.balanced_roster)
                    }
                })
                .collect()
        })
    }

    pub(super) fn fighter_available(
        config: &MatchConfig,
        player_tables: &[TournamentFighter],
        side: usize,
        fighter: TournamentFighter,
    ) -> bool {
        let bound = config.roster.full_cast || fighter == [TournamentFighter::Ryu, TournamentFighter::Ken][side];
        let playable = fighter.is_shoto() || player_tables.contains(&fighter);
        bound && playable && config.roster.ban.allows(fighter, side as u8, config.toggles.balanced_roster)
    }

    /// Local: P1 and P2 pick at once, from the twelve.
    pub fn local(config: &MatchConfig, player_tables: &[TournamentFighter]) -> Self {
        Self::local_with_bonus(config, player_tables, &[])
    }

    /// Local with the released roster: the twelve and those of `bonus` (the
    /// bonus challengers whose wave is released and whose slot is built)
    /// the configuration shows.
    pub fn local_with_bonus(config: &MatchConfig, player_tables: &[TournamentFighter], bonus: &[BonusChallenger]) -> Self {
        let roster = Self::roster_with(config, bonus);
        let allowed = Self::allowed(config, player_tables, &roster);
        let caption = vec![""; roster.len()];
        Self::open(Picks::Two, roster, allowed, caption, config).with_style_cards(config)
    }

    /// Training: P1's fighter, then the opponent, from the twelve.
    pub fn training(config: &MatchConfig, cpu: bool, player_tables: &[TournamentFighter]) -> Self {
        Self::training_with_bonus(config, cpu, player_tables, &[])
    }

    /// Training: P1's fighter, then the opponent. Against the CPU under
    /// Faithful 1987 the opponent can only be one a flag brings first (the
    /// 1987 one-player game's ladder decides Capcom's CPU;
    /// [`first_opponent_flag`]). Under an overhaul preset the fair CPU plays
    /// the opponent through Player 2's pad (SP21), so he must be a fighter
    /// the 1987 player code runs: Ryu, Ken, a boss in `player_tables` (the
    /// extended data bank's, ADR-0014), or a bonus challenger, whose table
    /// is at his slot. Either way the rest are greyed with `SF1+`. Against
    /// a dummy, any fighter P2 may be. `bonus` is as for
    /// [`Self::local_with_bonus`].
    pub fn training_with_bonus(
        config: &MatchConfig,
        cpu: bool,
        player_tables: &[TournamentFighter],
        bonus: &[BonusChallenger],
    ) -> Self {
        let roster = Self::roster_with(config, bonus);
        let mut allowed = Self::allowed(config, player_tables, &roster);
        let mut caption = vec![""; roster.len()];
        if cpu {
            let fair = config.preset != RulesetPreset::Faithful1987;
            for (slot, fighter) in roster.iter().enumerate() {
                let reachable = match *fighter {
                    RosterFighter::Tournament(f) if fair => allowed[1][slot] && (f.is_shoto() || player_tables.contains(&f)),
                    RosterFighter::Tournament(f) => {
                        first_opponent_flag(f).is_some_and(|flag| config.roster.four_country || flag % 2 == 0)
                    }
                    RosterFighter::Bonus(_) => allowed[1][slot],
                };
                allowed[1][slot] = reachable;
                if !reachable {
                    caption[slot] = "SF1+";
                }
            }
        }
        Self::open(Picks::Sequential { cpu }, roster, allowed, caption, config).with_style_cards(config)
    }

    /// Arcade: under an overhaul preset with the art pack, every fighter
    /// [`Self::allowed`] opens for Player 1; without a boss's 1987 player
    /// table his tile is greyed with `SF1+`.
    pub fn arcade(config: &MatchConfig, player_tables: &[TournamentFighter]) -> Self {
        Self::single(config, player_tables, 0).with_style_cards(config)
    }

    pub(super) fn single(config: &MatchConfig, player_tables: &[TournamentFighter], side: usize) -> Self {
        let roster = Self::roster_with(config, &[]);
        let mut both = Self::allowed(config, player_tables, &roster);
        let allowed = [std::mem::take(&mut both[side]), vec![false; roster.len()]];
        let caption = TournamentFighter::ALL
            .iter()
            .map(|f| if config.roster.full_cast && !f.is_shoto() && !player_tables.contains(f) { "SF1+" } else { "" })
            .collect();
        Self::open(Picks::One, roster, allowed, caption, config)
    }

    pub(super) fn dramatic(config: &MatchConfig, player_tables: &[TournamentFighter], side: usize) -> Self {
        let mut select = Self::single(config, player_tables, side).with_style_cards(config);
        select.dramatic_styles = true;
        select
    }

    pub fn name(&self) -> &'static str {
        "select"
    }

    /// Whether both players pick here (Local).
    pub fn two_players(&self) -> bool {
        self.picks == Picks::Two
    }

    /// The fight this select leads to.
    pub fn kind(&self) -> FightKind {
        match self.picks {
            Picks::Two => FightKind::Local,
            Picks::One => FightKind::Arcade,
            Picks::Sequential { cpu: true } => FightKind::TrainingCpu,
            Picks::Sequential { cpu: false } => FightKind::TrainingDummy,
        }
    }

    /// Whether the screen shows two sides (Local and Training).
    fn two_sides(&self) -> bool {
        self.picks != Picks::One
    }

    /// The side the cursor picks for now: both at once in Local; in
    /// Training P1's until it is locked, then the opponent's.
    fn active_side(&self) -> usize {
        match self.picks {
            Picks::Sequential { .. } if self.locked[0].is_some() => 1,
            _ => 0,
        }
    }

    /// Whether the screen offers more than the twelve, and so has the
    /// roster filter and the full-width frame.
    fn wide(&self) -> bool {
        self.roster.len() > TournamentFighter::ALL.len()
    }

    /// The roster entries on the tiles, in order: everyone, or with the
    /// filter on, the twelve.
    fn shown(&self) -> Vec<usize> {
        (0..self.roster.len()).filter(|&i| !self.twelve_only || self.roster[i].tournament().is_some()).collect()
    }

    /// The fighters on the tiles, in tile order.
    pub fn tiles(&self) -> Vec<RosterFighter> {
        self.shown().into_iter().map(|i| self.roster[i]).collect()
    }

    /// The tile showing roster entry `entry`, if it is shown.
    fn tile_of(&self, entry: usize) -> Option<usize> {
        self.shown().iter().position(|&i| i == entry)
    }

    fn layout(&self) -> Layout {
        if !self.two_sides() {
            ONE_PLAYER
        } else if self.wide() {
            wide_grid(self.shown().len())
        } else {
            TWO_PLAYERS
        }
    }

    /// Tile `slot`'s outline: x, y, width, height.
    pub fn tile_rect(&self, slot: usize) -> (usize, usize, usize, usize) {
        let l = self.layout();
        let (x, y) = (
            l.origin.0 + (slot % l.cols) * l.pitch.0,
            l.origin.1 + (slot / l.cols) * l.pitch.1,
        );
        (x, y, l.tile.0, l.tile.1)
    }

    /// The large frame of `side` (Arcade has only P1's): x, y, width,
    /// height.
    pub fn panel_rect(&self, side: usize) -> (usize, usize, usize, usize) {
        self.layout().panels[side]
    }

    /// Where a tile shows its fighter's name when it has no picture.
    pub fn name_origin(&self, slot: usize) -> (usize, usize) {
        let (x, y, _, h) = self.tile_rect(slot);
        (x + 2, y + h / 2 - 4)
    }

    /// The roster fighter under `side`'s cursor.
    pub fn roster_fighter(&self, side: usize) -> RosterFighter {
        self.roster[self.cursors[side]]
    }

    /// The tournament fighter under `side`'s cursor, on a select that
    /// offers only the twelve (Arcade, World Tour, Dramatic Battle and
    /// Online).
    ///
    /// # Panics
    ///
    /// If the cursor is on a bonus challenger.
    pub fn fighter(&self, side: usize) -> TournamentFighter {
        self.roster_fighter(side).tournament().expect("this select offers only the twelve")
    }

    fn entry_of(&self, fighter: RosterFighter) -> Option<usize> {
        self.roster.iter().position(|&candidate| candidate == fighter)
    }

    pub(super) fn focus(&mut self, fighter: TournamentFighter) {
        if let Some(slot) = self.entry_of(fighter.into()).filter(|&slot| self.may_pick(0, slot)) {
            self.cursors[0] = slot;
            self.motion[0] = SideMotion::default();
        }
    }

    pub(super) fn clear_motion(&mut self) {
        self.motion = [SideMotion::default(); 2];
    }

    pub(super) fn restore_open_style(&mut self, pick: StylePick) {
        if let Some(what_if) = self.styles.filter(|_| self.cards[0].is_some()) {
            if let Some(fighter) = self.roster_fighter(0).tournament() {
                if let Some(card) = StyleCard::from_pick(fighter, pick, what_if) {
                    self.cards[0] = Some(card);
                }
            }
        }
    }

    /// `side`'s locked roster fighter, once picked.
    pub fn roster_locked(&self, side: usize) -> Option<RosterFighter> {
        self.locked[side]
    }

    /// `side`'s locked fighter, once picked, on a select that offers only
    /// the twelve; see [`Self::fighter`].
    pub fn locked(&self, side: usize) -> Option<TournamentFighter> {
        self.locked[side].map(|fighter| fighter.tournament().expect("this select offers only the twelve"))
    }

    /// The locked Style card pick. Presets without a card use their fixed style.
    pub fn locked_style(&self, side: usize) -> Option<StylePick> {
        self.locked[side]?;
        self.cards[side].as_ref().map(StyleCard::pick)
    }

    /// Apply a replicated cursor/lock only through the same eligibility table
    /// used by local input. The session checks the sender's assigned side.
    pub(crate) fn set_remote_pick(&mut self, side: usize, fighter: TournamentFighter, locked: bool, style: Option<StylePick>) -> Option<Transition> {
        self.receive_pick(side, fighter, locked, style, None)
    }

    pub(super) fn set_remote_pick_at(
        &mut self, side: usize, fighter: TournamentFighter, locked: bool, style: Option<StylePick>, frame_no: u32,
    ) -> Option<Transition> {
        self.receive_pick(side, fighter, locked, style, Some(frame_no))
    }

    fn receive_pick(
        &mut self, side: usize, fighter: TournamentFighter, locked: bool, style: Option<StylePick>, frame_no: Option<u32>,
    ) -> Option<Transition> {
        let slot = self.entry_of(fighter.into())?;
        if side >= 2 || !self.may_pick(side, slot) { return None; }
        let card = match (self.styles, locked, style) {
            (Some(what_if), true, Some(pick)) => Some(StyleCard::from_pick(fighter, pick, what_if)?),
            (None, _, None) | (_, false, None) => None,
            _ => return None,
        };
        let before = self.motion_state(side);
        self.cursors[side] = slot;
        self.locked[side] = locked.then_some(fighter.into());
        self.cards[side] = card;
        self.last_moved = side;
        self.update_motion(side, before, frame_no);
        Some(match (self.locked[0], self.locked[1]) {
            (Some(p1), Some(p2)) => Transition::Fighters(p1, p2),
            _ if locked => Transition::Picked(fighter.into()),
            _ => Transition::CursorMoved,
        })
    }

    /// Whether tile `slot`'s fighter is greyed: no side picking now may
    /// pick him.
    pub fn greyed(&self, slot: usize) -> bool {
        let Some(&entry) = self.shown().get(slot) else { return true };
        match self.picks {
            Picks::Two => (0..2).all(|side| !self.allowed[side][entry]),
            _ => !self.allowed[self.active_side()][entry],
        }
    }

    /// Whether `side` may land on, and lock, roster entry `slot` now.
    fn may_pick(&self, side: usize, slot: usize) -> bool {
        self.allowed[side][slot]
    }

    /// The next roster entry `side` may pick from its cursor in steps of
    /// (`dc`, `dr`) across the tiles shown, if any. A cursor whose fighter
    /// the filter hides moves to the first tile it may pick.
    fn next_live(&self, side: usize, dc: isize, dr: isize) -> Option<usize> {
        let shown = self.shown();
        let cols = self.layout().cols;
        let rows = shown.len().div_ceil(cols);
        let Some(at) = self.tile_of(self.cursors[side]) else {
            return shown.iter().copied().find(|&entry| self.may_pick(side, entry));
        };
        let live = |tile: usize| shown.get(tile).copied().filter(|&entry| self.may_pick(side, entry));
        let (mut c, mut r) = ((at % cols) as isize, (at / cols) as isize);
        loop {
            c += dc;
            r += dr;
            if !(0..cols as isize).contains(&c) || !(0..rows as isize).contains(&r) {
                return None;
            }
            if let Some(entry) = live(r as usize * cols + c as usize) {
                return Some(entry);
            }
            if dr != 0 {
                if let Some(entry) = (0..cols).find_map(|cc| live(r as usize * cols + cc)) {
                    return Some(entry);
                }
            }
        }
    }

    /// `side`'s cursor, back from a card or a lock onto a fighter the filter
    /// hides, on the nearest tile shown that it may pick.
    fn to_shown(&mut self, side: usize) {
        let at = self.cursors[side];
        if self.tile_of(at).is_some() {
            return;
        }
        if let Some(entry) =
            self.shown().into_iter().filter(|&entry| self.may_pick(side, entry)).min_by_key(|&entry| entry.abs_diff(at))
        {
            self.cursors[side] = entry;
        }
    }

    /// The roster filter: everyone released, or the twelve. A side still
    /// choosing whose fighter the twelve hide moves to the first tile it
    /// may pick; a side with its card open or its pick locked keeps it.
    fn filter(&mut self) -> Option<Transition> {
        if !self.filter_available() {
            return None;
        }
        self.twelve_only = !self.twelve_only;
        for side in 0..2 {
            let busy = self.locked[side].is_some() || self.cards[side].is_some();
            if !busy && self.tile_of(self.cursors[side]).is_none() {
                if let Some(entry) = self.shown().into_iter().find(|&entry| self.may_pick(side, entry)) {
                    self.cursors[side] = entry;
                }
            }
        }
        Some(Transition::CursorMoved)
    }

    /// One input from the merged menu cursor (Arcade and Training).
    pub fn apply(&mut self, input: MenuInput) -> Option<Transition> {
        self.apply_side(self.input_side(input), input)
    }

    pub(super) fn apply_at(&mut self, input: MenuInput, frame_no: u32) -> Option<Transition> {
        self.apply_side_at(self.input_side(input), input, frame_no)
    }

    fn input_side(&self, input: MenuInput) -> usize {
        let side = self.active_side();
        if side == 1 && self.cards[1].is_none() && input == MenuInput::Back { 0 } else { side }
    }

    /// One input for `side`. Up and down move between rows, left and right
    /// along a row, skipping tiles the side may not pick; confirm or Start
    /// locks; back unlocks, or leaves when nothing is locked; the filter
    /// switches the roster shown.
    pub fn apply_side(&mut self, side: usize, input: MenuInput) -> Option<Transition> {
        self.apply_side_with_clock(side, input, None)
    }

    pub(super) fn apply_side_at(&mut self, side: usize, input: MenuInput, frame_no: u32) -> Option<Transition> {
        self.apply_side_with_clock(side, input, Some(frame_no))
    }

    fn apply_side_with_clock(&mut self, side: usize, input: MenuInput, frame_no: Option<u32>) -> Option<Transition> {
        if side >= 2 {
            return None;
        }
        if input == MenuInput::Filter {
            return self.filter();
        }
        let before = self.motion_state(side);
        let transition = self.apply_side_action(side, input)?;
        self.update_motion(side, before, frame_no);
        Some(transition)
    }

    fn apply_side_action(&mut self, side: usize, input: MenuInput) -> Option<Transition> {
        if side == 1 && self.picks == Picks::One {
            return None;
        }
        if self.locked[side].is_some() {
            return (input == MenuInput::Back).then(|| {
                self.locked[side] = None;
                self.cards[side] = None;
                self.last_moved = side;
                self.to_shown(side);
                Transition::Unpicked
            });
        }
        if let Some(card) = &mut self.cards[side] {
            return match input {
                MenuInput::Confirm | MenuInput::Start => {
                    self.preferred_eras[side] = card.pick().family;
                    Some(self.lock(side))
                }
                MenuInput::Back => {
                    self.cards[side] = None;
                    self.to_shown(side);
                    Some(Transition::Unpicked)
                }
                _ => card.change(input).then_some(Transition::CursorMoved),
            };
        }
        let next = match input {
            MenuInput::Left => self.next_live(side, -1, 0),
            MenuInput::Right => self.next_live(side, 1, 0),
            MenuInput::Up => self.next_live(side, 0, -1),
            MenuInput::Down => self.next_live(side, 0, 1),
            MenuInput::Confirm | MenuInput::Start => {
                // A tile the filter hides is never picked.
                if !self.may_pick(side, self.cursors[side]) || self.tile_of(self.cursors[side]).is_none() {
                    return None;
                }
                // A bonus challenger's card offers his native styles (#349);
                // one with no era list yet locks as he is.
                let fighter = self.roster_fighter(side);
                if let Some(what_if) = self.styles.filter(|&what_if| !roster_listed_families(fighter, what_if).is_empty()) {
                    let open = if self.dramatic_styles { StyleCard::open_dramatic } else { StyleCard::open };
                    self.cards[side] = Some(open(fighter, self.preferred_eras[side], what_if));
                    return Some(Transition::StyleOpened);
                }
                return Some(self.lock(side));
            }
            MenuInput::Back => {
                return (self.locked == [None, None] && self.cards.iter().all(Option::is_none)).then_some(Transition::Back);
            }
            _ => None,
        };
        next.map(|at| {
            self.cursors[side] = at;
            self.last_moved = side;
            Transition::CursorMoved
        })
    }

    fn motion_state(&self, side: usize) -> (usize, bool, bool) {
        (self.cursors[side], self.cards[side].is_some(), self.locked[side].is_some())
    }

    fn update_motion(&mut self, side: usize, before: (usize, bool, bool), frame_no: Option<u32>) {
        if !self.arcade_cursors {
            return;
        }
        let (slot, card, locked) = self.motion_state(side);
        let (old_slot, had_card, was_locked) = before;
        let motion = &mut self.motion[side];
        let moved = slot != old_slot;
        if moved || card != had_card || locked != was_locked {
            motion.moved_at = if moved { frame_no } else { None };
            motion.latch = if locked && (moved || !was_locked) {
                frame_no.map(StyleLatch::Lock)
            } else if card && !had_card {
                frame_no.map(StyleLatch::Open)
            } else {
                None
            };
        }
    }

    pub(super) fn mark_external_lock(&mut self, frame_no: u32) {
        if self.arcade_cursors {
            self.motion[0] = SideMotion { moved_at: None, latch: Some(StyleLatch::Lock(frame_no)) };
        }
    }

    fn lock(&mut self, side: usize) -> Transition {
        let fighter = self.roster_fighter(side);
        if self.picks == Picks::One && self.cards[side].is_none() {
            return Transition::Fighter(fighter);
        }
        self.locked[side] = Some(fighter);
        self.last_moved = side;
        match (self.picks, self.locked) {
            (Picks::One, _) => Transition::Fighter(fighter),
            (_, [Some(p1), Some(p2)]) => Transition::Fighters(p1, p2),
            _ => Transition::Picked(fighter),
        }
    }

    /// The select in the front end's framed style: `PLAYER SELECT` in the
    /// ROM's header font inside the gold frame, the large frames, the
    /// tiles, and the names in the ROM's 8×8 font.
    pub fn render(&self, font: &RomFont<'_>, art: &SelectArt) -> Frame {
        self.render_with_title(font, art, 0, 0)
    }

    pub(super) fn render_with_title(
        &self, font: &RomFont<'_>, art: &SelectArt, frame_no: u32, title_offset: usize,
    ) -> Frame {
        self.render_named_with_title(font, art, "PLAYER SELECT", frame_no, None, title_offset)
    }

    pub(super) fn render_named_with_title(
        &self,
        font: &RomFont<'_>,
        art: &SelectArt,
        title: &str,
        frame_no: u32,
        single_cursor: Option<(usize, bool)>,
        title_offset: usize,
    ) -> Frame {
        let mut frame = if self.filter_available() {
            let hint = match &self.filter_hint {
                Some(names) if self.twelve_only => format!("{names}: SHOW EVERYONE"),
                Some(names) => format!("{names}: SHOW THE TWELVE"),
                None => String::new(),
            };
            framed_wide_at(font, title, &hint, title_offset)
        } else {
            framed_at(font, title, "", title_offset)
        };
        let argb = &mut frame.argb;
        let gold = font.pen(ink::GOLD_A, 2);
        let cursor_color = if self.arcade_cursors {
            cursor::COLORS
        } else {
            [font.pen(ink::YELLOW, 0), font.pen(ink::P2_BLUE, 2)]
        };
        let side_ink = [ink::YELLOW, ink::P2_BLUE];
        let sides = if self.two_sides() { 2 } else { 1 };
        // Solo pickers store their cursor in slot zero even when 2P is choosing.
        let (single_player, single_locked) = single_cursor
            .filter(|_| self.arcade_cursors)
            .unwrap_or((0, false));
        let player = |side| if self.two_sides() { side } else { single_player };
        let locked = |side: usize| self.locked[side].is_some() || (side == 0 && single_locked);

        // The large frames: each side's fighter at the bust's own size,
        // centred (Local: P1 mirrored to face P2, as on the VS screen). A
        // locked side's frame is drawn in its colour, twice as thick.
        for side in 0..sides {
            let (px, py, pw, ph) = self.panel_rect(side);
            let locked = locked(side);
            let color = if locked { cursor_color[player(side)] } else { gold };
            for i in 0..if locked { 2 } else { 1 } {
                outline(argb, px + i, py + i, pw - 2 * i, ph - 2 * i, color);
            }
            let shown = self.roster_fighter(side);
            match art.bust(shown) {
                Some(b) => {
                    // The ROM's busts face left: P1's turns to face P2. An
                    // art-pack bust faces right, so it turns on P2 instead.
                    let face_right = self.two_sides() && side == 0;
                    let facing = (face_right != art.bust_faces_right(shown)).then(|| art.turned_bust(shown)).flatten();
                    let b = facing.as_ref().unwrap_or(b);
                    let (sx, sy) = (
                        (b.width as isize - (pw - 4) as isize) / 2,
                        (b.height as isize - (ph - 4) as isize) / 2,
                    );
                    let area = (px + 2, py + 2, pw - 4, ph - 4);
                    if let Some(cue) = MoveCue::read(self.motion[side].moved_at, frame_no) {
                        cue.portrait(argb, area, &portrait(b), (sx, sy), player(side));
                    } else {
                        blit_window(argb, area.0, area.1, area.2, area.3, &portrait(b), sx, sy);
                    }
                }
                None => {
                    let name = shown.name().to_ascii_uppercase();
                    font.text_px(argb, px + (pw - 8 * name.len()) / 2, py + ph / 2 - 4, &name, ink::BLUE);
                }
            }
            if !locked {
                if let Some(card) = &self.cards[side] {
                    card.render(argb, font, self.panel_rect(side), side_ink[side], frame_no);
                }
            }
            if let Some(latch) = self.motion[side].latch {
                latch.paint(argb, self.panel_rect(side), player(side), frame_no);
            }
        }

        // Who is on which fighter: under the frame in Arcade; between the
        // two frames in Local and Training, with VS in the header font.
        if self.two_sides() {
            let (mid_l, mid_r) = (self.panel_rect(0).0 + self.panel_rect(0).2, self.panel_rect(1).0);
            let centre = |len: usize| mid_l + (mid_r - mid_l - 8 * len) / 2;
            let labels = match self.picks {
                Picks::Sequential { cpu: true } => ["P1", "CPU"],
                Picks::Sequential { cpu: false } => ["P1", "DUMMY"],
                _ => ["P1", "P2"],
            };
            for side in 0..2 {
                let name = self.roster_fighter(side).name().to_ascii_uppercase();
                let y = [36, 92][side];
                let label = labels[side];
                if self.arcade_cursors && matches!(label, "P1" | "P2") {
                    fallback_text(argb, (mid_l + mid_r) / 2 - 3, y + 1,
                        ["1P", "2P"][side], cursor::LABEL_LIGHT[side], 1);
                } else {
                    font.text_px(argb, centre(label.len()), y, label, side_ink[side]);
                }
                let color = if self.locked[side].is_some() { side_ink[side] } else { ink::BLUE };
                font.text_px(argb, centre(name.len()), y + 12, &name, color);
                if let Some(card) = &self.cards[side] {
                    render_badge(argb, mid_l, y + 22, mid_r - mid_l, card.pick(), font.pen(side_ink[side], 0));
                }
            }
            let vs_row = if self.styles.is_some() { 9 } else { 8 };
            font.header(argb, (mid_l + mid_r) / 16 - 2, vs_row, "VS", ink::BLUE);
        } else {
            let (px, py, pw, ph) = self.panel_rect(0);
            let name = self.roster_fighter(0).name().to_ascii_uppercase();
            font.text_px(argb, px, py + ph + 12, &name, ink::BLUE);
            if let Some(card) = &self.cards[0] {
                render_badge(argb, px, py + ph + 24, pw, card.pick(), font.pen(side_ink[0], 0));
            }
        }

        // The tiles: windows onto the stance in Local and Training (ADR-0031),
        // onto the bust's face in the one-player pickers (until BC2b, #350).
        for (slot, entry) in self.shown().into_iter().enumerate() {
            let fighter = self.roster[entry];
            let (x, y, w, h) = self.tile_rect(slot);
            let greyed = self.greyed(slot);
            outline(argb, x, y, w, h, if greyed { font.pen(ink::DIM, 2) } else { gold });
            let (iw, ih) = (w - 2, h - 2);
            let drawn = if self.two_sides() {
                art.stance(fighter).map(|s| stance_window(argb, (x + 1, y + 1, iw, ih), s)).is_some()
            } else {
                art.bust(fighter)
                    .map(|b| match art.bust_faces_right(fighter) {
                        true => face_window(argb, (x + 1, y + 1, iw, ih), &b.mirrored()),
                        false => face_window(argb, (x + 1, y + 1, iw, ih), b),
                    })
                    .is_some()
            };
            if !drawn {
                let name: String = fighter.name().to_ascii_uppercase().chars().take(iw / 8).collect();
                let (nx, ny) = self.name_origin(slot);
                font.text_px(argb, nx, ny, &name, if greyed { ink::DIM } else { ink::BLUE });
            }
            if greyed {
                darken(argb, x + 1, y + 1, iw, ih);
                let caption = self.caption[entry];
                font.text_px(argb, x + w - 2 - 8 * caption.len(), y + h - 10, caption, ink::YELLOW);
            }
        }

        // Training shows the opponent's cursor once P1's fighter is locked;
        // a cursor whose fighter the filter hides is not drawn.
        let visible = if self.picks == Picks::Two { sides } else { self.active_side() + 1 };
        let tiles = [0, 1].map(|side| self.tile_of(self.cursors[side]));
        let shared = visible == 2 && tiles[0].is_some() && tiles[0] == tiles[1];
        let bright = (frame_no / 15) % 2 == 0;
        for side in 0..visible {
            let Some(tile) = tiles[side] else { continue };
            let (x, y, w, h) = self.tile_rect(tile);
            if self.arcade_cursors {
                let cue = MoveCue::read(self.motion[side].moved_at, frame_no);
                cursor::draw(argb, (x, y, w, h), player(side), shared, bright || locked(side), cue);
                continue;
            }
            let inset = if side == 1 && shared { 2 } else { 0 };
            let width = if locked(side) { 2 } else { 1 };
            for i in inset..inset + width {
                outline(argb, x + i, y + i, w - 2 * i, h - 2 * i, cursor_color[side]);
            }
        }
        frame
    }
}

fn portrait(b: &Bust) -> SelectPortrait<'_> {
    SelectPortrait {
        argb: &b.argb,
        width: b.width,
        height: b.height,
    }
}

/// A window onto the bust's face: centred across, its middle 40% of the
/// way down the bust.
fn face_window(argb: &mut [u32], (x, y, w, h): (usize, usize, usize, usize), b: &Bust) {
    let sx = (b.width as isize - w as isize) / 2;
    let sy = (b.height as isize * 2 / 5 - h as isize / 2).max(0);
    blit_window(argb, x, y, w, h, &portrait(b), sx, sy);
}

/// Rows of the tile above the stance's top: the head clears the outline.
const STANCE_TOP: isize = 2;

/// A window onto the stance (ADR-0031): centred across on the head, the
/// head's top two pixels below the window's top. Where the stance draws
/// nothing the tile stays as it is.
fn stance_window(argb: &mut [u32], (x, y, w, h): (usize, usize, usize, usize), s: &Stance) {
    let sx = s.head_x() as isize - w as isize / 2;
    for dy in 0..h {
        let py = dy as isize - STANCE_TOP;
        if py < 0 || py as usize >= s.height || y + dy >= HEIGHT {
            continue;
        }
        for dx in 0..w {
            let px = sx + dx as isize;
            if px < 0 || px as usize >= s.width || x + dx >= WIDTH {
                continue;
            }
            let p = s.argb[py as usize * s.width + px as usize];
            if p >> 24 != 0 {
                argb[(y + dy) * WIDTH + x + dx] = p;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MenuInput::{Back, Confirm, Left, Right};
    use TournamentFighter::{Ken, Ryu};

    use crate::roster::BanFormat;
    use BonusChallenger::{Bison, EvilRyu};

    const WAVE_1: [BonusChallenger; 2] = BonusChallenger::WAVE_1;

    fn released(config: &MatchConfig) -> SelectScreen {
        SelectScreen::local_with_bonus(config, &TournamentFighter::ALL, &WAVE_1)
    }

    fn tournament() -> Vec<RosterFighter> {
        TournamentFighter::ALL.into_iter().map(RosterFighter::from).collect()
    }

    #[test]
    fn the_twelve_keep_todays_two_sided_layout() {
        for select in [
            SelectScreen::local(&MatchConfig::default(), &TournamentFighter::ALL),
            SelectScreen::training(&MatchConfig::default(), true, &TournamentFighter::ALL),
            // A wave released but bonus challengers off: still the twelve.
            SelectScreen::local_with_bonus(
                &MatchConfig::from_preset(RulesetPreset::ClassicCompetitive),
                &TournamentFighter::ALL,
                &WAVE_1,
            ),
        ] {
            assert_eq!(select.tiles(), tournament());
            assert_eq!(select.layout(), TWO_PLAYERS);
            assert_eq!(select.tile_rect(0), (48, 136, 46, 30));
            assert_eq!(select.tile_rect(11), (48 + 5 * 48, 168, 46, 30));
            assert_eq!(select.panel_rect(1), (234, 28, 102, 102));
        }
    }

    #[test]
    fn a_released_wave_adds_evil_ryu_then_bison_after_the_twelve_in_a_seven_by_two_grid() {
        // Given out of order: the tiles still follow roster slot order.
        let select = SelectScreen::local_with_bonus(&MatchConfig::default(), &TournamentFighter::ALL, &[Bison, EvilRyu]);
        let mut expected = tournament();
        expected.extend([RosterFighter::from(EvilRyu), Bison.into()]);
        assert_eq!(select.tiles(), expected);
        let layout = select.layout();
        assert_eq!((layout.cols, layout.tile, layout.pitch), (7, (46, 30), (48, 32)));
        assert_eq!(select.tile_rect(0), (25, 136, 46, 30));
        assert_eq!(select.tile_rect(13), (25 + 6 * 48, 168, 46, 30));
        // Today's 102-pixel frames at the full-width frame's sides.
        assert_eq!(select.panel_rect(0), (20, 28, 102, 102));
        assert_eq!(select.panel_rect(1), (262, 28, 102, 102));
        // The grid sits inside the full-width frame (8..376).
        assert!(select.tile_rect(0).0 >= 16 && select.tile_rect(13).0 + 46 <= 368);
        // Training is laid out the same.
        let training = SelectScreen::training_with_bonus(&MatchConfig::default(), false, &TournamentFighter::ALL, &WAVE_1);
        assert_eq!(training.tiles(), expected);
        assert_eq!(training.layout(), layout);
    }

    #[test]
    fn faithful_1987_and_the_setting_off_never_show_bonus_challengers() {
        let mut off = MatchConfig::default();
        off.roster.bonus_challengers = false;
        for config in [MatchConfig::from_preset(RulesetPreset::Faithful1987), off] {
            assert_eq!(released(&config).tiles(), tournament());
            let training = SelectScreen::training_with_bonus(&config, false, &TournamentFighter::ALL, &WAVE_1);
            assert_eq!(training.tiles(), tournament());
            assert_eq!(released(&config).clone().apply_side(0, MenuInput::Filter), None, "no filter");
        }
        // A fighter whose slot is not built is not offered at all.
        let only_bison = SelectScreen::local_with_bonus(&MatchConfig::default(), &TournamentFighter::ALL, &[Bison]);
        assert_eq!(only_bison.tiles().len(), 13);
        assert!(!only_bison.tiles().contains(&EvilRyu.into()));
    }

    #[test]
    fn the_filter_switches_between_everyone_released_and_the_twelve() {
        let mut select = released(&MatchConfig::default());
        assert_eq!(select.tiles().len(), 14, "the screen opens on everyone");
        // P2 walks onto Bison, the last tile.
        for input in [MenuInput::Down, MenuInput::Right, MenuInput::Right, MenuInput::Right, MenuInput::Right, MenuInput::Right] {
            assert_eq!(select.apply_side(1, input), Some(Transition::CursorMoved));
        }
        assert_eq!(select.roster_fighter(1), Bison.into());
        assert_eq!(select.apply_side(0, MenuInput::Filter), Some(Transition::CursorMoved));
        assert_eq!(select.tiles(), tournament());
        assert_eq!(select.layout().cols, 6, "6x2 for the twelve");
        // The frames stay where they were; the twelve's grid is centred.
        assert_eq!(select.panel_rect(0), (20, 28, 102, 102));
        assert_eq!(select.tile_rect(0), (49, 136, 46, 30));
        // P2's cursor left the hidden Bison for the first tile it may pick.
        assert_eq!(select.roster_fighter(1), TournamentFighter::Ryu.into());
        assert_eq!(select.roster_fighter(0), TournamentFighter::Ryu.into());
        assert_eq!(select.apply_side(1, MenuInput::Filter), Some(Transition::CursorMoved));
        assert_eq!(select.tiles().len(), 14);
        // The one-player pickers have no filter.
        let mut arcade = SelectScreen::arcade(&MatchConfig::default(), &TournamentFighter::ALL);
        assert_eq!(arcade.apply(MenuInput::Filter), None);
    }

    #[test]
    fn a_locked_bonus_challenger_stays_locked_when_the_filter_hides_him() {
        let mut select = released(&MatchConfig::default());
        for input in [MenuInput::Down, MenuInput::Right, MenuInput::Right, MenuInput::Right, MenuInput::Right, MenuInput::Right] {
            select.apply_side(0, input);
        }
        assert_eq!(select.roster_fighter(0), EvilRyu.into());
        assert_eq!(select.apply_side(0, MenuInput::Confirm), Some(Transition::StyleOpened));
        assert_eq!(select.apply_side(0, MenuInput::Confirm), Some(Transition::Picked(EvilRyu.into())));
        select.apply_side(0, MenuInput::Filter);
        assert_eq!(select.roster_locked(0), Some(EvilRyu.into()));
        assert_eq!(select.roster_fighter(0), EvilRyu.into());
        assert_eq!(select.apply_side(1, MenuInput::Confirm), Some(Transition::StyleOpened));
        assert_eq!(
            select.apply_side(1, MenuInput::Confirm),
            Some(Transition::Fighters(EvilRyu.into(), TournamentFighter::Ken.into()))
        );
    }

    #[test]
    fn a_wave_1_challenger_opens_a_card_of_his_two_native_styles_and_locks_with_the_one_chosen() {
        use crate::era::{EraFamily, Loadout, Revision, StylePick};
        let mut select = released(&MatchConfig::default());
        for input in [MenuInput::Down, Right, Right, Right, Right, Right] {
            select.apply_side(0, input);
        }
        assert_eq!(select.apply_side(0, Confirm), Some(Transition::StyleOpened));
        let card = select.cards[0].as_ref().expect("Evil Ryu has a card");
        assert_eq!(card.pick(), StylePick::for_revision(Revision::Sf1Plus, Loadout::Standard));
        // Right turns the era to SF1, and Confirm locks him in it.
        assert_eq!(select.apply_side(0, Right), Some(Transition::CursorMoved));
        assert_eq!(select.apply_side(0, Confirm), Some(Transition::Picked(EvilRyu.into())));
        let pick = select.locked_style(0).expect("a locked bonus pick carries its style");
        assert_eq!((pick.family, pick.revision, pick.loadout), (EraFamily::Sf1987, Revision::Arcade1987, Loadout::Standard));

        // Bison, reached from Ken's side, locks in SF1+.
        select.apply_side(1, MenuInput::Down);
        while select.roster_fighter(1) != Bison.into() {
            assert!(select.apply_side(1, Right).is_some());
        }
        assert_eq!(select.apply_side(1, Confirm), Some(Transition::StyleOpened));
        assert_eq!(select.apply_side(1, Confirm), Some(Transition::Fighters(EvilRyu.into(), Bison.into())));
        assert_eq!(select.locked_style(1).map(|p| p.family), Some(EraFamily::Sf1Plus));
    }

    #[test]
    fn backing_out_onto_a_tile_the_filter_hides_moves_to_the_nearest_shown_tile_and_a_hidden_tile_is_never_picked() {
        let to_evil_ryu = |select: &mut SelectScreen| {
            for input in [MenuInput::Down, Right, Right, Right, Right, Right] {
                select.apply_side(0, input);
            }
            assert_eq!(select.roster_fighter(0), EvilRyu.into());
        };
        // Locked, hidden, then unlocked.
        let mut select = released(&MatchConfig::default());
        to_evil_ryu(&mut select);
        select.apply_side(0, Confirm);
        assert_eq!(select.apply_side(0, Confirm), Some(Transition::Picked(EvilRyu.into())));
        select.apply_side(0, MenuInput::Filter);
        assert_eq!(select.apply_side(0, Back), Some(Transition::Unpicked));
        assert_eq!(select.roster_fighter(0), TournamentFighter::Sagat.into(), "the nearest shown tile");
        assert_eq!(select.apply_side(0, Confirm), Some(Transition::StyleOpened));
        assert_eq!(select.apply_side(0, Confirm), Some(Transition::Picked(TournamentFighter::Sagat.into())));

        // His card open, hidden, then closed.
        let mut select = released(&MatchConfig::default());
        to_evil_ryu(&mut select);
        assert_eq!(select.apply_side(0, Confirm), Some(Transition::StyleOpened));
        select.apply_side(0, MenuInput::Filter);
        assert_eq!(select.apply_side(0, Back), Some(Transition::Unpicked));
        assert_eq!(select.roster_fighter(0), TournamentFighter::Sagat.into());

        // Confirm refuses a hidden tile, wherever the cursor is left.
        let mut select = released(&MatchConfig::default());
        to_evil_ryu(&mut select);
        select.twelve_only = true;
        assert_eq!(select.apply_side(0, Confirm), None);
        assert_eq!(select.apply_side(0, MenuInput::Start), None);
        assert!(select.cards[0].is_none() && select.locked[0].is_none());
    }

    #[test]
    fn the_cursor_follows_roster_order_onto_the_bonus_tiles_and_skips_banned_ones() {
        let mut select = released(&MatchConfig::default());
        let mut seen = vec![select.roster_fighter(0)];
        select.apply_side(0, MenuInput::Down);
        seen.push(select.roster_fighter(0));
        while select.apply_side(0, MenuInput::Right).is_some() {
            seen.push(select.roster_fighter(0));
        }
        let gen = TournamentFighter::Gen;
        assert_eq!(seen[1], gen.into());
        assert_eq!(seen.last(), Some(&RosterFighter::from(Bison)));
        assert_eq!(&seen[seen.len() - 3..], &[TournamentFighter::Sagat.into(), EvilRyu.into(), Bison.into()]);
        // Up from Evil Ryu (bottom row, sixth column) reaches Mike above him.
        select.apply_side(0, MenuInput::Left);
        assert_eq!(select.apply_side(0, MenuInput::Up), Some(Transition::CursorMoved));
        assert_eq!(select.roster_fighter(0), TournamentFighter::Mike.into());

        // Standard Tournament bans Sagat: from Adon, P2's Right skips him
        // onto Evil Ryu.
        let mut config = MatchConfig::default();
        config.roster.ban = BanFormat::StandardTournament;
        let mut banned = released(&config);
        assert!(banned.greyed(11), "Sagat greyed");
        assert!(!banned.greyed(12) && !banned.greyed(13));
        banned.apply_side(1, MenuInput::Down); // Ken to Birdie
        banned.apply_side(1, MenuInput::Right);
        banned.apply_side(1, MenuInput::Right);
        assert_eq!(banned.roster_fighter(1), TournamentFighter::Adon.into());
        banned.apply_side(1, MenuInput::Right);
        assert_eq!(banned.roster_fighter(1), EvilRyu.into());
    }

    #[test]
    fn training_keeps_its_sequential_picks_with_the_released_roster() {
        for cpu in [false, true] {
            let mut select =
                SelectScreen::training_with_bonus(&MatchConfig::default(), cpu, &TournamentFighter::ALL, &WAVE_1);
            assert!(!select.greyed(12) && !select.greyed(13), "cpu={cpu}");
            select.apply(MenuInput::Down);
            for _ in 0..5 {
                select.apply(MenuInput::Right);
            }
            assert_eq!(select.roster_fighter(0), EvilRyu.into());
            assert_eq!(select.apply(MenuInput::Confirm), Some(Transition::StyleOpened), "his card opens");
            assert_eq!(select.apply(MenuInput::Confirm), Some(Transition::Picked(EvilRyu.into())));
            // The same cursor now picks the opponent.
            select.apply(MenuInput::Down);
            while select.apply(MenuInput::Right).is_some() {}
            assert_eq!(select.roster_fighter(1), Bison.into());
            assert_eq!(select.apply(MenuInput::Confirm), Some(Transition::StyleOpened));
            assert_eq!(select.apply(MenuInput::Confirm), Some(Transition::Fighters(EvilRyu.into(), Bison.into())));
        }
    }

    #[test]
    fn rapid_reversals_replace_the_moved_side_and_style_input_has_its_own_cue() {
        let mut select = SelectScreen::local(&MatchConfig::default(), &[]);
        assert_eq!(select.apply_side_at(0, Right, 10), Some(Transition::CursorMoved));
        assert_eq!(select.apply_side_at(1, Left, 10), Some(Transition::CursorMoved));
        assert_eq!(select.motion.map(|side| side.moved_at), [Some(10); 2]);

        assert_eq!(select.apply_side_at(1, Left, 11), None);
        assert_eq!(select.motion.map(|side| side.moved_at), [Some(10); 2]);
        assert_eq!(select.apply_side_at(0, Left, 12), Some(Transition::CursorMoved));
        assert_eq!(select.motion.map(|side| side.moved_at), [Some(12), Some(10)]);
        assert!(MoveCue::read(select.motion[0].moved_at, 16).is_some());
        assert!(MoveCue::read(select.motion[1].moved_at, 16).is_none());

        assert_eq!(select.apply_side_at(0, Confirm, 13), Some(Transition::StyleOpened));
        assert_eq!(select.motion[0].moved_at, None);
        assert_eq!(select.motion[0].latch, Some(StyleLatch::Open(13)));
        assert_eq!(select.apply_side_at(0, Right, 14), Some(Transition::CursorMoved));
        assert_eq!(select.motion[0].latch, Some(StyleLatch::Open(13)));
        assert_eq!(select.motion[0].moved_at, None);
        assert_eq!(select.apply_side_at(0, Back, 15), Some(Transition::Unpicked));
        assert_eq!(select.motion[0], SideMotion::default());
    }

    #[test]
    fn replicated_picks_only_start_motion_when_the_received_side_changes() {
        let mut select = SelectScreen::local(&MatchConfig::default(), &[]);
        assert_eq!(select.set_remote_pick_at(1, Ryu, false, None, 10), Some(Transition::CursorMoved));
        assert_eq!(select.motion[1].moved_at, Some(10));
        assert_eq!(select.set_remote_pick_at(1, Ryu, false, None, 12), Some(Transition::CursorMoved));
        assert_eq!(select.motion[1].moved_at, Some(10));
        assert_eq!(select.set_remote_pick_at(1, Ken, true, None, 13), None);
        assert_eq!(select.fighter(1), Ryu);
        let style = Some(StylePick::default());
        assert_eq!(select.set_remote_pick_at(1, Ryu, true, style, 14), Some(Transition::Picked(Ryu.into())));
        assert_eq!(select.set_remote_pick_at(1, Ryu, true, style, 15), Some(Transition::Picked(Ryu.into())));
        assert_eq!(select.motion[1].latch, Some(StyleLatch::Lock(14)));
        assert_eq!(select.motion[0], SideMotion::default());

        let mut fresh = SelectScreen::local(&MatchConfig::default(), &[]);
        assert_eq!(fresh.set_remote_pick(1, Ryu, true, style), Some(Transition::Picked(Ryu.into())));
        assert_eq!(fresh.motion[1], SideMotion::default());
    }
}
