//! Mike as the bank builds him for a player (ADR-0050), copied from the
//! translation: his ROM table's walk-in, stance, walks, jumps and win; his
//! ROM standing block and crouch, and a gloves-up crouching block; his jab,
//! straight, lunging hook and ducking body punch as they are, on punches
//! and kicks alike; his jumps' five punches from his poses; the Bison Rush
//! on the Hadoken's command and the Iron Upper on the Shoryuken's.

use super::*;

/// The names the read model gives his specials, the Iron Upper and the
/// Bison Rush, by the slot each plays in: the move registry's, as the
/// fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::SHORYUKEN, "IRON UPPER"), (Move::HADOKEN, "BISON RUSH")];

/// His ROM move table (`0x170dc`, thirteen moves).
const ROM_TABLE: u32 = 0x170dc;

/// His 1987 attacks (the streams his CPU records start). His jab starts
/// with a sound call (`0xd8c6`: `0xa1`), then its first frame at
/// `0xd8cc`.
const JAB_SOUND: u8 = 0xa1;
const JAB_FIRST: u32 = 0xd8cc;
const STRAIGHT: u32 = 0xd956;
const HOOK: u32 = 0xdb1c;
/// His ducking punch (`0xda26`) from its crouch on: the ROM stream
/// steps down from his stance into it and stands him up after.
const DUCK_PUNCH_CROUCH: u32 = 0xda46;
const DUCK_PUNCH_STAND_UP: u32 = 0xdaec;

/// ROM frames whose poses and boxes his streams reuse.
const BLOCK_FRAME: u32 = 0xd87c; // 0x1648, his standing block
const CROUCH_FRAME: u32 = 0xd660; // 0x156a, his crouch (both fists up before his face)
const JUMP_TOP_FRAME: u32 = 0xd71a; // 0x1608, the top of his jump
const FALL_FRAME: u32 = 0xd77a; // 0x1406, his jump's take-off and fall
const LANDING_FRAME: u32 = 0xd7c6; // 0x1403, his landing pose
/// The ROM frames his specials show as they are: his ducking punch's
/// wind-up (`0x15aa`), his hook's coil (`0x1409`), his straight (`0x14e0`)
/// and its wind-up (`0x147b`), and his overhand wind-up (`0x14e7`).
const DUCK_WINDUP_FRAME: u32 = 0xda66;
const HOOK_WINDUP_FRAME: u32 = 0xdb3c;
const STRAIGHT_WINDUP_FRAME: u32 = 0xd976;
const STRAIGHT_FRAME: u32 = 0xd99c;
const OVERHAND_WINDUP_FRAME: u32 = 0xdb82;

/// His jumps (ROM streams) and where each reaches its top: the apex
/// call goes before that entry.
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0xd6d4, 0xd73a), (0x0a, 0xd2d2, 0xd338), (0x0b, 0xd506, 0xd56c)];

/// The entries his specials score with: the Hadoken's for the Bison
/// Rush, the Shoryuken's for the Iron Upper (their 1987 slots').
const HADOKEN_ENTRY: u32 = 0x4345e;
const SHORYUKEN_ENTRY: u32 = 0x45f52;

