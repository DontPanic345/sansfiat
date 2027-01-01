//! Beer in the judge, from the pick to +200, per civ and in total: the clans whose market is a living civ's
//! (its capital's or a settlement's) at +200 and the mean over the turns, the capitals that read as towns, the
//! beer brewed and the beer given a turn, the turns a feast was held and the first after the pick, and the
//! salt or obsidian its stores hold at +200. Read after each turn and reported as the `beer` group; the world
//! is only read.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;

use crate::beer;
use crate::civs::alive;
use crate::data::BEER;
use crate::judge_goods::{wares, HELD};
use crate::ledger;
use crate::settle;
use crate::towns::towns;
use crate::world::World;

/// Turns sampled after the pick.
const TO: u32 = 200;

/// One civ over the watch: its counts at +200, and the means over the turns.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct BeerCiv {
    /// Clans whose market is this civ's at +200 (its capital's or a settlement's), and the mean over the turns.
    pub clans_200: u32,
    pub clans_mean: f64,
    /// Its capital reads as a town at +200 (1 or 0), and the mean over the turns.
    pub capital_town_200: u32,
    pub capital_town_mean: f64,
    /// Beer brewed a turn by the clans it has, and beer given a turn at its stores: the means over the turns.
    pub brewed_mean: f64,
    pub given_mean: f64,
    /// Turns it held a feast (beer given at one of its stores), over the turns.
    pub feast_turns: u32,
    /// Its stores (capital and settlements) holding salt or obsidian at +200.
    pub wares_200: u32,
}

/// The beer group: per civ, and in total over the civs.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct BeerScores {
    pub civs: BTreeMap<u32, BeerCiv>,
    /// The sums over the civs; `feast_turns` counts the turns any civ held a feast, and the means are over
    /// every clan and store.
    pub total: BeerCiv,
    /// Turns after the pick of the first feast held (`None` with none), and the civs that held one.
    pub first_feast: Option<u32>,
    pub civs_feasting: u32,
    /// The civs alive at +200: the capitals a capital town is read against.
    pub capitals_200: u32,
}

/// A civ's sums over the turns as the watch carries them.
#[derive(Clone, Debug, Default)]
struct Sums {
    clans: f64,
    capital: f64,
    brewed: f64,
    given: f64,
    feast_turns: u32,
    clans_200: u32,
    capital_200: u32,
    wares_200: u32,
}

/// The beer counts as the watch carries them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Beer {
    civs: BTreeMap<u32, Sums>,
    /// Beer brewed by every clan, aligned or not, and turns any civ held a feast.
    brewed_all: f64,
    any_feast: u32,
    first_feast: Option<u32>,
    /// Turns scored so far, up to `TO`; the civs alive at +200.
    turns: u32,
    capitals_200: u32,
}

impl Beer {
    /// The civs at the pick, each with no turns yet.
    pub(crate) fn pick(w: &World) -> Beer {
        Beer { civs: w.civs.keys().map(|&id| (id, Sums::default())).collect(), ..Beer::default() }
    }

    /// Scores the turn that has just ended, to +200.
    pub(crate) fn turn(&mut self, w: &World) {
        if self.turns == TO {
            return;
        }
        self.turns += 1;
        let now = self.turns;

        // Clans at each civ's markets: a market is the civ's when `beer::host` gives it.
        let hosts: BTreeMap<u32, u32> =
            w.markets.keys().filter_map(|&m| beer::host(w, m).map(|(civ, _)| (m, civ))).collect();
        let mut at_civ: BTreeMap<u32, u32> = BTreeMap::new();
        let mut brewed: BTreeMap<u32, f64> = BTreeMap::new();
        for c in w.clans.values() {
            if let Some(&civ) = c.market.and_then(|m| hosts.get(&m)) {
                *at_civ.entry(civ).or_default() += 1;
            }
            self.brewed_all += c.brewed;
            if let Some(civ) = c.civ {
                *brewed.entry(civ).or_default() += c.brewed;
            }
        }

        // Capitals that read as towns, and the beer given at each civ's stores this turn (the ledger's feast).
        let capitals: BTreeMap<usize, u32> = alive(w).map(|c| (c.capital, c.id)).collect();
        let towned: BTreeSet<usize> = towns(w).iter().map(|t| t.tile).collect();
        let mut any = false;
        for civ in alive(w) {
            let stores: Vec<usize> = std::iter::once(civ.capital)
                .chain(w.settlements.values().filter(|s| s.civ == civ.id).map(|s| s.tile))
                .collect();
            let mut given = 0.0;
            let mut held_wares = 0;
            for &tile in &stores {
                given -= ledger::of(w, civ.id, tile).feast[BEER];
                if settle::store(w, civ.id, tile).is_some_and(|a| wares().any(|g| a.store[g] >= HELD)) {
                    held_wares += 1;
                }
            }
            let s = self.civs.entry(civ.id).or_default();
            s.clans += f64::from(at_civ.get(&civ.id).copied().unwrap_or(0));
            let capital_town = capitals.iter().filter(|(&t, &id)| id == civ.id && towned.contains(&t)).count();
            s.capital += capital_town as f64;
            s.brewed += brewed.get(&civ.id).copied().unwrap_or(0.0);
            s.given += given;
            if given > 0.0 {
                s.feast_turns += 1;
                any = true;
            }
            if now == TO {
                s.clans_200 = at_civ.get(&civ.id).copied().unwrap_or(0);
                s.capital_200 = capital_town as u32;
                s.wares_200 = held_wares;
            }
        }
        if any {
            self.any_feast += 1;
            self.first_feast.get_or_insert(now);
        }
        if now == TO {
            self.capitals_200 = alive(w).count() as u32;
        }
    }

    /// The group's scores: per civ, and the total.
    pub(crate) fn scores(&self) -> BeerScores {
        let n = f64::from(self.turns.max(1));
        let civ = |s: &Sums| BeerCiv {
            clans_200: s.clans_200,
            clans_mean: s.clans / n,
            capital_town_200: s.capital_200,
            capital_town_mean: s.capital / n,
            brewed_mean: s.brewed / n,
            given_mean: s.given / n,
            feast_turns: s.feast_turns,
            wares_200: s.wares_200,
        };
        let mut all = Sums::default();
        for s in self.civs.values() {
            all.clans += s.clans;
            all.capital += s.capital;
            all.given += s.given;
            all.clans_200 += s.clans_200;
            all.capital_200 += s.capital_200;
            all.wares_200 += s.wares_200;
        }
        let total = BeerCiv {
            clans_200: all.clans_200,
            clans_mean: all.clans / n,
            capital_town_200: all.capital_200,
            capital_town_mean: all.capital / n,
            brewed_mean: self.brewed_all / n,
            given_mean: all.given / n,
            feast_turns: self.any_feast,
            wares_200: all.wares_200,
        };
        BeerScores {
            civs: self.civs.iter().map(|(&id, s)| (id, civ(s))).collect(),
            total,
            first_feast: self.first_feast,
            civs_feasting: self.civs.values().filter(|s| s.feast_turns > 0).count() as u32,
            capitals_200: self.capitals_200,
        }
    }
}
