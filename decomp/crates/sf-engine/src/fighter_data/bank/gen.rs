//! Gen as the bank builds him for a player (ADR-0050), copied from
//! the translation.
//!
//! Gen: his ROM table's intro, stance, walks, jumps and
//! win; his standing block from his ROM block's pose as a still posture; his
//! crouch and crouching block from his catalogue (his ROM table has no
//! crouch: `0x05..=0x08` are empty); his standing jab (`0x103b0`, with its
//! dormant strike record `0x103d6` made active), straight (`0x10440`), front
//! kick (`0x104f0`), rolling low kick (`0x10a26`, on crouching HK) and three
//! jump kicks (`0x10884`, `0x10580`, `0x10702`); his standing low kick,
//! crouching punches and kick, and jump punches from his catalogue; the
//! Hyakurenko (`0x1a`) on the Hadoken's command and the Gekiro (`0x19`) on
//! the Shoryuken's command.

use super::*;

/// The names the read model gives his specials, the Gekiro and the
/// Hyakurenko, by the slot each plays in: the move registry's, as the
/// fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::SHORYUKEN, "GEKIRO"), (Move::HADOKEN, "HYAKURENKO")];

/// His ROM move table (`0x1782c`, thirteen moves; `0x05..=0x08` are empty).
const ROM_TABLE: u32 = 0x1782c;
const HADOKEN_ENTRY: u32 = 0x4345e;
const SHORYUKEN_ENTRY: u32 = 0x45f52;

/// His 1987 attacks (the streams his CPU records start).
const JAB_FIRST: u32 = 0x103b0; // 0x20c8, his jab's 2-frame wind-up
const JAB_STRIKE: u32 = 0x103d6; // 0x2120, his jab's 4-frame strike (flags 0 in ROM)
const JAB_RETRACT: u32 = 0x103f6; // 0x20c8, his jab's 2-frame retraction
const JAB_END: u32 = 0x10416; // 0x2000, his jab's 1-frame stance return
const STRAIGHT: u32 = 0x10440; // standing MP and HP
const FRONT_KICK: u32 = 0x104f0; // standing MK and HK (first frame 0x212c is his kick chamber)
const SWEEP: u32 = 0x10a26; // crouching HK (rolling low kick)

/// ROM frames whose poses and boxes his streams reuse.
const JUMP_TOP_FRAME: u32 = 0x10000; // 0x22a6, the top of his jump
const FALL_FRAME: u32 = 0x10060; // 0x224c, rising and falling
const LANDING_FRAME: u32 = 0x10086; // 0x218c, his half-crouch
const NEUTRAL_KICK_LOW_FRAME: u32 = 0x10930; // 0x2186, his neutral jump kick's first strike (5f, dy 4)
const NEUTRAL_KICK_RISE_FRAME: u32 = 0x10950; // 0x2186, 1f dy -8 before the high kick
const NEUTRAL_KICK_HIGH_FRAME: u32 = 0x10970; // 0x21e0, his neutral HK jump kick's high strike (5f, dy 0) and Gekiro's kick
const NEUTRAL_KICK_FALL_FRAME: u32 = 0x10990; // 0x21e0, 3f dy 8
const FLYING_KICK_PREP: u32 = 0x10626; // 0x2368, his diagonal jump kick's 1-frame chamber
const FORWARD_FLYING_KICK_FRAME: u32 = 0x1064c; // 0x2309, his forward jump kick (hit 0x4745a)
const BACK_FLYING_KICK_FRAME: u32 = 0x107ce; // 0x2309, his back jump kick (hit 0x474c8)
const HYAKU_CROSS_FRAME: u32 = 0x10b4e; // 0x21ec, Hyakurenko arms crossed (zero head box in ROM)
const HYAKU_LOW_FRAME: u32 = 0x10b6e; // 0x22aa, Hyakurenko low gather (+8 dx)
const HYAKU_SPREAD_FRAME: u32 = 0x10b8e; // 0x21e6, Hyakurenko arms spread
const HYAKU_RAISE_FRAME: u32 = 0x10bae; // 0x2240, Hyakurenko hands raised
const HYAKU_SPIN_FRAME: u32 = 0x10bd4; // 0x2246, Hyakurenko first flurry (hit 0x47310)
const HYAKU_PALM_FRAME: u32 = 0x10bf4; // 0x22a0, Hyakurenko palm thrust (hit 0x47310)
const HYAKU_SPIN_LONG_FRAME: u32 = 0x10c14; // 0x2246, Hyakurenko sustained flurry (hit 0x47310)
const HYAKU_RAISE_REC_FRAME: u32 = 0x10c34; // 0x2240, Hyakurenko recovery raise
const HYAKU_SPREAD_REC_FRAME: u32 = 0x10c54; // 0x21e6, Hyakurenko recovery spread
const HYAKU_LOW_REC_FRAME: u32 = 0x10c74; // 0x22aa, Hyakurenko recovery step back (-8 dx)
const HYAKU_CROSS_REC_FRAME: u32 = 0x10c94; // 0x21ec, Hyakurenko recovery cross (zero head box in ROM)

