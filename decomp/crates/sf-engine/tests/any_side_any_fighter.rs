//! Any side plays any fighter (SM10, ADR-0041): a versus fight started
//! directly seats each of the twelve of 1987 on P1's side and on P2's, and
//! the same fighter on both, and the read model shows each play: the
//! fighter seated walks, is hit and knocked out, which ends the round, and
//! Ryu against Ryu both land hits. A fighter of the CPU's has the 13 moves
//! of his table, so a person's buttons start nothing for him. Nothing is
//! noted on any frame. They need the ROM set, and skip without it.

use std::path::Path;

use lifted_engine::config::MatchConfig;
use lifted_engine::direct::{Country, DirectStart, Players, Seat};
use lifted_engine::fighter::PlayerId;
use lifted_engine::fighter_data::TournamentFighter::{self, *};
use lifted_engine::power_on::PowerOnMachine;
use lifted_engine::read::{Place, PlayerReading};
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

/// The frames each part of a fight is given before the test fails.
const WITHIN: u32 = 3000;
/// Close enough for a light punch to reach most fighters; and the most
/// apart a wider fighter's push box keeps the attacker, where it punches
/// still walking in.
const CLOSE: i16 = 36;
const REACH: i16 = 48;
/// The first move a person's buttons pick.
const FIRST_ATTACK: u8 = 13;
/// The moves a hit starts, with health left and without.
const REACTIONS: std::ops::RangeInclusive<u8> = 48..=60;
const KNOCK_OUTS: std::ops::RangeInclusive<u8> = 64..=74;

const SIDES: [PlayerId; 2] = [PlayerId::P1, PlayerId::P2];

/// What a side does in a frame: walk toward the other, and press the
/// light punch.
#[derive(Clone, Copy, Default)]
struct Does {
    toward: bool,
    punch: bool,
}

struct Fight {
    machine: PowerOnMachine,
    frames: u32,
    what: String,
}

impl Fight {
    fn start(rom: &[u8], seats: [TournamentFighter; 2]) -> Fight {
        let start = DirectStart {
            players: Players::Versus,
            country: Country::Japan,
            random: None,
        };
        let seats = seats.map(|fighter| Some(Seat::Fighter(fighter)));
        let machine = PowerOnMachine::start_fight_with(rom.to_vec(), Io::idle(), MatchConfig::faithful(), &start, seats)
            .expect("the fight begins");
        let what = format!("{:?}", seats_of(&machine));
        Fight { machine, frames: 0, what }
    }

    fn side(&self, who: PlayerId) -> PlayerReading {
        *self.machine.read().player(who).expect("in the fight")
    }

    fn apart(&self) -> i16 {
        (self.side(PlayerId::P2).x - self.side(PlayerId::P1).x).abs()
    }

    fn step(&mut self, does: [Does; 2]) {
        // Toward the other, wherever he is: right if he is to the right.
        let right = |who: PlayerId| self.side(who.other()).x > self.side(who).x;
        let [p1, p2] = [right(PlayerId::P1), right(PlayerId::P2)];
        let m = &mut self.machine;
        m.set_p1_direction(does[0].toward && p1, does[0].toward && !p1, false, false);
        m.set_p1_buttons([does[0].punch, false, false, false, false, false]);
        m.set_p2_direction(does[1].toward && p2, does[1].toward && !p2, false, false);
        m.set_p2_buttons([does[1].punch, false, false, false, false, false]);
        m.step();
        self.frames += 1;
        assert_eq!(self.machine.unrecovered(), Vec::<u32>::new(), "{}: frame {}", self.what, self.frames);
    }

    /// Step until `done`, each frame's inputs by `does`.
    fn until(&mut self, part: &str, does: impl Fn(&Fight) -> [Does; 2], done: impl Fn(&Fight) -> bool) {
        let from = self.frames;
        while !done(self) {
            assert!(self.frames - from < WITHIN, "{}: {part}: not within {WITHIN} frames", self.what);
            let inputs = does(self);
            self.step(inputs);
        }
    }

    /// The side `who` walks toward the other until it has moved.
    fn walks(&mut self, who: PlayerId) {
        let from = self.side(who).x;
        let mut does = [Does::default(); 2];
        does[who.index()].toward = true;
        self.until("walks", |_| does, |f| f.side(who).x != from);
    }

    /// The side `attacker` closes in and punches until a hit lands.
    fn lands_a_hit(&mut self, attacker: PlayerId) {
        let other = attacker.other();
        let health = self.side(other).health;
        self.until("lands a hit", |f| f.attacks(attacker), |f| f.side(other).health < health);
        assert!(REACTIONS.contains(&self.side(other).current_move.slot), "{}: the hit's reaction", self.what);
    }

    /// The same until the other is knocked out, which ends the round.
    fn wins_the_round(&mut self, attacker: PlayerId) {
        self.until("wins the round", |f| f.attacks(attacker), |f| {
            f.machine.read().round_winner.is_some()
        });
        assert_eq!(self.machine.read().round_winner, Some(attacker), "{}", self.what);
        let loser = self.side(attacker.other());
        assert!(loser.knocked_out && loser.health == 0, "{}", self.what);
        assert!(KNOCK_OUTS.contains(&loser.current_move.slot), "{}: the knock-out", self.what);
    }

    /// Close in, tapping the light punch once in reach: held four frames,
    /// let go four.
    fn attacks(&self, attacker: PlayerId) -> [Does; 2] {
        let apart = self.apart();
        let mut does = [Does::default(); 2];
        does[attacker.index()] = Does {
            toward: apart > CLOSE,
            punch: apart <= REACH && self.frames % 8 < 4,
        };
        does
    }
}

