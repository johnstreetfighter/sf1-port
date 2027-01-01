//! A small test fighter written as typed data, not loaded from the ROM
//! (SM9, ADR-0041), for the tests that seat one. Each test uses only part
//! of it.
#![allow(dead_code)]

use std::collections::BTreeMap;

use lifted_engine::fighter_data::{
    Animation, AttackRoutine, Body, Damage, EffectEntry, EffectFrame, EffectName, EffectPlace,
    EffectRoutine, Entry, FighterData, Frame, Header, Move, Picks, Place, Reaction, Sprite, Stream,
    StreamName, StreamRoutine, EffectTemplate, Button, Buttons, Command, Controls, Direction,
    Fires, StrengthTable, Strengths, OwnCall, OnTarget, OnAttack, OnProjectile,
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

/// His own special, which no 1987 fighter has: back, down, forward and a
/// kick, walking forward. It is his 32nd move.
pub const OWN_SPECIAL: Move = Move(31);
pub const OWN_COMMAND: Command = Command {
    directions: [Direction::Back, Direction::Down, Direction::Forward],
    button: Button::Kick,
    fires: Fires::Forward,
    special: OWN_SPECIAL,
};

/// The 1987 player handler's controls, as the ROM has them (ADR-0048):
/// the Tatsumaki's, the Shoryuken's and the Hadoken's commands, and what
/// each button's strength picks.
pub fn controls_1987() -> Controls {
    use Direction::*;
    let command = |directions, button, fires, special| Command { directions, button, fires, special: Move(special) };
    let table = |moves: [u8; 3]| StrengthTable { above: 0x10, from: [0xd0, 0xf0, 0xff], moves: moves.map(Move) };
    Controls {
        commands: vec![
            command([Down, DownBack, Back], Button::Kick, Fires::Back, 0x1b),
            command([Forward, Down, DownForward], Button::Punch, Fires::DownForward, 0x19),
            command([Down, DownForward, Forward], Button::Punch, Fires::Forward, 0x1a),
        ],
        strengths: Strengths {
            standing: Buttons { punch: table([0x0d, 0x0f, 0x10]), kick: table([0x14, 0x15, 0x16]) },
            low: Buttons { punch: table([0x11, 0x1c, 0x1c]), kick: table([0x17, 0x17, 0x18]) },
            low_punches_forward: table([0x12, 0x1d, 0x1d]),
            low_punches_back: table([0x13, 0x1e, 0x1e]),
        },
        cancels: Vec::new(),
    }
}

/// The test fighter: he walks, punches with every button, guards and
/// crouches, reels and falls. His jumps leave him standing, so he has no
/// attacks at their tops. He has the 1987 handler's controls, and a
/// command of his own for a 32nd move.
pub fn tester() -> FighterData {
    with_moves(32)
}

/// The test fighter with `count` moves: those past his 13th all punch.
pub fn with_moves(count: u8) -> FighterData {
    let moves = (0..count)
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
        landing_centre: None,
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
        templates: BTreeMap::new(),
        animations: Vec::new(),
        controls: Controls {
            commands: [controls_1987().commands, vec![OWN_COMMAND]].concat(),
            ..controls_1987()
        },
        throws: None,
        command_normals: Default::default(),
        balanced: Default::default(),
    }
}

/// The tiles his fireball shows, and its explosion.
pub const FIREBALL_TILES: [u16; 2] = [4600, 4604];
pub const EXPLOSION_TILE: u16 = 4608;
/// How far his fireball goes across in a frame.
pub const FIREBALL_STEP: i8 = 3;
/// A template's bit: it collides with the target.
pub const HITS_TARGET: u8 = 0x80;

/// The test fighter, who throws a fireball of his own with every button
/// (ADR-0047): its template, which a Hadoken's behaviour handles where it
/// lands, its animation, and the explosion it becomes.
pub fn thrower() -> FighterData {
    let mut data = tester();
    let throw = data.streams.len() as u16;
    data.streams.push(Stream {
        name: StreamName::GoesOn(0),
        entries: vec![
            Entry::Frame(frame(PUNCH_TILE, 4, [0, 0], PUNCHING)),
            Entry::Call { routine: StreamRoutine::Hadoken, parameter: 0 },
            Entry::Frame(frame(STANDING_TILE, 20, [0, 0], STANDING)),
            Entry::End,
        ],
    });
    for header in &mut data.moves[13..] {
        header.stream = Some(Place { stream: throw, entry: 0 });
    }
    let shown = |frames, x_step, half, code| {
        EffectEntry::Frame(EffectFrame {
            frames,
            attribute: 0,
            y_step: 0,
            x_step,
            half_height: half,
            half_width: half,
            code,
        })
    };
    data.animations = vec![
        Animation {
            entries: vec![
                shown(2, FIREBALL_STEP, 8, FIREBALL_TILES[0]),
                shown(2, FIREBALL_STEP, 8, FIREBALL_TILES[1]),
                EffectEntry::GoTo(EffectPlace { animation: 0, entry: 0 }),
            ],
        },
        Animation { entries: vec![shown(6, 0, 0, EXPLOSION_TILE), EffectEntry::End] },
    ];
    let template = |collides, animation, on_target| EffectTemplate {
        sprite: Sprite { code: 0, attribute: UPRIGHT, y: 0, x: 0 },
        frames: 0,
        y_step: 0,
        x_step: 0,
        half_height: 8,
        half_width: 8,
        collides,
        sound: 0,
        animation: EffectPlace { animation, entry: 0 },
        on_target,
        on_attack: None,
        on_projectile: None,
    };
    data.templates = BTreeMap::from([
        (EffectName::Hadoken, template(HITS_TARGET, 0, Some(OnTarget::Rom(EffectRoutine::HadokenHits)))),
        (EffectName::Explosion, template(0, 1, None)),
    ]);
    // Where it lands, his punch's damage, whichever entry the behaviour
    // picks: unguarded, guarded, and by country.
    data.effects = BTreeMap::from([(EffectRoutine::HadokenHits, Picks { damage: vec![PUNCH; 12], streams: vec![] })]);
    data
}

