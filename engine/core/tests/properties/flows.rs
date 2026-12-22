//! The books: every store and every person in a world, read before and after a step, and what the design lets the
//! step do to them. A step not named here moves nothing. What a step takes from the land, eats, spoils, starves or
//! kills is worked out from the world before it, the data and the design's rule, not from the engine's functions,
//! so food or a person from nowhere is a difference in the books. `properties.md` says what each check proves.

use std::collections::{BTreeMap, BTreeSet};

use engine::data::*;
use engine::events::EventKind;
use engine::fields::{ground, yield_a_day};
use engine::market::{total, Basket};
use engine::units::{self, UnitKind};
use engine::{World, TURN};

use super::support::Seen;

/// Who holds a store. A unit has two: its pack, and the food at its stall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Holder {
    Clan(u32),
    Civ(u32),
    Settlement(u32),
    Pack(u32),
    Stall(u32),
}
use Holder::*;

/// Everything held and everyone alive, each counted once.
#[derive(Clone, Debug, PartialEq)]
pub struct Books {
    pub goods: BTreeMap<Holder, Basket>,
    pub people: BTreeMap<Holder, f64>,
}

/// The books of `w`. A clan's food is in its `basket` from the harvest until it has eaten (`baskets`), and in its
/// `store` the rest of the turn.
pub fn books(w: &World, baskets: bool) -> Books {
    let mut b = Books { goods: BTreeMap::new(), people: BTreeMap::new() };
    for c in w.clans.values() {
        if baskets {
            assert_eq!(c.store, [0.0; N], "clan {}'s food is in its basket alone", c.id);
        }
        b.goods.insert(Clan(c.id), if baskets { c.basket } else { c.store });
        b.people.insert(Clan(c.id), c.people);
    }
    b.goods.extend(w.civs.values().map(|c| (Civ(c.id), c.store)));
    b.goods.extend(w.settlements.values().map(|s| (Settlement(s.id), s.store)));
    for u in w.units.values() {
        b.goods.insert(Pack(u.id), u.store);
        b.goods.extend(u.stall.as_ref().map(|s| (Stall(u.id), s.food)));
        b.people.insert(Pack(u.id), u.people);
    }
    b
}

impl Books {
    fn sum(&self, of: impl Fn(&Holder) -> bool) -> Basket {
        let mut out = [0.0; N];
        for (_, b) in self.goods.iter().filter(|(h, _)| of(h)) {
            (0..N).for_each(|g| out[g] += b[g]);
        }
        out
    }
    fn heads(&self, of: impl Fn(&Holder) -> bool) -> f64 {
        self.people.iter().filter(|(h, _)| of(h)).map(|(_, p)| p).sum()
    }
    /// The books of the holders `of` picks.
    fn only(&self, of: impl Fn(&Holder) -> bool) -> Books {
        Books {
            goods: self.goods.iter().filter(|(h, _)| of(h)).map(|(h, b)| (*h, *b)).collect(),
            people: self.people.iter().filter(|(h, _)| of(h)).map(|(h, p)| (*h, *p)).collect(),
        }
    }
}

/// The rounding of a sum about `size` big: some thousand of its last places.
fn slack(size: f64) -> f64 {
    1e-12 * (1.0 + size.abs())
}

fn same(a: f64, b: f64, size: f64, what: &str) {
    assert!((a - b).abs() <= slack(size), "{what}: {a} became {b}, {:e} out", b - a);
}

fn same_goods(a: &Basket, b: &Basket, size: f64, what: &str) {
    (0..N).for_each(|g| same(a[g], b[g], size, &format!("{what}, {}", GOODS[g])));
}

/// `x` lies in `low..=high`, but for rounding.
fn within(x: f64, low: f64, high: f64, size: f64, what: &str) {
    let e = slack(size);
    assert!(x >= low - e && x <= high + e, "{what}: {x} is outside {low} to {high}");
}

fn plus(a: &Basket, b: &Basket) -> Basket {
    std::array::from_fn(|g| a[g] + b[g])
}

