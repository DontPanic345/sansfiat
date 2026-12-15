//! The clan and Standing facts of a stage test: who lives at a home and whose they are, read by
//! count so a hold covers every resident with people, not the first clan at a mark; and a civ's
//! Standing. Read from the world as `allegiance` and `stats` leave it at the end of a turn.

use serde::{Deserialize, Serialize};

use super::{Cmp, Reader};
use crate::stage::TileRef;
use crate::units::EPS;
use crate::{allegiance, stats, World};

/// The living clans (people above 0) whose home is `at`, counted: all of them, or those of one civ
/// (`civ`), those unaligned (`unaligned`), those a civ's army freed on the completed turn
/// (`freedBy`). Every filter given must hold; `eq`/`gt`/`lt` bound the count.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Residents {
    pub at: TileRef,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub civ: Option<usize>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub unaligned: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freed_by: Option<usize>,
    #[serde(flatten)]
    pub cmp: Cmp,
}

/// A civ's Standing (`stats::standing`) as a share of all people, from 0 to 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub civ: usize,
    #[serde(flatten)]
    pub cmp: Cmp,
}

/// A civ's Standing is the people of its aligned clans and its units over everyone's, counted here from
/// the clans and units themselves: land, a claim and a clan unaligned on its land add nothing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StandingSum {
    pub civ: usize,
}

impl Reader<'_> {
    /// How many clans match `r`.
    pub fn count_residents(&self, r: &Residents, w: &World) -> Result<f64, String> {
        let home = self.tile(&r.at)?;
        let civ = r.civ.map(|k| self.civ(k)).transpose()?;
        let by = r.freed_by.map(|k| self.civ(k)).transpose()?;
        let n = w
            .clans
            .values()
            .filter(|k| k.home == home && k.people > EPS)
            .filter(|k| civ.is_none_or(|c| k.civ == Some(c)))
            .filter(|k| !r.unaligned || k.civ.is_none())
            .filter(|k| by.is_none_or(|b| allegiance::freed(w, k.id).is_some_and(|f| f.by == b)))
            .count();
        Ok(n as f64)
    }

    pub fn residents(&self, r: &Residents, w: &World) -> Result<bool, String> {
        r.cmp.holds(self.count_residents(r, w)?)
    }

    pub fn standing(&self, s: &Standing, w: &World) -> Result<bool, String> {
        let x = stats::standing(w).get(&self.civ(s.civ)?).copied().unwrap_or(0.0);
        s.cmp.holds(x)
    }

    pub fn standing_sum(&self, s: &StandingSum, w: &World) -> Result<bool, String> {
        let civ = self.civ(s.civ)?;
        let mine = w.clans.values().filter(|k| k.civ == Some(civ)).map(|k| k.people).sum::<f64>()
            + w.units.values().filter(|u| u.civ == civ).map(|u| u.people).sum::<f64>();
        let all = w.clans.values().map(|k| k.people).sum::<f64>() + w.units.values().map(|u| u.people).sum::<f64>();
        let x = stats::standing(w).get(&civ).copied().unwrap_or(0.0);
        Ok(all > 0.0 && (x - mine / all).abs() < 1e-9)
    }

    pub fn standing_sum_words(&self, s: &StandingSum, w: &World) -> String {
        format!(
            "{}'s Standing is its aligned clans' and units' people over everyone's: land counts for nothing",
            self.civ_name(s.civ, w)
        )
    }

    pub fn residents_words(&self, r: &Residents, w: &World) -> String {
        let at = self.tile_words(&r.at, w);
        let mut kind = String::from("clans");
        if let Some(k) = r.civ {
            kind = format!("clans of {}", self.civ_name(k, w));
        }
        if r.unaligned {
            kind = "unaligned clans".into();
        }
        if let Some(k) = r.freed_by {
            kind = format!("{kind} freed by {}'s army (one more turn alone there wins them)", self.civ_name(k, w));
        }
        format!("{} {kind} live at {at}", r.cmp.words())
    }

    pub fn standing_words(&self, s: &Standing, w: &World) -> String {
        format!("{}'s Standing is {} of all people", self.civ_name(s.civ, w), s.cmp.words())
    }
}
