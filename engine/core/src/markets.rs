//! Markets: where clans meet to trade, and in the pre-game a festival. A market forms where
//! clans have lived a long time with enough of them in reach; each clan walks one route to the
//! one worth most to it, if any is worth the walk; it clears their baskets by barter, and it
//! fades when nobody trades there.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::actors;
use crate::actors::{carriers, walk_cost, Carrier, Route};
use crate::beer;
use crate::civs;
use crate::clans::{nutrition, surplus, Clan};
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::exchange;
use crate::gifts;
use crate::homes;
use crate::land::{cost_map, passable, path};
use crate::ledger;
use crate::market::{clear, demand, take, total, wares, Basket, Params, FOOD_WORTH};
use crate::reach::{self, Scratch};
use crate::settle;
use crate::world::World;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Market {
    pub id: u32,
    pub tile: usize,
    /// The turn it formed.
    pub founded: u32,
    /// Last clearing's exchange ratios.
    pub prices: Basket,
    /// The goods last traded there: what clans expect to find.
    pub goods: Vec<usize>,
    /// Clans that came, smoothed over turns.
    pub activity: f64,
    /// Last turn's volume, summed over the goods.
    pub volume: f64,
    /// Clans that came last turn.
    pub traders: usize,
    /// People moved between its clans this turn.
    pub moved: f64,
    /// Whether its tile reads as a town (`towns.rs`): kept by the `markets` step, and read by no rule.
    #[serde(default, skip_serializing_if = "crate::towns::is_false")]
    pub town: bool,
    /// Last turn's volume of the goods that aren't eaten: the salt and obsidian that changed hands.
    #[serde(default)]
    pub wares: f64,
    /// Last turn's volume, good by good.
    #[serde(default)]
    pub ware: Basket,
    /// This turn's clearings here, each row's net and the prices it cleared at (`judge_trade`). Derived, not
    /// saved: the judge reads it in the turn, so the exchange-off control has its trade group too.
    #[serde(skip)]
    pub cleared: Vec<Cleared>,
    /// How full the cups at its feasts have been, 0 to 1, smoothed over turns (`beer.rs`).
    #[serde(default, skip_serializing_if = "crate::settling::is_none")]
    pub feast: f64,
    /// The feast clans are used to here, 0 to 1 (`beer.rs`).
    #[serde(default, skip_serializing_if = "crate::settling::is_none")]
    pub usual: f64,
    /// The last turn a feast was held here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feasted: Option<u32>,
}

/// One clearing at a market: each row's net (what it bought, `+`, and sold, `-`) and the prices it cleared at.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cleared {
    pub nets: Vec<Basket>,
    pub prices: Basket,
}

/// Path cost from the market's tile over passable tiles, out to `MARKET.reach`: the land around
/// it, for a centre's hearths and a civ's clans.
pub fn reach(w: &World, tile: usize) -> BTreeMap<usize, f64> {
    cost_map(w, &[tile], MARKET.reach, |i| passable(w, i))
}

/// What a clan wants from going to `m` besides trade, in labour: `MARKET.desire`, plus
/// `company` for each clan that came last turn up to `company_cap`, plus `gather_bonus` with a
/// surplus. What its feast adds is `beer::draw`.
pub fn desire(m: &Market, surplus: bool) -> f64 {
    let company = MARKET.company * m.traders.min(MARKET.company_cap) as f64;
    MARKET.desire + company + if surplus { MARKET.gather_bonus } else { 0.0 }
}

/// What a clan brings to a festival: the share of its food, the people who walk it there (one for each
/// walker's load of weight, at least one, `actors::carriers`) and the food it expects to gain by
/// trading it at the market's last prices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    pub share: f64,
    pub walkers: f64,
    pub gain: f64,
}

/// What a clan with `basket` and `people` would gain in food from bringing `share` of its food (and its
/// salt and obsidian, less what it keeps back) to `m`, trading it at the market's last prices over its own
/// goods and the goods the market last traded, by nutrition (`market::demand`, `clans::nutrition`).
pub fn gain(m: &Market, basket: &Basket, people: f64, share: f64) -> f64 {
    let back = actors::keeps_back(basket, people);
    let goods: Vec<usize> = (0..N).filter(|&g| basket[g] > 0.0 || m.goods.contains(&g)).collect();
    let brought: Basket = std::array::from_fn(|g| if GOOD[g].eaten { basket[g] * share } else { basket[g] - back[g] });
    let d = demand(&brought, &m.prices, &goods, &actors::worths(basket, people));
    let after: Basket = std::array::from_fn(|g| d[g] + basket[g] - brought[g]);
    (nutrition(&after, people) - nutrition(basket, people)).max(0.0)
}

