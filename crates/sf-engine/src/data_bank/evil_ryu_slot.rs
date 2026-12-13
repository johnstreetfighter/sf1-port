//! Evil Ryu's own table at his roster slot, 12 (BC3b, #339).
//!
//! He plays Ryu's 1987 moves: the table copies Ryu's ROM move headers,
//! whose streams stay the ROM's, so his walks, normals, jumps, guard and
//! Hadoken are Ryu's frame for frame. His native SF1 and SF1+ kit (the
//! Wave 1 design, section 5) is what differs:
//!
//! - **Metsu Shoryuken** (`0x19`): the Shoryuken's rise with two hits on
//!   light and medium and three on heavy ([`METSU_HEAVY`], which the engine
//!   starts in its place on the heavy punch). The earlier hits are a light
//!   standing hit; the last is the Shoryuken's own knockdown. The records
//!   after an earlier hit reach as much further as its reaction slides the
//!   opponent back.
//! - **Dark Tatsumaki** (`0x1b`): the Tatsumaki's stream with each spin
//!   carrying him half again as far ([`DARK_TATSUMAKI_STEP`]).
//! - **Shakunetsu Hadoken** and **Ashura Senku**: the engine's Satsui kit
//!   on his side (the heavy Hadoken's red flame, the two glides), which
//!   reads no table of its own.
//! - **SF1+ command normals**: forward + MP [`ZUGAIHASATSU`] (two hits, an
//!   overhead) and forward + MK [`SENPUKYAKU`] (a hop kick), in his table
//!   at ids no 1987 move of his uses; the engine starts them in SF1+ only.
//!
//! His throw is Ryu's 1987 throw. The Satsui drawings the engine loads
//! itself (the Ashura glide, the demon's grab and finish) are written here
//! when the `evil-ryu` catalogue is loaded ([`super::evil_ryu_art`]).

use super::*;
use crate::roster::BonusChallenger;

/// His table: roster slot 12.
pub const TABLE: u32 = 0x1c_0000;
/// Where his table points at the Metsu Shoryuken's three-hit form, which
/// the engine starts for the heavy punch. Its header keeps the move id
/// `0x19`, so it is the Shoryuken to everything that asks.
pub const METSU_HEAVY: u8 = 0x28;
/// Forward + MP in SF1+: the Zugaihasatsu. The id is Super Turbo Ryu's
/// Collarbone Breaker's, which the engine reads as his only in that style.
pub const ZUGAIHASATSU: u8 = 0x2a;
/// Forward + MK in SF1+: the Senpukyaku (Super Turbo Ryu's second command
/// normal's id, as above).
pub const SENPUKYAKU: u8 = 0x2b;
/// Ryu's Tatsumaki moves 16 pixels a spin; his carries him 24.
pub const DARK_TATSUMAKI_STEP: i8 = 24;
/// The Metsu's earlier hits' damage, out of the 48-point bar. The last
/// hit is the Satsui Shoryuken's knockdown, 14 points.
pub const METSU_EARLY_DAMAGE: u8 = 2;

const RYU_TABLE: u32 = 0x1605c;
const SHORYUKEN_STREAM: u32 = 0x1200;
const SHORYUKEN_HIT: u32 = 0x45efa;
/// How much further a record reaches for each earlier hit: a light hit's
/// reaction first slides the opponent back 16 pixels, and the margin covers
/// the styles whose hurtboxes are narrower.
const METSU_REACH: u8 = 24;
const TATSUMAKI_STREAM: u32 = 0x13ea;
/// The Tatsumaki's step record: one 16-pixel step a spin.
const TATSUMAKI_STEP_RECORD: u32 = 0x14f6;
/// A light standing punch's hit entry, for the Metsu's earlier hits and
/// the Zugaihasatsu's.
const LIGHT_HIT_ENTRY: u32 = 0x45c88;

pub(super) struct Built {
    pub region: Region,
    pub throw: ThrowEntry,
    pub art: Option<EvilRyuArt>,
}

/// Build his slot. `art` is the `evil-ryu` catalogue of his Satsui drawings
/// in the sprite bank, when loaded; `ryu` Ryu's catalogue, whose throw his
/// is when loaded (as Ryu's slot builds his), the 1987 throw otherwise.
pub(super) fn build(rom: &[u8], art: Option<&Catalogue>, ryu: Option<&Catalogue>) -> Result<Built, String> {
    if rom.len() < 0x40000 {
        return Err("the program ROM is not loaded".to_owned());
    }
    let mut region = new_roster_slot(BonusChallenger::EvilRyu.into());
    let base = region.base;
    debug_assert_eq!(base, TABLE);
    for id in 0..=0x1e {
        keep_rom_header(&mut region, rom, RYU_TABLE, base, id);
    }
    for slot in [0x19, 0x1a, 0x1b] {
        set_special(&mut region, base, slot, SpecialSlot::ryu(slot));
    }
    write_metsu(rom, &mut region);
    write_dark_tatsumaki(rom, &mut region);
    write_zugaihasatsu(rom, &mut region, art);
    write_senpukyaku(rom, &mut region);
    let throw = match ryu {
        Some(catalogue) => build_throws(rom, &mut region, TournamentFighter::Ryu, catalogue, &|pose| pose)?,
        None => build_shoto_rom_throws(rom, &mut region, TournamentFighter::Ryu, &|pose| pose),
    };
    let art = art.map(|art| evil_ryu_art::write(rom, &mut region, art, ryu));
    validate_specials(&region)?;
    let region = fits(region)?;
    Ok(Built { region, throw, art })
}