/// Every good and person is a real amount, none below nothing. No tolerance: a store a hair under zero fails.
pub fn no_negative(w: &World, after: &str) {
    let ok = |x: f64, what: &dyn Fn() -> String| {
        assert!(x.is_finite() && x >= 0.0, "after {after}, {} holds {x:e}", what());
    };
    let each = |b: &Basket, what: &dyn Fn() -> String| {
        (0..N).for_each(|g| ok(b[g], &|| format!("{} of {}", GOODS[g], what())));
    };
    for c in w.clans.values() {
        each(&c.store, &|| format!("clan {}'s store", c.id));
        each(&c.basket, &|| format!("clan {}'s basket", c.id));
        ok(c.people, &|| format!("clan {}'s people", c.id));
    }
    for (h, b) in &books(w, false).goods {
        each(b, &|| format!("{h:?}"));
    }
    for u in w.units.values() {
        ok(u.people, &|| format!("unit {}'s people", u.id));
    }
    for (i, t) in w.tiles.iter().enumerate() {
        each(&t.stock, &|| format!("tile {i}'s stock"));
    }
}

/// Runs a turn's steps on `w`, which the caller cloned, and calls `check` with the world on both sides of each.
pub fn watch(w: &mut World, mut check: impl FnMut(&str, &World, &World)) {
    for step in TURN {
        let before = w.clone();
        (step.run)(w);
        check(step.name, &before, w);
    }
}

/// Checks what step `name` did to the books.
pub fn step(name: &str, a: &World, b: &World, seen: &mut Seen) {
    let (before, after) = (books(a, matches!(name, "trade" | "eat")), books(b, matches!(name, "harvest" | "trade")));
    land(name, a, b);
    match name {
        "harvest" => harvest(a, b, &before, &after, seen),
        "trade" => trade(a, b, &before, &after, seen),
        "eat" => eat(a, b, &before, &after, seen),
        "people" => festivals(a, b, &before, &after, seen),
        "civs" => upkeep(a, b, &before, &after, seen),
        "ai" => orders(a, b, seen),
        "units" => campaign(a, b, &before, &after, seen),
        "end" if a.civs.is_empty() && !b.civs.is_empty() => founding(a, b),
        "settle" => {
            // A new settlement's store starts with nothing in it.
            let new = |h: &Holder| matches!(h, Settlement(id) if !a.settlements.contains_key(id));
            assert!(after.only(new).goods.values().all(|s| *s == [0.0; N]), "a settlement is founded with food");
            assert_eq!(before, after.only(|h| !new(h)), "settle");
        }
        _ => assert_eq!(before, after, "the {name} step moves no goods and no people"),
    }
}

/// The food on the land: it grows back to its cap in `regrow`, and only harvest, wear and armies take it down.
fn land(name: &str, a: &World, b: &World) {
    for (i, (s, t)) in a.tiles.iter().zip(&b.tiles).enumerate() {
        for g in 0..N {
            let (was, now) = (s.stock[g], t.stock[g]);
            match name {
                "regrow" => {
                    let most = if s.fallow > 0 { 0.0 } else { s.cap[g] * (FOOD[g].regen + FOOD[g].restock) };
                    within(now, was, (was + most).min(s.cap[g].max(was)), was, &format!("tile {i} regrows"));
                }
                "harvest" => within(now, was * (1.0 - CLAN.take_rate), was, was, &format!("tile {i}'s harvest")),
                "units" | "wear" | "hold" => within(now, 0.0, was, was, &format!("tile {i} after {name}")),
                _ => assert!(was == now, "{name} changed tile {i}'s stock from {was} to {now}"),
            }
        }
    }
}

/// Founding endows each civ's store, and its scout's people and pack come out of its clans and that store.
pub fn founding(a: &World, b: &World) {
    let (before, after) = (books(a, false), books(b, false));
    let endowed = b.civs.values().fold(before.sum(|_| true), |s, _| plus(&s, &CIV.endowment));
    let held = after.sum(|_| true);
    same_goods(&endowed, &held, total(&held), "founding");
    same(before.heads(|_| true), after.heads(|_| true), before.heads(|_| true), "founding's people");
}

