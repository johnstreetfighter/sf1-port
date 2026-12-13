//! The three spinners inside a Character Select portrait.

use sf_video::compositor::{fallback_text, ink, outline, RomFont};
use sf_video::render::WIDTH;

use crate::dramatic::DramaticRules;
use crate::era::{
    loadouts, roster_listed_families, roster_listed_revisions, EraFamily, Loadout, Revision, StylePick,
};
use crate::roster::{MenuInput, RosterFighter, TournamentFighter};


const ERA_ORDER: [EraFamily; 9] = [
    EraFamily::Sf1Plus,
    EraFamily::Sf2,
    EraFamily::SfZ,
    EraFamily::Sf3,
    EraFamily::Sf4,
    EraFamily::Sf5,
    EraFamily::Sf6,
    EraFamily::Kessen,
    EraFamily::Sf1987,
];
const ADVANCE: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum StyleLatch {
    Open(u32),
    Lock(u32),
}

impl StyleLatch {
    pub(super) fn paint(self, argb: &mut [u32], (x, y, w, h): (usize, usize, usize, usize), side: usize, frame: u32) {
        let rail = [0xffca_d8ff, 0xffff_d2bc][side];
        match self {
            Self::Open(start) => {
                let age = frame.wrapping_sub(start) as usize;
                if age >= 7 {
                    return;
                }
                let row = &mut argb[(y + 7 + 14 * age) * WIDTH + x..][..w];
                row[3..5].fill(rail);
                row[w - 4..w - 2].fill(rail);
                for pixel in &mut row[5..w - 4] {
                    // A pale 18% pass leaves the current values legible.
                    let source = *pixel;
                    *pixel = [16, 8, 0].into_iter().zip([220, 230, 255]).fold(0xff00_0000, |color, (shift, ink)| {
                        let value = ((source >> shift & 0xff) * 82 + ink * 18) / 100;
                        color | (value << shift)
                    });
                }
            }
            Self::Lock(start) => {
                let age = frame.wrapping_sub(start) as usize;
                if age >= 8 {
                    return;
                }
                let top = 2 + (14 * age).min(h - 10);
                for dy in top..top + 5 {
                    let row = &mut argb[(y + dy) * WIDTH + x..][..w];
                    row[..2].fill(rail);
                    row[w - 2..].fill(rail);
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct StyleCard {
    fighter: RosterFighter,
    what_if: bool,
    dramatic: bool,
    families: Vec<EraFamily>,
    revisions: Vec<Revision>,
    loadouts: Vec<Loadout>,
    pick: StylePick,
    row: usize,
}

impl StyleCard {
    pub(super) fn from_pick(
        fighter: TournamentFighter,
        pick: StylePick,
        what_if: bool,
    ) -> Option<Self> {
        if !pick.available_for(fighter, what_if) {
            return None;
        }
        let mut card = Self::open(fighter, pick.family, what_if);
        card.set_revision(pick.revision);
        card.pick = pick;
        Some(card)
    }

    pub(super) fn open(fighter: impl Into<RosterFighter>, preferred: EraFamily, what_if: bool) -> Self {
        Self::with_mode(fighter.into(), preferred, what_if, false)
    }

    pub(super) fn open_dramatic(fighter: impl Into<RosterFighter>, preferred: EraFamily, what_if: bool) -> Self {
        Self::with_mode(fighter.into(), preferred, what_if, true)
    }

    fn with_mode(fighter: RosterFighter, preferred: EraFamily, what_if: bool, dramatic: bool) -> Self {
        let available = roster_listed_families(fighter, what_if);
        let families: Vec<_> = ERA_ORDER
            .into_iter()
            .filter(|family| available.contains(family)
                && (!dramatic || !Self::revisions_for(fighter, *family, what_if, true).is_empty()))
            .collect();
        let family = if families.contains(&preferred) {
            preferred
        } else {
            EraFamily::Sf1Plus
        };
        let revisions = Self::revisions_for(fighter, family, what_if, dramatic);
        let revision = *revisions
            .last()
            .expect("an available era has a flagship revision");
        let loadouts = Self::loadouts_for(revision, dramatic);
        let pick = StylePick::for_revision(revision, loadouts[0]);
        Self {
            fighter,
            what_if,
            dramatic,
            families,
            revisions,
            loadouts,
            pick,
            row: 0,
        }
    }

    pub(super) fn pick(&self) -> StylePick {
        self.pick
    }

    fn row_lengths(&self) -> [usize; 3] {
        [
            self.families.len(),
            self.revisions.len(),
            self.loadouts.len(),
        ]
    }

    pub(super) fn change(&mut self, input: MenuInput) -> bool {
        let delta = match input {
            MenuInput::Left | MenuInput::Up => -1,
            MenuInput::Right | MenuInput::Down => 1,
            _ => return false,
        };
        if matches!(input, MenuInput::Up | MenuInput::Down) {
            let lengths = self.row_lengths();
            let next = (1..3)
                .map(|step| (self.row as isize + delta * step).rem_euclid(3) as usize)
                .find(|&row| lengths[row] > 1);
            if let Some(row) = next {
                self.row = row;
                return true;
            }
            return false;
        }
        match self.row {
            0 => {
                let family = cycle(&self.families, self.pick.family, delta);
                self.revisions = Self::revisions_for(self.fighter, family, self.what_if, self.dramatic);
                self.set_revision(
                    *self
                        .revisions
                        .last()
                        .expect("an available era has a flagship revision"),
                );
            }
            1 => self.set_revision(cycle(&self.revisions, self.pick.revision, delta)),
            _ => self.pick.loadout = cycle(&self.loadouts, self.pick.loadout, delta),
        }
        true
    }

    fn revisions_for(fighter: RosterFighter, family: EraFamily, what_if: bool, dramatic: bool) -> Vec<Revision> {
        let mut revisions = roster_listed_revisions(fighter, family, what_if);
        if dramatic {
            revisions.retain(|&revision| DramaticRules::supports_style(revision));
        }
        revisions
    }

    fn loadouts_for(revision: Revision, dramatic: bool) -> Vec<Loadout> {
        let mut choices = loadouts(revision);
        if dramatic {
            choices.truncate(1);
        }
        choices
    }

    fn set_revision(&mut self, revision: Revision) {
        self.loadouts = Self::loadouts_for(revision, self.dramatic);
        self.pick = StylePick::for_revision(revision, self.loadouts[0]);
    }

    /// The labelless card (#334) low in `panel`, the side's large frame: a
    /// backing tinted in the side's colour over the portrait's lower part
    /// only, a border and a gem clasp in that colour, and the three values
    /// between their arrows, the era's with a pip per listed era under it.
    /// The active row is gold, flashing, and underlined.
    pub(super) fn render(
        &self,
        argb: &mut [u32],
        font: &RomFont<'_>,
        panel: (usize, usize, usize, usize),
        side_ink: u8,
        frame: u32,
    ) {
        self.draw(argb, panel, CardInk::new(font, side_ink), frame);
    }

    fn values(&self) -> [&'static str; 3] {
        [self.pick.family.name(), revision_label(self.pick.revision), loadout_label(self.pick)]
    }

    fn draw(&self, argb: &mut [u32], panel: (usize, usize, usize, usize), ink: CardInk, frame: u32) {
        self.draw_with_values(argb, panel, ink, frame, self.values());
    }

    fn draw_with_values(
        &self,
        argb: &mut [u32],
        panel: (usize, usize, usize, usize),
        ink: CardInk,
        frame: u32,
        values: [&str; 3],
    ) {
        let rect @ (cx, cy, cw, ch) = card_rect(panel);
        // The backing: an eighth of the portrait's brightness, a sixth of
        // the side's colour in it.
        for yy in cy..cy + ch {
            for p in &mut argb[yy * WIDTH + cx..yy * WIDTH + cx + cw] {
                let under = *p;
                *p = [16, 8, 0].into_iter().fold(0xff00_0000, |colour, shift| {
                    let v = ((under >> shift & 0xff) / 8 * 5 + (ink.side >> shift & 0xff)) / 6;
                    colour | (v << shift)
                });
            }
        }
        outline(argb, cx, cy, cw, ch, ink.side);
        gem(argb, cx + cw / 2, cy, ink);
        let lengths = self.row_lengths();
        let bright = (frame / FLASH) % 2 == 0;
        for (i, (value, row_y)) in values.into_iter().zip(row_tops(cy)).enumerate() {
            let active = self.row == i;
            let colour = match (active, bright) {
                (true, true) => ink.gold,
                (true, false) => ink.gold_dim,
                _ if lengths[i] > 1 => ink.light,
                _ => ink.dim,
            };
            let text_w = ADVANCE * value.chars().count();
            let vx = cx + (cw - text_w) / 2;
            fallback_text(argb, vx, row_y, value, colour, 1);
            if lengths[i] > 1 {
                fallback_text(argb, vx - ARROW_GAP, row_y, "<", colour, 1);
                fallback_text(argb, vx + text_w + ARROW_GAP - ADVANCE, row_y, ">", colour, 1);
            }
            if active {
                let (x0, x1) = row_span(cx, cw, value);
                argb[(row_y + 6) * WIDTH + x0..(row_y + 6) * WIDTH + x1].fill(ink.gold);
            }
        }
        let lit = if self.row == 0 { ink.gold } else { ink.side };
        for ((x, y), family) in pip_positions(self, rect).into_iter().zip(&self.families) {
            let colour = if *family == self.pick.family { lit } else { ink.dim };
            for dy in 0..PIP {
                argb[(y + dy) * WIDTH + x..(y + dy) * WIDTH + x + PIP].fill(colour);
            }
        }
    }
}

/// The colours a card is drawn in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CardInk {
    /// The side's colour: the backing's tint, the border, the gem.
    side: u32,
    /// Rows with more than one choice.
    light: u32,
    /// Rows with one choice, and the unlit pips.
    dim: u32,
    /// The active row, its underline and the lit pip.
    gold: u32,
    /// The active row's other flash phase.
    gold_dim: u32,
}

impl CardInk {
    fn new(font: &RomFont<'_>, side_ink: u8) -> Self {
        CardInk {
            side: font.pen(side_ink, 2),
            light: font.pen(side_ink, 0),
            dim: font.pen(ink::DIM, 0),
            gold: font.pen(ink::GOLD_A, 0),
            gold_dim: font.pen(ink::GOLD_A, 2),
        }
    }
}

/// A value row's height, and the strip of era pips under the first.
const ROW: usize = 9;
const PIP_STRIP: usize = 5;
const PIP: usize = 2;
const PIP_PITCH: usize = 4;
/// The card: a 4-pixel margin, the three rows and the pip strip.
const CARD_H: usize = 4 + ROW + PIP_STRIP + 2 * ROW + 3;
/// From a value's left edge to its `<`, and from its right edge to its `>`.
const ARROW_GAP: usize = 7;
/// Frames per phase of the active row's flash (the grid cursor's pace).
const FLASH: u32 = 15;

/// The card's rectangle in `panel`: the portrait's lower part, four pixels
/// in from the frame.
fn card_rect((px, py, pw, ph): (usize, usize, usize, usize)) -> (usize, usize, usize, usize) {
    (px + 4, py + ph - 4 - CARD_H, pw - 8, CARD_H)
}

/// The top of each value row's text.
fn row_tops(cy: usize) -> [usize; 3] {
    let first = cy + 4;
    [first, first + ROW + PIP_STRIP, first + 2 * ROW + PIP_STRIP]
}

/// The pixels a row's value, its arrows and its underline span.
fn row_span(cx: usize, cw: usize, value: &str) -> (usize, usize) {
    let text_w = ADVANCE * value.chars().count();
    let vx = cx + (cw - text_w) / 2;
    (vx - ARROW_GAP, vx + text_w + ARROW_GAP - 1)
}

/// The top-left pixel of each listed era's pip, centred under the era row.
fn pip_positions(card: &StyleCard, (cx, cy, cw, _): (usize, usize, usize, usize)) -> Vec<(usize, usize)> {
    let n = card.families.len();
    let span = n * PIP_PITCH - (PIP_PITCH - PIP);
    let x0 = cx + (cw - span) / 2;
    let y = row_tops(cy)[0] + ROW;
    (0..n).map(|k| (x0 + PIP_PITCH * k, y)).collect()
}

/// The clasp: a 7×5 diamond on the card's top edge at `x`, with a glint.
fn gem(argb: &mut [u32], x: usize, top: usize, ink: CardInk) {
    for (dy, half) in [1usize, 2, 3, 2, 1].into_iter().enumerate() {
        let y = top - 2 + dy;
        for xx in x - half..=x + half {
            let edge = xx == x - half || xx == x + half;
            argb[y * WIDTH + xx] = if edge { ink.gold } else { ink.side };
        }
    }
    argb[(top - 1) * WIDTH + x - 1] = 0xffff_ffff;
}

fn cycle<T: Copy + PartialEq>(options: &[T], current: T, delta: isize) -> T {
    let at = options
        .iter()
        .position(|&option| option == current)
        .expect("the selected value is available");
    options[(at as isize + delta).rem_euclid(options.len() as isize) as usize]
}

fn centered(argb: &mut [u32], x: usize, y: usize, width: usize, label: &str, color: u32) {
    let text_width = ADVANCE * label.chars().count();
    debug_assert!(text_width <= width);
    fallback_text(
        argb,
        x + width.saturating_sub(text_width) / 2,
        y,
        label,
        color,
        1,
    );
}

fn revision_label(revision: Revision) -> &'static str {
    match revision {
        Revision::Sf1Plus => "87+",
        Revision::Ww => "WW",
        Revision::Ce => "CE",
        Revision::Hf => "HF",
        Revision::Super => "SUPER",
        Revision::St => "ST",
        Revision::Sf3Ng => "NG",
        Revision::Sf3TwoI => "2I",
        Revision::Sf3ThreeS => "3S",
        Revision::Sf5 => "S1",
        Revision::Sf5Ae => "AE",
        Revision::Sf5Ce => "CE",
        Revision::Sf6 => "DRIVE",
        Revision::Kessen => "KESSEN",
        _ => revision.name(),
    }
}

fn loadout_label(pick: StylePick) -> &'static str {
    match (pick.revision, pick.loadout) {
        (Revision::St, Loadout::Standard) => "NEW",
        (Revision::Sf6, _) => "SA I-III",
        (_, Loadout::Art1) => "SA I",
        (_, Loadout::Art2) => "SA II",
        (_, Loadout::Art3) => "SA III",
        (_, Loadout::UltraDouble) => "ULTRA W",
        (_, Loadout::Skill1Trigger1) => "VS I / VT I",
        (_, Loadout::Skill1Trigger2) => "VS I / VT II",
        (_, Loadout::Skill2Trigger1) => "VS II / VT I",
        (_, Loadout::Skill2Trigger2) => "VS II / VT II",
        (_, Loadout::Balanced) => "BALANCED",
        (_, Loadout::Versatile) => "VERSATILE",
        (_, Loadout::SuperHeavy) => "SUPER",
        (_, loadout) => loadout.name(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PANEL: (usize, usize, usize, usize) = (48, 28, 102, 102);
    const ARCADE_PANEL: (usize, usize, usize, usize) = (52, 28, 104, 104);
    const BACKDROP: u32 = 0xff80_6040;
    const INK: CardInk = CardInk {
        side: 0xffff_bb00,
        light: 0xffff_dd88,
        dim: 0xff66_6699,
        gold: 0xffff_ffaa,
        gold_dim: 0xff99_8855,
    };
    const OTHER_SIDE: CardInk = CardInk { side: 0xff88_bbff, light: 0xffcc_ddff, ..INK };

    fn canvas() -> Vec<u32> {
        vec![BACKDROP; WIDTH * sf_video::render::HEIGHT]
    }

    fn drawn(card: &StyleCard, panel: (usize, usize, usize, usize), ink: CardInk, frame: u32) -> Vec<u32> {
        let mut argb = canvas();
        card.draw(&mut argb, panel, ink, frame);
        argb
    }

    fn every_card() -> Vec<StyleCard> {
        let mut cards = Vec::new();
        let bonus = [crate::roster::BonusChallenger::EvilRyu, crate::roster::BonusChallenger::Bison];
        let fighters = TournamentFighter::ALL.map(RosterFighter::from).into_iter().chain(bonus.map(RosterFighter::Bonus));
        for fighter in fighters {
            for what_if in [false, true] {
                for dramatic in [false, true] {
                    let card = StyleCard::with_mode(fighter, EraFamily::Sf1Plus, what_if, dramatic);
                    for &family in &card.families {
                        cards.push(StyleCard::with_mode(fighter, family, what_if, dramatic));
                    }
                }
            }
        }
        cards
    }

    #[test]
    fn each_wave_1_challengers_card_lists_exactly_sf1_and_sf1_plus() {
        use crate::roster::{BonusChallenger, RosterFighter};
        for challenger in [BonusChallenger::EvilRyu, BonusChallenger::Bison] {
            for what_if in [false, true] {
                for preferred in [EraFamily::Sf3, EraFamily::Sf1987] {
                    let mut card = StyleCard::open(RosterFighter::Bonus(challenger), preferred, what_if);
                    assert_eq!(card.families, [EraFamily::Sf1Plus, EraFamily::Sf1987], "{challenger:?}");
                    let mut seen = Vec::new();
                    for _ in 0..2 {
                        assert_eq!(card.revisions.len(), 1, "{challenger:?}: one revision");
                        assert_eq!(card.loadouts, [Loadout::Standard], "{challenger:?}: no loadout");
                        assert_eq!(card.row_lengths(), [2, 1, 1]);
                        seen.push((card.pick.family, card.pick.revision));
                        assert!(card.change(MenuInput::Right));
                    }
                    seen.sort_by_key(|&(family, _)| family.name());
                    assert_eq!(
                        seen,
                        [(EraFamily::Sf1987, Revision::Arcade1987), (EraFamily::Sf1Plus, Revision::Sf1Plus)],
                        "{challenger:?}"
                    );
                    // Up and Down have no other row to reach.
                    assert!(!card.change(MenuInput::Down));
                }
            }
        }
    }

    #[test]
    fn every_era_revision_and_loadout_value_fits_between_its_arrows_inside_the_card() {
        let mut checked = 0;
        for card in every_card() {
            for &revision in &card.revisions {
                for loadout in StyleCard::loadouts_for(revision, card.dramatic) {
                    let pick = StylePick::for_revision(revision, loadout);
                    let values = [pick.family.name(), revision_label(revision), loadout_label(pick)];
                    for panel in [PANEL, ARCADE_PANEL] {
                        let (cx, _, cw, _) = card_rect(panel);
                        for value in values {
                            let (x0, x1) = row_span(cx, cw, value);
                            assert!(
                                x0 >= cx + 2 && x1 <= cx + cw - 2,
                                "{:?} {value:?}: {x0}..{x1} outside {}..{}",
                                card.fighter,
                                cx + 2,
                                cx + cw - 2
                            );
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 500, "walked {checked} values");
    }

    #[test]
    fn the_card_covers_only_the_lower_part_and_leaves_the_portraits_top_55_percent() {
        for panel @ (px, py, pw, ph) in [PANEL, ARCADE_PANEL] {
            for card in every_card() {
                let argb = drawn(&card, panel, INK, 0);
                let inner = ph - 4;
                let keep = py + 2 + (inner * 55).div_ceil(100);
                for y in 0..keep {
                    assert!(argb[y * WIDTH..(y + 1) * WIDTH].iter().all(|&p| p == BACKDROP), "row {y} untouched");
                }
                // Nothing outside the portrait's frame.
                for y in keep..sf_video::render::HEIGHT {
                    for x in (0..px + 2).chain(px + pw - 2..WIDTH) {
                        assert_eq!(argb[y * WIDTH + x], BACKDROP, "({x}, {y}) outside the frame");
                    }
                }
                let (_, cy, _, ch) = card_rect(panel);
                assert!(cy + ch <= py + ph - 2);
                assert!(ch * 100 / inner <= 45, "the card covers about the lower 40%");
            }
        }
    }

    #[test]
    fn the_backing_border_and_gem_take_the_sides_colour() {
        let card = StyleCard::open(TournamentFighter::Ryu, EraFamily::Sf1Plus, true);
        let (cx, cy, cw, ch) = card_rect(PANEL);
        let ones = drawn(&card, PANEL, INK, 0);
        let twos = drawn(&card, PANEL, OTHER_SIDE, 0);
        // Border: the card's outline in the side's colour.
        assert_eq!(ones[(cy + ch - 1) * WIDTH + cx + 3], INK.side);
        assert_eq!(twos[(cy + ch - 1) * WIDTH + cx + 3], OTHER_SIDE.side);
        // Gem: above the top edge, in the middle.
        let gem = (cy - 1) * WIDTH + cx + cw / 2;
        assert_ne!(ones[gem], BACKDROP);
        assert_ne!(ones[gem], twos[gem]);
        // Backing: darker than the portrait, tinted toward the side.
        let inside = (cy + 2) * WIDTH + cx + 2;
        let (a, b) = (ones[inside], twos[inside]);
        let channel = |p: u32, shift: u32| (p >> shift) & 0xff;
        assert!(channel(a, 16) < channel(BACKDROP, 16) && channel(a, 8) < channel(BACKDROP, 8));
        assert!(channel(a, 16) > channel(b, 16), "1P's backing leans to its colour");
        assert!(channel(b, 0) > channel(a, 0), "2P's backing leans to its colour");
        // Dark enough for clean text over any portrait: white under it.
        let mut white = vec![0xffff_ffff; WIDTH * sf_video::render::HEIGHT];
        card.draw(&mut white, PANEL, INK, 0);
        let p = white[inside];
        assert!((0..3).all(|k| channel(p, 8 * k) <= 0x60), "backing over white is {p:08x}");
    }

    #[test]
    fn no_labels_summary_or_hint_and_the_rows_hold_only_values() {
        // Today's card printed ERA / REV / LOAD, a summary and a lock hint
        // below the rows. The new card's text is its three values only:
        // with every value blank, nothing but the card's own shapes draws.
        let card = StyleCard::open(TournamentFighter::Ryu, EraFamily::Sf3, true);
        let argb = drawn(&card, PANEL, INK, 0);
        let mut expected = canvas();
        card.draw_with_values(&mut expected, PANEL, INK, 0, ["", "", ""]);
        let text: Vec<usize> = (0..argb.len()).filter(|&i| argb[i] != expected[i]).collect();
        assert!(!text.is_empty());
        let (cx, cy, cw, ch) = card_rect(PANEL);
        let rows = row_tops(cy);
        let pick = card.pick;
        let values = [pick.family.name(), revision_label(pick.revision), loadout_label(pick)];
        for i in text {
            let (x, y) = (i % WIDTH, i / WIDTH);
            let row = rows.iter().position(|&r| (r..r + 7).contains(&y));
            let row = row.unwrap_or_else(|| panic!("text at row {y} outside the three value rows"));
            let (x0, x1) = row_span(cx, cw, values[row]);
            assert!((x0..x1).contains(&x), "row {row}: ({x}, {y}) outside its value's span {x0}..{x1}");
        }
        assert!(rows[2] + 7 <= cy + ch);
    }

    #[test]
    fn the_era_strip_has_one_pip_per_listed_era_with_the_current_one_lit() {
        for card in every_card() {
            let argb = drawn(&card, PANEL, INK, 0);
            let pips = pip_positions(&card, card_rect(PANEL));
            assert_eq!(pips.len(), card.families.len());
            for (k, &(x, y)) in pips.iter().enumerate() {
                let lit = card.families[k] == card.pick.family;
                let colour = argb[y * WIDTH + x];
                // The era row is active when the card opens: the lit pip is gold.
                assert_eq!(colour, if lit { INK.gold } else { INK.dim }, "{:?} pip {k}", card.fighter);
            }
        }
    }

    #[test]
    fn the_active_row_is_gold_flashes_and_moves_with_the_row() {
        let mut card = StyleCard::open(TournamentFighter::Ryu, EraFamily::Sf2, true);
        let rect = card_rect(PANEL);
        let underline = |argb: &[u32], row: usize| {
            let y = row_tops(rect.1)[row] + 6;
            argb[y * WIDTH + rect.0 + rect.2 / 2] == INK.gold
        };
        let colours_on = |argb: &[u32], row: usize| {
            let top = row_tops(rect.1)[row];
            (top..top + 5)
                .flat_map(|y| (rect.0..rect.0 + rect.2).map(move |x| y * WIDTH + x))
                .map(|i| argb[i])
                .collect::<std::collections::BTreeSet<u32>>()
        };
        let bright = drawn(&card, PANEL, INK, 0);
        let dim = drawn(&card, PANEL, INK, 15);
        assert!(underline(&bright, 0) && underline(&dim, 0), "the underline stays gold");
        assert!(colours_on(&bright, 0).contains(&INK.gold));
        assert!(!colours_on(&dim, 0).contains(&INK.gold) && colours_on(&dim, 0).contains(&INK.gold_dim), "it flashes");
        assert!(colours_on(&bright, 1).contains(&INK.light), "other rows in the side's light pen");
        assert!(!underline(&bright, 1));
        assert!(card.change(MenuInput::Down));
        let moved = drawn(&card, PANEL, INK, 0);
        assert!(underline(&moved, 1) && !underline(&moved, 0), "moving between rows moves the gold");
        assert!(colours_on(&moved, 1).contains(&INK.gold) && !colours_on(&moved, 0).contains(&INK.gold));
        // A row with one choice is dim: SF2 WW has one loadout.
        assert!(colours_on(&moved, 2).contains(&INK.light));
        assert!(card.change(MenuInput::Right));
        assert_eq!(card.pick.revision, Revision::Ww);
        let single = drawn(&card, PANEL, INK, 0);
        assert!(colours_on(&single, 2).contains(&INK.dim) && !colours_on(&single, 2).contains(&INK.light));
    }
}

pub(super) fn render_badge(
    argb: &mut [u32],
    x: usize,
    y: usize,
    width: usize,
    pick: StylePick,
    color: u32,
) {
    let label = match pick.revision {
        Revision::Sf6 => "SF6 · DRIVE SYSTEM".into(),
        Revision::Kessen => format!("KESSEN · {}", loadout_label(pick)),
        _ if pick.loadout != Loadout::Standard || pick.revision == Revision::St => {
            let load = match pick.loadout {
                Loadout::Skill1Trigger1 => "VS1/VT1",
                Loadout::Skill1Trigger2 => "VS1/VT2",
                Loadout::Skill2Trigger1 => "VS2/VT1",
                Loadout::Skill2Trigger2 => "VS2/VT2",
                _ => loadout_label(pick),
            };
            format!("{} · {load}", pick.revision.name())
        }
        _ => pick.revision.name().into(),
    };
    let badge_w = ADVANCE * label.chars().count() + 6;
    let badge_x = x + (width - badge_w) / 2;
    outline(argb, badge_x, y, badge_w, 9, color);
    centered(argb, badge_x, y + 2, badge_w, &label, color);
}
