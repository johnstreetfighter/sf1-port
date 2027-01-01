//! Adon as the bank builds him for a player (ADR-0050), copied from
//! the translation.
//!
//! Adon: his ROM table's intro, stance, walks, jumps and
//! win; his standing block from his ROM block's pose (`0x312c`) as a still
//! posture with his stance's hurtboxes (the ROM block header zeroes its
//! hurtboxes); his crouch and crouching block from his catalogue (his ROM
//! table has no crouch: `0x05..=0x08` are empty); his standing double jab
//! (`0x132dc`, preceded by a 4-frame stance wind-up so it is not active on its
//! first frame), body punch (`0x1336c`), low kick (`0x133fc`),
//! knee-and-roundhouse combination (`0x13850`) and diagonal flying kick
//! (`0x1348c`, dive and somersault kick); his crouching punches, crouching
//! kick, sweep, jump punches and neutral jump kicks from his catalogue; the
//! Rising Jaguar (`0x19`) on the Shoryuken's command and the Jaguar Kick
//! (`0x1b`) on the Tatsumaki's command.

use super::*;

/// The names the read model gives his specials, the Rising Jaguar and the
/// Jaguar Kick, by the slot each plays in: the move registry's, as the
/// fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::SHORYUKEN, "RISING JAGUAR"), (Move::TATSUMAKI, "JAGUAR KICK")];

/// His ROM move table (`0x17f7c`, thirteen moves; `0x05..=0x08` are empty).
const ROM_TABLE: u32 = 0x17f7c;
const SHORYUKEN_ENTRY: u32 = 0x45f52;
const TATSUMAKI_ENTRY: u32 = 0x46012;

/// His 1987 attacks (the streams his CPU records start).
const JAB: u32 = 0x132dc; // standing LP (`0x0d`, `0x0e`): double jab (hit `0x47c16`)
const BODY_PUNCH: u32 = 0x1336c; // standing MP (`0x0f`) and HP (`0x10`, hit `0x47c84`)
const LOW_KICK: u32 = 0x133fc; // standing LK (`0x14`) and MK (`0x15`, hit `0x47e3c`)
const TWO_KICKS: u32 = 0x13850; // standing HK (`0x16`): knee and roundhouse (hit `0x47cf2`)

/// ROM frames whose poses and boxes his streams reuse.
const TAKEOFF_FRAME: u32 = 0x12dec; // 0x3240, his take-off and landing squat
const FALL_FRAME: u32 = 0x12e0c; // 0x3244, rising and falling
const JUMP_TOP_FRAME: u32 = 0x12e4c; // 0x3248, the top of his jump
const JK_DIVE_FRAME: u32 = 0x13578; // 0x330a, his flying kick's downward punch dive (hit `0x47d60`)
const JK_FLIP_FRAME: u32 = 0x13598; // 0x32a4, his flying kick's mid-air somersault tuck
const JK_KICK_FRAME: u32 = 0x135b8; // 0x32a8, his flying kick's horizontal double-foot thrust (hit `0x47dce`)

/// His jumps (ROM streams) and where each reaches its top (`0x3248`).
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0x12de6, 0x12e4c), (0x0a, 0x12f66, 0x12fcc), (0x0b, 0x130e6, 0x1314c)];