/// What a clan with `basket` and `people` brings to `m` over a route of `walk` days a walker, there and
/// back. It brings its salt and obsidian (less the salt its own store will use, `actors::keeps_back`), and
/// its food a load at a time, each food in the same share. The first load goes whatever it has: it rides
/// with the walker who goes anyway. Each further load comes from its surplus (the food beyond a food a
/// person) and goes when the food it trades for (`gain`, at `CLAN.harvest_labour` a food) is worth more
/// than the days its walker spends on the route. It stops at the first load that costs more than it
/// brings. A clan on its festival's tile walks nothing, so it brings its whole surplus, and its first
/// load if that is more. `unit` is a walker's load (`Carry.load`, a clan's `Actor::carry`).
pub fn load(m: &Market, basket: &Basket, people: f64, walk: f64, unit: f64) -> Load {
    let back = actors::keeps_back(basket, people);
    let light: f64 = (0..N).filter(|&g| !GOOD[g].eaten).map(|g| (basket[g] - back[g]) * GOOD[g].weight).sum();
    let food: f64 = (0..N).filter(|&g| GOOD[g].eaten).map(|g| basket[g] * GOOD[g].weight).sum();
    let gain = |share: f64| gain(m, basket, people, share);
    let walkers = |share: f64| carriers(light + share * food, unit);
    // The first load: what the first walker carries beside the wares, whatever the clan has.
    let first = if food > 0.0 { ((unit - light) / food).clamp(0.0, 1.0) } else { 0.0 };
    // Its surplus: the food beyond a food a person.
    let most = if food > 0.0 { ((food - people) / food).clamp(0.0, 1.0) } else { 0.0 };
    if walk <= 0.0 {
        let share = first.max(most);
        return Load { share, walkers: walkers(share), gain: gain(share) };
    }
    let mut share = first;
    let mut got = gain(share);
    let mut k = 1.0;
    while share < most {
        k += 1.0;
        let next = ((k * unit - light) / food).clamp(0.0, most);
        let more = gain(next);
        if (more - got) * CLAN.harvest_labour <= walk * (walkers(next) - walkers(share)) {
            break;
        }
        share = next;
        got = more;
    }
    Load { share, walkers: walkers(share), gain: got }
}

/// What `clan` would bring to market `market` over a path costing `cost` (`land::path`'s, one way), from
/// what it expects to have: its store and last turn's harvest.
pub fn load_to(w: &World, clan: &Clan, market: u32, cost: f64) -> Load {
    let larder = clan.larder();
    let b: Basket = std::array::from_fn(|f| larder[f] + clan.harvest[f]);
    load(&w.markets[&market], &b, clan.people, walk_cost(cost, 1.0), walker_load(w, clan))
}

/// What one of `clan`'s walkers carries to a festival: with its herd (`Clan::carry`), or bare where
/// `Config.pack` is off.
fn walker_load(w: &World, clan: &Clan) -> f64 {
    if w.config.pack {
        clan.carry(Carrier::Clan).load
    } else {
        Carrier::Clan.base().load
    }
}

/// What a clan with a herd takes to its festival and what its animals carry of it, `(animals, food)`:
/// the food of `load_to`'s share over the route it walks, the animals' part the share of a walker's
/// load that is theirs. `None` without animals, a festival or food to take.
pub fn beast_load(w: &World, clan: &Clan) -> Option<(f64, f64)> {
    let (market, route) = (clan.market?, clan.routes.first()?);
    let (unit, base) = (walker_load(w, clan), Carrier::Clan.base().load);
    if !w.markets.contains_key(&market) || unit <= base {
        return None;
    }
    let larder = clan.larder();
    let b: Basket = std::array::from_fn(|f| larder[f] + clan.harvest[f]);
    let share = load(&w.markets[&market], &b, clan.people, route.cost / clan.walkers.max(1.0), unit).share;
    let food = share * (0..N).filter(|&g| GOOD[g].eaten).map(|g| b[g]).sum::<f64>();
    (food > 0.0).then_some((food * (1.0 - base / unit), food))
}

