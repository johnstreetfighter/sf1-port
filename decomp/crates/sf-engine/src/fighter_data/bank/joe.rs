//! Joe as the bank builds him for a player (ADR-0050), copied from the
//! translation: his ROM table's walk-in, stance, walks, jumps and win; his
//! ROM standing block, and a new crouch as his crouch and crouching block;
//! his jab, straight, low kick, low kick into a straight and high kick as
//! they are, his ducking body punch as his crouching punch; a crouching
//! kick, a sweep and his jumps' punches and heavy kick from his poses, his
//! flying kick from the top of each jump; the Rolling Sobat on the
//! Tatsumaki's command and the Dynamite Straight on the Shoryuken's.

use super::*;

/// The names the read model gives his specials, the Dynamite Straight and
/// the Rolling Sobat, by the slot each plays in: the move registry's, as
/// the fighter export gives them.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::SHORYUKEN, "DYNAMITE STRAIGHT"), (Move::TATSUMAKI, "ROLLING SOBAT")];

/// His ROM move table (`0x1734c`, thirteen moves).
const ROM_TABLE: u32 = 0x1734c;

/// His 1987 attacks (the streams his CPU records start).
const JAB: u32 = 0xe3ba;
const STRAIGHT: u32 = 0xe44a; // the step-in straight
const LOW_KICK: u32 = 0xe7fc;
/// His low kick turning into a long straight: two strikes, the kick a
/// low (it is guarded crouching only, `0x46c9e`), the straight not.
const LOW_KICK_STRAIGHT: u32 = 0xe706;
const HIGH_KICK: u32 = 0xe8cc; // the spinning back kick
/// His ducking body punch (stream `0xe60a`) from its duck on: the ROM
/// stream ducks from his block's half-crouch into it and stands him up
/// after.
const BODY_PUNCH_DUCK: u32 = 0xe62a;
const BODY_PUNCH_STAND_UP: u32 = 0xe6bc;

/// ROM frames whose poses and boxes his streams reuse.
const BLOCK_FRAME: u32 = 0xe370; // 0x176c, his standing block
const JUMP_TOP_FRAME: u32 = 0xdfce; // 0x1a88, the top of his jump
const FALL_FRAME: u32 = 0xdfee; // 0x1884, his jump's take-off and fall
const LANDING_FRAME: u32 = 0xe014; // 0x1708, his half-crouch
/// His flying kick (streams `0xeade` straight up, `0xe9bc` forward): the
/// leg drawn up (`0x188c`) and the strike (`0x1944`).
const FLYING_KICK_FRAME: u32 = 0xeb6a;
const FORWARD_FLYING_KICK_PREP: u32 = 0xea22;
const FORWARD_FLYING_KICK_FRAME: u32 = 0xea48;
/// The ROM frames the specials show as they are: his high kick's first
/// and last poses (`0x17c8`, `0x19a8`), his body punch's wind-up
/// (`0x17c4`), his jump's take-off (`0x1884`) and its landing (`0x1708`).
const HIGH_KICK_STEP_FRAME: u32 = 0xe8cc;
const HIGH_KICK_RECOVER_FRAME: u32 = 0xe972;
const DIP_FRAME: u32 = 0xe650;
const RISE_FRAME: u32 = 0xdf8e;

/// His jumps (ROM streams) and where each reaches its top: the apex
/// call goes before that entry.
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0xdf88, 0xdfce), (0x0a, 0xe0a8, 0xe0ee), (0x0b, 0xe1e8, 0xe22e)];

/// The entries his specials score with: the Tatsumaki's for the Rolling
/// Sobat, the Shoryuken's for the Dynamite Straight (their 1987 slots').
const TATSUMAKI_ENTRY: u32 = 0x46012;
const SHORYUKEN_ENTRY: u32 = 0x45f52;

