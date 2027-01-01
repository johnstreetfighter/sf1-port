//! Birdie as the bank builds him for a player (ADR-0050), copied from
//! the translation.
//!
//! Birdie: his ROM table's intro, stance, walks, jumps
//! and win; his standing block from his ROM block's pose (`0x2588`, with his
//! stance's hurtboxes) as a still posture; his crouch and crouching block from
//! his catalogue (his ROM table has no crouch: `0x05..=0x08` are empty); his
//! 1987 jab (`0x1141c`, given a 4-frame stance wind-up so its active fist is
//! not out on frame 1), hook (`0x1146c`), double-fist hammer (`0x1151c`),
//! low kick (`0x115cc`), diving jump punches (`0x1165c`, `0x119a0`) and Bull
//! Head (`0x11b42`, on the Hadoken's command); his standing high kick,
//! crouching punches, crouching kick, sweep, straight-up jump punch, straight-up
//! jump kicks (`jump_kick`, `jump_kick_high`) and diagonal jump kick
//! (`jump_kick_down`) from his catalogue; and the Bull Horn (`0x1b`) on the
//! Tatsumaki's command.

use super::*;

/// The names the read model gives his specials, the Bull Head and the Bull
/// Horn, by the slot each plays in: the move registry's, as the fighter
/// export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::HADOKEN, "BULL HEAD"), (Move::TATSUMAKI, "BULL HORN")];

/// His ROM move table (`0x17a9c`, thirteen moves; `0x05..=0x08` are empty).
const ROM_TABLE: u32 = 0x17a9c;
const HADOKEN_ENTRY: u32 = 0x4345e;
const TATSUMAKI_ENTRY: u32 = 0x46012;

/// His 1987 attacks (the streams his CPU records start).
const JAB: u32 = 0x1141c; // standing LP (starts with sound call 0xa1, then 0x11422)
const HOOK: u32 = 0x1146c; // standing MP
const HAMMER: u32 = 0x1151c; // standing HP
const LOW_KICK: u32 = 0x115cc; // standing LK and MK
const BULL_HEAD: u32 = 0x11b42; // 0x1a, his 1987 flying headbutt

/// ROM frames whose poses and boxes his streams reuse.
const BLOCK_FRAME: u32 = 0x1138c; // 0x2588, his standing block (zero hurtboxes in ROM)
const JUMP_TOP_FRAME: u32 = 0x10fcc; // 0x240c, the top of his jump
const FALL_FRAME: u32 = 0x1104c; // 0x2408, rising and falling
const LANDING_FRAME: u32 = 0x11072; // 0x2404, his landing pose
const FORWARD_DIVE_PUNCH_FRAME: u32 = 0x11768; // 0x2720, his diving punch (stream 0x1165c, hit 0x477ca)
const BACK_DIVE_PUNCH_FRAME: u32 = 0x11aac; // 0x2720, his diving punch (stream 0x119a0, hit 0x4775c)
const KICK_CHAMBER_FRAME: u32 = 0x115cc; // 0x2726, his low kick's chamber
const KICK_RECOVER_FRAME: u32 = 0x11612; // 0x2780, his low kick's retraction
const HIGH_KICK_HIT: u32 = 0x47612; // his hook's hit (12 deep / 8 shallow, guarded high or low)
const HEADBUTT_WINDUP_FRAME: u32 = 0x11b42; // 0x2820, his headbutt's wind-up
const HEADBUTT_LUNGE_FRAME: u32 = 0x11b8e; // 0x28a0, his headbutt's lunge step (zero head box in ROM)
const HEADBUTT_RECOVER_FRAME: u32 = 0x11c14; // 0x282a, his headbutt's recovery

/// His jumps (ROM streams) and where each reaches its top (`0x240c`).
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0x10f46, 0x10fcc), (0x0a, 0x110e6, 0x1114c), (0x0b, 0x11246, 0x112ac)];

