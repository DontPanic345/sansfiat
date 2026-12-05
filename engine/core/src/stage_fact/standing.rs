//! The Standing facts: a civ's share of the people of the world, read by `stats::standing`.

use crate::stage_fact::Cmp;
use crate::stats;
use crate::World;

/// The civ `id`'s Standing in `w`: its share of the people, 0 when it has none.
pub(super) fn share(w: &World, id: u32) -> f64 {
    stats::standing(w).get(&id).copied().unwrap_or(0.0)
}

/// A Standing fact as words: "Red's Standing is more than 50% and less than 52%".
pub(super) fn words(name: &str, cmp: &Cmp) -> String {
    format!("{name}'s Standing is {}", cmp.words())
}
