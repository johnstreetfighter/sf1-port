//! Eagle as the bank builds him for a player (ADR-0050), copied from
//! the translation.
//!
//! Eagle: his ROM table's walk-in, stance, walks, jumps and win;
//! his ROM standing block as a held posture (with its attack box cleared) and
//! his new crouch and crouching block; his 1987 stick jab (`0x1239e`) on his
//! standing light punch and standing light kick, his 1987 low stick thrust
//! (`0x12628`) on his standing medium punch and his crouching punches, and his
//! 1987 spinning sticks (`0x12408`) on his standing heavy punch; his rising
//! stick strike, two-stick smash, crouching stick sweep, crouching stick
//! uppercut and jumping stick attacks from his catalogue, alongside his 1987
//! leaping stick strikes (`0x126f8`, `0x1285a`, `0x129bc`) on his heavy jump
//! kicks; his Manchester Black (re-timed from his 1987 spinning-sticks barrage
//! `0x124d8`) on the Hadoken's command (`0x1a`, quarter-circle forward and
//! punch) and his St. Andrew's Green (re-timed from his 1987 leaping stick
//! strike `0x129bc`) on the Tatsumaki's command (`0x1b`, quarter-circle back
//! and kick); and his SF1+ command normals (ADR-0064), kept out of his
//! table: the two-stick thrust on a heavy down-forward punch and the dive
//! thrust on down and a heavy punch in any jump.

use super::command_normals::CommandNormal;
use super::*;

/// The names the read model gives his specials, the Manchester Black and
/// the St. Andrew's Green, and his medium and heavy down-forward punches,
/// by the slot each plays in: the move registry's, as the fighter export
/// gives them. The registry names their slot for the two-stick thrust, the
/// heavy one as SF1+ plays it.
pub(super) const NAMES: &[(Move, &str)] = &[
    (Move::HADOKEN, "MANCHESTER BLACK"),
    (Move::TATSUMAKI, "ST. ANDREW'S GREEN"),
    (Move(0x1d), "TWO STICK THRUST"),
];

/// His ROM move table (`0x17d0c`, thirteen moves).
const ROM_TABLE: u32 = 0x17d0c;

/// His 1987 ground attacks: the stick jab, the spinning sticks and the low
/// stick thrust.
const JAB: u32 = 0x1239e;
const SPIN_STICKS: u32 = 0x12408;
const LOW_THRUST: u32 = 0x12628;
/// The hit function of his 1987 low thrust (`0x12628`): guarded
/// crouching (`0x24`). His two-stick thrust strikes with it.
const LOW_THRUST_HIT: u32 = 0x47ba8;
/// His 1987 spinning-sticks barrage (`0x124d8`) from its sound call on
/// (`0x124f8..0x12628`), and the offset of its recovery record (`0x125fe`)
/// inside that slice.
const BARRAGE_SOUND_AND_REST: u32 = 0x124f8;
const BARRAGE_END: u32 = 0x12628;
const BARRAGE_SETTLE_OFFSET: usize = (0x125fe - BARRAGE_SOUND_AND_REST) as usize;

/// ROM frames whose poses and boxes his streams reuse.
const THRUST_WINDUP_FRAME: u32 = 0x12648; // 0x298c, his stick thrust wind-up
const SMASH_WINDUP_FRAME: u32 = 0x12408; // 0x2988, both sticks raised behind him
const JUMP_TOP_FRAME: u32 = 0x11f1a; // 0x2a40, the top of his jump
const FALL_FRAME: u32 = 0x11f7a; // 0x29ec, his jump's rise and fall
const LANDING_FRAME: u32 = 0x11fa0; // 0x29e8, his jump squat and landing
const FORWARD_LEAP_SMASH_FRAME: u32 = 0x127c4; // 0x2a44, forward leaping stick strike (hit 0x47a5e)
const BACK_LEAP_SMASH_FRAME: u32 = 0x12926; // 0x2a44, back leaping stick strike (hit 0x47b3a)
const NEUTRAL_LEAP_SMASH_FRAME: u32 = 0x12a88; // 0x2a44, neutral leaping stick strike (hit 0x47acc)
/// The neutral leaping stick strike's hit: his dive thrust strikes with it.
const NEUTRAL_LEAP_SMASH_HIT: u32 = 0x47acc;