/// Boxes for his eleven new poses, as rectangles in each drawing (see
/// the translation's `tests/birdie_player.rs`, which checks them against
/// the pens).
pub const BOXES: [(&str, PixelBoxes); 11] = [
    ("crouch", PixelBoxes { push: [8, 16, 62, 88], head: [28, 2, 44, 15], body: [6, 16, 65, 88], attack: None }),
    ("crouching_block", PixelBoxes { push: [4, 16, 54, 88], head: [20, 2, 36, 15], body: [2, 16, 56, 88], attack: None }),
    (
        "crouching_punch",
        PixelBoxes { push: [8, 16, 62, 88], head: [29, 2, 45, 15], body: [6, 16, 65, 88], attack: Some([62, 27, 95, 39]) },
    ),
    (
        "crouching_kick",
        PixelBoxes { push: [10, 16, 64, 72], head: [28, 2, 44, 15], body: [6, 16, 68, 88], attack: Some([60, 57, 105, 68]) },
    ),
    (
        "sweep",
        PixelBoxes { push: [10, 16, 64, 88], head: [28, 2, 44, 15], body: [6, 16, 70, 88], attack: Some([60, 71, 112, 83]) },
    ),
    (
        "high_kick",
        PixelBoxes { push: [8, 18, 54, 96], head: [12, 2, 28, 15], body: [6, 12, 58, 102], attack: Some([50, 33, 94, 54]) },
    ),
    (
        "jump_punch",
        PixelBoxes { push: [8, 16, 60, 86], head: [29, 2, 45, 15], body: [6, 16, 65, 90], attack: Some([60, 27, 95, 39]) },
    ),
    (
        "jump_kick",
        PixelBoxes { push: [6, 18, 64, 72], head: [20, 2, 36, 15], body: [4, 16, 60, 86], attack: Some([52, 57, 101, 68]) },
    ),
    (
        "jump_kick_high",
        PixelBoxes { push: [20, 18, 76, 82], head: [32, 2, 48, 15], body: [18, 10, 76, 88], attack: Some([68, 30, 118, 54]) },
    ),
    (
        "jump_kick_down",
        PixelBoxes { push: [6, 18, 52, 84], head: [20, 2, 36, 15], body: [4, 14, 60, 90], attack: Some([56, 80, 86, 92]) },
    ),
    (
        "bull_horn",
        PixelBoxes { push: [8, 16, 58, 96], head: [44, 4, 62, 18], body: [6, 14, 64, 96], attack: Some([58, 30, 91, 46]) },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Birdie);
    let mut region = new_slot(TournamentFighter::Birdie);
    // His specials: the Bull Head in the Hadoken's slot on its command
    // (quarter-circle forward and punch, as it sits at `0x1a` in his 1987
    // ROM table; `low_in_air: true` because its 1987 stream sets the
    // airborne bit on `0x11bd4`), and the Bull Horn in the Tatsumaki's on
    // its command (quarter-circle back and kick); both melee, scoring as
    // the specials whose slots they take. No Shoryuken.
    set_special(&mut region, base, 0x1a, SpecialSlot { tracker: 0x1c, kick: false, melee: true, low_in_air: true, score: HADOKEN_ENTRY });
    set_special(&mut region, base, 0x1b, SpecialSlot { tracker: 0x16, kick: true, melee: true, low_in_air: false, score: TATSUMAKI_ENTRY });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his ROM block's pose (`0x1138c`) with
    // his stance's hurtboxes (the ROM block zeroes its head and body
    // boxes). His ROM table has no crouch (`0x05..=0x08` are empty),
    // so his crouches and crouching block come from his catalogue.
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

    // His standing jab (`0x1141c`, on LP `0x0d` and `0x0e`): in the 1987
    // ROM `0x1141c` calls the punch sound (`0xa1`) and jumps straight into
    // its active punch frame (`0x11422`, 7 frames, hit `0x475a4`), with no
    // wind-up record of its own. Give the header a 4-frame stance wind-up
    // (`flags = 0x20`) pointing at `0x1141c`, so his jab has a 4-frame
    // startup, 7 active frames and 7 frames of recovery (`+6` on hit:
    // `14` hitstun against `8` total recovery, linking into standing LP).
    let mut jab_first = still(stance, 4, stance_boxes);
    jab_first.flags = 0x20;
    for id in [0x0du8, 0x0e] {
        let h = header(&jab_first.bytes(), stance.top_on_ground(), 0xc2, id, [0, 0, 0], JAB);
        put_header(&mut region, base, id, &h);
    }

    // His 1987 hook (`0x1146c`, on MP `0x0f`), double-fist hammer
    // (`0x1151c`, on HP `0x10`), low kick (`0x115cc`, on LK `0x14` and MK
    // `0x15`) and Bull Head (`0x11b42`, on `0x1a`), streamed from the ROM
    // as they are (`art/recipes/birdie.json`). Mark the first record with
    // the wind-up bit (`0x20`) so the fair CPU sees the move coming.
    let rom_attack = |region: &mut Region, id: u8, first: u32, sound: [u8; 3]| {
        let mut r = rom_record(rom, first);
        r[0x1a] |= 0x20;
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, sound, first + 0x20);
        put_header(region, base, id, &h);
    };
    for (id, stream) in [(0x0fu8, HOOK), (0x10, HAMMER), (0x14, LOW_KICK), (0x15, LOW_KICK), (0x1a, BULL_HEAD)] {
        rom_attack(&mut region, id, stream, [0, 0, 0]);
    }

    // His standing heavy kick (`0x16`, catalogue: kick_chamber 6, high_kick
    // 14, kick_recover 6, stance 10).
    let chamber = rom_pose(rom, KICK_CHAMBER_FRAME);
    let chamber_boxes = rom_boxes(rom, KICK_CHAMBER_FRAME);
    let recover = rom_pose(rom, KICK_RECOVER_FRAME);
    let recover_boxes = rom_boxes(rom, KICK_RECOVER_FRAME);
    let hk = geom("high_kick")?;
    let hk_stream = {
        let mut s = Stream::new(&mut region, chamber, chamber.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(hk, hk.top_on_ground(), 14, boxes("high_kick").bytes(&hk), 0x80, HIGH_KICK_HIT);
        s.hold(recover, recover.top_on_ground(), 6, recover_boxes, 0, 0);
        s.hold(stance, stance.top_on_ground(), 10, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut hk_first = still(chamber, 6, chamber_boxes);
    hk_first.flags = 0x20;
    let h = header(&hk_first.bytes(), chamber.top_on_ground(), 0xc2, 0x16, [0, 0, 0], hk_stream);
    put_header(&mut region, base, 0x16, &h);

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

    // The crouching heavy kick / sweep (`0x18`, catalogue: crouch 8, sweep
    // 18, crouch 16).
    let sw = geom("sweep")?;
    let sw_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(sw, sw.top_on_ground(), 18, boxes("sweep").bytes(&sw), 0xa0, hit::SWEEP);
        s.hold(crouch, crouch.top_on_ground(), 16, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(crouch, 8, crouch_boxes).bytes(), crouch.top_on_ground(), 0xc4, 0x18, [0, 0, 0], sw_stream);
    put_header(&mut region, base, 0x18, &h);

    // The Bull Horn (numbers and why at `bull_horn`): he coils through his
    // headbutt wind-up and lunge step, then charges across the stage with a
    // rising horn uppercut (`bull_horn`), settling through his headbutt's
    // recovery pose.
    let windup = rom_pose(rom, HEADBUTT_WINDUP_FRAME);
    let windup_boxes = rom_boxes(rom, HEADBUTT_WINDUP_FRAME);
    let lunge = rom_pose(rom, HEADBUTT_LUNGE_FRAME);
    let mut lunge_boxes = rom_boxes(rom, HEADBUTT_LUNGE_FRAME);
    lunge_boxes[4..8].copy_from_slice(&windup_boxes[4..8]);
    let hb_recover = rom_pose(rom, HEADBUTT_RECOVER_FRAME);
    let hb_recover_boxes = rom_boxes(rom, HEADBUTT_RECOVER_FRAME);
    let bh = geom("bull_horn")?;
    let nudge = bh.top_on_ground() - (lunge.top_on_ground() + lunge.half().1 - bh.half().1);
    let origin = pose_origin_record(&mut region, nudge, 0xa2);
    let bh_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(windup, windup.top_on_ground(), bull_horn::WINDUP, windup_boxes, 0x20, 0);
        s.travel(lunge, lunge.top_on_ground(), bull_horn::LUNGE - 1, (0, bull_horn::SPEED), lunge_boxes, 0x20, 0);
        let top = s.top;
        s.travel(lunge, top, 1, (0, bull_horn::SPEED), lunge_boxes, 0x20, 0);
        s.change_origin(origin, nudge);
        s.strike(bh, bull_horn::HORN, (0, bull_horn::SPEED), boxes("bull_horn").bytes(&bh), 0x80, bull_horn::HIT);
        s.hold(hb_recover, hb_recover.top_on_ground(), bull_horn::RECOVER, hb_recover_boxes, 0, 0);
        s.hold(stance, stance.top_on_ground(), bull_horn::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut bh_first = still(stance, bull_horn::STANCE, stance_boxes);
    bh_first.flags = 0x20;
    let h = header(&bh_first.bytes(), stance.top_on_ground(), 0xc2, 0x1b, [0, 0, 0], bh_stream);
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
    // His straight-up jump (`0x10f46`) rises 80 pixels from his landing
    // centre to its top (`neutral = 40`); `[2, 4, 1]` descends 76 pixels
    // across wind-up, strike and tuck so his straight-up punch (`0x20`),
    // low jump kick (`0x23`) and high jump kick (`0x26`) reach a standing
    // opponent on the way down.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [2, 4, 1], 0xa1)?;
    let s23 = air.attack(&mut region, neutral, jk, boxes("jump_kick").bytes(&jk), hit::JUMP_KICK, 0, [2, 4, 1], 0xa2)?;
    let s26 = air.attack(&mut region, neutral, jkh, boxes("jump_kick_high").bytes(&jkh), hit::JUMP_KICK, 0, [2, 4, 1], 0xa2)?;
    // His 1987 diagonal diving punches (`0x1165c` forward, `0x119a0` back):
    // from the top of his diagonal jump (`forward = -5`, `back = -4`),
    // 6 frames of wind-up (`0x240c`) and 8 active frames of his diving
    // punch (`0x2720`, hits `0x477ca` and `0x4775c`) descending at 8 pixels
    // a frame and moving 4 pixels across, then 1 frame of his falling pose
    // (`0x2408`) into the standard player landing.
    let s21 = air.rom_strike(
        &mut region,
        forward,
        0,
        Some((JUMP_TOP_FRAME, 6, (8, 4))),
        0xae,
        FORWARD_DIVE_PUNCH_FRAME,
        8,
        (8, 4),
        13,
    )?;
    let s22 = air.rom_strike(
        &mut region,
        back,
        0,
        Some((JUMP_TOP_FRAME, 6, (8, -4))),
        0xae,
        BACK_DIVE_PUNCH_FRAME,
        8,
        (8, -4),
        12,
    )?;
    // His diagonal jump kicks (`0x24` forward, `0x25` back): `[2, 5, 4]`
    // descends 114 pixels from the top of his diagonal jump (`125` pixels
    // above his landing centre) while moving 4 pixels a frame across.
    let s24 = air.attack(&mut region, forward, jkd, boxes("jump_kick_down").bytes(&jkd), hit::JUMP_KICK, 4, [2, 5, 4], 0xa2)?;
    let s25 = air.attack(&mut region, back, jkd, boxes("jump_kick_down").bytes(&jkd), hit::JUMP_KICK, -4, [2, 5, 4], 0xa2)?;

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

/// The Bull Horn's numbers (quarter-circle back and kick; his catalogue's
/// timing, after a later Birdie's Bull Horn).
///
/// - **Startup 18**: his stance 4, his headbutt wind-up 6 (`0x11b42`), and
///   his headbutt lunge step 8 (`0x11b8e`, advancing 4 pixels a frame, 32
///   in all); the rising horn uppercut (`bull_horn`) is out on the 19th
///   frame.
/// - **Active 16** at 4 pixels a frame forward (64 pixels during the
///   charge, 96 over the move), in one record so a hit clears the active
///   bit for the rest of the charge.
/// - **Damage 16 deep, 12 otherwise**: his 1987 Bull Head's hit
///   (`0x478a6`). Guarded high or low; it scores as the Tatsumaki.
/// - **Recovery 16** (his headbutt recovery 6, stance 10): a guarded
///   Bull Horn leaves him right in front of the defender to be punished.
pub mod bull_horn {
    pub const STANCE: u8 = 4;
    pub const WINDUP: u8 = 6;
    pub const LUNGE: u8 = 8;
    pub const HORN: u8 = 16;
    pub const SPEED: i32 = 4;
    pub const RECOVER: u8 = 6;
    pub const SETTLE: u8 = 10;
    /// His 1987 Bull Head's hit.
    pub const HIT: u32 = 0x478a6;
}
