//! The players: P1, P2 and the CPU. Each has a fighter, its health, the
//! rounds it won and its score; the people have their latched buttons and
//! the commands they are in the middle of too.
//!
//! The original names a player by the address of its structure. Here it is
//! a [`PlayerId`].

use crate::canonical::{canonical_enum, canonical_struct};
use crate::fighter::Bus;
use crate::fighters::state::FighterSlot;
use crate::flow::layout::FULL_QUARTERS;
use crate::flow::state::Score;
use crate::inputs::state::Stick;
use crate::opponent::range::RangeRoll;
#[cfg(any(test, feature = "projection"))]
use crate::state::image;

/// One of the three sides. The original names a side by the address of its
/// structure, or, as the match's winner, by 1, 2 or 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlayerId {
    P1,
    P2,
    Cpu,
}

canonical_enum!(PlayerId, "PlayerId.v1"; P1 => 0, P2 => 1, Cpu => 2);

/// Where the original keeps each player: the ROM's table of the order the
/// fighters run in names the players by these.
///
/// Player structures (P1 0xff86b0, P2 0xff86da): +0/+1 latched punch/kick
/// strength, +2 input-byte pointer, +6/+7 health remainder/cells, +0xa
/// health-bar text offset, +0xe entity offsets (other << 16 | self), +0x12
/// move table, +0x20 score text offset, +0x22..+0x29 score digits.
pub const P1_STRUCT: u32 = 0xff86b0;
pub const P2_STRUCT: u32 = 0xff86da;
/// The CPU opponent's player structure (A5+0x4664), used in one-player
/// play (game mode 2) in place of P2's; +0x16..+0x1b hold the AI's range
/// roll (see [`crate::fighter::Bus::cpu_decide`]).
pub const CPU_STRUCT: u32 = 0xffc664;

impl PlayerId {
    pub(crate) const ALL: [PlayerId; 3] = [PlayerId::P1, PlayerId::P2, PlayerId::Cpu];

    /// The address of the player's structure.
    pub(crate) fn structure(self) -> u32 {
        match self {
            PlayerId::P1 => P1_STRUCT,
            PlayerId::P2 => P2_STRUCT,
            PlayerId::Cpu => CPU_STRUCT,
        }
    }

    pub(crate) fn of_structure(structure: u32) -> Option<Self> {
        Self::ALL.into_iter().find(|p| p.structure() == structure)
    }

    /// The player's place among the three.
    pub(crate) fn index(self) -> usize {
        self as usize
    }

    /// A person's side, not the CPU's.
    pub(crate) fn is_person(self) -> bool {
        self != PlayerId::Cpu
    }
}

/// The two attacks a player has buttons for, in the order they are looked
/// at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Button {
    Punch,
    Kick,
}

impl Button {
    pub(crate) const BOTH: [Button; 2] = [Button::Punch, Button::Kick];

    pub(crate) fn other(self) -> Button {
        match self {
            Button::Punch => Button::Kick,
            Button::Kick => Button::Punch,
        }
    }
}

/// How far a player is in a special's command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Tracker {
    /// The directions made so far, of three.
    pub(crate) stage: u8,
    /// The frames counted since the first.
    pub(crate) frames: u8,
    /// All three are made: the button fires the special. 0xff and 0 are all
    /// the code writes (0x40b34, 0x40b4a).
    pub(crate) done: bool,
}

canonical_struct!(Tracker, "Tracker.v1", { stage, frames, done });

/// A player's health: cells of four quarters each. A full bar has the
/// highest cell's quarters full too.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Health {
    pub(crate) cells: u8,
    pub(crate) quarters: u8,
}

canonical_struct!(Health, "Health.v1", { cells, quarters });

impl Health {
    /// The health in quarters of a cell.
    ///
    /// ROM: maincpu 0x3c0b0..0x3c0c4 (pass 2)
    pub(crate) fn points(self) -> u16 {
        u16::from(self.cells) * u16::from(FULL_QUARTERS) + u16::from(self.quarters)
    }

