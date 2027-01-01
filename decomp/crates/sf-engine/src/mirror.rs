//! The mirror palette: in a versus match of one fighter against himself,
//! the second player's body drawn in pens of its own (sf1-port's
//! ADR-0067). None in 1987, which draws both in the same palette.
//!
//! A direct start gives the mirror, and the game keeps it as its own state
//! while the versus match it was given for is played. It is put on the
//! scene when the scene is built, never in the original's object or palette
//! RAM, so the game reads its sprites as the ROM drew them: each of the
//! second player's cells in the mirror's source row is drawn in its slot
//! instead, and the slot's row holds the mirror's pens and the source
//! row's last pen. His cells in another row, and every effect's, keep
//! theirs.

use sf_video::scene::SceneState;

use crate::canonical::canonical_struct;
use crate::display::state::Effects;
use crate::fighter::PlayerId;
use crate::fighters::state::{FighterSlot, CELLS};
use crate::state::GameState;

/// The sprite palettes' place in palette RAM, and the bytes of each row.
const SPRITE_PALETTES: usize = 0x400;
const ROW: usize = 32;

/// A mirror palette: the row the second player's body is drawn in, the
/// slot it is drawn in instead, and the slot's first fifteen pens, in the
/// palette RAM's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mirror {
    pub from: u8,
    pub slot: u8,
    pub pens: [u16; 15],
}

canonical_struct!(Mirror, "Mirror.v1", { from, slot, pens });

/// The mirror, while the versus match it was given for is played.
fn held(game: &GameState) -> Option<&Mirror> {
    game.mirror.as_ref().filter(|_| crate::stages::versus_played(game))
}

/// The palette `who`'s body is drawn in, whose first cell names `palette`.
pub(crate) fn body_palette(game: &GameState, who: PlayerId, palette: u8) -> u8 {
    match held(game) {
        Some(mirror) if who == PlayerId::P2 && palette == mirror.from => mirror.slot,
        _ => palette,
    }
}

/// Put the mirror, if one is held, on `scene`, built from `game`.
pub(crate) fn apply(game: &GameState, scene: &mut SceneState) {
    let Some(mirror) = held(game) else { return };
    let Some(slot) = game.players.p2.fighter else { return };
    let row = |palette: u8| SPRITE_PALETTES + usize::from(palette) * ROW;
    let (to, from) = (row(mirror.slot), row(mirror.from));
    for (pen, word) in mirror.pens.iter().enumerate() {
        scene.paletteram[to + 2 * pen..to + 2 * pen + 2].copy_from_slice(&word.to_be_bytes());
    }
    let last = 2 * mirror.pens.len();
    scene.paletteram.copy_within(from + last..from + ROW, to + last);
    let index = FighterSlot::ALL.iter().position(|&s| s == slot).expect("one of the fighters");
    let first = Effects::OBJECTS + index * CELLS;
    for cell in &mut scene.sprites[first..first + CELLS] {
        if cell.attribute & 0xf == u16::from(mirror.from) {
            cell.attribute = (cell.attribute & !0xf) | u16::from(mirror.slot);
        }
    }
}
