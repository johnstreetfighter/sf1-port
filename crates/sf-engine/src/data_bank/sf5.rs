//! Native SF5 action streams composed from the existing 1987 artwork.
use super::*;
use crate::era::EraFamily;
use crate::era_fight::sf5::{
    COUNTER_STRIKE, CRITICAL_ART, EX_FORWARD, EX_KICK, EX_LOW_SHOT, EX_RISE, REVERSAL, SHIFT,
    SHIFT_BREAK, SKILL_ONE, SKILL_TWO, TRIGGER, TRIGGER_ATTACK, TRIGGER_FORWARD, UPPERCUT,
};
use TournamentFighter::{Birdie, Ken, Ryu, Sagat};

type Pose = (PoseGeom, [u8; 16]);

/// The catalogue that carries Kage's own drawings in the Kage playtest
/// (BC8, #34), given to [`DataBank::build`] beside the fighters'.
pub const KAGE_CATALOGUE: &str = "kage";

/// Kage's own drawings in his SF5 moves (BC8, #34): the catalogue pose's
/// name, the drawing, and the 1987 frame it stands in for. The playtest
/// lays each drawing on a grid with the same centre as that frame's, so
/// the frame's boxes, steps and placement stay as they are; only the
/// drawing changes. A pose the catalogue lacks keeps the 1987 frame.
pub const KAGE_ART: [(&str, &str, ArtFrame); 24] = {
    use ArtFrame::{Record, Strike, ThrowGrab};
    [
        ("senha-1@gather", "senha-1", Record(GATHER)),
        ("senha-2@punch", "senha-2", Strike(0x10)),
        ("ashura-senku@glide", "ashura-senku", Record(GLIDE)),
        ("kurekijin-1@glide", "kurekijin-1", Record(GLIDE)),
        ("kurekijin-2@kick", "kurekijin-2", Strike(0x16)),
        ("kurekijin-3@glide", "kurekijin-3", Record(GLIDE)),
        ("sekieiken-1@land", "sekieiken-1", Record(SEKIEIKEN[6])),
        ("sekieiken-2@rise", "sekieiken-2", Record(SEKIEIKEN[0])),
        ("sekieiken-3@windup", "sekieiken-3", Record(SEKIEIKEN[4])),
        ("sekieiken-3@strike", "sekieiken-3", Record(SEKIEIKEN[5])),
        ("sekieiken-4@land", "sekieiken-4", Record(SEKIEIKEN[6])),
        ("misogi-1@gather", "misogi-1", Record(GATHER)),
        ("misogi-2@land", "misogi-2", Record(MISOGI[3])),
        ("misogi-3@land", "misogi-3", Record(MISOGI[3])),
        ("ryusokyaku-1@lift", "ryusokyaku-1", Record(super::sf4::KNEE_LIFT)),
        ("ryusokyaku-1@raise", "ryusokyaku-1", Record(super::sf4::LEG_RAISE)),
        ("ryusokyaku-2@drop", "ryusokyaku-2", Record(super::sf4::LEG_DROP)),
        ("ryusokyaku-2@land", "ryusokyaku-2", Record(super::sf4::LAND)),
        // Kage II's Raging Demon: its grab and finish (the glide is
        // ashura-senku@glide above).
        ("sgs-grab@grab", "sgs-grab", ThrowGrab),
        ("sgs-finish@victory", "sgs-finish", Record(super::evil_ryu_art::VICTORY)),
        ("zugaihasatsu-1@windup", "zugaihasatsu-1", Record(super::evil_ryu_art::COLLARBONE[0])),
        ("zugaihasatsu-2@strike", "zugaihasatsu-2", Record(super::evil_ryu_art::COLLARBONE[1])),
        ("tenmakujinkyaku-1@chamber", "tenmakujinkyaku-1", Record(TENMA_CHAMBER)),
        ("tenmakujinkyaku-2@dive", "tenmakujinkyaku-2", Record(super::sf4::LEG_DROP)),
    ]
};

const GATHER: u32 = 0x1362;
/// Ryu's 1987 forward-jump kick: its chamber, and its landing (the last
/// airborne frame, the landing call and the landing frames, through the
/// stream's end). Its strike is [`super::sf4::LEG_DROP`].
const TENMA_CHAMBER: u32 = 0x19f2;
const JUMP_KICK_LANDING: std::ops::Range<u32> = 0x1a52..0x1aba;
/// The private Sf5 header slot whose stream is the Tenmakujinkyaku's.
pub(super) const KAGE_TENMAKUJINKYAKU_HEADER: u8 = 0x25;
const GLIDE: u32 = 0x0e20;
/// Sekieiken's rise, tuck, flip, uncurl, wind-up, strike and landing.
const SEKIEIKEN: [u32; 7] = [0x078c, 0x07cc, 0x07ec, 0x080c, 0x166c, 0x168c, 0x0858];
/// Misogi's rise, chamber, strike and landing.
const MISOGI: [u32; 4] = [0x1220, 0x166c, 0x168c, 0x0858];

