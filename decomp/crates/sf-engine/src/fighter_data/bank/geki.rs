//! Geki as the bank builds him for a player (ADR-0050), copied from the
//! translation: his ROM table's walk-in, stance, walks, crouch, jumps and
//! win; a standing block in move 4 and his squat as his crouching block;
//! his claw thrust, front kick and crouching claw as they are; a jab, a
//! light kick, a crouching kick, a sweep and his jumps' attacks from his
//! poses, his diving claw from the top of a diagonal jump; the Shuriken on
//! the Hadoken's command and the Teleport Strike on the Tatsumaki's with a
//! punch.

use super::*;

/// The names the read model gives his specials, the Shuriken and the
/// Teleport Strike, by the slot each plays in: the move registry's, as the
/// fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::HADOKEN, "SHURIKEN"), (Move::TATSUMAKI, "TELEPORT STRIKE")];

/// His ROM move table (`0x16bfc`, thirteen moves).
const ROM_TABLE: u32 = 0x16bfc;

/// His 1987 attacks (the streams his CPU records start).
const CLAW: u32 = 0xb968; // the claw thrust
const FRONT_KICK: u32 = 0xbb54;
const SHURIKEN: u32 = 0xbf98; // the hop and throw
/// His shuriken throw, which [`ROUTINE_PROJECTILE_BY_STRENGTH`] stands
/// in for, and its three stars, steepest first (each `0x0e6e`, 4 pixels
/// a frame ahead and 3, 2, or 1 then 2 down).
const SHURIKEN_THROW: u32 = 0x4596e;
const STARS: [u32; 3] = [0x1849c, 0x184bc, 0x184dc];
/// The throw's sound.
const STAR_SOUND: u8 = 0x20;
/// A star's hit on its target (the stars' +0x14 handler): 4 damage and
/// its reaction (`0x4338e`), no score, no spark.
const STAR_HIT: u32 = 0x43348;
/// The entries his specials score with: the Hadoken's for a star, the
/// Tatsumaki's for the Teleport Strike's claw.
const HADOKEN_ENTRY: u32 = 0x4345e;
const TATSUMAKI_ENTRY: u32 = 0x46012;

/// ROM frames whose poses and boxes his streams reuse.
const CROUCH_FRAME: u32 = 0xb0b4; // 0x0fc7, his crouch
const SQUAT_FRAME: u32 = 0xb16e; // 0x0fc4, the squat his jumps leave from: his crouching block
const CHAMBER_FRAME: u32 = 0xbb7a; // 0x0f08, his front kick's chamber
/// His crouching claw (stream `0xba38`) from its crouch on: the ROM
/// stream rises from his half-crouch into it and stands him up after.
const CROUCHING_CLAW_CROUCH: u32 = 0xba5e;
const CROUCHING_CLAW_STAND_UP: u32 = 0xbb04;
const CLAW_WIND_FRAME: u32 = 0xb988; // 0x0ea0, the claw thrust's wind-up
const CLAW_FRAME: u32 = 0xb9ae; // 0x0ea6, the claw thrust
const CLAW_BACK_FRAME: u32 = 0xb9ce; // 0x0ea0, drawn back
/// His teleport's smoke (stream `0xb6a8`): the cloud at its fullest
/// (`0x11e6`), thinning (`0x1326`, `0x1329`) and its last wisps (`0x132d`).
const SMOKE_FRAMES: [u32; 4] = [0xb8be, 0xb6ae, 0xb6ce, 0xb6ee];
/// The smoke's sound (his ROM teleport's, header `+0x12`).
const SMOKE_SOUND: u8 = 0x21;
const JUMP_TOP_FRAME: u32 = 0xb18e; // 0x0fc4, the top of his straight jump
const FALL_FRAME: u32 = 0xb1ee; // 0x0f2c, his straight jump's fall
const LANDING_FRAME: u32 = 0xb214; // 0x0f04, his half-crouch
/// His diving claw (stream `0xbc24`): the claw drawn back, and the dive.
const DIVE_PREP_FRAME: u32 = 0xbca4; // 0x0eec
const DIVE_FRAME: u32 = 0xbcca; // 0x0fca