/// A clan's store grows by what left the stock of the tiles it claims and what the field days it sowed yield. Its
/// salt and obsidian come only from a source it claims, no faster than its days dig, and its tools wear.
fn harvest(a: &World, b: &World, before: &Books, after: &Books, seen: &mut Seen) {
    let rest = |h: &Holder| !matches!(h, Clan(_));
    assert_eq!(before.only(rest), after.only(rest), "harvest is the clans' alone");
    assert_eq!(before.people, after.people, "harvest moves no people");
    let mut sown = vec![0.0; a.tiles.len()];
    for (id, c) in &b.clans {
        let was = a.clans[id].store;
        let mut gain = [0.0; N];
        for &t in c.territory.iter().filter(|&&t| a.tiles[t].claim == Some(*id)) {
            (0..N).for_each(|g| gain[g] += a.tiles[t].stock[g] - b.tiles[t].stock[g]);
        }
        for &(t, days) in &c.sown {
            assert!(c.territory.contains(&t), "clan {id} sowed off its land");
            sown[t] += days;
            gain[GRAIN] += days * yield_a_day(a, t);
            seen.add("fields sown");
        }
        let days = c.people * CLAN.work;
        for g in 0..N {
            let what = format!("clan {id}'s harvest of {}", GOODS[g]);
            if GOOD[g].eaten {
                same(was[g] + gain[g], c.basket[g], total(&c.basket) + 10.0, &what);
                continue;
            }
            let source = c.territory.iter().any(|&t| a.tiles[t].source == Some(g) && a.tiles[t].claim == Some(*id));
            let dug = if source { days * SOURCE.share * GOOD[g].dig } else { 0.0 };
            let worn = if GOOD[g].uses == Use::Arms { was[g].min(c.people * TOOLS.each) * TOOLS.wear } else { 0.0 };
            within(c.basket[g], was[g] - worn, was[g] - worn + dug, was[g] + dug, &what);
            if c.basket[g] > was[g] {
                seen.add("a source dug");
            }
        }
    }
    // Nobody's stock went but the claimants', and no ground was sown past what it takes.
    for (i, (s, t)) in a.tiles.iter().zip(&b.tiles).enumerate() {
        assert!(s.stock == t.stock || s.claim.is_some_and(|c| a.clans.contains_key(&c)), "tile {i} fed nobody");
        same(sown[i], t.field, sown[i], &format!("tile {i}'s field days"));
        within(sown[i], 0.0, ground(a, i), sown[i], &format!("tile {i}'s ground"));
    }
}

