//! The style a fighter is seated in (sf1-port's ADR-0065): a game's
//! revision of his moves and rules, of one family, and the loadout of it
//! he plays. The 1987 style is the 1987 game's; SF1+ is sf1-port's
//! revision of it. Each player has one, P1's, P2's and the CPU's: SF1+,
//! unless a direct start names another.
//!
//! A style is seated while the balanced roster is on, in a game; the
//! attract demo seats nobody. Of a seat, only the health kept in sub-HP
//! changes the fight yet, and a time over weighs it.

use crate::config::OptionalFixes;
use crate::fighter::PlayerId;
use crate::scheduler::state::Mode;
use crate::state::GameState;

/// The game a style's revision is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// The 1987 game.
    Sf1987,
    /// SF1+.
    Sf1Plus,
}

/// A game's revision of its fighters' moves and rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revision {
    /// The 1987 arcade game.
    Arcade1987,
    /// SF1+, sf1-port's revision of it.
    Sf1Plus,
}

// Canonical gameplay schema, with sf1-port's numbers: the styles that come
// later take theirs.
crate::canonical::canonical_enum!(Revision, "StyleRevision.v1"; Arcade1987 => 0, Sf1Plus => 1);

impl Revision {
    /// The family the revision is of.
    pub const fn family(self) -> Family {
        match self {
            Revision::Arcade1987 => Family::Sf1987,
            Revision::Sf1Plus => Family::Sf1Plus,
        }
    }
}

/// Which of a revision's sets of moves a fighter plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Loadout {
    /// The revision's own.
    Standard,
}

crate::canonical::canonical_enum!(Loadout, "StyleLoadout.v1"; Standard => 0);

/// A style: a revision, and the loadout of it a fighter plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    revision: Revision,
    loadout: Loadout,
}

crate::canonical::canonical_struct!(Style, "Style.v1", { revision, loadout });

impl Style {
    /// The 1987 game's style.
    pub const ARCADE_1987: Style = Style { revision: Revision::Arcade1987, loadout: Loadout::Standard };
    /// SF1+'s style.
    pub const SF1_PLUS: Style = Style { revision: Revision::Sf1Plus, loadout: Loadout::Standard };

    pub const fn revision(self) -> Revision {
        self.revision
    }

    pub const fn loadout(self) -> Loadout {
        self.loadout
    }

    /// The family of the style's revision.
    pub const fn family(self) -> Family {
        self.revision.family()
    }
}

impl Default for Style {
    /// SF1+, the style a seat takes unless its style is named.
    fn default() -> Self {
        Style::SF1_PLUS
    }
}

/// Whether the match seats styles: the balanced roster on, in a game.
/// sf1-port seats them while its style select is on, which is the
/// balanced roster while the presets are kept in step with the fixes, and
/// never in the attract demo.
pub(crate) fn seats_styles(game: &GameState, fixes: &OptionalFixes) -> bool {
    fixes.balanced_roster && game.system.mode == Mode::Game
}

/// The style `id` is seated in, if the match seats styles: his own; or, for
/// the CPU outside a fight of three, the style of the person he fights, as
/// sf1-port's opponents take the person's in these two styles, which every
/// fighter has.
pub(crate) fn seated(game: &GameState, fixes: &OptionalFixes, id: PlayerId) -> Option<Style> {
    if !seats_styles(game, fixes) {
        return None;
    }
    let whose = match (game.lineup, id) {
        (None, PlayerId::Cpu) => crate::flow::layout::players(game.play.mode)[0],
        _ => id,
    };
    Some(game.players[whose].style)
}

#[cfg(test)]
mod tests {
    use super::{seated, GameState, Loadout, Mode, OptionalFixes, PlayerId, Revision, Style};
    use crate::canonical::{Canonical, CanonicalHasher};

    fn hash(value: &impl Canonical) -> u64 {
        let mut out = CanonicalHasher::new();
        value.encode(&mut out);
        out.finish()
    }

    /// The hash of a value tagged `schema` whose one field is the number
    /// `n`, as sf1-port numbers it.
    fn numbered(schema: &str, n: u16) -> u64 {
        let mut out = CanonicalHasher::new();
        out.tag(schema);
        n.encode(&mut out);
        out.finish()
    }

    /// Outside a fight of three the CPU is seated in the style of the
    /// person he fights, P1's or P2's as the game's mode says, not his own:
    /// each time the 1987 style, where the other person and the CPU have
    /// SF1+.
    #[test]
    fn the_cpu_takes_the_style_of_the_person_he_fights() {
        use crate::flow::state::GameMode;
        let balanced = OptionalFixes { balanced_roster: true, ..OptionalFixes::faithful() };
        let mut game = GameState::default();
        game.system.mode = Mode::Game;
        assert_eq!(game.players.cpu.style, Style::SF1_PLUS, "the CPU's own");
        let (the_1987, plus) = (Style::ARCADE_1987, Style::SF1_PLUS);
        for (mode, p1, p2) in [(GameMode::P1VsCpu, the_1987, plus), (GameMode::P2VsCpu, plus, the_1987)] {
            game.play.mode = mode;
            (game.players.p1.style, game.players.p2.style) = (p1, p2);
            assert_eq!(seated(&game, &balanced, PlayerId::Cpu), Some(the_1987), "{mode:?}");
        }
    }

    #[test]
    fn the_styles_keep_sf1_port_s_numbers() {
        assert_eq!(hash(&Revision::Arcade1987), numbered("StyleRevision.v1", 0));
        assert_eq!(hash(&Revision::Sf1Plus), numbered("StyleRevision.v1", 1));
        assert_eq!(hash(&Loadout::Standard), numbered("StyleLoadout.v1", 0));
        assert_ne!(hash(&Style::ARCADE_1987), hash(&Style::SF1_PLUS));
    }
}
