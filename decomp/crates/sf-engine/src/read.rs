//! The read model (sf1-port's ADR-0038): what the engine tells the rest of
//! the game about a fight, by name. Each player's health, place on the
//! screen and facing, the rounds won, the fighter, the move and its frame,
//! and the boxes of that frame; the round and its TIME, who won, and where
//! the game is.
//!
//! [`crate::power_on::PowerOnMachine::read`] makes a [`ReadModel`] from the
//! state in types. Reading it takes the machine by shared reference, so it
//! changes nothing, and a run that reads it every frame plays as one that
//! never does. Nothing outside the engine needs an address to answer these
//! questions. Only the proof's own harnesses (the projection and the
//! differential harness's `seam`) still read the original's RAM.

use crate::fighter::PlayerId;
use crate::fighter_data::{At, Book, MoveTable};
use crate::fighters::layout::{
    self, ADON_MOVES, BIRDIE_MOVES, CALL, CALL_SIZE, EAGLE_MOVES, END, GEKI_MOVES, GEN_MOVES,
    GO_TO, HEADER_STREAM, JOE_MOVES, KEN_MOVES, LEE_MOVES, MIKE_MOVES, MOVE_SIZE, RETSU_MOVES,
    RYU_MOVES, SAGAT_MOVES, TARGET,
};
use crate::fighters::state::{HitBox, Reach};
use crate::fighters::calls::JumpAttacks;
use crate::fighters::values::{FrameFlags, Move};
use crate::flow::layout::{players as sides_of, FULL_CELLS, FULL_QUARTERS};
use crate::flow::Flow;
use crate::config::OptionalFixes;
use crate::rules::RulesState;
use crate::scheduler::state::Mode;
use crate::state::GameState;
use crate::style::Style;
use crate::tasks::Task;
use sf_video::render::{VISAREA_X, VISAREA_Y};

/// A full health bar, in quarters of a cell: the 1987 game's 48.
pub const FULL_HEALTH: u16 = FULL_CELLS as u16 * FULL_QUARTERS as u16 + FULL_QUARTERS as u16;

/// A seated fighter's full health in sub-HP (sf1-port's ADR-0065): 960,
/// twenty to each quarter of a cell of [`FULL_HEALTH`].
pub const FULL_SUB_HP: u16 = FULL_HEALTH * crate::rules::sub_hp::PER_QUARTER;

/// Where the object layer's pixel that is the screen's top left is, as
/// the board shows it.
const SCREEN_ORIGIN: (u16, u16) = (VISAREA_X as u16, VISAREA_Y as u16);

/// What the game is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// The power-on, the warning, the title, the ranking and the demo
    /// fights: no game is being played. The demo's fighters can be read.
    Attract,
    /// A credit is in and the game waits for Start.
    StartScreen,
    /// The country select.
    Select,
    /// A round's fight runs: the fighters can move and the TIME counts.
    Fight,
    /// The screens between the rounds and the fights: the country and the
    /// opponent, ROUND and FIGHT!, the KO and the round's result, the
    /// match's result, a time over or a draw, a new challenger.
    BetweenRounds,
    /// A bonus stage.
    Bonus,
    /// The continue's countdown.
    Continue,
    /// The name entry and the ranking that shows it.
    NameEntry,
    /// The ending, after the last match is won.
    Ending,
    /// The game over.
    GameOver,
    /// The service mode.
    Service,
}

/// Which way a fighter faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