/// Boxes for his new poses, as rectangles in each drawing (see
/// the translation's `tests/joe_player.rs`, which checks them against the pens). His
/// Rolling Sobat's kick, held straight out, cannot be one rectangle of
/// body: its body box holds his body and standing leg, the attack his
/// shin and foot, and his thigh between is in neither.
pub const BOXES: [(&str, PixelBoxes); 11] = [
    ("crouch", PixelBoxes { push: [8, 6, 50, 68], head: [28, 0, 43, 12], body: [2, 4, 54, 68], attack: None }),
    ("crouching_kick", PixelBoxes { push: [10, 2, 56, 66], head: [28, 0, 44, 12], body: [2, 4, 56, 66], attack: Some([66, 50, 87, 64]) }),
    ("sweep", PixelBoxes { push: [12, 4, 66, 68], head: [29, 0, 44, 12], body: [10, 2, 74, 66], attack: Some([86, 54, 115, 66]) }),
    ("jump_punch", PixelBoxes { push: [8, 6, 42, 70], head: [20, 0, 35, 12], body: [2, 0, 44, 68], attack: Some([52, 9, 64, 19]) }),
    (
        "jump_punch_down",
        PixelBoxes { push: [8, 6, 42, 70], head: [20, 0, 35, 12], body: [2, 0, 44, 68], attack: Some([40, 44, 51, 54]) },
    ),
    ("jump_kick_high", PixelBoxes { push: [4, 4, 48, 62], head: [1, 0, 17, 12], body: [0, 0, 46, 64], attack: Some([56, 2, 82, 22]) }),
    ("sobat_turn", PixelBoxes { push: [10, 14, 38, 94], head: [19, 0, 35, 14], body: [8, 14, 42, 94], attack: None }),
    ("sobat_kick", PixelBoxes { push: [16, 2, 49, 88], head: [1, 0, 17, 12], body: [8, 0, 40, 92], attack: Some([52, 2, 82, 26]) }),
    ("sobat_follow", PixelBoxes { push: [12, 8, 42, 94], head: [11, 2, 26, 14], body: [8, 2, 44, 94], attack: None }),
    ("sobat_land", PixelBoxes { push: [20, 14, 52, 94], head: [24, 2, 40, 14], body: [18, 12, 54, 94], attack: None }),
    (
        "dynamite_straight",
        PixelBoxes { push: [4, 14, 36, 96], head: [16, 2, 31, 14], body: [2, 2, 38, 96], attack: Some([44, 0, 59, 14]) },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Joe);
    let mut region = new_slot(TournamentFighter::Joe);
    // His specials: the Rolling Sobat in the Tatsumaki's slot on its
    // command (quarter-circle back and kick, as the art pipeline named
    // it), the Dynamite Straight in the Shoryuken's on its command
    // (forward, down, down-forward and punch); both melee on the ground,
    // scoring as the specials whose slots they take. No Hadoken.
    set_special(&mut region, base, 0x1b, SpecialSlot { tracker: 0x16, kick: true, melee: true, low_in_air: false, score: TATSUMAKI_ENTRY });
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
    // boxes (his ROM move 4's header draws one cell of it, a 1987 slip
    // the CPU's block shows for its first 4 frames; its stream's record
    // draws the whole pose). His crouch and crouching block are his
    // approved new crouch, which has its fists up before his face.
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let block = rom_pose(rom, BLOCK_FRAME);
    let h = header(&still(block, 1, rom_boxes(rom, BLOCK_FRAME)).bytes(), block.top_on_ground(), 0x22, 0x04, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x04, &h);
    let crouch = geom("crouch")?;
    let crouch_boxes = boxes("crouch").bytes(&crouch);
    for id in [0x05, 0x06, 0x07] {
        let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x14, id, [0, 0, 0], 0);
        put_header(&mut region, base, id, &h);
    }
    let h = header(&still(crouch, 1, crouch_boxes).bytes(), crouch.top_on_ground(), 0x24, 0x08, [block_sound, 0, 0], 0);
    put_header(&mut region, base, 0x08, &h);

    // His 1987 attacks: the header is the stream's first frame, placed
    // where the CPU's stream would put it from his stance; the rest of
    // the stream stays in the ROM (it ends at the CPU follow-up, which
    // ends a player's move).
    let rom_attack = |region: &mut Region, id: u8, stream: u32| {
        let r = rom_record(rom, stream);
        let p = rom_pose(rom, stream);
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, 0xc2, id, [0, 0, 0], stream + 0x20);
        put_header(region, base, id, &h);
    };
    for (id, stream) in
        [(0x0du8, JAB), (0x0e, JAB), (0x0f, STRAIGHT), (0x10, STRAIGHT), (0x14, LOW_KICK), (0x15, LOW_KICK_STRAIGHT), (0x16, HIGH_KICK)]
    {
        rom_attack(&mut region, id, stream);
    }

    // His ducking body punch, every crouching punch: from its duck, as
    // the ROM stream strikes from it, and back into his crouch (the
    // ROM's duck from his block's half-crouch and its stand-up are a
    // CPU's way in and out of a crouch a player is already holding).
    let punch_rest = copy_rom_stream(
        &mut region,
        rom,
        BODY_PUNCH_DUCK + 0x20,
        CopyHow { stop: Some(BODY_PUNCH_STAND_UP), ..CopyHow::default() },
    );
    let duck = rom_record(rom, BODY_PUNCH_DUCK);
    for id in [0x11u8, 0x12, 0x13, 0x1c, 0x1d, 0x1e] {
        let h = header(&duck, rom_pose(rom, BODY_PUNCH_DUCK).top_on_ground(), 0xc4, id, [0, 0, 0], punch_rest);
        put_header(&mut region, base, id, &h);
    }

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

    // The Rolling Sobat (numbers and why at `sobat`): his ROM high kick's
    // turn played as a hop, the heel whipped round at the top of it.
    let step = rom_pose(rom, HIGH_KICK_STEP_FRAME);
    let turn = geom("sobat_turn")?;
    let kick = geom("sobat_kick")?;
    let follow = geom("sobat_follow")?;
    let land = geom("sobat_land")?;
    let recover = rom_pose(rom, HIGH_KICK_RECOVER_FRAME);
    let sobat_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(step, step.top_on_ground(), sobat::STEP, rom_boxes(rom, HIGH_KICK_STEP_FRAME), 0x20, 0);
        s.hold(turn, turn.top_on_ground(), sobat::TURN, boxes("sobat_turn").bytes(&turn), 0, 0);
        s.call(routine::SOUND, 0xa2);
        s.hold(kick, kick.top_on_ground(), sobat::KICK, boxes("sobat_kick").bytes(&kick), 0x80, sobat::HIT);
        s.hold(follow, follow.top_on_ground(), sobat::FOLLOW, boxes("sobat_follow").bytes(&follow), 0, 0);
        s.hold(land, land.top_on_ground(), sobat::LAND, boxes("sobat_land").bytes(&land), 0, 0);
        s.hold(recover, recover.top_on_ground(), sobat::RECOVER, rom_boxes(rom, HIGH_KICK_RECOVER_FRAME), 0, 0);
        s.hold(stance, stance.top_on_ground(), sobat::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, sobat::STANCE, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x1b, [0, 0, 0], sobat_stream);
    put_header(&mut region, base, 0x1b, &h);

    // The Dynamite Straight (numbers and why at `dynamite`): he dips and
    // springs up into an upward straight, his ROM poses either side of
    // the new strike.
    let dip = rom_pose(rom, DIP_FRAME);
    let rise = geom("dynamite_rise")?;
    let straight = geom("dynamite_straight")?;
    let landing = rom_pose(rom, LANDING_FRAME);
    let dynamite_stream = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(dip, dip.top_on_ground(), dynamite::DIP, rom_boxes(rom, DIP_FRAME), 0x20, 0);
        s.hold(rise, rise.top_on_ground(), dynamite::RISE, rom_boxes(rom, RISE_FRAME), 0, 0);
        s.call(routine::SOUND, 0xa2);
        s.hold(straight, straight.top_on_ground(), dynamite::STRAIGHT, boxes("dynamite_straight").bytes(&straight), 0x80, dynamite::HIT);
        s.hold(landing, landing.top_on_ground(), dynamite::LAND, rom_boxes(rom, LANDING_FRAME), 0, 0);
        s.hold(stance, stance.top_on_ground(), dynamite::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, dynamite::STANCE, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x19, [0, 0, 0], dynamite_stream);
    put_header(&mut region, base, 0x19, &h);

    // The jumps' attacks, from the top of each jump.
    let air = Air {
        rom,
        jump_top: geom("jump_top")?,
        top_boxes: rom_boxes(rom, JUMP_TOP_FRAME),
        fall: rom_pose(rom, FALL_FRAME),
        fall_boxes: rom_boxes(rom, FALL_FRAME),
        landing,
        landing_boxes: rom_boxes(rom, LANDING_FRAME),
        stance,
        stance_boxes,
    };
    let jp = geom("jump_punch")?;
    let jpd = geom("jump_punch_down")?;
    let jk = geom("jump_kick")?;
    let jkh = geom("jump_kick_high")?;
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, forward, back) = (apex[0], apex[1], apex[2]);
    // Straight up his jump is low (48 pixels to its top, 16 frames back
    // down): a hang at the top, then down 2 a frame, his ROM fall's
    // first rate, so the attack lands. The diagonal jumps: down 3 and 4,
    // 5 pixels a frame forward or back, as his diagonal jumps move.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [0, 2, 2], 0xa1)?;
    let s21 = air.attack(&mut region, forward, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 5, [0, 3, 4], 0xa1)?;
    let s22 = air.attack(&mut region, back, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -5, [0, 3, 4], 0xa1)?;
    // Light and medium kick straight up: his flying kick's strike (the
    // catalogue's `jump_kick`, its ROM tiles), with its ROM boxes and
    // hit, between two tops of his jump.
    let flying_hit = rom_l(rom, FLYING_KICK_FRAME + 0x1c);
    let s23 = air.attack(&mut region, neutral, jk, rom_boxes(rom, FLYING_KICK_FRAME), flying_hit, 0, [0, 2, 2], 0xaa)?;
    let s26 = air.attack(&mut region, neutral, jkh, boxes("jump_kick_high").bytes(&jkh), hit::JUMP_KICK, 0, [0, 2, 2], 0xa2)?;
    // His flying kick from a diagonal jump's top: the leg drawn up (6
    // frames) and the strike (10), their poses, boxes, steps and hit as
    // the ROM's forward one (stream 0xe9bc) strikes on its way down, then
    // his fall (9 a frame, his jumps' last).
    let s24 = air.rom_strike(&mut region, forward, 0, Some((FORWARD_FLYING_KICK_PREP, 6, (4, 5))), 0xaa, FORWARD_FLYING_KICK_FRAME, 10, (5, 3), 9)?;
    let s25 = air.rom_strike(&mut region, back, 0, Some((FORWARD_FLYING_KICK_PREP, 6, (4, -5))), 0xaa, FORWARD_FLYING_KICK_FRAME, 10, (5, -3), 9)?;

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

