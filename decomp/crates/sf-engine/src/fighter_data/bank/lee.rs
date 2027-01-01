//! Lee as the bank builds him for a player (ADR-0050), copied from
//! the translation.
//!
//! Lee: his ROM table's walk-in, stance, walks, jumps and
//! win; his ROM standing block (`0xf236`) with his stance's hurtboxes as a
//! held posture, and his catalogue's crouch and crouching block (`0x05..=0x08`
//! are empty in his ROM table); his five 1987 standing attacks and his ROM
//! sweep (`0xfc8e`) as they are; his crouching punch and crouching light and
//! medium kick from his catalogue; his straight-up HK jump kick (`0xfaec`) and
//! diagonal flying kicks (`0xf788`, `0xf92a`) from their ROM frames and his
//! other jump attacks from his catalogue; the Zesshouohken on the Hadoken's
//! command and the Double Kick on the Tatsumaki's; and his SF1+ command
//! normals (ADR-0064), kept out of his table: the knee-up kick on forward
//! and a heavy kick in a straight-up or back jump, and the dive kick on down
//! and a medium kick in any jump.

use super::command_normals::CommandNormal;
use super::*;

/// The names the read model gives his specials, the Zesshouohken and the
/// Double Kick, by the slot each plays in: the move registry's, as the
/// fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::HADOKEN, "ZESSHOUOHKEN"), (Move::TATSUMAKI, "DOUBLE KICK")];

/// His ROM move table (`0x175bc`, thirteen moves; `0x05..=0x08` are empty).
const ROM_TABLE: u32 = 0x175bc;

/// His 1987 standing attacks and sweep (the streams his CPU records
/// start). His palm strike starts with a sound call (`0xf366`: `0xa1`),
/// then its first frame at `0xf36c`.
const PALM_SOUND: u8 = 0xa1;
const PALM_FIRST: u32 = 0xf36c;
const STRAIGHT: u32 = 0xf3d6;
const LUNGE_PUNCH: u32 = 0xf4a6;
const SIDE_KICK: u32 = 0xf5c8;
const HIGH_KICK: u32 = 0xf678;
const SWEEP: u32 = 0xfc8e;

/// ROM frames whose poses and boxes his streams reuse.
const BLOCK_FRAME: u32 = 0xf236; // 0x1f40, his standing block
const JUMP_TOP_FRAME: u32 = 0xeeb6; // 0x1e4c, the top of his jump
const FALL_FRAME: u32 = 0xef16; // 0x1e40, his jump's take-off and fall
const LANDING_FRAME: u32 = 0xef3c; // 0x1e44, his landing pose
/// His 1987 jumping kicks: the straight-up kick (`0xfaec`), the forward
/// flying kick (`0xf788`) and the back flying kick (`0xf92a`).
const NEUTRAL_KICK_PREP: u32 = 0xfbb2; // 0x1e48
const NEUTRAL_KICK_FRAME: u32 = 0xfbd8; // 0x1ea8
const FLYING_KICK_PREP: u32 = 0xf854; // 0x1f0c
const FORWARD_FLYING_KICK_FRAME: u32 = 0xf874; // 0x1ec0
const BACK_FLYING_KICK_FRAME: u32 = 0xfa16; // 0x1ec0
/// The ROM frames his Zesshouohken and Double Kick show as they are.
const ZESSH_STEP_FRAME: u32 = 0xf55e; // 0x1ccc, his lunge punch's recovery step
const ZESSH_READY_FRAME: u32 = 0xf57e; // 0x1c60, his lunge punch's settle
const STEP_FRAME: u32 = 0xf5c8; // 0x1ccc, his side kick's first step
const SIDE_CHAMBER_FRAME: u32 = 0xf5e8; // 0x1d28, his side kick's chamber
const SIDE_KICK_FRAME: u32 = 0xf60e; // 0x1d80, his side kick
const SIDE_CHAMBER_RECOVER_FRAME: u32 = 0xf62e; // 0x1d28, his side kick's retraction
const HIGH_STEP_FRAME: u32 = 0xf698; // 0x1ccc, his high kick's 16px step forward
const HIGH_CHAMBER_FRAME: u32 = 0xf6be; // 0x1d2c, his high kick's chamber
const HIGH_KICK_FRAME: u32 = 0xf6de; // 0x1d86, his high kick
const HIGH_FOLLOW_FRAME: u32 = 0xf6fe; // 0x1de6, his high kick's follow-through
const HIGH_LAND_FRAME: u32 = 0xf71e; // 0x1d8c, his high kick's landing
const HIGH_SETTLE_FRAME: u32 = 0xf73e; // 0x1c60, his high kick's settle