/// Boxes for his new poses, as rectangles in each drawing (see
/// the translation's `tests/mike_player.rs`, which checks them against the pens).
pub const BOXES: [(&str, PixelBoxes); 6] = [
    (
        "jump_punch",
        PixelBoxes { push: [10, 10, 54, 70], head: [27, 1, 41, 13], body: [4, 6, 56, 74], attack: Some([63, 10, 83, 20]) },
    ),
    (
        "jump_punch_down",
        PixelBoxes { push: [8, 6, 52, 66], head: [37, 1, 51, 13], body: [4, 4, 58, 68], attack: Some([61, 38, 79, 52]) },
    ),
    (
        "jump_jab_down",
        PixelBoxes { push: [12, 10, 56, 70], head: [36, 1, 50, 13], body: [6, 8, 60, 72], attack: Some([64, 42, 80, 54]) },
    ),
    (
        "jump_hook",
        PixelBoxes { push: [10, 10, 54, 68], head: [26, 1, 42, 13], body: [4, 6, 58, 72], attack: Some([61, 12, 81, 26]) },
    ),
    (
        "jump_hammer",
        PixelBoxes { push: [4, 10, 38, 64], head: [19, 1, 33, 11], body: [2, 6, 38, 66], attack: Some([38, 36, 53, 50]) },
    ),
    (
        "iron_peak",
        PixelBoxes { push: [6, 30, 36, 110], head: [23, 23, 37, 35], body: [4, 34, 42, 112], attack: Some([34, 0, 51, 44]) },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Mike);
    let mut region = new_slot(TournamentFighter::Mike);
    // His specials: the Bison Rush in the Hadoken's slot on its command
    // (quarter-circle forward and punch, as the art pipeline named it),
    // the Iron Upper in the Shoryuken's on its command (forward, down,
    // down-forward and punch); both melee on the ground, scoring as the
    // specials whose slots they take. No Tatsumaki.
    set_special(&mut region, base, 0x1a, SpecialSlot { tracker: 0x1c, kick: false, melee: true, low_in_air: false, score: HADOKEN_ENTRY });
    set_special(&mut region, base, 0x19, SpecialSlot { tracker: 0x19, kick: false, melee: true, low_in_air: false, score: SHORYUKEN_ENTRY });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his ROM block's pose with its ROM
    // boxes (his ROM header's push box is shorter than its stream
    // record's). His crouch and crouching block are his ROM crouch, both
    // fists up before his face.
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let block = rom_pose(rom, BLOCK_FRAME);
    let h = header(&still(block, 1, rom_boxes(rom, BLOCK_FRAME)).bytes(), block.top_on_ground(), 0x22, 0x04, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    let crouch = rom_pose(rom, CROUCH_FRAME);
    let crouch_boxes = rom_boxes(rom, CROUCH_FRAME);
    for id in [0x05, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0, 0, 0], 0);
        put_header(&mut region, base, id, &h);
    }
    // His crouching block is Falchion22's gloves-up pose (adapted with
    // permission, `art/recipes/mike.json`): his ROM crouch with both
    // gloves raised high. Its legs are the crouch's pixel for pixel, so
    // it keeps the crouch's ROM boxes, rewritten about its own grid's
    // centre, and plays as the crouch did.
    let crouching_block = geom("crouching_block")?;
    let h = header(
        &still(crouching_block, 1, rebase_boxes(crouch_boxes, &crouch, &crouching_block)).bytes(),
        crouching_block.top_on_ground(),
        0x24,
        0x08,
        [block_sound, 0, 0],
        0,
    );
    put_header(&mut region, base, 0x08, &h);

    // His 1987 standing attacks: a boxer, every kick button throws a
    // punch too (`art/recipes/mike.json`). His jab (LP, LK) starts with a
    // sound call before its first frame; his straight (MP, MK) and
    // lunging hook (HP, HK) start on their first frame.
    let rom_attack = |region: &mut Region, id: u8, first: u32, sound: u8| {
        let r = rom_record(rom, first);
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, [sound, 0, 0], first + 0x20);
        put_header(region, base, id, &h);
    };
    for id in [0x0du8, 0x0e, 0x14] {
        rom_attack(&mut region, id, JAB_FIRST, JAB_SOUND);
    }
    for (id, stream) in [(0x0fu8, STRAIGHT), (0x15, STRAIGHT), (0x10, HOOK), (0x16, HOOK)] {
        rom_attack(&mut region, id, stream, 0);
    }

    // His ducking punch (`0xda26`), every crouching punch and crouching
    // kick (its ROM hit `0x4699c` is guarded crouching only, a low): from
    // its crouch, as the ROM stream strikes from it, and back into his
    // crouch (the ROM's step down from his stance and its stand-up are a
    // CPU's way in and out of a crouch a player is already holding).
    let duck_rest = copy_rom_stream(
        &mut region,
        rom,
        DUCK_PUNCH_CROUCH + 0x20,
        CopyHow { stop: Some(DUCK_PUNCH_STAND_UP), ..CopyHow::default() },
    );
    let duck_crouch = rom_record(rom, DUCK_PUNCH_CROUCH);
    for id in [0x11u8, 0x12, 0x13, 0x1c, 0x1d, 0x1e, 0x17, 0x18] {
        let h = header(&duck_crouch, rom_pose(rom, DUCK_PUNCH_CROUCH).top_on_ground(), 0xc4, id, [0, 0, 0], duck_rest);
        put_header(&mut region, base, id, &h);
    }

    // The Bison Rush (numbers and why at `rush`): he ducks, coils his
    // hook and drives across the stage with his straight, all his ROM
    // poses and boxes as they are.
    let duck = rom_pose(rom, DUCK_WINDUP_FRAME);
    let coil = rom_pose(rom, HOOK_WINDUP_FRAME);
    let straight = rom_pose(rom, STRAIGHT_FRAME);
    let windup = rom_pose(rom, STRAIGHT_WINDUP_FRAME);
    let rush_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(duck, duck.top_on_ground(), rush::DUCK, rom_boxes(rom, DUCK_WINDUP_FRAME), 0x20, 0);
        s.travel(coil, coil.top_on_ground(), rush::COIL - 1, (0, rush::COIL_DX), rom_boxes(rom, HOOK_WINDUP_FRAME), 0, 0);
        let nudge = straight.top_on_ground() - (s.top + coil.half().1 - straight.half().1);
        let top = s.top;
        s.travel(coil, top, 1, (nudge, rush::COIL_DX), rom_boxes(rom, HOOK_WINDUP_FRAME), 0, 0);
        s.call(routine::SOUND, 0xac);
        s.strike(straight, rush::CHARGE, (0, rush::SPEED), rom_boxes(rom, STRAIGHT_FRAME), 0x80, rush::HIT);
        s.hold(windup, windup.top_on_ground(), rush::RECOVER, rom_boxes(rom, STRAIGHT_WINDUP_FRAME), 0, 0);
        s.hold(stance, stance.top_on_ground(), rush::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, rush::STANCE, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x1a, [0, 0, 0], rush_stream);
    put_header(&mut region, base, 0x1a, &h);

    // The Iron Upper (numbers and why at `iron`): he crouches, coils and
    // rises off his feet into a skyward uppercut (`iron_peak`), his ROM
    // poses either side of the new strike.
    let overhand = rom_pose(rom, OVERHAND_WINDUP_FRAME);
    let peak = geom("iron_peak")?;
    let iron_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.hold(duck, duck.top_on_ground(), iron::DUCK, rom_boxes(rom, DUCK_WINDUP_FRAME), 0x20, 0);
        s.hold(overhand, overhand.top_on_ground(), iron::WIND_UP, rom_boxes(rom, OVERHAND_WINDUP_FRAME), 0, 0);
        s.call(routine::SOUND, 0xac);
        s.hold(peak, peak.top_on_ground(), iron::PEAK, boxes("iron_peak").bytes(&peak), 0x80, iron::HIT);
        s.hold(crouch, crouch.top_on_ground(), iron::LAND, crouch_boxes, 0, 0);
        s.hold(stance, stance.top_on_ground(), iron::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(crouch, iron::CROUCH, crouch_boxes).bytes(), crouch.top_on_ground(), 0xc2, 0x19, [0, 0, 0], iron_stream);
    put_header(&mut region, base, 0x19, &h);

    // The jumps' attacks, from the top of each jump: all five are
    // punches from his catalogue, the kick buttons throwing his jumping
    // low jab (LK), jumping hook (MK) and jumping double-fist hammer (HK).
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
    let jjd = geom("jump_jab_down")?;
    let jh = geom("jump_hook")?;
    let jhm = geom("jump_hammer")?;
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // All three jumps share his vertical arc (88 pixels from his stance
    // centre to the top): a hang at the top, then down 2 and 4 a frame,
    // and 2 pixels a frame forward or 4 back on his diagonal jumps, as
    // his ROM jumps move.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [0, 2, 4], 0xa1)?;
    let s21 = air.attack(&mut region, forward, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 2, [0, 2, 4], 0xa1)?;
    let s22 = air.attack(&mut region, back, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -4, [0, 2, 4], 0xa1)?;
    let s23_l = air.attack(&mut region, neutral, jjd, boxes("jump_jab_down").bytes(&jjd), hit::JUMP_KICK, 0, [0, 2, 4], 0xa1)?;
    let s23_m = air.attack(&mut region, neutral, jh, boxes("jump_hook").bytes(&jh), hit::JUMP_KICK, 0, [0, 2, 4], 0xa2)?;
    let s26 = air.attack(&mut region, neutral, jhm, boxes("jump_hammer").bytes(&jhm), hit::JUMP_KICK, 0, [0, 2, 4], 0xac)?;
    let s24_l = air.attack(&mut region, forward, jjd, boxes("jump_jab_down").bytes(&jjd), hit::JUMP_KICK, 2, [0, 2, 4], 0xa1)?;
    let s24_m = air.attack(&mut region, forward, jh, boxes("jump_hook").bytes(&jh), hit::JUMP_KICK, 2, [0, 2, 4], 0xa2)?;
    let s24_h = air.attack(&mut region, forward, jhm, boxes("jump_hammer").bytes(&jhm), hit::JUMP_KICK, 2, [0, 2, 4], 0xac)?;
    let s25_l = air.attack(&mut region, back, jjd, boxes("jump_jab_down").bytes(&jjd), hit::JUMP_KICK, -4, [0, 2, 4], 0xa1)?;
    let s25_m = air.attack(&mut region, back, jh, boxes("jump_hook").bytes(&jh), hit::JUMP_KICK, -4, [0, 2, 4], 0xa2)?;
    let s25_h = air.attack(&mut region, back, jhm, boxes("jump_hammer").bytes(&jhm), hit::JUMP_KICK, -4, [0, 2, 4], 0xac)?;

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
            [(0x23, s23_l), (0x23, s23_m), (0x26, s26)],
            [(0x24, s24_l), (0x24, s24_m), (0x24, s24_h)],
            [(0x25, s25_l), (0x25, s25_m), (0x25, s25_h)],
        ],
    );
    fits(region)
}

