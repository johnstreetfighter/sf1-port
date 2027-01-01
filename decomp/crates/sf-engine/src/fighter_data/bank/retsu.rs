//! Retsu as the bank builds him for a player (ADR-0050), copied from the
//! translation: his ROM table's stance, walks, block, crouch and jumps;
//! his four standing 1987 attacks, his sweep and his flying kick as they
//! are; crouching punches and kick and his neutral jump's attacks from his
//! poses; the Kiai Shot on the Hadoken's command.

use super::*;

/// The name the read model gives his special, the Kiai Shot, by the slot
/// it plays in: the move registry's, as the fighter export gives it.
pub(super) const NAMES: &[(Move, &str)] = &[(Move::HADOKEN, "KIAI SHOT")];

/// His ROM move table (`0x16e6c`, thirteen moves).
const ROM_TABLE: u32 = 0x16e6c;

/// His 1987 attacks (the streams his CPU records start).
const JAB: u32 = 0xc9b6;
const LUNGE: u32 = 0xca46;
const MID_KICK: u32 = 0xcb16;
const HIGH_KICK: u32 = 0xcbe6;
const SWEEP: u32 = 0xcf1a;

/// ROM frames whose poses and boxes his new streams reuse.
const STANCE_FRAME: u32 = 0xca1c; // 0x1000, his stance
const CROUCH_FRAME: u32 = 0xc414; // 0x124d, his crouch
const BLOCK_FRAME: u32 = 0xc890; // 0x1065, his standing block
const CROUCH_BLOCK_FRAME: u32 = 0xc926; // 0x120d, his crouching block
const WIND_UP_FRAME: u32 = 0xc9b6; // 0x1120, the jab's wind-up
const STRIKE_FRAME: u32 = 0xc9dc; // 0x1320, the jab's open palm
const JUMP_TOP_FRAME: u32 = 0xc4ce; // 0x1288, the top of his jump
const FALL_FRAME: u32 = 0xc50e; // 0x1244, rising and falling
const LANDING_FRAME: u32 = 0xc534; // 0x1129, his half-crouch
const FLYING_KICK_FRAME: u32 = 0xccd6 + 0x6c; // 0xcd42: 0x1248, his flying kick

/// His jumps (ROM streams) and where each reaches its top: the apex
/// call goes before that entry.
const JUMPS: [(u8, u32, u32); 3] = [(0x09, 0xc4a8, 0xc4ee), (0x0a, 0xc5c8, 0xc60e), (0x0b, 0xc708, 0xc74e)];

/// Boxes for his new poses, as rectangles in each drawing (see
/// the translation's `tests/retsu_player.rs`, which checks them against
/// the pens).
pub const BOXES: [(&str, PixelBoxes); 7] = [
    ("crouching_punch_1", PixelBoxes { push: [4, 0, 36, 64], head: [13, 0, 28, 12], body: [0, 0, 40, 64], attack: None }),
    (
        "crouching_punch_2",
        PixelBoxes { push: [4, 0, 36, 64], head: [13, 0, 28, 12], body: [0, 0, 40, 64], attack: Some([44, 13, 62, 25]) },
    ),
    (
        "crouching_kick",
        PixelBoxes { push: [10, 0, 50, 63], head: [22, 0, 36, 12], body: [2, 0, 52, 63], attack: Some([66, 52, 86, 62]) },
    ),
    ("jump_punch", PixelBoxes { push: [12, 0, 50, 64], head: [19, 0, 33, 12], body: [4, 0, 46, 72], attack: Some([58, 3, 71, 18]) }),
    (
        "jump_punch_down",
        PixelBoxes { push: [14, 0, 52, 64], head: [36, 0, 51, 12], body: [6, 0, 52, 72], attack: Some([62, 37, 77, 48]) },
    ),
    ("jump_kick", PixelBoxes { push: [12, 0, 50, 64], head: [19, 0, 33, 12], body: [4, 0, 48, 72], attack: Some([68, 27, 84, 43]) }),
    (
        "jump_kick_high",
        PixelBoxes { push: [12, 0, 50, 64], head: [21, 0, 36, 12], body: [2, 0, 52, 71], attack: Some([74, 4, 93, 16]) },
    ),
];

fn boxes(name: &str) -> PixelBoxes {
    boxes_named(&BOXES, name)
}

