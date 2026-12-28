//! A fighter from outside the ROM (SM9, ADR-0041): a small test fighter,
//! written here as typed data and not loaded from the ROM, plays P1's side
//! of a versus fight started directly, against Ken. He walks, lands a
//! punch, takes one and is knocked out, which ends the round, and the read
//! model shows all of it. Nothing of his is read from the ROM: a place his
//! data lacks would be noted, and the fight would stop there. The rest of
//! the fight is the ROM's. It needs the ROM set, and skips without it.

use std::collections::BTreeMap;
use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::{
    AttackRoutine, Body, Damage, Entry, FighterData, Frame, Header, Move, Place, Reaction, Sprite,
    Stream, StreamName, StreamRoutine, TournamentFighter,
};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place as Where, ReadModel};
use lifted_engine::tasks::Io;

const ROMS: &str = "../../tools/reference/local/roms/sf";
const MANIFEST: &str = "../../tools/reference/rom-manifest.json";

fn rom() -> Option<Vec<u8>> {
    if !Path::new(ROMS).is_dir() {
        eprintln!("skipping: local ROM set not present");
        return None;
    }
    Some(
        sf_scenario::romset::load_assets(ROMS, MANIFEST)
            .expect("the local ROM set loads")
            .maincpu,
    )
}

/// His poses are drawn from tiles the graphics ROMs have; which tiles a
/// pose shows is his data's.
const STANDING_TILE: u16 = 99;
const STEPPING_TILES: [u16; 2] = [1540, 1544];
const PUNCH_TILE: u16 = 548;
const REELING_TILE: u16 = 2240;
const LYING_TILE: u16 = 3204;
const CROUCHING_TILE: u16 = 288;
const GUARD_TILE: u16 = 648;
/// The attribute his standing poses have.
const UPRIGHT: u16 = 1024;

/// A frame flag: the frame's attack can hit. And one: it cannot be hit.
const CAN_HIT: u8 = 0x80;
const SAFE: u8 = 8;

const STANDING: Body = Body {
    reach: [46, 48, 16, 26],
    inner: [32, 8, -8, 6],
    outer: [0, 46, -8, 10],
    attack: [0; 4],
};
const PUNCHING: Body = Body {
    reach: [44, 48, 2, 34],
    inner: [36, 8, -8, 8],
    outer: [0, 44, -16, 16],
    attack: [28, 4, 28, 8],
};
const CROUCHING: Body = Body {
    reach: [32, 32, 16, 26],
    inner: [24, 8, 0, 8],
    outer: [0, 32, 0, 16],
    attack: [0; 4],
};

/// How far his walk goes across at each step.
const WALK_STEP: i8 = 2;
/// What his punch does where it lands: the first of his damage.
const PUNCH: u16 = 0;
const PUNCH_DAMAGE: u8 = 16;

/// The reaction numbers a damage entry can give, of a hit with health left
/// and of one without: Ken's give these.
const REACTIONS: std::ops::RangeInclusive<u8> = 48..=60;
const KNOCK_OUTS: std::ops::RangeInclusive<u8> = 64..=74;

/// The moves a header puts a fighter in, as the fight reads them.
const STANDS: u8 = 0x12;
const WALKS: u8 = 0x92;
const ENTERS: u8 = 0x80;
const GUARDS: u8 = 0x22;
const GUARDS_LOW: u8 = 0x24;
const CROUCHES: u8 = 0x14;
const ATTACKS: u8 = 0xc2;
const REELS: u8 = 0x8a;
const FALLS: u8 = 0x8c;
/// A header's state: the move is under way.
const UNDER_WAY: u8 = 1;
const HIT_SOUND: u8 = 132;
const KNOCK_OUT_SOUND: u8 = 135;
const SWING_SOUND: u8 = 129;
const GUARD_SOUND: u8 = 134;

/// His streams, by their place in his data.
const ENTRANCE: u16 = 0;
const WALK_FORWARD: u16 = 1;
const WALK_BACK: u16 = 2;
const VICTORY: u16 = 3;
const PUNCH_STREAM: u16 = 4;
const REEL: u16 = 5;
const FALL: u16 = 6;

