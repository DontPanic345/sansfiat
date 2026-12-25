//! The trading job: a route from a clan's festival to a second market, walked with the days of the `Trade` row
//! (`jobs.rs`). The `go` step chooses the route and the share of days (`go`), the harvest charges the days, and
//! the `trade` step posts the clan at the second market with its spare wares (`visits`, `markets::clearing`)
//! and reads what came back (`record`). Nothing is made by trading. A route is cut as an army's line is: a
//! rival's land or held ground across every way within reach (`near`). With `Config.trade` or `Config.exchange`
//! off, or before the pick, no clan has one.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::actors::{self, walk_cost};
use crate::civs;
use crate::clans::Clan;
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::exchange;
use crate::jobs::Job;
use crate::land::{path, step_cost};
use crate::market::{spread, total, weight, Basket};
use crate::markets::clearing::{Trip, Visit};
use crate::markets::{self, Market};
use crate::reach::{self, Scratch};
use crate::reap::{self, Split};
use crate::units::line;
use crate::world::World;

/// A clan's route to a second market, and what it has brought.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trading {
    /// Its festival, where the walk starts: the pair is `home` and `market`.
    pub home: u32,
    pub market: u32,
    /// The tiles of the walk, from the festival's to the second market's.
    pub path: Vec<usize>,
    /// The days a walker takes there and back.
    pub cost: f64,
    /// What a walker carries each way.
    pub load: f64,
    /// The days of this turn's labour given to it (`Job::Trade`), which buy `days / cost` walkers.
    pub days: f64,
    /// Turns it has walked this route.
    pub age: u32,
    /// Trips whose return it has read.
    pub turns: u32,
    /// Food a day the route brought, smoothed (`TRADING.smooth`), at its festival's prices.
    pub rate: f64,
    /// The days of the last trip read, and how much of its walkers' load it used each way.
    pub paid: f64,
    pub full: f64,
    /// What it carried there this turn, and back.
    pub offer: Basket,
    pub back: Basket,
    /// The food this turn's share was expected to bring, and whether that was read from its returns or
    /// estimated from the markets.
    pub estimate: f64,
    pub learned: bool,
    /// The food this turn's trip brought: what it bought less what it sold, at its festival's prices.
    pub realised: f64,
}

/// Why a route ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Why {
    /// A rival's land or held ground is across every way within reach.
    Cut,
    /// A rival's civ now holds the second market.
    RivalHost,
    /// One of its two markets is gone.
    MarketGone,
    /// The clan goes to another festival, or to none.
    Changed,
    /// The route no longer adds to what the land would feed.
    Unprofitable,
}

/// The last route a clan lost.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RouteEnd {
    pub turn: u32,
    pub why: Why,
    pub from: u32,
    pub to: u32,
    /// The old walk (empty when its market is gone).
    pub path: Vec<usize>,
    /// For a cut: the tile that blocks it, and whose.
    pub tile: Option<usize>,
    pub by: Option<u32>,
}

pub fn none(b: &Basket) -> bool {
    b.iter().all(|&v| v == 0.0)
}

/// Whether `c` gave every working day of its last harvest to trading: none to any other job, brewing included.
pub fn trader(c: &Clan) -> bool {
    c.worked[Job::Trade as usize] > 1e-9
        && c.worked.iter().enumerate().all(|(j, &d)| j == Job::Trade as usize || d <= 1e-9)
}

/// What a market keeps of a clearing for a price to be reckoned from: what was brought, and each good's worth as
/// the root mean square over the rows, weighted by what each brought.
pub(crate) fn market_figures(brought: &[Basket], worths: &[Basket]) -> (Basket, Basket) {
    let supply = crate::market::sum(brought);
    let all: f64 = brought.iter().map(total).sum();
    let want = std::array::from_fn(|g| {
        if all <= 0.0 {
            return 0.0;
        }
        (brought.iter().zip(worths).map(|(b, x)| total(b) * x[g] * x[g]).sum::<f64>() / all).sqrt()
    });
    (supply, want)
}

