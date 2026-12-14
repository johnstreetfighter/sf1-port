//! The select's pictures by roster slot (BC2a, #349; ADR-0031): each
//! fighter's VS bust for the large frames and his stance pose for the
//! tiles.
//!
//! The twelve's busts and stances come from the ROM. Evil Ryu has no stance
//! of his own: he plays Ryu's ROM poses in his own pens
//! (`art/bonus/evil-ryu.json`), so his tile is Ryu's stance in those pens.
//! M. Bison's stance and both challengers' busts live in the art pack and
//! come from the host ([`SelectArt::with_bust`], [`SelectArt::with_stance`]).

use sf_video::art::Pens;
use sf_video::busts::{decode_select_busts, decode_select_busts_turned, Bust};
use sf_video::romset::Assets;
use sf_video::stances::{decode_select_stances, stance_pens, Stance};

use crate::roster::{BonusChallenger, RosterFighter};

/// The roster's size: the twelve and the 28 bonus challengers.
const SLOTS: usize = 40;

/// Evil Ryu's 15 pens over Ryu's poses.
const EVIL_RYU_FILE: &str = include_str!("../../../../../art/bonus/evil-ryu.json");
/// M. Bison's 15 pens over his own poses.
const BISON_FILE: &str = include_str!("../../../../../art/bonus/bison.json");

/// Pictures for the select, by roster slot; any may be missing, and the
/// screen then names the fighter instead.
pub struct SelectArt {
    busts: Vec<Option<Bust>>,
    stances: Vec<Option<Stance>>,
    /// Per slot, whether the bust faces right: an art-pack bust, held the
    /// way the pack holds its art, where the ROM's face left.
    faces_right: Vec<bool>,
    /// Per slot, a ROM bust corrected for facing right by his facing file
    /// (#353), held facing left like the bust; mirrored, it stands in for
    /// the bust mirrored.
    turned: Vec<Option<Bust>>,
}

impl Default for SelectArt {
    fn default() -> Self {
        SelectArt {
            busts: (0..SLOTS).map(|_| None).collect(),
            stances: vec![None; SLOTS],
            faces_right: vec![false; SLOTS],
            turned: (0..SLOTS).map(|_| None).collect(),
        }
    }
}

impl SelectArt {
    /// What the ROM gives: the twelve's busts and stances, and Evil Ryu's
    /// stance (Ryu's in his pens).
    pub fn from_rom(assets: &Assets) -> Self {
        let mut art = SelectArt::default();
        for (slot, bust) in decode_select_busts(assets).into_iter().enumerate() {
            art.busts[slot] = bust;
        }
        for (slot, bust) in decode_select_busts_turned(assets).into_iter().enumerate() {
            art.turned[slot] = bust;
        }
        for (slot, stance) in decode_select_stances(assets).into_iter().enumerate() {
            art.stances[slot] = stance;
        }
        let evil_ryu = bonus_colours(BonusChallenger::EvilRyu)
            .and_then(|colours| Stance::from_pens(&stance_pens(assets, 0), &colours))
            .map(|stance| stance.mirrored());
        art.stances[RosterFighter::from(BonusChallenger::EvilRyu).slot() as usize] = evil_ryu;
        art
    }

    /// `fighter`'s VS bust for the large frames, facing left.
    pub fn with_bust(mut self, fighter: RosterFighter, bust: Bust) -> Self {
        self.busts[fighter.slot() as usize] = Some(bust);
        self.faces_right[fighter.slot() as usize] = false;
        self.turned[fighter.slot() as usize] = None;
        self
    }

    /// `challenger`'s approved VS bust from the art pack, held as its file
    /// holds it ([`pack_bust_faces_right`]): the draw turns it to face the
    /// opponent on either side, as the ROM's busts do.
    pub fn with_pack_bust(mut self, challenger: BonusChallenger, bust: Bust) -> Self {
        let slot = RosterFighter::from(challenger).slot() as usize;
        self.busts[slot] = Some(bust);
        self.faces_right[slot] = pack_bust_faces_right(challenger);
        self.turned[slot] = None;
        self
    }

