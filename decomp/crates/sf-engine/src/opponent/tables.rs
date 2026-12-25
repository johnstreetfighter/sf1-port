//! Setting up the tables the CPU decides by: for the opponent, the
//! difficulty and the route.

use super::state::{self, OpponentTables, ROLLS};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;

/// The difficulties, a row of a table each. A game started in the USA or
/// in the country after it has the rows after these.
const DIFFICULTIES: u32 = 4;
const LATER_ROUTE: u8 = 2;

/// How a table's rows are chosen.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rows {
    One,
    ByDifficulty,
    /// The same, but on the lowest difficulty the later route has the
    /// other's row, kept deliberately.
    ByDifficultyLowestShared,
}
use Rows::{ByDifficulty, ByDifficultyLowestShared, One};

/// One of an opponent's tables in the ROM: its number among the route's
/// pointers to them, a row's bytes, and which row to take.
#[derive(Clone, Copy)]
struct Table {
    number: u32,
    bytes: usize,
    rows: Rows,
}

const fn table(number: u32, bytes: usize, rows: Rows) -> Table {
    Table {
        number,
        bytes,
        rows,
    }
}

const RANGES: Table = table(1, state::RANGES_SIZE, One);
const RANGE_CHOICES: Table = table(2, ROLLS, ByDifficulty);
const LIMITS: Table = table(3, state::LIMITS_SIZE, One);
const MOVES: Table = table(4, 3 * ROLLS, ByDifficultyLowestShared);
const MOVES_WHEN_HIT: Table = table(5, 2 * ROLLS, ByDifficulty);
const RANGE_CHANGES: Table = table(6, ROLLS, ByDifficulty);
const READS: Table = table(7, ROLLS, ByDifficulty);
const HIGH_ANSWERS: Table = table(8, state::DEEDS_SIZE, ByDifficulty);
const LOW_ANSWERS: Table = table(9, state::DEEDS_SIZE, ByDifficulty);
/// The attacks of each range.
const ATTACKS: [Table; 3] = [
    table(10, state::ATTACKS_SIZE, ByDifficulty),
    table(11, state::ATTACKS_SIZE, ByDifficulty),
    table(12, state::ATTACKS_SIZE, ByDifficulty),
];

impl Bus<'_> {
    /// Where the row of a table for this fight is in the ROM.
    fn row_address(&self, table: Table) -> u32 {
        let difficulty = u32::from(self.game.settings.difficulty);
        let later = self.game.play.route & LATER_ROUTE != 0;
        let row = match table.rows {
            One => 0,
            ByDifficultyLowestShared if difficulty == 0 => 0,
            _ => difficulty + DIFFICULTIES * u32::from(later),
        };
        self.opponent_table(table.number) + table.bytes as u32 * row
    }

    fn row<const BYTES: usize>(&self, table: Table) -> [u8; BYTES] {
        assert_eq!(BYTES, table.bytes, "a row of table {}", table.number);
        self.digits(self.row_address(table))
    }

    /// The rows that this fight's tables are read from: each table's number,
    /// and where in the ROM its row begins and ends.
    pub fn opponent_table_rows(&self) -> Vec<(u32, std::ops::Range<u32>)> {
        let tables = [
            RANGES,
            RANGE_CHOICES,
            LIMITS,
            MOVES,
            MOVES_WHEN_HIT,
            RANGE_CHANGES,
            READS,
            HIGH_ANSWERS,
            LOW_ANSWERS,
        ];
        let rows = tables.into_iter().chain(ATTACKS).map(|table| {
            let from = self.row_address(table);
            (table.number, from..from + table.bytes as u32)
        });
        rows.collect()
    }

    /// The route's table of this number for the opponent of this fight.
    /// Sagat's rows are the same for every difficulty, kept deliberately (the
    /// fix is `fair_cpu_and_sagat_scaling`).
    ///
    /// The first is its moves.
    pub(crate) fn opponent_table(&self, number: u32) -> u32 {
        let table = self.game.play.opponent_tables[number as usize];
        self.rl(table + 4 * self.cpu_opponent())
    }

    /// ROM: maincpu 0x44860..0x44880 (pass 2)
    pub(crate) fn set_cpu_moves(&mut self) {
        self.player_mut(PlayerId::Cpu).moves = self.opponent_table(0);
    }

    /// Read the tables this fight's CPU decides by.
    ///
    /// ROM: maincpu 0x44880..0x44a40 (pass 2)
    pub(crate) fn read_opponent_tables(&mut self) {
        let [near_limit, middle_limit, unread_limit] = state::limits(&self.row(LIMITS));
        self.game.opponent = OpponentTables {
            range_choices: self.row(RANGE_CHOICES),
            ranges: state::bands(&self.row(RANGES)),
            near_limit,
            middle_limit,
            unread_limit,
            moves: state::moves(&self.row(MOVES)),
            moves_when_hit: state::moves_when_hit(&self.row(MOVES_WHEN_HIT)),
            range_changes: self.row(RANGE_CHANGES),
            reads: self.row(READS),
            high_answers: state::deeds(&self.row(HIGH_ANSWERS)),
            low_answers: state::deeds(&self.row(LOW_ANSWERS)),
            attacks: ATTACKS.map(|table| state::attacks(&self.row(table))),
        };
    }

    /// Set the CPU up for this fight.
    pub fn setup_cpu_opponent(&mut self) {
        self.set_cpu_moves();
        self.read_opponent_tables();
        self.scale_thailand();
    }
}