/// His jumps (ROM streams) and where each reaches its top (`0x22a6`).
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0xff9a, 0x10000), (0x0a, 0x100fa, 0x10140), (0x0b, 0x1021a, 0x10260)];

/// Boxes for his ten new poses, as rectangles in each drawing (see
/// the translation's `tests/gen_player.rs`, which checks them against the pens).
pub const BOXES: [(&str, PixelBoxes); 10] = [
    ("crouch", PixelBoxes { push: [6, 14, 44, 64], head: [17, 2, 31, 14], body: [1, 14, 49, 64], attack: None }),
    ("crouching_block", PixelBoxes { push: [6, 14, 44, 64], head: [17, 2, 31, 14], body: [1, 14, 50, 64], attack: None }),
    (
        "crouching_punch",
        PixelBoxes { push: [6, 14, 44, 64], head: [17, 2, 31, 14], body: [1, 14, 50, 64], attack: Some([50, 21, 73, 28]) },
    ),
    (
        "crouching_kick",
        PixelBoxes { push: [6, 14, 50, 64], head: [17, 2, 31, 14], body: [1, 14, 52, 64], attack: Some([44, 48, 78, 57]) },
    ),
    (
        "low_kick",
        PixelBoxes { push: [6, 18, 50, 95], head: [17, 2, 31, 14], body: [3, 16, 46, 95], attack: Some([42, 52, 79, 60]) },
    ),
    (
        "jump_punch",
        PixelBoxes { push: [16, 12, 54, 62], head: [32, 2, 46, 13], body: [4, 6, 58, 62], attack: Some([56, 14, 85, 21]) },
    ),
    (
        "jump_punch_down",
        PixelBoxes { push: [16, 12, 54, 62], head: [32, 2, 46, 13], body: [4, 6, 58, 62], attack: Some([56, 37, 76, 46]) },
    ),
    ("gekiro_over", PixelBoxes { push: [14, 28, 70, 74], head: [25, 14, 39, 26], body: [12, 20, 74, 76], attack: None }),
    ("gekiro_flip", PixelBoxes { push: [10, 14, 52, 64], head: [19, 63, 31, 71], body: [8, 12, 54, 66], attack: None }),
    ("gekiro_round", PixelBoxes { push: [14, 14, 62, 52], head: [58, 33, 72, 44], body: [12, 10, 66, 56], attack: None }),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Gen);
    let mut region = new_slot(TournamentFighter::Gen);
    // His specials: the Gekiro in the Shoryuken's slot on its command
    // (forward, down, down-forward and punch), the Hyakurenko in the
    // Hadoken's on its command (quarter-circle forward and punch); both
    // melee on the ground, scoring as the specials whose slots they take.
    // No Tatsumaki.
    set_special(&mut region, base, 0x19, SpecialSlot { tracker: 0x19, kick: false, melee: true, low_in_air: false, score: SHORYUKEN_ENTRY });
    set_special(&mut region, base, 0x1a, SpecialSlot { tracker: 0x1c, kick: false, melee: true, low_in_air: false, score: HADOKEN_ENTRY });
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }
    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);

    // The held postures, as Ryu's are: still headers (no busy bit, no
    // stream). His standing block is his ROM block header's pose and
    // boxes (`0x200c`); his ROM table has no crouch (`0x05..=0x08` are
    // empty), so his crouches and crouching block come from his catalogue.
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

    // His standing jab (`0x103b0`, on LP `0x0d` and `0x0e`): in the 1987
    // ROM its strike record (`0x103d6`, pose `0x2120`, hit `0x47234`)
    // carries its attack box and hit function with `flags = 0x00`, so the
    // box never goes live (the ROM box audit). Copy
    // the stream with the wind-up bit (`0x20`) on `0x103b0` and the active
    // bit (`0x80`) on `0x103d6`.
    let jab_stream = region.call(routine::SOUND, 0xa1);
    let mut jab_strike = rom_record(rom, JAB_STRIKE);
    jab_strike[0x1a] = 0x80;
    region.put(&jab_strike);
    region.put(&rom_record(rom, JAB_RETRACT));
    region.put(&rom_record(rom, JAB_END));
    region.end();
    let mut jab_first = rom_record(rom, JAB_FIRST);
    jab_first[0x1a] = 0x20;
    for id in [0x0du8, 0x0e] {
        let h = header(&jab_first, rom_pose(rom, JAB_FIRST).top_on_ground(), 0xc2, id, [0, 0, 0], jab_stream);
        put_header(&mut region, base, id, &h);
    }

    // His 1987 straight (`0x10440`, on MP `0x0f` and HP `0x10`), front
    // kick (`0x104f0`, on MK `0x15` and HK `0x16`), and rolling low kick
    // (`0x10a26`, on crouching HK `0x18`), streamed from the ROM as they
    // are (`art/recipes/gen.json`).
    let rom_attack = |region: &mut Region, id: u8, first: u32| {
        let r = rom_record(rom, first);
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, [0, 0, 0], first + 0x20);
        put_header(region, base, id, &h);
    };
    for (id, stream) in [(0x0fu8, STRAIGHT), (0x10, STRAIGHT), (0x15, FRONT_KICK), (0x16, FRONT_KICK), (0x18, SWEEP)] {
        rom_attack(&mut region, id, stream);
    }

    // His standing light kick (`0x14`, catalogue: stance 6, kick_chamber
    // 6, low_kick 14, kick_chamber 6).
    let chamber = rom_pose(rom, FRONT_KICK);
    let chamber_boxes = rom_boxes(rom, FRONT_KICK);
    let lk = geom("low_kick")?;
    let lk_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(chamber, chamber.top_on_ground(), 6, chamber_boxes, 0x20, 0);
        s.call(routine::SOUND, 0xa2);
        s.hold(lk, lk.top_on_ground(), 14, boxes("low_kick").bytes(&lk), 0x80, hit::LIGHT_KICK);
        s.hold(chamber, chamber.top_on_ground(), 6, chamber_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, 6, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x14, [0, 0, 0], lk_stream);
    put_header(&mut region, base, 0x14, &h);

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

    // The Hyakurenko (numbers and why at `hyakurenko`): his 1987 rapid
    // hand-stab flurry (`0x10b4e..=0x10c94`) at his catalogue's timing,
    // with his stance's head box on `0x10b4e` and `0x10c94` (which zero
    // their head box in the ROM).
    let put_hyaku = |region: &mut Region, frame: u32, frames: u8| -> u32 {
        let mut r = rom_record(rom, frame);
        r[0] = 0;
        r[1] = frames - 1;
        if r[0xa + 4..0xa + 8] == [0, 0, 0, 0] {
            r[0xa + 4..0xa + 8].copy_from_slice(&stance_boxes[4..8]);
        }
        region.put(&r)
    };
    let hyaku_stream = put_hyaku(&mut region, HYAKU_LOW_FRAME, hyakurenko::LOW_1);
    put_hyaku(&mut region, HYAKU_SPREAD_FRAME, hyakurenko::SPREAD_1);
    put_hyaku(&mut region, HYAKU_RAISE_FRAME, hyakurenko::RAISE_1);
    region.call(routine::SOUND, 0xa2);
    put_hyaku(&mut region, HYAKU_SPIN_FRAME, hyakurenko::SPIN_1);
    put_hyaku(&mut region, HYAKU_PALM_FRAME, hyakurenko::PALM);
    put_hyaku(&mut region, HYAKU_SPIN_LONG_FRAME, hyakurenko::SPIN_2);
    put_hyaku(&mut region, HYAKU_RAISE_REC_FRAME, hyakurenko::RAISE_2);
    put_hyaku(&mut region, HYAKU_SPREAD_REC_FRAME, hyakurenko::SPREAD_2);
    put_hyaku(&mut region, HYAKU_LOW_REC_FRAME, hyakurenko::LOW_2);
    put_hyaku(&mut region, HYAKU_CROSS_REC_FRAME, hyakurenko::CROSS_2);
    region.put(&still(stance, hyakurenko::SETTLE, stance_boxes).bytes());
    region.end();
    let mut hyaku_first = rom_record(rom, HYAKU_CROSS_FRAME);
    hyaku_first[0] = 0;
    hyaku_first[1] = hyakurenko::CROSS_1 - 1;
    hyaku_first[0xa + 4..0xa + 8].copy_from_slice(&stance_boxes[4..8]);
    let h = header(&hyaku_first, rom_pose(rom, HYAKU_CROSS_FRAME).top_on_ground(), 0xc2, 0x1a, [0, 0, 0], hyaku_stream);
    put_header(&mut region, base, 0x1a, &h);

    // The Gekiro (numbers and why at `gekiro`): from a crouch he springs
    // into an upward flying kick (`gekiro_kick`, his ROM `0x21e0`),
    // somersaults backward (`gekiro_over`, `gekiro_flip`, `gekiro_round`)
    // and drops (`gekiro_fall`) back to his crouch and stance.
    let gk = geom("gekiro_kick")?;
    let go = geom("gekiro_over")?;
    let gf = geom("gekiro_flip")?;
    let gr = geom("gekiro_round")?;
    let gfall = geom("gekiro_fall")?;
    let gekiro_stream = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xb4);
        s.strike(gk, gekiro::KICK, (gekiro::RISE_DY, 0), rom_boxes(rom, NEUTRAL_KICK_HIGH_FRAME), 0x80, gekiro::HIT);
        s.hold(go, go.top_on_ground(), gekiro::OVER, boxes("gekiro_over").bytes(&go), 0, 0);
        s.hold(gf, gf.top_on_ground(), gekiro::FLIP, boxes("gekiro_flip").bytes(&gf), 0, 0);
        s.hold(gr, gr.top_on_ground(), gekiro::ROUND, boxes("gekiro_round").bytes(&gr), 0, 0);
        s.hold(gfall, gfall.top_on_ground(), gekiro::FALL, rom_boxes(rom, FALL_FRAME), 0, 0);
        s.hold(crouch, crouch.top_on_ground(), gekiro::CROUCH_LAND, crouch_boxes, 0, 0);
        s.hold(stance, stance.top_on_ground(), gekiro::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut gekiro_first = still(crouch, gekiro::CROUCH, crouch_boxes);
    gekiro_first.flags = 0x20;
    let h = header(&gekiro_first.bytes(), crouch.top_on_ground(), 0xc2, 0x19, [0, 0, 0], gekiro_stream);
    put_header(&mut region, base, 0x19, &h);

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
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // His straight-up jump (`0xff9a`) rises 60 pixels from his landing
    // centre to its top; his diagonal jumps (`0x100fa`, `0x1021a`) skip
    // the 8-pixel dip (`0xffc0`) and rise 68 pixels, moving 5 pixels a
    // frame across.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [0, 2, 2], 0xa1)?;
    let s21 = air.attack(&mut region, forward, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 5, [0, 2, 3], 0xa1)?;
    let s22 = air.attack(&mut region, back, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -5, [0, 2, 3], 0xa1)?;
    // His neutral light and medium jump kick (`0x23`): his first aerial
    // kick pose (`0x2186`, the catalogue's `jump_kick`) with its ROM boxes
    // and hit (`0x473ec`) at `[6, 14, 8]`.
    let neutral_kick_hit = rom_l(rom, NEUTRAL_KICK_LOW_FRAME + 0x1c);
    let s23 = air.attack(&mut region, neutral, jk, rom_boxes(rom, NEUTRAL_KICK_LOW_FRAME), neutral_kick_hit, 0, [0, 2, 2], 0xb4)?;
    // His neutral heavy jump kick (`0x26`, ROM stream `0x10884`): from the
    // top of the jump (`0x1090a`), 1 frame of wind-up, then his two-stage
    // kick (`0x10930..=0x10990`, 14 active frames descending 36 pixels)
    // and 3 frames of his falling pose (`0x109b0`, 24 pixels at 8 a frame)
    // into the standard player landing.
    let s26 = {
        let mut s = Stream::new(&mut region, air.jump_top, neutral);
        let at = s.hold(air.jump_top, neutral, 1, air.top_boxes, 0x20, 0);
        s.call(routine::SOUND, 0xb4);
        s.strike(rom_pose(rom, NEUTRAL_KICK_LOW_FRAME), 5, (4, 0), rom_boxes(rom, NEUTRAL_KICK_LOW_FRAME), 0x80, neutral_kick_hit);
        s.strike(rom_pose(rom, NEUTRAL_KICK_RISE_FRAME), 1, (-8, 0), rom_boxes(rom, NEUTRAL_KICK_RISE_FRAME), 0x80, neutral_kick_hit);
        s.strike(rom_pose(rom, NEUTRAL_KICK_HIGH_FRAME), 5, (0, 0), rom_boxes(rom, NEUTRAL_KICK_HIGH_FRAME), 0x80, neutral_kick_hit);
        s.strike(rom_pose(rom, NEUTRAL_KICK_FALL_FRAME), 3, (8, 0), rom_boxes(rom, NEUTRAL_KICK_FALL_FRAME), 0x80, neutral_kick_hit);
        air.land(&mut s, 0, 8)?;
        at
    };
    // His diagonal jump kicks (`0x10580` forward, `0x10702` back): each
    // chambers for 1 frame and strikes for 8 frames (`0x2309`), then falls
    // the remaining 24 pixels in 3 frames at 8 pixels a frame.
    let s24 = air.rom_strike(
        &mut region,
        forward,
        3,
        Some((FLYING_KICK_PREP, 1, (4, 5))),
        0xb4,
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
        0xb4,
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
    fits(region)
}

/// The Hyakurenko's numbers (quarter-circle forward and punch; his
/// catalogue's timing, from his 1987 rapid hand-stab stream `0x10b4e`).
///
/// - **Startup 15**: arms crossed 3 (`0x10b4e`), low gather 3 (`0x10b6e`,
///   stepping 8 pixels in), arms spread 6 (`0x10b8e`), hands raised 3
///   (`0x10bae`); the flurry is out on the 16th frame, 4 frames faster
///   than his 1987 CPU stream's 20-frame startup.
/// - **Active 22**: first flurry 3 (`0x10bd4`), palm thrust 3 (`0x10bf4`),
///   sustained flurry 16 (`0x10c14`), all with his 1987 flurry hit
///   (`0x47310`, 14 deep / 12 shallow, guarded crouching as its 1987 low
///   stab boxes sit at `dy = -16`). Under `true_combos` the one-hit-per-move
///   rule stops after whichever stab connects first; without `true_combos`
///   each record carries its own active bit.
/// - **Recovery 22** (raise 3, spread 3, step back 3 returning the 8
///   pixels, cross 3, stance 10). Scores as the Hadoken.
pub mod hyakurenko {
    pub const CROSS_1: u8 = 3;
    pub const LOW_1: u8 = 3;
    pub const SPREAD_1: u8 = 6;
    pub const RAISE_1: u8 = 3;
    pub const SPIN_1: u8 = 3;
    pub const PALM: u8 = 3;
    pub const SPIN_2: u8 = 16;
    pub const RAISE_2: u8 = 3;
    pub const SPREAD_2: u8 = 3;
    pub const LOW_2: u8 = 3;
    pub const CROSS_2: u8 = 3;
    pub const SETTLE: u8 = 10;
    /// His 1987 flurry's hit.
    pub const HIT: u32 = 0x47310;
}

/// The Gekiro's numbers (forward, down, down-forward and punch; his
/// catalogue's timing).
///
/// - **Startup 4**: his crouch (`crouch`, 4 frames); the upward flying
///   kick (`gekiro_kick`, his ROM `0x21e0` 40 pixels off the ground) is
///   out on the 5th frame, matching Ryu's Shoryuken startup.
/// - **Active 8** on `gekiro_kick` (hit `0x473ec`, 12 deep / 10 shallow),
///   guarded high or low, scoring as the Shoryuken.
/// - **Recovery 45**: the backward somersault (`gekiro_over` 5 at 74
///   pixels up, `gekiro_flip` 5 at 91 pixels up, `gekiro_round` 5 at 92
///   pixels up), the drop (`gekiro_fall` 8 at 24 pixels up), his crouch
///   landing 12, and his stance 10.
pub mod gekiro {
    pub const CROUCH: u8 = 4;
    pub const KICK: u8 = 8;
    pub const RISE_DY: i32 = -7;
    pub const OVER: u8 = 5;
    pub const FLIP: u8 = 5;
    pub const ROUND: u8 = 5;
    pub const FALL: u8 = 8;
    pub const CROUCH_LAND: u8 = 12;
    pub const SETTLE: u8 = 10;
    /// His neutral flying kick's hit.
    pub const HIT: u32 = 0x473ec;
}