/// One player in the fight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerReading {
    /// Who this is: P1, P2, or the CPU.
    pub who: PlayerId,
    /// The health left, in quarters of a cell, from 0 to [`FULL_HEALTH`].
    pub health: u16,
    /// The health left in sub-HP, from 0 to [`FULL_SUB_HP`], while he is
    /// seated in a style (sf1-port's ADR-0065); `None` while the match
    /// seats none.
    pub sub_hp: Option<u16>,
    /// The rounds won in this match.
    pub wins: u8,
    /// The points scored in this game.
    pub score: u32,
    /// The middle of the fighter on the screen, in pixels from its left
    /// edge (0 to 383 on the screen; a fighter may stand partly off it),
    /// leaving out the frame's own shift of its pose. The boxes are
    /// measured from the pose itself, [`Boxes::centre`].
    pub x: i16,
    /// The middle of the fighter's pose on the screen, in pixels from its
    /// top edge.
    pub y: i16,
    /// Which way the fighter faces.
    pub facing: Facing,
    /// The fighter is down for good: knocked out.
    pub knocked_out: bool,
    /// Which fighter it is, by the move table its player runs.
    pub fighter: Option<TournamentFighter>,
    /// The sprite palette, 0 to 15, his body is drawn in on this frame:
    /// the one his pose's first cell names, or the mirror's slot in its
    /// stead (sf1-port's ADR-0067).
    pub palette: u8,
    /// The style he is seated in (sf1-port's ADR-0065), or `None` while
    /// the match seats none: without the balanced roster, or in the
    /// attract demo.
    pub style: Option<Style>,
    /// The move the fighter is in, and how far into it.
    pub current_move: MoveReading,
    /// The boxes of the frame it shows.
    pub boxes: Boxes,
    /// The frames left of the hitstun of a reaction that can be combo'd
    /// (true combos; 0 without).
    pub hitstun: u8,
    /// The frames left of the blockstun his guard is held for (true combos;
    /// 0 without).
    pub blockstun: u8,
}

impl PlayerReading {
    /// A box of the fighter's on the screen.
    pub fn on_screen(&self, b: BodyBox) -> ScreenBox {
        let ahead = match self.facing {
            Facing::Right => b.front,
            Facing::Left => -b.front,
        };
        let (x, y) = (self.boxes.centre.0 + ahead, self.boxes.centre.1 - b.up);
        let (w, h) = (b.half_width as i16, b.half_height as i16);
        ScreenBox { left: x - w, top: y - h, right: x + w, bottom: y + h }
    }

    /// The push box on the screen.
    pub fn push_on_screen(&self) -> ScreenBox {
        let PushBox { up, down, back, front } = self.boxes.push;
        let (left, right) = match self.facing {
            Facing::Right => (back, front),
            Facing::Left => (front, back),
        };
        let (x, y) = self.boxes.centre;
        ScreenBox {
            left: x - i16::from(left),
            top: y - i16::from(up),
            right: x + i16::from(right),
            bottom: y + i16::from(down),
        }
    }
}

/// The twelve fighters of the 1987 tournament, told apart by the move table
/// their player runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum TournamentFighter {
    Ryu,
    Ken,
    Retsu,
    Geki,
    Joe,
    Mike,
    Lee,
    Gen,
    Birdie,
    Eagle,
    Adon,
    Sagat,
}

/// Each fighter's move table, where the ROM has it.
const MOVE_TABLES: [(TournamentFighter, u32); 12] = [
    (TournamentFighter::Ryu, RYU_MOVES),
    (TournamentFighter::Ken, KEN_MOVES),
    (TournamentFighter::Retsu, RETSU_MOVES),
    (TournamentFighter::Geki, GEKI_MOVES),
    (TournamentFighter::Joe, JOE_MOVES),
    (TournamentFighter::Mike, MIKE_MOVES),
    (TournamentFighter::Lee, LEE_MOVES),
    (TournamentFighter::Gen, GEN_MOVES),
    (TournamentFighter::Birdie, BIRDIE_MOVES),
    (TournamentFighter::Eagle, EAGLE_MOVES),
    (TournamentFighter::Adon, ADON_MOVES),
    (TournamentFighter::Sagat, SAGAT_MOVES),
];

impl TournamentFighter {
    /// The twelve, in the order the ROM keeps their move tables' pointers.
    pub const ALL: [TournamentFighter; 12] = {
        let mut all = [TournamentFighter::Ryu; 12];
        let mut i = 0;
        while i < 12 {
            all[i] = MOVE_TABLES[i].0;
            i += 1;
        }
        all
    };

