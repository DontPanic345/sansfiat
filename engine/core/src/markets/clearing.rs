//! The clearing: at each market, one row per owner, with what it brought, what it kept and its worth. Clans,
//! armies and the civ whose capital market it is all post through `Row`; the barter (`market::clear`) allots
//! what was brought, and `settle` puts each row's part back with its owner.

use crate::beer;
use crate::civs;
use crate::clans::nutrition;
use crate::data::*;
use crate::exchange;
use crate::gifts;
use crate::ledger;
use crate::market::{add, clear, wares, Basket, Params};
use crate::settle as settlements;
use crate::world::World;

use super::{by_market, clan_row, Cleared};

/// Whose row it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owner {
    Clan(u32),
    Unit(u32),
    Civ(u32),
}

/// One owner in a market's clearing.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub owner: Owner,
    /// What it offers.
    pub brought: Basket,
    /// What it holds besides: it stays with the owner.
    pub kept: Basket,
    /// What each good is worth to it (`market::demand`).
    pub worth: Basket,
}

/// The `trade` step, after harvest: each market clears, in id order, what its clans brought (`clear_at`).
pub fn trade(w: &mut World) {
    for c in w.civs.values_mut() {
        c.levied = 0.0;
        c.given = 0.0;
    }
    for m in w.markets.values_mut() {
        m.cleared.clear();
    }
    w.traded.clear();
    w.levied.clear();
    w.settle_levied.clear();
    exchange::begin(w);
    let index = by_market(w);
    let mids: Vec<u32> = w.markets.keys().copied().collect();
    for mid in mids {
        civs::levy(w, mid);
        clear_at(w, mid, index.get(&mid).map_or(&[], Vec::as_slice));
    }
}

/// One clearing at `mid`: the rows of the clans `ids`, then of the units whose line ends there
/// (`exchange::unit_rows`), then of the civ whose capital market it is. The feast and the gift come first.
fn clear_at(w: &mut World, mid: u32, ids: &[u32]) {
    let mut rows: Vec<Row> = ids.iter().map(|id| clan_row(w, &w.clans[id], mid)).collect();
    if w.config.exchange {
        rows.extend(exchange::unit_rows(w, mid));
    }
    // Before the food gift, so the store the capital keeps back is read with the beer drunk.
    beer::feast(w, mid, ids);
    let host = host(w, mid, &mut rows[..ids.len()]);
    let posted = host.as_ref().map(|r| r.owner);
    rows.extend(host);

    let brought: Vec<Basket> = rows.iter().map(|r| r.brought).collect();
    let worths: Vec<Basket> = rows.iter().map(|r| r.worth).collect();
    let m = w.markets.get_mut(&mid).unwrap();
    let c = clear(&brought, &worths, &m.prices, &Params::default());
    if c.cleared {
        m.prices = c.prices;
        m.goods = c.goods.clone();
        // What the clearing swapped for each clan: half the food that moved, per person.
        for (i, id) in ids.iter().enumerate() {
            let moved: f64 = c.after[i].iter().zip(&brought[i]).map(|(a, b)| (a - b).abs()).sum();
            w.traded.insert(*id, 0.5 * moved / w.clans[id].people);
        }
    }
    let volume: f64 = c.volume.iter().sum();
    m.volume = volume;
    m.wares = wares(&c.volume);
    m.ware = c.volume;
    m.traders = ids.len();
    m.activity = MARKET.fade * m.activity + (1.0 - MARKET.fade) * ids.len() as f64;
    if c.cleared {
        let nets = c.after.iter().zip(&brought).map(|(a, b)| std::array::from_fn(|g| a[g] - b[g])).collect();
        m.cleared.push(Cleared { nets, prices: c.prices });
    }
    if volume > 0.0 {
        w.note(mid, "its clans traded here: traders swapped goods".to_string());
    }
    if c.cleared && w.config.exchange && wares(&c.volume) > 0.0 {
        exchange::pass_lots(w, mid, &rows, &c.after);
    }
    // Trade leaning, to a civ that posted at its capital's market.
    let leans = posted.filter(|_| c.cleared);
    for (row, after) in rows.iter().zip(&c.after) {
        if let (Owner::Clan(id), Some(Owner::Civ(civ))) = (row.owner, leans) {
            lean(w, id, civ, row, after);
        }
        settle(w, mid, row, after);
    }
}

/// The civ that gives at `mid`, playing: its gift goes into the clans' rows from what its store there holds
/// beyond its keep, and at its capital's market it posts the rest of that as a row. A settlement's store gives
/// and posts nothing.
fn host(w: &mut World, mid: u32, clans: &mut [Row]) -> Option<Row> {
    if !w.phase.playing() {
        return None;
    }
    let capital = civs::alive(w).find(|c| c.market == mid).map(|c| (c.id, c.capital));
    if let Some((civ, tile)) = capital {
        let spare = gifts::spare(w, civ, tile);
        let given = gifts::give(w, civ, mid, tile, clans, spare);
        return civs::post(w, civ, (spare - given).max(0.0));
    }
    let (civ, tile) = settlements::of_market(w, mid).map(|s| (s.civ, s.tile))?;
    let spare = gifts::spare(w, civ, tile);
    gifts::give(w, civ, mid, tile, clans, spare);
    None
}

/// Clan `id` leans to `civ` for the food a person it gained in the clearing, `civ`'s own clans included.
fn lean(w: &mut World, id: u32, civ: u32, row: &Row, after: &Basket) {
    let clan = w.clans.get_mut(&id).unwrap();
    let p = clan.people;
    let gained = (nutrition(after, p) - nutrition(&row.brought, p)).max(0.0);
    if gained > 0.0 {
        *clan.leaning.entry(civ).or_insert(0.0) += LEANING.trade * gained / p;
    }
}

/// Gives a row's owner its part of the clearing at `mid`, `after`, on top of what it kept.
fn settle(w: &mut World, mid: u32, row: &Row, after: &Basket) {
    match row.owner {
        Owner::Clan(id) => {
            w.clans.get_mut(&id).unwrap().basket = std::array::from_fn(|g| after[g] + row.kept[g]);
        }
        Owner::Unit(id) => exchange::settle_unit(w, mid, id, row, after),
        Owner::Civ(id) => {
            let capital = w.civs[&id].capital;
            ledger::with(w, id, capital, ledger::Cause::Market, |a| add(&mut a.store, after));
        }
    }
}