/// The food a unit of `g` is reckoned to fetch at `m` with `more` of it there than at its last clearing: what
/// those there want it, thinned by how much of it there is beside the food.
pub fn price(m: &Market, g: usize, more: f64) -> f64 {
    let foods = (0..N).filter(|&f| GOOD[f].eaten && m.supply[f] > 1e-9).count().max(1) as f64;
    let food = (0..N).filter(|&f| GOOD[f].eaten).map(|f| m.supply[f]).sum::<f64>() / foods;
    let q = (m.supply[g] + more).max(0.02 * food).max(1e-6);
    (m.want[g] * (food / q).sqrt()).min(TRADING.price_cap)
}

/// The goods a route carries: not food, and not beer, which stays with the feast.
fn wares() -> impl Iterator<Item = usize> {
    (0..N).filter(|&g| !GOOD[g].eaten && GOOD[g].uses != Use::Feast)
}

/// The food walkers who carry `weight` each way are estimated to make between `a` and `b`, by a clan with `own`
/// spare wares: out, those; back, what they fetch, as food or as wares dearer at `a`. What they fetch counts only
/// as far as the walkers can carry it home.
fn returns(a: &Market, b: &Market, own: &Basket, weight: f64) -> f64 {
    let sizes = [0.25, 0.5, 1.0];
    // Out: the room left, the food's worth fetched, and what the wares sold were worth at home.
    let (mut out, mut purse, mut spent) = (weight, 0.0, 0.0);
    for g in wares() {
        let here = price(a, g, 0.0);
        let (mut top, mut sold, mut fetched) = (0.0, 0.0, 0.0);
        for x in sizes {
            let q = x * own[g].min(out / GOOD[g].weight);
            let got = q * price(b, g, q);
            let v = got.min(weight - purse) - q * here;
            if v > top {
                (top, sold, fetched) = (v, q, got);
            }
        }
        out = (out - sold * GOOD[g].weight).max(0.0);
        purse += fetched;
        spent += sold * here;
    }
    // Back: wares worth more at home than the food they displace, and food in the room they leave.
    let (mut room, mut goods) = (weight, 0.0);
    for g in wares() {
        let mut top = purse.min(room);
        let mut best = None;
        for x in sizes {
            let q = x * (0.5 * b.supply[g]).min(room / GOOD[g].weight).min(purse / price(b, g, 0.0).max(1e-3));
            let (paid, worth) = (q * price(b, g, -q), q * price(a, g, q));
            let v = worth + (purse - paid).min(room - q * GOOD[g].weight);
            if paid <= purse && v > top {
                top = v;
                best = Some((q, paid, worth));
            }
        }
        if let Some((q, paid, worth)) = best {
            purse -= paid;
            room = (room - q * GOOD[g].weight).max(0.0);
            goods += worth;
        }
    }
    goods + purse.min(room) - spent
}

/// Whether the last trip exchanged next to nothing: its walkers went for no return.
fn empty(t: &Trading) -> bool {
    t.turns > 0 && t.full < TRADING.empty
}

/// What the route has shown `days` would bring: loads that weren't full would have gone with fewer days and
/// bring no more with more; full ones carry more in proportion.
fn learned(t: &Trading, days: f64) -> f64 {
    if empty(t) {
        0.0
    } else if t.full > TRADING.full {
        t.rate * days
    } else {
        t.rate * t.paid * (days / (t.paid * t.full)).min(1.0)
    }
}

/// What a clan's goods are worth to it at a market: a ware is worth at least what it fetches at `other`.
fn worths(c: &Clan, other: &Market) -> Basket {
    let own = actors::worths(&c.basket, c.people);
    std::array::from_fn(|g| {
        if GOOD[g].eaten || GOOD[g].uses == Use::Feast {
            own[g]
        } else {
            own[g].max(price(other, g, c.basket[g]))
        }
    })
}

/// The wares `c` can count on carrying: what it holds past what it will keep back once its harvest has filled its
/// larder (`actors::keeps_back`).
fn spare(c: &Clan) -> Basket {
    let mut full = c.larder();
    full[GRAIN] += (CLAN.surplus_target * c.people - total(&full)).max(0.0);
    let keep = actors::keeps_back(&full, c.people);
    std::array::from_fn(|g| if GOOD[g].eaten { 0.0 } else { (full[g] - keep[g]).max(0.0) })
}