    /// Take `quarters` away, down to none.
    pub(crate) fn take(&mut self, quarters: u8) {
        while quarters > self.quarters && self.cells != 0 {
            self.cells -= 1;
            self.quarters = self.quarters.wrapping_add(FULL_QUARTERS);
        }
        self.quarters = self.quarters.saturating_sub(quarters);
    }
}

/// What a player has in a match.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Player {
    /// The strengths of the punch and the kick pressed, 0 for none; the move
    /// they begin takes them.
    pub(crate) punch: u8,
    pub(crate) kick: u8,
    /// The stick the player's directions are read from. The CPU has none.
    pub(crate) stick: Option<Stick>,
    pub(crate) health: Health,
    /// The rounds won in this match.
    pub(crate) wins: u8,
    /// The text cells of the health bar, the round markers and the score.
    /// The CPU's score has the layer's first, which is off the screen: no
    /// code gives it another.
    pub(crate) health_bar: u16,
    pub(crate) markers: u16,
    pub(crate) score_cell: u16,
    /// Where the player's own fighter and the opponent's are; none before
    /// the first round is set up.
    pub(crate) fighter: Option<FighterSlot>,
    pub(crate) other_fighter: Option<FighterSlot>,
    /// Which fighter's moves the player runs: where the ROM has them, for
    /// the twelve.
    pub(crate) moves: crate::fighter_data::MoveTable,
    /// The style his fighter is seated in while the match seats styles
    /// (sf1-port's ADR-0065): SF1+, unless a direct start names another.
    /// The original's structure has no place for it.
    pub(crate) style: crate::style::Style,
    /// The trackers of his fighter's commands, in their order: in 1987 the
    /// Tatsumaki's, the Shoryuken's and the Hadoken's (ADR-0048).
    pub(crate) commands: [Tracker; crate::fighter_data::MOST_COMMANDS],
    /// The CPU's stays 0: no code adds to it. The top score's check reads
    /// it all the same, kept deliberately.
    pub(crate) score: Score,
}

canonical_struct!(Player, "Player.v4", {
    punch, kick, stick, health, wins, health_bar, markers, score_cell,
    fighter, other_fighter, moves, style, commands, score,
});

impl Player {
    pub(crate) fn strength(&self, button: Button) -> u8 {
        match button {
            Button::Punch => self.punch,
            Button::Kick => self.kick,
        }
    }

    pub(crate) fn strength_mut(&mut self, button: Button) -> &mut u8 {
        match button {
            Button::Punch => &mut self.punch,
            Button::Kick => &mut self.kick,
        }
    }

    /// Forget the buttons pressed.
    pub(crate) fn clear_strengths(&mut self) {
        (self.punch, self.kick) = (0, 0);
    }
}

/// The three players, and what the CPU's structure has besides.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Players {
    pub(crate) p1: Player,
    pub(crate) p2: Player,
    pub(crate) cpu: Player,
    pub(crate) range: RangeRoll,
}

canonical_struct!(Players, "Players.v1", { p1, p2, cpu, range });

/// The offsets in a player's structure.
mod field {
    pub(super) const PUNCH: u32 = 0;
    pub(super) const KICK: u32 = 1;
    /// The address of the player's input byte.
    pub(super) const INPUT: u32 = 2;
    pub(super) const HEALTH_QUARTERS: u32 = 6;
    pub(super) const HEALTH_CELLS: u32 = 7;
    /// The byte after it is cleared with it, and never set.
    pub(super) const WINS: u32 = 8;
    pub(super) const HEALTH_BAR: u32 = 0xa;
    pub(super) const MARKERS: u32 = 0xc;
    pub(super) const OTHER_FIGHTER: u32 = 0xe;
    pub(super) const FIGHTER: u32 = 0x10;
    pub(super) const MOVES: u32 = 0x12;
    /// The three trackers, and a spare byte; the CPU has its range here.
    pub(super) const COMMANDS: u32 = 0x16;
    #[cfg(any(test, feature = "projection"))]
    pub(super) const SPARE: u32 = 0x1f;
    pub(super) const SCORE_CELL: u32 = 0x20;
    pub(super) const SCORE: u32 = 0x22;
    pub(super) const END: u32 = 0x2a;
}
/// A tracker's bytes: the stage, the frames, and 0xff once it is done.
const TRACKER_SIZE: u32 = 3;
/// The trackers a player's structure has room for: the 1987 handler's
/// three.
const TRACKERS: usize = 3;