/// Trade only moves goods, and only among one market's own: the clans that came, the store that stands there, and
/// the armies that traded.
fn trade(a: &World, b: &World, before: &Books, after: &Books, seen: &mut Seen) {
    assert_eq!(before.people, after.people, "trade moves no people");
    // The market each holder deals at; `None` deals nowhere. A unit deals where its trade says.
    let at = |h: &Holder| match h {
        Clan(id) => a.clans[id].market,
        Civ(id) => Some(a.civs[id].market),
        Settlement(id) => Some(a.settlements[id].market),
        Pack(id) | Stall(id) => b.units[id].traded.as_ref().map(|t| t.market),
    };
    // A unit paid for a new market leaves the food at its old stall behind.
    let mut left: BTreeMap<Option<u32>, Basket> = BTreeMap::new();
    let mut two = BTreeSet::new();
    let mut bought = 0.0;
    for (id, u) in &a.units {
        let now = &b.units[id];
        if let Some(s) = u.stall.as_ref().filter(|s| now.stall.as_ref().is_none_or(|n| n.market != s.market)) {
            let sum = left.entry(at(&Stall(*id))).or_insert([0.0; N]);
            *sum = plus(sum, &s.food);
            seen.add("a stall left behind");
        }
        // An army on one market with its stall at another may trade at both: their books are read as one.
        let on = a.markets.values().find(|m| m.tile == u.home).map(|m| m.id);
        if let (Some(on), Some(s)) = (on, u.stall.as_ref().filter(|s| Some(s.market) != on)) {
            two.extend([on, s.market]);
            // What it buys at its stall it leaves there too when it then buys where it stands: at most its pack's room.
            if now.stall.as_ref().is_some_and(|n| n.market == on) {
                bought += units::cap_of(u);
                seen.add("an army buys at two markets");
            }
        }
        if now.traded.is_some() {
            seen.add("an army trades");
        }
    }
    let group = |h: &Holder| at(h).map(|m| if two.contains(&m) { 0 } else { m });
    let groups: BTreeSet<Option<u32>> = after.goods.keys().map(group).collect();
    for m in groups {
        let mine = |h: &Holder| group(h) == m;
        if m.is_none() {
            assert_eq!(before.only(mine), after.only(mine), "who deals at no market keeps what it had");
            continue;
        }
        let gone = left.iter().filter(|(k, _)| k.map(|k| if two.contains(&k) { 0 } else { k }) == m);
        let gone = gone.fold([0.0; N], |s, (_, b)| plus(&s, b));
        let (was, now) = (before.sum(mine), after.sum(mine));
        let (now, size, what) = (plus(&now, &gone), was.iter().sum(), format!("market {m:?}"));
        if m == Some(0) && bought > 0.0 {
            within(total(&now), total(&was) - bought, total(&was), size, &what);
            (FOOD_N..N).for_each(|g| same(was[g], now[g], size, &what));
        } else {
            same_goods(&was, &now, size, &what);
        }
    }
    // A fallen civ's counts are its last turn's.
    for (id, c) in b.civs.iter().filter(|(_, c)| !c.is_out()) {
        within(c.given, 0.0, a.civs[id].gift, c.given, "a gift is at most what the civ set");
        for (what, met) in [("a gift given", c.given), ("a store posted", c.posted), ("a levy paid", c.levied)] {
            if met > 0.0 {
                seen.add(what);
            }
        }
    }
    if after.sum(|h| matches!(h, Settlement(_))) != before.sum(|h| matches!(h, Settlement(_))) {
        seen.add("a settlement's levy");
    }
}

/// What spoiling leaves of a store that lets `salt` of its salt keep food: a unit of it keeps `KEEPING.keeps` food
/// and spares that food `KEEPING.slows` of its spoiling.
fn spoiled(held: &Basket, salt: f64) -> Basket {
    let food = total(held);
    let spared = if food > 0.0 { KEEPING.slows * (salt * KEEPING.keeps / food).min(1.0) } else { 0.0 };
    std::array::from_fn(|g| match GOOD[g].uses {
        Use::Food => held[g] * (1.0 - GOOD[g].spoil * (1.0 - spared)),
        Use::Keeps => (held[g] - salt) * (1.0 - GOOD[g].spoil),
        Use::Arms => held[g] * (1.0 - GOOD[g].spoil),
    })
}

/// The salt that keeps `held` when none is held back: what its food needs, at most all of it.
fn keeping(held: &Basket) -> f64 {
    held[SALT].min(total(held) / KEEPING.keeps)
}

/// The food `held` is worth to `people` who eat it all: each food up to a share of their need in full, and what is past
/// that at `CLAN.excess_value`.
fn worth(held: &Basket, people: f64) -> f64 {
    let k = CLAN.diet_share * people;
    held[..FOOD_N].iter().map(|v| v.min(k) + (v - k).max(0.0) * CLAN.excess_value).sum()
}

