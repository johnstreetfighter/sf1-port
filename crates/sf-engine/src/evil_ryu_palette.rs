//! Evil Ryu's own colours and eyes in a fight from his roster slot (BC3b,
//! #339).
//!
//! He plays Ryu's 1987 frame records, which draw in Ryu's sprite palette
//! row, 0, and Ryu's tiles. Ryu's row and tiles are never changed: a Ryu
//! he fights keeps them. Instead, at the end of every machine frame, after
//! the mirror pass ([`Bus::evil_ryu_palette_pass`]):
//!
//! 1. **Rows.** Each fight borrows the rows he needs from fighters who are
//!    not in it (the maintainer, 2026-12-13): his body, the Shakunetsu
//!    flame, and in Evil Ryu against Evil Ryu a second body row for the
//!    second side. They come in a fixed order ([`BORROW_ORDER`]), skipping
//!    the rows of the fighters in the fight, so the choice follows from the
//!    matchup alone ([`rows_for`]). Rows 2 and 4 (Geki's and the shared
//!    fireballs', which Ryu's and Ken's Hadokens flicker through) and 13
//!    (every hit spark's) are never borrowed, and 15 is left unused. Row 0
//!    is Ryu's, which his own records name, so it is never borrowed either.
//! 2. **Pens.** From the fight's first frame (the scene's fight bit, 0x80)
//!    to the end of the match the borrowed rows hold his pens
//!    ([`BODY_PENS`], the flame's [`SHAKUNETSU_PENS`] over the fireball
//!    row, [`MIRROR_PENS`]): through the slow motion of a fireball hit or
//!    a KO, the win and lose poses after it, when the scene byte is 0, and
//!    between rounds. The rows' own bytes are kept and written back once
//!    the match is over, so the screens after it see the ROM's rows.
//! 3. **His sprites.** Every entry of his side's 24-entry object region
//!    drawn in row 0 is pointed at his row, and every one drawing one of
//!    Ryu's tiles (codes below [`RYU_TILES`]) at the same tile of his own
//!    copy of Ryu's sheet in the sprite bank, whose eyes are red
//!    ([`add_eye_sheet`]), when the bank has one.
//!
//! Only the object and palette RAM change, and the kept rows are in the
//! machine's state ([`EvilRyuState`]), so snapshots, rollback and restore
//! carry all of it.

use sf_video::decode::decode_sprite_tile;
use sf_video::sprite_bank::{sprite_slot, SpriteBank, ROM_SPRITE_TILES};

use crate::fight_reader::FIGHTER_SLOTS;
use crate::fighter::{Bus, CPU_STRUCT, MODE_DEMO, P1_STRUCT, P2_STRUCT, SCENE_MODE};
use crate::roster::{BonusChallenger, RosterFighter};

const SPRITE_PALETTES: usize = 0x400;
const PALETTE_BYTES: usize = 32;
const ENTRY: u16 = 0x40;
const REGION_ENTRIES: u16 = 24;
/// The row Ryu's records draw in, which his own name.
const RYU_ROW: u8 = 0;

/// The rows a fight with him may borrow, in the order it takes them.
pub const BORROW_ORDER: [u8; 11] = [14, 12, 11, 10, 9, 8, 7, 6, 5, 3, 1];

/// His body's 15 opaque pens (`art/bonus/evil-ryu.json`): deeper skin 1-5,
/// a red eye 6, near-black violet cloth 7 and 11-14, crimson 8-10.
pub const BODY_PENS: [u16; 15] = [
    0x000, 0x430, 0x643, 0x865, 0xa76, 0xc98, 0xf43, 0x657, 0x300, 0x601, 0xa12, 0x112, 0x213, 0x324, 0x546,
];

/// The second Evil Ryu's body in Evil Ryu against Evil Ryu: the same skin
/// and red eye, his violet cloth turned to a charcoal brown and his crimson
/// to a dark rust, so the two can be told apart. A port-authored stand-in
/// (`docs/planning/art-upgrades.md`).
pub const MIRROR_PENS: [u16; 15] = [
    0x000, 0x430, 0x643, 0x865, 0xa76, 0xc98, 0xf43, 0x765, 0x310, 0x520, 0x841, 0x211, 0x322, 0x433, 0x655,
];

/// The Shakunetsu's red over the fireball row's pens 1-7.
pub const SHAKUNETSU_PENS: [u16; 7] = [0x500, 0x900, 0xd11, 0xf21, 0xf53, 0xfcc, 0xfa8];
/// The fireball row the flame row starts from.
const FIREBALL_ROW: u8 = 4;

