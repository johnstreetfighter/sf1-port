//! Sagat as the bank builds him for a player (ADR-0050), copied from
//! the translation.
//!
//! Sagat: his ROM table's intro, stance, walks and win;
//! his standing block from his ROM block's pose (`0x2d8c`) as a still posture;
//! his crouch and crouching block from his catalogue's `crouch` (his ROM table
//! has no crouch or jumps: `0x05..=0x0b` are empty); his standing jab
//! (`0x13ec0`, preceded by a 4-frame stance wind-up so it is not active on its
//! first frame), step punch (`0x13f10`), low kick (`0x13fa0`) and high kick
//! (`0x14030`); his jumps built from his ROM rising (`0x2d80`), lift (`0x2c8c`)
//! and knee (`0x2d0a`) poses; his crouching punch, crouching kick, three-frame
//! sweep and five jump attacks from his catalogue; the High Tiger Shot (`0x1a`)
//! on the Hadoken's command, the Low Tiger Shot (`0x1b`) on quarter-circle
//! forward and kick, and the Tiger Knee (`0x19`) on dragon punch and kick.

use super::*;

/// The names the read model gives his specials, the Tiger Knee and the High
/// and Low Tiger Shots, by the slot each plays in: the move registry's, as
/// the fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[
    (Move::SHORYUKEN, "TIGER KNEE"),
    (Move::HADOKEN, "HIGH TIGER SHOT"),
    (Move::TATSUMAKI, "LOW TIGER SHOT"),
];

/// His ROM move table (`0x181ec`, thirteen moves; `0x05..=0x0b` are empty).
const ROM_TABLE: u32 = 0x181ec;
const SHORYUKEN_ENTRY: u32 = 0x45f52;
const TIGER_SHOT_ENTRY: u32 = 0x436a8;
const TIGER_SHOT_HIT: u32 = 0x43652;
const TIGER_SHOT_SPAWN: u32 = 0x45ace;
const TIGER_SHOT_TEMPLATE: u32 = 0x1873c;

/// His 1987 attacks (the streams his CPU records start).
const JAB: u32 = 0x13ec0; // standing LP (`0x0d`, `0x0e`, hit `0x47eaa`)
const LOW_STEP_PUNCH: u32 = 0x13f10; // standing MP (`0x0f`) and HP (`0x10`, hit `0x47f18`)
const LOW_KICK: u32 = 0x13fa0; // standing LK (`0x14`, hit `0x47f86`)
const HIGH_KICK: u32 = 0x14030; // standing MK (`0x15`) and HK (`0x16`, hit `0x47ff4`)
const HIGH_TIGER_SHOT: u32 = 0x144b4; // High Tiger Shot (`0x1a`)
/// Offset in the copied `0x144b4 + 0x20` stream of `0x14500`'s duration byte
/// (`+0x00` call `0x455de`, `+0x06` `0x144da`, `+0x26` call `0x45ace`,
/// `+0x2c` `0x14500`, duration at `+0x2d`).
const HIGH_SHOT_HOLD_OFFSET: usize = 0x2d;

/// ROM frames whose poses and boxes his jumps and Tiger Knee reuse.
const RISING_FRAME: u32 = 0x14242; // 0x2d80, his take-off and landing squat
const JUMP_LIFT_FRAME: u32 = 0x14268; // 0x2c8c, his rising and falling pose
const JUMP_KNEE_FRAME: u32 = 0x1412c; // 0x2d0a, his forward-leaping knee (hit `0x480d0`)