/// A clan's festival route to `market` over `path` costing `cost` one way: its yearly cost is the walk
/// times its walkers (`load_to`).
pub fn route(w: &World, clan: &Clan, market: u32, path: Vec<usize>, cost: f64) -> (Route, f64) {
    let walkers = load_to(w, clan, market, cost).walkers;
    (Route { to: w.markets[&market].tile, path, cost: walk_cost(cost, 1.0) * walkers }, walkers)
}

/// A festival in reach of a home: its id, the cheapest route's cost from the home and its tiles
/// (`land::path`'s, after the home, ending at the festival).
pub struct Festival {
    pub market: u32,
    pub cost: f64,
    pub path: Vec<usize>,
}

/// The festivals whose route from `home` costs at most `MARKET.reach_walk / 2`, in id order, with
/// their routes. Empty unless a festival lies within `most / DAY` steps of `home`: a bare step costs
/// `DAY`, and a clan's festivals are no further than that. One search serves every clan on `home`.
pub fn festival_costs(w: &World, s: &mut Scratch, home: usize) -> Vec<Festival> {
    let most = MARKET.reach_walk / 2.0;
    let h = w.tiles[home].hex();
    if !w.markets.values().any(|m| f64::from(w.tiles[m.tile].hex().distance(h)) <= most / DAY) {
        return Vec::new();
    }
    let tiles: Vec<usize> = w.markets.values().map(|m| m.tile).collect();
    let mut found = reach::settle(w, s, home, most, &tiles);
    w.markets
        .values()
        .filter_map(|m| {
            let (cost, path) = found.remove(&m.tile)?;
            Some(Festival { market: m.id, cost, path })
        })
        .collect()
}

/// What `clan` would make of going to each festival whose route from its home costs at most
/// `MARKET.reach_walk`, in id order: the festival's id, its worth (what its `load` there gains × harvest_labour +
/// desire + its feast's draw − route cost) and the route's cost, the walk times the load's walkers.
pub fn worths(w: &World, clan: &Clan) -> Vec<(u32, f64, f64)> {
    let festivals = festival_costs(w, &mut Scratch::new(w), clan.home);
    worths_from(w, clan, &festivals)
}

/// `worths`, read from the festivals in reach of the clan's home (`festival_costs`).
fn worths_from(w: &World, clan: &Clan, festivals: &[Festival]) -> Vec<(u32, f64, f64)> {
    let surplus = total(&clan.larder()) >= MARKET.surplus_at * clan.people;
    // A civ clan is drawn to its capital's market, and to its civ's settlements'.
    let capital = clan.civ.and_then(|c| w.civs.get(&c)).map(|c| c.market);
    let of_settlement =
        |m: u32| clan.civ.is_some() && crate::settle::of_market(w, m).is_some_and(|s| Some(s.civ) == clan.civ);
    festivals
        .iter()
        .map(|f| {
            let m = &w.markets[&f.market];
            let load = load_to(w, clan, m.id, f.cost);
            let cost = walk_cost(f.cost, 1.0) * load.walkers;
            let pull = if Some(m.id) == capital || of_settlement(m.id) { CIV.pull } else { 0.0 };
            (m.id, load.gain * CLAN.harvest_labour + desire(m, surplus) + beer::draw(m, cost) + pull - cost, cost)
        })
        .collect()
}

/// The festival a clan goes to, from `worths`: the best worth above 0 (ties to the lower id). A clan
/// that has gone to its current festival (`turns` in a row) fewer than `MARKET.keep_turns` keeps it
/// whatever the worths; after that it keeps it while its worth is above `−MARKET.stay_margin` and no
/// other beats it by `MARKET.switch_margin`. A current festival not among the worths (faded, or out
/// of reach) is no festival.
pub fn choose(worths: &[(u32, f64, f64)], current: Option<u32>, turns: u32) -> Option<u32> {
    let best = worths.iter().filter(|w| w.1 > 0.0).fold(None, |b: Option<&(u32, f64, f64)>, w| match b {
        Some(b) if b.1 >= w.1 => Some(b),
        _ => Some(w),
    });
    match worths.iter().find(|w| Some(w.0) == current) {
        Some(cur) if turns < MARKET.keep_turns => Some(cur.0),
        Some(cur) if cur.1 > -MARKET.stay_margin => match best {
            Some(b) if b.1 > cur.1 + MARKET.switch_margin => Some(b.0),
            _ => Some(cur.0),
        },
        _ => best.map(|b| b.0),
    }
}

