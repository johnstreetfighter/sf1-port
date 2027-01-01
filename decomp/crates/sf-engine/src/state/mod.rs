//! The game's state in named types (ADR-0006, docs/typed-state-plan.md).
//!
//! This is all the state there is: the original's RAM exists only as an
//! image made for tests ([`memory`]), and its addresses only where the
//! types are read from one and written to one.
//!
//! [`GameState::load`] reads the state from an image of the original's
//! RAM and [`GameState::project`] writes it back to one. They serve the
//! recordings, the comparisons with MAME and the differential harness; the
//! game itself never needs the layout.

use crate::display::state::{Effects, Sprite};
use crate::fighters::player::Players;
use crate::fighters::state::{Fighters, SwapBuffer};
use crate::flow::state::{Bonus, Play, Ranking, Tally, View};
use crate::flow::timers::Timers;
use crate::flow::watch::WatchPlaces;
use crate::inputs::state::Inputs;
use crate::lineup::Lineup;
use crate::opponent::state::OpponentTables;
use crate::scheduler::state::{Settings, System};
#[cfg(any(test, feature = "projection"))]
use crate::scheduler::state::Mode;
use crate::service::state::ServiceScreens;

#[cfg(any(test, feature = "projection"))]
pub mod address;
#[cfg(any(test, feature = "projection"))]
pub mod map;
#[cfg(feature = "projection")]
pub(crate) mod memory;

/// The game's state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GameState {
    pub(crate) inputs: Inputs,
    pub(crate) system: System,
    pub(crate) settings: Settings,
    pub(crate) watch: WatchPlaces,
    pub(crate) play: Play,
    pub(crate) view: View,
    pub(crate) timers: Timers,
    pub(crate) tally: Tally,
    pub(crate) ranking: Ranking,
    pub(crate) players: Players,
    pub(crate) effects: Effects,
    pub(crate) fighters: Fighters,
    pub(crate) opponent: OpponentTables,
    pub(crate) bonus: Bonus,
    /// The original has these two in the same bytes. They never meet: a
    /// reset clears them before the service mode, and only one ends it.
    pub(crate) swap: SwapBuffer,
    pub(crate) service: ServiceScreens,
    /// A fight of more than two fighters: none in 1987 (ADR-0043).
    pub(crate) lineup: Option<Lineup>,
    /// The stage a direct start chose for its versus game (sf1-port's
    /// ADR-0066): none in 1987.
    pub(crate) chosen_stage: Option<crate::stages::Stage>,
    /// The mirror palette a direct start gave its versus match (sf1-port's
    /// ADR-0067): none in 1987.
    pub(crate) mirror: Option<crate::mirror::Mirror>,
}

crate::canonical::canonical_struct!(GameState, "GameState.v11", {
    inputs, system, settings, watch, play, view, timers, tally, ranking,
    players, effects, fighters, opponent, bonus, swap, service, lineup,
    chosen_stage, mirror,
});

impl GameState {
    /// The state in an image of the RAM (0xff8000-0xffffff).
    #[cfg(any(test, feature = "projection"))]
    pub fn load(ram: &[u8]) -> Self {
        let system = System::load(ram);
        let (swap, service) = match system.mode {
            Mode::Service => (SwapBuffer::default(), ServiceScreens::load(ram)),
            _ => (SwapBuffer::load(ram), ServiceScreens::default()),
        };
        GameState {
            inputs: Inputs::load(ram),
            system,
            settings: Settings::load(ram),
            watch: WatchPlaces::load(ram),
            play: Play::load(ram),
            view: View::load(ram),
            timers: Timers::load(ram),
            tally: Tally::load(ram),
            ranking: Ranking::load(ram),
            players: Players::load(ram),
            effects: Effects::load(ram),
            fighters: Fighters::load(ram),
            opponent: OpponentTables::load(ram),
            bonus: Bonus::load(ram),
            swap,
            service,
            lineup: None,
            chosen_stage: None,
            mirror: None,
        }
    }

    /// Write the state into an image of the RAM. The bytes no group owns are
    /// left as they are.
    #[cfg(any(test, feature = "projection"))]
    pub fn project(&self, ram: &mut [u8]) {
        self.inputs.project(ram);
        self.system.project(ram);
        self.settings.project(ram);
        self.watch.project(ram);
        self.play.project(ram);
        self.view.project(ram);
        self.timers.project(ram);
        self.tally.project(ram);
        self.ranking.project(ram);
        self.players.project(ram);
        self.effects.project(ram);
        self.fighters.project(ram);
        self.opponent.project(ram);
        self.bonus.project(ram);
        // The swap's bytes first: cleared for the service mode, whose own are
        // some of them.
        self.swap.project(ram);
        if self.system.mode == Mode::Service {
            self.service.project(ram);
        }
    }

    /// Whether the byte at `address` is state, for the tests.
    #[cfg(any(test, feature = "projection"))]
    pub fn owns(address: u32) -> bool {
        crate::inputs::state::owns(address)
            || System::owns(address)
            || Settings::owns(address)
            || WatchPlaces::owns(address)
            || Play::owns(address)
            || View::owns(address)
            || Timers::owns(address)
            || Tally::owns(address)
            || Ranking::owns(address)
            || Players::owns(address)
            || Effects::owns(address)
            || Fighters::owns(address)
            || OpponentTables::owns(address)
            || Bonus::owns(address)
            || SwapBuffer::owns(address)
    }

