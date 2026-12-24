//! A stage test's facts on a clan and its herd: the clan living on a tile, read through the engine's own
//! queries. `stage_fact.rs` holds them as `Fact::Clan`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::{ANIMALS, BEER};
use crate::land::steps;
use crate::stage::TileRef;
use crate::stage_fact::{Cmp, Reader};
use crate::World;

/// A fact on the clan whose home is `at` (the lowest id there). False when no clan lives there.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ClanFact {
    /// The animals in its store.
    Animals {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The steps from its home to the furthest tile of its territory.
    Reach {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// Its share of days on fields.
    Fields {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// How far it leans to civ `civ`.
    Leans {
        at: TileRef,
        civ: usize,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The beer in its store.
    Beer {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The festival it goes to is civ `civ`'s capital market.
    Market { at: TileRef, civ: usize },
    /// The feast at the festival it goes to, 0 to 1 (`Market.feast`); 0 with no festival.
    Feast {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// Its breeding stock is larger than before the turn; false on turn 0.
    HerdRose { at: TileRef },
}

/// Every clan's breeding stock, by id: what `HerdRose` compares with after the turn.
pub fn stocks(w: &World) -> BTreeMap<u32, f64> {
    w.clans.values().map(|c| (c.id, c.stock())).collect()
}

impl ClanFact {
    fn at(&self) -> &TileRef {
        match self {
            ClanFact::Animals { at, .. }
            | ClanFact::Reach { at, .. }
            | ClanFact::Fields { at, .. }
            | ClanFact::Leans { at, .. }
            | ClanFact::Beer { at, .. }
            | ClanFact::Market { at, .. }
            | ClanFact::Feast { at, .. }
            | ClanFact::HerdRose { at } => at,
        }
    }

    pub(crate) fn eval(&self, r: &Reader, w: &World) -> Result<bool, String> {
        let home = r.tile(self.at())?;
        let Some(c) = w.clans.values().find(|k| k.home == home) else { return Ok(false) };
        Ok(match self {
            ClanFact::Animals { cmp, .. } => cmp.holds(c.store[ANIMALS])?,
            ClanFact::Reach { cmp, .. } => {
                cmp.holds(c.territory.iter().map(|&t| steps(w, c.home, t)).max().unwrap_or(0).into())?
            }
            ClanFact::Fields { cmp, .. } => cmp.holds(c.fields)?,
            ClanFact::Leans { civ, cmp, .. } => cmp.holds(c.leaning.get(&r.civ(*civ)?).copied().unwrap_or(0.0))?,
            ClanFact::Beer { cmp, .. } => cmp.holds(c.store[BEER])?,
            ClanFact::Market { civ, .. } => {
                let id = r.civ(*civ)?;
                c.market.is_some_and(|m| w.civs.get(&id).is_some_and(|k| k.market == m))
            }
            ClanFact::Feast { cmp, .. } => {
                cmp.holds(c.market.and_then(|m| w.markets.get(&m)).map_or(0.0, |m| m.feast))?
            }
            ClanFact::HerdRose { .. } => r.turn > 0 && r.stocks.get(&c.id).is_some_and(|&b| c.stock() > b + 1e-9),
        })
    }

    pub(crate) fn words(&self, r: &Reader, w: &World) -> String {
        let clan = format!("the clan at {}", r.tile_words(self.at(), w));
        match self {
            ClanFact::Beer { cmp, .. } => format!("{clan} has {} beer", cmp.words()),
            ClanFact::Market { civ, .. } => format!("{clan} goes to {}'s capital market", r.civ_name(*civ, w)),
            ClanFact::Feast { cmp, .. } => format!("the feast {clan} goes to is {}", cmp.words()),
            ClanFact::Animals { cmp, .. } => format!("{clan} has {} animals", cmp.words()),
            ClanFact::Reach { cmp, .. } => format!("{clan} reaches {} steps from home", cmp.words()),
            ClanFact::Leans { civ, cmp, .. } => format!("{clan} leans {} to {}", cmp.words(), r.civ_name(*civ, w)),
            ClanFact::Fields { cmp, .. } => format!("{clan} gives {} of its days to fields", cmp.words()),
            ClanFact::HerdRose { .. } => format!("the herd of {clan} is larger than a turn before"),
        }
    }
}