/// The `go` step, before harvest: each clan picks the festival worth most to it (`choose`) and
/// takes the cheapest path there from home as its one route; or stays home. The festivals a home
/// reaches are searched once a turn for each home tile, and every clan on it reads them.
pub fn go(w: &mut World) {
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    let mut scratch = Scratch::new(w);
    let mut festivals: BTreeMap<usize, Vec<Festival>> = BTreeMap::new();
    for id in ids {
        let c = &w.clans[&id];
        // A civ's own clan always walks to the capital's market: a route of nothing from its home.
        let civ_market = c.civ.and_then(|civ| w.civs.get(&civ)).filter(|civ| civ.clan == id).map(|civ| civ.market);
        let mut considered = Vec::new();
        let choice = civ_market.or_else(|| {
            let found = festivals.entry(c.home).or_insert_with(|| festival_costs(w, &mut scratch, c.home));
            considered = worths_from(w, c, found);
            choose(&considered, c.market, c.market_turns)
        });
        // The route is the search's, when the festival is in reach of the home; `path` finds it otherwise.
        let route = choice.and_then(|mid| {
            let to = w.markets[&mid].tile;
            let read = festivals.get(&c.home).and_then(|f| f.iter().find(|f| f.market == mid));
            let (tiles, cost) = match read {
                Some(f) => (f.path.clone(), f.cost),
                None => path(w, c.home, to, |i| passable(w, i))?,
            };
            Some(route(w, c, mid, tiles, cost))
        });
        let c = w.clans.get_mut(&id).unwrap();
        let was = c.market;
        c.market = route.as_ref().and(choice);
        c.market_turns =
            if c.market.is_some() && c.market == was { c.market_turns + 1 } else { u32::from(c.market.is_some()) };
        c.walkers = route.as_ref().map_or(0.0, |r| r.1);
        c.routes = route.into_iter().map(|r| r.0).collect();
        let now = c.market;
        if now != was {
            let text = match now {
                Some(m) => {
                    let at = w.at(w.markets[&m].tile);
                    let what = if w.markets[&m].feast > 0.0 { "feast" } else { "festival" };
                    match considered.iter().find(|x| x.0 == m) {
                        Some(x) => format!("went to the {what} at {at}: worth {:.1} to it", x.1),
                        None => format!("went to the {what} at {at}"),
                    }
                }
                None => match was.and_then(|m| considered.iter().find(|x| x.0 == m)) {
                    Some(x) => format!(
                        "stopped going to its festival: the walk is not worth it by {:.1} (worth {:.1})",
                        MARKET.stay_margin, x.1
                    ),
                    None => "stopped going to a festival: none is worth the walk".to_string(),
                },
            };
            let short = was.and_then(|m| w.markets.get(&m)).is_some_and(|m| beer::draw(m, 0.0) < 0.0);
            w.note(id, if short { format!("{text}; the beer ran short at its old one") } else { text });
        }
    }
}

/// Each market's clans, in id order: the clans whose `market` it is. The steps that act per market
/// read this once, where they start, rather than scanning every clan for each market.
pub fn by_market(w: &World) -> BTreeMap<u32, Vec<u32>> {
    let mut index: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for c in w.clans.values() {
        if let Some(m) = c.market {
            index.entry(m).or_default().push(c.id);
        }
    }
    index
}

/// The `trade` step, after harvest: each market clears what its clans brought (`clear_at`). A clan brings its
/// `load` over the walk of its route (its yearly cost over its walkers); the rest stays in its basket, and the
/// cleared goods come back on top.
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
        let ids: Vec<u32> = index.get(&mid).cloned().unwrap_or_default();
        clear_at(w, mid, &ids);
    }
}