/// The active frame of Ryu's table move `id`.
pub(super) fn strike_geom(rom: &[u8], id: u8) -> PoseGeom {
    strike_pose(rom, Ryu.move_table() + u32::from(id) * MOVE_HEADER_SIZE).0
}

const KAGE_SENHA: u8 = SKILL_ONE;
pub(crate) const KAGE_ASHURA_FORWARD: u8 = TRIGGER_FORWARD;
pub(crate) const KAGE_ASHURA_BACK: u8 = TRIGGER_ATTACK;
pub(crate) const KAGE_ASHURA_AIR_FORWARD: u8 = COUNTER_STRIKE;
pub(crate) const KAGE_ASHURA_AIR_BACK: u8 = EX_LOW_SHOT;
pub(crate) const KAGE_HADOKEN: u8 = 0x1a;
pub(crate) const KAGE_KUREKIJIN: u8 = 0x1b;
pub(crate) const KAGE_MISOGI: u8 = 0x1d;
pub(crate) const KAGE_SEKIEIKEN: u8 = 0x1e;
pub(crate) const KAGE_SHAKUNETSU: u8 = SF2_SPECIAL_SLOT;
pub(crate) const KAGE_RYUSOKYAKU: u8 = SKILL_TWO;

// Keep the private streams off Ryu's normal SF5 headers. The move IDs
// written into those streams still use the native attack slots.
pub(super) fn kage_header_slot(slot: u8, airborne: bool) -> Option<u8> {
    Some(match slot {
        KAGE_SENHA => 0x30,
        KAGE_ASHURA_FORWARD => 0x31,
        KAGE_ASHURA_BACK => 0x32,
        KAGE_ASHURA_AIR_FORWARD => 0x33,
        KAGE_ASHURA_AIR_BACK => 0x34,
        KAGE_HADOKEN => 0x35,
        EX_FORWARD => 0x36,
        KAGE_SHAKUNETSU => 0x37,
        KAGE_RYUSOKYAKU => 0x38,
        CRITICAL_ART => 0x39,
        KAGE_KUREKIJIN => 0x3a,
        EX_KICK => 0x3b,
        0x19 => 0x3c,
        KAGE_SEKIEIKEN => 0x3d,
        KAGE_MISOGI if airborne => 0x3f,
        KAGE_MISOGI => 0x3e,
        crate::era_fight::ZUGAIHASATSU => 0x23,
        _ => return None,
    })
}

