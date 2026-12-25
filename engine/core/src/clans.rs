//! Clans: the first actors. A clan lives on a home in a connected territory of its own claims, gathers
//! only the tiles it claims, divides its gathering evenly over them (each tile's share paying the walk
//! there first), eats a varied diet, grows on what it harvests beyond its need and starves when short.

use std::collections::BTreeMap;
use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

use crate::actors::Carrier;
use crate::actors::{self, Actor, Walks};
use crate::beer;
use crate::civs;
use crate::data::*;
use crate::dividing;
use crate::events::{Event, EventKind};
use crate::fields;
use crate::herds;
use crate::homes;
use crate::land::{neighbours, passable};
use crate::lots::Lots;
use crate::map::{self, Country};
use crate::market::Basket;
use crate::reap::{self, Split};
use crate::rng::{rand, rand_index};
use crate::world::World;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Clan {
    pub id: u32,
    /// Its people, home, store, territory, festival route and market; a clan reads them as its own.
    #[serde(flatten)]
    pub actor: Actor,
    pub harvest: Basket,
    /// What it has to eat this turn: last turn's store and this turn's harvest.
    pub basket: Basket,
    pub fed_ratio: f64,
    pub fed: bool,
    pub starving: bool,
    /// Starving turns in a row.
    pub hungry: u32,
    /// Turns since it last moved.
    pub since: u32,
    /// What its walks inside its territory cost this turn.
    pub walk: f64,
    /// The people who walk its festival route this turn (`markets::Load`): its route's cost is the walk
    /// there and back times them.
    #[serde(default)]
    pub walkers: f64,
    /// The civ it belongs to, once founding has made civs; its daughters belong too.
    pub civ: Option<u32>,
    /// How far an unaligned clan leans towards each civ (civ id to leaning); empty once it
    /// belongs to one.
    #[serde(default)]
    pub leaning: BTreeMap<u32, f64>,
    /// The part of each leaning that gifts bought (`leaning::give`); it fades with the leaning.
    #[serde(default)]
    pub gifts: BTreeMap<u32, f64>,
    /// Turns in a row it has gone to its current festival; 0 with none.
    #[serde(default)]
    pub market_turns: u32,
    /// Turns in a row its strongest leaning is to a rival civ it is drawn to (`LEANING.leave_at`
    /// and above its own civ's); 0 otherwise. At `LEANING.leave_run` it leaves (`leaning.rs`).
    #[serde(default)]
    pub drawn: u32,
    /// Set when an army freed the clan from a rival and it is still unaligned: who freed it and from
    /// whom, and when (`leaning::army`). Cleared by any join.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub freed: Option<crate::leaning::army::Freed>,
    /// The clan it divided from or sent out as a daughter; its daughters leave with it.
    #[serde(default)]
    pub parent: Option<u32>,
    /// The share of its days left after its routes that go to fields (`fields.rs`); a daughter starts
    /// at her mother's, and a clan that moves on at 0.
    #[serde(default)]
    pub fields: f64,
    /// Its field days this turn per tile, sorted by tile, only tiles with days (`harvest`). `fields::room`
    /// reads it next turn, to leave the other clans their share of the ground.
    #[serde(default)]
    pub sown: Vec<(usize, f64)>,
    /// The most of its days left after its routes that go to its herd (`herds.rs`); above 0 the animals in
    /// its store are its breeding stock. A daughter starts at her mother's, and a clan that moves on keeps it.
    #[serde(default)]
    pub herds: f64,
    /// The animals its herd's land carried at the last harvest: derived, not saved.
    #[serde(skip)]
    pub carry: f64,
    /// Whether it has settled (`settling.rs`): its growth reads it (`growth`).
    #[serde(default, skip_serializing_if = "crate::towns::is_false")]
    pub settled: bool,
    /// Turns in a row its field share has stood past the line that would change `settled`.
    #[serde(default, skip_serializing_if = "crate::settling::is_zero")]
    pub settle_run: u32,
    /// The days this turn's children cost it, out of its next harvest's labour (`CLAN.child_days`).
    #[serde(default, skip_serializing_if = "crate::settling::is_none")]
    pub nursing: f64,
    /// The days it means to brew this turn (`beer::plan`), which the next `move` step's valuations spend too.
    #[serde(default, skip_serializing_if = "crate::settling::is_none")]
    pub brew: f64,
    /// The beer it made this turn: derived, not saved.
    #[serde(skip)]
    pub brewed: f64,
    /// People born to it, and people it lost to crowding, this turn (`eat`): the judge's readings.
    #[serde(skip)]
    pub born: f64,
    #[serde(skip)]
    pub crowded: f64,
    /// The share of its days, after its walks and brewing, that go to its trading route (`trading.rs`).
    #[serde(default, skip_serializing_if = "crate::settling::is_none")]
    pub trade: f64,
    /// Turns before it may take up a route again, after dropping one.
    #[serde(default, skip_serializing_if = "crate::settling::is_zero")]
    pub rest: u32,
    /// Its trading route, from its festival to a second market.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trading: Option<crate::trading::Trading>,
    /// How its last route ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route_end: Option<crate::trading::RouteEnd>,
    /// The days each job took at the last harvest, by `jobs::Job`: derived, not saved.
    #[serde(skip)]
    pub worked: [f64; crate::jobs::JOBS],
}