/// One clearing at `mid` among the clans `ids`, the units whose line ends there (`exchange::unit_rows`) and
/// the civ whose market it is. The rest stays in baskets, and the cleared goods come back on top.
fn clear_at(w: &mut World, mid: u32, ids: &[u32]) {
    let (mut brought, mut kept): (Vec<Basket>, Vec<Basket>) = ids
        .iter()
        .map(|id| {
            let c = &w.clans[id];
            let walk = c.routes.first().map_or(0.0, |r| r.cost / c.walkers.max(1.0));
            let back = actors::keeps_back(&c.basket, c.people);
            let share = load(&w.markets[&mid], &c.basket, c.people, walk, walker_load(w, c)).share;
            let part = |g: usize| {
                if GOOD[g].eaten {
                    share
                } else if c.basket[g] > 0.0 {
                    1.0 - back[g] / c.basket[g]
                } else {
                    0.0
                }
            };
            (
                std::array::from_fn(|g| c.basket[g] * part(g)),
                std::array::from_fn(|g| c.basket[g] - c.basket[g] * part(g)),
            )
        })
        .unzip();
    let mut owners: Vec<exchange::Owner> = ids.iter().map(|&id| exchange::Owner::Clan(id)).collect();
    // The civ whose capital market this is gives and posts what its store holds beyond its keep.
    let mut worths: Vec<Basket> =
        ids.iter().map(|id| actors::worths(&w.clans[id].basket, w.clans[id].people)).collect();
    let units = if w.config.exchange { exchange::unit_rows(w, mid) } else { Vec::new() };
    for u in &units {
        brought.push(u.brought);
        kept.push(u.kept);
        worths.push(FOOD_WORTH);
        owners.push(exchange::Owner::Unit(u.id));
    }
    let rows = ids.len() + units.len();
    // Before the food gift, so the store the capital keeps back is read with the beer drunk.
    beer::feast(w, mid, ids);
    let civ = crate::civs::alive(w).find(|c| c.market == mid && w.phase.playing()).map(|c| c.id);
    let mut posted = 0.0;
    if let Some(civ) = civ {
        let capital = w.civs[&civ].capital;
        let spare = gifts::spare(w, civ, capital);
        let given = gifts::give(w, civ, mid, capital, ids, &mut kept[..ids.len()], spare);
        let rest = (spare - given).max(0.0);
        let basket = ledger::with(w, civ, capital, ledger::Cause::Market, |a| take(&mut a.store, rest))
            .expect("a capital's store");
        posted = total(&basket);
        if posted > 0.0 {
            brought.push(basket);
            let store = settle::store(w, civ, capital).map(|s| s.store).unwrap_or_default();
            kept.push(store);
            worths.push(actors::civ_worths(&store, CIV.store_cap));
            owners.push(exchange::Owner::Civ(civ));
        }
        w.civs.get_mut(&civ).unwrap().posted = posted;
    } else if let Some((civ, tile)) = settle::of_market(w, mid).filter(|_| w.phase.playing()).map(|s| (s.civ, s.tile)) {
        let spare = gifts::spare(w, civ, tile);
        gifts::give(w, civ, mid, tile, ids, &mut kept[..ids.len()], spare);
    }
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
    if volume > 0.0 {
        w.note(mid, "its clans traded here: traders swapped goods".to_string());
    }
    if c.cleared {
        let nets: Vec<Basket> =
            (0..brought.len()).map(|i| std::array::from_fn(|g| c.after[i][g] - brought[i][g])).collect();
        w.markets.get_mut(&mid).unwrap().cleared.push(Cleared { nets, prices: c.prices });
    }
    if c.cleared && w.config.exchange && wares(&c.volume) > 0.0 {
        exchange::pass_lots(w, mid, &owners, &kept, &brought, &c.after);
    }
    exchange::apply_units(w, mid, &units, &c.after[ids.len()..rows]);
    if let (Some(civ), true) = (civ, posted > 0.0) {
        let back = c.after[rows];
        let capital = w.civs[&civ].capital;
        ledger::with(w, civ, capital, ledger::Cause::Market, |a| crate::market::add(&mut a.store, &back));
        // Trade leaning: the food a person a clan gained in the clearing, its own clans included.
        if c.cleared {
            for (i, id) in ids.iter().enumerate() {
                let clan = w.clans.get_mut(id).unwrap();
                let p = clan.people;
                let gained = (nutrition(&c.after[i], p) - nutrition(&brought[i], p)).max(0.0);
                if gained > 0.0 {
                    *clan.leaning.entry(civ).or_insert(0.0) += LEANING.trade * gained / p;
                }
            }
        }
    }
    for (i, id) in ids.iter().enumerate() {
        w.clans.get_mut(id).unwrap().basket = std::array::from_fn(|f| c.after[i][f] + kept[i][f]);
    }
}