pub(super) fn build(rom: &[u8], poses: &Poses) -> Result<Region, String> {
    let base = table_address(TournamentFighter::Retsu);
    let mut region = new_slot(TournamentFighter::Retsu);
    let palette = rom_w(rom, ROM_TABLE + 0x30 + 2) & 0xff;
    let geom = |name: &str| catalogue_pose(poses, name, palette);

    // ROM headers kept as they are: the walk-in, stance, walks and win.
    for id in [0x00u8, 0x01, 0x02, 0x03, 0x0c] {
        keep_rom_header(&mut region, rom, ROM_TABLE, base, id);
    }

    // The held postures, as Ryu's are: a still header (no busy bit, no
    // stream), the pose and boxes of his ROM block, crouch and crouching
    // block. His ROM ones are timed CPU moves that stand him back up.
    let block_sound = rom_b(rom, ROM_TABLE + 4 * 0x30 + 0x10);
    let still_header = |region: &mut Region, id: u8, frame: u32, state: u8, sound: u8| {
        let r = rom_record(rom, frame);
        let p = rom_pose(rom, frame);
        let h = header(&r, p.top_on_ground(), state, id, [sound, 0, 0], 0);
        put_header(region, base, id, &h);
    };
    still_header(&mut region, 0x04, BLOCK_FRAME, 0x22, block_sound);
    for id in [0x05, 0x06, 0x07] {
        still_header(&mut region, id, CROUCH_FRAME, 0x14, 0);
    }
    still_header(&mut region, 0x08, CROUCH_BLOCK_FRAME, 0x24, block_sound);

    // His 1987 attacks: the header is the stream's first frame, the rest
    // of the stream stays in the ROM (it ends at the CPU follow-up,
    // which ends a player's move).
    let stance = rom_pose(rom, STANCE_FRAME);
    let rom_attack = |region: &mut Region, id: u8, stream: u32, state: u8| {
        let r = rom_record(rom, stream);
        let p = rom_pose(rom, stream);
        // Where the CPU's stream would put it from his stance.
        let top = stance.top_on_ground() + stance.half().1 - p.half().1 + r[6] as i8 as i32;
        let h = header(&r, top, state, id, [0, 0, 0], stream + 0x20);
        put_header(region, base, id, &h);
    };
    for (id, stream) in [(0x0d, JAB), (0x0e, JAB), (0x0f, LUNGE), (0x10, LUNGE), (0x14, MID_KICK), (0x15, MID_KICK), (0x16, HIGH_KICK)] {
        rom_attack(&mut region, id, stream, 0xc2);
    }
    rom_attack(&mut region, 0x18, SWEEP, 0xc2);

    // Crouching punch, every strength (catalogue: crouch 8, wind-up 4,
    // strike 12, wind-up 4, crouch 20).
    let crouch = rom_pose(rom, CROUCH_FRAME);
    let crouch_boxes = rom_boxes(rom, CROUCH_FRAME);
    let cp1 = geom("crouching_punch_1")?;
    let cp2 = geom("crouching_punch_2")?;
    let crouching_punch = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.hold(cp1, cp1.top_on_ground(), 4, boxes("crouching_punch_1").bytes(&cp1), 0x20, 0);
        s.call(routine::SOUND, 0xa1);
        s.hold(cp2, cp2.top_on_ground(), 12, boxes("crouching_punch_2").bytes(&cp2), 0x80, hit::CROUCHING_PUNCH);
        s.hold(cp1, cp1.top_on_ground(), 4, boxes("crouching_punch_1").bytes(&cp1), 0, 0);
        s.hold(crouch, crouch.top_on_ground(), 20, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let crouch_rec = still(crouch, 8, crouch_boxes);
    for id in [0x11u8, 0x12, 0x13, 0x1c, 0x1d, 0x1e] {
        let h = header(&crouch_rec.bytes(), crouch.top_on_ground(), 0xc4, id, [0, 0, 0], crouching_punch);
        put_header(&mut region, base, id, &h);
    }

    // Crouching light and medium kick (catalogue: crouch 6, kick 14,
    // crouch 14).
    let ck = geom("crouching_kick")?;
    let crouching_kick = {
        let mut s = Stream::new(&mut region, crouch, crouch.top_on_ground());
        let at = s.call(routine::SOUND, 0xa2);
        s.hold(ck, ck.top_on_ground(), 14, boxes("crouching_kick").bytes(&ck), 0xa0, hit::CROUCHING_KICK);
        s.hold(crouch, crouch.top_on_ground(), 14, crouch_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(crouch, 6, crouch_boxes).bytes(), crouch.top_on_ground(), 0xc4, 0x17, [0, 0, 0], crouching_kick);
    put_header(&mut region, base, 0x17, &h);

    // The Kiai Shot: a short-range blast from his palm that fades out in
    // front of him (the maintainer, 2026-11-08), not Ryu's and Ken's full-screen
    // Hadoken. Its numbers and why are at `kiai`.
    let wind_up = rom_pose(rom, WIND_UP_FRAME);
    let palm = rom_pose(rom, STRIKE_FRAME);
    let mut palm_boxes = rom_boxes(rom, STRIKE_FRAME);
    palm_boxes[12..16].fill(0); // the blast hits, not the palm
    let stance_boxes = rom_boxes(rom, STANCE_FRAME);
    let mut blast_frames = Vec::new();
    for name in kiai::FRAMES {
        blast_frames.push(geom(name)?);
    }
    let blast = kiai::blast(&mut region, rom, blast_frames.try_into().expect("six blast frames"))?;
    let kiai = {
        let mut s = Stream::new(&mut region, stance, stance.top_on_ground());
        let at = s.hold(wind_up, wind_up.top_on_ground(), kiai::WIND_UP, rom_boxes(rom, WIND_UP_FRAME), 0x20, 0);
        s.hold(palm, palm.top_on_ground(), 1, palm_boxes, 0, 0);
        s.call(blast, 0);
        s.hold(palm, palm.top_on_ground(), kiai::PALM_HELD, palm_boxes, 0, 0);
        s.hold(wind_up, wind_up.top_on_ground(), kiai::BACK, rom_boxes(rom, WIND_UP_FRAME), 0, 0);
        s.hold(stance, stance.top_on_ground(), kiai::SETTLE, stance_boxes, 0, 0);
        s.end();
        at
    };
    let h = header(&still(stance, kiai::STANCE, stance_boxes).bytes(), stance.top_on_ground(), 0xc2, 0x1a, [0, 0, 0], kiai);
    put_header(&mut region, base, 0x1a, &h);
    // On the Hadoken's command, a projectile that scores by its own hit
    // record: the Hadoken's slot as 1987 has it.
    set_special(&mut region, base, 0x1a, SpecialSlot::ryu(0x1a));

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
    let jkh = geom("jump_kick_high")?;
    let apex = jump_top_at_apexes(rom, ROM_TABLE, &JUMPS, air.jump_top);
    let (neutral, diagonal, back) = (apex[0], apex[1], apex[2]);
    // Neutral: a hang at the top, then down 2 and 4 a frame; diagonal:
    // down 3 and 4, 4 pixels a frame forward or back, as his diagonal
    // jumps fall.
    let s20 = air.attack(&mut region, neutral, jp, boxes("jump_punch").bytes(&jp), hit::JUMP_PUNCH, 0, [0, 2, 4], 0xa1)?;
    let s21 = air.attack(&mut region, diagonal, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, 4, [0, 3, 4], 0xa1)?;
    let s22 = air.attack(&mut region, back, jpd, boxes("jump_punch_down").bytes(&jpd), hit::JUMP_PUNCH, -4, [0, 3, 4], 0xa1)?;
    let s23 = air.attack(&mut region, neutral, jk, boxes("jump_kick").bytes(&jk), hit::JUMP_KICK, 0, [0, 2, 4], 0xa2)?;
    let s26 = air.attack(&mut region, neutral, jkh, boxes("jump_kick_high").bytes(&jkh), hit::JUMP_KICK, 0, [0, 2, 4], 0xa2)?;
    // His flying kick from a diagonal jump: the ROM pose, boxes and hit
    // (stream 0xccd6) struck from the top of the jump for its 8 frames
    // after 6 at the top, stepping down 3 as the ROM does, then his ROM
    // fall (7 a frame).
    let s24 = air.rom_strike(&mut region, diagonal, 6, None, 0xa6, FLYING_KICK_FRAME, 8, (3, 4), 7)?;
    let s25 = air.rom_strike(&mut region, back, 6, None, 0xa6, FLYING_KICK_FRAME, 8, (3, -4), 7)?;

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

/// The Kiai Shot's numbers (the maintainer, 2026-11-08: a short-range blast
/// that fades out in front of him, tuned from the research and his
/// character).
///
/// - **Startup 12** (stance 3, wind-up 8; the palm's first frame spawns
///   the blast, which is out and can hit from the move's 13th frame, for
///   16 frames). Slower than his jab (3) and about Ryu's Hadoken's
///   (spawned on frame 8, travelling), as a special should be: a
///   close-range answer, not a zoning tool.
/// - **Reach about 110 pixels** from his centre: the blast's centre goes
///   from 68 to 100 ahead of him while its box shrinks from 12 to 6 each
///   way as it fades, against his high kick's ~96 (`0xcbe6`'s box). Past
///   that it is gone, so he has to walk in where Ryu and Ken throw from
///   range.
/// - **Damage 14 of 48** on hit (29%), 4 of chip on a guard: above his
///   1987 normals' 8 to 12 (`0x466a8..`) and under the Hadoken's 20; no
///   slow motion (a poke, not a projectile knock-out). It scores as the
///   Hadoken (`0x50`).
/// - **Recovery 29** after the blast (palm 19, wind-up 6, stance 4):
///   shorter than the Hadoken's 56 because it has no range to hide
///   behind, still long enough that a whiffed or guarded blast at close
///   range can be punished. Nothing cuts it short, so its frames are
///   always its data: the blast meets a fighter, an attack box and
///   another projectile by the Hadoken's 1987 rules (`0x433ba`,
///   `0x43490`, `0x43476`: an attack box breaks it only outside 2P
///   versus on a stage whose `0x434d0` byte is 1), but each breaks it up
///   where it was with its own fading frames, and none touches Retsu's
///   hold, where the Hadoken's hit and attack-box handlers zero its
///   thrower's +0x33 and +0xe.
pub mod kiai {
    use super::*;

    /// Frames, in order: the stance, the wind-up, the palm held after
    /// the blast leaves it, the wind-up back, the stance.
    pub const STANCE: u8 = 3;
    pub const WIND_UP: u8 = 8;
    pub const PALM_HELD: u8 = 19;
    pub const BACK: u8 = 6;
    pub const SETTLE: u8 = 4;
    pub const DAMAGE: u8 = 14;
    pub const CHIP: u8 = 4;

    /// The Hadoken's projectile template (`0x186dc`), whose layout and
    /// collision flags the blast's template starts from, and its
    /// explosion (`0x186fc`), whose sound (06) the blast's break-up
    /// plays.
    const HADOKEN: u32 = 0x186dc;
    const EXPLOSION: u32 = 0x186fc;
    /// The Hadoken's hit and 2P chip entries, whose score and reactions
    /// the blast's keep.
    const HADOKEN_HIT: u32 = 0x4345e;
    const HADOKEN_CHIP: u32 = 0x43466;
    /// The blast's six approved frames (the maintainer, 2026-11-08), in his
    /// recipe as `kiai_blast_1..6`: two at full strength, four fading.
    pub const FRAMES: [&str; 6] = ["kiai_blast_1", "kiai_blast_2", "kiai_blast_3", "kiai_blast_4", "kiai_blast_5", "kiai_blast_6"];

    /// The blast: its damage entries, its hit record, its effect streams
    /// and templates, and the routine record that spawns it, drawn with
    /// `frames` (his catalogue's [`FRAMES`]). Each frame is one effect
    /// sprite: its pens fit one 32-pixel cell, which the bank holds as a
    /// 2x2 grid of 16-pixel tiles, the same codes a 32-pixel entry
    /// draws. Returns the spawn routine's address.
    pub(super) fn blast(region: &mut Region, rom: &[u8], frames: [PoseGeom; 6]) -> Result<u32, String> {
        if let Some(f) = frames.iter().find(|f| f.attr & 0x400 != 0 || f.rows != 1 || f.cols != 1) {
            return Err(format!("a blast frame ({:#06x}) is not one 32-pixel cell", f.code));
        }
        let palette = (frames[0].attr & 0xff) as u8;
        let code = |i: usize| frames[i].code;
        let entry = |from: u32, damage: u8| -> [u8; 8] {
            let mut e: [u8; 8] = std::array::from_fn(|i| rom_b(rom, from + i as u32));
            e[1] = damage;
            e
        };
        let hit_entry = region.put(&entry(HADOKEN_HIT, DAMAGE));
        let chip_entry = region.put(&entry(HADOKEN_CHIP, CHIP));
        // A template (0x20 bytes, from the Hadoken's): a 32-pixel entry
        // in his palette, its offsets (+4 y, +6 x), its first frame's
        // hold and step, its collision flags and first-frame sound, its
        // stream, and its handlers against a fighter, an attack box and
        // a projectile (+0x14, +0x18, +0x1c; 0 for none).
        #[allow(clippy::too_many_arguments)]
        let template = |first: u16, at: (i16, i16), hold: u8, dx: u8, flags: u8, sound: u8, stream: u32, handlers: [u32; 3]| -> [u8; 0x20] {
            let mut t: [u8; 0x20] = std::array::from_fn(|i| rom_b(rom, HADOKEN + i as u32));
            t[0..2].copy_from_slice(&first.to_be_bytes());
            t[2..4].copy_from_slice(&(0x0400 | palette as u16).to_be_bytes());
            t[4..6].copy_from_slice(&at.0.to_be_bytes());
            t[6..8].copy_from_slice(&at.1.to_be_bytes());
            t[9] = hold;
            t[0xb] = dx;
            t[0xe] = flags;
            t[0xf] = sound;
            t[0x10..0x14].copy_from_slice(&stream.to_be_bytes());
            for (i, h) in handlers.iter().enumerate() {
                t[0x14 + 4 * i..0x18 + 4 * i].copy_from_slice(&h.to_be_bytes());
            }
            t
        };
        // An effect stream, 8 bytes a frame (hold, palette, dy, dx, box
        // half height and width, tile), then gone (0xfd).
        let stream = |region: &mut Region, steps: &[(u8, u8, u8, usize)]| -> u32 {
            let at = region.here();
            for &(hold, dx, half, frame) in steps {
                region.put(&[hold, palette, 0, dx, half, half]);
                region.put(&code(frame).to_be_bytes());
            }
            region.end();
            at
        };
        // When something stops it the blast breaks up where it was: its
        // last three fading frames, standing still, hitting nothing,
        // with the explosion's sound. A transform (0x42eb4) centres the
        // new template on the old one's centre plus its offsets, so these
        // are 0: the break-up plays where the blast was.
        let impact_stream = stream(region, &[(2, 0, 0, 4), (3, 0, 0, 5)]);
        let impact = region.put(&template(code(3), (0, 0), 2, 0, 0, rom_b(rom, EXPLOSION + 0xf), impact_stream, [0; 3]));
        // Its handlers' records: against a fighter (kind, flags (bit 0:
        // cut the thrower's hold short; off), 0, 0, hit entry, chip
        // entry, impact template), an attack box and a projectile (kind,
        // 0, 0, 0, impact template).
        let hit = region.put(&[ROUTINE_EFFECT_HIT, 0, 0, 0]);
        region.put_l(hit_entry);
        region.put_l(chip_entry);
        region.put_l(impact);
        let vs_attack = region.put(&[ROUTINE_EFFECT_VS_ATTACK, 0, 0, 0]);
        region.put_l(impact);
        let vs_projectile = region.put(&[ROUTINE_EFFECT_VS_PROJECTILE, 0, 0, 0]);
        region.put_l(impact);
        // The blast (the recipe's "kiai blast": 2 frames each and the
        // last 3): out at full strength, alternating its two full frames
        // at 4 pixels a frame, then breaking up and fading as it slows
        // and its box shrinks from 12 to 6.
        let flight = stream(region, &[(2, 4, 12, 1), (2, 4, 12, 0), (2, 2, 10, 2), (2, 1, 8, 3), (2, 1, 7, 4), (3, 0, 6, 5)]);
        // Out at his palm: the art sits at its cell's top-left, so the
        // cell goes 4 pixels further ahead and 5 lower than the palm
        // point (centre 52 ahead of his grid's centre, 27 up) to put the
        // drawing there. The Hadoken's collision flags and launch sound.
        let flags = rom_b(rom, HADOKEN + 0xe);
        let sound = rom_b(rom, HADOKEN + 0xf);
        let template = region.put(&template(code(0), (-27, 52), 2, 4, flags, sound, flight, [hit, vs_attack, vs_projectile]));
        let spawn = region.put(&[ROUTINE_PROJECTILE, 7, 0, 0]);
        region.put_l(template);
        Ok(spawn)
    }
}