impl Clan {
    /// Its breeding stock: the animals in its store while it has a herding share, else none.
    pub fn stock(&self) -> f64 {
        if self.herds > 0.0 {
            self.actor.store[ANIMALS]
        } else {
            0.0
        }
    }

    /// What one of its people carries of `by`'s kind, its herd carrying as pack animals do
    /// (`pack::carries`).
    pub fn carry(&self, by: Carrier) -> Carry {
        crate::pack::carries(by, self.stock(), self.actor.people)
    }

    /// Its store without its breeding stock: what every food sum reads, so the herd is never spent,
    /// taken to a festival or levied.
    pub fn larder(&self) -> Basket {
        let mut b = self.actor.store;
        b[ANIMALS] -= self.stock();
        b
    }
}

impl Deref for Clan {
    type Target = Actor;
    fn deref(&self) -> &Actor {
        &self.actor
    }
}

impl DerefMut for Clan {
    fn deref_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
}

/// The clans' ids in a Fisher–Yates shuffle.
fn shuffled(w: &mut World) -> Vec<u32> {
    let mut ids: Vec<u32> = w.clans.keys().copied().collect();
    for i in (1..ids.len()).rev() {
        let j = rand_index(&mut w.rng, i + 1);
        ids.swap(i, j);
    }
    ids
}

/// Seed clans: one on a random land tile with food in each landmass of `min_landmass`+ tiles,
/// then more on random free land tiles with food until there are `seeds`; never in a sealed valley.
pub fn seed(w: &mut World) {
    // Nobody starts in a sealed valley: it stays empty until a scout bridges its wall.
    let has_food =
        |w: &World, i: usize| w.tiles[i].cap.iter().any(|&c| c > 0.0) && w.tiles[i].country != Country::Sealed;
    let mut homes: Vec<usize> = Vec::new();
    for mass in map::landmasses(&w.tiles, w.config.radius) {
        if mass.len() < CLAN.min_landmass {
            continue;
        }
        let fed: Vec<usize> = mass.into_iter().filter(|&i| has_food(w, i)).collect();
        if !fed.is_empty() {
            homes.push(fed[rand_index(&mut w.rng, fed.len())]);
        }
    }
    while homes.len() < CLAN.seeds {
        let free: Vec<usize> = (0..w.tiles.len())
            .filter(|&i| TERRAIN[w.tiles[i].terrain].land && has_food(w, i) && !homes.contains(&i))
            .collect();
        if free.is_empty() {
            break;
        }
        homes.push(free[rand_index(&mut w.rng, free.len())]);
    }
    for home in homes {
        let id = w.next_id;
        w.next_id += 1;
        homes::claim_land(w, id, &[home]);
        w.clans.insert(id, new_clan(id, home, CLAN.start_pop));
    }
}

