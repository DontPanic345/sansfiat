//! The clearing: at each market, one row per owner, with what it brought, what it kept and its worth. Clans,
//! armies and the civ whose capital market it is all post through `Row`; the barter (`market::clear`) allots
//! what was brought, and `settle` puts each row's part back with its owner. A clan has a row at its festival,
//! and one at any market it visits (`Visit`), each posted from what it holds as that market clears.

use crate::actors;
use crate::beer;
use crate::civs;
use crate::clans::{nutrition, Clan};
use crate::data::*;
use crate::exchange;
use crate::gifts;
use crate::ledger;
use crate::market::{add, clear, wares, weight, Basket, Clearing, Params};
use crate::settle as settlements;
use crate::trading;
use crate::world::World;

use std::collections::BTreeMap;

use serde::Serialize;

use super::{clan_row, Cleared};

/// Whose row it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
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

/// A clan's trip this turn from its festival to a second market, with wares out and what they buy back.
#[derive(Clone, Debug, PartialEq)]
pub struct Visit {
    /// Its festival, where the trip starts.
    pub from: u32,
    pub to: u32,
    /// The weight its walkers carry, the same each way.
    pub capacity: f64,
    /// The days the trip takes of its labour.
    pub days: f64,
    /// What a unit of each ware gains by going: it loads the most a weight first, and leaves at home what gains
    /// nothing.
    pub gain: Basket,
    /// What each good is worth to it at `to`.
    pub worth: Basket,
    /// What each good is worth to it at its festival this turn, where it may buy to carry or hold out to sell.
    pub worth_home: Basket,
}

/// What a visit came to.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Trip {
    pub clan: u32,
    pub from: u32,
    pub to: u32,
    pub capacity: f64,
    pub days: f64,
    /// What it carried there.
    pub offer: Basket,
    /// What it carried back: what it bought and what it didn't sell.
    pub back: Basket,
}

impl Trip {
    /// What it carried there and back again.
    pub fn unsold(&self) -> Basket {
        std::array::from_fn(|g| self.offer[g].min(self.back[g]))
    }

    /// What it bought (`+`) and sold (`-`): what came back unsold is neither.
    pub fn net(&self) -> Basket {
        std::array::from_fn(|g| self.back[g] - self.offer[g])
    }
}

/// One owner's row in a clearing that has been settled: a reading, for the judge and `inspect`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Settled {
    pub owner: Owner,
    /// For a visiting clan, the festival it came from.
    pub from: Option<u32>,
    pub brought: Basket,
    pub kept: Basket,
    pub worth: Basket,
    /// What it bought (`+`) and sold (`-`).
    pub net: Basket,
    /// Of what it sold, what last changed hands at another market (`exchange::crossed`).
    pub crossed: Basket,
    /// Whether it sold any such ware.
    pub crossing: bool,
}

/// The clans in one market's clearing, each in id order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Members {
    /// The clans whose festival it is.
    pub home: Vec<u32>,
    /// The clans that visit it.
    pub visiting: Vec<u32>,
}

/// Every market's members, from one pass over the clans. A visit counts when it goes from the clan's own festival
/// to another market that stands, with something to carry it.
pub fn members(w: &World, visits: &BTreeMap<u32, Visit>) -> BTreeMap<u32, Members> {
    let mut out: BTreeMap<u32, Members> = BTreeMap::new();
    for c in w.clans.values() {
        let Some(home) = c.market else { continue };
        out.entry(home).or_default().home.push(c.id);
        if let Some(v) = visits.get(&c.id) {
            if v.from == home && v.to != home && w.markets.contains_key(&v.to) && v.capacity > 0.0 {
                out.entry(v.to).or_default().visiting.push(c.id);
            }
        }
    }
    out
}

/// The `trade` step, after harvest: each market clears what its owners brought, with the clans whose trading job
/// takes them there (`trading::visits`), and each trader reads what its trip brought (`trading::record`).
pub fn trade(w: &mut World) {
    let visits = trading::visits(w);
    let trips = trade_with(w, &visits);
    trading::record(w, &trips);
}

/// Each market clears, in id order, with the clans whose festival it is and those that visit it (`visits`, by
/// clan). Returns what each visit came to, by clan.
pub fn trade_with(w: &mut World, visits: &BTreeMap<u32, Visit>) -> BTreeMap<u32, Trip> {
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
    let mut members = members(w, visits);
    let mids: Vec<u32> = w.markets.keys().copied().collect();
    let mut trips = BTreeMap::new();
    for mid in mids {
        civs::levy(w, mid);
        clear_at(w, mid, &members.remove(&mid).unwrap_or_default(), visits, &mut trips);
    }
    trips
}

/// A visiting clan's row: the wares it holds beyond what its household keeps (`actors::keeps_back`), the most
/// gain a weight first, up to what its walkers carry. It takes no food: food comes back.
fn visit_row(clan: &Clan, v: &Visit) -> Row {
    let back = actors::keeps_back(&clan.basket, clan.people);
    let mut goods: Vec<usize> =
        (0..N).filter(|&g| !GOOD[g].eaten && GOOD[g].uses != Use::Feast && v.gain[g] > 0.0).collect();
    let rate = |g: usize| v.gain[g] / GOOD[g].weight;
    goods.sort_by(|&a, &b| rate(b).total_cmp(&rate(a)));
    let mut room = v.capacity;
    let mut brought = [0.0; N];
    for g in goods {
        brought[g] = (clan.basket[g] - back[g]).max(0.0).min(room / GOOD[g].weight);
        room = (room - brought[g] * GOOD[g].weight).max(0.0);
    }
    let kept = std::array::from_fn(|g| clan.basket[g] - brought[g]);
    Row { owner: Owner::Clan(clan.id), brought, kept, worth: v.worth }
}