/// Boxes for his fourteen new poses, as rectangles in each drawing (see
/// the translation's `tests/sagat_player.rs`, which checks them against the pens).
pub const BOXES: [(&str, PixelBoxes); 14] = [
    ("crouch", PixelBoxes { push: [8, 4, 52, 85], head: [34, 1, 52, 18], body: [2, 4, 62, 85], attack: None }),
    (
        "crouching_punch",
        PixelBoxes { push: [20, 12, 66, 91], head: [37, 1, 52, 17], body: [16, 12, 74, 92], attack: Some([60, 15, 103, 33]) },
    ),
    (
        "crouching_kick_chamber",
        PixelBoxes { push: [8, 4, 54, 81], head: [30, 1, 47, 17], body: [2, 4, 63, 81], attack: None },
    ),
    (
        "crouching_kick_2",
        PixelBoxes { push: [8, 8, 64, 64], head: [30, 1, 47, 17], body: [2, 8, 60, 88], attack: Some([58, 48, 99, 62]) },
    ),
    (
        "sweep_1",
        PixelBoxes { push: [18, 12, 64, 84], head: [47, 1, 62, 17], body: [15, 12, 80, 95], attack: Some([76, 72, 114, 88]) },
    ),
    ("sweep_2", PixelBoxes { push: [16, 12, 60, 84], head: [45, 1, 60, 17], body: [14, 12, 78, 95], attack: None }),
    ("sweep_3", PixelBoxes { push: [8, 12, 56, 84], head: [42, 1, 56, 17], body: [2, 6, 66, 93], attack: None }),
    (
        "jump_punch",
        PixelBoxes { push: [8, 14, 60, 88], head: [17, 1, 32, 17], body: [6, 14, 66, 94], attack: Some([50, 13, 88, 25]) },
    ),
    (
        "jump_punch_down",
        PixelBoxes { push: [6, 8, 52, 96], head: [42, 1, 58, 18], body: [4, 8, 60, 102], attack: Some([60, 38, 86, 54]) },
    ),
    (
        "jump_kick",
        PixelBoxes { push: [8, 14, 64, 68], head: [17, 1, 32, 17], body: [0, 0, 59, 80], attack: Some([54, 40, 117, 64]) },
    ),
    (
        "jump_kick_high",
        PixelBoxes { push: [14, 14, 50, 74], head: [17, 1, 30, 17], body: [2, 12, 54, 72], attack: Some([54, 12, 90, 24]) },
    ),
    (
        "jump_kick_down",
        PixelBoxes { push: [14, 16, 56, 76], head: [17, 1, 31, 17], body: [3, 16, 64, 84], attack: Some([64, 88, 88, 104]) },
    ),
    (
        "low_tiger_shot_1",
        PixelBoxes { push: [8, 8, 58, 100], head: [45, 1, 62, 18], body: [2, 8, 66, 100], attack: None },
    ),
    (
        "low_tiger_shot_2",
        PixelBoxes { push: [24, 16, 80, 88], head: [61, 1, 76, 17], body: [18, 16, 86, 92], attack: None },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Sagat);
    let mut region = new_slot(TournamentFighter::Sagat);
    // His three specials: the Tiger Knee in the Shoryuken's slot (`0x19`)
    // on dragon punch and kick (melee, guarded high or low in the air,
    // scoring as the Shoryuken); the High Tiger Shot in the Hadoken's slot
    // (`0x1a`) on quarter-circle forward and punch; the Low Tiger Shot in
    // the Tatsumaki's slot (`0x1b`) on quarter-circle forward and kick
    // (both projectiles whose bank templates score for themselves).
    set_special(&mut region, base, 0x19, SpecialSlot { tracker: 0x19, kick: true, melee: true, low_in_air: true, score: SHORYUKEN_ENTRY });
    set_special(&mut region, base, 0x1a, SpecialSlot { tracker: 0x1c, kick: false, melee: false, low_in_air: false, score: 0 });
    set_special(&mut region, base, 0x1b, SpecialSlot { tracker: 0x1c, kick: true, melee: false, low_in_air: false, score: 0 });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his ROM block header's pose (`0x2d8c`)
    // and boxes; his crouches (`0x05..=0x07`) and crouching block (`0x08`)
    // use his catalogue's `crouch` (`art/recipes/sagat.json`).
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let (block, block_boxes) = header_pose(rom, ROM_TABLE + 4 * 0x30);
    let h = header(&still(block, 1, block_boxes).bytes(), block.top_on_ground(), 0x22, 0x04, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    let crouch = geom("crouch")?;
    let crouch_boxes = boxes("crouch").bytes(&crouch);
    for id in [0x05u8, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0, 0, 0], 0);
        put_header(&mut region, base, id, &h);
    }
    let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x24, 0x08, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x08, &h);

    // His standing jab (`0x13ec0`, on LP `0x0d` and `0x0e`): in the 1987
    // ROM `0x13ec0` calls the punch sound (`0xa1`) and enters its punch
    // record (`0x13ec6`, 10 frames, hit `0x47eaa`, whose active bit `+0x1a`
    // was left `0x00` in the 1987 ROM) with no wind-up record of its own.
    // Give the header a 4-frame stance wind-up (`flags = 0x20`) pointing at
    // a bank copy of `0x13ec0` with `0x13ec6`'s active bit (`0x80`) set.
    let mut jab_region = Region::new(region.here());
    copy_rom_stream(&mut jab_region, rom, JAB, CopyHow::default());
    jab_region.bytes[6 + 0x1a] |= 0x80;
    let jab_stream = region.put(&jab_region.bytes);
    let mut jab_first = still(stance, 4, stance_boxes);
    jab_first.flags = 0x20;
    for id in [0x0du8, 0x0e] {
        let h = header(&jab_first.bytes(), stance.top_on_ground(), 0xc2, id, [0, 0, 0], jab_stream);
        put_header(&mut region, base, id, &h);
    }

    // His 1987 step punch (`0x13f10`, on MP `0x0f` and HP `0x10`, with its
    // wind-up's front push extent clamped to his stance's `32` so its
    // 3-frame step does not push a point-blank opponent out of reach of
    // `0x13f36`), low kick (`0x13fa0`, on LK `0x14`) and high kick
    // (`0x14030`, on MK `0x15` and HK `0x16`), streamed from the ROM as
    // they are (`art/recipes/sagat.json`).
    let rom_attack = |region: &mut Region, id: u8, first: u32, rest: u32| {
        let mut r = rom_record(rom, first);
        r[0x1a] |= 0x20;
        r[0xc] = r[0xc].min(stance_boxes[2]);
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, [0, 0, 0], rest);
        put_header(region, base, id, &h);
    };
    for (id, stream) in [(0x0fu8, LOW_STEP_PUNCH), (0x10, LOW_STEP_PUNCH), (0x14, LOW_KICK), (0x15, HIGH_KICK), (0x16, HIGH_KICK)] {
        rom_attack(&mut region, id, stream, stream + 0x20);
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

    // The crouching light and medium kick (`0x17`, catalogue: crouch 4,
    // chamber 5, kick 12, chamber 4, crouch 10).
    let ckc = geom("crouching_kick_chamber")?;
    let ckc_boxes = boxes("crouching_kick_chamber").bytes(&ckc);
    let ck2 = geom("crouching_kick_2")?;
    let ck_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.hold(ckc, ckc.top_on_ground(), 5, ckc_boxes, 0x20, 0);
        s.call(routine::SOUND, 0xa2);
        s.hold(ck2, ck2.top_on_ground(), 12, boxes("crouching_kick_2").bytes(&ck2), 0xa0, hit::CROUCHING_KICK);
        s.hold(ckc, ckc.top_on_ground(), 4, ckc_boxes, 0, 0);
        s.hold(crouch, crouch.top_on_ground(), 10, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let mut ck_first = still(crouch, 4, crouch_boxes);
    ck_first.flags = 0x20;
    let h = header(&ck_first.bytes(), crouch.top_on_ground(), 0xc4, 0x17, [0, 0, 0], ck_stream);
    put_header(&mut region, base, 0x17, &h);

    // The crouching heavy kick / sweep (`0x18`, catalogue: crouch 6,
    // sweep_1 16, sweep_2 8, sweep_3 8, crouch 12).
    let sw1 = geom("sweep_1")?;
    let sw2 = geom("sweep_2")?;
    let sw3 = geom("sweep_3")?;
    let sw_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(sw1, sw1.top_on_ground(), 16, boxes("sweep_1").bytes(&sw1), 0xa0, hit::SWEEP);
        s.hold(sw2, sw2.top_on_ground(), 8, boxes("sweep_2").bytes(&sw2), 0, 0);
        s.hold(sw3, sw3.top_on_ground(), 8, boxes("sweep_3").bytes(&sw3), 0, 0);
        s.hold(crouch, crouch.top_on_ground(), 12, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let mut sw_first = still(crouch, 6, crouch_boxes);
    sw_first.flags = 0x20;
    let h = header(&sw_first.bytes(), crouch.top_on_ground(), 0xc4, 0x18, [0, 0, 0], sw_stream);
    put_header(&mut region, base, 0x18, &h);

    // Both Tiger Shots' projectiles wrap the ROM's Tiger Shot hit handler
    // (`0x43652`, which scales to 10 hit / 1 chip under `balanced_roster`)
    // in `ROUTINE_EFFECT_ROM_HIT` so a player's Tiger Shot scores with
    // `0x436a8` (1,000 points).
    let tiger_shot_hit = region.put(&[ROUTINE_EFFECT_ROM_HIT, 0, 0, 0]);
    region.put_l(TIGER_SHOT_HIT);
    region.put_l(TIGER_SHOT_ENTRY);

    // High Tiger Shot (`0x1a`, quarter-circle forward and punch; see
    // [`high_tiger_shot`]): his 1987 Tiger Shot stream (`0x144b4`), its
    // post-release hold shortened from the CPU's 51 frames (`0x14500`) to
    // [`high_tiger_shot::HOLD`].
    let mut high_template: [u8; 0x20] = std::array::from_fn(|i| rom_b(rom, TIGER_SHOT_TEMPLATE + i as u32));
    high_template[0x14..0x18].copy_from_slice(&tiger_shot_hit.to_be_bytes());
    let high_template_addr = region.put(&high_template);
    let high_spawn = region.put(&[ROUTINE_PROJECTILE, 7, 0, 0]);
    region.put_l(high_template_addr);
    let mut high_stream_region = Region::new(region.here());
    copy_rom_stream(
        &mut high_stream_region,
        rom,
        HIGH_TIGER_SHOT + 0x20,
        CopyHow { replace: &[(TIGER_SHOT_SPAWN, high_spawn)], ..CopyHow::default() },
    );
    high_stream_region.bytes[HIGH_SHOT_HOLD_OFFSET] = high_tiger_shot::HOLD - 1;
    let high_shot_stream = region.put(&high_stream_region.bytes);
    rom_attack(&mut region, 0x1a, HIGH_TIGER_SHOT, high_shot_stream);
    // Both Tiger Shots' later timings, and the later specials the bank
    // writes after them, are left out.

    // Low Tiger Shot (`0x1b`, quarter-circle forward and kick; see
    // [`low_tiger_shot`]): from his crouch (`crouch`, `low_tiger_shot_1`,
    // `low_tiger_shot_2`, `crouch`) he fires a low Tiger Shot template
    // across the ground.
    let mut low_template = high_template;
    let base_y = i16::from_be_bytes([low_template[4], low_template[5]]);
    let low_y = base_y + low_tiger_shot::DROP_Y;
    low_template[4..6].copy_from_slice(&low_y.to_be_bytes());
    let low_template_addr = region.put(&low_template);
    let low_spawn = region.put(&[ROUTINE_PROJECTILE, 7, 0, 0]);
    region.put_l(low_template_addr);
    let lts1 = geom("low_tiger_shot_1")?;
    let lts1_boxes = boxes("low_tiger_shot_1").bytes(&lts1);
    let lts2 = geom("low_tiger_shot_2")?;
    let lts2_boxes = boxes("low_tiger_shot_2").bytes(&lts2);
    let low_shot_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.hold(lts1, lts1.top_on_ground(), low_tiger_shot::CHAMBER, lts1_boxes, 0x20, 0);
        s.call(routine::SOUND, 0xb8);
        s.hold(lts2, lts2.top_on_ground(), 1, lts2_boxes, 0, 0);
        s.call(low_spawn, 0);
        s.hold(lts2, lts2.top_on_ground(), low_tiger_shot::HOLD - 1, lts2_boxes, 0, 0);
        s.hold(crouch, crouch.top_on_ground(), low_tiger_shot::SETTLE, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let mut low_first = still(crouch, low_tiger_shot::CROUCH, crouch_boxes);
    low_first.flags = 0x20;
    let h = header(&low_first.bytes(), crouch.top_on_ground(), 0xc4, 0x1b, [0, 0, 0], low_shot_stream);
    put_header(&mut region, base, 0x1b, &h);

    // The Tiger Knee (`0x19`, dragon punch and kick; see [`tiger_knee`]):
    // his 1987 forward-leaping knee and kick (`0x140e0` / `0x14242`)
    // re-timed to ST / USF4 Tiger Knee startup and recovery so it connects
    // at close and mid range and cancels cleanly from his normals.
    let rising = rom_pose(rom, RISING_FRAME);
    let rising_boxes = rom_boxes(rom, RISING_FRAME);
    let lift = rom_pose(rom, JUMP_LIFT_FRAME);
    let lift_boxes = rom_boxes(rom, JUMP_LIFT_FRAME);
    let mut tk_lift_boxes = lift_boxes;
    tk_lift_boxes[2] = 12;
    let knee_rom = rom_pose(rom, JUMP_KNEE_FRAME);
    let tk_knee_boxes = rom_boxes(rom, JUMP_KNEE_FRAME);
    let mut tk_knee_idle_boxes = tk_knee_boxes;
    tk_knee_idle_boxes[12..16].fill(0);
    let kick = geom("tiger_knee_high_kick")?;
    let tk_stream = {
        let mut s = Stream::new(&mut region, rising, rising.top_on_ground());
        let at = s.call(0x45a7a, 0);
        let lift_top = s.top;
        s.travel(
            lift,
            lift_top,
            tiger_knee::LIFT,
            (tiger_knee::LIFT_DY, tiger_knee::SPEED),
            tk_lift_boxes,
            0x20,
            0,
        );
        s.call(routine::SOUND, 0xa2);
        let knee_top = s.top;
        s.travel(
            knee_rom,
            knee_top,
            tiger_knee::KNEE,
            (tiger_knee::KNEE_DY, tiger_knee::SPEED),
            tk_knee_boxes,
            0xa0,
            tiger_knee::HIT,
        );
        let kick_top = s.top;
        s.travel(
            kick,
            kick_top,
            tiger_knee::KICK,
            (tiger_knee::KICK_DY, tiger_knee::SPEED),
            tk_knee_boxes,
            0x80,
            tiger_knee::HIT,
        );
        s.call(routine::FALLING, 0);
        let fall_knee_top = s.top;
        s.travel(
            knee_rom,
            fall_knee_top,
            tiger_knee::FALL_KNEE,
            (tiger_knee::FALL_DY, tiger_knee::FALL_SPEED),
            tk_knee_idle_boxes,
            0,
            0,
        );
        let fall_lift_top = s.top;
        s.travel(
            lift,
            fall_lift_top,
            tiger_knee::FALL_LIFT,
            (tiger_knee::FALL_DY, 2),
            lift_boxes,
            0,
            0,
        );
        s.call(routine::LANDING, 0);
        s.hold(rising, rising.top_on_ground(), tiger_knee::LAND, rising_boxes, 0, 0);
        s.hold(stance, stance.top_on_ground(), tiger_knee::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut tk_first = still(rising, tiger_knee::SQUAT, rising_boxes);
    tk_first.flags = 0x20;
    let h = header(&tk_first.bytes(), rising.top_on_ground(), 0xc2, 0x19, [0, 0x05, 0x19], tk_stream);
    put_header(&mut region, base, 0x19, &h);

    // His jumps (`0x09` neutral, `0x0a` forward, `0x0b` back) and jump
    // attacks (`0x20..=0x26`): his ROM table has no jump headers (`0x09..=0x0b`
    // are empty), so his jump streams and headers are built from his ROM
    // rising (`0x2d80`), lift (`0x2c8c`) and knee (`0x2d0a`, with its
    // attack box cleared) poses, rising 80 pixels from `top = 104` to
    // `apex = 24`.
    let jump_top = geom("jump_knee")?;
    let mut top_boxes = rom_boxes(rom, JUMP_KNEE_FRAME);
    top_boxes[12..16].fill(0);
    let air = Air {
        rom,
        jump_top,
        top_boxes,
        fall: lift,
        fall_boxes: lift_boxes,
        landing: rising,
        landing_boxes: rising_boxes,
        stance,
        stance_boxes,
    };
    let jp = geom("jump_punch")?;
    let jpd = geom("jump_punch_down")?;
    let jk = geom("jump_kick")?;
    let jkh = geom("jump_kick_high")?;
    let jkd = geom("jump_kick_down")?;
    let apex = 24;
    let s20 = air.attack(&mut region, apex, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [3, 4, 0], 0xa1)?;
    let s21 = air.attack(&mut region, apex, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 4, [3, 4, 0], 0xa1)?;
    let s22 = air.attack(&mut region, apex, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -4, [3, 4, 0], 0xa1)?;
    let s23 = air.attack(&mut region, apex, jk, boxes("jump_kick").bytes(&jk), hit::JUMP_KICK, 0, [3, 4, 0], 0xa2)?;
    let s26 = air.attack(&mut region, apex, jkh, boxes("jump_kick_high").bytes(&jkh), hit::JUMP_KICK, 0, [3, 4, 0], 0xa2)?;
    let s24 = air.attack(&mut region, apex, jkd, boxes("jump_kick_down").bytes(&jkd), hit::JUMP_KICK, 4, [3, 4, 0], 0xa2)?;
    let s25 = air.attack(&mut region, apex, jkd, boxes("jump_kick_down").bytes(&jkd), hit::JUMP_KICK, -4, [3, 4, 0], 0xa2)?;

    let landing_centre = air.landing.top_on_ground() + air.landing.half().1;
    let apex_routine = put_apex_record(
        &mut region,
        base,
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
    for (id, step_dx) in [(0x09u8, 0), (0x0a, 4), (0x0b, -4)] {
        let jump_stream = {
            let mut s = Stream::new(&mut region, rising, rising.top_on_ground());
            let at = s.call(0x45a7a, 0);
            s.hold(rising, rising.top_on_ground(), 3, rising_boxes, 0, 0);
            s.travel(lift, rising.top_on_ground(), 5, (-8, step_dx), lift_boxes, 0, 0);
            let knee_top = s.top;
            s.travel(jump_top, knee_top, 5, (-8, step_dx), top_boxes, 0, 0);
            s.call(apex_routine, 0xff);
            let apex_top = s.top;
            s.travel(jump_top, apex_top, 4, (0, step_dx), top_boxes, 0, 0);
            s.travel(jump_top, apex_top, 5, (8, step_dx), top_boxes, 0, 0);
            s.call(routine::FALLING, 0);
            let fall_top = s.top;
            s.travel(lift, fall_top, 5, (8, step_dx), lift_boxes, 0, 0);
            s.hold(rising, rising.top_on_ground(), 1, rising_boxes, 0, 0);
            s.call(routine::LANDING, 0);
            s.hold(rising, rising.top_on_ground(), 3, rising_boxes, 0, 0);
            s.hold(stance, stance.top_on_ground(), 1, stance_boxes, 0, 0);
            s.end();
            at
        };
        let h = header(
            &still(rising, 1, rising_boxes).bytes(),
            rising.top_on_ground(),
            0x80,
            id,
            [0x82, 0x05, 0x19],
            jump_stream,
        );
        put_header(&mut region, base, id, &h);
    }
    fits(region)
}

/// The High Tiger Shot's numbers (`0x1a`, quarter-circle forward and
/// punch; his 1987 stream `0x144b4` — ST / USF4 Sagat's High
/// Tiger Shot).
///
/// - **Startup 8**: his wind-up (`0x2f00`, 7 frames) and release frame
///   (`0x2f06`, 1 frame) before the projectile spawns on the 9th frame.
/// - **Projectile (`0x1873c`)**: travels horizontally at 6 pixels a frame,
///   scoring 1,000 points (`0x436a8`) and dealing 10 hit / 1 chip damage
///   under `balanced_roster` (30 / 15 in `Faithful 1987`).
/// - **Recovery 28**: 20 frames holding `0x2f06` after the spawn (down from
///   the CPU stream's 51-frame wait), 7 frames of `0x2f00` and 1 frame of
///   stance (`0x2c00`).
pub mod high_tiger_shot {
    pub const WINDUP: u8 = 7;
    pub const RELEASE: u8 = 1;
    pub const HOLD: u8 = 20;
    pub const RETRACT: u8 = 7;
    pub const SETTLE: u8 = 1;
}

/// The Low Tiger Shot's numbers (`0x1b`, quarter-circle forward and kick;
/// his catalogue's poses `crouch`, `low_tiger_shot_1`, `low_tiger_shot_2`,
/// `crouch`, after later games' Ground Tiger Shot).
///
/// - **Startup 11**: his crouch 4 (`crouch`), low chamber 6
///   (`low_tiger_shot_1`) and low release 1 (`low_tiger_shot_2`) before the
///   projectile spawns on the 12th frame (3 frames slower than High Tiger
///   Shot).
/// - **Projectile**: his Tiger Shot template (`0x1873c`) spawned from
///   `low_tiger_shot_2`'s crouching grid (`top = 147`, 43 pixels lower
///   than his standing grid's `104`) plus [`DROP_Y`] (8 pixels), flying 51
///   pixels lower than the High Tiger Shot so it hits crouching opponents
///   cleanly.
/// - **Recovery 29**: 15 remaining frames holding `low_tiger_shot_2` (`1 +
///   15 = 16` total) and 14 frames in `crouch`.
pub mod low_tiger_shot {
    pub const CROUCH: u8 = 4;
    pub const CHAMBER: u8 = 6;
    pub const HOLD: u8 = 16;
    pub const SETTLE: u8 = 14;
    pub const DROP_Y: i16 = 8;
}

/// The Tiger Knee's numbers (`0x19`, dragon punch and kick; his 1987
/// forward-leaping knee and kick `0x140e0` / `0x14242` — ST / USF4 Sagat's Tiger
/// Knee).
///
/// - **Startup 6**: his take-off squat 3 (`0x2d80`) and rising lift 3
///   (`0x2c8c` at `dy = -4, dx = 4`); his rising knee (`0x2d0a`) is out on
///   the 7th frame.
/// - **Active 6 + 6**: 6 rising knee frames (`0x2d0a` at `dy = -3, dx = 4`)
///   and 6 high kick frames (built from `0x2d84`, `dy = -1, dx = 4`), both with his
///   1987 leap's hit (`0x480d0`, damage 13 deep and 10 otherwise, guarded
///   standing or crouching via `low_in_air: true`, scoring as the
///   Shoryuken). Under `true_combos` the one-hit-per-move rule stops after
///   whichever strike connects first.
/// - **Recovery 22**: 6 descending knee frames (`0x2d0a` at `dy = 3`), 6
///   descending lift frames (`0x2c8c` at `dy = 3`), 4 landing squat frames
///   (`0x2d80`) and 6 stance frames (`0x2c00`).
pub mod tiger_knee {
    pub const SQUAT: u8 = 3;
    pub const LIFT: u8 = 3;
    pub const LIFT_DY: i32 = -4;
    pub const KNEE: u8 = 6;
    pub const KNEE_DY: i32 = -3;
    pub const KICK: u8 = 6;
    pub const KICK_DY: i32 = -1;
    pub const SPEED: i32 = 4;
    pub const FALL_KNEE: u8 = 6;
    pub const FALL_LIFT: u8 = 6;
    pub const FALL_DY: i32 = 3;
    pub const FALL_SPEED: i32 = 3;
    pub const LAND: u8 = 4;
    pub const SETTLE: u8 = 6;
    /// His 1987 forward-leaping knee's hit (`0x480d0`).
    pub const HIT: u32 = 0x480d0;
}