    pub(crate) fn of_moves(table: u32) -> Option<TournamentFighter> {
        MOVE_TABLES.into_iter().find(|&(_, at)| at == table).map(|(fighter, _)| fighter)
    }

    /// Where the ROM has the fighter's move table.
    pub(crate) fn moves(self) -> u32 {
        MOVE_TABLES[self as usize].1
    }

    /// Ryu or Ken, whom a player plays.
    pub(crate) fn is_players(self) -> bool {
        matches!(self, TournamentFighter::Ryu | TournamentFighter::Ken)
    }
}

/// What a fighter is doing: its move and how far into it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoveReading {
    /// The move's number in its fighter's table.
    pub slot: u8,
    /// Its name as the move registry and the fighter export give it, where
    /// the read model has one: `LP`, `cr.MK`, `SHORYUKEN`. The moves every
    /// fighter has are named (stance, walks, guards, crouch, jumps), and the
    /// twelve's attacks: their normals by slot, alike but for Eagle's
    /// two-stick thrust, and each one's specials his own.
    pub name: Option<&'static str>,
    /// How strong the button was, 1 light to 3 heavy; 0 for no button.
    pub strength: u8,
    /// Which of the move's frames shows, from 1, counted along its stream
    /// in the ROM. None where a routine the stream calls has sent it
    /// elsewhere. A move that loops counts its frames again each time round.
    pub frame: Option<u8>,
}

/// The push box: how far the body reaches from [`Boxes::centre`] each way,
/// in pixels. Two fighters closer than their reaches are pushed apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PushBox {
    /// Above the centre, and below it.
    pub up: u8,
    pub down: u8,
    /// Behind the fighter, and ahead of it, towards the way it faces.
    pub back: u8,
    pub front: u8,
}

/// A box about the fighter: its middle ahead of and above the point the
/// boxes are measured from, and half its size, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyBox {
    /// How far its middle is ahead of the point, towards the way the
    /// fighter faces; behind it when negative.
    pub front: i16,
    /// How far its middle is above the point; below it when negative.
    pub up: i16,
    /// Half its width and half its height.
    pub half_width: u16,
    pub half_height: u16,
}

/// A rectangle on the screen, in pixels from its top left: its edges
/// across and down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenBox {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

/// The boxes of the frame a fighter shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Boxes {
    /// Where on the screen the boxes are measured from, across and down:
    /// the centre of the fighter's pose as the frame places it, which the
    /// frame's own shift moves off [`PlayerReading::x`].
    pub centre: (i16, i16),
    /// How far the body reaches, to keep the two fighters apart.
    pub push: PushBox,
    /// The two hurtboxes, a box in a box: the tight one inside the loose.
    pub tight: BodyBox,
    pub loose: BodyBox,
    /// The attack box, while the attack can hit.
    pub attack: Option<BodyBox>,
    /// Nothing can hit the fighter on this frame.
    pub invulnerable: bool,
}

/// The fight at a glance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ReadModel {
    /// Where the game is.
    pub place: Place,
    /// The two in the fight, in the game's order: P1's side first (P1, or
    /// P2 when P2 plays the CPU alone), the opponent second. A player has
    /// no reading before its fighter is first set up. Away from the fight
    /// the readings are what the last round left, or what the screens
    /// between the fights drew with the fighters' objects: read them in
    /// [`Place::Fight`] and on the screens straight after it. The third is
    /// the CPU's fighter in a fight of three (ADR-0043), and none in 1987's.
    pub players: [Option<PlayerReading>; 3],
    /// The round of the match, from 1.
    pub round: u8,
    /// The round's TIME as the game counts it, three decimal digits: 100
    /// as a round begins with the cabinet's default switches. It keeps its
    /// last value between rounds.
    pub timer: u16,
    /// Who won the last round. Nothing clears it, as in the 1987 game: it
    /// stays until another round is won, into the attract and the next
    /// game too. Check it beside a change in the players' wins.
    pub round_winner: Option<PlayerId>,
    /// Who won the match, from its result until the next fight begins.
    pub match_winner: Option<PlayerId>,
    /// The camera's place along the stage, in pixels (0 to 384).
    pub camera: u16,
    /// The stage the fight is on, in [`Place::Fight`]: the one its direct
    /// start chose for a versus game, or the route's for the fight
    /// (sf1-port's ADR-0066).
    pub stage: Option<crate::stages::Stage>,
    /// The projectiles in flight (ADR-0047), by the effect slot each is in:
    /// the effects that can hit a fighter.
    pub projectiles: [Option<ProjectileReading>; crate::display::state::SLOTS],
}