/// Ryu's tiles: his sheet's codes, below Ken's.
pub const RYU_TILES: u16 = 0x800;
/// The pen of his red eye.
const EYE_PEN: u8 = 6;
/// The eye pixels of Ryu's tiles that turn red: each tile's code and its
/// pixels (x, y).
const EYE_PIXELS: &[(u16, &[(usize, usize)])] = &[
    (0x0001, &[(8, 11), (9, 11)]),
    (0x0004, &[(8, 12), (9, 12)]),
    (0x0007, &[(8, 13), (9, 13)]),
    (0x000a, &[(8, 11), (9, 11)]),
    (0x000d, &[(8, 12), (9, 12)]),
    (0x0061, &[(8, 13), (9, 13)]),
    (0x0064, &[(15, 14)]),
    (0x0065, &[(0, 14)]),
    (0x00c6, &[(7, 15), (8, 15)]),
    (0x00cc, &[(5, 11), (6, 11)]),
    (0x00cf, &[(6, 10), (7, 10)]),
    (0x00d1, &[(14, 0), (15, 0)]),
    (0x00da, &[(1, 3), (2, 3)]),
    (0x010f, &[(4, 10), (5, 10)]),
    (0x0121, &[(11, 11), (12, 11)]),
    (0x0124, &[(5, 11), (6, 11)]),
    (0x0128, &[(1, 14), (2, 14)]),
    (0x0161, &[(14, 10), (15, 10)]),
    (0x0168, &[(1, 14), (2, 14)]),
    (0x01a2, &[(2, 10), (3, 10)]),
    (0x01a4, &[(13, 10), (14, 10)]),
    (0x01a7, &[(11, 12), (12, 12)]),
    (0x0222, &[(0, 14), (1, 14)]),
    (0x0226, &[(1, 14), (2, 14)]),
    (0x0282, &[(4, 14), (5, 14)]),
    (0x0286, &[(10, 14), (11, 14)]),
    (0x028a, &[(0, 14), (1, 14)]),
    (0x028d, &[(7, 13), (8, 13)]),
    (0x02ef, &[(3, 11), (4, 11)]),
    (0x02f1, &[(8, 6), (9, 6)]),
    (0x0359, &[(3, 0), (4, 0)]),
    (0x03a1, &[(11, 13), (12, 13)]),
    (0x03a7, &[(13, 13), (14, 13)]),
    (0x03e1, &[(11, 10), (12, 10)]),
    (0x0427, &[(15, 14)]),
    (0x0428, &[(0, 14)]),
    (0x043d, &[(2, 1), (3, 1)]),
    (0x04b5, &[(15, 1)]),
    (0x04b6, &[(0, 1)]),
    (0x04ba, &[(8, 1), (9, 1)]),
    (0x04e1, &[(6, 9), (7, 9)]),
    (0x0516, &[(1, 10), (2, 10)]),
    (0x05a8, &[(4, 10), (5, 10)]),
    (0x0606, &[(2, 11), (3, 11)]),
    (0x060a, &[(0, 11), (1, 11)]),
    (0x060e, &[(2, 12), (3, 12)]),
    (0x0661, &[(15, 14)]),
    (0x0662, &[(0, 14)]),
];

/// The rows a fight borrows for him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvilRyuRows {
    /// His body's row (the first side's, in Evil Ryu against Evil Ryu).
    pub body: u8,
    /// The Shakunetsu flame's row.
    pub flame: u8,
    /// The second side's body row, in Evil Ryu against Evil Ryu.
    pub mirror: Option<u8>,
}

/// The rows the fight of `p1` and `p2` borrows, or `None` when neither is
/// Evil Ryu: the first rows of [`BORROW_ORDER`] that no fighter in it draws
/// his body in.
pub fn rows_for(p1: RosterFighter, p2: RosterFighter) -> Option<EvilRyuRows> {
    let evil = RosterFighter::Bonus(BonusChallenger::EvilRyu);
    if p1 != evil && p2 != evil {
        return None;
    }
    let taken: Vec<u8> = [p1, p2].iter().filter_map(|f| f.tournament()).map(|f| f.sprite_palette()).collect();
    let mut free = BORROW_ORDER.into_iter().filter(|row| !taken.contains(row));
    let body = free.next()?;
    let flame = free.next()?;
    let mirror = if p1 == p2 { Some(free.next()?) } else { None };
    Some(EvilRyuRows { body, flame, mirror })
}