pub fn new_clan(id: u32, home: usize, people: f64) -> Clan {
    Clan {
        id,
        actor: Actor::new(home, people),
        harvest: [0.0; N],
        basket: [0.0; N],
        fed_ratio: 1.0,
        fed: true,
        starving: false,
        hungry: 0,
        since: 0,
        walk: 0.0,
        walkers: 0.0,
        civ: None,
        leaning: BTreeMap::new(),
        gifts: BTreeMap::new(),
        market_turns: 0,
        drawn: 0,
        freed: None,
        parent: None,
        fields: 0.0,
        sown: Vec::new(),
        herds: 0.0,
        carry: 0.0,
        settled: false,
        settle_run: 0,
        nursing: 0.0,
        brew: 0.0,
        brewed: 0.0,
        born: 0.0,
        crowded: 0.0,
        trade: 0.0,
        rest: 0,
        trading: None,
        route_end: None,
        worked: [0.0; crate::jobs::JOBS],
    }
}

/// What a basket is worth to `need` people: each food in full up to `diet_share × need`, at
/// `excess_value` beyond it.
pub fn nutrition(b: &Basket, need: f64) -> f64 {
    let k = CLAN.diet_share * need;
    let food = || (0..N).filter(|&g| GOOD[g].eaten).map(|g| b[g]);
    food().map(|v| v.min(k)).sum::<f64>() + CLAN.excess_value * food().map(|v| (v - k).max(0.0)).sum::<f64>()
}

/// The `harvest` step: each clan in a shuffled order reaps its territory (`reap`: it gathers the tiles it
/// claims, and sows the field ground its room allows), then the field days on a tile that the clans
/// together overfill scale to its ground, and the takes are applied. Every tile walked this turn, inside
/// a territory or on a route, carries the clan's people as traffic (`TRAIL.keep` of last turn's stays);
/// each tile's take is recorded for `land::wear`.
pub fn harvest(w: &mut World) {
    for t in &mut w.tiles {
        t.traffic *= TRAIL.keep;
        t.used = false;
        t.take = [0.0; N];
    }
    // Pass one reaps every clan before any take or field total is written: each reads last turn's
    // `Tile.field` (the room `fields::room` leaves it) and the stock, and a clan gathers only its own
    // claims, so no two clans read one stock.
    beer::plan(w);
    let mut reaps: Vec<(u32, Walks, Vec<f64>, reap::Reaped)> = Vec::new();
    for id in shuffled(w) {
        let c = &w.clans[&id];
        let (walks, yearly) = reap::walks(w, c.home, &c.territory);
        // A civ besieged at its capital: its own clans there harvest nothing (`fight::posture`).
        let besieged = c.civ.and_then(|k| w.civs.get(&k)).is_some_and(|k| k.besieged && k.capital == c.home);
        let reaped = if besieged {
            reap::Reaped::empty(walks.tiles.len())
        } else {
            let gathers: Vec<bool> = walks.tiles.iter().map(|&t| homes::gathers(w, id, t)).collect();
            reap::reap(w, id, c.people, &c.larder(), &c.routes, &walks.tiles, &yearly, Split::actual(c), &gathers)
        };
        reaps.push((id, walks, yearly, reaped));
    }
    // Shared ground: where the clans' field days on a tile add to more than its ground, each clan's days
    // and grain there scale by ground over the total days.
    let mut total = vec![0.0; w.tiles.len()];
    for (_, walks, _, reaped) in &reaps {
        for (&t, &d) in walks.tiles.iter().zip(&reaped.days) {
            total[t] += d;
        }
    }
    for (_, walks, _, reaped) in &mut reaps {
        for (k, &t) in walks.tiles.iter().enumerate() {
            if total[t] > fields::ground(w, t) {
                let scale = fields::ground(w, t) / total[t];
                reaped.days[k] *= scale;
                reaped.grain[k] *= scale;
            }
        }
    }
    // Pass two applies the takes, this turn's field total per tile, the traffic and the baskets, in
    // the shuffled order.
    for t in &mut w.tiles {
        t.field = 0.0;
    }
    for (id, walks, yearly, reaped) in reaps {
        for (&i, t) in walks.tiles.iter().zip(&reaped.takes) {
            let tile = &mut w.tiles[i];
            for (f, x) in t.iter().enumerate() {
                tile.stock[f] = (tile.stock[f] - x).max(0.0);
                tile.take[f] += x;
            }
        }
        let mut sown = Vec::new();
        for (&i, &d) in walks.tiles.iter().zip(&reaped.days) {
            w.tiles[i].field += d;
            if d > 0.0 {
                sown.push((i, d));
            }
        }
        let c = &w.clans[&id];
        let (routes, home, people) = (c.routes.clone(), c.home, c.people);
        let exchange = w.config.exchange;
        actors::add_traffic(w, home, people, &walks, &routes);
        let food = reaped.food();
        let c = w.clans.get_mut(&id).unwrap();
        c.walk = yearly.iter().sum();
        c.harvest = food;
        actors::wear_tools(&mut c.actor.store, people);
        let (larder, herd) = (c.larder(), c.stock());
        c.carry = reaped.carry;
        c.basket = std::array::from_fn(|f| larder[f] + food[f] + reaped.dug[f]);
        beer::brew(c, reaped.brewing);
        c.worked = reaped.worked;
        if exchange {
            beer::lots(c);
            // Each source's dig arrives in the clan's one place for its wares.
            let mut held = c.store;
            for &(tile, g, amount) in &reaped.dug_at {
                c.actor.lots.mix(g, held[g], amount, &Lots::dug(g, tile));
                held[g] += amount;
            }
        }
        c.store = [0.0; N];
        // The herd stays behind, bred and less what the harvest took.
        c.store[ANIMALS] = (herd + reaped.change - reaped.herd).max(0.0);
        c.sown = sown;
        crate::trading::walked(w, id);
    }
    fields::index_sowers(w);
}