/// His jumps (ROM streams) and where each reaches its top: the apex
/// call goes before that entry.
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0xee30, 0xeeb6), (0x0a, 0xefb0, 0xf016), (0x0b, 0xf0f0, 0xf156)];

/// The entries his specials score with: the Hadoken's for the
/// Zesshouohken, the Tatsumaki's for the Double Kick (their 1987 slots').
const HADOKEN_ENTRY: u32 = 0x4345e;
const TATSUMAKI_ENTRY: u32 = 0x46012;

/// Boxes for his new poses, as rectangles in each drawing (see
/// the translation's `tests/lee_player.rs`, which checks them against the pens).
pub const BOXES: [(&str, PixelBoxes); 13] = [
    ("crouch", PixelBoxes { push: [6, 14, 44, 64], head: [11, 2, 25, 14], body: [2, 6, 46, 64], attack: None }),
    ("dive_kick_chamber", PixelBoxes { push: [6, 12, 44, 66], head: [24, 2, 36, 10], body: [4, 6, 46, 67], attack: None }),
    (
        "dive_kick",
        PixelBoxes { push: [8, 10, 64, 56], head: [22, 2, 36, 10], body: [4, 6, 72, 60], attack: Some([74, 54, 88, 62]) },
    ),
    ("knee_up", PixelBoxes { push: [4, 16, 44, 84], head: [7, 2, 19, 12], body: [0, 12, 46, 84], attack: None }),
    (
        "knee_up_kick",
        PixelBoxes { push: [24, 14, 68, 80], head: [37, 2, 49, 12], body: [22, 4, 68, 80], attack: Some([82, 46, 102, 62]) },
    ),
    ("crouching_block", PixelBoxes { push: [6, 14, 44, 64], head: [11, 2, 25, 14], body: [1, 6, 45, 66], attack: None }),
    (
        "crouching_punch",
        PixelBoxes { push: [6, 12, 42, 64], head: [11, 2, 25, 14], body: [1, 6, 45, 64], attack: Some([33, 10, 69, 16]) },
    ),
    (
        "crouching_kick",
        PixelBoxes { push: [6, 14, 42, 64], head: [11, 2, 25, 14], body: [1, 6, 48, 64], attack: Some([48, 48, 71, 62]) },
    ),
    (
        "jump_punch",
        PixelBoxes { push: [2, 14, 48, 54], head: [17, 2, 32, 13], body: [1, 13, 45, 68], attack: Some([45, 15, 65, 24]) },
    ),
    (
        "jump_punch_down",
        PixelBoxes { push: [2, 18, 48, 54], head: [17, 2, 32, 13], body: [1, 13, 46, 68], attack: Some([46, 30, 66, 45]) },
    ),
    (
        "jump_kick",
        PixelBoxes { push: [2, 18, 48, 58], head: [17, 2, 32, 13], body: [1, 13, 49, 60], attack: Some([49, 44, 87, 59]) },
    ),
    ("zessh_gather", PixelBoxes { push: [6, 25, 52, 95], head: [20, 8, 35, 20], body: [5, 24, 54, 96], attack: None }),
    (
        "zessh_strike",
        PixelBoxes { push: [28, 16, 74, 72], head: [47, 2, 62, 14], body: [12, 12, 76, 80], attack: Some([76, 2, 107, 36]) },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Lee);
    let mut region = new_slot(TournamentFighter::Lee);
    // His specials: the Zesshouohken in the Hadoken's slot on its command
    // (quarter-circle forward and punch, as the art pipeline named it),
    // the Double Kick in the Tatsumaki's on its command (quarter-circle
    // back and kick); both melee on the ground, scoring as the specials
    // whose slots they take. No Shoryuken.
    set_special(&mut region, base, 0x1a, SpecialSlot { tracker: 0x1c, kick: false, melee: true, low_in_air: false, score: HADOKEN_ENTRY });
    set_special(&mut region, base, 0x1b, SpecialSlot { tracker: 0x16, kick: true, melee: true, low_in_air: false, score: TATSUMAKI_ENTRY });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his ROM block's pose (`0xf236`) with
    // his stance's hurtboxes (the ROM block zeroes his head box).
    // His ROM table has no crouch (`0x05..=0x08` are empty), so his
    // crouches and crouching block come from his catalogue.
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let block = rom_pose(rom, BLOCK_FRAME);
    let mut block_boxes = rom_boxes(rom, BLOCK_FRAME);
    block_boxes[4..12].copy_from_slice(&stance_boxes[4..12]);
    let h = header(&still(block, 1, block_boxes).bytes(), block.top_on_ground(), 0x22, 0x04, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    let crouch = geom("crouch")?;
    let crouch_boxes = boxes("crouch").bytes(&crouch);
    for id in [0x05u8, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0, 0, 0], 0);
        put_header(&mut region, base, id, &h);
    }
    let crouching_block = geom("crouching_block")?;
    let h = header(
        &still(crouching_block, 1, boxes("crouching_block").bytes(&crouching_block)).bytes(),
        crouching_block.top_on_ground(),
        0x24,
        0x08,
        [block_sound, 0, 0],
        0,
    );
    put_header(&mut region, base, 0x08, &h);

    // His five 1987 standing attacks and his ROM sweep (`0xfc8e`), each
    // streaming its ROM records as they are (`art/recipes/lee.json`):
    // palm strike on LP (`0x0d`, `0x0e`), straight on MP (`0x0f`), lunge
    // punch on HP (`0x10`), side kick on LK and MK (`0x14`, `0x15`),
    // stepping high kick on HK (`0x16`), and sweep on crouching HK (`0x18`).
    let rom_attack = |region: &mut Region, id: u8, first: u32, sound: u8| {
        let r = rom_record(rom, first);
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, [sound, 0, 0], first + 0x20);
        put_header(region, base, id, &h);
    };
    for id in [0x0du8, 0x0e] {
        rom_attack(&mut region, id, PALM_FIRST, PALM_SOUND);
    }
    for (id, stream) in [(0x0fu8, STRAIGHT), (0x10, LUNGE_PUNCH), (0x14, SIDE_KICK), (0x15, SIDE_KICK), (0x16, HIGH_KICK), (0x18, SWEEP)] {
        rom_attack(&mut region, id, stream, 0);
    }

    // The crouching punch, every strength (catalogue: crouch 6, punch 12,
    // crouch 10).
    let cp = geom("crouching_punch")?;
    let cp_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa1);
        s.hold(cp, cp.top_on_ground(), 12, boxes("crouching_punch").bytes(&cp), 0xa0, hit::CROUCHING_PUNCH);
        s.hold(crouch, crouch.top_on_ground(), 10, crouch_boxes, 0, 0);
        s.end();
        at
    };
    for id in [0x11u8, 0x12, 0x13, 0x1c, 0x1d, 0x1e] {
        let h = header(&still(crouch, 6, crouch_boxes).bytes(), crouch.top_on_ground(), 0xc4, id, [0, 0, 0], cp_stream);
        put_header(&mut region, base, id, &h);
    }

    // The crouching light and medium kick (catalogue: crouch 6, kick 14,
    // crouch 14).
    let ck = geom("crouching_kick")?;
    let ck_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(ck, ck.top_on_ground(), 14, boxes("crouching_kick").bytes(&ck), 0xa0, hit::CROUCHING_KICK);
        s.hold(crouch, crouch.top_on_ground(), 14, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(crouch, 6, crouch_boxes).bytes(), crouch.top_on_ground(), 0xc4, 0x17, [0, 0, 0], ck_stream);
    put_header(&mut region, base, 0x17, &h);

    // The Zesshouohken (numbers and why at `zesshou`): he gathers his
    // hands at his waist and lunges across the stage with a twin-palm
    // thrust, settling through his lunge punch's recovery poses.
    let gather = geom("zessh_gather")?;
    let strike = geom("zessh_strike")?;
    let step = rom_pose(rom, ZESSH_STEP_FRAME);
    let ready = rom_pose(rom, ZESSH_READY_FRAME);
    let gather_boxes = boxes("zessh_gather").bytes(&gather);
    let nudge = strike.top_on_ground() - (gather.top_on_ground() + gather.half().1 - strike.half().1);
    let origin = pose_origin_record(&mut region, nudge, 0xa1);
    let zesshou_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(gather, gather.top_on_ground(), zesshou::GATHER - 1, gather_boxes, 0x20, 0);
        let top = s.top;
        s.hold(gather, top, 1, gather_boxes, 0, 0);
        s.change_origin(origin, nudge);
        s.strike(strike, zesshou::STRIKE, (0, zesshou::SPEED), boxes("zessh_strike").bytes(&strike), 0x80, zesshou::HIT);
        s.hold(step, step.top_on_ground(), zesshou::STEP, rom_boxes(rom, ZESSH_STEP_FRAME), 0, 0);
        s.hold(ready, ready.top_on_ground(), zesshou::READY, rom_boxes(rom, ZESSH_READY_FRAME), 0, 0);
        s.hold(stance, stance.top_on_ground(), zesshou::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, zesshou::STANCE, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x1a, [0, 0, 0], zesshou_stream);
    put_header(&mut region, base, 0x1a, &h);

    // The Double Kick (numbers and why at `double_kick`): his side kick
    // and his stepping high kick in one combination (`0xf5c8` into
    // `0xf698..=0xf75e`), his ROM poses, step and boxes as they are at
    // his catalogue's timing.
    let put_rom = |region: &mut Region, frame: u32, frames: u8| -> u32 {
        let mut r = rom_record(rom, frame);
        r[0] = 0;
        r[1] = frames - 1;
        region.put(&r)
    };
    let dk_stream = put_rom(&mut region, SIDE_CHAMBER_FRAME, double_kick::SIDE_CHAMBER_1);
    region.call(routine::SOUND, 0xa2);
    put_rom(&mut region, SIDE_KICK_FRAME, double_kick::SIDE_KICK);
    put_rom(&mut region, SIDE_CHAMBER_RECOVER_FRAME, double_kick::SIDE_CHAMBER_2);
    put_rom(&mut region, HIGH_STEP_FRAME, double_kick::STEP_2);
    put_rom(&mut region, HIGH_CHAMBER_FRAME, double_kick::HIGH_CHAMBER);
    region.call(routine::SOUND, 0xa2);
    put_rom(&mut region, HIGH_KICK_FRAME, double_kick::HIGH_KICK);
    put_rom(&mut region, HIGH_FOLLOW_FRAME, double_kick::HIGH_FOLLOW);
    put_rom(&mut region, HIGH_LAND_FRAME, double_kick::HIGH_LAND);
    put_rom(&mut region, HIGH_SETTLE_FRAME, double_kick::HIGH_SETTLE);
    region.put(&still(stance, double_kick::SETTLE, stance_boxes).bytes());
    region.end();
    let mut step_first = rom_record(rom, STEP_FRAME);
    step_first[0] = 0;
    step_first[1] = double_kick::STEP_1 - 1;
    let h = header(&step_first, rom_pose(rom, STEP_FRAME).top_on_ground(), 0xc2, 0x1b, [0, 0, 0], dk_stream);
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
    let jpd = geom("jump_punch_down")?;
    let jk = geom("jump_kick")?;
    // The neutral CPU header keeps the standing centre for its taller
    // landing/takeoff grid. Player takeoff needs that pose's grounded
    // centre instead; translate this whole arc, including its authored
    // jump-attack apex, by the same origin conversion.
    let neutral_header = ROM_TABLE + 9 * 0x30;
    let (neutral_pose, _) = header_pose(rom, neutral_header);
    let neutral_origin = air.landing.top_on_ground() + air.landing.half().1
        - (neutral_pose.top_on_ground() + neutral_pose.half().1);
    let mut apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    apex[0] += neutral_origin;
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // His straight-up jump (`0xee30`) rises 44 pixels from his landing
    // centre to its top; his diagonal jumps (`0xefb0`, `0xf0f0`) skip the
    // 8-pixel drop before the top (`0xee76`) and rise 68 pixels, moving 5
    // pixels a frame across.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [0, 2, 2], 0xa1)?;
    let s21 = air.attack(&mut region, forward, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 5, [0, 2, 3], 0xa1)?;
    let s22 = air.attack(&mut region, back, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -5, [0, 2, 3], 0xa1)?;
    let s23 = air.attack(&mut region, neutral, jk, boxes("jump_kick").bytes(&jk), hit::JUMP_KICK, 0, [0, 2, 2], 0xa2)?;
    // His three 1987 jump kicks (`0xfaec` on straight-up HK, `0xf788` and
    // `0xf92a` on the diagonal jumps), from the top of the jump: each
    // chambers and strikes for 8 frames as his ROM stream does, then falls
    // the remaining 24 pixels in 3 frames at his jump's 8 pixels a frame.
    let s26 = air.rom_strike(
        &mut region,
        neutral,
        0,
        Some((NEUTRAL_KICK_PREP, 3, (-4, 0))),
        0xa2,
        NEUTRAL_KICK_FRAME,
        8,
        (4, 0),
        8,
    )?;
    let s24 = air.rom_strike(
        &mut region,
        forward,
        3,
        Some((FLYING_KICK_PREP, 1, (4, 5))),
        0xa2,
        FORWARD_FLYING_KICK_FRAME,
        8,
        (5, 5),
        8,
    )?;
    let s25 = air.rom_strike(
        &mut region,
        back,
        3,
        Some((FLYING_KICK_PREP, 1, (4, -5))),
        0xa2,
        BACK_FLYING_KICK_FRAME,
        8,
        (5, -5),
        8,
    )?;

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
    let neutral_top = (neutral_pose.top_on_ground() + neutral_origin) as u16;
    // Forward + HK in a straight-up or back jump: the knee-up kick, a
    // command normal from Falchion22's frames (adapted with permission,
    // `art/recipes/lee.json`): the top of the jump and `3` frames knees up
    // (startup `4`), the back leg shot out for `8` frames with his
    // straight-up HK's hit, then knees up again to the ground and his
    // landing. His forward jump has none: its HK stays his flying kick.
    let ku = geom("knee_up")?;
    let kk = geom("knee_up_kick")?;
    let knees = (ku, boxes("knee_up").bytes(&ku));
    let kick = (kk, boxes("knee_up_kick").bytes(&kk));
    let neutral_hk_hit = rom_l(rom, NEUTRAL_KICK_FRAME + 0x1c);
    // Down + MK in any jump: the dive kick, from Falchion22's frames: the
    // top of the jump and `4` frames chambered (startup `5`, the jump
    // still carrying him), then the jump's arc replaced by 5 pixels down
    // and 4 toward the way he faces a frame, the kick active to the ground
    // with his flying kick's hit, then `10` frames of landing (the
    // half-crouch 9, his stance 1). From the apex the angle is exact; begun
    // lower under the anytime jump attacks the landing correction stretches
    // it to land on the floor.
    let dk_chamber = geom("dive_kick_chamber")?;
    let dk = geom("dive_kick")?;
    let dk_chamber = (dk_chamber, boxes("dive_kick_chamber").bytes(&dk_chamber));
    let dk = (dk, boxes("dive_kick").bytes(&dk));
    let flying_kick_hit = rom_l(rom, FORWARD_FLYING_KICK_FRAME + 0x1c);
    for (jump, apex, dx) in [(0u32, neutral, 0), (1, forward, 5), (2, back, -5)] {
        let stream = air.dive(&mut region, apex, dk_chamber, 4, (0, dx), dk, flying_kick_hit, (5, 4), 0xa2, None, 8)?;
        region.patch(base + CommandNormal::LeeDiveKick.jump_offset(jump), &stream.to_be_bytes());
    }
    for (jump, apex, dx) in [(0u32, neutral, 0), (2, back, -5)] {
        let stream = air.dive(&mut region, apex, knees, 3, (0, dx), kick, neutral_hk_hit, (3, dx), 0xa2, Some(8), 3)?;
        region.patch(base + CommandNormal::LeeKneeUpKick.jump_offset(jump), &stream.to_be_bytes());
    }
    region.patch(base + bank_header_offset(9) + 4, &neutral_top.to_be_bytes());
    fits(region)
}

