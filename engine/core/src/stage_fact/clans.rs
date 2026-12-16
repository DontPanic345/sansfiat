//! The clan and Standing facts of a stage test: who the residents of a home belong to, who freed
//! them, the unaligned people on a civ's land, and its Standing across the turn's orders. They read
//! `clans`, `allegiance::freed_by` and `stats`, never a copy, and anchor to every living resident of
//! a home, not the first clan found there.

use super::{Cmp, Reader};
use crate::stage::TileRef;
use crate::{allegiance, claim, stats, World};

/// The Standing a civ had before the turn's orders and after them, before the turn ended.
pub type Ordered = std::collections::BTreeMap<u32, (f64, f64)>;

/// A civ's Standing now for every civ, as `Reader::ordered` snapshots it.
pub fn snapshot(w: &World) -> std::collections::BTreeMap<u32, f64> {
    stats::standing(w)
}

impl Reader<'_> {
    /// The living clans (people above none) whose home is `at`.
    fn household<'w>(&self, at: &TileRef, w: &'w World) -> Result<Vec<&'w crate::clans::Clan>, String> {
        let t = self.tile(at)?;
        Ok(w.clans.values().filter(|k| k.home == t && k.people > 1e-9).collect())
    }

    /// The count of living residents of `at` whose civ is `civ` (`None`: unaligned).
    pub(super) fn residents(&self, at: &TileRef, civ: Option<usize>, w: &World) -> Result<f64, String> {
        let civ = civ.map(|k| self.civ(k)).transpose()?;
        Ok(self.household(at, w)?.iter().filter(|k| k.civ == civ).count() as f64)
    }

    /// The count of living residents of `at` that civ `by` freed on the turn that just ended.
    pub(super) fn residents_freed(&self, at: &TileRef, by: usize, w: &World) -> Result<f64, String> {
        let by = self.civ(by)?;
        Ok(self.household(at, w)?.iter().filter(|k| allegiance::freed_by(w, k.id) == Some(by)).count() as f64)
    }

    /// The people of unaligned clans whose home is on `civ`'s land.
    pub(super) fn neutral_on_land(&self, civ: usize, w: &World) -> Result<f64, String> {
        let civ = self.civ(civ)?;
        Ok(w.clans
            .values()
            .filter(|k| k.civ.is_none() && claim::tile_civ(w, k.home) == Some(civ))
            .map(|k| k.people)
            .sum())
    }

    pub(super) fn standing(&self, civ: usize, w: &World) -> Result<f64, String> {
        Ok(stats::standing(w).get(&self.civ(civ)?).copied().unwrap_or(0.0))
    }

    /// Whether the civ's Standing is the same before the turn's orders and after them.
    pub(super) fn standing_kept(&self, civ: usize) -> Result<bool, String> {
        let id = self.civ(civ)?;
        Ok(self.ordered.get(&id).is_some_and(|&(a, b)| (a - b).abs() < 1e-12))
    }

    /// Clan and Standing facts as words, when `f` is one.
    pub(super) fn clan_words(&self, f: &super::Fact, w: &World) -> Option<String> {
        use super::Fact::*;
        let name = |k: &usize| self.civ_name(*k, w);
        let at = |t: &TileRef| self.tile_words(t, w);
        Some(match f {
            Residents { at: t, civ: Some(k), cmp } => {
                format!("{} of {}'s clans live at {}", cmp.words(), name(k), at(t))
            }
            Residents { at: t, civ: None, cmp } => format!("{} unaligned clans live at {}", cmp.words(), at(t)),
            Household { at: t, cmp } => format!("{} clans live at {}", cmp.words(), at(t)),
            ResidentsFreedBy { at: t, civ, cmp } => {
                format!("{} clans at {} were freed by {}'s army this turn", cmp.words(), at(t), name(civ))
            }
            NeutralOnLand { civ, cmp } => {
                format!("{} unaligned people live on {}'s land", cmp.words(), name(civ))
            }
            Standing { civ, cmp } => format!("{}'s Standing is {} of a whole", name(civ), cmp.words()),
            StandingKept { civ } => format!("{}'s Standing is the same before and after its orders", name(civ)),
            _ => return None,
        })
    }

    /// Reads a clan or Standing fact, when `f` is one.
    pub(super) fn clan_eval(&self, f: &super::Fact, w: &World) -> Option<Result<bool, String>> {
        use super::Fact::*;
        let cmp = |c: &Cmp, x: Result<f64, String>| x.and_then(|x| c.holds(x));
        Some(match f {
            Residents { at, civ, cmp: c } => cmp(c, self.residents(at, *civ, w)),
            Household { at, cmp: c } => cmp(c, self.household(at, w).map(|h| h.len() as f64)),
            ResidentsFreedBy { at, civ, cmp: c } => cmp(c, self.residents_freed(at, *civ, w)),
            NeutralOnLand { civ, cmp: c } => cmp(c, self.neutral_on_land(*civ, w)),
            Standing { civ, cmp: c } => cmp(c, self.standing(*civ, w)),
            StandingKept { civ } => self.standing_kept(*civ),
            _ => return None,
        })
    }
}