/// The rows borrowed in this fight and their own bytes, kept to be written
/// back, and the tenths of a point of damage each fighter slot carries
/// under the 48-point life bar ([`Bus::evil_ryu_native_damage`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvilRyuState {
    /// Each borrowed row and its bytes before it was borrowed.
    pub(crate) borrowed: [Option<(u8, [u8; PALETTE_BYTES])>; 3],
    /// Tenths of a point carried to his next hit taken, by fighter slot;
    /// a new round starts at none.
    pub(crate) tenths: [u8; 3],
}

impl crate::canonical::Canonical for EvilRyuState {
    fn encode(&self, out: &mut crate::canonical::CanonicalHasher) {
        out.tag("evil-ryu-roster/v1");
        self.borrowed.encode(out);
        self.tenths.encode(out);
    }
}

/// Add his copy of Ryu's sheet (`gfx3`'s tiles below [`RYU_TILES`]) to
/// `bank`, his eyes red, from the next whole 32-tile group past the bank's
/// tiles; returns the copy's first code. The renderer maps each 32-tile
/// group onto itself, so tile `code` of Ryu's is tile `base + code` here.
pub fn add_eye_sheet(gfx3: &[u8], bank: &mut SpriteBank) -> u16 {
    let base = (ROM_SPRITE_TILES + bank.tiles().div_ceil(32) * 32) as u16;
    // A large sprite draws four tiles from its code: copy one group past
    // the sheet so the last of his large sprites finds its own.
    for code in 0..RYU_TILES + 32 {
        let mut pens = decode_sprite_tile(gfx3, sprite_slot(code));
        if let Some((_, pixels)) = EYE_PIXELS.iter().find(|(eye, _)| *eye == code) {
            for &(x, y) in pixels.iter() {
                pens[y][x] = EYE_PEN;
            }
        }
        bank.put(base + code, &pens);
    }
    base
}