/// What `people` get out of `held`, and what they leave: each food up to a share of their need, then of the rest what
/// still wants, at less than a food each.
fn meal(held: &Basket, people: f64) -> (f64, Basket) {
    let k = CLAN.diet_share * people;
    let first: f64 = held[..FOOD_N].iter().map(|v| v.min(k)).sum();
    let rest: f64 = held[..FOOD_N].iter().map(|v| (v - k).max(0.0)).sum();
    let more = ((people - first).max(0.0) / CLAN.excess_value).min(rest);
    let share = if rest > 0.0 { 1.0 - more / rest } else { 0.0 };
    let left = std::array::from_fn(|g| if g < FOOD_N { (held[g] - k).max(0.0) * share } else { held[g] });
    (first + more * CLAN.excess_value, left)
}

/// Each clan eats its meal and its store spoils; it grows on a harvest beyond its need, starves short of it and loses
/// people to a crowded home. What is left is the clan's and the daughters' it sends out, or nobody's once it is under
/// a person.
fn eat(a: &World, b: &World, before: &Books, after: &Books, seen: &mut Seen) {
    let rest = |h: &Holder| !matches!(h, Clan(_));
    assert_eq!(before.only(rest), after.only(rest), "eating is the clans' alone");
    let mut crowd: BTreeMap<usize, f64> = BTreeMap::new();
    a.clans.values().for_each(|c| *crowd.entry(c.home).or_default() += c.people);
    let mut known = 0;
    for (id, c) in &a.clans {
        let p = c.people;
        let (got, left) = meal(&c.basket, p);
        let left = spoiled(&left, keeping(&left));
        let fed = got / p;
        let harvested = worth(&c.harvest, p);
        let growth = if c.settled { CLAN.growth.1 } else { CLAN.growth.0 };
        let born =
            if fed >= 0.999 { p * growth * ((harvested - p).max(0.0) / (CLAN.grow_full * p)).min(1.0) } else { 0.0 };
        let starving = fed < CLAN.stable_at;
        let alive = if starving { p * (1.0 - CLAN.starve * (1.0 - fed / CLAN.stable_at)) } else { p };
        let over = (crowd[&c.home] - CLAN.split_at).max(0.0) / CLAN.crowd_at;
        let people = alive + born - alive * (CLAN.crowd_rate * over * over).min(CLAN.crowd_most);

        let family = |h: &Holder| {
            matches!(h, Clan(k) if k == id
            || (!a.clans.contains_key(k) && b.clans[k].parent == Some(*id)))
        };
        let members = after.only(family).people.len();
        known += members;
        for (met, what) in [
            (born > 0.0, "a clan grows"),
            (starving, "a clan starves"),
            (over > 0.0, "a home is crowded"),
            (members > 1, "a clan divides"),
            (keeping(&left) > 0.0, "salt keeps a clan's food"),
        ] {
            if met {
                seen.add(what);
            }
        }
        if (people - 1.0).abs() < 1e-9 {
            continue;
        }
        if people < 1.0 {
            assert_eq!(members, 0, "clan {id} of {people} people dies, and its store with it");
            seen.add("a clan dies");
            continue;
        }
        same(people, after.heads(family), p, &format!("clan {id}'s people after eating"));
        same_goods(&left, &after.sum(family), total(&c.basket) + 10.0, &format!("clan {id}'s store after eating"));
    }
    assert_eq!(known, b.clans.len(), "every clan is one that was or its daughter");
}

/// At a festival people and, when a clan joins another, its store pass between the clans that came to it.
fn festivals(a: &World, _: &World, before: &Books, after: &Books, seen: &mut Seen) {
    let market = |h: &Holder| if let Clan(id) = h { a.clans[id].market } else { None };
    let away = |h: &Holder| market(h).is_none();
    assert_eq!(before.only(away), after.only(away), "who came to no festival keeps its people and store");
    for m in a.markets.keys() {
        let here = |h: &Holder| market(h) == Some(*m);
        let (was, now) = (before.sum(here), after.sum(here));
        same_goods(&was, &now, was.iter().sum(), &format!("festival {m}'s stores"));
        same(before.heads(here), after.heads(here), before.heads(here), &format!("festival {m}'s people"));
        if before.only(here).people != after.only(here).people {
            seen.add("people move at a festival");
        }
        if before.only(here).people.len() > after.only(here).people.len() {
            seen.add("a clan merges");
        }
    }
}