/// What `people` harvested beyond their need this turn, by nutrition.
pub fn surplus(harvest: &Basket, people: f64) -> f64 {
    (nutrition(harvest, people) - people).max(0.0)
}

/// The `eat` step: each clan eats for its diet, stores what's left less spoilage, and grows on its
/// surplus, holds or starves. A clan under one person dies and frees its tiles.
pub fn eat(w: &mut World) {
    let mut dead = Vec::new();
    let mut starving = Vec::new();
    let mut crowds = Vec::new();
    // The people living on each home tile, before anyone grows or dies this turn.
    let mut crowd: BTreeMap<usize, f64> = BTreeMap::new();
    for c in w.clans.values() {
        *crowd.entry(c.home).or_default() += c.people;
    }
    for c in w.clans.values_mut() {
        let was_starving = c.starving;
        let need = c.people;
        // The herd waits out the meal; only a clan left short eats into it.
        let herd = c.store[ANIMALS];
        c.store = c.basket;
        let mut got = c.eat_by_diet(need);
        let lean = herds::lean(herd, CLAN.stable_at * need - got);
        got += lean;
        c.spoil();
        c.store[ANIMALS] += herd - lean;
        c.fed_ratio = if need > 0.0 { got / need } else { 1.0 };
        c.fed = c.fed_ratio >= 0.999;
        c.starving = c.fed_ratio < CLAN.stable_at;
        if c.starving && !was_starving {
            // The food it has least of, which it is short of.
            let short =
                (0..N).filter(|&g| GOOD[g].eaten).min_by(|&a, &b| c.basket[a].total_cmp(&c.basket[b])).unwrap_or(0);
            starving.push((c.id, c.home, c.fed_ratio, short));
        }
        c.hungry = if c.starving { c.hungry + 1 } else { 0 };
        c.since += 1;
        c.born = 0.0;
        if c.fed {
            let full = (surplus(&c.harvest, need) / (CLAN.grow_full * need)).min(1.0);
            c.born = c.people * growth(c.settled) * full;
        } else if c.starving {
            c.people *= 1.0 - CLAN.starve * (1.0 - c.fed_ratio / CLAN.stable_at);
        }
        let crowded = crowding(crowd[&c.home]);
        c.crowded = c.people * crowded;
        if crowded >= 0.005 {
            crowds.push((c.id, crowded, crowd[&c.home]));
        }
        c.people += c.born - c.crowded;
        c.nursing = c.born * child_days(c.settled);
        if c.people < 1.0 {
            dead.push(c.id);
        }
    }
    for (id, share, people) in crowds {
        w.note(id, format!("loses {:.1}% of its people to crowding: {people:.0} live on its home tile", share * 100.0));
    }
    for (id, home, fed, short) in starving {
        w.emit(Event::new(EventKind::ClanStarving, home).clan(id));
        w.note(id, format!("began starving: fed {:.0}% of its need, short of {}", fed * 100.0, GOODS[short]));
    }
    for id in dead {
        let c = w.clans.remove(&id).unwrap();
        free(w, id, &c.territory);
    }
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let c = &w.clans[&id];
        // The land it holds: a home another clan holds is not its to divide.
        let held = c.territory.iter().filter(|&&t| homes::gathers(w, id, t)).count();
        if c.people >= CLAN.split_at && held >= 2 {
            // A daughter may go to her civ's signpost; else the clan divides its land.
            if !dividing::split(w, id, true) {
                dividing::divide_land(w, id);
            }
        } else if c.people >= CLAN.split_at || (c.starving && c.people >= CLAN.hungry_split) {
            dividing::split(w, id, false);
        }
    }
}