    /// Whether `fighter`'s bust faces right as held: the ROM's face left.
    pub fn bust_faces_right(&self, fighter: RosterFighter) -> bool {
        self.faces_right[fighter.slot() as usize]
    }

    /// `fighter`'s stance for his tile, facing left.
    pub fn with_stance(mut self, fighter: RosterFighter, stance: Stance) -> Self {
        self.stances[fighter.slot() as usize] = Some(stance);
        self
    }

    /// A bonus challenger's stance from his pens (facing right, as the art
    /// pack holds them), in his own colours.
    pub fn with_bonus_stance_pens(self, challenger: BonusChallenger, pens: &Pens) -> Self {
        let stance = bonus_colours(challenger).and_then(|colours| Stance::from_pens(pens, &colours));
        match stance {
            Some(stance) => self.with_stance(challenger.into(), stance.mirrored()),
            None => self,
        }
    }

    pub fn bust(&self, fighter: RosterFighter) -> Option<&Bust> {
        self.busts[fighter.slot() as usize].as_ref()
    }

    /// `fighter`'s bust turned the other way from how it is held: mirrored,
    /// and corrected first where his facing file fixes the turned bust
    /// (Sagat's eyepatch, #353).
    pub fn turned_bust(&self, fighter: RosterFighter) -> Option<Bust> {
        let slot = fighter.slot() as usize;
        self.turned[slot].as_ref().or(self.busts[slot].as_ref()).map(Bust::mirrored)
    }

    pub fn stance(&self, fighter: RosterFighter) -> Option<&Stance> {
        self.stances[fighter.slot() as usize].as_ref()
    }
}

/// Which way a challenger's `vs-bust.png` in the art pack faces as the
/// file holds it, measured against the ROM busts each was drawn from
/// (#349): Evil Ryu's was redrawn from Ryu's VS bust as the VS screen shows
/// it on the left, so it faces right; Bison's was drawn facing left after
/// Sagat's, Retsu's and Mike's, as the ROM busts in the select face.
pub const fn pack_bust_faces_right(challenger: BonusChallenger) -> bool {
    matches!(challenger, BonusChallenger::EvilRyu)
}

/// A wave 1 challenger's 16 colours: his 15 pens from his file under
/// `art/bonus/`, pen 15 transparent.
pub fn bonus_colours(challenger: BonusChallenger) -> Option<[u32; 16]> {
    let file = match challenger {
        BonusChallenger::EvilRyu => EVIL_RYU_FILE,
        BonusChallenger::Bison => BISON_FILE,
        _ => return None,
    };
    let v: serde_json::Value = serde_json::from_str(file).ok()?;
    let pens = v["pens"].as_array()?;
    if pens.len() != 15 {
        return None;
    }
    let mut colours = [0u32; 16];
    for (colour, pen) in colours.iter_mut().zip(pens) {
        let rgb = u32::from_str_radix(pen.as_str()?.trim_start_matches('#'), 16).ok()?;
        *colour = 0xff00_0000 | rgb;
    }
    Some(colours)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wave_1_challengers_colours_are_their_files_pens() {
        let evil = bonus_colours(BonusChallenger::EvilRyu).unwrap();
        assert_eq!(evil[6], 0xffff_4433, "his red eye");
        assert_eq!(evil[0], 0xff00_0000);
        let bison = bonus_colours(BonusChallenger::Bison).unwrap();
        assert_eq!(bison[0], 0xff44_0011);
        assert!(bonus_colours(BonusChallenger::ALL[2]).is_none());
    }

    #[test]
    fn the_stances_rom_palettes_are_the_fighters_sprite_palettes() {
        use crate::roster::TournamentFighter;
        let palettes: Vec<u8> = TournamentFighter::ALL.iter().map(|f| f.sprite_palette()).collect();
        assert_eq!(palettes, sf_video::stances::STANCE_PALETTES);
    }
}
