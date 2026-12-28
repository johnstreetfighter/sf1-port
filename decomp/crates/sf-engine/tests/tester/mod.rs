//! A small test fighter written as typed data, not loaded from the ROM
//! (SM9, ADR-0041), for the tests that seat one. Each test uses only part
//! of it.
#![allow(dead_code)]

use std::collections::BTreeMap;

use lifted_engine::fighter_data::{
    AttackRoutine, Body, Damage, Entry, FighterData, Frame, Header, Move, Place, Reaction, Sprite,
    Stream, StreamName, StreamRoutine,
};

/// His poses are drawn from tiles the graphics ROMs have; which tiles a
/// pose shows is his data's.
pub const STANDING_TILE: u16 = 99;
pub const STEPPING_TILES: [u16; 2] = [1540, 1544];
pub const PUNCH_TILE: u16 = 548;
pub const REELING_TILE: u16 = 2240;
pub const LYING_TILE: u16 = 3204;
pub const CROUCHING_TILE: u16 = 288;
pub const GUARD_TILE: u16 = 648;
/// The attribute his standing poses have.
pub const UPRIGHT: u16 = 1024;

/// A frame flag: the frame's attack can hit. And one: it cannot be hit.
pub const CAN_HIT: u8 = 0x80;
pub const SAFE: u8 = 8;

pub const STANDING: Body = Body {
    reach: [46, 48, 16, 26],
    inner: [32, 8, -8, 6],
    outer: [0, 46, -8, 10],
    attack: [0; 4],
};
pub const PUNCHING: Body = Body {
    reach: [44, 48, 2, 34],
    inner: [36, 8, -8, 8],
    outer: [0, 44, -16, 16],
    attack: [28, 4, 28, 8],
};
pub const CROUCHING: Body = Body {
    reach: [32, 32, 16, 26],
    inner: [24, 8, 0, 8],
    outer: [0, 32, 0, 16],
    attack: [0; 4],
};

/// How far his walk goes across at each step.
pub const WALK_STEP: i8 = 2;
/// What his punch does where it lands: the first of his damage.
pub const PUNCH: u16 = 0;
pub const PUNCH_DAMAGE: u8 = 16;

/// The reaction numbers a damage entry can give, of a hit with health left
/// and of one without: Ken's give these.
pub const REACTIONS: std::ops::RangeInclusive<u8> = 48..=60;
pub const KNOCK_OUTS: std::ops::RangeInclusive<u8> = 64..=74;

/// The moves a header puts a fighter in, as the fight reads them.
pub const STANDS: u8 = 0x12;
pub const WALKS: u8 = 0x92;
pub const ENTERS: u8 = 0x80;
pub const GUARDS: u8 = 0x22;
pub const GUARDS_LOW: u8 = 0x24;
pub const CROUCHES: u8 = 0x14;
pub const ATTACKS: u8 = 0xc2;
pub const REELS: u8 = 0x8a;
pub const FALLS: u8 = 0x8c;
/// A header's state: the move is under way.
pub const UNDER_WAY: u8 = 1;
pub const HIT_SOUND: u8 = 132;
pub const KNOCK_OUT_SOUND: u8 = 135;
pub const SWING_SOUND: u8 = 129;
pub const GUARD_SOUND: u8 = 134;

/// His streams, by their place in his data.
pub const ENTRANCE: u16 = 0;
pub const WALK_FORWARD: u16 = 1;
pub const WALK_BACK: u16 = 2;
pub const VICTORY: u16 = 3;
pub const PUNCH_STREAM: u16 = 4;
pub const REEL: u16 = 5;
pub const FALL: u16 = 6;

pub fn frame(code: u16, hold: u8, step: [i8; 2], body: Body) -> Frame {
    Frame {
        repeats: 0,
        hold,
        code,
        attribute: UPRIGHT,
        step,
        rows: 2,
        columns: 1,
        body,
        flags: 0,
        pose_x: 0,
        attack: None,
        damage: None,
    }
}

pub fn header(mv: u8, action: u8, code: u16, body: Body, stream: Option<u16>) -> Header {
    let crouched = action == CROUCHES || action == GUARDS_LOW;
    Header {
        pose: Sprite {
            code,
            attribute: UPRIGHT,
            y: if crouched { 168 } else { 136 },
            x: 0,
        },
        state: UNDER_WAY,
        action,
        mv: Move(mv),
        repeats: 0,
        rows: 2,
        columns: 1,
        hold: if stream.is_some() { 2 } else { 0 },
        flags: 0,
        sounds: match action {
            ATTACKS => [SWING_SOUND, 0, 0],
            GUARDS | GUARDS_LOW => [GUARD_SOUND, 0, 0],
            _ => [0; 3],
        },
        step: [0, 0],
        body,
        pose_x: 0,
        attack: None,
        damage: None,
        stream: stream.map(|stream| Place { stream, entry: 0 }),
    }
}

