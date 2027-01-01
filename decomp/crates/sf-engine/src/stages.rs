//! The ten stages (sf1-port's ADR-0066), each the home of one of the ten
//! opponents: its places on the two scroll layers, its country's two
//! palettes and its tune, read from the ROM's tables. A one-player game
//! fights each opponent on his own stage; a versus game is fought on its
//! route's first, or on the stage its direct start chooses.

use crate::display::layers::FG_PLACES;
use crate::flow::layout::FIGHTS_PER_STAGE;
use crate::flow::state::GameMode;
use crate::read::{rom_long, rom_word, TournamentFighter};
use crate::scheduler::state::Mode;
use crate::state::GameState;

/// A stage, named by the opponent whose home it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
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

// Canonical gameplay schema, with sf1-port's numbers: each stage's place in
// the first route.
crate::canonical::canonical_enum!(Stage, "Stage.v1";
    Retsu => 0, Geki => 1, Joe => 2, Mike => 3, Lee => 4,
    Gen => 5, Birdie => 6, Eagle => 7, Adon => 8, Sagat => 9,
);

impl Stage {
    /// The ten in the order the ROM's first route, Japan's, meets them,
    /// which its stages' tables keep: Japan's two, the USA's, China's,
    /// England's and Thailand's.
    pub const ALL: [Stage; 10] = [
        Stage::Retsu,
        Stage::Geki,
        Stage::Joe,
        Stage::Mike,
        Stage::Lee,
        Stage::Gen,
        Stage::Birdie,
        Stage::Eagle,
        Stage::Adon,
        Stage::Sagat,
    ];

    /// The opponent whose home the stage is.
    pub const fn owner(self) -> TournamentFighter {
        match self {
            Stage::Retsu => TournamentFighter::Retsu,
            Stage::Geki => TournamentFighter::Geki,
            Stage::Joe => TournamentFighter::Joe,
            Stage::Mike => TournamentFighter::Mike,
            Stage::Lee => TournamentFighter::Lee,
            Stage::Gen => TournamentFighter::Gen,
            Stage::Birdie => TournamentFighter::Birdie,
            Stage::Eagle => TournamentFighter::Eagle,
            Stage::Adon => TournamentFighter::Adon,
            Stage::Sagat => TournamentFighter::Sagat,
        }
    }

    /// The stage that is `fighter`'s home: Ryu and Ken have none.
    pub fn of(fighter: TournamentFighter) -> Option<Stage> {
        Stage::ALL.into_iter().find(|stage| stage.owner() == fighter)
    }

    /// Its place in the first route's tables, whose fights are listed one
    /// stage to each.
    pub(crate) const fn index(self) -> u32 {
        self as u32
    }

    /// Its country's place in the first route's tables, whose countries
    /// are listed two stages to each.
    pub(crate) const fn country_index(self) -> u32 {
        self.index() / FIGHTS_PER_STAGE as u32
    }
}

/// The stage chosen for the fight: its direct start's, while its versus
/// game is played. The attract demo, and a winner who carries on against
/// the CPU, go up the route's stages as the 1987 game does.
pub(crate) fn chosen(game: &GameState) -> Option<Stage> {
    game.chosen_stage.filter(|_| versus_played(game))
}

/// A versus game is played: not the attract demo, nor a winner's carry-on
/// against the CPU.
pub(crate) fn versus_played(game: &GameState) -> bool {
    game.system.mode == Mode::Game && game.play.mode == GameMode::Versus
}

/// The stage of the game's current fight: the chosen one, or the route's
/// for the fight, whose foreground place the first route's table gives
/// one stage alone.
pub(crate) fn of_fight(game: &GameState, rom: &[u8]) -> Option<Stage> {
    if let Some(stage) = chosen(game) {
        return Some(stage);
    }
    // The read model has the game's state and the ROM, not the machine, so
    // this reads the table as `display::fight_word` does for the game.
    let play = &game.play;
    let place = |route: u8, fight: u32| rom_word(rom, rom_long(rom, FG_PLACES + 4 * u32::from(route))? + 2 * fight);
    let fight = u32::from(FIGHTS_PER_STAGE * play.stage + play.fight);
    let here = place(play.route, fight)?;
    Stage::ALL.into_iter().find(|stage| place(0, stage.index()) == Some(here))
}

#[cfg(test)]
mod tests {
    use super::{chosen, GameMode, GameState, Mode, Stage};
    use crate::canonical::{Canonical, CanonicalHasher};

    fn hash(value: &impl Canonical) -> u64 {
        let mut out = CanonicalHasher::new();
        value.encode(&mut out);
        out.finish()
    }

    /// The choice holds in a game, while it is versus: not in the attract
    /// demo, nor once the winner carries on against the CPU.
    #[test]
    fn the_choice_holds_while_the_versus_game_is_played() {
        let mut game = GameState { chosen_stage: Some(Stage::Sagat), ..GameState::default() };
        game.system.mode = Mode::Game;
        game.play.mode = GameMode::Versus;
        assert_eq!(chosen(&game), Some(Stage::Sagat), "in a versus game");
        for mode in [GameMode::P1VsCpu, GameMode::P2VsCpu, GameMode::NoGame] {
            game.play.mode = mode;
            assert_eq!(chosen(&game), None, "{mode:?}");
        }
        game.play.mode = GameMode::Versus;
        game.system.mode = Mode::Attract;
        assert_eq!(chosen(&game), None, "the attract demo");
    }

    /// The hash tells a game with a stage chosen from one with none, and two
    /// stages apart.
    #[test]
    fn the_hash_tells_the_chosen_stage_apart() {
        let on = |stage| GameState { chosen_stage: stage, ..GameState::default() };
        let hashes = [None, Some(Stage::Retsu), Some(Stage::Sagat)].map(|stage| hash(&on(stage)));
        assert!(hashes[0] != hashes[1] && hashes[1] != hashes[2] && hashes[0] != hashes[2], "{hashes:x?}");
    }
}