/// Copy the ROM stream at `start` into `region`, each frame record changed
/// by `edit` (given its ROM address), as [`copy_rom_stream`] copies one.
fn copy_stream_with(region: &mut Region, rom: &[u8], start: u32, edit: &dyn Fn(u32, &mut [u8; 0x20])) -> u32 {
    let at = region.here();
    let mut a = start;
    for _ in 0..64 {
        match rom_b(rom, a) {
            0xff => {
                let r = rom_l(rom, a + 2);
                if r == routine::CPU_FOLLOW_UP {
                    break;
                }
                region.call(r, rom_b(rom, a + 1));
                a += 6;
            }
            0xfd => break,
            0xfe => a = rom_l(rom, a + 2),
            _ => {
                let mut record = rom_record(rom, a);
                edit(a, &mut record);
                region.put(&record);
                a += 0x20;
            }
        }
    }
    region.end();
    at
}

/// A copy of the 1987 hit entry at `source` with `damage`.
fn hit_entry(rom: &[u8], region: &mut Region, source: u32, damage: u8) -> u32 {
    let mut entry: [u8; 8] = std::array::from_fn(|i| rom_b(rom, source + i as u32));
    entry[1] = damage;
    region.put(&entry)
}

/// Ryu's ROM header `id` with its stream (and move id) replaced.
fn rom_header_with(rom: &[u8], id: u8, move_id: u8, stream: u32) -> [u8; 0x30] {
    let mut h: [u8; 0x30] = std::array::from_fn(|i| rom_b(rom, RYU_TABLE + u32::from(id) * 0x30 + i as u32));
    h[0xa] = move_id;
    h[0x2c..0x30].copy_from_slice(&stream.to_be_bytes());
    h
}

/// The Metsu Shoryuken: the Shoryuken's frames, the first active record
/// (two hits) or the first two (three hits) a light standing hit, the rest
/// the Shoryuken's knockdown.
fn write_metsu(rom: &[u8], region: &mut Region) {
    let early = hit_entry(rom, region, LIGHT_HIT_ENTRY, METSU_EARLY_DAMAGE);
    for (id, early_records) in [(0x19, 1), (METSU_HEAVY, 2)] {
        let active = std::cell::Cell::new(0u8);
        let stream = copy_stream_with(region, rom, SHORYUKEN_STREAM, &|_, record| {
            let hit = u32::from_be_bytes([record[0x1c], record[0x1d], record[0x1e], record[0x1f]]);
            if hit != SHORYUKEN_HIT {
                return;
            }
            let k = active.get();
            active.set(k + 1);
            if k < early_records {
                record[0x1c..0x20].copy_from_slice(&early.to_be_bytes());
            }
            // Each earlier hit's reaction slides the opponent back
            // METSU_REACH pixels: the later records reach that much further.
            let reach = METSU_REACH * k.min(early_records);
            record[0x18] = (record[0x18] as i8).saturating_add((reach / 2) as i8) as u8;
            record[0x19] = record[0x19].saturating_add(reach / 2);
        });
        let h = rom_header_with(rom, 0x19, 0x19, stream);
        put_header(region, region.base, id, &h);
    }
}

/// The dark Tatsumaki: the Tatsumaki's frames, each spin's step longer.
fn write_dark_tatsumaki(rom: &[u8], region: &mut Region) {
    let stream = copy_stream_with(region, rom, TATSUMAKI_STREAM, &|at, record| {
        if at == TATSUMAKI_STEP_RECORD {
            record[7] = DARK_TATSUMAKI_STEP as u8;
        }
    });
    let h = rom_header_with(rom, 0x1b, 0x1b, stream);
    put_header(region, region.base, 0x1b, &h);
}

