//! The bonus challengers' own colours in a fight from their roster slots:
//! Evil Ryu's and his eyes (BC3b, #339), M. Bison's (BC4a, #344).
//!
//! Their frame records name a tournament fighter's sprite palette row:
//! Evil Ryu plays Ryu's 1987 records, in Ryu's row, 0, and Ryu's tiles;
//! M. Bison's records name his template's, Sagat's, 12
//! ([`crate::data_bank::bison::RECORD_ROW`]). Those rows and tiles are
//! never changed: a Ryu or a Sagat they fight keeps them. Instead, at the
//! end of every machine frame, after the mirror pass
//! ([`Bus::bonus_palette_pass`]):
//!
//! 1. **Rows.** Each fight borrows the rows they need from fighters who
//!    are not in it (the maintainer, 2026-12-13): a body row for each side
//!    a bonus challenger plays, and Evil Ryu's Shakunetsu flame. They come
//!    in a fixed order ([`BORROW_ORDER`]), skipping the rows of the
//!    tournament fighters in the fight, Evil Ryu's first (his body, his
//!    flame, a second Evil Ryu's body), then M. Bison's, so the choice
//!    follows from the matchup alone ([`bonus_rows`]). Rows 2 and 4
//!    (Geki's and the shared fireballs', which Ryu's and Ken's Hadokens
//!    flicker through) and 13 (every hit spark's) are never borrowed, and
//!    15 is left unused. Row 0 is Ryu's, which Evil Ryu's records name, so
//!    it is never borrowed either.
//! 2. **Pens.** From the fight's first frame (the scene's fight bit, 0x80),
//!    or the round intro's first frame that draws a challenger, to the end of the match the borrowed rows hold their pens (Evil
//!    Ryu's [`BODY_PENS`], the flame's [`SHAKUNETSU_PENS`] over the
//!    fireball row, M. Bison's from the bank's
//!    [`crate::data_bank::DataBank::recolour`]; the second side's own pens
//!    when one fights himself): through the slow motion of a fireball hit
//!    or a KO, the win and lose poses after it, when the scene byte is 0,
//!    and between rounds. The rows' own bytes are kept and written back
//!    once the match is over, so the screens after it see the ROM's rows.
//! 3. **Their sprites.** Every entry of a side's 24-entry object region
//!    drawn in the row his records name is pointed at his borrowed row;
//!    for Evil Ryu every one drawing one of Ryu's tiles (codes below
//!    [`RYU_TILES`]) at the same tile of his own copy of Ryu's sheet in
//!    the sprite bank, whose eyes are red ([`add_eye_sheet`]), when the
//!    bank has one.
//!
//! Only the object and palette RAM change, and the kept rows are in the
//! machine's state ([`BonusState`]), so snapshots, rollback and restore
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

/// The bonus challengers whose rows a fight borrows: those with a roster
/// slot of their own.
const DRAWN: [BonusChallenger; 2] = [BonusChallenger::EvilRyu, BonusChallenger::Bison];

/// The rows a fight with bonus challengers borrows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BonusRows {
    /// Each roster side's body row (P1's, P2's), for a bonus challenger.
    pub sides: [Option<u8>; 2],
    /// Evil Ryu's Shakunetsu flame row, when he is in the fight.
    pub flame: Option<u8>,
}

/// The rows the fight of `p1` and `p2` borrows, or `None` when neither is
/// a bonus challenger with his own rows: the first rows of
/// [`BORROW_ORDER`] that no fighter in it draws his body in or his records
/// name,
/// Evil Ryu's first (his body, his flame, the second Evil Ryu's body),
/// then M. Bison's in side order.
pub fn bonus_rows(p1: RosterFighter, p2: RosterFighter) -> Option<BonusRows> {
    let sides = [p1, p2];
    let drawn = |fighter: RosterFighter| fighter.bonus().is_some_and(|c| DRAWN.contains(&c));
    if !sides.into_iter().any(drawn) {
        return None;
    }
    // The rows the fighters in it draw in: a tournament fighter's own, and
    // the row M. Bison's records name (Evil Ryu's, 0, is never borrowed).
    let taken: Vec<u8> = sides
        .iter()
        .filter_map(|&f| match f {
            RosterFighter::Tournament(f) => Some(f.sprite_palette()),
            RosterFighter::Bonus(BonusChallenger::Bison) => Some(crate::data_bank::bison::RECORD_ROW),
            RosterFighter::Bonus(_) => None,
        })
        .collect();
    let mut free = BORROW_ORDER.into_iter().filter(|row| !taken.contains(row));
    let mut rows = BonusRows { sides: [None; 2], flame: None };
    for challenger in DRAWN {
        for side in 0..2 {
            if sides[side] != RosterFighter::Bonus(challenger) {
                continue;
            }
            rows.sides[side] = Some(free.next()?);
            if challenger == BonusChallenger::EvilRyu && rows.flame.is_none() {
                rows.flame = Some(free.next()?);
            }
        }
    }
    Some(rows)
}