/// What his own blast does (ADR-0049): its damage, out of 48, and its chip,
/// and the boxes of the blast and of its break-up.
pub const BLAST_DAMAGE: u8 = 14;
pub const BLAST_CHIP: u8 = 4;
pub const BLAST_HALF: u8 = 12;
pub const BREAK_UP_HALF: u8 = 3;
pub const BREAK_UP_TILE: u16 = 4612;
/// A template's bits: it meets an attack box, and another projectile.
pub const MEETS_ATTACKS: u8 = 0x40;
pub const MEETS_PROJECTILES: u8 = 0x20;

/// His streams' calls of his own: each move from his 14th calls `call` on
/// its first frame, then stands for 100 frames, still in his attack, as a thrower is while
/// his projectile flies across the screen.
pub fn calling(call: OwnCall) -> FighterData {
    let mut data = tester();
    let stream = data.streams.len() as u16;
    data.streams.push(Stream {
        name: StreamName::GoesOn(0),
        entries: vec![
            Entry::Frame(frame(PUNCH_TILE, 4, [0, 0], PUNCHING)),
            Entry::Own(call),
            Entry::Frame(frame(STANDING_TILE, 100, [0, 0], STANDING)),
            Entry::End,
        ],
    });
    for header in &mut data.moves[13..] {
        header.stream = Some(Place { stream, entry: 0 });
    }
    data
}

/// An effect of his own (ADR-0049), flying `half` each way at the
/// fireball's step, with the bits `collides` and what it does then.
pub fn own_template(half: u8, collides: u8, animation: u16, on_target: Option<OnTarget>, on_attack: Option<OnAttack>, on_projectile: Option<OnProjectile>) -> EffectTemplate {
    EffectTemplate {
        sprite: Sprite { code: 0, attribute: UPRIGHT, y: 0, x: 0 },
        frames: 0,
        y_step: 0,
        x_step: 0,
        half_height: half,
        half_width: half,
        collides,
        sound: 0,
        animation: EffectPlace { animation, entry: 0 },
        on_target,
        on_attack,
        on_projectile,
    }
}

/// An animation, his `at`th, that flies `half` each way, forever.
fn flight(half: u8, at: u16) -> Animation {
    let shown = |code| {
        EffectEntry::Frame(EffectFrame { frames: 2, attribute: 0, y_step: 0, x_step: FIREBALL_STEP, half_height: half, half_width: half, code })
    };
    Animation { entries: vec![shown(FIREBALL_TILES[0]), shown(FIREBALL_TILES[1]), EffectEntry::GoTo(EffectPlace { animation: at, entry: 0 })] }
}

/// The test fighter with a blast of his own on every button: it lands his
/// own damage (his second and third entries), and against Ken, an attack
/// box or another projectile breaks up where it is, into his own
/// stationary frames.
pub fn blaster() -> FighterData {
    let mut data = calling(OwnCall::Spawn { effect: EffectName::Own(0), sound: 0 });
    let (hit, chip) = (data.damage.len() as u16, data.damage.len() as u16 + 1);
    let entry = |damage| Damage { damage, ..data.damage[0] };
    data.damage.extend([entry(BLAST_DAMAGE), entry(BLAST_CHIP)]);
    let breaks = EffectName::Own(1);
    data.animations = vec![
        flight(BLAST_HALF, 0),
        Animation {
            entries: vec![
                EffectEntry::Frame(EffectFrame { frames: 8, attribute: 0, y_step: 0, x_step: 0, half_height: BREAK_UP_HALF, half_width: BREAK_UP_HALF, code: BREAK_UP_TILE }),
                EffectEntry::End,
            ],
        },
    ];
    data.templates = BTreeMap::from([
        (
            EffectName::Own(0),
            own_template(
                BLAST_HALF,
                HITS_TARGET | MEETS_ATTACKS | MEETS_PROJECTILES,
                0,
                Some(OnTarget::Lands { hit, chip, becomes: breaks, ends_hold: false }),
                Some(OnAttack::BreaksUp(breaks)),
                Some(OnProjectile::BreaksUp(breaks)),
            ),
        ),
        (breaks, own_template(BREAK_UP_HALF, 0, 1, None, None, None)),
    ]);
    data
}

/// The boxes of his three projectiles, light to heavy.
pub const BY_STRENGTH_HALVES: [u8; 3] = [4, 6, 10];

/// The test fighter whose button's strength picks one of three projectiles
/// of his own, each its own size, which hit as his fireball does.
pub fn by_strength() -> FighterData {
    let effects = [0, 1, 2].map(EffectName::Own);
    let mut data = calling(OwnCall::SpawnByStrength { effects, sound: 0 });
    data.animations = (0..3u16).map(|k| flight(BY_STRENGTH_HALVES[usize::from(k)], k)).collect();
    data.templates = (0..3u16)
        .map(|k| {
            let rom = Some(OnTarget::Rom(EffectRoutine::HadokenHits));
            (effects[usize::from(k)], own_template(BY_STRENGTH_HALVES[usize::from(k)], HITS_TARGET, k, rom, None, None))
        })
        .collect();
    data.effects = BTreeMap::from([(EffectRoutine::HadokenHits, Picks { damage: vec![PUNCH; 12], streams: vec![] })]);
    data
}