/// `catalogue` is the fighter's approved art, where he plays a 1987 player
/// table: Birdie's EX Hanging Chain shows his chain poses from it (ES12).
pub(super) fn build(
    rom: &[u8],
    region: &mut Region,
    fighter: TournamentFighter,
    catalogue: Option<&Catalogue>,
) -> Result<(), String> {
    if !matches!(fighter, Ryu | Ken | Birdie | Sagat) || rom.len() < 0x48000 {
        return Ok(());
    }
    let table = fighter.move_table();
    let stance = header_pose(rom, table + MOVE_HEADER_SIZE);
    let (chamber, punch, kick) = match fighter {
        Birdie => (
            frame(rom, 0x1151c),
            frame(rom, 0x11562),
            frame(rom, 0x114b2),
        ),
        Sagat => (
            frame(rom, 0x144da),
            frame(rom, 0x13f36),
            frame(rom, 0x13fc6),
        ),
        _ => (
            header_pose(rom, table + 5 * MOVE_HEADER_SIZE),
            strike_pose(rom, table + 0x10 * MOVE_HEADER_SIZE),
            strike_pose(rom, table + 0x16 * MOVE_HEADER_SIZE),
        ),
    };
    let standard_hit = hit(rom, region, 0x45c88, 5);
    let knockdown = hit(rom, region, 0x45f52, 6);

    write_wait(region, TRIGGER, chamber, stance, 5, 0);
    let backstep = if fighter.is_shoto() {
        header_pose(rom, table + 3 * MOVE_HEADER_SIZE)
    } else {
        chamber
    };
    write_wait(region, SHIFT, backstep, stance, 8, -5);
    write_strike(region, REVERSAL, chamber, punch, stance, 2, knockdown);
    write_strike(region, SHIFT_BREAK, chamber, kick, stance, 5, knockdown);

    match fighter {
        Ryu => {
            write_wait(region, SKILL_ONE, chamber, stance, 12, 0);
            write_strike(region, SKILL_TWO, chamber, punch, stance, 5, standard_hit);
            write_wait(region, TRIGGER_ATTACK, chamber, stance, 12, 0);
            write_strike(region, COUNTER_STRIKE, chamber, punch, stance, 3, knockdown);
        }
        Ken => {
            write_strike(region, SKILL_ONE, stance, kick, stance, 6, standard_hit);
            write_strike(region, SKILL_TWO, chamber, kick, stance, 3, knockdown);
            alias(region, TRIGGER_ATTACK, ALPHA_SUPER_SECOND_SLOT);
        }
        Birdie => {
            // Without his eating pose (art not loaded), Break Time keeps its stand-in.
            match catalogue.filter(|catalogue| catalogue.pose("break_eat").is_some()) {
                Some(catalogue) => write_break_time(rom, region, catalogue, chamber, stance)?,
                None => write_wait(region, SKILL_ONE, chamber, stance, 23, 0),
            }
            write_strike(region, SKILL_TWO, chamber, punch, stance, 1, standard_hit);
            write_strike(region, TRIGGER_ATTACK, chamber, punch, stance, 4, knockdown);
            alias(region, TRIGGER_FORWARD, 0x2c);
        }
        Sagat => {
            write_wait(region, SKILL_ONE, chamber, stance, 20, 0);
            write_wait(region, SKILL_TWO, chamber, stance, 20, 0);
            write_strike(region, TRIGGER_ATTACK, chamber, kick, stance, 3, knockdown);
            alias(region, TRIGGER_FORWARD, ALPHA_SUPER_THIRD_SLOT);
            alias(region, COUNTER_STRIKE, ALPHA_SUPER_SECOND_SLOT);
        }
        _ => unreachable!(),
    }

    if fighter.is_shoto() {
        for (slot, base) in [(EX_FORWARD, 0x1a), (EX_RISE, 0x19), (EX_KICK, 0x1b)] {
            let mut move_header = rom_header(rom, table + u32::from(base as u8) * MOVE_HEADER_SIZE);
            move_header[0xa] = slot;
            put_era_header(region, EraFamily::Sf5, slot, &move_header);
        }
    } else {
        alias(region, EX_FORWARD, 0x1a);
        if fighter == Birdie {
            match catalogue {
                Some(catalogue) => write_hanging_chain(rom, region, catalogue, stance, knockdown)?,
                None => write_strike(region, EX_KICK, chamber, punch, stance, 2, knockdown),
            }
        } else {
            alias(region, UPPERCUT, SF2_SPECIAL_SLOT);
            alias(region, EX_RISE, SF2_SPECIAL_SLOT);
            alias(region, EX_KICK, 0x19);
            alias(region, EX_LOW_SHOT, 0x1b);
        }
    }

    let critical = if fighter == Ken {
        ALPHA_SUPER_THIRD_SLOT
    } else {
        SF2_SUPER_SLOT
    };
    alias(region, CRITICAL_ART, critical);
    if fighter == Ryu {
        let kage = catalogue.filter(|c| c.fighter == KAGE_CATALOGUE);
        write_kage(rom, region, stance, punch, kage);
    }
    Ok(())
}

/// EX Hanging Chain: the chain whirled overhead, then swung up and forward
/// (ES12, #17). It strikes with `chain_rise`'s own boxes (#278): the attack
/// runs along the drawn chain, up and forward from his raised fists, so it
/// meets a jump and passes over a crouch.
fn write_hanging_chain(
    rom: &[u8],
    region: &mut Region,
    catalogue: &Catalogue,
    stance: Pose,
    knockdown: u32,
) -> Result<(), String> {
    use super::alpha_england::{birdie_art_pose, CHAIN_WINDUP_FRAME};
    let windup = birdie_art_pose(rom, catalogue, "chain_windup", CHAIN_WINDUP_FRAME)?;
    let palette = rom_w(rom, TournamentFighter::Birdie.move_table() + MOVE_HEADER_SIZE + 2) & 0x3ff;
    let rise = catalogue_pose(catalogue, "chain_rise", palette)?;
    let boxes = boxes_named(&super::birdie::BOXES, "chain_rise").bytes(&rise);
    write_strike_with_boxes(region, EX_KICK, windup, (rise, boxes), stance, 2, knockdown);
    Ok(())
}