/// The rows a fight borrows for Evil Ryu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvilRyuRows {
    /// His body's row (the first side's, in Evil Ryu against Evil Ryu).
    pub body: u8,
    /// The Shakunetsu flame's row.
    pub flame: u8,
    /// The second side's body row, in Evil Ryu against Evil Ryu.
    pub mirror: Option<u8>,
}

/// Evil Ryu's rows in the fight of `p1` and `p2` ([`bonus_rows`]), or
/// `None` when he is not in it.
pub fn rows_for(p1: RosterFighter, p2: RosterFighter) -> Option<EvilRyuRows> {
    let rows = bonus_rows(p1, p2)?;
    let evil = RosterFighter::Bonus(BonusChallenger::EvilRyu);
    let mut his = [p1, p2].into_iter().zip(rows.sides).filter(|&(f, _)| f == evil).filter_map(|(_, row)| row);
    Some(EvilRyuRows { body: his.next()?, flame: rows.flame?, mirror: his.next() })
}

/// The rows borrowed in this fight and their own bytes, kept to be written
/// back, and the tenths of a point of damage each fighter slot carries
/// under the 48-point life bar ([`Bus::evil_ryu_native_damage`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BonusState {
    /// Each borrowed row and its bytes before it was borrowed.
    pub(crate) borrowed: [Option<(u8, [u8; PALETTE_BYTES])>; 3],
    /// Tenths of a point carried to Evil Ryu's next hit taken, by fighter
    /// slot; a new round starts at none.
    pub(crate) tenths: [u8; 3],
}

impl crate::canonical::Canonical for BonusState {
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
    /// The rows this fight borrows, when a bonus challenger with his own
    /// rows is in it (never under Faithful 1987).
    pub fn bonus_rows(&self) -> Option<BonusRows> {
        if self.preset == crate::config::RulesetPreset::Faithful1987 {
            return None;
        }
        bonus_rows(self.roster.p1, self.roster.p2)
    }

    /// The rows this fight borrows for Evil Ryu, when he is in it.
    pub fn evil_ryu_rows(&self) -> Option<EvilRyuRows> {
        self.bonus_rows()?;
        rows_for(self.roster.p1, self.roster.p2)
    }

    /// The row his Shakunetsu flame is drawn in: the borrowed one in a fight
    /// from his slot, 14 in his playtests.
    pub(crate) fn shakunetsu_row(&self) -> u8 {
        self.evil_ryu_rows().filter(|_| self.evil_ryu_in_fight()).map_or(14, |rows| rows.flame)
    }

    /// The bonus challenger whose own table the side `ps` plays, when his
    /// rows are borrowed.
    fn drawn_challenger(&self, ps: u32) -> Option<BonusChallenger> {
        crate::data_bank::roster_fighter_of_table(self.rl(ps + 0x12))?.bonus().filter(|c| DRAWN.contains(c))
    }

    /// Whether `ps` plays a drawn bonus challenger whose object region is
    /// on screen: a fighter's region with entries drawn.
    fn challenger_drawn(&self, ps: u32) -> bool {
        let region = self.rw(ps + 0x10);
        self.drawn_challenger(ps).is_some() && FIGHTER_SLOTS.contains(&region) && self.eb(region, 8) != 0
    }

    /// The row a bonus challenger's records name, and his pens and his
    /// mirror's: Evil Ryu's constants, the bank's for the others.
    fn challenger_pens(&self, challenger: BonusChallenger) -> Option<(u8, [u16; 15], [u16; 15])> {
        if challenger == BonusChallenger::EvilRyu {
            return Some((RYU_ROW, BODY_PENS, MIRROR_PENS));
        }
        let recolour = self.data_bank?.recolour().filter(|r| r.fighter == RosterFighter::Bonus(challenger))?;
        Some((recolour.row, recolour.pens, recolour.mirror))
    }