/// What each good is worth to trader `c` at its own festival `a`: a ware dearer at `b` is worth holding out to
/// sell there, and worth buying up to one load's sale there (`capacity`), for at most `TRADING.purse` of the food
/// it brings. The worth is the one at which `market::demand` asks for that much at the last clearing's prices.
fn bids(w: &World, c: &Clan, a: &Market, b: &Market, capacity: f64) -> Basket {
    let (own, resale) = (actors::worths(&c.basket, c.people), worths(c, b));
    let brought = markets::clan_row(w, c, a.id).brought;
    let foods = || (0..N).filter(|&g| GOOD[g].eaten && a.goods.contains(&g));
    let n = foods().count().max(1) as f64;
    let unit = if foods().next().is_some() { foods().map(|g| a.prices[g]).sum::<f64>() / n } else { 1.0 };
    let food = total(&brought);
    std::array::from_fn(|g| {
        if resale[g] <= own[g] {
            return own[g];
        }
        let p = a.prices[g] / unit;
        let sells = (capacity / price(b, g, 0.0).max(1e-3)).min(capacity / GOOD[g].weight);
        let buys = (sells - brought[g]).max(0.0).min(TRADING.purse * food / p);
        let left = food - buys * p;
        if left <= 0.0 {
            return resale[g];
        }
        (p * (n * (brought[g] + buys) / left).sqrt()).clamp(own[g], resale[g])
    })
}

/// Who holds each tile (`civs::holder`), read once for a turn's searches.
type Ground = Vec<Option<u32>>;

fn ground(w: &World) -> Ground {
    let mut out: Ground = (0..w.tiles.len()).map(|i| civs::tile_civ(w, i)).collect();
    let mut held = vec![false; out.len()];
    for u in w.units.values() {
        for &i in u.held() {
            if !std::mem::replace(&mut held[i], true) {
                out[i] = Some(u.civ);
            }
        }
    }
    out
}

/// The markets a walk reaches, by id, each with its cost one way and its tiles after the first.
type Reached = BTreeMap<u32, (f64, Vec<usize>)>;

/// The markets a walk from tile `from` reaches within reach: over walkable ground no rival of `civ` holds
/// (`line::may_cross`, read from `ground`; an unaligned clan minds nobody's), the market's own tile excepted, as a
/// line's ends are. A rival civ's market is none of `civ`'s. `sites` is each market by its tile.
fn near(
    w: &World,
    s: &mut Scratch,
    ground: &Ground,
    from: usize,
    civ: Option<u32>,
    sites: &BTreeMap<usize, u32>,
) -> Reached {
    let open = |i: usize| line::walkable(w, i) && civ.is_none_or(|v| ground[i].is_none_or(|h| h == v));
    let ends: Vec<usize> = sites
        .iter()
        .filter(|&(&i, &m)| i != from && line::walkable(w, i) && civ.is_none_or(|v| !exchange::rival(w, v, m)))
        .map(|(&i, _)| i)
        .collect();
    let found = reach::settle_over(w, s, from, TRADING.reach / 2.0, &ends, open);
    found.into_iter().map(|(i, way)| (sites[&i], way)).collect()
}

/// The markets a clan of `civ` (or of none) at tile `from` may trade to, by id, with the walk's cost one way.
pub fn reached(w: &World, from: usize, civ: Option<u32>) -> BTreeMap<u32, f64> {
    let sites = w.markets.values().map(|m| (m.tile, m.id)).collect();
    near(w, &mut Scratch::new(w), &ground(w), from, civ, &sites).into_iter().map(|(m, (cost, _))| (m, cost)).collect()
}

/// The walk from `from` to `to`, its first tile `from`: the cheapest `near` reckons.
fn walk(w: &World, civ: Option<u32>, from: usize, to: usize) -> Option<Vec<usize>> {
    let open = |i: usize| civ.map_or_else(|| line::walkable(w, i), |v| i == to || line::may_cross(w, v, i));
    let (tiles, _) = path(w, from, to, open)?;
    Some(std::iter::once(from).chain(tiles).collect())
}