/// Birdie's Break Time (V-Skill I) with his approved art (ES12, #17): he
/// holds a snack up by his chin (his headbutt wind-up), bites (`break_eat`,
/// his fist at his mouth) and lowers it. The snack is a move effect in its
/// own colours, so [`ROUTINE_BREAK_TIME`] plays the eating stream only where
/// move effects draw; elsewhere the plain stream, his wind-up held as
/// before. Both last as long as the stand-in did and keep its boxes where
/// they were about him; the move opens on his stance.
fn write_break_time(
    rom: &[u8],
    region: &mut Region,
    catalogue: &Catalogue,
    chamber: Pose,
    stance: Pose,
) -> Result<(), String> {
    use super::alpha_england::{birdie_art_pose, CHAIN_WINDUP_FRAME};
    let (hold, hold_boxes) = birdie_art_pose(rom, catalogue, "headbutt_windup", CHAIN_WINDUP_FRAME)?;
    let (eat, eat_boxes) = birdie_art_pose(rom, catalogue, "break_eat", CHAIN_WINDUP_FRAME)?;
    let first_boxes = rebase_boxes(chamber.1, &chamber.0, &stance.0);

    let plain = region.here();
    let mut s = Stream::new(region, stance.0, stance.0.top_on_ground());
    s.travel(chamber.0, chamber.0.top_on_ground(), 23, (0, 0), chamber.1, 0, 0);
    s.hold(stance.0, stance.0.top_on_ground(), 7, stance.1, 0, 0);
    s.end();

    // The peel or the can goes down as he lowers his hand (#279; our
    // timing: SFV's own V-Skill lasts longer than this stand-in's).
    let drop = region.put(&[ROUTINE_BREAK_DROP, 0, 0, 0]);
    let eating = region.here();
    let mut s = Stream::new(region, stance.0, stance.0.top_on_ground());
    s.hold(hold, hold.top_on_ground(), BREAK_HOLD_FRAMES, hold_boxes, 0, 0);
    s.hold(eat, eat.top_on_ground(), 23 - 2 * BREAK_HOLD_FRAMES, eat_boxes, 0, 0);
    s.call(drop, 0);
    s.hold(hold, hold.top_on_ground(), BREAK_HOLD_FRAMES, hold_boxes, 0, 0);
    s.hold(stance.0, stance.0.top_on_ground(), 7, stance.1, 0, 0);
    s.end();

    let select = region.put(&[ROUTINE_BREAK_TIME, 0, 0, 0]);
    region.put_l(plain);
    region.put_l(eating);
    let stream = region.call(select, 0);
    bind(region, SKILL_ONE, still(stance.0, 2, first_boxes), stream);
    Ok(())
}

/// Break Time shows the snack held by his chin this long before and after the bite.
const BREAK_HOLD_FRAMES: u8 = 6;

fn put_kage_header(region: &mut Region, slot: u8, mut move_header: [u8; 0x30]) {
    move_header[0xa] = slot;
    put_era_header(
        region,
        EraFamily::Sf5,
        kage_header_slot(slot, false).expect("Kage move has a private header slot"),
        &move_header,
    );
}

fn bind_kage(region: &mut Region, slot: u8, first: Rec, stream: u32, airborne: bool) {
    put_era_header(
        region,
        EraFamily::Sf5,
        kage_header_slot(slot, airborne).expect("Kage move has a private header slot"),
        &header(
            &first.bytes(),
            first.pose.top_on_ground(),
            if airborne { 0xc1 } else { 0xc2 },
            slot,
            [0; 3],
            stream,
        ),
    );
}

fn write_kage(
    rom: &[u8],
    region: &mut Region,
    stance: Pose,
    punch: Pose,
    kage: Option<&Catalogue>,
) {
    let art = |name: &str, pose: Pose| drawn_pose(kage, name, pose);
    let gather = frame(rom, GATHER);
    let glide = frame(rom, GLIDE);
    let mut senha_punch = punch;
    senha_punch.1[12..16].copy_from_slice(&[4, 27, 31, 28]);
    let senha = (art("senha-1@gather", gather), art("senha-2@punch", senha_punch));
    write_senha(rom, region, senha.0, senha.1, stance);
    write_ashura(region, gather, art("ashura-senku@glide", glide), stance);
    write_sekieiken(rom, region, stance, &art);
    write_misogi(rom, region, art("misogi-1@gather", gather), stance, &art);
    write_short_hadoken(rom, region, gather, stance);
    let kurekijin = [art("kurekijin-1@glide", glide), art("kurekijin-3@glide", glide)];
    write_kurekijin(rom, region, kurekijin, stance, &art);
    put_kage_header(region, 0x19, rom_header(rom, Ryu.move_table() + 0x19 * MOVE_HEADER_SIZE));

    let source = bank_header_offset(SF2_SPECIAL_SLOT) as usize;
    let shaku = region.bytes[source..source + 0x30].try_into().unwrap();
    put_kage_header(region, KAGE_SHAKUNETSU, shaku);
    let copied: &[(u8, u8)] = if kage.is_some() {
        // His own drawings: a Ryusokyaku of his own, the SF4 kit's otherwise.
        let (stream, first) = super::sf4::write_ryusokyaku(rom, region, &art);
        bind_kage(region, KAGE_RYUSOKYAKU, first, stream, false);
        &[(CRITICAL_ART, 0x2b)]
    } else {
        &[
            (KAGE_RYUSOKYAKU, crate::era_fight::sf4::RYUSOKYAKU),
            (CRITICAL_ART, 0x2b),
        ]
    };
    for &(slot, source) in copied {
        let pointer = era_header_offset(EraFamily::Sf4, source).unwrap() as usize;
        let address = u32::from_be_bytes(region.bytes[pointer..pointer + 4].try_into().unwrap());
        if let Some(source) = address.checked_sub(region.base) {
            let source = source as usize;
            let copied = region.bytes[source..source + 0x30].try_into().unwrap();
            put_kage_header(region, slot, copied);
        }
    }
    write_zugaihasatsu(rom, region, stance, &art);
    write_tenmakujinkyaku(rom, region, &art);
}