/// Forward + MP in SF1+: the Zugaihasatsu, a two-hit overhead on the 1987
/// Collarbone Breaker's frames, drawn as his when his drawings are loaded.
/// The timing is the SF4 one his SF4 kit plays (FAT's USF4 data: 17
/// frames of startup, active 2 (1) 2, recovery 18), with the 1987 light
/// hit entry's 1 and 2 points.
fn write_zugaihasatsu(rom: &[u8], region: &mut Region, art: Option<&Catalogue>) {
    const WINDUP_FRAMES: u8 = 11;
    const STARTUP: u8 = 17;
    const STANCE_FRAMES: u8 = 5;
    const RECOVERY: u8 = 18;
    let [windup, strike, retract] = evil_ryu_art::COLLARBONE;
    let mut boxes = rom_boxes(rom, strike);
    boxes[12..16].copy_from_slice(&[2, 24, 21, 30]);
    let (ready, windup_boxes) = drawn_pose(art, "zugaihasatsu-1@windup", (rom_pose(rom, windup), rom_boxes(rom, windup)));
    let (active, boxes) = drawn_pose(art, "zugaihasatsu-2@strike", (rom_pose(rom, strike), boxes));
    let (stance, stance_boxes) = header_pose(rom, RYU_TABLE + MOVE_HEADER_SIZE);
    let recovery = rom_pose(rom, retract);
    let first_hit = hit_entry(rom, region, LIGHT_HIT_ENTRY, 1);
    let second_hit = hit_entry(rom, region, LIGHT_HIT_ENTRY, 2);
    let (origin, shift) = ground_origin_record(region, ready, active);
    let stream = region.here();
    let mut s = Stream::new(region, ready, ready.top_on_ground());
    s.travel(ready, ready.top_on_ground(), STARTUP - 1 - WINDUP_FRAMES, (0, 2), windup_boxes, 0, 0);
    s.change_origin(origin, shift);
    s.call(routine::SOUND, 0xa2);
    s.hold(active, active.top_on_ground(), 2, boxes, 0x80, first_hit);
    s.hold(active, active.top_on_ground(), 1, boxes, 0, 0);
    // The first hit's reaction slides the opponent back: the second
    // reaches that much further.
    let mut second_boxes = boxes;
    second_boxes[14] = (second_boxes[14] as i8).saturating_add((METSU_REACH / 2) as i8) as u8;
    second_boxes[15] = second_boxes[15].saturating_add(METSU_REACH / 2);
    s.hold(active, active.top_on_ground(), 2, second_boxes, 0x80, second_hit);
    s.hold(recovery, recovery.top_on_ground(), RECOVERY - STANCE_FRAMES, rom_boxes(rom, retract), 0, 0);
    s.hold(stance, stance.top_on_ground(), STANCE_FRAMES, stance_boxes, 0, 0);
    s.end();
    let first = still(ready, WINDUP_FRAMES, windup_boxes);
    let h = header(&first.bytes(), ready.top_on_ground(), 0xc2, ZUGAIHASATSU, [0; 3], stream);
    put_header(region, region.base, ZUGAIHASATSU, &h);
}

/// Forward + MK in SF1+: the Senpukyaku, a short hop kick on Ryu's 1987
/// Tatsumaki chamber and kick, as his Alpha 2 kit's, at 4 points.
fn write_senpukyaku(rom: &[u8], region: &mut Region) {
    const CHAMBER: u32 = 0x00e82;
    const TURN: u32 = 0x014d6;
    const KICK: u32 = 0x014b0;
    const RETRACT: u32 = 0x014f6;
    let [chamber, turn, kick, retract] = [CHAMBER, TURN, KICK, RETRACT].map(|at| rom_pose(rom, at));
    let [chamber_boxes, turn_boxes, mut kick_boxes, retract_boxes] = [CHAMBER, TURN, KICK, RETRACT].map(|at| rom_boxes(rom, at));
    let (stance, stance_boxes) = header_pose(rom, RYU_TABLE + MOVE_HEADER_SIZE);
    kick_boxes[12..16].copy_from_slice(&[6, 14, 34, 18]);
    let hit = hit_entry(rom, region, LIGHT_HIT_ENTRY, 4);
    let stream = region.here();
    let mut s = Stream::new(region, chamber, chamber.top_on_ground());
    s.call(routine::RISING, 0);
    s.travel(turn, turn.top_on_ground(), 4, (-3, 3), turn_boxes, 0, 0);
    s.call(routine::SOUND, 0xa2);
    s.strike(kick, 5, (0, 2), kick_boxes, 0x80, hit);
    s.call(routine::FALLING, 0);
    s.travel(retract, retract.top_on_ground() - 12, 4, (3, 1), retract_boxes, 0, 0);
    s.call(routine::TOUCHDOWN, 0);
    s.hold(stance, stance.top_on_ground(), 7, stance_boxes, 0, 0);
    s.end();
    let first = still(chamber, 6, chamber_boxes);
    let h = header(&first.bytes(), chamber.top_on_ground(), 0xc2, SENPUKYAKU, [0; 3], stream);
    put_header(region, region.base, SENPUKYAKU, &h);
}