/// Boxes for his ten new poses, as rectangles in each drawing (see
/// the translation's `tests/adon_player.rs`, which checks them against the pens).
pub const BOXES: [(&str, PixelBoxes); 10] = [
    ("crouch", PixelBoxes { push: [8, 16, 46, 68], head: [19, 4, 32, 16], body: [6, 16, 48, 70], attack: None }),
    ("crouching_block", PixelBoxes { push: [4, 16, 41, 64], head: [15, 3, 28, 15], body: [4, 14, 44, 66], attack: None }),
    (
        "crouching_punch",
        PixelBoxes { push: [8, 14, 48, 60], head: [20, 4, 33, 16], body: [4, 15, 47, 70], attack: Some([44, 10, 79, 22]) },
    ),
    (
        "crouching_kick",
        PixelBoxes { push: [8, 16, 48, 60], head: [19, 4, 32, 16], body: [6, 16, 48, 70], attack: Some([46, 52, 73, 62]) },
    ),
    (
        "sweep",
        PixelBoxes { push: [12, 14, 52, 56], head: [30, 4, 43, 15], body: [6, 13, 66, 61], attack: Some([46, 48, 86, 58]) },
    ),
    (
        "jump_punch",
        PixelBoxes { push: [8, 15, 48, 62], head: [22, 5, 35, 17], body: [4, 14, 52, 66], attack: Some([48, 13, 81, 21]) },
    ),
    (
        "jump_punch_down",
        PixelBoxes { push: [6, 16, 44, 62], head: [20, 4, 33, 16], body: [2, 16, 48, 66], attack: Some([48, 30, 64, 45]) },
    ),
    (
        "jump_kick",
        PixelBoxes { push: [3, 14, 48, 55], head: [17, 3, 30, 15], body: [2, 13, 44, 62], attack: Some([40, 50, 65, 60]) },
    ),
    (
        "jump_kick_high",
        PixelBoxes { push: [12, 12, 52, 56], head: [16, 4, 29, 15], body: [5, 12, 57, 64], attack: Some([62, 7, 92, 24]) },
    ),
    (
        "rj_knee",
        PixelBoxes { push: [6, 16, 28, 60], head: [15, 3, 28, 15], body: [4, 6, 38, 86], attack: Some([18, 15, 45, 62]) },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Adon);
    let mut region = new_slot(TournamentFighter::Adon);
    // His specials: the Rising Jaguar in the Shoryuken's slot on its
    // command (forward, down, down-forward and punch), and the Jaguar Kick
    // in the Tatsumaki's on its command (quarter-circle back and kick);
    // both melee, scoring as the specials whose slots they take. No
    // Hadoken.
    set_special(&mut region, base, 0x19, SpecialSlot { tracker: 0x19, kick: false, melee: true, low_in_air: false, score: SHORYUKEN_ENTRY });
    set_special(&mut region, base, 0x1b, SpecialSlot { tracker: 0x16, kick: true, melee: true, low_in_air: false, score: TATSUMAKI_ENTRY });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his ROM block header's pose (`0x312c`)
    // with his stance's hurtboxes (the ROM block header zeroes its
    // hurtboxes). His ROM table has no crouch (`0x05..=0x08` are
    // empty), so his crouches and crouching block come from his catalogue.
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let (block, mut block_boxes) = header_pose(rom, ROM_TABLE + 4 * 0x30);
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

    // His standing double jab (`0x132dc`, on LP `0x0d` and `0x0e`): in the
    // 1987 ROM `0x132dc` calls the punch sound (`0xa1`) and jumps straight
    // into its first active punch frame (`0x132e2`, 9 frames, hit
    // `0x47c16`), with no wind-up record of its own. Give the
    // header a 4-frame stance wind-up (`flags = 0x20`) pointing at
    // `0x132dc`, so his jab has a 4-frame startup before the first punch.
    let mut jab_first = still(stance, 4, stance_boxes);
    jab_first.flags = 0x20;
    for id in [0x0du8, 0x0e] {
        let h = header(&jab_first.bytes(), stance.top_on_ground(), 0xc2, id, [0, 0, 0], JAB);
        put_header(&mut region, base, id, &h);
    }

    // His 1987 body punch (`0x1336c`, on MP `0x0f` and HP `0x10`), low kick
    // (`0x133fc`, on LK `0x14` and MK `0x15`) and knee-and-roundhouse
    // combination (`0x13850`, on HK `0x16`), streamed from the ROM as they
    // are (`art/recipes/adon.json`).
    let rom_attack = |region: &mut Region, id: u8, first: u32, sound: [u8; 3]| {
        let mut r = rom_record(rom, first);
        r[0x1a] |= 0x20;
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, sound, first + 0x20);
        put_header(region, base, id, &h);
    };
    for (id, stream) in [(0x0fu8, BODY_PUNCH), (0x10, BODY_PUNCH), (0x14, LOW_KICK), (0x15, LOW_KICK), (0x16, TWO_KICKS)] {
        rom_attack(&mut region, id, stream, [0, 0, 0]);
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
        let mut first = still(crouch, 6, crouch_boxes);
        first.flags = 0x20;
        let h = header(&first.bytes(), crouch.top_on_ground(), 0xc4, id, [0, 0, 0], cp_stream);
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
    let mut ck_first = still(crouch, 6, crouch_boxes);
    ck_first.flags = 0x20;
    let h = header(&ck_first.bytes(), crouch.top_on_ground(), 0xc4, 0x17, [0, 0, 0], ck_stream);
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
    let mut sw_first = still(crouch, 8, crouch_boxes);
    sw_first.flags = 0x20;
    let h = header(&sw_first.bytes(), crouch.top_on_ground(), 0xc4, 0x18, [0, 0, 0], sw_stream);
    put_header(&mut region, base, 0x18, &h);

    // The Rising Jaguar (`0x19`, dragon punch and punch; see
    // [`rising_jaguar`]): he springs up from his take-off squat through
    // his rising pose into his high knee (`rj_knee`), then drops back
    // through his rising pose and lands.
    let takeoff = rom_pose(rom, TAKEOFF_FRAME);
    let takeoff_boxes = rom_boxes(rom, TAKEOFF_FRAME);
    let rise = rom_pose(rom, FALL_FRAME);
    let rise_boxes = rom_boxes(rom, FALL_FRAME);
    let mut rj_rise_boxes = rise_boxes;
    rj_rise_boxes[2] = 4;
    let jump_top_rom = rom_pose(rom, JUMP_TOP_FRAME);
    let top_boxes = rom_boxes(rom, JUMP_TOP_FRAME);
    let rj_knee = geom("rj_knee")?;
    let rj_knee_boxes = boxes("rj_knee").bytes(&rj_knee);
    let land_sound = rom_b(rom, ROM_TABLE + 9 * 0x30 + 0x12);
    let rj_stream = {
        let mut s = Stream::new(&mut region, takeoff, takeoff.top_on_ground());
        let at = s.call(0x45a7a, 0);
        let rise_top = s.top + s.pose.half().1 - rise.half().1;
        s.travel(
            rise,
            rise_top,
            rising_jaguar::RISE,
            (rising_jaguar::RISE_DY, rising_jaguar::SPEED),
            rj_rise_boxes,
            0x20,
            0,
        );
        s.call(routine::SOUND, 0xb6);
        let knee_top = s.top + s.pose.half().1 - rj_knee.half().1;
        s.travel(
            rj_knee,
            knee_top,
            rising_jaguar::KNEE_UP,
            (rising_jaguar::KNEE_UP_DY, rising_jaguar::SPEED),
            rj_knee_boxes,
            0xa0,
            rising_jaguar::HIT,
        );
        let knee_apex_top = s.top;
        s.travel(
            rj_knee,
            knee_apex_top,
            rising_jaguar::KNEE_DOWN,
            (rising_jaguar::KNEE_DOWN_DY, 1),
            rj_knee_boxes,
            0,
            0,
        );
        let fall_top = s.top + s.pose.half().1 - rise.half().1;
        s.travel(rise, fall_top, rising_jaguar::FALL, (rising_jaguar::FALL_DY, 0), rise_boxes, 0, 0);
        s.call(routine::FALLING, 0);
        s.hold(takeoff, takeoff.top_on_ground(), rising_jaguar::LAND, takeoff_boxes, 0, 0);
        s.call(routine::LANDING, 0);
        s.hold(stance, stance.top_on_ground(), rising_jaguar::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut rj_first = still(takeoff, rising_jaguar::SQUAT, takeoff_boxes);
    rj_first.flags = 0x20;
    let h = header(&rj_first.bytes(), takeoff.top_on_ground(), 0xc2, 0x19, [0, 0, land_sound], rj_stream);
    put_header(&mut region, base, 0x19, &h);

    // The Jaguar Kick (`0x1b`, quarter-circle back and kick; see
    // [`jaguar_kick`]): his 1987 flying kick (`0x1348c`) re-timed to
    // `[2, 3, 3, 4, 4, 5, 3, 3, 10]`, rising into his downward punch dive
    // (`0x330a`), mid-air somersault (`0x32a4`) and flying double-foot
    // kick (`0x32a8`), then landing.
    let jk_dive = rom_pose(rom, JK_DIVE_FRAME);
    let jk_dive_boxes = rom_boxes(rom, JK_DIVE_FRAME);
    let jk_flip = rom_pose(rom, JK_FLIP_FRAME);
    let jk_flip_boxes = rom_boxes(rom, JK_FLIP_FRAME);
    let jk_kick = rom_pose(rom, JK_KICK_FRAME);
    let jk_kick_boxes = rom_boxes(rom, JK_KICK_FRAME);
    let jk_stream = {
        let mut s = Stream::new(&mut region, takeoff, takeoff.top_on_ground());
        let at = s.call(0x45a7a, 0);
        let rise_top = s.top + s.pose.half().1 - rise.half().1;
        s.travel(
            rise,
            rise_top,
            jaguar_kick::RISE,
            (jaguar_kick::RISE_DY, jaguar_kick::SPEED),
            rise_boxes,
            0x20,
            0,
        );
        let apex_top = s.top + s.pose.half().1 - jump_top_rom.half().1;
        s.travel(
            jump_top_rom,
            apex_top,
            jaguar_kick::TOP,
            (jaguar_kick::TOP_DY, jaguar_kick::SPEED),
            top_boxes,
            0x20,
            0,
        );
        s.call(routine::SOUND, 0xb6);
        s.strike(
            jk_dive,
            jaguar_kick::DIVE,
            (jaguar_kick::DIVE_DY, jaguar_kick::SPEED),
            jk_dive_boxes,
            0xa0,
            jaguar_kick::DIVE_HIT,
        );
        let flip_top = s.top + s.pose.half().1 - jk_flip.half().1;
        s.travel(
            jk_flip,
            flip_top,
            jaguar_kick::FLIP,
            (jaguar_kick::FLIP_DY, jaguar_kick::SPEED),
            jk_flip_boxes,
            0x20,
            0,
        );
        s.strike(
            jk_kick,
            jaguar_kick::KICK,
            (jaguar_kick::KICK_DY, jaguar_kick::SPEED),
            jk_kick_boxes,
            0x80,
            jaguar_kick::KICK_HIT,
        );
        let fall_top = s.top + s.pose.half().1 - rise.half().1;
        s.travel(rise, fall_top, jaguar_kick::FALL, (jaguar_kick::FALL_DY, 2), rise_boxes, 0, 0);
        s.call(routine::FALLING, 0);
        s.hold(takeoff, takeoff.top_on_ground(), jaguar_kick::LAND, takeoff_boxes, 0, 0);
        s.call(routine::LANDING, 0);
        s.hold(stance, stance.top_on_ground(), jaguar_kick::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut jk_first = still(takeoff, jaguar_kick::SQUAT, takeoff_boxes);
    jk_first.flags = 0x20;
    let h = header(&jk_first.bytes(), takeoff.top_on_ground(), 0xc2, 0x1b, [0, 0, land_sound], jk_stream);
    put_header(&mut region, base, 0x1b, &h);

    // The jumps' attacks, from the top of each jump.
    let air = Air {
        rom,
        jump_top: geom("jump_top")?,
        top_boxes,
        fall: rise,
        fall_boxes: rise_boxes,
        landing: takeoff,
        landing_boxes: takeoff_boxes,
        stance,
        stance_boxes,
    };
    let jp = geom("jump_punch")?;
    let jpd = geom("jump_punch_down")?;
    let jk = geom("jump_kick")?;
    let jkh = geom("jump_kick_high")?;
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // His straight-up jump (`0x12de6`) rises 59 pixels above his landing
    // centre (`neutral = 77`), his forward jump (`0x12f66`) 60 pixels
    // (`forward = 76`) and his back jump (`0x130e6`) 55 pixels (`back =
    // 81`); `[1, 2, 2]` descends 50 pixels across wind-up, strike and tuck
    // so his jump punches and neutral jump kicks reach a standing opponent
    // on the way down.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [1, 2, 2], 0xa1)?;
    let s21 = air.attack(&mut region, forward, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 4, [1, 2, 2], 0xa1)?;
    let s22 = air.attack(&mut region, back, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -4, [1, 2, 2], 0xa1)?;
    let s23 = air.attack(&mut region, neutral, jk, boxes("jump_kick").bytes(&jk), hit::JUMP_KICK, 0, [1, 2, 2], 0xa2)?;
    let s26 = air.attack(&mut region, neutral, jkh, boxes("jump_kick_high").bytes(&jkh), hit::JUMP_KICK, 0, [1, 2, 2], 0xa2)?;
    // His 1987 flying kick (`0x1348c`, dive `0x330a` -> somersault `0x32a4`
    // -> flying double-foot kick `0x32a8`) on his forward (`0x24`) and back
    // (`0x25`) jump kicks.
    let flying_kick = |region: &mut Region, apex_y: i32, step_dx: i32| -> Result<u32, String> {
        let mut s = Stream::new(region, air.jump_top, apex_y);
        let at = s.travel(air.jump_top, apex_y, 5, (1, step_dx), air.top_boxes, 0x20, 0);
        s.call(routine::SOUND, 0xa2);
        s.strike(jk_dive, 5, (1, step_dx), jk_dive_boxes, 0xa0, jaguar_kick::DIVE_HIT);
        let flip_top = s.top + s.pose.half().1 - jk_flip.half().1;
        s.travel(jk_flip, flip_top, 4, (2, step_dx), jk_flip_boxes, 0x20, 0);
        s.strike(jk_kick, 6, (2, step_dx), jk_kick_boxes, 0x80, jaguar_kick::KICK_HIT);
        air.land(&mut s, step_dx, 8)?;
        Ok(at)
    };
    let s24 = flying_kick(&mut region, forward, 4)?;
    let s25 = flying_kick(&mut region, back, -4)?;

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

/// The Rising Jaguar's numbers (`0x19`, dragon punch and punch; his
/// catalogue's timing `[4, 4, 16, 6, 6, 10]` — Alpha Adon's Rising
/// Jaguar).
///
/// - **Startup 8**: his take-off squat 4 (`0x3240`) and rising pose 4
///   (`0x3244` at `dy = -3`, advancing 2 pixels a frame); his rising knee
///   (`rj_knee`) is out on the 9th frame.
/// - **Active 8**: the rising half of `rj_knee` (`dy = -3`, advancing 2
///   pixels a frame), with his 1987 knee-and-roundhouse's hit (`0x47cf2`,
///   damage 14 deep and 8 otherwise, guarded standing as an airborne
///   overhead). It scores as the Shoryuken.
/// - **Recovery 30**: 8 descending frames in `rj_knee` (`dy = 2`), 6
///   falling frames in `rise` (`0x3244` at `dy = 3`), 6 landing squat
///   frames (`0x3240`) and 10 stance frames (`0x3060`).
pub mod rising_jaguar {
    pub const SQUAT: u8 = 4;
    pub const RISE: u8 = 4;
    pub const RISE_DY: i32 = -3;
    pub const KNEE_UP: u8 = 8;
    pub const KNEE_UP_DY: i32 = -3;
    pub const KNEE_DOWN: u8 = 8;
    pub const KNEE_DOWN_DY: i32 = 2;
    pub const FALL: u8 = 6;
    pub const FALL_DY: i32 = 3;
    pub const SPEED: i32 = 3;
    pub const LAND: u8 = 6;
    pub const SETTLE: u8 = 10;
    /// His 1987 knee-and-roundhouse's hit.
    pub const HIT: u32 = 0x47cf2;
}

/// The Jaguar Kick's numbers (`0x1b`, quarter-circle back and kick; his
/// catalogue's timing `[2, 3, 3, 4, 4, 5, 3, 3, 10]` — Alpha Adon's Jaguar
/// Kick).
///
/// - **Startup 8**: his take-off squat 2 (`0x3240`), rising 3 (`0x3244` at
///   `dy = -8`) and jump top 3 (`0x3248` at `dy = -4`), advancing 4 pixels
///   a frame; the downward punch dive (`0x330a`) is out on the 9th frame.
/// - **Active 4 + 5** across his 1987 flying kick's two strikes: 4 dive
///   frames (`0x330a`, hit `0x47d60`, damage 14 deep / 8 shallow), 4
///   mid-air somersault frames (`0x32a4`), and 5 flying double-foot kick
///   frames (`0x32a8`, hit `0x47dce`, damage 16 deep / 8 shallow), both
///   guarded standing as airborne strikes. Under `true_combos` the
///   one-hit-per-move rule stops after whichever strike connects first. It
///   scores as the Tatsumaki.
/// - **Recovery 16**: 3 falling frames (`0x3244`), 3 landing squat frames
///   (`0x3240`) and 10 stance frames (`0x3060`).
pub mod jaguar_kick {
    pub const SQUAT: u8 = 2;
    pub const RISE: u8 = 3;
    pub const RISE_DY: i32 = -8;
    pub const TOP: u8 = 3;
    pub const TOP_DY: i32 = -4;
    pub const DIVE: u8 = 4;
    pub const DIVE_DY: i32 = 0;
    pub const FLIP: u8 = 4;
    pub const FLIP_DY: i32 = 2;
    pub const KICK: u8 = 5;
    pub const KICK_DY: i32 = 3;
    pub const FALL: u8 = 3;
    pub const FALL_DY: i32 = 4;
    pub const SPEED: i32 = 4;
    pub const LAND: u8 = 3;
    pub const SETTLE: u8 = 10;
    /// His 1987 flying kick's dive hit (`0x47d60`).
    pub const DIVE_HIT: u32 = 0x47d60;
    /// His 1987 flying kick's double-foot kick hit (`0x47dce`).
    pub const KICK_HIT: u32 = 0x47dce;
}