/// Clears `id`'s claim on `tiles`: only the claims it holds, so a home it lives on and another holds stays.
pub(crate) fn free(w: &mut World, id: u32, tiles: &[usize]) {
    for &i in tiles {
        if w.tiles[i].claim == Some(id) {
            w.tiles[i].claim = None;
        }
    }
}

/// The most a fed clan grows a turn, a share of its people: less for a gathering clan than a settled one.
pub fn growth(settled: bool) -> f64 {
    if settled {
        CLAN.growth.1
    } else {
        CLAN.growth.0
    }
}

/// The days a child costs a clan in its next harvest (`CLAN.child_days`): more for a gathering clan.
pub fn child_days(settled: bool) -> f64 {
    if settled {
        CLAN.child_days.1
    } else {
        CLAN.child_days.0
    }
}

/// The share of its people a clan loses to crowding this turn, with `people` living on its home tile.
pub fn crowding(people: f64) -> f64 {
    let r = (people - CLAN.split_at).max(0.0) / CLAN.crowd_at;
    (CLAN.crowd_rate * r * r).min(CLAN.crowd_most)
}

/// Tiles within `steps` steps of home over passable land, held by nobody and not a home, in tile order.
/// A daughter or a clan moving on never settles on another clan's home.
pub(crate) fn sites(w: &World, clan: &Clan, steps: i32) -> Vec<usize> {
    let passable = |i: usize| TERRAIN[w.tiles[i].terrain].land && passable(w, i);
    let mut seen = vec![clan.home];
    let mut visited = vec![false; w.tiles.len()];
    visited[clan.home] = true;
    let mut frontier = vec![clan.home];
    for _ in 0..steps {
        let mut next = Vec::new();
        for &i in &frontier {
            for j in neighbours(w, i) {
                if passable(j) && !visited[j] {
                    visited[j] = true;
                    seen.push(j);
                    next.push(j);
                }
            }
        }
        frontier = next;
    }
    // A home is a tile some clan lives on, held or not, and a site is never one.
    let mut homed = vec![false; w.tiles.len()];
    for c in w.clans.values() {
        homed[c.home] = true;
    }
    seen.retain(|&i| w.tiles[i].claim.is_none() && !homed[i]);
    seen.sort_unstable();
    seen
}

/// Among sites scoring above `min`, a weighted draw with weights `exp((score − best) /
/// choice_spread)`: one `rand` call. `None` if none score above `min`.
pub fn pick_site(w: &mut World, scored: &[(usize, f64)], min: f64) -> Option<usize> {
    let ok: Vec<(usize, f64)> = scored.iter().copied().filter(|&(_, v)| v > min).collect();
    let best = ok.iter().map(|&(_, v)| v).max_by(f64::total_cmp)?;
    let weights: Vec<f64> = ok.iter().map(|&(_, v)| libm::exp((v - best) / CLAN.choice_spread)).collect();
    let mut r = rand(&mut w.rng) * weights.iter().sum::<f64>();
    for (&(site, _), wt) in ok.iter().zip(&weights) {
        if r < *wt {
            return Some(site);
        }
        r -= wt;
    }
    ok.last().map(|&(site, _)| site)
}