/// A civ's stores spoil, and lose what is over their cap. Salt goes only by keeping food: all that the food needs,
/// unless an army's pay holds some back.
fn upkeep(a: &World, b: &World, before: &Books, after: &Books, seen: &mut Seen) {
    let rest = |h: &Holder| !matches!(h, Civ(_) | Settlement(_));
    assert_eq!(before.only(rest), after.only(rest), "upkeep is the civs' stores' alone");
    for (h, was) in &before.goods {
        let (cap, civ, lost) = match h {
            Civ(id) if a.civs[id].is_out() => {
                assert_eq!(was, &after.goods[h], "a fallen civ's store");
                continue;
            }
            Civ(id) => (CIV.store_cap, *id, b.civs[id].lost),
            Settlement(id) => (SETTLE.store_cap, a.settlements[id].civ, b.settlements[id].lost),
            _ => continue,
        };
        let now = after.goods[h];
        let size = total(was) + was[SALT] + 10.0;
        let used = (was[SALT] - now[SALT] / (1.0 - GOOD[SALT].spoil)).max(0.0);
        let pays = a.config.exchange && a.units.values().any(|u| u.civ == civ && u.kind() == UnitKind::Camp);
        within(used, if pays { 0.0 } else { keeping(was) }, keeping(was), size, &format!("{h:?}'s salt used"));
        let left = spoiled(was, used);
        let over = (total(&left) - cap).max(0.0);
        let kept = if over > 0.0 { cap / total(&left) } else { 1.0 };
        let left = std::array::from_fn(|g| if GOOD[g].eaten { left[g] * kept } else { left[g] });
        // The salt's own rounding is `KEEPING.keeps` times as big in food.
        same_goods(&left, &now, size * KEEPING.keeps, &format!("{h:?} after upkeep"));
        same(over, lost, size * KEEPING.keeps, &format!("{h:?}'s food lost to its cap"));
        if over > 0.0 {
            seen.add("a store over its cap");
        }
        if used > 0.0 {
            seen.add("salt keeps a store");
        }
    }
}

/// Orders, the player's and the planner's: people and goods pass between a civ's own clans, units and stores. The
/// obsidian that arms warriors is used up, and a disbanded army leaves its stall behind. With no clan to go home to,
/// the disbanded are lost.
pub fn orders(a: &World, b: &World, seen: &mut Seen) {
    let (before, after) = (books(a, false), books(b, false));
    let civ = |h: &Holder| match h {
        Clan(id) => a.clans[id].civ,
        Civ(id) => Some(*id),
        Settlement(id) => Some(a.settlements[id].civ),
        Pack(id) | Stall(id) => a.units.get(id).or(b.units.get(id)).map(|u| u.civ),
    };
    let nobodys = |h: &Holder| civ(h).is_none();
    assert_eq!(before.only(nobodys), after.only(nobodys), "an order moves nobody else's goods or people");
    for id in a.civs.keys() {
        let mine = |h: &Holder| civ(h) == Some(*id);
        if before.only(mine) == after.only(mine) {
            continue;
        }
        if !a.clans.values().any(|c| c.civ == Some(*id)) {
            seen.add("a civ with no clan disbands");
            within(after.heads(mine), 0.0, before.heads(mine), 1.0, "nobody comes from nowhere");
            continue;
        }
        let raised: f64 = before
            .people
            .iter()
            .filter(|(h, _)| matches!(h, Clan(_)) && mine(h))
            .map(|(h, p)| (p - after.people.get(h).copied().unwrap_or(0.0)).max(0.0))
            .sum();
        let (mut was, now) = (before.sum(mine), after.sum(mine));
        for u in a.units.values().filter(|u| u.civ == *id && !b.units.contains_key(&u.id)) {
            if let Some(s) = &u.stall {
                was = std::array::from_fn(|g| was[g] - s.food[g]);
                seen.add("a disbanded army leaves its stall");
            }
        }
        same(
            before.heads(mine),
            after.heads(mine),
            before.heads(mine),
            &format!("civ {id}'s people through its orders"),
        );
        for g in 0..N {
            let arms = if GOOD[g].uses == Use::Arms { raised * ARMS.each } else { 0.0 };
            within(
                now[g],
                was[g] - arms,
                was[g],
                was.iter().sum(),
                &format!("civ {id}'s {} through its orders", GOODS[g]),
            );
        }
        seen.add(if raised > 0.0 { "people raised" } else { "people sent home" });
    }
}