/// A projectile: whose it is, where its middle is on the screen, and half
/// its box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProjectileReading {
    pub owner: PlayerId,
    pub x: i16,
    pub y: i16,
    pub half_width: u8,
    pub half_height: u8,
}

impl ReadModel {
    /// The projectiles in flight, in their slots' order.
    pub fn projectiles(&self) -> impl Iterator<Item = &ProjectileReading> {
        self.projectiles.iter().flatten()
    }

    /// The reading of `who`, if `who` is in the fight and set up.
    pub fn player(&self, who: PlayerId) -> Option<&PlayerReading> {
        self.players.iter().flatten().find(|p| p.who == who)
    }

    pub(crate) fn of(
        game: &GameState,
        flow_task: Option<Task>,
        rom: &[u8],
        book: &Book,
        rules: &RulesState,
        fixes: &OptionalFixes,
    ) -> Self {
        let play = &game.play;
        let digits = game.timers.time;
        let at = place(game.system.mode, flow_task);
        ReadModel {
            place: at,
            players: match game.lineup {
                Some(_) => PlayerId::ALL.map(|who| reading(game, rom, book, rules, fixes, who)),
                None => {
                    let [one, other] = sides_of(play.mode).map(|who| reading(game, rom, book, rules, fixes, who));
                    [one, other, None]
                }
            },
            round: play.round + 1,
            timer: digits.iter().fold(0, |n, &d| n * 10 + u16::from(d)),
            round_winner: play.round_winner,
            match_winner: play.match_winner,
            camera: game.view.camera,
            stage: crate::stages::of_fight(game, rom).filter(|_| at == Place::Fight),
            projectiles: std::array::from_fn(|s| projectile(game, s)),
        }
    }
}

/// The projectile in effect slot `s`, if one is there: an effect in use
/// that collides with its target, and has an owner.
fn projectile(game: &GameState, s: usize) -> Option<ProjectileReading> {
    use crate::display::effects::HITS_TARGET;
    let effect = &game.effects.slots[s];
    if !effect.in_use() || effect.collides & HITS_TARGET == 0 {
        return None;
    }
    let (x, y) = effect.centre();
    Some(ProjectileReading {
        owner: effect.owner?,
        x: x.wrapping_sub(SCREEN_ORIGIN.0) as i16,
        y: y.wrapping_sub(SCREEN_ORIGIN.1) as i16,
        half_width: effect.half_width,
        half_height: effect.half_height,
    })
}