impl Player {
    /// The player in the original's structure.
    pub(crate) fn from_bytes(bytes: &[u8; field::END as usize], id: PlayerId) -> Self {
        let byte = |field: u32| bytes[field as usize];
        let word = |field| u16::from_be_bytes([byte(field), byte(field + 1)]);
        let long = |field| u32::from(word(field)) << 16 | u32::from(word(field + 2));
        let mut player = Player {
            punch: byte(field::PUNCH),
            kick: byte(field::KICK),
            stick: Stick::of_address(long(field::INPUT)),
            health: Health {
                cells: byte(field::HEALTH_CELLS),
                quarters: byte(field::HEALTH_QUARTERS),
            },
            wins: byte(field::WINS),
            health_bar: word(field::HEALTH_BAR),
            markers: word(field::MARKERS),
            fighter: FighterSlot::of_offset(word(field::FIGHTER)),
            other_fighter: FighterSlot::of_offset(word(field::OTHER_FIGHTER)),
            moves: crate::fighter_data::MoveTable::Rom(long(field::MOVES)),
            score_cell: word(field::SCORE_CELL),
            score: std::array::from_fn(|i| byte(field::SCORE + i as u32)),
            ..Player::default()
        };
        if id.is_person() {
            for (k, kept) in player.commands.iter_mut().enumerate().take(TRACKERS) {
                let tracker = field::COMMANDS + TRACKER_SIZE * k as u32;
                *kept = Tracker {
                    stage: byte(tracker),
                    frames: byte(tracker + 1),
                    done: byte(tracker + 2) != 0,
                };
            }
        }
        player
    }

    #[cfg(any(test, feature = "projection"))]
    fn project(&self, work: &mut [u8], id: PlayerId) {
        let mut set = |field, bytes: &[u8]| image::set(work, id.structure() + field, bytes);
        set(field::PUNCH, &[self.punch, self.kick]);
        let input = self.stick.map_or(0, Stick::address);
        set(field::INPUT, &input.to_be_bytes());
        set(
            field::HEALTH_QUARTERS,
            &[self.health.quarters, self.health.cells, self.wins, 0],
        );
        let offset = |slot: Option<FighterSlot>| slot.map_or(0, FighterSlot::offset);
        for (field, word) in [
            (field::HEALTH_BAR, self.health_bar),
            (field::MARKERS, self.markers),
            (field::OTHER_FIGHTER, offset(self.other_fighter)),
            (field::FIGHTER, offset(self.fighter)),
            (field::SCORE_CELL, self.score_cell),
        ] {
            set(field, &word.to_be_bytes());
        }
        set(field::MOVES, &self.moves.rom().unwrap_or(0).to_be_bytes());
        if id.is_person() {
            for (at, t) in (field::COMMANDS..)
                .step_by(TRACKER_SIZE as usize)
                .zip(&self.commands[..TRACKERS])
            {
                set(at, &[t.stage, t.frames, if t.done { 0xff } else { 0 }]);
            }
            set(field::SPARE, &[0]);
        }
        set(field::SCORE, &self.score);
    }
}

impl Players {
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn load(work: &[u8]) -> Self {
        let load = |id: PlayerId| Player::from_bytes(&image::bytes(work, id.structure()), id);
        Players {
            p1: load(PlayerId::P1),
            p2: load(PlayerId::P2),
            cpu: load(PlayerId::Cpu),
            range: RangeRoll::load(work),
        }
    }

    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn project(&self, work: &mut [u8]) {
        self.p1.project(work, PlayerId::P1);
        self.p2.project(work, PlayerId::P2);
        self.cpu.project(work, PlayerId::Cpu);
        self.range.project(work);
    }

