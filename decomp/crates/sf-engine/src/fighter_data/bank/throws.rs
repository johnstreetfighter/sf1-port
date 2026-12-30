//! A fighter's throw as the bank builds it (ADR-0059), copied from the
//! translation (`crates/sf-engine/src/data_bank.rs`, `write_throw_pair`,
//! `build_throws` and `build_shoto_rom_throws`): the move he throws with,
//! and the move he plays when he is thrown, written into a scratch beside
//! the ROM as the bank writes them, for the loader to read as typed data.
//!
//! The thrower's move holds each pose of his throw. The one thrown is
//! seized, lifted in two airborne poses, slammed onto the mat and gets up;
//! between them his stream calls the arc, the slam and the getting up.

use super::{header, rom_w, catalogue_pose, PoseGeom, Poses, Rec, Region, Stream, GROUND};
use super::{ROUTINE_THROW_ARC, ROUTINE_THROW_GET_UP, ROUTINE_THROW_SLAM};
use crate::fighter_data::rom::ThrowAt;
use crate::fighter_data::TournamentFighter;

/// The move number of a thrower's move, among the attacks.
pub const THROW_MOVE: u8 = 0x27;
/// The move number of a fighter's being thrown, among the reactions.
pub const THROWN_MOVE: u8 = 0x3e;

/// A fighter's throw as his art draws it: the poses of his throw, of his
/// being thrown (seized, two in the air, lying) and of his getting up, by
/// name, each with the frames it is held.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThrowMoves {
    pub throw: Vec<(String, u8)>,
    pub thrown: Vec<(String, u8)>,
    pub get_up: Vec<(String, u8)>,
}

/// The throw's poses whose drawings already turn away from the one
/// thrown: the art draws Ryu's and Ken's turn and heave so, and Lee's
/// recovery too. The same pose outside the throw keeps its facing.
fn turned_away(fighter: TournamentFighter, pose: &str) -> bool {
    match fighter {
        TournamentFighter::Ryu | TournamentFighter::Ken => matches!(pose, "throw_turn" | "throw_heave"),
        TournamentFighter::Lee => matches!(pose, "throw_turn" | "throw_heave" | "throw_recover"),
        _ => false,
    }
}

/// His palette, as his table's first header has it.
fn palette(rom: &[u8], fighter: TournamentFighter) -> u16 {
    rom_w(rom, fighter.moves() + 0x30 + 2) & 0x3ff
}

/// Write `fighter`'s throw from his art: his `poses` and the throw's
/// moves.
pub(crate) fn from_art(rom: &[u8], region: &mut Region, fighter: TournamentFighter, poses: &Poses, moves: &ThrowMoves) -> Result<ThrowAt, String> {
    let palette = palette(rom, fighter);
    if moves.throw.is_empty() || moves.thrown.len() < 4 || moves.get_up.len() < 3 {
        return Err("his throw moves have too few poses".to_owned());
    }
    let mut throw = Vec::with_capacity(moves.throw.len());
    let mut back_turned = 0u64;
    for (index, (name, frames)) in moves.throw.iter().enumerate() {
        throw.push((catalogue_pose(poses, name, palette)?, *frames));
        if turned_away(fighter, name) {
            let bit = index.checked_sub(1).ok_or("his grab cannot be drawn turned away")?;
            back_turned |= 1u64.checked_shl(bit as u32).ok_or("his throw has more frames than fit")?;
        }
    }
    let thrown = |n: usize| Ok::<_, String>((catalogue_pose(poses, &moves.thrown[n].0, palette)?, moves.thrown[n].1));
    let thrown = [thrown(0)?, thrown(1)?, thrown(2)?, thrown(3)?];
    // The getting up's first pose is his lying, which his being thrown
    // already holds, and its last his stance, which the move's end gives.
    let middle = &moves.get_up[1..moves.get_up.len() - 1];
    let get_up = middle
        .iter()
        .map(|(name, frames)| Ok((catalogue_pose(poses, name, palette)?, *frames)))
        .collect::<Result<Vec<_>, String>>()?;
    Ok(write(region, &throw, thrown, &get_up, back_turned))
}