/// The test fighter: he walks, punches with every button, guards and
/// crouches, reels and falls. His jumps leave him standing, so he has no
/// attacks at their tops.
pub fn tester() -> FighterData {
    let moves = (0..31u8)
        .map(|mv| match mv {
            0 => header(mv, ENTERS, STANDING_TILE, STANDING, Some(ENTRANCE)),
            2 => header(mv, WALKS, STEPPING_TILES[0], STANDING, Some(WALK_FORWARD)),
            3 => header(mv, WALKS, STEPPING_TILES[1], STANDING, Some(WALK_BACK)),
            4 => header(mv, GUARDS, GUARD_TILE, STANDING, None),
            5..=7 => header(mv, CROUCHES, CROUCHING_TILE, CROUCHING, None),
            8 => header(mv, GUARDS_LOW, CROUCHING_TILE, CROUCHING, None),
            12 => header(mv, ENTERS, STANDING_TILE, STANDING, Some(VICTORY)),
            13.. => header(mv, ATTACKS, STANDING_TILE, STANDING, Some(PUNCH_STREAM)),
            // His stance, and the jumps he does not make.
            _ => header(mv, STANDS, STANDING_TILE, STANDING, None),
        })
        .collect();
    let walk = |across: i8| {
        let step = |code| Frame {
            repeats: 3,
            ..frame(code, 0, [0, across], STANDING)
        };
        vec![
            Entry::Frame(step(STEPPING_TILES[0])),
            Entry::Frame(step(STEPPING_TILES[1])),
            Entry::End,
        ]
    };
    let punch = Frame {
        flags: CAN_HIT,
        columns: 2,
        attack: Some(AttackRoutine::RyuLightPunch),
        damage: Some(PUNCH),
        ..frame(PUNCH_TILE, 1, [0, 0], PUNCHING)
    };
    let hurt = |code, hold, step| Frame {
        flags: SAFE,
        ..frame(code, hold, step, STANDING)
    };
    let stream = |name, entries| Stream { name, entries };
    let streams = vec![
        stream(
            StreamName::Move(Move(0)),
            vec![Entry::Frame(frame(STANDING_TILE, 8, [0, 0], STANDING)), Entry::End],
        ),
        stream(StreamName::Move(Move(2)), walk(WALK_STEP)),
        stream(StreamName::Move(Move(3)), walk(-WALK_STEP)),
        stream(
            StreamName::Move(Move(12)),
            vec![Entry::Frame(frame(STANDING_TILE, 1, [0, 0], STANDING)), Entry::End],
        ),
        stream(
            StreamName::Move(Move(13)),
            vec![
                Entry::Frame(punch),
                Entry::Frame(frame(STANDING_TILE, 2, [0, 0], STANDING)),
                Entry::End,
            ],
        ),
        stream(
            StreamName::Reaction(Move(*REACTIONS.start())),
            vec![
                Entry::Frame(hurt(REELING_TILE, 8, [0, -8])),
                Entry::Frame(hurt(STANDING_TILE, 8, [0, -4])),
                Entry::End,
            ],
        ),
        stream(
            StreamName::KnockOut(Move(*KNOCK_OUTS.start())),
            vec![
                Entry::Frame(hurt(REELING_TILE, 8, [0, -8])),
                Entry::Call {
                    routine: StreamRoutine::LandingSound,
                    parameter: 0,
                },
                Entry::Frame(Frame {
                    rows: 0,
                    columns: 3,
                    pose_x: -48,
                    ..hurt(LYING_TILE, 0, [0, -8])
                }),
                Entry::End,
            ],
        ),
    ];
    let reaction = |stream, action, sound| Reaction {
        stream: Place { stream, entry: 0 },
        action,
        sound,
    };
    FighterData {
        name: "Tester".into(),
        fighter: None,
        moves,
        streams,
        jump_attacks: None,
        damage: vec![Damage {
            points: 8,
            damage: PUNCH_DAMAGE,
            reactions: [48, 58, 54],
            knock_outs: [64, 72, 68],
        }],
        reactions: REACTIONS.map(|n| (n, reaction(REEL, REELS, HIT_SOUND))).collect(),
        knock_outs: KNOCK_OUTS
            .map(|n| (n, reaction(FALL, FALLS, KNOCK_OUT_SOUND)))
            .collect::<BTreeMap<_, _>>(),
        // He has no behaviour of the twelve's to pick for: each frame
        // names its damage.
        attacks: BTreeMap::new(),
        effects: BTreeMap::new(),
    }
}