fn reading(
    game: &GameState,
    rom: &[u8],
    book: &Book,
    rules: &RulesState,
    fixes: &OptionalFixes,
    who: PlayerId,
) -> Option<PlayerReading> {
    let player = match who {
        PlayerId::P1 => &game.players.p1,
        PlayerId::P2 => &game.players.p2,
        PlayerId::Cpu => &game.players.cpu,
    };
    let fighter = &game.fighters[player.fighter?];
    let on_screen = |at: u16, origin: u16| at.wrapping_sub(origin) as i16;
    // A fighter given from outside the ROM is one of the twelve only if his
    // data says so, as a file written from the ROM's does.
    let (given, named) = match player.moves {
        MoveTable::Rom(table) => (None, TournamentFighter::of_moves(table)),
        MoveTable::Given(_) => {
            let data = book.of_moves(player.moves).map(|loaded| &loaded.data);
            (data, data.and_then(|data| data.fighter))
        }
    };
    let left = fighter.faces_left();
    // The boxes across are kept the way the fighter faces; the read model
    // gives them ahead of it.
    let body = |b: HitBox| BodyBox {
        front: if left { -i16::from(b.x) } else { i16::from(b.x) },
        up: i16::from(b.up),
        half_width: u16::from(b.half_width),
        half_height: u16::from(b.half_height),
    };
    let Reach { up, down, front, back } = fighter.reach;
    let slot = fighter.mv.0;
    let place = crate::rules::true_combos::place(game, who);
    Some(PlayerReading {
        who,
        health: player.health.points(),
        sub_hp: crate::rules::sub_hp::of(game, fixes, rules, who),
        wins: player.wins,
        score: player.score.iter().fold(0, |sum, &digit| sum * 10 + u32::from(digit)),
        x: on_screen(fighter.middle(), SCREEN_ORIGIN.0),
        y: on_screen(fighter.centre_y(), SCREEN_ORIGIN.1),
        facing: if left { Facing::Left } else { Facing::Right },
        knocked_out: fighter.is_knocked_out(),
        fighter: named,
        palette: crate::mirror::body_palette(game, who, (fighter.cells[0].attribute & 0xf) as u8),
        style: crate::style::seated(game, fixes, who),
        current_move: MoveReading {
            slot,
            name: move_name(named, slot, fighter.strength),
            strength: fighter.strength,
            frame: match (player.moves, fighter.stream) {
                (MoveTable::Rom(moves), At::Rom(now)) => {
                    frame_of(rom, moves, slot, fighter.strength, now)
                }
                // A given fighter's frames are his data's to walk. A move
                // of one frame has no stream, which the state keeps as 0.
                (MoveTable::Given(_), At::Place(now)) => {
                    given.and_then(|data| data.frame_shown(slot, fighter.strength, Some(now)))
                }
                (MoveTable::Given(_), At::Rom(0)) => {
                    given.and_then(|data| data.frame_shown(slot, fighter.strength, None))
                }
                _ => None,
            },
        },
        boxes: Boxes {
            centre: (
                on_screen(fighter.centre_x(), SCREEN_ORIGIN.0),
                on_screen(fighter.centre_y(), SCREEN_ORIGIN.1),
            ),
            push: PushBox { up, down, back, front },
            tight: body(fighter.inner),
            loose: body(fighter.outer),
            attack: fighter.flags.has(FrameFlags::CAN_HIT).then(|| body(fighter.attack)),
            invulnerable: fighter.flags.has(FrameFlags::SAFE),
        },
        hitstun: rules.combo.hitstun[place],
        blockstun: rules.combo.blockstun[place],
    })
}

/// Which of a move's frames shows, from 1, by walking its stream to where
/// the fighter's stream now is, which points past the frame shown. The
/// walk starts at the header, whose own frame is the first; or, for a
/// jump's attack, where the jump's top loaded its first frame. It follows
/// the stream's jumps and steps over the routines it calls, as the fighter
/// export's table walk does: a routine that sends the stream elsewhere
/// leaves the frame unknown.
fn frame_of(rom: &[u8], moves: u32, slot: u8, strength: u8, now: u32) -> Option<u8> {
    let header = rom_long(rom, moves + u32::from(slot) * MOVE_SIZE + HEADER_STREAM)?;
    // A jump's attack starts where the jump's top loads it, not at its
    // header's stream.
    let jumps = match JumpAttacks::of_moves(moves) {
        Some(attacks) if Move(slot).is_jump_attack() => attacks.streams(rom, strength),
        _ => Vec::new(),
    };
    // From the header, the header's own frame is the first; from a loaded
    // frame, that frame is.
    let loaded = |start| walk_to(rom, start, now)?.checked_sub(1).filter(|&f| f > 0);
    walk_to(rom, header, now).or_else(|| jumps.into_iter().find_map(loaded))
}