/// His jumps (ROM streams) and where each reaches its top: the apex
/// call goes before that entry.
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0xb148, 0xb1ae), (0x0a, 0xb2a8, 0xb2ee), (0x0b, 0xb3e8, 0xb42e)];

/// The bosses' 1987 block sound (every boss's ROM move 4 but his).
const BLOCK_SOUND: u8 = 0xa3;

/// Boxes for his new poses, as rectangles in each drawing (see
/// the translation's `tests/geki_player.rs`, which checks them against the pens). A kick
/// held straight out cannot be one rectangle of body: the light kick's
/// and the diagonal jump kick's body boxes hold his body, his standing
/// or tucked leg and his thigh, and the shin and foot are the attack.
pub const BOXES: [(&str, PixelBoxes); 9] = [
    ("standing_block", PixelBoxes { push: [10, 4, 52, 92], head: [31, 1, 45, 12], body: [6, 4, 54, 92], attack: None }),
    ("jab_2", PixelBoxes { push: [8, 4, 49, 92], head: [31, 1, 45, 12], body: [6, 4, 52, 92], attack: Some([64, 12, 85, 23]) }),
    ("light_kick", PixelBoxes { push: [19, 0, 65, 92], head: [20, 0, 33, 12], body: [19, 0, 51, 91], attack: Some([66, 13, 97, 32]) }),
    ("crouching_kick", PixelBoxes { push: [4, 2, 60, 64], head: [22, 0, 36, 12], body: [1, 2, 64, 64], attack: Some([66, 54, 87, 64]) }),
    ("sweep", PixelBoxes { push: [2, 4, 65, 56], head: [29, 0, 44, 12], body: [2, 4, 69, 56], attack: Some([76, 46, 96, 57]) }),
    ("jump_punch", PixelBoxes { push: [6, 0, 46, 64], head: [22, 0, 36, 12], body: [0, 0, 46, 64], attack: Some([54, 11, 72, 21]) }),
    ("jump_kick", PixelBoxes { push: [16, 4, 65, 68], head: [30, 0, 45, 12], body: [4, 2, 56, 68], attack: Some([80, 7, 97, 23]) }),
    ("jump_kick_high", PixelBoxes { push: [6, 2, 59, 76], head: [30, 2, 45, 14], body: [4, 4, 60, 79], attack: Some([72, 3, 86, 20]) }),
    ("jump_kick_down", PixelBoxes { push: [2, 4, 60, 80], head: [31, 5, 46, 17], body: [10, 10, 58, 95], attack: Some([72, 82, 90, 99]) }),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Geki);
    let mut region = new_slot(TournamentFighter::Geki);
    // His specials: the Shuriken in the Hadoken's slot on its command
    // (the 1987 one), a projectile whose stars score for themselves; the
    // Teleport Strike in the Tatsumaki's slot on the Tatsumaki's command
    // with a punch (quarter-circle back and punch, as the art pipeline
    // named it), melee on the ground, scoring as the Tatsumaki; no
    // Shoryuken.
    set_special(&mut region, base, 0x1a, SpecialSlot { tracker: 0x1c, kick: false, melee: false, low_in_air: false, score: 0 });
    set_special(&mut region, base, 0x1b, SpecialSlot { tracker: 0x16, kick: false, melee: true, low_in_air: false, score: TATSUMAKI_ENTRY });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his approved new pose; his crouch
    // and crouching block are ROM poses with their ROM boxes.
    let block = geom("standing_block")?;
    let h = header(&still(block, 1, boxes("standing_block").bytes(&block)).bytes(), block.top_on_ground(), 0x22, 0x04, [BLOCK_SOUND, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    let crouch = rom_pose(rom, CROUCH_FRAME);
    let crouch_boxes = rom_boxes(rom, CROUCH_FRAME);
    for id in [0x05, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0, 0, 0], 0);
        put_header(&mut region, base, id, &h);
    }
    let squat = rom_pose(rom, SQUAT_FRAME);
    let h = header(&still(squat, 1, rom_boxes(rom, SQUAT_FRAME)).bytes(), squat.top_on_ground(), 0x24, 0x08, [BLOCK_SOUND, 0, 0], 0);
    put_header(&mut region, base, 0x08, &h);

    // His 1987 attacks: the header is the stream's first frame, placed
    // where the CPU's stream would put it from his stance; the rest of
    // the stream is `rest` (the ROM's, ending at the CPU follow-up,
    // which ends a player's move, or a bank copy).
    let rom_attack = |region: &mut Region, id: u8, stream: u32, state: u8, rest: u32| {
        let r = rom_record(rom, stream);
        let p = rom_pose(rom, stream);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, state, id, [0, 0, 0], rest);
        put_header(region, base, id, &h);
    };
    for (id, stream) in [(0x0f, CLAW), (0x10, CLAW), (0x15, FRONT_KICK), (0x16, FRONT_KICK)] {
        rom_attack(&mut region, id, stream, 0xc2, stream + 0x20);
    }

    // His crouching claw, every strength: from his crouch, as the ROM
    // stream strikes from it, and back into it (the ROM's rise from his
    // half-crouch and its stand-up are a CPU's way in and out of a
    // crouch a player is already holding).
    let claw_rest = copy_rom_stream(
        &mut region,
        rom,
        CROUCHING_CLAW_CROUCH + 0x20,
        CopyHow { stop: Some(CROUCHING_CLAW_STAND_UP), ..CopyHow::default() },
    );
    let mut claw_crouch = rom_record(rom, CROUCHING_CLAW_CROUCH);
    claw_crouch[6] = 0; // the ROM's step down from his half-crouch
    for id in [0x11u8, 0x12, 0x13, 0x1c, 0x1d, 0x1e] {
        let h = header(&claw_crouch, rom_pose(rom, CROUCHING_CLAW_CROUCH).top_on_ground(), 0xc4, id, [0, 0, 0], claw_rest);
        put_header(&mut region, base, id, &h);
    }

    // The jab, light punch (catalogue: stance 4, jab 10, stance 10).
    let jab = geom("jab_2")?;
    let jab_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.call(routine::SOUND, 0xa1);
        s.hold(jab, jab.top_on_ground(), 10, boxes("jab_2").bytes(&jab), 0xa0, hit::LIGHT_PUNCH);
        s.hold(stance, stance.top_on_ground(), 10, stance_boxes, 0, 0);
        s.end();
        at
    };
    for id in [0x0du8, 0x0e] {
        let h = header(&still(stance, 4, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, id, [0, 0, 0], jab_stream);
        put_header(&mut region, base, id, &h);
    }

    // The light kick (catalogue: stance 4, his front kick's chamber 5,
    // the kick 10, the chamber 5, stance 10).
    let chamber = rom_pose(rom, CHAMBER_FRAME);
    let chamber_boxes = rom_boxes(rom, CHAMBER_FRAME);
    let lk = geom("light_kick")?;
    let light_kick = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(chamber, chamber.top_on_ground(), 5, chamber_boxes, 0x20, 0);
        s.call(routine::SOUND, 0xa2);
        s.hold(lk, lk.top_on_ground(), 10, boxes("light_kick").bytes(&lk), 0x80, hit::LIGHT_KICK);
        s.hold(chamber, chamber.top_on_ground(), 5, chamber_boxes, 0, 0);
        s.hold(stance, stance.top_on_ground(), 10, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, 4, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x14, [0, 0, 0], light_kick);
    put_header(&mut region, base, 0x14, &h);

    // The crouching light and medium kick (catalogue: crouch 6, kick
    // 14, crouch 14) and the sweep (crouch 6, sweep 16, crouch 16).
    for (id, name, frames, hit_fn) in [(0x17u8, "crouching_kick", 14u8, hit::CROUCHING_KICK), (0x18, "sweep", 16, hit::SWEEP)] {
        let p = geom(name)?;
        let stream = {
            let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
            let at = s.call(routine::SOUND, 0xa2);
            s.hold(p, p.top_on_ground(), frames, boxes(name).bytes(&p), 0xa0, hit_fn);
            s.hold(crouch, crouch.top_on_ground(), frames, crouch_boxes, 0, 0);
            s.end();
            at
        };
        let h = header(&still(crouch, 6, crouch_boxes).bytes(), crouch.top_on_ground(), 0xc4, id, [0, 0, 0], stream);
        put_header(&mut region, base, id, &h);
    }

    // The Shuriken: his ROM hop and throw (stream 0xbf98, his CPU's
    // shuriken attack), its timing, poses and boxes as they are, the
    // throw's star chosen by the button's strength. Each star is his ROM
    // star's template as it is but for its hit handler, which runs the
    // ROM's (0x43348) and scores the hit as the Hadoken's.
    let star_hit = region.put(&[ROUTINE_EFFECT_ROM_HIT, 0, 0, 0]);
    region.put_l(STAR_HIT);
    region.put_l(HADOKEN_ENTRY);
    let stars: Vec<u32> = STARS
        .iter()
        .map(|&rom_star| {
            let mut t: [u8; 0x20] = std::array::from_fn(|i| rom_b(rom, rom_star + i as u32));
            t[0x14..0x18].copy_from_slice(&star_hit.to_be_bytes());
            region.put(&t)
        })
        .collect();
    let throw = region.put(&[ROUTINE_PROJECTILE_BY_STRENGTH, STAR_SOUND, 0, 0]);
    for star in stars {
        region.put_l(star);
    }
    let hop = copy_rom_stream(&mut region, rom, SHURIKEN + 0x20, CopyHow { replace: &[(SHURIKEN_THROW, throw)], ..CopyHow::default() });
    rom_attack(&mut region, 0x1a, SHURIKEN, 0xc1, hop);

    // The Teleport Strike (numbers and why at `teleport`): he vanishes
    // in his smoke, reappears in it in front of the opponent and strikes
    // with his claw thrust, all his ROM frames as they are.
    let warp = region.put(&[ROUTINE_TELEPORT, 0]);
    region.put(&teleport::GAP.to_be_bytes());
    let strike = region.call(routine::SOUND, SMOKE_SOUND);
    for frame in SMOKE_FRAMES {
        region.put(&rom_record(rom, frame));
    }
    region.call(warp, 0);
    let mut reappear = rom_record(rom, SMOKE_FRAMES[0]);
    reappear[1] = teleport::REAPPEAR - 1;
    region.put(&reappear);
    region.put(&rom_record(rom, CLAW_WIND_FRAME));
    region.call(routine::SOUND, 0xa2);
    region.put(&rom_record(rom, CLAW_FRAME));
    region.put(&rom_record(rom, CLAW_BACK_FRAME));
    region.put(&still(stance, teleport::SETTLE, stance_boxes).bytes());
    region.end();
    let h = header(&still(stance, teleport::STANCE, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x1b, [0, 0, 0], strike);
    put_header(&mut region, base, 0x1b, &h);

    // The jumps' attacks, from the top of each jump.
    let air = Air {
        rom,
        jump_top: geom("jump_top")?,
        top_boxes: rom_boxes(rom, JUMP_TOP_FRAME),
        fall: rom_pose(rom, FALL_FRAME),
        fall_boxes: rom_boxes(rom, FALL_FRAME),
        landing: rom_pose(rom, LANDING_FRAME),
        landing_boxes: rom_boxes(rom, LANDING_FRAME),
        stance,
        stance_boxes,
    };
    let jp = geom("jump_punch")?;
    let jk = geom("jump_kick")?;
    let jkh = geom("jump_kick_high")?;
    let jkd = geom("jump_kick_down")?;
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // Straight up: a hang at the top, then down 2 and 4 a frame; the
    // diagonal jumps: down 3 and 4, 4 pixels a frame forward or back,
    // as his diagonal jumps fall (as Retsu's, whose arcs his match).
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [0, 2, 4], 0xa1)?;
    let s23 = air.attack(&mut region, neutral, jk, boxes("jump_kick").bytes(&jk), hit::JUMP_KICK, 0, [0, 2, 4], 0xa2)?;
    let s26 = air.attack(&mut region, neutral, jkh, boxes("jump_kick_high").bytes(&jkh), hit::JUMP_KICK, 0, [0, 2, 4], 0xa2)?;
    let s24 = air.attack(&mut region, forward, jkd, boxes("jump_kick_down").bytes(&jkd), hit::JUMP_KICK, 4, [0, 3, 4], 0xa2)?;
    let s25 = air.attack(&mut region, back, jkd, boxes("jump_kick_down").bytes(&jkd), hit::JUMP_KICK, -4, [0, 3, 4], 0xa2)?;
    // His diving claw from a diagonal jump's top: his ROM claw drawn
    // back (6 frames) and the dive (8), their poses, boxes, steps and hit
    // as the ROM's (stream 0xbc24), then his fall (7 a frame).
    let s21 = air.rom_strike(&mut region, forward, 0, Some((DIVE_PREP_FRAME, 6, (3, 1))), 0xa8, DIVE_FRAME, 8, (3, 3), 7)?;
    let s22 = air.rom_strike(&mut region, back, 0, Some((DIVE_PREP_FRAME, 6, (3, -1))), 0xa8, DIVE_FRAME, 8, (3, -3), 7)?;

    // The apex record and the jumps. The landing centre: his
    // half-crouch on the ground at the landing call.
    let landing_centre = air.landing.top_on_ground() + air.landing.half().1;
    apex_and_jumps(
        &mut region,
        rom,
        ROM_TABLE,
        base,
        &JUMPS,
        landing_centre,
        [
            [(0x20, s20), (0x20, s20), (0x20, s20)],
            [(0x21, s21), (0x21, s21), (0x21, s21)],
            [(0x22, s22), (0x22, s22), (0x22, s22)],
            [(0x23, s23), (0x23, s23), (0x26, s26)],
            [(0x24, s24), (0x24, s24), (0x24, s24)],
            [(0x25, s25), (0x25, s25), (0x25, s25)],
        ],
    );
    fits(region)
}