/// The Zesshouohken's numbers (quarter-circle forward and punch; his
/// catalogue's timing — Yun's Zesshoubuho).
///
/// - **Startup 12**: his stance 4, the gather (`zessh_gather`) 8; the
///   twin-palm thrust (`zessh_strike`) is out on the 13th frame, faster
///   than his ROM lunge punch's 19-frame wind-up (`0xf4a6`).
/// - **Active 16** at 4 pixels a frame forward (64 pixels across the
///   stage), in one record so a hit clears the active bit for the rest of
///   the lunge.
/// - **Damage 14 deep, 8 otherwise**: his ROM lunge punch's hit
///   (`0x46f32`). Guarded high or low; it scores as the Hadoken.
/// - **Recovery 18** (his lunge punch's recovery step 4 and settle 4,
///   stance 10): a guarded lunge leaves him in front of the defender to
///   be punished.
pub mod zesshou {
    pub const STANCE: u8 = 4;
    pub const GATHER: u8 = 8;
    pub const STRIKE: u8 = 16;
    pub const SPEED: i32 = 4;
    pub const STEP: u8 = 4;
    pub const READY: u8 = 4;
    pub const SETTLE: u8 = 10;
    /// His lunge punch's hit.
    pub const HIT: u32 = 0x46f32;
}