/// Where a rival's ground stops `t`: the first inner tile of the old walk another civ holds, else of the walk
/// over the ground with nobody's claim minded.
fn blocked(w: &World, civ: u32, t: &Trading) -> Option<(usize, u32)> {
    let inner = |p: &[usize]| {
        let n = p.len().saturating_sub(1);
        p.iter().take(n).skip(1).find_map(|&i| civs::holder(w, i).filter(|&h| h != civ).map(|h| (i, h)))
    };
    let (from, to) = (*t.path.first()?, *t.path.last()?);
    inner(&t.path).or_else(|| inner(&walk(w, None, from, to)?))
}

/// The end of a route that the ground, the markets or the clan's own festival have made impossible.
fn broken(
    w: &World,
    s: &mut Scratch,
    ground: &Ground,
    c: &Clan,
    t: &Trading,
    reached: Option<&Reached>,
) -> Option<Why> {
    if c.market != Some(t.home) {
        return Some(Why::Changed);
    }
    if !w.markets.contains_key(&t.market) {
        return Some(Why::MarketGone);
    }
    if c.civ.is_some_and(|v| exchange::rival(w, v, t.market)) {
        return Some(Why::RivalHost);
    }
    if reached.is_some_and(|r| r.contains_key(&t.market)) {
        return None;
    }
    // Out of reach: cut, if a way within reach is there with nobody's ground minded.
    let sites = BTreeMap::from([(w.markets[&t.market].tile, t.market)]);
    let open = near(w, s, ground, w.markets[&t.home].tile, None, &sites).contains_key(&t.market);
    Some(if open && c.civ.is_some() { Why::Cut } else { Why::Changed })
}

/// Ends clan `id`'s route for `why`, and notes it.
fn end(w: &mut World, id: u32, why: Why) {
    let c = &w.clans[&id];
    let Some(t) = c.trading.clone() else { return };
    let civ = c.civ;
    let cut = civ.filter(|_| why == Why::Cut).and_then(|v| blocked(w, v, &t));
    let path = if why == Why::MarketGone { Vec::new() } else { t.path };
    let (tile, by) = (cut.map(|c| c.0), cut.map(|c| c.1));
    let ended = RouteEnd { turn: w.turn, why, from: t.home, to: t.market, path, tile, by };
    if let Some((tile, by)) = cut {
        w.emit(Event::new(EventKind::RouteCut, tile).clan(id).market(t.market).civ(civ).other(by));
    }
    let text = match why {
        Why::Cut => {
            let at = tile.map_or_else(String::new, |i| format!(" at {}", w.at(i)));
            format!("its trading route is cut{at} by a rival's land")
        }
        Why::RivalHost => "stopped trading: a rival holds its second market".to_string(),
        Why::MarketGone => "stopped trading: a market of its route is gone".to_string(),
        Why::Changed => "stopped trading: its festival or its way there changed".to_string(),
        Why::Unprofitable => "stopped trading: the route no longer adds to what the land feeds".to_string(),
    };
    w.note(id, text);
    let c = w.clans.get_mut(&id).unwrap();
    c.trading = None;
    c.trade = 0.0;
    c.rest = if why == Why::Changed { 0 } else { TRADING.rest };
    c.route_end = Some(ended);
}

/// Market `mid` is going: every route that starts or ends there goes with it.
pub(crate) fn forget(w: &mut World, mid: u32) {
    let ids: Vec<u32> = w
        .clans
        .values()
        .filter(|c| c.trading.as_ref().is_some_and(|t| t.home == mid || t.market == mid))
        .map(|c| c.id)
        .collect();
    for id in ids {
        end(w, id, Why::MarketGone);
    }
}

/// A share of days to a route and what it is expected to bring.
struct Choice {
    share: f64,
    market: u32,
    cost: f64,
    food: f64,
    learned: bool,
}

/// Whether `choose` weighs routes for `c` this turn: it has labour free and wares to carry, and is not resting
/// or starving with no route.
fn weighs(c: &Clan) -> bool {
    let left = c.people * CLAN.work - c.nursing - c.actor.trip();
    let free = left - c.brew.min(left.max(0.0));
    free > 0.0 && !(c.trade <= 0.0 && (c.rest > 0 || c.starving)) && !none(&spare(c))
}

