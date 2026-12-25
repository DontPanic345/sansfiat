//! Gifts: a civ gives food at the market of its capital and of each settlement of its own, to the
//! clans there that aren't its own, from the store there. `Civ.gift` is one number a turn for the civ,
//! shared over those markets by the leaning weight of the clans at each (`leaning::weight`); markets
//! clear in id order, so what one store can't give passes on to the later ones. Units eat first
//! (`held_back`). With `Config.gifts` off nothing is given.

use serde::Serialize;

use crate::civs;
use crate::data::*;
use crate::land::{cost_map, grid};
use crate::leaning;
use crate::ledger;
use crate::market::{total, Basket};
use crate::markets::clearing::{Owner, Row};
use crate::settle;
use crate::units;
use crate::world::World;

/// The markets `civ` gives at, by id, each with its store's tile.
pub fn markets_of(w: &World, civ: u32) -> Vec<(u32, usize)> {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else { return Vec::new() };
    let mut out: Vec<(u32, usize)> =
        std::iter::once((c.market, c.capital)).chain(settle::of(w, civ).map(|s| (s.market, s.tile))).collect();
    out.sort_unstable();
    out
}

/// The clans at market `mid` that aren't `civ`'s, in id order.
fn others(w: &World, civ: u32, mid: u32) -> impl Iterator<Item = &crate::Clan> {
    w.clans.values().filter(move |k| k.market == Some(mid) && k.civ != Some(civ))
}

/// The weight of the clans at `mid` that aren't `civ`'s: what its share of the gift is in proportion to.
fn weight(w: &World, civ: u32, mid: u32) -> f64 {
    others(w, civ, mid).map(leaning::weight).sum()
}

/// What `civ` may give at market `mid` this turn: what is left of its gift, in the share of this
/// market's weight among it and the civ's markets still to clear.
fn pool(w: &World, civ: u32, mid: u32) -> f64 {
    if !w.config.gifts {
        return 0.0;
    }
    let c = &w.civs[&civ];
    let to_come: f64 = markets_of(w, civ).into_iter().filter(|&(m, _)| m >= mid).map(|(m, _)| weight(w, civ, m)).sum();
    if to_come <= 0.0 {
        return 0.0;
    }
    (c.gift - c.given).max(0.0) * weight(w, civ, mid) / to_come
}

/// The food the units that draw on `civ`'s store on `tile` will take this turn. An army whose line home
/// ends there takes its pack's room and a turn's eating, at most what the line carries. A scout standing
/// there fills to two turns' eating, or with an errand to `SCOUT.out` of its pack.
fn draws(w: &World, civ: u32, tile: usize) -> f64 {
    w.units
        .values()
        .filter(|u| u.civ == civ)
        .map(|u| {
            let held = total(&u.store);
            if u.camp().is_some() {
                match units::store_line(w, u.id) {
                    Some((path, _, carry)) if path.last().copied().unwrap_or(u.home) == tile => {
                        ((units::cap_of(u) - held).max(0.0) + u.eats()).min(carry)
                    }
                    _ => 0.0,
                }
            } else if u.home == tile {
                let s = u.scout().expect("a scout");
                let errand = (s.route.is_some() && !s.built) || s.dest.is_some_and(|d| d != u.home);
                let want = if errand { SCOUT.out * units::cap_of(u) } else { 2.0 * u.eats() };
                (want - held).max(0.0)
            } else {
                0.0
            }
        })
        .sum()
}

/// What `civ`'s store on `tile` keeps from giving: what its units will draw this turn, and at the
/// capital at least `civs::keep`.
pub fn held_back(w: &World, civ: u32, tile: usize) -> f64 {
    let units = draws(w, civ, tile);
    if w.civs.get(&civ).is_some_and(|c| c.capital == tile) {
        units.max(civs::keep(w, civ))
    } else {
        units
    }
}

/// What `civ`'s store on `tile` holds beyond `held_back`.
pub(crate) fn spare(w: &World, civ: u32, tile: usize) -> f64 {
    (settle::store(w, civ, tile).map_or(0.0, |s| total(&s.store)) - held_back(w, civ, tile)).max(0.0)
}

