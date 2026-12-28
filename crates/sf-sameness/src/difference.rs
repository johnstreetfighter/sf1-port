//! A difference between the lifted engine's fighter and the export's, by
//! name.

use lifted_engine::fighter_data::TournamentFighter;

/// What differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Field {
    /// A frame along the move's path: its boxes, its ticks or how many.
    Frames,
    /// How the move's path ends.
    End,
    /// The export has a move the lifted engine's fighter has no slot for.
    NoSuchMove,
    /// The lifted engine's fighter has a move the export's table does not.
    NotInExport,
    /// The move as played: a game frame's boxes, or when its attack comes
    /// out.
    Played,
    /// The read model's name or frame count for the move as played.
    Reading,
    /// Played, the move never came out.
    NeverCameOut,
    /// Played, the move ends one game frame sooner, on the frame it lands,
    /// in the air.
    LandsSoonerInTheAir,
    /// The same, on the ground.
    LandsSoonerOnTheGround,
}

impl Field {
    /// The fields of a table's comparison, made whenever a check runs.
    pub const TABLE: [Field; 4] = [Field::Frames, Field::End, Field::NoSuchMove, Field::NotInExport];
    /// The fields of the moves as played, made when a check is given them.
    pub const PLAYED: [Field; 5] =
        [Field::Played, Field::Reading, Field::NeverCameOut, Field::LandsSoonerInTheAir, Field::LandsSoonerOnTheGround];
}

/// A move compared: whose, in which style, its slot in the fighter's
/// moves, and its name where the export gives one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Named {
    pub fighter: TournamentFighter,
    pub style: String,
    pub slot: u8,
    pub name: Option<String>,
}

impl Named {
    /// How it differs in `field`, from `frame` on if at one, with what each
    /// side has.
    pub fn differs(&self, field: Field, frame: Option<usize>, ours: String, theirs: String) -> Difference {
        Difference {
            fighter: self.fighter,
            style: self.style.clone(),
            slot: self.slot,
            name: self.name.clone(),
            field,
            frame,
            ours,
            theirs,
        }
    }
}

/// A difference, named by fighter, style, move, frame and field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Difference {
    pub fighter: TournamentFighter,
    /// The export's style, by its name (`Arcade1987 / Standard`).
    pub style: String,
    /// The move's slot in the fighter's moves, and its name where the
    /// export gives one.
    pub slot: u8,
    pub name: Option<String>,
    pub field: Field,
    /// The frame where they part, from 1, if they part at one: a frame of
    /// the move's path for [`Field::Frames`], a game frame of the move as
    /// played for the others.
    pub frame: Option<usize>,
    /// What the lifted engine has, and what the export has.
    pub ours: String,
    pub theirs: String,
}

impl std::fmt::Display for Difference {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} {}, slot {}", self.fighter, self.style, self.slot)?;
        if let Some(name) = &self.name {
            write!(f, " ({name})")?;
        }
        write!(f, ", {:?}", self.field)?;
        match (self.frame, self.field) {
            (Some(frame), Field::Frames) => write!(f, " at frame {frame}")?,
            (Some(frame), _) => write!(f, " at game frame {frame}")?,
            (None, _) => {}
        }
        write!(f, ": ours {}, export {}", self.ours, self.theirs)
    }
}