/// Write Ryu's or Ken's throw from the ROM's poses alone, as the
/// translation gives them when it has no art.
pub(crate) fn from_rom(rom: &[u8], region: &mut Region, fighter: TournamentFighter) -> ThrowAt {
    let palette = palette(rom, fighter);
    let base: u16 = if fighter == TournamentFighter::Ken { 0x0800 } else { 0x0000 };
    let pose = |code: u16, large: bool, rows: u8, cols: u8, anchor: [i16; 2]| PoseGeom {
        code: base + code,
        attr: palette | if large { 0x400 } else { 0 },
        rows,
        cols,
        anchor,
    };
    let stance = pose(0x0063, true, 2, 1, [-32, -96]);
    let crouch = pose(0x0120, false, 3, 2, [-24, -64]);
    let rising = pose(0x0480, true, 1, 1, [-32, -64]);
    let lying = pose(0x0484, true, 0, 3, [-64, -32]);
    let grabbed = pose(0x00c0, true, 2, 1, [-32, -96]);
    let grab = pose(0x042a, true, 2, 2, [-32, -96]);
    let thrown_1 = pose(0x0480, true, 1, 1, [-32, -96]);
    let thrown_2 = pose(0x0480, true, 1, 1, [-32, -112]);
    write(
        region,
        &[(grab, 8), (grab, 10), (stance, 16)],
        [(grabbed, 8), (thrown_1, 8), (thrown_2, 8), (lying, 30)],
        &[(rising, 12), (crouch, 10)],
        0,
    )
}

/// Write the throw's two moves: the thrower's holds of `throw`, and the
/// one thrown's seizure, arc, slam, lying and getting up.
fn write(region: &mut Region, throw: &[(PoseGeom, u8)], thrown: [(PoseGeom, u8); 4], get_up: &[(PoseGeom, u8)], back_turned: u64) -> ThrowAt {
    // A pose's pushbox reaches down to the ground line from its grid's
    // centre: each pose's anchor puts the floor at its own distance, and a
    // standing reach would lift a lying pose off the mat.
    let ground_boxes = |pose: PoseGeom, mut boxes: [u8; 16]| {
        let below = GROUND - (pose.top_on_ground() + pose.half().1);
        boxes[1] = u8::try_from(below).expect("a throw pose's reach to the ground fits a byte");
        boxes
    };
    let throw_boxes = |pose| ground_boxes(pose, [0x30, 0x30, 0x0c, 0x0c, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let get_up_boxes = |pose| ground_boxes(pose, [0x30, 0x30, 0x10, 0x10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    let first = |pose: PoseGeom, frames: u8| {
        Rec { hold: 0, dur: frames - 1, pose, dy: 0, dx: 0, boxes: throw_boxes(pose), flags: 0x08, x_offset: pose.x_offset(), hit: 0 }.bytes()
    };

    let (grab, grab_frames) = throw[0];
    let throw_stream = region.here();
    let mut s = Stream::new(region, grab, grab.top_on_ground());
    for &(pose, frames) in &throw[1..] {
        s.hold(pose, pose.top_on_ground(), frames, throw_boxes(pose), 0x08, 0);
    }
    s.end();
    let throw = region.put(&header(&first(grab, grab_frames), grab.top_on_ground(), 0xc2, THROW_MOVE, [1, 0, 0], throw_stream));

    let arc = region.put(&[ROUTINE_THROW_ARC, 0]);
    let slam = region.put(&[ROUTINE_THROW_SLAM, 0]);
    let get_up_start = region.put(&[ROUTINE_THROW_GET_UP, 0]);
    let [(grabbed, grabbed_frames), (thrown_1, frames_1), (thrown_2, frames_2), (lying, _)] = thrown;
    let thrown_stream = region.here();
    let mut s = Stream::new(region, grabbed, grabbed.top_on_ground());
    s.call(arc, 0);
    s.travel(thrown_1, thrown_1.top_on_ground(), frames_1, (0, -2), throw_boxes(thrown_1), 0x08, 0);
    s.travel(thrown_2, thrown_2.top_on_ground(), frames_2, (0, -2), throw_boxes(thrown_2), 0x08, 0);
    s.call(slam, 0);
    // He lies 18 frames, whatever the art gives, as the translation has him.
    s.hold(lying, lying.top_on_ground(), 18, throw_boxes(lying), 0x08, 0);
    s.call(get_up_start, 0);
    for &(pose, frames) in get_up {
        s.hold(pose, pose.top_on_ground(), frames, get_up_boxes(pose), 0x08, 0);
    }
    s.end();
    let thrown = region.put(&header(&first(grabbed, grabbed_frames), grabbed.top_on_ground(), 0x8a, THROWN_MOVE, [0, 0, 0], thrown_stream));
    ThrowAt { throw, thrown, back_turned }
}