/// Kage's Tenmakujinkyaku (BC8, #34): a forward jump, then down + MK, a
/// dive kick in place of his forward-jump kick. FAT's SFV frame data
/// (`sfv.json`) gives 16 frames of startup (the first active one included)
/// and damage 60, which rounds to 3 points of the 1987 hit entry the jump kick's reactions match. From
/// the top of the jump it keeps the 1987 kick's 72-pixel fall: 15 frames
/// chambered, drifting down 2 and forward 2 a frame, then a dive 6 down and
/// 4 forward a frame, active to the ground, and the kick's own landing.
/// Its height window and dive angle are not published; these are ours.
fn write_tenmakujinkyaku(rom: &[u8], region: &mut Region, art: &dyn Fn(&str, Pose) -> Pose) {
    const CHAMBER_FRAMES: u8 = 15;
    const DIVE_FRAMES: u8 = 7;
    let chamber = art("tenmakujinkyaku-1@chamber", frame(rom, TENMA_CHAMBER));
    let dive = art("tenmakujinkyaku-2@dive", frame(rom, super::sf4::LEG_DROP));
    let entry = hit(rom, region, 0x45c88, 3);
    let stream = region.here();
    let mut s = Stream::new(region, chamber.0, chamber.0.top_on_ground());
    s.strike(chamber.0, CHAMBER_FRAMES, (2, 2), chamber.1, 0, 0);
    s.strike(dive.0, DIVE_FRAMES, (6, 4), dive.1, 0x80, entry);
    let landing: Vec<u8> = JUMP_KICK_LANDING.map(|at| rom_b(rom, at)).collect();
    region.put(&landing);
    let first = still(chamber.0, 1, chamber.1);
    put_era_header(
        region,
        EraFamily::Sf5,
        KAGE_TENMAKUJINKYAKU_HEADER,
        &header(&first.bytes(), chamber.0.top_on_ground(), 0xc1, KAGE_TENMAKUJINKYAKU_HEADER, [0; 3], stream),
    );
}

/// Kage's forward + MP Zugaihasatsu (BC8, #34): an overhead, timed by FAT's
/// SFV frame data (`D4RKONION/fatsfvframedatajson`, `sfv.json`): 22 frames
/// of startup (the first active one included), 3 active, 22 recovery.
/// Damage 70 rounds to the 1987 hit entry's 3 points. It plays on the
/// Alpha Collarbone Breaker's 1987 frames, drawn as his Zugaihasatsu.
fn write_zugaihasatsu(rom: &[u8], region: &mut Region, stance: Pose, art: &dyn Fn(&str, Pose) -> Pose) {
    const WINDUP_FRAMES: u8 = 11;
    const STARTUP: u8 = 22;
    const ACTIVE: u8 = 3;
    const RECOVERY: u8 = 22;
    const STANCE_FRAMES: u8 = 9;
    let [windup, strike, retract] = super::evil_ryu_art::COLLARBONE;
    let mut strike = frame(rom, strike);
    strike.1[12..16].copy_from_slice(&[2, 24, 21, 30]);
    let (ready, active) = (art("zugaihasatsu-1@windup", frame(rom, windup)), art("zugaihasatsu-2@strike", strike));
    let retract = frame(rom, retract);
    let entry = hit(rom, region, 0x45c88, 3);
    let (origin, shift) = ground_origin_record(region, ready.0, active.0);
    let stream = region.here();
    let mut s = Stream::new(region, ready.0, ready.0.top_on_ground());
    s.travel(ready.0, ready.0.top_on_ground(), STARTUP - 1 - WINDUP_FRAMES, (0, 2), ready.1, 0, 0);
    s.change_origin(origin, shift);
    s.call(routine::SOUND, 0xa2);
    s.hold(active.0, active.0.top_on_ground(), ACTIVE, active.1, 0x80, entry);
    s.hold(retract.0, retract.0.top_on_ground(), RECOVERY - STANCE_FRAMES, retract.1, 0, 0);
    s.hold(stance.0, stance.0.top_on_ground(), STANCE_FRAMES, stance.1, 0, 0);
    s.end();
    bind_kage(region, crate::era_fight::ZUGAIHASATSU, still(ready.0, WINDUP_FRAMES, ready.1), stream, false);
}

fn write_senha(rom: &[u8], region: &mut Region, gather: Pose, punch: Pose, stance: Pose) {
    let (origin, dy) = ground_origin_record(region, gather.0, punch.0);
    let branches = [(6, 3), (8, 5), (7, 6), (9, 9)].map(|(damage, step)| {
        let entry = hit(rom, region, 0x45c88, damage);
        let stream = region.here();
        let mut animation = Stream::new(region, gather.0, gather.0.top_on_ground());
        animation.change_origin(origin, dy);
        animation.call(routine::SOUND, 0xa2);
        animation.strike(punch.0, 3, (0, step), punch.1, 0x80, entry);
        animation.hold(stance.0, stance.0.top_on_ground(), 20, stance.1, 0, 0);
        animation.end();
        stream
    });
    let select = region.put(&[ROUTINE_KAGE_SENHA, 0, 0, 0]);
    for stream in branches {
        region.put_l(stream);
    }
    let stream = region.here();
    let mut windup = Stream::new(region, gather.0, gather.0.top_on_ground());
    windup.travel(gather.0, gather.0.top_on_ground(), 8, (0, 2), gather.1, 0, 0);
    windup.call(select, 0);
    bind_kage(region, KAGE_SENHA, still(gather.0, 8, gather.1), stream, false);
}