/// The fighters the read model names on the two sides.
fn seats_of(machine: &PowerOnMachine) -> [Option<TournamentFighter>; 2] {
    SIDES.map(|who| machine.read().player(who).expect("in the fight").fighter)
}

trait Side {
    fn index(self) -> usize;
    fn other(self) -> PlayerId;
}

impl Side for PlayerId {
    fn index(self) -> usize {
        usize::from(self == PlayerId::P2)
    }

    fn other(self) -> PlayerId {
        if self == PlayerId::P1 {
            PlayerId::P2
        } else {
            PlayerId::P1
        }
    }
}

/// Each of the twelve on P1's side against Ken, and on P2's against Ryu:
/// the read model names him, he walks, and he is beaten.
#[test]
fn each_of_the_twelve_plays_either_side() {
    let Some(rom) = rom() else { return };
    for fighter in TournamentFighter::ALL {
        for (seated, seats) in [(PlayerId::P1, [fighter, Ken]), (PlayerId::P2, [Ryu, fighter])] {
            let mut fight = Fight::start(&rom, seats);
            assert_eq!(fight.machine.read().place, Place::Fight);
            assert_eq!(seats_of(&fight.machine), seats.map(Some));
            fight.walks(seated);
            fight.lands_a_hit(seated.other());
            fight.wins_the_round(seated.other());
        }
    }
}

/// The same fighter on both sides: Ryu against Ryu, each lands a hit on
/// the other, and Sagat against Sagat, each walks.
#[test]
fn the_same_fighter_plays_both_sides() {
    let Some(rom) = rom() else { return };
    let mut fight = Fight::start(&rom, [Ryu, Ryu]);
    assert_eq!(seats_of(&fight.machine), [Some(Ryu), Some(Ryu)]);
    fight.lands_a_hit(PlayerId::P1);
    // Let the hit play out, then the other answers.
    for _ in 0..60 {
        fight.step([Does::default(); 2]);
    }
    fight.lands_a_hit(PlayerId::P2);
    fight.wins_the_round(PlayerId::P2);

    let mut fight = Fight::start(&rom, [Sagat, Sagat]);
    assert_eq!(seats_of(&fight.machine), [Some(Sagat), Some(Sagat)]);
    for who in SIDES {
        fight.walks(who);
    }
}

/// A fighter of the CPU's has no attack a person's buttons pick: pressed
/// beside Ken, they start nothing, and Ken's health stays whole.
#[test]
fn a_cpu_fighter_s_buttons_start_nothing() {
    let Some(rom) = rom() else { return };
    let mut fight = Fight::start(&rom, [Sagat, Ken]);
    fight.until("closes in", |_| [Does { toward: true, punch: false }, Does::default()], |f| {
        f.apart() <= CLOSE
    });
    let kens = fight.side(PlayerId::P2).health;
    for frame in 0..240 {
        fight.step([Does { toward: false, punch: frame % 8 < 4 }, Does::default()]);
        assert!(fight.side(PlayerId::P1).current_move.slot < FIRST_ATTACK, "frame {frame}: an attack began");
    }
    assert_eq!(fight.side(PlayerId::P2).health, kens);
}

/// Each of the CPU's ten, every button pressed standing, crouched and in a
/// jump: none starts an attack, and nothing is noted.
#[test]
fn the_cpu_s_ten_s_buttons_start_nothing_anywhere() {
    let Some(rom) = rom() else { return };
    for fighter in TournamentFighter::ALL.into_iter().filter(|f| !matches!(f, Ryu | Ken)) {
        let mut fight = Fight::start(&rom, [fighter, Ken]);
        // Standing, then down, then up: each button in turn, eight frames
        // held and eight let go.
        for (down, up) in [(false, false), (true, false), (false, true)] {
            for button in 0..6 {
                for frame in 0..16 {
                    let mut buttons = [false; 6];
                    buttons[button] = frame < 8;
                    let m = &mut fight.machine;
                    m.set_p1_direction(false, false, down, up);
                    m.set_p1_buttons(buttons);
                    m.step();
                    assert_eq!(m.unrecovered(), Vec::<u32>::new(), "{fighter:?}");
                    let slot = fight.side(PlayerId::P1).current_move.slot;
                    assert!(slot < FIRST_ATTACK, "{fighter:?}: button {button} began move {slot}");
                }
            }
        }
    }
}

/// In one player, P1 seated with Sagat plays the route's first opponent:
/// the read model names both, and the CPU beats him, which ends the round.
#[test]
fn one_player_seats_p1_against_the_cpu() {
    let Some(rom) = rom() else { return };
    let start = DirectStart {
        players: Players::OnePlayer,
        country: Country::Japan,
        random: None,
    };
    let seats = [Some(Seat::Fighter(Sagat)), None];
    let mut m = PowerOnMachine::start_fight_with(rom, Io::idle(), MatchConfig::faithful(), &start, seats)
        .expect("the fight begins");
    let read = m.read();
    assert_eq!(read.player(PlayerId::P1).unwrap().fighter, Some(Sagat));
    assert_eq!(read.player(PlayerId::Cpu).unwrap().fighter, Some(start.fighters()[1]));
    let mut frames = 0;
    while m.read().round_winner.is_none() {
        assert!(frames < 4 * WITHIN, "the round does not end");
        m.step();
        frames += 1;
        assert_eq!(m.unrecovered(), Vec::<u32>::new(), "frame {frames}");
    }
    let read = m.read();
    assert_eq!(read.round_winner, Some(PlayerId::Cpu));
    assert!(read.player(PlayerId::P1).unwrap().health < 48, "the CPU's hits landed");
    assert_eq!(read.player(PlayerId::P1).unwrap().fighter, Some(Sagat));
}