/// How many entries a stream walked from `start` reaches `now` after, plus
/// one: its frames, and none for its jumps and calls.
fn walk_to(rom: &[u8], start: u32, now: u32) -> Option<u8> {
    let mut entry = start;
    let mut frame = 1;
    // No 1987 move has this many frames: a walk this long is a loop.
    for _ in 0..64 {
        if entry == now {
            return Some(frame);
        }
        match *rom.get(entry as usize)? {
            END => return None,
            CALL => entry += CALL_SIZE,
            GO_TO => entry = rom_long(rom, entry + TARGET)?,
            _ => {
                entry += layout::frame::SIZE;
                frame += 1;
            }
        }
    }
    None
}

/// The ROM's word at `at`, if the ROM is that long.
pub(crate) fn rom_word(rom: &[u8], at: u32) -> Option<u16> {
    let at = at as usize;
    Some(u16::from_be_bytes(*rom.get(at..at + 2)?.first_chunk()?))
}

/// The ROM's long word at `at`, if the ROM is that long.
pub(crate) fn rom_long(rom: &[u8], at: u32) -> Option<u32> {
    let at = at as usize;
    Some(u32::from_be_bytes(*rom.get(at..at + 4)?.first_chunk()?))
}

/// A move's name, where the read model has one. The moves every fighter
/// has are named as [`Move`]'s constants name them; the twelve's attacks
/// as the move registry and the fighter export do: the normals alike for
/// all twelve, but for Eagle's medium and heavy down-forward punches (slot
/// 29), which the SF1+ style names for his two-stick thrust, and each
/// one's specials his own (the ten's as the bank names them). A slot two
/// strengths share names each, and has no name at a strength it never
/// plays.
fn move_name(fighter: Option<TournamentFighter>, slot: u8, strength: u8) -> Option<&'static str> {
    let shared = match Move(slot) {
        Move::ENTER => Some("enter"),
        Move::STANCE => Some("stance"),
        Move::WALK_FORWARD => Some("walk forward"),
        Move::WALK_BACK => Some("walk back"),
        Move::GUARD => Some("guard"),
        Move::CROUCH => Some("crouch"),
        Move::CROUCH_FORWARD => Some("crouch forward"),
        Move::CROUCH_BACK => Some("crouch back"),
        Move::LOW_GUARD => Some("low guard"),
        Move::JUMP_UP => Some("jump up"),
        Move::JUMP_FORWARD => Some("jump forward"),
        Move::JUMP_BACK => Some("jump back"),
        Move::VICTORY => Some("victory"),
        _ => None,
    };
    let Some(fighter) = fighter.filter(|_| shared.is_none()) else {
        return shared;
    };
    let by_strength = |names: [Option<&'static str>; 3]| *names.get(usize::from(strength).checked_sub(1)?)?;
    let own = match fighter {
        TournamentFighter::Ryu | TournamentFighter::Ken => match Move(slot) {
            Move::SHORYUKEN => Some("SHORYUKEN"),
            Move::HADOKEN => Some("HADOKEN"),
            Move::TATSUMAKI => Some("TATSUMAKI"),
            _ => None,
        },
        _ => crate::fighter_data::own_name(fighter, slot),
    };
    // The twelve's normals by their slot in the table, as the fighter
    // export numbers them. It names the down-forward punches by the
    // plainest press that played them, a motion ending down-forward, and
    // the throw by its press, at whatever strength he has: nothing sets one
    // for it.
    own.or_else(|| match slot {
        13 => Some("LP"),
        15 => Some("MP"),
        16 => Some("HP"),
        17 => Some("cr.LP"),
        18 => by_strength([Some("623+LP"), None, None]),
        19 => Some("db+LP"),
        20 => Some("LK"),
        21 => Some("MK"),
        22 => Some("HK"),
        23 => by_strength([Some("cr.LK"), Some("cr.MK"), None]),
        24 => Some("cr.HK"),
        28 => by_strength([None, Some("cr.MP"), Some("cr.HP")]),
        29 => by_strength([None, Some("623+MP"), Some("623+HP")]),
        30 => by_strength([None, Some("db+MP"), Some("db+HP")]),
        32 => by_strength([Some("j.LP"), Some("j.MP"), Some("j.HP")]),
        33 => by_strength([Some("fj.LP"), Some("fj.MP"), Some("fj.HP")]),
        34 => by_strength([Some("bj.LP"), Some("bj.MP"), Some("bj.HP")]),
        35 => by_strength([Some("j.LK"), Some("j.MK"), None]),
        36 => by_strength([Some("fj.LK"), Some("fj.MK"), Some("fj.HK")]),
        37 => by_strength([Some("bj.LK"), Some("bj.MK"), Some("bj.HK")]),
        38 => Some("j.HK"),
        39 => Some("b+HK"),
        _ => None,
    })
}