fn write_ashura(region: &mut Region, gather: Pose, glide: Pose, stance: Pose) {
    let land = region.put(&[ROUTINE_AIR_THROW_LAND, 0]);
    for (slot, airborne, step) in [
        (KAGE_ASHURA_FORWARD, false, 14),
        (KAGE_ASHURA_BACK, false, -10),
        (KAGE_ASHURA_AIR_FORWARD, true, 14),
        (KAGE_ASHURA_AIR_BACK, true, -10),
    ] {
        let stream = region.here();
        let mut animation = Stream::new(region, gather.0, gather.0.top_on_ground());
        animation.call(routine::SOUND, 0xa2);
        animation.travel(glide.0, glide.0.top_on_ground(), 8, (0, step), glide.1, 0x08, 0);
        if airborne {
            animation.hold(glide.0, glide.0.top_on_ground(), 4, glide.1, 0, 0);
            animation.call(land, 0);
        }
        animation.hold(stance.0, stance.0.top_on_ground(), 13, stance.1, 0, 0);
        animation.end();
        bind_kage(region, slot, still(gather.0, 3, gather.1), stream, airborne);
    }
}

fn write_sekieiken(
    rom: &[u8],
    region: &mut Region,
    stance: Pose,
    art: &dyn Fn(&str, Pose) -> Pose,
) {
    // The forward-jump stream already has Ryu's complete somersault.
    let [rise, tuck, flip, uncurl, windup, mut strike, land] = SEKIEIKEN.map(|at| frame(rom, at));
    strike.1[12..16].copy_from_slice(&[0xf4, 18, 32, 22]);
    let (crouch, rise, windup, strike, land) = (
        art("sekieiken-1@land", land),
        art("sekieiken-2@rise", rise),
        art("sekieiken-3@windup", windup),
        art("sekieiken-3@strike", strike),
        art("sekieiken-4@land", land),
    );
    let entry = hit(rom, region, 0x45c88, 7);
    let stream = region.here();
    let mut animation = Stream::new(region, crouch.0, crouch.0.top_on_ground());
    animation.call(routine::RISING, 0);
    animation.travel(rise.0, rise.0.top_on_ground(), 4, (-7, 2), rise.1, 0, 0);
    animation.travel(tuck.0, tuck.0.top_on_ground() - 28, 4, (-5, 3), tuck.1, 0, 0);
    animation.hold(flip.0, flip.0.top_on_ground() - 48, 5, flip.1, 0, 0);
    animation.travel(uncurl.0, uncurl.0.top_on_ground() - 48, 4, (5, 4), uncurl.1, 0, 0);
    animation.travel(windup.0, windup.0.top_on_ground() - 28, 4, (3, 4), windup.1, 0, 0);
    animation.call(routine::SOUND, 0xa2);
    animation.strike(strike.0, 4, (4, 3), strike.1, 0x80, entry);
    animation.call(routine::TOUCHDOWN, 0);
    animation.hold(land.0, land.0.top_on_ground(), 8, land.1, 0, 0);
    animation.hold(stance.0, stance.0.top_on_ground(), 14, stance.1, 0, 0);
    animation.end();
    bind_kage(region, KAGE_SEKIEIKEN, still(crouch.0, 6, crouch.1), stream, false);
}