/// The Teleport Strike's numbers (quarter-circle back and punch; his
/// catalogue's timing).
///
/// - **Startup 30**: his stance 4, the smoke 16 (the cloud, thinning,
///   the last wisps, 4 each), then he is moved, then the cloud he
///   reappears in 6 and the claw's wind-up 4; the claw is out on the
///   31st frame. Long enough to see coming and walk or block, as a
///   teleport that homes on the opponent should be.
/// - **Unhittable in his smoke**: the ROM smoke frames' flag (`0x08`),
///   from the 5th frame to the 26th, as his 1987 teleport is. He passes
///   through a projectile, but not through the strike's wind-up.
/// - **Where he reappears**: [`GAP`] pixels in front of the opponent's
///   centre on his own side, the middle of his claw thrust's reach (its
///   box `0xb9ae` is 68 to 92 ahead of him, and a body box ~16 each way
///   is hit from 52 to 108), so a standing opponent who stays put is hit.
///   At the moment of the warp he is never put behind the opponent (he
///   reappears on the side he faces from), so the teleport itself does
///   not cross up; the opponent can still move or jump over him in the
///   10 frames before the claw.
/// - **The strike** is his ROM claw thrust as it is: active 13, damage 10
///   deep and 6 otherwise (`0x464f0`), blocked high or low. It scores as
///   the Tatsumaki.
/// - **Recovery 14** (the claw drawn back 4, stance 10): a guarded
///   strike can be punished.
pub mod teleport {
    pub const STANCE: u8 = 4;
    pub const REAPPEAR: u8 = 6;
    pub const SETTLE: u8 = 10;
    /// How far in front of the opponent's centre he reappears.
    pub const GAP: u16 = 72;
}
