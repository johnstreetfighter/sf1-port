//! Evil Ryu's Satsui drawings in his playtest moves (BC8, #34).
use super::*;

/// The catalogue that carries Evil Ryu's Satsui drawings in his playtests,
/// given to [`DataBank::build`] beside the fighters'.
pub const EVIL_RYU_CATALOGUE: &str = "evil-ryu";

/// Evil Ryu's Satsui drawings in his moves: the catalogue pose's name, the
/// drawing, and the 1987 frame it stands in for. As with
/// [`super::KAGE_ART`], each drawing is laid on a grid with the same centre
/// as that frame's, which keeps its boxes and placement.
///
/// - The Collarbone Breaker (his Alpha kits) and the Ryusokyaku (his SF4
///   kits) are data-bank streams.
/// - The Ashura Senku glide, the Raging Demon's rush and its finish are
///   frames the engine loads itself: the bank holds copies of them drawing
///   him ([`DataBank::evil_ryu_frame`]).
/// - The demon's grab is the first pose of a throw of its own, a copy of
///   Ryu's ([`DataBank::evil_ryu_demon_throw`]), so his ordinary throws keep
///   theirs.
pub const EVIL_RYU_ART: [(&str, &str, ArtFrame); 9] = {
    use ArtFrame::{Record, ThrowGrab};
    [
        ("zugaihasatsu-1@windup", "zugaihasatsu-1", Record(COLLARBONE[0])),
        ("zugaihasatsu-2@strike", "zugaihasatsu-2", Record(COLLARBONE[1])),
        ("ryusokyaku-1@lift", "ryusokyaku-1", Record(sf4::KNEE_LIFT)),
        ("ryusokyaku-1@raise", "ryusokyaku-1", Record(sf4::LEG_RAISE)),
        ("ryusokyaku-2@drop", "ryusokyaku-2", Record(sf4::LEG_DROP)),
        ("ryusokyaku-2@land", "ryusokyaku-2", Record(sf4::LAND)),
        ("ashura-senku@glide", "ashura-senku", Record(GLIDE)),
        ("sgs-grab@grab", "sgs-grab", ThrowGrab),
        ("sgs-finish@victory", "sgs-finish", Record(VICTORY)),
    ]
};

/// Ryu's 1987 Collarbone Breaker wind-up, strike and retract.
pub(super) const COLLARBONE: [u32; 3] = [0x0af0, 0x0b30, 0x0b50];
/// Ryu's raised-knee kick chamber: the Ashura and demon glide.
pub(super) const GLIDE: u32 = 0x0e20;
/// Ryu's victory pose: the demon's finish.
pub(super) const VICTORY: u32 = 0x09a8;

/// The frames the engine loads itself, and the demon's grab, drawing Evil
/// Ryu, or Kage in Kage II (whose Raging Demon is the same code): copies of
/// the 1987 records with the drawings' grids, for the poses `art` has.
pub(super) fn write(
    rom: &[u8],
    region: &mut Region,
    art: &Catalogue,
    ryu: Option<&Catalogue>,
) -> EvilRyuArt {
    let mut frames = Vec::new();
    for (name, at) in [("ashura-senku@glide", GLIDE), ("sgs-finish@victory", VICTORY)] {
        if art.pose(name).is_none() {
            continue;
        }
        let (drawn, _) = drawn_pose(Some(art), name, (rom_pose(rom, at), rom_boxes(rom, at)));
        let mut record: [u8; 0x20] = std::array::from_fn(|i| rom_b(rom, at + i as u32));
        record[2..4].copy_from_slice(&drawn.code.to_be_bytes());
        record[4..6].copy_from_slice(&drawn.attr.to_be_bytes());
        record[8] = drawn.rows;
        record[9] = drawn.cols;
        frames.push((at, region.put(&record)));
    }
    let grab = |pose: PoseGeom| drawn_pose(Some(art), "sgs-grab@grab", (pose, [0; 16])).0;
    let demon_throw = match ryu {
        _ if art.pose("sgs-grab@grab").is_none() => None,
        Some(ryu) => build_throws(rom, region, TournamentFighter::Ryu, ryu, &grab).ok(),
        None => Some(build_shoto_rom_throws(rom, region, TournamentFighter::Ryu, &grab)),
    };
    EvilRyuArt { demon_throw, frames }
}