/// Whether a market that could be in reach of festival `home` pays more than it does for one of `c`'s spare
/// wares: with none, no route can pay (`returns`), and there is nothing to search for.
fn dearer(w: &World, s: &Scratch, c: &Clan, home: u32) -> bool {
    let (own, a) = (spare(c), &w.markets[&home]);
    wares().filter(|&g| own[g] > 0.0).any(|g| {
        let here = price(a, g, 0.0);
        let near = |b: &Market| s.could_reach(w, a.tile, b.tile, TRADING.reach / 2.0);
        w.markets.values().any(|b| price(b, g, 0.0) > here && near(b))
    })
}

/// The share of days and the second market that feed clan `c` best, when one adds to what its land would:
/// each market in reach at a notch more, the same and a notch less of the current share, the most promising
/// weighed against the land.
fn choose(w: &World, c: &Clan, home: u32, reached: &Reached) -> Option<Choice> {
    if !weighs(c) {
        return None;
    }
    let left = c.people * CLAN.work - c.nursing - c.actor.trip();
    let free = left - c.brew.min(left.max(0.0));
    let load = markets::walker_load(w, c);
    let store = c.larder();
    let own = spare(c);
    let n = TRADING.notch;
    let mut shares = vec![(c.trade + n).min(1.0), c.trade, c.trade - n];
    shares.retain(|&s| s >= n - 1e-9);
    shares.dedup();
    let a = &w.markets[&home];
    let mut options: Vec<Choice> = Vec::new();
    for (&market, &(one_way, _)) in reached.iter().filter(|(&m, _)| m != home) {
        let cost = walk_cost(one_way, 1.0);
        let route = c.trading.as_ref().filter(|t| t.market == market);
        let read = route.filter(|t| t.turns >= TRADING.learn || empty(t));
        let stay = if route.is_some() { TRADING.stay } else { 1.0 };
        for &share in &shares {
            let days = share * free;
            let shown = returns(a, &w.markets[&market], &own, days / cost * load);
            // What a route has brought counts while its markets and the clan's wares still show it.
            let food = match read {
                Some(t) => learned(t, days).min(shown),
                None => shown * TRADING.trust * stay,
            };
            if food > 0.0 {
                options.push(Choice { share, market, cost, food, learned: read.is_some() });
            }
        }
    }
    if options.is_empty() {
        return None;
    }
    // The most promising by food less half what its days would gather.
    let score = |o: &Choice| o.food - o.share * free / CLAN.harvest_labour * 0.5;
    options.sort_by(|x, y| score(y).total_cmp(&score(x)));
    let value = |share: f64, food: f64| {
        let got = spread(food);
        let held: Basket = std::array::from_fn(|g| store[g] + got[g]);
        let split = Split { trade: share, ..Split::planned(c) };
        reap::worth(w, c.id, c.people, &held, &c.routes, c.home, &c.territory, split)
    };
    let mut top = value(0.0, 0.0) + TRADING.margin;
    let mut best = None;
    for o in options.into_iter().take(4) {
        let v = value(o.share, o.food);
        if v > top {
            top = v;
            best = Some(o);
        }
    }
    best
}

/// The `go` step, once the festivals are chosen: each clan's route is checked against the ground as it stands,
/// then its second market and share of days are chosen.
pub(crate) fn go(w: &mut World) {
    if !(w.config.trade && w.config.exchange && w.phase.playing()) {
        return;
    }
    let sites: BTreeMap<usize, u32> = w.markets.values().map(|m| (m.tile, m.id)).collect();
    let (ground, mut scratch) = (ground(w), Scratch::new(w));
    // One search serves every clan of a civ at a festival.
    let mut searched: BTreeMap<(u32, Option<u32>), Reached> = BTreeMap::new();
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let c = &w.clans[&id];
        let (home, civ) = (c.market, c.civ);
        // The search is only read by a route that is held or weighed this turn.
        if let Some(h) = home.filter(|&h| c.trading.is_some() || (weighs(c) && dearer(w, &scratch, c, h))) {
            let tile = w.markets[&h].tile;
            searched.entry((h, civ)).or_insert_with(|| near(w, &mut scratch, &ground, tile, civ, &sites));
        }
        let reached = home.and_then(|h| searched.get(&(h, civ)));
        if let Some(why) = c.trading.as_ref().and_then(|t| broken(w, &mut scratch, &ground, c, t, reached)) {
            end(w, id, why);
            // A new festival is a new pair, weighed at once; a route lost any other way costs the turn.
            if why != Why::Changed {
                continue;
            }
        }
        let c = &w.clans[&id];
        let best = home.zip(reached).and_then(|(h, r)| choose(w, c, h, r));
        let Some((home, o)) = home.zip(best) else {
            if c.trading.is_some() {
                end(w, id, Why::Unprofitable);
            } else {
                let c = w.clans.get_mut(&id).unwrap();
                c.rest = c.rest.saturating_sub(1);
                c.trade = 0.0;
            }
            continue;
        };
        let walk = &searched[&(home, civ)][&o.market].1;
        let path = std::iter::once(w.markets[&home].tile).chain(walk.iter().copied()).collect();
        take(w, id, home, o, path);
    }
}

