//! A stage test's facts on a clan and its herd: the clan living on a tile, read through the engine's own
//! queries. `stage_fact.rs` holds them as `Fact::Clan`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::clans::Clan;
use crate::data::{ANIMALS, BEER, GOOD, N};
use crate::jobs::Job;
use crate::land::steps;
use crate::market::{total, weight};
use crate::markets::clearing::Owner;
use crate::stage::TileRef;
use crate::stage_fact::{Cmp, Reader};
use crate::trading;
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
    /// The days it gave to trading last turn.
    TradeDays {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The days its producing jobs took last turn: every job but trading, brewing included.
    MakingDays {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// Every working day of last turn went to trading (`trading::trader`).
    Trader { at: TileRef },
    /// The food it harvested last turn.
    Harvest {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The weight of what it carried to its second market this turn.
    Load {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The food it bought at its second market this turn, all of it sold by other rows of that clearing, every
    /// good of which balances.
    Bought {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// Its route runs to the market on `to`.
    Routed { at: TileRef, to: TileRef },
    /// Its route was cut this turn at `tile`.
    Cut { at: TileRef, tile: TileRef },
    /// Its route's walk passes over `over`.
    Walks { at: TileRef, over: TileRef },
}

/// The food `c` bought at its second market this turn, if every good of that clearing balances and its other rows
/// sold that food; else 0.
fn bought(w: &World, c: &Clan) -> f64 {
    let Some(t) = &c.trading else { return 0.0 };
    let Some(rows) = w.markets.get(&t.market).and_then(|m| m.cleared.last()).map(|x| &x.rows) else { return 0.0 };
    let balanced = (0..N).all(|g| rows.iter().map(|r| r.net[g]).sum::<f64>().abs() < 1e-9);
    let mine = |r: &&crate::markets::clearing::Settled| r.owner == Owner::Clan(c.id);
    let Some(row) = rows.iter().find(mine) else { return 0.0 };
    let food = |r: &crate::markets::clearing::Settled| (0..N).filter(|&g| GOOD[g].eaten).map(|g| r.net[g]).sum::<f64>();
    let others: f64 = rows.iter().filter(|r| !mine(r)).map(food).sum();
    let got = food(row);
    if balanced && got > 0.0 && (got + others).abs() < 1e-9 {
        got
    } else {
        0.0
    }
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
            | ClanFact::HerdRose { at }
            | ClanFact::TradeDays { at, .. }
            | ClanFact::MakingDays { at, .. }
            | ClanFact::Trader { at }
            | ClanFact::Harvest { at, .. }
            | ClanFact::Load { at, .. }
            | ClanFact::Bought { at, .. }
            | ClanFact::Routed { at, .. }
            | ClanFact::Cut { at, .. }
            | ClanFact::Walks { at, .. } => at,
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
            ClanFact::TradeDays { cmp, .. } => cmp.holds(c.worked[Job::Trade as usize])?,
            ClanFact::MakingDays { cmp, .. } => {
                cmp.holds(c.worked.iter().sum::<f64>() - c.worked[Job::Trade as usize])?
            }
            ClanFact::Trader { .. } => trading::trader(c),
            ClanFact::Harvest { cmp, .. } => cmp.holds(total(&c.harvest))?,
            ClanFact::Load { cmp, .. } => cmp.holds(c.trading.as_ref().map_or(0.0, |t| weight(&t.offer)))?,
            ClanFact::Bought { cmp, .. } => cmp.holds(bought(w, c))?,
            ClanFact::Routed { to, .. } => {
                let to = r.tile(to)?;
                c.trading.as_ref().is_some_and(|t| w.markets.get(&t.market).is_some_and(|m| m.tile == to))
            }
            ClanFact::Cut { tile, .. } => {
                let tile = r.tile(tile)?;
                c.route_end
                    .as_ref()
                    .is_some_and(|e| e.why == trading::Why::Cut && e.tile == Some(tile) && e.turn + 1 == w.turn)
            }
            ClanFact::Walks { over, .. } => {
                let over = r.tile(over)?;
                c.trading.as_ref().is_some_and(|t| t.path.contains(&over))
            }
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
            ClanFact::TradeDays { cmp, .. } => format!("{clan} gives {} days to trading", cmp.words()),
            ClanFact::MakingDays { cmp, .. } => format!("{clan} gives {} days to making anything", cmp.words()),
            ClanFact::Trader { .. } => format!("{clan} is a trader"),
            ClanFact::Harvest { cmp, .. } => format!("{clan} harvests {} food", cmp.words()),
            ClanFact::Load { cmp, .. } => format!("{clan} carries {} weight to its second market", cmp.words()),
            ClanFact::Bought { cmp, .. } => format!("{clan} buys {} food there, sold by others", cmp.words()),
            ClanFact::Routed { to, .. } => format!("{clan} trades to the market at {}", r.tile_words(to, w)),
            ClanFact::Cut { tile, .. } => format!("the route of {clan} is cut at {}", r.tile_words(tile, w)),
            ClanFact::Walks { over, .. } => format!("the route of {clan} passes {}", r.tile_words(over, w)),
        }
    }
}