/// The `people` step, after eating: at each festival, in id order, the starving clans that came
/// offer `MARKET.shed × people × (1 − fed_ratio)` people (never the last one), and the growing
/// clans (a surplus, not starving) have room for their surplus in people. The offers go to the
/// growing clans in proportion to their room, all scaled down to the room if they are more. Then
/// `merge`. Each civ's people that leave its clans for clans not of it are one `PeopleLeft` event
/// per civ, at its capital, when they come to `PEOPLE_LEFT_MIN` or more.
pub fn people(w: &mut World) {
    for m in w.markets.values_mut() {
        m.moved = 0.0;
    }
    let mut leaving: BTreeMap<u32, f64> = BTreeMap::new();
    let index = by_market(w);
    let mids: Vec<u32> = w.markets.keys().copied().collect();
    for mid in mids {
        let mut offers: Vec<(u32, f64)> = Vec::new();
        let mut rooms: Vec<(u32, f64)> = Vec::new();
        for c in index.get(&mid).into_iter().flatten().map(|id| &w.clans[id]) {
            if c.starving {
                let offer = (MARKET.shed * c.people * (1.0 - c.fed_ratio)).min(c.people - 1.0);
                if offer > 0.0 {
                    offers.push((c.id, offer));
                }
            } else if surplus(&c.harvest, c.people) > 0.0 {
                rooms.push((c.id, surplus(&c.harvest, c.people)));
            }
        }
        let offered: f64 = offers.iter().map(|o| o.1).sum();
        let room: f64 = rooms.iter().map(|r| r.1).sum();
        if offered <= 0.0 || room <= 0.0 {
            continue;
        }
        let moved = offered.min(room);
        for &(id, offer) in &offers {
            let Some(civ) = w.clans[&id].civ else { continue };
            let shed = offer * moved / offered;
            let away: f64 = rooms.iter().filter(|r| w.clans[&r.0].civ != Some(civ)).map(|r| shed * r.1 / room).sum();
            *leaving.entry(civ).or_insert(0.0) += away;
        }
        for (id, offer) in offers {
            w.clans.get_mut(&id).unwrap().people -= offer * moved / offered;
            w.note(id, "gave people to clans at its festival while starving".to_string());
        }
        for (id, r) in rooms {
            w.clans.get_mut(&id).unwrap().people += moved * r / room;
            w.note(id, "took in people at its festival".to_string());
        }
        w.markets.get_mut(&mid).unwrap().moved = moved;
        w.moved += moved;
        w.note(mid, "people moved between its clans".to_string());
    }
    merge(w, &mut leaving);
    for (civ, n) in leaving {
        if n >= PEOPLE_LEFT_MIN {
            let tile = w.civs[&civ].capital;
            w.emit(Event::new(EventKind::PeopleLeft, tile).civ(civ).amount(n));
        }
    }
}

/// After people move: in id order, a clan under `CLAN.min_pop` at a festival
/// where another clan came joins the clan there whose home is fewest hex steps from its own
/// (ties to the lower id): its people and store go to that clan, its tiles are freed, it goes.
/// The people a civ's clan brings to a clan not of that civ are added to `leaving`.
fn merge(w: &mut World, leaving: &mut BTreeMap<u32, f64>) {
    let mut index = by_market(w);
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let Some(c) = w.clans.get(&id) else { continue };
        let Some(mid) = c.market.filter(|_| c.people < CLAN.min_pop) else { continue };
        let home = w.tiles[c.home].hex();
        let Some(into) = index
            .get(&mid)
            .into_iter()
            .flatten()
            .filter(|&&o| o != id)
            .min_by_key(|&&o| (w.tiles[w.clans[&o].home].hex().distance(home), o))
            .copied()
        else {
            continue;
        };
        if let Some(members) = index.get_mut(&mid) {
            members.retain(|&o| o != id);
        }
        let c = w.clans.remove(&id).unwrap();
        for &t in &c.territory {
            if w.tiles[t].claim == Some(id) {
                w.tiles[t].claim = None;
            }
        }
        let o = w.clans.get_mut(&into).unwrap();
        o.people += c.people;
        if w.config.exchange {
            let held = o.store;
            o.actor.lots.arrive(&held, &c.store, &c.lots);
        }
        for f in 0..N {
            o.store[f] += c.store[f];
        }
        let other = o.civ;
        if let Some(civ) = c.civ.filter(|&civ| other != Some(civ)) {
            *leaving.entry(civ).or_insert(0.0) += c.people;
        }
        w.emit(Event::new(EventKind::ClanMerged, c.home).clan(id).other(into));
        w.note(into, format!("took in clan {id}: {:.1} people", c.people));
    }
}

