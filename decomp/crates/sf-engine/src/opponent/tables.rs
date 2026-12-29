//! Setting up the tables the CPU decides by: for the opponent, the
//! difficulty and the route.

use super::state::{self, Deed, OpponentTables, ROLLS};
use crate::fighter::Bus;
use crate::fighters::player::PlayerId;
use crate::flow::layout::{
    FIGHTS_PER_STAGE, ROUTES, ROUTE_CODE, ROUTE_STORE_BYTES, ROUTE_STORE_POINTER, STAGES,
};
use crate::rom::Rom;
use std::collections::BTreeSet;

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
        self.player_mut(PlayerId::Cpu).moves = crate::fighter_data::MoveTable::Rom(self.opponent_table(0));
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
        self.rules_cpu_set_up();
    }
}

/// The opponents a game meets: two in each stage.
const OPPONENTS: u32 = (STAGES * FIGHTS_PER_STAGE) as u32;

/// Every table of this number in the ROM: for each country a game can
/// start in, each opponent's, as [`Bus::opponent_table`] reads the one of
/// this fight.
fn every_table(rom: Rom<'_>, number: u32) -> impl Iterator<Item = u32> + '_ {
    opponents().map(move |(route, opponent)| table_of(rom, route, opponent, number))
}

/// Each opponent of each route, by the route's number and its own.
fn opponents() -> impl Iterator<Item = (u32, u32)> {
    (0..ROUTES).flat_map(|route| (0..OPPONENTS).map(move |opponent| (route, opponent)))
}

/// The table of this number for an opponent of a route.
fn table_of(rom: Rom<'_>, route: u32, opponent: u32, number: u32) -> u32 {
    let stores = rom.long(ROUTE_CODE + 4 * route);
    let tables = rom.long(stores + ROUTE_STORE_BYTES * number + ROUTE_STORE_POINTER);
    rom.long(tables + 4 * opponent)
}

/// Every table of this number in the ROM, for the check at load.
pub(crate) fn tables_numbered(rom: Rom<'_>, number: u32) -> Vec<u32> {
    every_table(rom, number).collect()
}

/// The CPU's fighters' move tables.
pub(crate) fn move_tables(rom: Rom<'_>) -> Vec<u32> {
    tables_numbered(rom, 0)
}

/// Every stream a deed of the CPU's goes on with: each answer and attack
/// of every row of every opponent's tables, for every country a game can
/// start in.
pub(crate) fn deed_streams(rom: Rom<'_>) -> Vec<u32> {
    opponents()
        .flat_map(|(route, opponent)| deed_streams_of(rom, route, opponent))
        .collect()
}

/// The streams the deeds of an opponent of a route go on with.
fn deed_streams_of(rom: Rom<'_>, route: u32, opponent: u32) -> Vec<u32> {
    [HIGH_ANSWERS, LOW_ANSWERS]
        .into_iter()
        .chain(ATTACKS)
        .flat_map(|table| {
            let rows = match table.rows {
                One => 1,
                ByDifficulty | ByDifficultyLowestShared => 2 * DIFFICULTIES,
            };
            let deeds = rows * (table.bytes / Deed::SIZE) as u32;
            let at = table_of(rom, route, opponent, table.number);
            (0..deeds).map(move |deed| rom.long(at + deed * Deed::SIZE as u32))
        })
        .collect()
}

/// What the CPU's tables give the fighter whose move table is `moves`,
/// for every opponent of every route that has it: the streams its deeds go
/// on with, and its tables of the records of reactions and of knock-outs,
/// one each. A fighter two opponents give different records has none.
pub(crate) fn cpu_fighter(rom: Rom<'_>, moves: u32, records: [u32; 2]) -> Option<(Vec<u32>, [u32; 2])> {
    let mut deeds = Vec::new();
    let mut tables: [BTreeSet<u32>; 2] = Default::default();
    for (route, opponent) in opponents().filter(|&(route, opponent)| table_of(rom, route, opponent, 0) == moves) {
        deeds.extend(deed_streams_of(rom, route, opponent));
        for (table, number) in tables.iter_mut().zip(records) {
            table.insert(table_of(rom, route, opponent, number));
        }
    }
    let one = |table: &BTreeSet<u32>| (table.len() == 1).then(|| *table.first().unwrap());
    Some((deeds, [one(&tables[0])?, one(&tables[1])?]))
}

/// Every move the CPU can start with this move table, by its tables of
/// moves and of moves when hit, for every opponent that has it
/// ([`Bus::cpu_decide`]).
pub(crate) fn moves_started(rom: Rom<'_>, moves: u32) -> std::collections::BTreeSet<u8> {
    let at = |route, opponent, number| table_of(rom, route, opponent, number);
    let rows = 2 * DIFFICULTIES;
    opponents()
        .filter(|&(route, opponent)| at(route, opponent, 0) == moves)
        .flat_map(|(route, opponent)| {
            let chosen = at(route, opponent, MOVES.number);
            let when_hit = at(route, opponent, MOVES_WHEN_HIT.number);
            let chosen = (0..rows * MOVES.bytes as u32).map(move |k| rom.byte(chosen + k));
            // A move when hit, then its wait.
            let when_hit = (0..rows * MOVES_WHEN_HIT.bytes as u32 / 2).map(move |k| rom.byte(when_hit + 2 * k));
            chosen.chain(when_hit)
        })
        .collect()
}