fn write_misogi(
    rom: &[u8],
    region: &mut Region,
    gather: Pose,
    stance: Pose,
    art: &dyn Fn(&str, Pose) -> Pose,
) {
    let [rise, chamber, mut strike, mut land] = MISOGI.map(|at| frame(rom, at));
    strike.1[12..16].copy_from_slice(&[0xe9, 18, 39, 27]);
    land.1[12..16].copy_from_slice(&[0xf2, 22, 22, 29]);
    let (hit_land, finish) = (art("misogi-2@land", land), art("misogi-3@land", land));
    let entry = hit(rom, region, 0x45f52, 11);
    let align = region.put(&[ROUTINE_KAGE_MISOGI_ALIGN, 71, 0, 106]);
    // Use the existing impact burst at the strike point even on guard or whiff.
    let mut effect: [u8; 0x20] = std::array::from_fn(|byte| rom_b(rom, 0x186fc + byte as u32));
    effect[3] = 14;
    let effect = region.put(&effect);
    let burst = region.put(&[ROUTINE_PROJECTILE, 0, 0, 0]);
    region.put_l(effect);

    let apex = chamber.0.top_on_ground() - 71;
    let dive = region.here();
    let mut animation = Stream::new(region, chamber.0, apex);
    animation.call(align, 0);
    animation.travel(chamber.0, apex, 6, (5, 0), chamber.1, 0, 0);
    animation.call(routine::SOUND, 0xa2);
    animation.strike(strike.0, 5, (7, 1), strike.1, 0x80, entry);
    animation.call(routine::TOUCHDOWN, 0);
    animation.travel(
        hit_land.0,
        hit_land.0.top_on_ground(),
        2,
        (0, 0),
        hit_land.1,
        0x80,
        entry,
    );
    animation.call(burst, 0);
    animation.hold(finish.0, finish.0.top_on_ground(), 10, finish.1, 0, 0);
    animation.hold(stance.0, stance.0.top_on_ground(), 19, stance.1, 0, 0);
    animation.end();

    let stream = region.here();
    let mut animation = Stream::new(region, gather.0, gather.0.top_on_ground());
    animation.call(routine::RISING, 0);
    animation.travel(rise.0, rise.0.top_on_ground(), 8, (-8, 0), rise.1, 0, 0);
    animation.travel(chamber.0, chamber.0.top_on_ground() - 64, 7, (-1, 0), chamber.1, 0, 0);
    region.put(&[0xfe, 0]);
    region.put_l(dive);
    bind_kage(region, KAGE_MISOGI, still(gather.0, 8, gather.1), stream, false);

    // A confirmed airborne Shoryuken has already lifted both fighters.
    // Keep Kage's starting height and reach the shared dive during the juggle.
    let air_stream = region.here();
    let mut animation = Stream::new(region, chamber.0, chamber.0.top_on_ground());
    animation.travel(chamber.0, chamber.0.top_on_ground(), 9, (-6, 0), chamber.1, 0, 0);
    region.put(&[0xfe, 0]);
    region.put_l(dive);
    bind_kage(region, KAGE_MISOGI, still(chamber.0, 3, chamber.1), air_stream, true);
}

fn write_short_hadoken(rom: &[u8], region: &mut Region, gather: Pose, stance: Pose) {
    const HADOKEN: u32 = 0x186dc;
    let source = rom_l(rom, HADOKEN + 0x10);
    let flight = region.here();
    for at in [source, source + 8] {
        let mut frame: [u8; 8] = std::array::from_fn(|byte| rom_b(rom, at + byte as u32));
        frame[0] = 2;
        frame[3] = 1;
        region.put(&frame);
    }
    region.end();
    let mut effect: [u8; 0x20] = std::array::from_fn(|byte| rom_b(rom, HADOKEN + byte as u32));
    effect[9] = 3;
    effect[0xb] = 1;
    effect[0x10..0x14].copy_from_slice(&flight.to_be_bytes());
    let effect = region.put(&effect);
    let spawn = region.put(&[ROUTINE_PROJECTILE, 7, 0, 0]);
    region.put_l(effect);

    let wind = frame(rom, 0x1382);
    let palm = frame(rom, 0x13a8);
    let stream = region.here();
    let mut animation = Stream::new(region, gather.0, gather.0.top_on_ground());
    animation.hold(wind.0, wind.0.top_on_ground(), 6, wind.1, 0, 0);
    animation.call(spawn, 0);
    animation.hold(palm.0, palm.0.top_on_ground(), 18, palm.1, 0, 0);
    animation.hold(stance.0, stance.0.top_on_ground(), 10, stance.1, 0, 0);
    animation.end();
    let first = still(gather.0, 7, gather.1);
    bind_kage(region, KAGE_HADOKEN, first, stream, false);
    bind_kage(region, EX_FORWARD, first, stream, false);
}

fn write_kurekijin(
    rom: &[u8],
    region: &mut Region,
    [chamber, follow]: [Pose; 2],
    stance: Pose,
    art: &dyn Fn(&str, Pose) -> Pose,
) {
    let mut kick = strike_pose(rom, Ryu.move_table() + 0x16 * MOVE_HEADER_SIZE);
    kick.1[12..16].copy_from_slice(&[4, 31, 24, 30]);
    let kick = art("kurekijin-2@kick", kick);
    let (origin, dy) = ground_origin_record(region, chamber.0, kick.0);
    let entry = hit(rom, region, 0x45c88, 7);
    let knockdown = hit(rom, region, 0x45f52, 8);
    for (slot, startup, step, reaction) in [
        (KAGE_KUREKIJIN, 10, 7, entry),
        (EX_KICK, 6, 9, knockdown),
    ] {
        let stream = region.here();
        let mut animation = Stream::new(region, chamber.0, chamber.0.top_on_ground());
        animation.travel(chamber.0, chamber.0.top_on_ground(), 4, (0, 3), chamber.1, 0, 0);
        animation.change_origin(origin, dy);
        animation.call(routine::SOUND, 0xa2);
        animation.strike(kick.0, 4, (0, step), kick.1, 0x80, reaction);
        animation.hold(follow.0, follow.0.top_on_ground(), 6, follow.1, 0, 0);
        animation.hold(stance.0, stance.0.top_on_ground(), 14, stance.1, 0, 0);
        animation.end();
        bind_kage(region, slot, still(chamber.0, startup, chamber.1), stream, false);
    }
}