/// The Double Kick's numbers (quarter-circle back and kick; his
/// catalogue's timing).
///
/// - **First kick**: his side kick's step 3 (`0xf5c8`) and chamber 3
///   (`0xf5e8`, startup 6, faster than his standing side kick's 8), then
///   his side kick (`0xf60e`, hit `0x46fa0`, 12 deep / 8 shallow) active
///   for 10 frames.
/// - **Second kick**: his side kick's retraction 3 (`0xf62e`), his high
///   kick's 16-pixel step forward 3 (`0xf698`) and chamber 3 (`0xf6be`),
///   then his high kick (`0xf6de`, hit `0x4700e`, 14 deep / 10 shallow)
///   active for 10 frames from the 26th frame. Under `true_combos` the
///   one-hit-per-move rule stops after whichever kick connects first, so
///   the stepping high kick catches an opponent just outside the side
///   kick's reach; without `true_combos` each record carries its own
///   active bit.
/// - **Recovery 19** (follow-through 3, landing 3, settle 3, stance 10).
///   Guarded high or low; it scores as the Tatsumaki.
pub mod double_kick {
    pub const STEP_1: u8 = 3;
    pub const SIDE_CHAMBER_1: u8 = 3;
    pub const SIDE_KICK: u8 = 10;
    pub const SIDE_CHAMBER_2: u8 = 3;
    pub const STEP_2: u8 = 3;
    pub const STEP_DX: i32 = 16;
    pub const HIGH_CHAMBER: u8 = 3;
    pub const HIGH_KICK: u8 = 10;
    pub const HIGH_FOLLOW: u8 = 3;
    pub const HIGH_LAND: u8 = 3;
    pub const HIGH_SETTLE: u8 = 3;
    pub const SETTLE: u8 = 10;
    /// His side kick's hit.
    pub const SIDE_HIT: u32 = 0x46fa0;
    /// His high kick's hit.
    pub const HIGH_HIT: u32 = 0x4700e;
}