/// The `markets` step: festivals nobody comes to fade, then clans raise new ones.
pub fn form_and_fade(w: &mut World) {
    fade(w);
    form(w);
    crate::towns::check(w);
}

/// A festival whose activity falls under `min_attendance` goes, and its clans with it. A centre
/// the pre-game ended on stays, and so does every civ's market.
pub fn fade(w: &mut World) {
    // A fallen civ's capital market is an ordinary festival from its fall, centre or not.
    let fallen: Vec<u32> = w.civs.values().filter(|c| c.is_out()).map(|c| c.market).collect();
    let mut kept = w.end.as_ref().map(|e| e.centres.clone()).unwrap_or_default();
    kept.retain(|m| !fallen.contains(m));
    kept.extend(crate::civs::alive(w).map(|c| c.market));
    kept.extend(w.settlements.values().map(|s| s.market));
    let gone: Vec<u32> = w
        .markets
        .values()
        .filter(|m| m.activity < MARKET.min_attendance && !kept.contains(&m.id))
        .map(|m| m.id)
        .collect();
    for mid in gone {
        let m = w.markets.remove(&mid).unwrap();
        w.emit(Event::new(EventKind::MarketFaded, m.tile).market(mid));
        for c in w.clans.values_mut() {
            if c.market == Some(mid) {
                c.market = None;
                c.market_turns = 0;
                c.routes.clear();
            }
        }
    }
}

/// The clans whose route from home to `tile` would cost at most `MARKET.reach_walk`, in id
/// order, and their people. Every clan living on a home in reach counts. Paths are found out from `tile`.
pub fn in_reach(w: &World, tile: usize) -> (Vec<u32>, f64) {
    let near = cost_map(w, &[tile], MARKET.reach_walk / 2.0, |i| passable(w, i));
    let index = homes::homes(w);
    let mut ids: Vec<u32> = near.keys().filter_map(|t| index.get(t)).flatten().copied().collect();
    ids.sort_unstable();
    ids.dedup();
    let people = ids.iter().map(|id| w.clans[id].people).sum();
    (ids, people)
}

/// Each clan with no festival whose home has not moved in `form_after` turns raises one on its home,
/// if none is within `spacing` hex steps. Clans go biggest first (then lower id), each checked
/// against the festivals raised before it this turn.
pub fn form(w: &mut World) {
    let mut ids: Vec<u32> =
        w.clans.values().filter(|c| c.market.is_none() && c.since >= MARKET.form_after).map(|c| c.id).collect();
    ids.sort_by(|a, b| w.clans[b].people.total_cmp(&w.clans[a].people).then(a.cmp(b)));
    for id in ids {
        let tile = w.clans[&id].home;
        let h = w.tiles[tile].hex();
        if w.markets.values().any(|m| w.tiles[m.tile].hex().distance(h) < MARKET.spacing) {
            continue;
        }
        let (near, _) = in_reach(w, tile);
        let mid = raise(w, tile);
        w.emit(Event::new(EventKind::MarketFormed, tile).market(mid));
        w.note(mid, format!("formed: {} clan(s) in reach", near.len()));
    }
}

/// Opens a market on `tile` this turn, with no traders yet; returns its id.
pub fn raise(w: &mut World, tile: usize) -> u32 {
    let id = w.next_id;
    w.next_id += 1;
    let m = Market {
        id,
        tile,
        founded: w.turn,
        prices: [1.0; N],
        goods: Vec::new(),
        activity: 2.0 * MARKET.min_attendance,
        volume: 0.0,
        traders: 0,
        moved: 0.0,
        town: false,
        wares: 0.0,
        ware: [0.0; N],
        cleared: Vec::new(),
        feast: 0.0,
        usual: 0.0,
        feasted: None,
    };
    w.markets.insert(id, m);
    id
}