fn alias(region: &mut Region, slot: u8, source: u8) {
    alias_era_header(region, EraFamily::Sf5, slot, source);
}

fn frame(rom: &[u8], address: u32) -> Pose {
    (rom_pose(rom, address), rom_boxes(rom, address))
}

fn rom_header(rom: &[u8], address: u32) -> [u8; 0x30] {
    std::array::from_fn(|byte| rom_b(rom, address + byte as u32))
}

fn strike_pose(rom: &[u8], address: u32) -> Pose {
    let mut stream = rom_l(rom, address + 0x2c);
    for _ in 0..12 {
        match rom_b(rom, stream) {
            0xff => stream += 6,
            0xfd | 0xfe => break,
            _ => {
                if rom_b(rom, stream + 0x1a) & 0x80 != 0 {
                    return frame(rom, stream);
                }
                stream += 0x20;
            }
        }
    }
    header_pose(rom, address)
}

fn hit(rom: &[u8], region: &mut Region, reaction: u32, damage: u8) -> u32 {
    let mut entry: [u8; 8] = std::array::from_fn(|byte| rom_b(rom, reaction + byte as u32));
    entry[1] = damage;
    region.put(&entry)
}

fn bind(region: &mut Region, slot: u8, first: Rec, stream: u32) {
    put_era_header(
        region,
        EraFamily::Sf5,
        slot,
        &header(
            &first.bytes(),
            first.pose.top_on_ground(),
            0xc2,
            slot,
            [0; 3],
            stream,
        ),
    );
}

fn write_wait(region: &mut Region, slot: u8, chamber: Pose, stance: Pose, frames: u8, step: i32) {
    let stream = region.here();
    let mut animation = Stream::new(region, chamber.0, chamber.0.top_on_ground());
    animation.travel(
        chamber.0,
        chamber.0.top_on_ground(),
        frames,
        (0, step),
        chamber.1,
        0,
        0,
    );
    animation.hold(stance.0, stance.0.top_on_ground(), 7, stance.1, 0, 0);
    animation.end();
    bind(region, slot, still(chamber.0, 2, chamber.1), stream);
}

fn write_strike(
    region: &mut Region,
    slot: u8,
    chamber: Pose,
    mut attack: Pose,
    stance: Pose,
    step: i32,
    entry: u32,
) {
    attack.1[12..16].copy_from_slice(&STRIKE_BOX);
    write_strike_with_boxes(region, slot, chamber, attack, stance, step, entry);
}

/// The attack box every composed SF5 strike uses, about its pose's centre.
const STRIKE_BOX: [u8; 4] = [3, 25, 31, 28];

/// [`write_strike`] with the attack's boxes as given.
fn write_strike_with_boxes(
    region: &mut Region,
    slot: u8,
    chamber: Pose,
    attack: Pose,
    stance: Pose,
    step: i32,
    entry: u32,
) {
    let (origin, dy) = ground_origin_record(region, chamber.0, attack.0);
    let stream = region.here();
    let mut animation = Stream::new(region, chamber.0, chamber.0.top_on_ground());
    animation.travel(
        chamber.0,
        chamber.0.top_on_ground(),
        4,
        (0, step),
        chamber.1,
        0,
        0,
    );
    animation.change_origin(origin, dy);
    animation.call(routine::SOUND, 0xa2);
    animation.strike(attack.0, 5, (0, step), attack.1, 0x80, entry);
    animation.hold(stance.0, stance.0.top_on_ground(), 15, stance.1, 0, 0);
    animation.end();
    bind(region, slot, still(chamber.0, 4, chamber.1), stream);
}

pub(super) fn build_what_if_system(
    rom: &[u8],
    region: &mut Region,
    fighter: TournamentFighter,
    windup: u32,
    strike: u32,
    kick: u32,
) {
    let stance = header_pose(rom, fighter.move_table() + MOVE_HEADER_SIZE);
    let chamber = frame(rom, windup);
    let punch = frame(rom, strike);
    let kick = frame(rom, kick);
    let standard_hit = hit(rom, region, 0x45c88, 5);
    let knockdown = hit(rom, region, 0x45f52, 6);

    write_wait(region, TRIGGER, chamber, stance, 5, 0);
    write_wait(region, SHIFT, chamber, stance, 8, -5);
    write_strike(region, REVERSAL, chamber, punch, stance, 2, knockdown);
    write_strike(region, SHIFT_BREAK, chamber, kick, stance, 5, knockdown);
    write_strike(region, SKILL_ONE, chamber, punch, stance, 3, standard_hit);
    write_strike(region, SKILL_TWO, chamber, kick, stance, 2, knockdown);
}