/// The armies' and scouts' turn. Packs and stalls spoil, units take food off the land and out of their stores, and
/// eat a food a person. A fed unit ate exactly that. A hungry one ate what it had, under its need, so with one hungry,
/// lost, or a capital fallen the food is held between two bounds instead (`exact` counts the turns that had none).
fn campaign(a: &World, b: &World, before: &Books, after: &Books, seen: &mut Seen) {
    let events = &b.events[a.events.len()..];
    let any = |k: EventKind| events.iter().any(|e| e.kind == k);

    // People: the fallen, the scouts starved or killed, and warriors starved with no clan to go home to.
    let fallen: f64 = b.civs.iter().map(|(id, c)| c.army.fallen - a.civs[id].army.fallen).sum();
    assert!(fallen == 0.0 || (a.config.fight && !b.contested.is_empty()), "people fell where nobody fought");
    let mut lost = fallen;
    let mut astray = 0.0;
    for e in events {
        let people = e.unit.and_then(|u| a.units.get(&u)).map_or(0.0, |u| u.people);
        match e.kind {
            EventKind::ScoutKilled => lost += people,
            EventKind::ScoutStarved => lost += people.min(1.0),
            EventKind::WarriorsStarved if e.clan.is_none() => astray += 1.0,
            _ => {}
        }
    }
    if a.clans.is_empty() {
        astray += before.heads(|h| matches!(h, Pack(_)));
    }
    let was = before.heads(|_| true);
    within(was - after.heads(|_| true), lost, lost + astray, was, "people lost in the units' turn");
    let homeward = any(EventKind::WarriorsStarved) || any(EventKind::ArmySurrendered) || any(EventKind::CapitalFell);
    if !homeward {
        let clans = |h: &Holder| matches!(h, Clan(_));
        assert_eq!(before.only(clans), after.only(clans), "no unit came home to a clan");
    }

    // Goods: what must have gone, and what may have, for each civ and good.
    let mut must: BTreeMap<u32, Basket> = a.civs.keys().map(|&c| (c, [0.0; N])).collect();
    let mut may = must.clone();
    let mut eaten: BTreeMap<u32, (f64, f64)> = a.civs.keys().map(|&c| (c, (0.0, 0.0))).collect();
    let put = |to: &mut BTreeMap<u32, Basket>, civ: u32, b: &Basket| {
        let sum = to.get_mut(&civ).unwrap();
        *sum = plus(sum, b);
    };
    for u in a.units.values() {
        let spoils = |held: &Basket, salt: f64| {
            let left = spoiled(held, salt);
            std::array::from_fn(|g| held[g] - left[g])
        };
        // With exchange on, an army's salt is its pay and keeps nothing. A scout's pack doesn't spoil.
        if u.kind() == UnitKind::Camp {
            put(&mut must, u.civ, &spoils(&u.store, if a.config.exchange { 0.0 } else { keeping(&u.store) }));
        }
        let stall = u.stall.as_ref().map_or([0.0; N], |s| s.food);
        put(&mut must, u.civ, &spoils(&stall, keeping(&stall)));
        let need = u.people * UNIT.food;
        let (least, most) = eaten.get_mut(&u.civ).unwrap();
        match b.units.get(&u.id) {
            Some(now) => {
                if now.hungry == 0 {
                    *least += now.people * UNIT.food;
                    *most += now.people * UNIT.food;
                } else {
                    *most += need;
                    seen.add("a unit goes hungry");
                }
                let moved = |s: &engine::exchange::Stall| now.stall.as_ref().is_none_or(|n| n.market != s.market);
                if u.stall.as_ref().is_some_and(moved) {
                    put(&mut may, u.civ, &stall);
                    seen.add("a stall left behind");
                }
            }
            // Gone, with whatever it had by then: its pack, its stall, what it was brought.
            None => {
                *most += need + units::cap_of(u);
                put(&mut may, u.civ, &plus(&u.store, &stall));
                seen.add("a unit is gone");
            }
        }
    }
    // A warrior starved with no clan to go home to is lost, and his share of the pack with him.
    for e in events.iter().filter(|e| e.kind == EventKind::WarriorsStarved && e.clan.is_none()) {
        let u = &a.units[&e.unit.expect("the starved army")];
        put(&mut may, u.civ, &u.store);
        seen.add("a warrior starves with no home");
    }
    for e in events.iter().filter(|e| e.kind == EventKind::CapitalFell) {
        let civ = e.civ.expect("the fallen civ");
        put(&mut may, civ, &a.civs[&civ].store);
        a.settlements.values().filter(|s| s.civ == civ).for_each(|s| put(&mut may, civ, &s.store));
        seen.add("a capital falls");
    }
    for (met, what) in [
        (fallen > 0.0, "people fall in a fight"),
        (any(EventKind::ArmySurrendered), "an army surrenders"),
        (any(EventKind::WarriorsStarved), "warriors starve"),
        (any(EventKind::ScoutKilled), "a scout is killed"),
    ] {
        if met {
            seen.add(what);
        }
    }

    let taken: f64 = a.tiles.iter().zip(&b.tiles).map(|(s, t)| total(&s.stock) - total(&t.stock)).sum();
    let foraged = |w: &World, c: &u32| w.civs[c].army.foraged + w.civs[c].army.pillaged;
    let counted: f64 = a.civs.keys().map(|c| foraged(b, c) - foraged(a, c)).sum();
    // The counters run over the whole game, so their difference rounds as they do.
    let run: f64 = a.civs.keys().map(|c| foraged(b, c)).sum();
    same(taken, counted, total(&before.sum(|_| true)) + run, "food off the land into packs");
    if taken > 0.0 {
        seen.add("food foraged or pillaged");
    }

    let civ = |h: &Holder| match h {
        Clan(_) => None,
        Civ(id) => Some(*id),
        Settlement(id) => Some(a.settlements[id].civ),
        Pack(id) | Stall(id) => Some(a.units[id].civ),
    };
    let check = |mine: &dyn Fn(&Holder) -> bool, civs: &[u32], off: f64, what: &str| {
        let (was, now) = (before.sum(mine), after.sum(mine));
        let of = |b: &BTreeMap<u32, Basket>| civs.iter().fold([0.0; N], |s, c| plus(&s, &b[c]));
        let (must, may) = (of(&must), of(&may));
        let (least, most) = civs.iter().fold((0.0, 0.0), |s, c| (s.0 + eaten[c].0, s.1 + eaten[c].1));
        let size = was.iter().sum::<f64>() + run + 10.0;
        let gone = total(&was) + off - total(&now);
        within(gone, total(&must) + least, total(&must) + total(&may) + most, size, &format!("{what}'s food gone"));
        for g in (0..N).filter(|&g| !GOOD[g].eaten) {
            within(was[g] - now[g], must[g], must[g] + may[g], size, &format!("{what}'s {} gone", GOODS[g]));
        }
        least == most && may == [0.0; N]
    };
    let all: Vec<u32> = a.civs.keys().copied().collect();
    if check(&|_| true, &all, taken, "the world") && !all.is_empty() {
        seen.add("units' food balances exactly");
    }
    // A civ alone balances too, while no army changes sides.
    if !homeward {
        for c in &all {
            check(&|h| civ(h) == Some(*c), &[*c], foraged(b, c) - foraged(a, c), &format!("civ {c}"));
        }
    }
}
