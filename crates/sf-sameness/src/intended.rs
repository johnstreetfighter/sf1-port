//! The written list of intended differences, each with its reason.

use crate::difference::{Difference, Field};
use lifted_engine::fighter_data::TournamentFighter;

/// Where the list is kept, from the repository's root: beside the export.
const INTENDED: &str = "docs/reference/fighter-export/intended-differences.json";

/// One intended difference: which fighters, styles, slots and field it
/// covers, and why it is intended. Fighters left out cover every one; the
/// styles are named by their names in the export, one or more.
/// Slots are named one by one, each of which must differ (`slots`); or as
/// a set (`any_of`) or from one on (`slots_from`), of which any may and
/// one must; left out, any slot.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    #[serde(default)]
    pub fighters: Option<Vec<TournamentFighter>>,
    #[serde(deserialize_with = "one_or_more")]
    pub styles: Vec<String>,
    #[serde(default)]
    pub slots: Option<Vec<u8>>,
    #[serde(default)]
    pub any_of: Option<Vec<u8>>,
    #[serde(default)]
    pub slots_from: Option<u8>,
    pub field: Field,
    pub reason: String,
}

/// An entry's styles, of which it names one or more.
fn one_or_more<'de, D: serde::Deserializer<'de>>(styles: D) -> Result<Vec<String>, D::Error> {
    let styles: Vec<String> = serde::Deserialize::deserialize(styles)?;
    if styles.is_empty() {
        return Err(serde::de::Error::custom("an entry names no style"));
    }
    Ok(styles)
}

impl Entry {
    /// Whether the entry is about `fighter` in `style`.
    fn names(&self, fighter: TournamentFighter, style: &str) -> bool {
        self.styles.iter().any(|s| s == style) && self.fighters.as_ref().is_none_or(|f| f.contains(&fighter))
    }

    fn covers(&self, d: &Difference) -> bool {
        self.names(d.fighter, &d.style)
            && self.field == d.field
            && self.slots.as_ref().is_none_or(|s| s.contains(&d.slot))
            && self.any_of.as_ref().is_none_or(|s| s.contains(&d.slot))
            && self.slots_from.is_none_or(|from| d.slot >= from)
    }

    /// What of the entry no difference in `found` meets, if any: a slot it
    /// names one by one that does not differ, or, naming none, any.
    fn unmet(&self, found: &[Difference]) -> Option<String> {
        let met = |slot: Option<u8>| found.iter().any(|d| self.covers(d) && slot.is_none_or(|s| d.slot == s));
        let missing: Vec<u8> = match &self.slots {
            Some(slots) => slots.iter().copied().filter(|&s| !met(Some(s))).collect(),
            None if !met(None) => {
                return Some(format!("the listed {:?} difference is not found: {}", self.field, self.reason));
            }
            None => vec![],
        };
        (!missing.is_empty())
            .then(|| format!("the listed {:?} difference is not found at slots {missing:?}: {}", self.field, self.reason))
    }
}

/// The list.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Intended {
    pub differences: Vec<Entry>,
}

impl Intended {
    /// The list kept in the repository.
    pub fn load() -> Intended {
        let path = crate::root().join(INTENDED);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{INTENDED}: {e}"));
        serde_json::from_str(&text).unwrap_or_else(|e| panic!("{INTENDED}: {e}"))
    }

    /// The reason of the intended difference that covers `d`, if one does.
    pub fn covering(&self, d: &Difference) -> Option<&str> {
        self.differences.iter().find(|e| e.covers(d)).map(|e| e.reason.as_str())
    }

    /// The listed differences of `fighter` in `style`, in the fields a check
    /// compared, that `found` does not meet: a list that says more than
    /// differs is stale, and fails the check as a difference does.
    pub fn unmet(&self, fighter: TournamentFighter, style: &str, compared: &[Field], found: &[Difference]) -> Vec<String> {
        self.differences
            .iter()
            .filter(|e| e.names(fighter, style) && compared.contains(&e.field))
            .filter_map(|e| e.unmet(found))
            .map(|why| format!("{fighter:?} {style}: {why}"))
            .collect()
    }
}