/// `civ`'s gift at market `mid`, its store on `tile`, at most `spare`: the clans there that aren't its
/// own each take their share into what their row in `clans` keeps, and lean to it.
/// Returns the food given.
pub(crate) fn give(w: &mut World, civ: u32, mid: u32, tile: usize, clans: &mut [Row], spare: f64) -> f64 {
    let (others, mut gifts): (Vec<u32>, Vec<Basket>) = clans
        .iter()
        .filter_map(|r| match r.owner {
            Owner::Clan(id) if w.clans[&id].civ != Some(civ) => Some((id, r.kept)),
            _ => None,
        })
        .unzip();
    let amount = pool(w, civ, mid).min(spare);
    let given = leaning::give(w, civ, &others, &mut gifts, amount, tile);
    for (&id, gift) in others.iter().zip(gifts) {
        let row = clans.iter_mut().find(|r| r.owner == Owner::Clan(id)).expect("a clan's row");
        row.kept = gift;
    }
    if given > 0.0 {
        let place = if w.civs[&civ].capital == tile { "its market" } else { "a settlement's market" };
        w.note(civ, format!("gave food to {} clan(s) at {place} that are not its own", others.len()));
    }
    let c = w.civs.get_mut(&civ).unwrap();
    c.given += given;
    c.gifted += given;
    given
}

/// The clans not `civ`'s own at any of its markets: the clans its gift reaches next time they meet.
pub fn gift_reach(w: &World, civ: u32) -> usize {
    markets_of(w, civ).into_iter().map(|(m, _)| others(w, civ, m).count()).sum()
}

/// A market a civ gives at.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    pub market: u32,
    pub tile: usize,
    /// The clans there now that aren't the civ's.
    pub clans: usize,
    /// The food given there last turn (`ledger`).
    pub given: f64,
}

/// Each market `civ` gives at, by id.
pub fn gift_places(w: &World, civ: u32) -> Vec<Place> {
    markets_of(w, civ)
        .into_iter()
        .map(|(market, tile)| Place {
            market,
            tile,
            clans: others(w, civ, market).count(),
            given: (-total(&ledger::of(w, civ, tile).gift)).max(0.0),
        })
        .collect()
}

/// The nearest market, not one `civ` gives at, with a clan not its own.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Near {
    pub market: u32,
    pub tile: usize,
    /// The civ's store the steps are counted from.
    pub from: usize,
    pub steps: i32,
    /// The clans there that aren't the civ's.
    pub clans: usize,
}

/// The eligible market with the cheapest walk from any store. Ties go to the lower market id,
/// then the first store. The steps shown are steps on that walk, including detours.
pub fn gift_near(w: &World, civ: u32) -> Option<Near> {
    let mine = markets_of(w, civ);
    if mine.is_empty() {
        return None;
    }
    let candidates: Vec<_> = w
        .markets
        .values()
        .filter(|m| !mine.iter().any(|&(id, _)| id == m.id))
        .filter_map(|m| {
            let clans = others(w, civ, m.id).count();
            (clans > 0).then_some((m, clans))
        })
        .collect();
    if candidates.is_empty() {
        return None;
    }
    let (_, market, from, tile, clans) = settle::roots(w, civ)
        .into_iter()
        .filter_map(|from| {
            let costs = cost_map(w, &[from], f64::INFINITY, |i| units::line::walkable(w, i));
            candidates
                .iter()
                .filter_map(|&(m, clans)| Some((grid(*costs.get(&m.tile)?), m.id, from, m.tile, clans)))
                .min()
        })
        .min_by_key(|&(cost, market, ..)| (cost, market))?;
    let (path, _) = units::path_between(w, from, tile)?;
    Some(Near { market, tile, from, steps: path.len() as i32, clans })
}

/// What the gift reaches, in words: each place with its clans and what it was given, or with no clan
/// at any, the nearest market where clans that aren't the civ's trade.
pub fn reach_words(w: &World, civ: u32) -> String {
    let store =
        |tile: usize| settle::seat(w, civ, tile).map_or_else(String::new, |s| s.name(w).replace("its ", "your "));
    let reach = gift_reach(w, civ);
    if reach > 0 {
        let places: Vec<String> = gift_places(w, civ)
            .iter()
            .filter(|p| p.clans > 0 || p.given > 0.0)
            .map(|p| format!("{}: {} clan(s), gave {:.1}", store(p.tile), p.clans, p.given))
            .collect();
        let clans = if reach == 1 { "1 clan".to_string() } else { format!("{reach} clans") };
        return format!("reaches {clans} ({})", places.join("; "));
    }
    near_words(w, civ, gift_near(w, civ))
}

/// With a gift that reaches no clan, the nearest market where clans that aren't `civ`'s trade
/// (`gift_near`), in words.
pub fn near_words(w: &World, civ: u32, near: Option<Near>) -> String {
    let Some(n) = near else {
        return "reaches no clan: no reachable market has a clan that isn't yours".to_string();
    };
    let from = settle::seat(w, civ, n.from).map_or_else(String::new, |s| s.name(w).replace("its ", "your "));
    format!(
        "reaches no clan: the nearest market where clans that aren't yours trade is at {}, {} steps from {from}: {} clan{}",
        w.at(n.tile),
        n.steps,
        n.clans,
        if n.clans == 1 { "" } else { "s" }
    )
}