/// Moving on: after `patience` starving turns, a clan moves to a site within `move_range` worth
/// more than its territory by `move_margin`. A civ's clan weighs its civ's signposts first
/// (`settle::draw`), and goes to one by chance where it is worth that much more. It frees its territory; home and territory become
/// the site.
fn move_on(w: &mut World, c: &Clan, now: f64) -> bool {
    let min = now + CLAN.move_margin;
    let posted = crate::settle::draw(w, c.civ, c.id, c.home, c.people, &c.larder(), min.max(SETTLE.fed));
    let (site, worth) = match posted {
        Some(found) => found,
        None => {
            let scored: Vec<(usize, f64)> = sites(w, c, CLAN.move_range)
                .into_iter()
                .map(|s| (s, reap::site_value(w, c.id, s, c.people, &c.larder())))
                .collect();
            let Some(site) = pick_site(w, &scored, min) else { return false };
            (site, scored.iter().find(|s| s.0 == site).map_or(0.0, |s| s.1))
        }
    };
    let (from, to) = (w.at(c.home), w.at(site));
    let to = if posted.is_some() { format!("its civ's signpost at {to}") } else { to };
    free(w, c.id, &c.territory);
    homes::claim_land(w, c.id, &[site]);
    let m = w.clans.get_mut(&c.id).unwrap();
    m.home = site;
    m.territory = vec![site];
    m.since = 0;
    m.hungry = 0;
    m.fields = 0.0;
    w.emit(Event::new(EventKind::ClanMoved, site).clan(c.id));
    w.note(
        c.id,
        format!("left {from} for {to} after starving {} turns: worth {worth:.1} there against {now:.1}", c.hungry),
    );
    true
}

/// The `move` step: each clan in a shuffled order moves on, or changes its territory by at most
/// one tile (`actors::change`: short of its harvest target it adds or swaps; at it, it drops);
/// then home steps towards the territory's middle and the territory keeps to the radius and to
/// what's connected.
pub fn adjust(w: &mut World) {
    let mut prices = homes::Prices::new(w);
    for id in shuffled(w) {
        let c = w.clans[&id].clone();
        let pinned = civs::is_civ_clan(w, id);
        if !pinned && c.hungry >= CLAN.patience {
            if move_on(w, &c, reap::value(w, &c, &c.territory)) {
                continue;
            }
            if c.hungry == CLAN.patience {
                let range = CLAN.move_range;
                w.note(id, format!("starving {} turns but no site within {range} steps is better", c.hungry));
            }
        }
        let changed = actors::change(
            w,
            c.home,
            &c.territory,
            !reap::at_target(w, &c, &c.territory),
            herds::radius(&c),
            CLAN.land_margin,
            |t| reap::value(w, &c, t),
        );
        // The civ's own clan stays on the capital: it adjusts its land around it. A farmer's home
        // steps toward its fields instead of the middle.
        // With towns on, a farmer's home makes one choice a turn: toward its fields, toward its festival,
        // or staying (`homes::step`).
        let chosen = if pinned { None } else { homes::step(w, &mut prices, &c, &changed) };
        let toward = if pinned || chosen.is_some() { None } else { fields::home_toward(w, &c, &changed) };
        let why = chosen.as_ref().map(|s| s.why);
        let (home, territory) = if let Some(s) = chosen {
            (s.home, s.territory)
        } else if pinned {
            (c.home, actors::trim(w, c.home, &changed, herds::radius(&c)))
        } else if let Some(target) = toward {
            actors::step_toward(w, c.home, target, &changed, herds::radius(&c))
        } else {
            actors::recentre(w, c.home, &changed, herds::radius(&c))
        };
        let dropped = c.territory.iter().filter(|t| !territory.contains(t)).count();
        if dropped > 0 {
            let (was, now) = (reap::value(w, &c, &c.territory), reap::value(w, &c, &territory));
            w.note(id, format!("let go of {dropped} tile(s): land worth {now:.2} now, {was:.2} before"));
        }
        if home != c.home {
            w.note(id, why.unwrap_or("moved its home to the middle of its land").to_string());
        }
        free(w, id, &c.territory);
        homes::claim_land(w, id, &territory);
        prices.moved(c.home, home);
        let m = w.clans.get_mut(&id).unwrap();
        m.home = home;
        m.territory = territory;
        fields::notch(w, id);
        herds::notch(w, id);
    }
}