/// Puts clan `id` on the chosen route, walked over `path`, keeping what it has learnt where the pair is the same.
fn take(w: &mut World, id: u32, home: u32, o: Choice, path: Vec<usize>) {
    let c = &w.clans[&id];
    let to = w.markets[&o.market].tile;
    let old = c.trading.as_ref().filter(|t| t.home == home && t.market == o.market);
    let fresh = old.is_none();
    let (was, share) = (c.trade, o.share);
    let mut t = old.cloned().unwrap_or(Trading {
        home,
        market: o.market,
        path: Vec::new(),
        cost: 0.0,
        load: 0.0,
        days: 0.0,
        age: 0,
        turns: 0,
        rate: 0.0,
        paid: 0.0,
        full: 0.0,
        offer: [0.0; N],
        back: [0.0; N],
        estimate: 0.0,
        learned: false,
        realised: 0.0,
    });
    t.path = path;
    t.cost = o.cost;
    t.load = markets::walker_load(w, c);
    t.days = 0.0;
    t.age += 1;
    t.estimate = o.food;
    t.learned = o.learned;
    if fresh || (share - was).abs() > 1e-9 {
        let why = if o.learned { "its returns bring" } else { "it expects" };
        let at = w.at(to);
        w.note(id, format!("gives {:.0}% of its days to trading at {at}: {why} {:.1} food", 100.0 * share, o.food));
    }
    let c = w.clans.get_mut(&id).unwrap();
    c.trade = share;
    c.rest = 0;
    c.trading = Some(t);
}

/// Puts clan `id` on a route from its festival to `market` that has brought `rate` food a day, at `share` of
/// its days: a stage's start.
pub(crate) fn start(w: &mut World, id: u32, market: u32, share: f64, rate: f64) -> Result<(), String> {
    let c = &w.clans[&id];
    let home = c.market.ok_or("route: the clan goes to no festival")?;
    let choice = Choice { share, market, cost: 0.0, food: 0.0, learned: true };
    // A route walked before has seen both markets: wares scarce at the far one and plentiful at home.
    for (mid, ware) in [(market, 0.0), (home, 100.0)] {
        let m = w.markets.get_mut(&mid).ok_or("route: a market is gone")?;
        m.want = [1.0; N];
        m.supply = std::array::from_fn(|g| if GOOD[g].eaten { 10.0 } else { ware });
    }
    let (from, to) = (w.markets[&home].tile, w.markets[&market].tile);
    let path = walk(w, c.civ, from, to).ok_or("route: no way there")?;
    let cost = path.windows(2).filter_map(|p| step_cost(w, p[0], p[1])).sum();
    take(w, id, home, Choice { cost: walk_cost(cost, 1.0), ..choice }, path);
    let t = w.clans.get_mut(&id).unwrap().trading.as_mut().ok_or("route: not taken")?;
    (t.rate, t.turns, t.full) = (rate, TRADING.learn, 1.0);
    Ok(())
}

/// After the harvest: clan `id`'s trading days, as worked, and the traffic of the walkers they pay for, over its
/// route.
pub(crate) fn walked(w: &mut World, id: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    let days = c.worked[Job::Trade as usize];
    let Some(t) = &mut c.trading else { return };
    t.days = days;
    let walkers = days / t.cost;
    for &i in &t.path {
        w.tiles[i].traffic += walkers;
    }
}

