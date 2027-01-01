//! The translation's export of a fighter as built (DF8).

use lifted_engine::fighter_data::TournamentFighter;
use serde_json::Value;

/// Where the export is kept, from the repository's root.
const EXPORT: &str = "docs/reference/fighter-export";

/// A fighter's export: his styles, the moves each played, and the runs of
/// frames they name.
pub struct Export {
    json: Value,
}

impl Export {
    /// The export of `fighter`, which is kept in the repository.
    pub fn of(fighter: TournamentFighter) -> Export {
        let file = format!("{}.json", format!("{fighter:?}").to_lowercase());
        let path = crate::root().join(EXPORT).join(&file);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("the export {file}: {e}"));
        Export { json: serde_json::from_str(&text).unwrap_or_else(|e| panic!("the export {file}: {e}")) }
    }

    /// The style named `style` (`Arcade1987 / Standard`, its revision and
    /// its loadout), if the export has it.
    pub fn style(&self, style: &str) -> Option<&Value> {
        self.json["styles"].as_array()?.iter().find(|s| s["style"] == style)
    }

    /// A run of frames, by its name.
    pub fn frames(&self, run: &str) -> &Value {
        &self.json["frames"][run]["frames"]
    }

    /// A move as the export played it, by its name.
    pub fn played(&self, name: &str) -> &Value {
        &self.json["moves"][name]
    }

    /// The moves the export played in `style`, as [`Export::style`] gives
    /// it, in the order its `played` list names them: by slot, strength and
    /// inputs.
    pub fn plays<'a>(&'a self, style: &'a Value) -> impl Iterator<Item = &'a Value> {
        style["played"].as_array().expect("a style's plays").iter().map(|name| self.played(name.as_str().expect("a play's name")))
    }
}