/// The Rolling Sobat's numbers (quarter-circle back and kick; his
/// catalogue's timing).
///
/// - **Startup 12**: his stance 4, his high kick's first pose 4, the
///   turn 4 (12 pixels off the ground); the heel is out on the 13th
///   frame, at the top of the hop (20 pixels up). His high kick is out on
///   its 8th, so the special costs him a little time for what it adds.
/// - **Active 10**, his ROM high kick's 10.
/// - **A hop in place.** His body and its boxes are drawn off the ground
///   (4 to 20 pixels up) from the turn to the landing (22 frames), where
///   his high kick keeps a foot planted. It does not travel: the kick's
///   grid is drawn far ahead of his body (its centre
///   35 pixels in front of his), and the 1987 push between fighters goes
///   by grid centres, so a kick carried into the opponent puts him on
///   the far side, as his ROM high kick would (its grid's centre 32
///   ahead) if it moved.
/// - **Damage 14 deep, 12 otherwise**: his flying kick's hit (`0x46de8`),
///   his heaviest 1987 hit, above his high kick's 10 and 8 and under the
///   Tatsumaki's 20; Joe hits lightly. It
///   is guarded high or low, and scores as the Tatsumaki.
/// - **Recovery 24** (the follow-through 4, the landing 4, his high
///   kick's last pose 6, stance 10): a guarded Sobat can be punished up
///   close.
pub mod sobat {
    pub const STANCE: u8 = 4;
    pub const STEP: u8 = 4;
    pub const TURN: u8 = 4;
    pub const KICK: u8 = 10;
    pub const FOLLOW: u8 = 4;
    pub const LAND: u8 = 4;
    pub const RECOVER: u8 = 6;
    pub const SETTLE: u8 = 10;
    /// His forward flying kick's hit.
    pub const HIT: u32 = 0x46de8;
}

/// The Dynamite Straight's numbers (forward, down, down-forward and
/// punch; his catalogue's timing).
///
/// - **Startup 13**: his stance 4, the dip 6 (his body punch's
///   wind-up), the rise 3 (his jump's take-off, 8 pixels up); the fist
///   is out on the 14th frame. Not a reversal: no frame of it is
///   unhittable (Ryu's 1987 Shoryuken is), so it is an anti-air thrown
///   early, as a rising punch with a long active time should be.
/// - **Active 14**, the fist up and forward above his head, so it meets
///   a jump-in that the straight's reach of his standing punches misses.
/// - **Damage 14 deep, 12 otherwise**: his straight-up flying kick's hit
///   (`0x46d7a`), as the Sobat's. Guarded high or low; it scores as the
///   Shoryuken.
/// - **Recovery 16** (the landing 6, stance 10).
pub mod dynamite {
    pub const STANCE: u8 = 4;
    pub const DIP: u8 = 6;
    pub const RISE: u8 = 3;
    pub const STRAIGHT: u8 = 14;
    pub const LAND: u8 = 6;
    pub const SETTLE: u8 = 10;
    /// His straight-up flying kick's hit.
    pub const HIT: u32 = 0x46d7a;
}