/// Each trading clan's trip to its second market this turn, by clan.
pub(crate) fn visits(w: &World) -> BTreeMap<u32, Visit> {
    let mut out = BTreeMap::new();
    for c in w.clans.values() {
        let Some(t) = c.trading.as_ref().filter(|t| t.days > 0.0 && c.market == Some(t.home)) else { continue };
        let (Some(a), Some(b)) = (w.markets.get(&t.home), w.markets.get(&t.market)) else { continue };
        let visit = Visit {
            from: t.home,
            to: t.market,
            capacity: t.days / t.cost * t.load,
            days: t.days,
            gain: std::array::from_fn(|g| price(b, g, 0.0) - price(a, g, 0.0)),
            worth: worths(c, a),
            worth_home: bids(w, c, a, b, t.days / t.cost * t.load),
        };
        out.insert(c.id, visit);
    }
    out
}

/// Reads each trader's trip: what went and came back, and what it brought a day, at its festival's prices. A ware
/// carried back unsold is no part of it.
pub(crate) fn record(w: &mut World, trips: &BTreeMap<u32, Trip>) {
    let World { clans, markets, .. } = w;
    for c in clans.values_mut() {
        let basket = c.basket;
        let Some(t) = &mut c.trading else { continue };
        let trip = trips.get(&c.id).filter(|x| x.from == t.home && x.to == t.market);
        t.offer = trip.map_or([0.0; N], |x| x.offer);
        t.back = trip.map_or([0.0; N], |x| x.back);
        t.realised = 0.0;
        let (Some(trip), Some(a)) = (trip, markets.get(&t.home)) else { continue };
        let net = trip.net();
        t.realised = (0..N).map(|g| net[g] * if GOOD[g].eaten { 1.0 } else { price(a, g, basket[g]) }).sum();
        if t.days <= 0.0 {
            continue;
        }
        let bought: Basket = std::array::from_fn(|g| net[g].max(0.0));
        let sold: Basket = std::array::from_fn(|g| (-net[g]).max(0.0));
        let rate = t.realised / t.days;
        t.rate = if t.turns == 0 { rate } else { TRADING.smooth * t.rate + (1.0 - TRADING.smooth) * rate };
        t.paid = t.days;
        t.full = (weight(&bought).max(weight(&sold)) / trip.capacity).min(1.0);
        t.turns += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage::Stage;
    use crate::stage_test::list;

    /// The full-share stage's world, its trader's last trip having brought `proceeds` food for `paid` days.
    fn after(proceeds: f64, paid: f64) -> (World, u32) {
        let test = list().into_iter().find(|t| t.name == "trading-makes-no-goods").unwrap();
        let mut w = Stage::from_spec(&test.stage).unwrap().into_world();
        let id = w.clans.values().find(|c| c.trading.is_some()).unwrap().id;
        let t = w.clans.get_mut(&id).unwrap().trading.as_mut().unwrap();
        (t.days, t.turns, t.rate) = (paid, 0, 0.0);
        let mut back = [0.0; N];
        back[GRAIN] = proceeds;
        let trip = Trip { clan: id, from: t.home, to: t.market, capacity: 1.0, days: paid, offer: [0.0; N], back };
        record(&mut w, &BTreeMap::from([(id, trip)]));
        let t = w.clans.get_mut(&id).unwrap().trading.as_mut().unwrap();
        t.turns = TRADING.learn;
        (w, id)
    }

    #[test]
    fn the_same_proceeds_for_more_days_bring_less_a_day_and_change_the_choice() {
        let (mut short, a) = after(12.0, 40.0);
        let (mut long, b) = after(12.0, 4000.0);
        let rate = |w: &World, id: u32| w.clans[&id].trading.as_ref().unwrap().rate;
        assert!((rate(&short, a) - 0.3).abs() < 1e-9 && (rate(&long, b) - 0.003).abs() < 1e-9);
        go(&mut short);
        go(&mut long);
        assert_eq!(short.clans[&a].trade, 1.0);
        assert!(long.clans[&b].trade < 1.0, "{}", long.clans[&b].trade);
    }

    #[test]
    fn an_empty_trip_has_no_load_to_scale_up_from_earlier_earnings() {
        let (mut w, id) = after(12.0, 40.0);
        let t = w.clans[&id].trading.as_ref().unwrap();
        let trip =
            Trip { clan: id, from: t.home, to: t.market, capacity: 1.0, days: t.days, offer: [0.0; N], back: [0.0; N] };
        record(&mut w, &BTreeMap::from([(id, trip)]));
        let t = w.clans[&id].trading.as_ref().unwrap();
        assert!(t.rate > 0.0);
        assert_eq!(learned(t, t.days * 2.0), 0.0);
        go(&mut w);
        assert!(w.clans[&id].trading.is_none());
    }

    #[test]
    fn an_empty_trip_ends_a_route_still_on_trial() {
        let (mut w, id) = after(12.0, 40.0);
        let t = w.clans.get_mut(&id).unwrap().trading.as_mut().unwrap();
        t.turns = 1;
        let mut open = w.clone();
        go(&mut open);
        assert!(open.clans[&id].trading.is_some(), "a trial that brought a load goes on");
        w.clans.get_mut(&id).unwrap().trading.as_mut().unwrap().full = 0.5 * TRADING.empty;
        go(&mut w);
        let end = w.clans[&id].route_end.as_ref().unwrap();
        assert!(w.clans[&id].trading.is_none() && end.why == Why::Unprofitable);
    }

    #[test]
    fn loads_that_were_not_full_carry_no_more_with_more_days() {
        let (w, id) = after(60.0, 30.0);
        let mut t = w.clans[&id].trading.clone().unwrap();
        t.full = 0.5;
        assert_eq!((learned(&t, 30.0), learned(&t, 60.0), learned(&t, 15.0)), (60.0, 60.0, 60.0));
        assert_eq!(learned(&t, 7.5), 30.0);
        t.full = 1.0;
        assert_eq!(learned(&t, 60.0), 120.0);
    }

    #[test]
    fn a_route_is_worth_no_more_than_its_walkers_carry_home() {
        let (w, id) = after(12.0, 40.0);
        let t = w.clans[&id].trading.as_ref().unwrap();
        let (a, b) = (&w.markets[&t.home], &w.markets[&t.market]);
        let mut own = [0.0; N];
        own[SALT] = 40.0;
        for weight in [0.5, 1.0, 2.0] {
            let got = returns(a, b, &own, weight);
            assert!(got > 0.5 * weight && got <= weight, "{got} food on {weight}");
        }
        assert_eq!(returns(a, b, &[0.0; N], 2.0), 0.0, "nothing to carry out");
    }

    /// A trader with no wares, and no spare food to keep, bids at a festival with plenty for no more than a load's
    /// sale and a purse's worth (`market::demand`).
    #[test]
    fn a_trader_bids_for_no_more_than_it_can_carry_on() {
        let (mut w, id) = after(12.0, 40.0);
        let t = w.clans[&id].trading.clone().unwrap();
        w.clans.get_mut(&id).unwrap().basket = std::array::from_fn(|g| if GOOD[g].eaten { 1.5 } else { 0.0 });
        let a = w.markets.get_mut(&t.home).unwrap();
        a.goods = vec![GAME, GRAIN, FRUIT, FISH, SHELLFISH, SALT];
        (a.prices, a.supply[SALT]) = ([1.0; N], 100.0);
        let (c, a, b) = (&w.clans[&id], &w.markets[&t.home], &w.markets[&t.market]);
        let brought = markets::clan_row(&w, c, a.id).brought;
        let asks = |worth: &Basket| crate::market::demand(&brought, &a.prices, &a.goods, worth)[SALT];
        for capacity in [0.1, 1.0, 100.0] {
            let bid = asks(&bids(&w, c, a, b, capacity));
            assert!(bid > 0.0 && bid <= capacity / price(b, SALT, 0.0) + 1e-9, "{bid} on {capacity}");
            assert!(bid <= TRADING.purse * total(&brought) + 1e-9, "{bid}");
        }
        assert!(asks(&worths(c, b)) > TRADING.purse * total(&brought), "its resale worth alone would ask for more");
    }
}