    /// Whether these are what the original keeps at `address`.
    #[cfg(any(test, feature = "projection"))]
    pub(crate) fn owns(address: u32) -> bool {
        const CPU_COMMANDS: u32 = CPU_STRUCT + field::COMMANDS;
        const CPU_SCORE: u32 = CPU_STRUCT + field::SCORE_CELL;
        let person = |structure: u32| (structure..structure + field::END).contains(&address);
        person(P1_STRUCT)
            || person(P2_STRUCT)
            || (CPU_STRUCT..CPU_COMMANDS).contains(&address)
            || (CPU_SCORE..CPU_STRUCT + field::END).contains(&address)
            || RangeRoll::owns(address)
    }
}

impl std::ops::Index<PlayerId> for Players {
    type Output = Player;

    fn index(&self, id: PlayerId) -> &Player {
        match id {
            PlayerId::P1 => &self.p1,
            PlayerId::P2 => &self.p2,
            PlayerId::Cpu => &self.cpu,
        }
    }
}

impl std::ops::IndexMut<PlayerId> for Players {
    fn index_mut(&mut self, id: PlayerId) -> &mut Player {
        match id {
            PlayerId::P1 => &mut self.p1,
            PlayerId::P2 => &mut self.p2,
            PlayerId::Cpu => &mut self.cpu,
        }
    }
}

impl Bus<'_> {
    pub(crate) fn player(&self, id: PlayerId) -> &Player {
        &self.game.players[id]
    }

    pub(crate) fn player_mut(&mut self, id: PlayerId) -> &mut Player {
        &mut self.game.players[id]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fighter::WORK_BASE;
    use crate::opponent::state::Band;

    /// A work RAM image with these bytes in it.
    fn image(bytes: &[(u32, &[u8])]) -> Vec<u8> {
        let mut work = vec![0; 0x6000];
        for &(address, bytes) in bytes {
            let at = (address - WORK_BASE) as usize;
            work[at..at + bytes.len()].copy_from_slice(bytes);
        }
        work
    }

    #[test]
    fn a_player_comes_back_byte_for_byte() {
        let person: Vec<u8> = (1..=0x2a).collect();
        for id in [PlayerId::P1, PlayerId::P2] {
            let mut bytes = person.clone();
            bytes[2..6].copy_from_slice(&[0, 0xff, 0x86, 0x8f]);
            bytes[0xe..0x12].copy_from_slice(&[0x0a, 0, 0x04, 0]);
            // The byte after the wins, and the one after the trackers, are
            // never set.
            (bytes[9], bytes[0x1f]) = (0, 0);
            for done in [0x18, 0x1b, 0x1e] {
                bytes[done] = 0xff;
            }
            let work = image(&[(id.structure(), &bytes)]);
            let players = Players::load(&work);
            assert_eq!(players[id].health.points(), 8 * 4 + 7);
            assert_eq!(players[id].stick, Some(Stick::P1));
            let mut projected = vec![0; 0x6000];
            players.project(&mut projected);
            assert_eq!(projected, work, "{id:?}");
        }
    }

    #[test]
    fn the_cpu_has_its_range_where_a_person_has_the_trackers() {
        let work = image(&[(CPU_STRUCT + field::COMMANDS, &[0x40, 0x60, 2, 9, 0, 0x80])]);
        let players = Players::load(&work);
        assert_eq!(players.cpu, Player::default());
        assert_eq!(
            players.range.band,
            Band {
                near: 0x40,
                far: 0x60
            }
        );
        assert_eq!((players.range.number, players.range.wait), (2, 9));
        assert!(players.range.keep);
        let mut projected = vec![0; 0x6000];
        players.project(&mut projected);
        assert_eq!(projected, work);
    }

    #[test]
    fn health_is_taken_down_to_none() {
        let mut health = Health {
            cells: 1,
            quarters: 2,
        };
        health.take(3);
        assert_eq!(health.points(), 3);
        health.take(9);
        assert_eq!(health.points(), 0);
    }
}
