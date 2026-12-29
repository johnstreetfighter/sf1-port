//! A fighter's controls (ADR-0048): the commands of his specials and what
//! a button's strength picks, by where the stick is. The 1987 game has one
//! player handler's for every fighter; the ROM loader gives each fighter a
//! copy of it.

use super::Move;
use crate::fighters::player::Button;
use crate::rom::Rom;

/// The lowest bit of a strength does not count.
pub(crate) const STRENGTH_BITS: u8 = 0xfe;

/// The most commands a fighter may have: the trackers a player keeps.
pub const MOST_COMMANDS: usize = 8;

/// A direction of the stick as the commands have it: forward and back in
/// place of right and left, as the fighter faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
#[repr(u8)]
pub enum Direction {
    Neutral = 1,
    Forward = 2,
    Back = 3,
    Down = 5,
    DownForward = 6,
    DownBack = 7,
    Up = 9,
    UpForward = 10,
    UpBack = 11,
}

impl Direction {
    const ALL: [Direction; 9] = [
        Direction::Neutral,
        Direction::Forward,
        Direction::Back,
        Direction::Down,
        Direction::DownForward,
        Direction::DownBack,
        Direction::Up,
        Direction::UpForward,
        Direction::UpBack,
    ];

    /// The direction the handler's byte is, if it is one.
    pub(crate) fn of_code(code: u8) -> Option<Direction> {
        Direction::ALL.into_iter().find(|&d| d as u8 == code)
    }

    /// The handler's byte for it.
    pub(crate) fn code(self) -> u8 {
        self as u8
    }
}

/// Where the stick is as a special's button fires it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Fires {
    /// Walking forward: the Hadoken's.
    Forward,
    /// Walking back: the Tatsumaki's.
    Back,
    /// Crouched forward: the Shoryuken's.
    DownForward,
}

/// A special's command: three directions in turn, then its button with
/// the stick where it fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Command {
    pub directions: [Direction; 3],
    pub button: Button,
    pub fires: Fires,
    pub special: Move,
}

impl Command {
    /// The 1987 handler's three, as the trackers have them in a player:
    /// the Tatsumaki, the Shoryuken, the Hadoken.
    pub(crate) const MOTIONS_1987: [u32; 3] = [0x4038e, 0x403a2, 0x403ba];
    /// Kept deliberately: forward, down, down-forward, no other way makes
    /// it (the fix `lenient_command_trackers` has two shortcuts).
    pub(crate) const SHORYUKEN_MOTION: [Direction; 3] = [Direction::Forward, Direction::Down, Direction::DownForward];
    pub(crate) const HADOKEN_MOTION: [Direction; 3] = [Direction::Down, Direction::DownForward, Direction::Forward];
}

/// What a button picks by its strength: none at `above` or less; the
/// first move up to the first of `from`, the second up to the second, the
/// third past it. The last of `from` is above any button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StrengthTable {
    pub above: u8,
    pub from: [u8; 3],
    pub moves: [Move; 3],
}

impl StrengthTable {
    /// The table at `at` in the ROM, as the original reads it: none if a
    /// strength past the third would read past it.
    pub(crate) fn of_rom(rom: Rom<'_>, at: u32) -> Option<StrengthTable> {
        let pick = |n: u32| rom.byte(at + n);
        let from = [2, 4, 6].map(pick);
        if from[2] <= 0xfe {
            return None;
        }
        Some(StrengthTable { above: pick(0), from, moves: [1, 3, 5].map(|n| Move(pick(n))) })
    }

    /// The strength, 1 to 3, a button of `strength` has, and the move it
    /// picks; none if it is not strong enough for one. The lowest bit
    /// does not count.
    pub(crate) fn pick(&self, strength: u8) -> Option<(u8, Move)> {
        let strength = strength & STRENGTH_BITS;
        if strength <= self.above {
            return None;
        }
        let at = 1 + self.from.iter().take_while(|&&from| strength >= from).count();
        Some((at as u8, *self.moves.get(at - 1)?))
    }
}

/// A button's strength table for the punch and for the kick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Buttons {
    pub punch: StrengthTable,
    pub kick: StrengthTable,
}

impl Buttons {
    pub(crate) fn of(&self, button: Button) -> &StrengthTable {
        match button {
            Button::Punch => &self.punch,
            Button::Kick => &self.kick,
        }
    }
}

/// The strength tables, by where the stick is. A crouch to a side has its
/// own punches, and the kicks of a crouch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strengths {
    /// Let go, or to a side.
    pub standing: Buttons,
    /// Straight down.
    pub low: Buttons,
    pub low_punches_forward: StrengthTable,
    pub low_punches_back: StrengthTable,
}

impl Strengths {
    /// The 1987 handler's, where the ROM has them.
    const AT_1987: [u32; 6] = [0x405b6, 0x405be, 0x40884, 0x4088c, 0x40976, 0x4097e];
}

/// A normal a special's command can cancel (ADR-0057): the window it opens
/// when it connects, in frames from the frame after, at each strength level
/// from light to heavy, 0 at a level that cannot cancel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cancel {
    #[serde(rename = "move")]
    pub mv: Move,
    pub windows: [u8; 3],
}

/// A fighter's controls.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Controls {
    /// In the order the trackers follow them.
    pub commands: Vec<Command>,
    pub strengths: Strengths,
    /// The normals a special's command can cancel; none for a fighter the
    /// CPU plays from its own table, or in a file that names none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cancels: Vec<Cancel>,
}

impl Controls {
    /// The cancel window move `mv` opens at strength `level` (1 to 3): 0 if
    /// it cannot cancel.
    pub fn cancel_window(&self, mv: u8, level: u8) -> u8 {
        let level = usize::from(level.clamp(1, 3)) - 1;
        self.cancels.iter().find(|c| c.mv == Move(mv)).map_or(0, |c| c.windows[level])
    }

    /// The 1987 player handler's, from the ROM, and the bytes they come
    /// from. None if a table is not one the handler can read.
    pub(crate) fn of_rom(rom: Rom<'_>) -> Option<(Controls, Vec<std::ops::Range<u32>>)> {
        let mut sources = Vec::new();
        let specials = [(Button::Kick, Fires::Back, Move::TATSUMAKI), (Button::Punch, Fires::DownForward, Move::SHORYUKEN), (Button::Punch, Fires::Forward, Move::HADOKEN)];
        let mut commands = Vec::new();
        for (at, (button, fires, special)) in Command::MOTIONS_1987.into_iter().zip(specials) {
            let directions = [0, 1, 2].map(|n| Direction::of_code(rom.byte(at + n)));
            let [Some(a), Some(b), Some(c)] = directions else {
                return None;
            };
            commands.push(Command { directions: [a, b, c], button, fires, special });
            sources.push(at..at + 3);
        }
        let mut tables = [StrengthTable::default(); 6];
        for (table, at) in tables.iter_mut().zip(Strengths::AT_1987) {
            *table = StrengthTable::of_rom(rom, at)?;
            sources.push(at..at + 8);
        }
        let [standing_punch, standing_kick, low_punch, low_kick, low_punches_forward, low_punches_back] = tables;
        let strengths = Strengths {
            standing: Buttons { punch: standing_punch, kick: standing_kick },
            low: Buttons { punch: low_punch, kick: low_kick },
            low_punches_forward,
            low_punches_back,
        };
        Some((Controls { commands, strengths, cancels: Vec::new() }, sources))
    }
}