impl Bus<'_> {
    /// The rows this fight borrows for him, when he is in it (never under
    /// Faithful 1987).
    pub fn evil_ryu_rows(&self) -> Option<EvilRyuRows> {
        if self.preset == crate::config::RulesetPreset::Faithful1987 {
            return None;
        }
        rows_for(self.roster.p1, self.roster.p2)
    }

    /// The row his Shakunetsu flame is drawn in: the borrowed one in a fight
    /// from his slot, 14 in his playtests.
    pub(crate) fn shakunetsu_row(&self) -> u8 {
        self.evil_ryu_rows().filter(|_| self.evil_ryu_in_fight()).map_or(14, |rows| rows.flame)
    }

    /// One machine frame of his colours: see the module docs. `match_over`
    /// is the scheduler's: the match has ended.
    pub fn evil_ryu_palette_pass(&mut self, match_over: bool) {
        let rows = self.evil_ryu_rows();
        // The rows are taken on the fight bit (a bit test: slow motion adds
        // 0x20) and held until the match is over, however the scene byte
        // changes after a KO.
        let borrowed = self.toggle_state.evil_ryu.borrowed[0].is_some();
        let fighting = (borrowed || self.rb(SCENE_MODE) & 0x80 != 0)
            && !match_over
            && self.rb(MODE_DEMO) != 0
            && self.evil_ryu_in_fight();
        let Some(rows) = rows.filter(|_| fighting) else {
            self.restore_evil_ryu_rows();
            return;
        };
        let flame = self.flame_pens();
        let mut pens = vec![(rows.body, self.body_pens(&BODY_PENS)), (rows.flame, flame)];
        if let Some(mirror) = rows.mirror {
            pens.push((mirror, self.body_pens(&MIRROR_PENS)));
        }
        for (k, (row, words)) in pens.into_iter().enumerate() {
            let at = SPRITE_PALETTES + usize::from(row) * PALETTE_BYTES;
            if self.toggle_state.evil_ryu.borrowed[k].is_none() {
                let mut own = [0; PALETTE_BYTES];
                own.copy_from_slice(&self.palette[at..at + PALETTE_BYTES]);
                self.toggle_state.evil_ryu.borrowed[k] = Some((row, own));
            }
            for (pen, word) in words.iter().enumerate() {
                self.palette[at + 2 * pen..at + 2 * pen + 2].copy_from_slice(&word.to_be_bytes());
            }
        }
        let eyes = self.data_bank.and_then(|bank| bank.evil_ryu_eyes());
        let mut seen = 0;
        for ps in [P1_STRUCT, P2_STRUCT, CPU_STRUCT] {
            if !self.on_evil_ryu_table(ps) {
                continue;
            }
            let row = if seen == 0 { rows.body } else { rows.mirror.unwrap_or(rows.body) };
            seen += 1;
            let region = self.rw(ps + 0x10);
            if !FIGHTER_SLOTS.contains(&region) || self.eb(region, 8) == 0 {
                continue;
            }
            for k in 0..REGION_ENTRIES {
                let s = region.wrapping_add(k * ENTRY);
                let attr = self.ew(s, 2);
                if attr & 0xf == u16::from(RYU_ROW) {
                    self.set_ew(s, 2, attr & !0xf | u16::from(row));
                }
                let code = self.ew(s, 0);
                if let Some(base) = eyes.filter(|_| code < RYU_TILES) {
                    self.set_ew(s, 0, base + code);
                }
            }
        }
    }

    /// Write back every row he borrowed, once the match is over.
    fn restore_evil_ryu_rows(&mut self) {
        for k in 0..3 {
            if let Some((row, own)) = self.toggle_state.evil_ryu.borrowed[k].take() {
                let at = SPRITE_PALETTES + usize::from(row) * PALETTE_BYTES;
                self.palette[at..at + PALETTE_BYTES].copy_from_slice(&own);
            }
        }
    }

    /// A body row: `pens`, and pen 15 (transparent) as Ryu's row has it.
    fn body_pens(&self, pens: &[u16; 15]) -> [u16; 16] {
        let at = SPRITE_PALETTES + usize::from(RYU_ROW) * PALETTE_BYTES + 30;
        let mut words = [0; 16];
        words[..15].copy_from_slice(pens);
        words[15] = u16::from_be_bytes([self.palette[at], self.palette[at + 1]]);
        words
    }

    /// The flame row: the fireball row's pens, 1-7 his red.
    fn flame_pens(&self) -> [u16; 16] {
        let at = SPRITE_PALETTES + usize::from(FIREBALL_ROW) * PALETTE_BYTES;
        let mut words: [u16; 16] =
            std::array::from_fn(|pen| u16::from_be_bytes([self.palette[at + 2 * pen], self.palette[at + 2 * pen + 1]]));
        words[1..8].copy_from_slice(&SHAKUNETSU_PENS);
        words
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roster::TournamentFighter;

    fn evil() -> RosterFighter {
        BonusChallenger::EvilRyu.into()
    }

    #[test]
    fn rows_are_borrowed_from_fighters_not_in_the_fight() {
        assert_eq!(rows_for(TournamentFighter::Ryu.into(), TournamentFighter::Ken.into()), None);
        for fighter in TournamentFighter::ALL {
            for (p1, p2) in [(evil(), fighter.into()), (fighter.into(), evil())] {
                let rows = rows_for(p1, p2).expect("his fight borrows rows");
                for row in [rows.body, rows.flame] {
                    assert!(![0, 2, 4, 13, 15].contains(&row), "{fighter:?}: row {row}");
                    assert_ne!(row, fighter.sprite_palette(), "{fighter:?} keeps his own row");
                }
                assert_ne!(rows.body, rows.flame);
                assert_eq!(rows.mirror, None);
                assert_eq!(rows_for(p1, p2), Some(rows), "the same matchup, the same rows");
            }
        }
        let rows = rows_for(evil(), evil()).unwrap();
        assert_eq!(rows, EvilRyuRows { body: 14, flame: 12, mirror: Some(11) });
        assert_eq!(rows_for(evil(), TournamentFighter::Ryu.into()), Some(EvilRyuRows { body: 14, flame: 12, mirror: None }));
        assert_eq!(rows_for(TournamentFighter::Sagat.into(), evil()), Some(EvilRyuRows { body: 14, flame: 11, mirror: None }));
    }

    /// His pens are the ones his art file gives.
    #[test]
    fn body_pens_are_his_art_files() {
        let file = include_str!("../../../art/bonus/evil-ryu.json");
        let start = file.find("\"pens\"").unwrap();
        let words: Vec<u16> = file[start..]
            .split('"')
            .filter(|part| part.starts_with('#') && part.len() == 7)
            .map(|hex| {
                let rgb = u32::from_str_radix(&hex[1..], 16).unwrap();
                (((rgb >> 20) & 0xf) << 8 | ((rgb >> 12) & 0xf) << 4 | ((rgb >> 4) & 0xf)) as u16
            })
            .collect();
        assert_eq!(words, BODY_PENS);
    }
}