    /// One machine frame of the bonus challengers' colours: see the module
    /// docs. `match_over` is the scheduler's: the match has ended.
    pub fn bonus_palette_pass(&mut self, match_over: bool) {
        let rows = self.bonus_rows();
        let structs = [P1_STRUCT, P2_STRUCT, CPU_STRUCT];
        // The rows are taken on the fight bit (a bit test: slow motion adds
        // 0x20), or earlier once a challenger is drawn in the round's intro
        // (M. Bison's cape, #344), and held until the match is over,
        // however the scene byte changes after a KO.
        let borrowed = self.toggle_state.bonus.borrowed[0].is_some();
        let fighting = (borrowed || self.rb(SCENE_MODE) & 0x80 != 0 || structs.iter().any(|&ps| self.challenger_drawn(ps)))
            && !match_over
            && self.rb(MODE_DEMO) != 0
            && structs.iter().any(|&ps| self.drawn_challenger(ps).is_some());
        let Some(rows) = rows.filter(|_| fighting) else {
            self.restore_bonus_rows();
            return;
        };
        // The rows in the order [`bonus_rows`] takes them: each side's
        // challenger's pens (the second of the same challenger in his
        // mirror's), Evil Ryu's flame after his first body.
        let sides = [self.roster.p1, self.roster.p2];
        let mut pens = Vec::new();
        for challenger in DRAWN {
            let Some((_, own, mirror)) = self.challenger_pens(challenger) else { continue };
            for side in 0..2 {
                let Some(row) = rows.sides[side].filter(|_| sides[side] == RosterFighter::Bonus(challenger)) else {
                    continue;
                };
                let second = side == 1 && sides[0] == sides[1];
                pens.push((row, self.body_pens(if second { &mirror } else { &own })));
                if challenger == BonusChallenger::EvilRyu && !second {
                    pens.extend(rows.flame.map(|flame| (flame, self.flame_pens())));
                }
            }
        }
        for (k, (row, words)) in pens.into_iter().enumerate() {
            let at = SPRITE_PALETTES + usize::from(row) * PALETTE_BYTES;
            if self.toggle_state.bonus.borrowed[k].is_none() {
                let mut own = [0; PALETTE_BYTES];
                own.copy_from_slice(&self.palette[at..at + PALETTE_BYTES]);
                self.toggle_state.bonus.borrowed[k] = Some((row, own));
            }
            for (pen, word) in words.iter().enumerate() {
                self.palette[at + 2 * pen..at + 2 * pen + 2].copy_from_slice(&word.to_be_bytes());
            }
        }
        let eyes = self.data_bank.and_then(|bank| bank.evil_ryu_eyes());
        let mut seen = [0usize; DRAWN.len()];
        for ps in structs {
            let Some(challenger) = self.drawn_challenger(ps) else { continue };
            let Some((record_row, _, _)) = self.challenger_pens(challenger) else { continue };
            // The k-th side on his table draws in the k-th of his sides' rows.
            let index = DRAWN.iter().position(|&c| c == challenger).unwrap_or(0);
            let his: Vec<u8> = (0..2)
                .filter(|&side| sides[side] == RosterFighter::Bonus(challenger))
                .filter_map(|side| rows.sides[side])
                .collect();
            let Some(&row) = his.get(seen[index]).or(his.first()) else { continue };
            seen[index] += 1;
            let region = self.rw(ps + 0x10);
            if !FIGHTER_SLOTS.contains(&region) || self.eb(region, 8) == 0 {
                continue;
            }
            let evil = challenger == BonusChallenger::EvilRyu;
            for k in 0..REGION_ENTRIES {
                let s = region.wrapping_add(k * ENTRY);
                let attr = self.ew(s, 2);
                if attr & 0xf == u16::from(record_row) {
                    self.set_ew(s, 2, attr & !0xf | u16::from(row));
                }
                let code = self.ew(s, 0);
                if let Some(base) = eyes.filter(|_| evil && code < RYU_TILES) {
                    self.set_ew(s, 0, base + code);
                }
            }
        }
    }

    /// Write back every row borrowed, once the match is over.
    fn restore_bonus_rows(&mut self) {
        for k in 0..3 {
            if let Some((row, own)) = self.toggle_state.bonus.borrowed[k].take() {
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

    fn bison() -> RosterFighter {
        BonusChallenger::Bison.into()
    }

    /// BC4a (#344): M. Bison's rows, beside every fighter and Evil Ryu.
    #[test]
    fn bisons_rows_are_borrowed_after_evil_ryus_from_fighters_not_in_the_fight() {
        let forbidden = [0, 2, 4, 13, 15];
        for fighter in TournamentFighter::ALL {
            for (p1, p2, side) in [(bison(), fighter.into(), 0), (fighter.into(), bison(), 1)] {
                let rows = bonus_rows(p1, p2).expect("his fight borrows a row");
                let row = rows.sides[side].unwrap();
                assert!(!forbidden.contains(&row) && row != fighter.sprite_palette(), "{fighter:?}: row {row}");
                assert_eq!((rows.sides[1 - side], rows.flame), (None, None));
                assert_eq!(rows_for(p1, p2), None, "no Evil Ryu");
            }
        }
        assert_eq!(bonus_rows(TournamentFighter::Sagat.into(), bison()), Some(BonusRows { sides: [None, Some(14)], flame: None }));
        // Row 12, the one his records name, is never his.
        assert_eq!(bonus_rows(bison(), bison()), Some(BonusRows { sides: [Some(14), Some(11)], flame: None }));
        // Evil Ryu's rows come first; Bison takes the next.
        for (p1, p2) in [(evil(), bison()), (bison(), evil())] {
            let rows = bonus_rows(p1, p2).unwrap();
            assert_eq!(rows_for(p1, p2), Some(EvilRyuRows { body: 14, flame: 11, mirror: None }));
            let bison_side = usize::from(p2 == bison());
            assert_eq!((rows.sides[bison_side], rows.sides[1 - bison_side], rows.flame), (Some(10), Some(14), Some(11)));
        }
        assert_eq!(bonus_rows(TournamentFighter::Ryu.into(), TournamentFighter::Sagat.into()), None);
        assert_ne!(crate::data_bank::bison::MIRROR_PENS, crate::data_bank::bison::palette_words());
        assert_eq!(crate::data_bank::bison::RECORD_ROW, 12, "Sagat's row");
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