/// His jumps (ROM streams) and where each reaches its top: the apex call
/// goes before that entry.
const JUMPS: [(u8, u32, u32); 3] = [
    (0x09, 0x11eb4, 0x11f1a),
    (0x0a, 0x12014, 0x1207a),
    (0x0b, 0x12174, 0x121da),
];

/// The entries his specials score with: the Hadoken's for Manchester
/// Black, the Tatsumaki's for St. Andrew's Green.
const HADOKEN_ENTRY: u32 = 0x45ff6;
const TATSUMAKI_ENTRY: u32 = 0x46012;

/// The hit function of his 1987 spinning sticks (`0x12408`): guarded
/// standing (`0x22`), damage 12 deep and 10 otherwise.
const SPIN_STICKS_HIT: u32 = 0x47914;

/// Boxes in each new pose's pixel space (`art/recipes/eagle.json`),
/// measured against the non-transparent pixels of his sprite sheets.
pub const BOXES: &[(&str, PixelBoxes)] = &[
    (
        "crouch",
        PixelBoxes {
            push: [8, 16, 48, 70],
            head: [15, 2, 30, 14],
            body: [2, 14, 53, 71],
            attack: None,
        },
    ),
    (
        "crouching_block",
        PixelBoxes {
            push: [8, 16, 48, 70],
            head: [15, 2, 30, 14],
            body: [1, 14, 54, 70],
            attack: None,
        },
    ),
    (
        "dive_chamber",
        PixelBoxes {
            push: [8, 16, 44, 72],
            head: [15, 2, 28, 12],
            body: [2, 12, 48, 72],
            attack: None,
        },
    ),
    (
        "dive_thrust",
        PixelBoxes {
            push: [6, 14, 50, 66],
            head: [19, 2, 33, 12],
            body: [1, 12, 56, 66],
            attack: Some([68, 46, 78, 50]),
        },
    ),
    (
        "thrust_chamber",
        PixelBoxes {
            push: [8, 16, 44, 74],
            head: [15, 2, 28, 12],
            body: [2, 12, 48, 74],
            attack: None,
        },
    ),
    (
        "two_stick_thrust",
        PixelBoxes {
            push: [6, 16, 50, 66],
            head: [22, 2, 36, 12],
            body: [2, 10, 48, 66],
            attack: Some([60, 13, 85, 16]),
        },
    ),
    (
        "crouching_sweep",
        PixelBoxes {
            push: [8, 16, 52, 70],
            head: [20, 2, 35, 14],
            body: [2, 14, 52, 72],
            attack: Some([20, 46, 83, 54]),
        },
    ),
    (
        "crouching_uppercut",
        PixelBoxes {
            push: [8, 52, 48, 108],
            head: [20, 38, 35, 50],
            body: [2, 50, 51, 109],
            attack: Some([46, 18, 58, 52]),
        },
    ),
    (
        "rising_strike",
        PixelBoxes {
            push: [10, 40, 52, 110],
            head: [27, 25, 42, 38],
            body: [4, 38, 56, 113],
            attack: Some([58, 17, 73, 33]),
        },
    ),
    (
        "smash",
        PixelBoxes {
            push: [6, 16, 50, 80],
            head: [24, 2, 39, 14],
            body: [2, 14, 48, 81],
            attack: Some([14, 37, 83, 49]),
        },
    ),
    (
        "jump_high",
        PixelBoxes {
            push: [8, 40, 50, 94],
            head: [20, 25, 35, 38],
            body: [3, 38, 50, 96],
            attack: Some([51, 17, 66, 33]),
        },
    ),
    (
        "jump_jab",
        PixelBoxes {
            push: [8, 16, 64, 70],
            head: [20, 2, 35, 14],
            body: [3, 14, 51, 72],
            attack: Some([30, 10, 87, 22]),
        },
    ),
    (
        "jump_poke",
        PixelBoxes {
            push: [8, 16, 52, 70],
            head: [20, 2, 35, 14],
            body: [2, 14, 51, 72],
            attack: Some([18, 46, 83, 54]),
        },
    ),
    (
        "jump_swing",
        PixelBoxes {
            push: [44, 14, 84, 64],
            head: [45, 1, 60, 12],
            body: [36, 10, 89, 68],
            attack: Some([78, 11, 127, 21]),
        },
    ),
];