/// Where the game is, from the machine's mode and where slot 1, the game's
/// flow, sleeps.
fn place(mode: Mode, flow_task: Option<Task>) -> Place {
    match mode {
        Mode::Attract => return Place::Attract,
        Mode::Service => return Place::Service,
        Mode::Game => {}
    }
    let Some(Task::Flow(flow)) = flow_task else {
        return Place::BetweenRounds;
    };
    match flow {
        Flow::StartScreenEntry | Flow::StartScreen => Place::StartScreen,
        Flow::CountrySelectArm
        | Flow::CountrySelectLoop { .. }
        | Flow::CountrySelect4Arm
        | Flow::CountrySelect4Loop { .. } => Place::Select,
        // The round's fight, and the frame of its KO, while the fight's
        // scene is still on.
        Flow::FightLoop | Flow::KoStart => Place::Fight,
        Flow::Timing(..) | Flow::Breaking(..) => Place::Bonus,
        Flow::Ending(..) => Place::Ending,
        Flow::ContinuePalette1
        | Flow::ContinuePalette2
        | Flow::ContinueLoop
        | Flow::ContinueAccept
        | Flow::ContinueCountryPalette
        | Flow::ContinueStagePalette => Place::Continue,
        Flow::NameEntryPalette { .. } | Flow::NameEntryLoop { .. } | Flow::RankingMarked { .. } => {
            Place::NameEntry
        }
        Flow::AwaitGameOverWipe
        | Flow::GameOverCycle { .. }
        | Flow::GameOverDrain
        | Flow::GameOverAwaitEvent
        | Flow::GameOverPalette
        | Flow::GameOverHold => Place::GameOver,
        Flow::AttractJoin
        | Flow::AttractStart
        | Flow::AttractScroll { .. }
        | Flow::AttractTitleBlock { .. }
        | Flow::AttractLogoHold
        | Flow::AttractWait300 { .. }
        | Flow::AttractRanking
        | Flow::DemoCountryPalette
        | Flow::DemoStagePalette => Place::Attract,
        Flow::RoundStart
        | Flow::KoSettle
        | Flow::Victory
        | Flow::AwaitResult
        | Flow::AwaitWipe
        | Flow::AwaitAnnounce { .. }
        | Flow::AwaitWinScreen { .. }
        | Flow::AwaitMatchWipe { .. }
        | Flow::VersusCarryStagePalette
        | Flow::VersusCarryCountryPalette
        | Flow::AwaitCpuWinScreen
        | Flow::AwaitCpuMatchWipe
        | Flow::TimeOverStart
        | Flow::TimeOverHold { .. }
        | Flow::AwaitDraw
        | Flow::DoubleKoSettle
        | Flow::DoubleKoHold { .. }
        | Flow::StageStart
        | Flow::AwaitCountryScreen
        | Flow::AwaitOpponentIntro
        | Flow::Intro
        | Flow::FightShown { .. }
        | Flow::ChallengerHold1
        | Flow::ChallengerTyping { .. }
        | Flow::ChallengerHold2
        | Flow::ChallengerWipe => Place::BetweenRounds,
    }
}