/// The Bison Rush's numbers (quarter-circle forward and punch; his
/// catalogue's timing — Balrog's Dash Straight).
///
/// - **Startup 18**: his stance 4, his ducking wind-up 8, his hook's
///   coil 6 (stepping 3 pixels a frame forward, 18 in all); the charging
///   straight is out on the 19th frame. Slower than his standing
///   straight's 10 so the rush across the screen can be seen and guarded.
/// - **Active 16** at 4 pixels a frame forward (64 pixels during the
///   charge, 82 over the move): his ROM straight's pose and boxes carried
///   across the stage in one record so a hit clears the active bit for
///   the rest of the rush.
/// - **Damage 16 deep, 10 otherwise**: his lunging hook's hit (`0x46a0a`),
///   his heaviest 1987 hit. Guarded high or low; it scores as the
///   Hadoken.
/// - **Recovery 16** (his straight's wind-up 6, stance 10): a guarded
///   rush leaves him right in front of the defender to be punished.
pub mod rush {
    pub const STANCE: u8 = 4;
    pub const DUCK: u8 = 8;
    pub const COIL: u8 = 6;
    pub const COIL_DX: i32 = 3;
    pub const CHARGE: u8 = 16;
    pub const SPEED: i32 = 4;
    pub const RECOVER: u8 = 6;
    pub const SETTLE: u8 = 10;
    /// His lunging hook's hit.
    pub const HIT: u32 = 0x46a0a;
}

/// The Iron Upper's numbers (forward, down, down-forward and punch; his
/// catalogue's timing).
///
/// - **Startup 14**: his crouch 4, his ducking wind-up 6, his overhand
///   wind-up 4; the uppercut (`iron_peak`, 9 pixels off the ground) is
///   out on the 15th frame. Not unhittable: an anti-air thrown early to
///   meet a jump-in with his raised fist.
/// - **Active 14**, his fist held high above his head.
/// - **Damage 16 deep, 10 otherwise**: his lunging hook's hit (`0x46a0a`),
///   as the Bison Rush's. Guarded high or low; it scores as the
///   Shoryuken.
/// - **Recovery 18** (his crouch 8, stance 10).
pub mod iron {
    pub const CROUCH: u8 = 4;
    pub const DUCK: u8 = 6;
    pub const WIND_UP: u8 = 4;
    pub const PEAK: u8 = 14;
    pub const LAND: u8 = 8;
    pub const SETTLE: u8 = 10;
    /// His lunging hook's hit.
    pub const HIT: u32 = 0x46a0a;
}