fn frame(code: u16, hold: u8, step: [i8; 2], body: Body) -> Frame {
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

fn header(mv: u8, action: u8, code: u16, body: Body, stream: Option<u16>) -> Header {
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
fn tester() -> FighterData {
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
    }
}

/// The frames each part of the fight is given before the test fails.
const WITHIN: u32 = 1200;
/// Close enough for his punch to reach Ken, and Ken's to reach him.
const CLOSE: i16 = 36;

struct Fight {
    machine: PowerOnMachine,
    frames: u32,
}

impl Fight {
    fn read(&self) -> ReadModel {
        self.machine.read()
    }

    fn x(&self, who: PlayerId) -> i16 {
        self.read().player(who).expect("in the fight").x
    }

    fn health(&self, who: PlayerId) -> u16 {
        self.read().player(who).expect("in the fight").health
    }

    fn apart(&self) -> i16 {
        (self.x(PlayerId::P2) - self.x(PlayerId::P1)).abs()
    }

    /// A frame with P1's stick and buttons, and P2's: the right and the
    /// light punch each.
    fn step(&mut self, p1: (bool, bool), p2: (bool, bool)) {
        let m = &mut self.machine;
        m.set_p1_direction(p1.0, false, false, false);
        m.set_p1_buttons([p1.1, false, false, false, false, false]);
        m.set_p2_direction(false, p2.0, false, false);
        m.set_p2_buttons([p2.1, false, false, false, false, false]);
        m.step();
        self.frames += 1;
        assert_eq!(self.machine.unrecovered(), Vec::<u32>::new(), "frame {}", self.frames);
    }

    /// Step until `done`, giving each frame's inputs by `inputs`.
    fn until(
        &mut self,
        what: &str,
        mut inputs: impl FnMut(&Fight) -> ((bool, bool), (bool, bool)),
        done: impl Fn(&Fight) -> bool,
    ) {
        let from = self.frames;
        while !done(self) {
            assert!(self.frames - from < WITHIN, "{what}: not within {WITHIN} frames");
            let (p1, p2) = inputs(self);
            self.step(p1, p2);
        }
    }
}

/// A button tapped: held four frames, then let go four.
fn tap(frames: u32) -> bool {
    frames % 8 < 4
}

#[test]
fn a_fighter_from_outside_the_rom_plays_a_fight() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let machine = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, [Some(Seat::Given(Box::new(tester()))), None])
        .expect("the fight begins");
    let mut fight = Fight { machine, frames: 0 };
    let read = fight.read();
    assert_eq!(read.place, Where::Fight);
    let (p1, p2) = (read.player(PlayerId::P1).unwrap(), read.player(PlayerId::P2).unwrap());
    assert_eq!(p1.fighter, None, "he is none of the twelve of 1987");
    assert_eq!(p2.fighter, Some(TournamentFighter::Ken));
    assert_eq!(p1.current_move.frame, None, "his frames are not the ROM's to name");

    // He walks: holding the stick toward Ken moves him.
    let from = fight.x(PlayerId::P1);
    fight.until("he walks", |_| ((true, false), (false, false)), |f| f.x(PlayerId::P1) > from);
    assert_eq!(fight.read().player(PlayerId::P1).unwrap().current_move.slot, 2);

    // He lands a hit: near enough, his punch takes Ken's health.
    let kens = fight.health(PlayerId::P2);
    fight.until(
        "he lands a hit",
        |f| {
            let near = f.apart() <= CLOSE;
            ((!near, near && tap(f.frames)), (false, false))
        },
        |f| f.health(PlayerId::P2) < kens,
    );
    assert_eq!(fight.health(PlayerId::P2), kens - u16::from(PUNCH_DAMAGE), "his damage");

    // He takes one, and goes on taking them until he is knocked out,
    // which ends the round.
    let his = fight.health(PlayerId::P1);
    fight.until(
        "he takes a hit",
        |f| {
            let near = f.apart() <= CLOSE;
            ((false, false), (!near, near && tap(f.frames)))
        },
        |f| f.health(PlayerId::P1) < his,
    );
    assert!(fight.read().player(PlayerId::P1).unwrap().current_move.slot >= *REACTIONS.start());
    fight.until(
        "he is knocked out, which ends the round",
        |f| {
            let near = f.apart() <= CLOSE;
            ((false, false), (!near, near && tap(f.frames)))
        },
        |f| f.read().round_winner.is_some(),
    );
    let him = fight.read().player(PlayerId::P1).copied().unwrap();
    assert!(him.knocked_out && him.health == 0);
    assert!(KNOCK_OUTS.contains(&him.current_move.slot), "his knock-out");
    assert_eq!(fight.read().round_winner, Some(PlayerId::P2));
}

/// With his damage left out, his punch names an entry he lacks: the fight
/// notes it when the punch lands, which stops every run of the engine.
#[test]
fn a_fighter_without_his_damage_is_noted() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let fighter = FighterData {
        damage: Vec::new(),
        ..tester()
    };
    let mut m = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, [Some(Seat::Given(Box::new(fighter))), None])
        .expect("the fight begins");
    for frame in 0..WITHIN {
        let read = m.read();
        let apart = (read.player(PlayerId::P2).unwrap().x - read.player(PlayerId::P1).unwrap().x).abs();
        m.set_p1_direction(apart > CLOSE, false, false, false);
        m.set_p1_buttons([apart <= CLOSE && tap(frame), false, false, false, false, false]);
        m.step();
        if !m.unrecovered().is_empty() {
            return;
        }
    }
    panic!("his punch landed without his damage being noted");
}

/// He plays P2's side as well (SM10): Ryu walks in and punches him until
/// he is knocked out, which ends the round, with nothing noted.
#[test]
fn a_fighter_from_outside_the_rom_plays_p2() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::Versus,
        country: Country::Japan,
        random: None,
    };
    let seats = [None, Some(Seat::Given(Box::new(tester())))];
    let mut m = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, seats)
        .expect("the fight begins");
    let read = m.read();
    assert_eq!(read.player(PlayerId::P1).unwrap().fighter, Some(TournamentFighter::Ryu));
    assert_eq!(read.player(PlayerId::P2).unwrap().fighter, None);
    for frame in 0..4 * WITHIN {
        let read = m.read();
        if read.round_winner.is_some() {
            break;
        }
        let ahead = read.player(PlayerId::P2).unwrap().x - read.player(PlayerId::P1).unwrap().x;
        // Toward him, wherever he is.
        let walk = ahead.abs() > CLOSE;
        m.set_p1_direction(walk && ahead > 0, walk && ahead < 0, false, false);
        m.set_p1_buttons([!walk && tap(frame), false, false, false, false, false]);
        m.step();
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {frame}");
    }
    let read = m.read();
    assert_eq!(read.round_winner, Some(PlayerId::P1));
    assert!(read.player(PlayerId::P2).unwrap().knocked_out);
}
