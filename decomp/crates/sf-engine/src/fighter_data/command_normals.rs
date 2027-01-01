//! A fighter's command normals (ADR-0064): normal attacks that need a stick
//! direction held with the button, on the ground or in the air, with no
//! motion, as Eagle's and Lee's have in the SF1+ style. A ground one is a
//! move his controls already start, the stick in its command, that at one
//! strength starts with another header; an air one is a button at a
//! strength, with the stick held, that loads another stream at the top of
//! a jump in place of the jump attack's. Either way the move keeps its
//! number. The 1987 game has none.

use super::{Button, Header, Move, Place};

/// His command normals.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommandNormals {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ground: Vec<GroundNormal>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub air: Vec<AirNormal>,
}

/// A move his controls start that, at one strength, starts with this
/// header in place of his table's: Eagle's move 0x1d, the down-forward
/// punch, is his two-stick thrust at heavy strength and stays his low
/// thrust at medium.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GroundNormal {
    pub mv: Move,
    /// The strength, 1 light to 3 heavy.
    pub strength: u8,
    pub header: Header,
}

/// A button at a strength, with the stick held as [`Held`] says, that
/// loads another stream at a jump's top in place of the jump attack's.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AirNormal {
    pub button: Button,
    /// The strength, 1 light to 3 heavy.
    pub strength: u8,
    pub held: Held,
    /// Its stream in each jump (up, forward, back); none where that jump
    /// keeps its attack.
    pub streams: [Option<Place>; 3],
}

/// What the stick must show, as he faces: every way `needs` names held,
/// and none that `refuses` names. Each way is one of the stick's switches,
/// so a stick held both ways across holds both.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Held {
    pub needs: Vec<Way>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub refuses: Vec<Way>,
}

/// One of the stick's four switches, as the fighter faces. Several can be
/// held at once, unlike a [`Direction`](super::Direction), which is one of
/// the stick's nine positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Way {
    Forward,
    Back,
    Down,
    Up,
}

impl CommandNormals {
    pub fn is_empty(&self) -> bool {
        self.ground.is_empty() && self.air.is_empty()
    }

    /// The header the move `mv` starts with at `strength`, if one of his
    /// ground normals is it.
    pub(crate) fn header(&self, mv: Move, strength: u8) -> Option<&Header> {
        self.ground.iter().find(|normal| normal.mv == mv && normal.strength == strength).map(|normal| &normal.header)
    }

    /// The stream a jump attack on `button` at `strength` loads in `jump`
    /// instead, with the stick holding each way `holds` says: the first of
    /// his air normals the press makes that has one for the jump.
    pub(crate) fn stream(&self, button: Button, strength: u8, jump: usize, holds: impl Fn(Way) -> bool) -> Option<Place> {
        self.air
            .iter()
            .filter(|normal| normal.button == button && normal.strength == strength && normal.held.shown_by(&holds))
            .find_map(|normal| *normal.streams.get(jump)?)
    }
}

impl Held {
    /// Whether a stick holding each way `holds` says shows it.
    pub(crate) fn shown_by(&self, holds: impl Fn(Way) -> bool) -> bool {
        self.needs.iter().all(|&way| holds(way)) && !self.refuses.iter().any(|&way| holds(way))
    }
}