/// Clears `rows` at `prices` so that every visitor can carry home its part. `visiting` holds each visitor's row
/// and capacity. A visitor whose part is too heavy leaves some of its offer at home and the market clears again,
/// so nothing is cut from a part once allotted. After `VISIT.rounds`, one still too heavy offers nothing.
fn clear_within(rows: &mut [Row], visiting: &[(usize, f64)], prices: &Basket) -> Clearing {
    let mut start = *prices;
    let mut round = 0;
    loop {
        let brought: Vec<Basket> = rows.iter().map(|r| r.brought).collect();
        let worths: Vec<Basket> = rows.iter().map(|r| r.worth).collect();
        let c = clear(&brought, &worths, &start, &Params::default());
        let mut fits = true;
        for &(i, capacity) in visiting {
            let heavy = weight(&c.after[i]);
            // Its own offer fits by `visit_row`, to a rounding.
            if heavy <= capacity * (1.0 + 1e-12) {
                continue;
            }
            fits = false;
            let part = if round < VISIT.rounds { VISIT.trim * capacity / heavy } else { 0.0 };
            let row = &mut rows[i];
            for g in 0..N {
                let held = row.kept[g] + row.brought[g];
                row.brought[g] *= part;
                row.kept[g] = held - row.brought[g];
            }
        }
        if fits {
            return c;
        }
        // The next clearing is near this one.
        start = c.prices;
        round += 1;
    }
}

/// One clearing at `mid`: the rows of the clans whose festival it is, then of the units whose line ends there
/// (`exchange::unit_rows`), of the clans that visit, and of the civ whose capital market it is. The feast and the
/// gift come first, and only the festival's own clans have a part in them or count as its attendance.
fn clear_at(
    w: &mut World,
    mid: u32,
    members: &Members,
    visits: &BTreeMap<u32, Visit>,
    trips: &mut BTreeMap<u32, Trip>,
) {
    let ids = &members.home;
    let mut rows: Vec<Row> = ids
        .iter()
        .map(|id| {
            let row = clan_row(w, &w.clans[id], mid);
            match visits.get(id).filter(|v| v.from == mid) {
                Some(v) => Row { worth: v.worth_home, ..row },
                None => row,
            }
        })
        .collect();
    if w.config.exchange {
        rows.extend(exchange::unit_rows(w, mid));
    }
    let first = rows.len();
    rows.extend(members.visiting.iter().map(|id| visit_row(&w.clans[id], &visits[id])));
    let visiting: Vec<(usize, f64)> =
        members.visiting.iter().enumerate().map(|(k, id)| (first + k, visits[id].capacity)).collect();
    // Before the food gift, so the store the capital keeps back is read with the beer drunk.
    beer::feast(w, mid, ids);
    let host = host(w, mid, &mut rows[..ids.len()]);
    let posted = host.as_ref().map(|r| r.owner);
    rows.extend(host);

    let c = clear_within(&mut rows, &visiting, &w.markets[&mid].prices);
    // What each owner would use: a trader's bid to sell on elsewhere is no want of this market's.
    let uses: Vec<Basket> = rows
        .iter()
        .map(|r| match r.owner {
            Owner::Clan(id) if visits.contains_key(&id) => {
                let c = &w.clans[&id];
                actors::worths(&c.basket, c.people)
            }
            _ => r.worth,
        })
        .collect();
    let crossed = exchange::crossed(w, mid, &rows, &c.after);
    let m = w.markets.get_mut(&mid).unwrap();
    if c.cleared {
        m.prices = c.prices;
        m.goods = c.goods.clone();
        // What the clearing swapped for each clan: half the food that moved, per person.
        for (i, id) in ids.iter().enumerate() {
            let moved: f64 = c.after[i].iter().zip(&rows[i].brought).map(|(a, b)| (a - b).abs()).sum();
            w.traded.insert(*id, 0.5 * moved / w.clans[id].people);
        }
    }
    if w.config.trade && w.config.exchange {
        let brought: Vec<Basket> = rows.iter().map(|r| r.brought).collect();
        (m.supply, m.want) = trading::market_figures(&brought, &uses);
    }
    let volume: f64 = c.volume.iter().sum();
    m.volume = volume;
    m.wares = wares(&c.volume);
    m.ware = c.volume;
    m.traders = ids.len();
    m.activity = MARKET.fade * m.activity + (1.0 - MARKET.fade) * ids.len() as f64;
    // Owners still attend when nobody buys. Their rows then have zero net.
    if !rows.is_empty() {
        let settled = rows.iter().zip(&c.after).zip(crossed).enumerate().map(|(i, ((row, after), crossed))| Settled {
            owner: row.owner,
            from: i.checked_sub(first).and_then(|k| members.visiting.get(k)).map(|id| visits[id].from),
            brought: row.brought,
            kept: row.kept,
            worth: row.worth,
            net: std::array::from_fn(|g| after[g] - row.brought[g]),
            crossed,
            crossing: wares(&crossed) > 1e-9,
        });
        m.cleared.push(Cleared { rows: settled.collect(), prices: c.prices });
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
    for (&id, &(i, _)) in members.visiting.iter().zip(&visiting) {
        let v = &visits[&id];
        let (offer, back) = (rows[i].brought, c.after[i]);
        trips.insert(id, Trip { clan: id, from: v.from, to: v.to, capacity: v.capacity, days: v.days, offer, back });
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