pub(super) fn build(rom: &[u8], c: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Eagle);
    let mut region = new_slot(TournamentFighter::Eagle);
    set_special(
        &mut region,
        base,
        0x1a,
        SpecialSlot {
            tracker: 0x1c,
            kick: false,
            melee: true,
            low_in_air: false,
            score: HADOKEN_ENTRY,
        },
    );
    set_special(
        &mut region,
        base,
        0x1b,
        SpecialSlot {
            tracker: 0x16,
            kick: true,
            melee: true,
            low_in_air: false,
            score: TATSUMAKI_ENTRY,
        },
    );

    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(c, name, palette);
    let boxes = |name: &str| boxes_named(BOXES, name);

    let (stance, stance_boxes) = header_pose(rom, ROM_TABLE + 0x30);
    let (block, mut block_boxes) = header_pose(rom, ROM_TABLE + 4 * 0x30);
    block_boxes[12..16].fill(0);
    let crouch = geom("crouch")?;
    let crouch_boxes = boxes("crouch").bytes(&crouch);
    let crouch_block = geom("crouching_block")?;
    let crouch_block_boxes = boxes("crouching_block").bytes(&crouch_block);

    // Walk-in, stance, walks and win: his ROM headers as they are.
    for id in [0x00, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }

    // Standing block, crouch and crouching block: held postures (`stream = 0`),
    // with the ROM's guard sound on the blocks.
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let h = header(&still(block, 1, block_boxes).bytes(), block.top_on_ground(), 0x22, 0x04, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    for id in [0x05, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0, 0, 0], 0);
        put_header(&mut region, base, id, &h);
    }
    let h = header(
        &still(crouch_block, 1, crouch_block_boxes).bytes(),
        crouch_block.top_on_ground(),
        0x24,
        0x08,
        [block_sound, 0, 0],
        0,
    );
    put_header(&mut region, base, 0x08, &h);

    // His 1987 ground attacks streamed from the ROM: his stick jab
    // (`0x1239e`, on LP `0x0d`, `0x0e` and LK `0x14`), his low stick thrust
    // (`0x12628`, on MP `0x0f` and crouching punches `0x11..=0x13`,
    // `0x1c..=0x1e`), and his spinning sticks (`0x12408`, on HP `0x10`).
    let rom_attack = |region: &mut Region, id: u8, state: u8, first: u32, sound: [u8; 3]| {
        let mut r = rom_record(rom, first);
        r[0x1a] |= 0x20;
        let p = rom_pose(rom, first);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, state, id, sound, first + 0x20);
        put_header(region, base, id, &h);
    };
    for (id, snd) in [(0x0d, 0xa1), (0x0e, 0xa1), (0x14, 0xa2)] {
        rom_attack(&mut region, id, 0xc2, JAB, [snd, 0, 0]);
    }
    rom_attack(&mut region, 0x0f, 0xc2, LOW_THRUST, [0, 0, 0]);
    for id in [0x11, 0x12, 0x13, 0x1c, 0x1d, 0x1e] {
        rom_attack(&mut region, id, 0xc4, LOW_THRUST, [0, 0, 0]);
    }
    rom_attack(&mut region, 0x10, 0xc2, SPIN_STICKS, [0, 0, 0]);

    // Standing medium kick (`0x15`): rising stick strike (`6, 14, 10`),
    // winding up in his thrust wind-up (`0x298c`) and striking with his
    // 1987 spinning sticks' hit (`0x47914`).
    let thrust_windup = rom_pose(rom, THRUST_WINDUP_FRAME);
    let thrust_windup_boxes = rom_boxes(rom, THRUST_WINDUP_FRAME);
    let rs = geom("rising_strike")?;
    let s15 = {
        let mut s = Stream::new(&mut region, thrust_windup, thrust_windup.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(rs, rs.top_on_ground(), 14, boxes("rising_strike").bytes(&rs), 0x80, SPIN_STICKS_HIT);
        s.hold(stance, stance.top_on_ground(), 10, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut first = still(thrust_windup, 6, thrust_windup_boxes);
    first.flags = 0x20;
    let h = header(&first.bytes(), thrust_windup.top_on_ground(), 0xc2, 0x15, [0, 0, 0], s15);
    put_header(&mut region, base, 0x15, &h);

    // Standing heavy kick (`0x16`): two-stick smash (`8, 16, 12`), winding
    // up with both sticks raised (`0x2988`) and striking with his 1987
    // spinning sticks' hit (`0x47914`).
    let smash_windup = rom_pose(rom, SMASH_WINDUP_FRAME);
    let smash_windup_boxes = rom_boxes(rom, SMASH_WINDUP_FRAME);
    let sm = geom("smash")?;
    let s16 = {
        let mut s = Stream::new(&mut region, smash_windup, smash_windup.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(sm, sm.top_on_ground(), 16, boxes("smash").bytes(&sm), 0x80, SPIN_STICKS_HIT);
        s.hold(stance, stance.top_on_ground(), 12, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut first = still(smash_windup, 8, smash_windup_boxes);
    first.flags = 0x20;
    let h = header(&first.bytes(), smash_windup.top_on_ground(), 0xc2, 0x16, [0, 0, 0], s16);
    put_header(&mut region, base, 0x16, &h);

    // Crouching light and medium kick (`0x17`): crouching stick sweep
    // (`6, 14, 12`, low).
    let cs = geom("crouching_sweep")?;
    let s17 = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(cs, cs.top_on_ground(), 14, boxes("crouching_sweep").bytes(&cs), 0xa0, hit::CROUCHING_KICK);
        s.hold(crouch, crouch.top_on_ground(), 12, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let mut first = still(crouch, 6, crouch_boxes);
    first.flags = 0x20;
    let h = header(&first.bytes(), crouch.top_on_ground(), 0xc4, 0x17, [0, 0, 0], s17);
    put_header(&mut region, base, 0x17, &h);

    // Crouching heavy kick (`0x18`): crouching stick uppercut (`6, 16, 14`,
    // low).
    let cu = geom("crouching_uppercut")?;
    let s18 = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(cu, cu.top_on_ground(), 16, boxes("crouching_uppercut").bytes(&cu), 0xa0, hit::SWEEP);
        s.hold(crouch, crouch.top_on_ground(), 14, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let mut first = still(crouch, 6, crouch_boxes);
    first.flags = 0x20;
    let h = header(&first.bytes(), crouch.top_on_ground(), 0xc4, 0x18, [0, 0, 0], s18);
    put_header(&mut region, base, 0x18, &h);

    // Down-forward + HP: the two-stick thrust, a command normal from
    // Falchion22's frames (adapted with permission, `art/recipes/eagle.json`).
    // It replaces move `0x1d` only at heavy strength, so its header stays
    // out of the table: `8` frames in the chamber, `4` with both sticks
    // driven out (guarded crouching, his 1987 low thrust's hit), then `18`
    // to recover (the chamber `10`, his crouch `8`).
    let tc = geom("thrust_chamber")?;
    let tc_boxes = boxes("thrust_chamber").bytes(&tc);
    let ts = geom("two_stick_thrust")?;
    let thrust = {
        let mut s = Stream::new(&mut region, tc, tc.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(ts, ts.top_on_ground(), 4, boxes("two_stick_thrust").bytes(&ts), 0xa0, LOW_THRUST_HIT);
        s.hold(tc, tc.top_on_ground(), 10, tc_boxes, 0, 0);
        s.hold(crouch, crouch.top_on_ground(), 8, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let mut first = still(tc, 8, tc_boxes);
    first.flags = 0x20;
    let h = header(&first.bytes(), tc.top_on_ground(), 0xc4, 0x1d, [0, 0, 0], thrust);
    let at = region.put(&h);
    region.patch(base + CommandNormal::EagleTwoStickThrust.offset(), &at.to_be_bytes());

    // Special `0x19` is unused (`new_slot` leaves its header zeroed);
    // Manchester Black is on `0x1a` (Hadoken's command, QCF+P) and St.
    // Andrew's Green is on `0x1b` (Tatsumaki's command, QCB+K).

    // Manchester Black (`0x1a`): his 1987 spinning-sticks barrage
    // (`0x124d8`) re-timed to `[6, 4, 4, 4, 4, 4, 4, 4, 4, 10]` (see
    // [`manchester_black`]).
    let mut mb_bytes = rom[BARRAGE_SOUND_AND_REST as usize..BARRAGE_END as usize].to_vec();
    mb_bytes[BARRAGE_SETTLE_OFFSET + 1] = manchester_black::SETTLE - 1;
    mb_bytes[BARRAGE_SETTLE_OFFSET] = 0;
    let mb_stream = region.put(&mb_bytes);
    let mut mb_first = still(smash_windup, manchester_black::WINDUP, smash_windup_boxes);
    mb_first.flags = 0x20;
    let h = header(&mb_first.bytes(), smash_windup.top_on_ground(), 0xc2, 0x1a, [0, 0, 0], mb_stream);
    put_header(&mut region, base, 0x1a, &h);

    // St. Andrew's Green (`0x1b`): his 1987 leaping stick strike
    // (`0x129bc`) re-timed to `[4, 6, 8, 14, 6, 4, 10]` and advancing
    // forward across the leap (see [`st_andrews_green`]).
    let rise = rom_pose(rom, FALL_FRAME);
    let rise_boxes = rom_boxes(rom, FALL_FRAME);
    let jump_top_rom = rom_pose(rom, JUMP_TOP_FRAME);
    let top_boxes = rom_boxes(rom, JUMP_TOP_FRAME);
    let landing = rom_pose(rom, LANDING_FRAME);
    let landing_boxes = rom_boxes(rom, LANDING_FRAME);
    let leap_smash = rom_pose(rom, NEUTRAL_LEAP_SMASH_FRAME);
    let leap_smash_boxes = rom_boxes(rom, NEUTRAL_LEAP_SMASH_FRAME);
    let land_sound = rom_b(rom, ROM_TABLE + 9 * 0x30 + 0x12);
    let sag_stream = {
        let mut s = Stream::new(&mut region, landing, landing.top_on_ground());
        let at = s.call(0x45a7a, 0);
        let rise_top = s.top + s.pose.half().1 - rise.half().1;
        s.travel(
            rise,
            rise_top,
            st_andrews_green::RISE,
            (st_andrews_green::RISE_DY, st_andrews_green::SPEED),
            rise_boxes,
            0x20,
            0,
        );
        let apex_top = s.top + s.pose.half().1 - jump_top_rom.half().1;
        s.travel(
            jump_top_rom,
            apex_top,
            st_andrews_green::APEX,
            (st_andrews_green::APEX_DY, st_andrews_green::SPEED),
            top_boxes,
            0x20,
            0,
        );
        s.call(routine::SOUND, 0xb0);
        s.strike(
            leap_smash,
            st_andrews_green::SMASH,
            (st_andrews_green::SMASH_DY, st_andrews_green::SPEED),
            leap_smash_boxes,
            0x80,
            st_andrews_green::HIT,
        );
        let fall_top = s.top + s.pose.half().1 - rise.half().1;
        s.travel(
            rise,
            fall_top,
            st_andrews_green::FALL,
            (st_andrews_green::FALL_DY, st_andrews_green::SPEED),
            rise_boxes,
            0,
            0,
        );
        s.call(routine::FALLING, 0);
        s.hold(landing, landing.top_on_ground(), st_andrews_green::LAND, landing_boxes, 0, 0);
        s.call(routine::LANDING, 0);
        s.hold(stance, stance.top_on_ground(), st_andrews_green::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let mut sag_first = still(landing, st_andrews_green::SQUAT, landing_boxes);
    sag_first.flags = 0x20;
    let h = header(
        &sag_first.bytes(),
        landing.top_on_ground(),
        0xc2,
        0x1b,
        [0, 0, land_sound],
        sag_stream,
    );
    put_header(&mut region, base, 0x1b, &h);

    // The jumps' attacks, from the top of each jump.
    let air = Air {
        rom,
        jump_top: geom("jump_top")?,
        top_boxes,
        fall: rise,
        fall_boxes: rise_boxes,
        landing,
        landing_boxes,
        stance,
        stance_boxes,
    };
    let jh = geom("jump_high")?;
    let jj = geom("jump_jab")?;
    let jpk = geom("jump_poke")?;
    let jsw = geom("jump_swing")?;
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // His straight-up and back jumps rise 60 pixels above his landing
    // centre (`neutral = 76`, `back = 76`) and his forward jump rises 65
    // pixels (`forward = 71`); `[1, 2, 2]` descends 50 pixels across the
    // 6, 14 and 8 frames so his jumping stick attacks reach a standing
    // opponent on the way down.
    let s20 = air.attack(&mut region, neutral, jh, boxes("jump_high").bytes(&jh), hit::JUMP_PUNCH, 0, [1, 2, 2], 0xa1)?;
    let s21 = air.attack(&mut region, forward, jj, boxes("jump_jab").bytes(&jj), hit::JUMP_PUNCH, 4, [1, 2, 2], 0xa1)?;
    let s22 = air.attack(&mut region, back, jj, boxes("jump_jab").bytes(&jj), hit::JUMP_PUNCH, -3, [1, 2, 2], 0xa1)?;
    let s23 = air.attack(&mut region, neutral, jpk, boxes("jump_poke").bytes(&jpk), hit::JUMP_KICK, 0, [1, 2, 2], 0xa2)?;
    let s24 = air.attack(&mut region, forward, jsw, boxes("jump_swing").bytes(&jsw), hit::JUMP_KICK, 4, [1, 2, 2], 0xa2)?;
    let s25 = air.attack(&mut region, back, jsw, boxes("jump_swing").bytes(&jsw), hit::JUMP_KICK, -3, [1, 2, 2], 0xa2)?;
    // His 1987 leaping stick strikes (`0x129bc` straight up, `0x126f8`
    // forward, `0x1285a` back) on his heavy jump kicks: 8 frames of wind-up
    // (`0x2a40`) and 8 active frames (`0x2a44`, hits `0x47acc`, `0x47a5e`,
    // `0x47b3a`) into his falling pose (`0x29ec`) and landing.
    let s26 = air.rom_strike(
        &mut region,
        neutral,
        6,
        Some((JUMP_TOP_FRAME, 8, (1, 0))),
        0xb0,
        NEUTRAL_LEAP_SMASH_FRAME,
        8,
        (3, 0),
        4,
    )?;
    let s24_rom = air.rom_strike(
        &mut region,
        forward,
        0,
        Some((JUMP_TOP_FRAME, 5, (1, 3))),
        0xb0,
        FORWARD_LEAP_SMASH_FRAME,
        5,
        (4, 3),
        8,
    )?;
    let s25_rom = air.rom_strike(
        &mut region,
        back,
        6,
        Some((JUMP_TOP_FRAME, 8, (1, -3))),
        0xb0,
        BACK_LEAP_SMASH_FRAME,
        8,
        (3, -3),
        4,
    )?;

    // Down + HP in a jump: the dive thrust, a command normal from
    // Falchion22's frames, one stream a jump: the top of the jump and `5`
    // frames of the chamber (startup `6`), then both sticks driven down,
    // active until he lands (falling `4` a frame, with his neutral leaping
    // stick strike's hit), then his landing.
    let dc = geom("dive_chamber")?;
    let dt = geom("dive_thrust")?;
    let chamber = (dc, boxes("dive_chamber").bytes(&dc));
    let thrust = (dt, boxes("dive_thrust").bytes(&dt));
    for (jump, (apex, dx)) in [(neutral, 0), (forward, 4), (back, -3)].into_iter().enumerate() {
        let stream = air.dive(&mut region, apex, chamber, 5, (1, dx), thrust, NEUTRAL_LEAP_SMASH_HIT, (4, dx), 0xa1, None, 3)?;
        region.patch(base + CommandNormal::EagleDiveThrust.jump_offset(jump as u32), &stream.to_be_bytes());
    }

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
            [(0x24, s24), (0x24, s24), (0x24, s24_rom)],
            [(0x25, s25), (0x25, s25), (0x25, s25_rom)],
        ],
    );
    fits(region)
}

/// The Manchester Black's numbers (`0x1a`, quarter-circle forward and
/// punch; his catalogue's timing — CvS2 Eagle's Manchester
/// Black).
///
/// - **Startup 6**: both sticks raised behind him (`0x2988`, `0x124d8`);
///   the first spin strike is out on the 7th frame.
/// - **Active 32**: eight 4-frame spin records (`0x124fe..0x125fe`),
///   stepping 28 pixels into the first spin and 4 pixels on each of the
///   remaining seven (56 pixels across the barrage), with his 1987
///   barrage's hit (`0x47982`, damage 14 deep and 12 otherwise, guarded
///   standing or crouching). It scores as the Hadoken.
/// - **Recovery 10**: his stance (`0x2920`, `0x125fe`).
pub mod manchester_black {
    pub const WINDUP: u8 = 6;
    pub const SPIN_STEP: u8 = 4;
    pub const SPINS: u8 = 8;
    pub const SETTLE: u8 = 10;
    /// His 1987 spinning-sticks barrage's hit.
    pub const HIT: u32 = 0x47982;
}

/// The St. Andrew's Green's numbers (`0x1b`, quarter-circle back and kick;
/// his catalogue's timing — CvS2 Eagle's St.
/// Andrew's Green).
///
/// - **Startup 18**: his jump squat 4 (`0x29e8`), rising 6 (`0x29ec` at
///   `dy = -5`) and jump top 8 (`0x2a40` at `dy = -3`), advancing 2 pixels
///   a frame across the leap; the two-stick overhead smash (`0x2a44`) is
///   out on the 19th frame.
/// - **Active 14** descending 2 pixels a frame and advancing 2 pixels a
///   frame forward, with his 1987 leaping stick strike's hit (`0x47acc`,
///   damage 16 deep and 12 otherwise, guarded standing as an airborne
///   overhead). It scores as the Tatsumaki.
/// - **Recovery 20**: 6 falling frames (`0x29ec` at `dy = 4`), 4 landing
///   squat frames (`0x29e8`) and 10 stance frames (`0x2920`).
pub mod st_andrews_green {
    pub const SQUAT: u8 = 4;
    pub const RISE: u8 = 6;
    pub const RISE_DY: i32 = -5;
    pub const APEX: u8 = 8;
    pub const APEX_DY: i32 = -3;
    pub const SMASH: u8 = 14;
    pub const SMASH_DY: i32 = 2;
    pub const FALL: u8 = 6;
    pub const FALL_DY: i32 = 4;
    pub const SPEED: i32 = 2;
    pub const LAND: u8 = 4;
    pub const SETTLE: u8 = 10;
    /// His 1987 leaping stick strike's hit.
    pub const HIT: u32 = 0x47acc;
}