    /// The sprite list. The original never uses the last 64 of its 128
    /// objects.
    pub(crate) fn sprites(&self) -> Vec<Sprite> {
        let unused = std::iter::repeat(Sprite::default());
        self.own_sprites()
            .chain(unused)
            .take(Self::OBJECTS)
            .collect()
    }

    /// The objects the board draws.
    const OBJECTS: usize = 128;

    fn own_sprites(&self) -> impl Iterator<Item = Sprite> + '_ {
        self.effects.sprites().chain(self.fighters.sprites())
    }

    /// The sprite of the object `k`, whether an effect's or a fighter's.
    pub(crate) fn sprite(&self, k: usize) -> Sprite {
        self.own_sprites().nth(k).expect("one of the 64 objects")
    }

    pub(crate) fn sprite_mut(&mut self, k: usize) -> &mut Sprite {
        let sprite = match k.checked_sub(Effects::OBJECTS) {
            None => self.effects.sprite_mut(k),
            Some(cell) => self.fighters.cell_mut(cell),
        };
        sprite.expect("one of the 64 objects")
    }
}

/// What a work RAM image holds: a dump may be from the middle of the service
/// mode's RAM test, when the RAM is no state at all.
// One is made for each dump looked at: its size costs nothing.
#[allow(clippy::large_enum_variant)]
#[cfg(any(test, feature = "projection"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkRam {
    Game(GameState),
    RamTest(RamTest),
}

/// The RAM test part way through one of its fills (0x48358..0x483c6): 0x55,
/// then 0xaa, then the clear, each from the first byte up.
#[cfg(any(test, feature = "projection"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RamTest {
    /// The bytes this fill has done, and what it writes.
    filled: usize,
    fill: u8,
    /// What the rest still have.
    before: u8,
}

#[cfg(any(test, feature = "projection"))]
impl RamTest {
    /// What each fill writes, and what it finds.
    const FILLS: [(u8, u8); 3] = [(0x55, 0), (0xaa, 0x55), (0, 0xaa)];

    /// The test whose work RAM is `work`. A cleared RAM is a game's.
    #[cfg(any(test, feature = "projection"))]
    fn load(work: &[u8]) -> Option<Self> {
        Self::FILLS.into_iter().find_map(|(fill, before)| {
            let filled = work.iter().take_while(|&&b| b == fill).count();
            let rest = &work[filled..];
            let ours = rest.iter().all(|&b| b == before) && (fill != 0 || !rest.is_empty());
            (ours && (filled > 0 || before != 0)).then_some(RamTest {
                filled,
                fill,
                before,
            })
        })
    }

    fn project(self, work: &mut [u8]) {
        let (filled, rest) = work.split_at_mut(self.filled);
        filled.fill(self.fill);
        rest.fill(self.before);
    }
}

#[cfg(any(test, feature = "projection"))]
impl WorkRam {
    #[cfg(any(test, feature = "projection"))]
    pub fn load(work: &[u8]) -> Self {
        match RamTest::load(work) {
            Some(test) => WorkRam::RamTest(test),
            None => WorkRam::Game(GameState::load(work)),
        }
    }

    pub fn project(&self, work: &mut [u8]) {
        match self {
            WorkRam::Game(state) => state.project(work),
            WorkRam::RamTest(test) => test.project(work),
        }
    }
}

/// Fields read from and written to an image by their original addresses.
#[cfg(any(test, feature = "projection"))]
pub(crate) mod image {
    use super::address::WORK_BASE;

    pub(crate) fn bytes<const N: usize>(work: &[u8], address: u32) -> [u8; N] {
        let at = (address - WORK_BASE) as usize;
        work[at..at + N].try_into().expect("N bytes")
    }

    pub(crate) fn byte(work: &[u8], address: u32) -> u8 {
        work[(address - WORK_BASE) as usize]
    }

    pub(crate) fn long(work: &[u8], address: u32) -> u32 {
        u32::from_be_bytes(bytes(work, address))
    }

    pub(crate) fn word(work: &[u8], address: u32) -> u16 {
        u16::from_be_bytes(bytes(work, address))
    }

    pub(crate) fn set(work: &mut [u8], address: u32, bytes: &[u8]) {
        let at = (address - WORK_BASE) as usize;
        work[at..at + bytes.len()].copy_from_slice(bytes);
    }
}

#[cfg(test)]
mod tests {
    use super::{GameState, WorkRam};

    #[test]
    fn the_ram_test_is_told_from_a_game_and_comes_back() {
        for (fill, before, test) in [
            (0x55, 0, true),
            (0xaa, 0x55, true),
            (0, 0xaa, true),
            (0, 0, false),
        ] {
            for filled in [1, 0x23a0, 0x7fff] {
                let mut work = vec![before; 0x8000];
                work[..filled].fill(fill);
                let loaded = WorkRam::load(&work);
                assert_eq!(matches!(loaded, WorkRam::RamTest(_)), test, "{fill:#x}");
                let mut back = vec![0; 0x8000];
                loaded.project(&mut back);
                assert_eq!(back, work);
            }
        }
        // A game's one byte of 0x55 is not the test.
        let mut game = vec![0; 0x8000];
        game[3] = 0x55;
        assert_eq!(WorkRam::load(&game), WorkRam::Game(GameState::load(&game)));
    }
}
