//! Clan missions for the army planner. Rank by hex distance first and price the actual
//! march for the best prospects only. All moves still go through the planner's order sink.

use std::collections::{BTreeMap, BTreeSet};

use super::ai::{front, Decision, Give};
use super::line::{store_of, turns};
use super::paths::{path_cached, Paths};
use super::{cut_off, fight, givers_at, pack_cap, Unit, UnitKind, EPS};
use crate::data::{Fighter, CIV, FIGHT, PLAN, TERRAIN, UNIT};
use crate::events::EventKind;
use crate::land::steps;
use crate::market::total;
use crate::{civs, settle, Order, World};

pub(super) struct Clans<'a> {
    lost: BTreeMap<u32, u32>,
    stores: Vec<usize>,
    reserved: BTreeSet<usize>,
    rivals: Vec<u32>,
    civ: u32,
    // Carries no references to the world, so the planner may give orders between readings.
    paths: &'a mut Paths,
}

impl<'a> Clans<'a> {
    pub(super) fn new(w: &World, civ: u32, paths: &'a mut Paths) -> Self {
        let mut freed: BTreeSet<_> = w.clans.values().filter(|k| k.freed.is_some()).map(|k| k.id).collect();
        let mut lost = BTreeMap::new();
        for e in w.events.iter().rev() {
            if freed.is_empty() {
                break;
            }
            if e.kind == EventKind::ClanFreed && e.clan.is_some_and(|id| freed.remove(&id)) {
                if let (Some(id), Some(owner)) = (e.clan, e.other) {
                    lost.insert(id, owner);
                }
            }
        }
        Self {
            lost,
            stores: crate::settle::roots(w, civ),
            reserved: BTreeSet::new(),
            rivals: w.units.values().filter(|u| u.civ != civ && u.camp().is_some()).map(|u| u.id).collect(),
            civ,
            paths,
        }
    }

    pub(super) fn paths(&mut self) -> &mut Paths {
        self.paths
    }

    pub(super) fn reserve(&mut self, tile: usize) {
        self.reserved.insert(tile);
    }

    /// Intercept a march by the turn on which the clan would join. Equal armies can contest
    /// a home. Once the enemy leaves a freed home, win it back like any unaligned clan.
    pub(super) fn defend(&mut self, w: &World, u: &Unit) -> Option<(usize, String)> {
        if !w.config.fight {
            return None;
        }
        let mut homes = Vec::new();
        for k in w.clans.values() {
            if self.reserved.contains(&k.home) {
                continue;
            }
            let ours = k.civ == Some(self.civ);
            let lost = self.lost.get(&k.id) == Some(&self.civ);
            if !ours && !lost {
                continue;
            }
            // A rival already marching away has left the home open for the recapture.
            let foe = self
                .rivals
                .iter()
                .map(|id| &w.units[id])
                .find(|o| o.dest() == Some(k.home) || (o.home == k.home && o.dest().is_none()));
            if ours && foe.is_none() {
                continue;
            }
            homes.push((k, foe, steps(w, u.home, k.home)));
        }
        homes.sort_by(|(a, _, da), (b, _, db)| b.people.total_cmp(&a.people).then(da.cmp(db)).then(a.id.cmp(&b.id)));
        let attack = fight::might(u).0;
        for (k, foe, _) in homes.into_iter().take(PLAN.clan_looks) {
            let Some(eta) = march(w, self.paths, u, k.home) else { continue };
            let why = if let Some(o) = foe {
                let defending: f64 = self
                    .rivals
                    .iter()
                    .map(|id| &w.units[id])
                    .filter(|r| r.dest() == Some(k.home) || (r.home == k.home && r.dest().is_none()))
                    .map(|r| r.people * fight::might(r).1)
                    .sum();
                let Some(enemy_eta) = march(w, self.paths, o, k.home) else { continue };
                // The arrival turn frees an aligned clan. An already freed clan can join that turn.
                let deadline = enemy_eta.max(1) + u32::from(k.civ.is_some() && o.home != k.home);
                // Allow a fight it can endure without retreating in the first exchange.
                let left = u.people - FIGHT.rate * defending;
                if left <= EPS || left * attack + EPS < FIGHT.retreat * defending || eta > deadline {
                    continue;
                }
                format!("defends clan {} at {}: rival army {} threatens its home", k.id, w.at(k.home), o.id)
            } else {
                if eta > PLAN.clan_march {
                    continue;
                }
                format!("wins back clan {} at {}: its home is open again", k.id, w.at(k.home))
            };
            return Some((k.home, why));
        }
        None
    }

    /// A clan's people per turn of occupation, discounted by its distance from the stores.
    /// A rival nearing a neutral home makes the race urgent, or makes it a poor prospect if
    /// it is already ahead. For a hostile home allow the extra turn to finish the win.
    pub(super) fn take(&mut self, w: &World, u: &Unit) -> Option<(usize, String)> {
        let here = u.home;
        if !self.reserved.contains(&here)
            && !self.rivals.iter().any(|id| w.units[id].home == here || w.units[id].dest() == Some(here))
        {
            if let Some(k) = w.clans.values().find(|k| k.home == here && k.freed == Some(self.civ)) {
                return Some((here, format!("wins clan {} at {}: one more turn on its freed home", k.id, w.at(here))));
            }
        }
        let mut homes = Vec::new();
        for k in w.clans.values() {
            if k.civ == Some(self.civ)
                || self.reserved.contains(&k.home)
                || !TERRAIN[w.tiles[k.home].terrain].land
                || (k.civ.is_some() && !w.config.fight)
            {
                continue;
            }
            let walk = steps(w, here, k.home);
            let supply = self.stores.iter().map(|&s| steps(w, s, k.home)).min().unwrap_or_default();
            let claim_turns = 1 + u32::from(k.civ.is_some());
            let estimate = (walk as f64 / PLAN.clan_steps).max(1.0);
            let value =
                k.people / ((estimate + f64::from(claim_turns - 1)) * (1.0 + PLAN.clan_supply * f64::from(supply)));
            homes.push((value, k, supply, claim_turns));
        }
        homes.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.home.cmp(&b.1.home)).then(a.1.id.cmp(&b.1.id)));

        let strength = u.people * fight::might(u).0;
        let mut best = None;
        for (_, k, supply, claim_turns) in homes.into_iter().take(PLAN.clan_looks) {
            let Some(eta) = march(w, self.paths, u, k.home) else { continue };
            if eta > PLAN.clan_march {
                continue;
            }
            let finish = eta.max(1) + claim_turns - 1;
            let mut race = false;
            let mut blocked = false;
            for o in self.rivals.iter().map(|id| &w.units[id]) {
                if o.home == k.home && o.dest().is_none() {
                    blocked = true;
                    break;
                }
                let strong = o.people * fight::might(o).1 * PLAN.edge >= strength - EPS;
                let coming = o.dest() == Some(k.home);
                let can_answer = k.civ == Some(o.civ) && strong;
                if !coming && !can_answer {
                    continue;
                }
                // Hex distance cheaply rejects enemies well outside the reply window.
                if !coming && f64::from(steps(w, o.home, k.home)) > PLAN.clan_steps * f64::from(finish + 1) {
                    continue;
                }
                let Some(reply) = march(w, self.paths, o, k.home) else { continue };
                if reply <= finish {
                    blocked = true;
                    break;
                }
                race |= coming;
            }
            if blocked {
                continue;
            }
            let urgency = if race { PLAN.clan_race } else { 1.0 };
            let score = urgency * k.people / (f64::from(finish) * (1.0 + PLAN.clan_supply * f64::from(supply)));
            if best.as_ref().is_none_or(|(v, _, _)| score > *v) {
                let verb = if k.civ.is_some() {
                    "frees and wins"
                } else if k.freed.is_some() {
                    "wins the freed"
                } else {
                    "wins"
                };
                let why = if race {
                    "it can arrive before a rival"
                } else if k.civ.is_some() {
                    "there's time to hold its home"
                } else {
                    "its people are worth the march from the stores"
                };
                best = Some((score, k.home, format!("{verb} clan {} at {}: {why}", k.id, w.at(k.home))));
            }
        }
        best.map(|(_, tile, why)| (tile, why))
    }
}

fn march(w: &World, paths: &mut Paths, u: &Unit, tile: usize) -> Option<u32> {
    let path = path_cached(w, paths, u.home, tile)?;
    let banked = if u.dest() == Some(tile) { u.banked } else { 0.0 };
    Some(turns(w, &path, u.home, banked))
}

/// The food `civ`'s mouths eat a turn: its armies' people.
fn mouths(w: &World, civ: u32) -> f64 {
    w.units.values().filter(|u| u.civ == civ && u.scout().is_none()).map(|u| u.people).sum::<f64>() * UNIT.food
}

/// The levy `civ`'s stores took this turn: the capital's and its settlements'.
fn levied(w: &World, civ: u32) -> f64 {
    w.civs[&civ].levied + settle::of(w, civ).filter_map(|s| w.settle_levied.get(&s.id)).sum::<f64>()
}

/// The food in `civ`'s stores: the capital's and its settlements'.
fn stored(w: &World, civ: u32) -> f64 {
    total(&w.civs[&civ].store) + settle::of(w, civ).map(|s| total(&s.store)).sum::<f64>()
}

/// Whether `civ`'s levy feeds its mouths and one more: the levy this turn, at all its stores, covers
/// them `PLAN.feed` times over, or its capital's store is so near its cap (`PLAN.full`) that the levy
/// is cut to the room left.
fn levy_feeds(w: &World, civ: u32) -> bool {
    let c = &w.civs[&civ];
    let eats = mouths(w, civ) + UNIT.food;
    let levied = levied(w, civ);
    levied + EPS >= PLAN.feed * eats || (total(&c.store) + EPS >= PLAN.full * CIV.store_cap && levied + EPS >= eats)
}

/// Whether `civ` can feed one more mouth raised at its store on `store`: its levy feeds it
/// (`levy_feeds`), a clan at that store's market can give a person, and the store holds
/// `PLAN.reserve` turns of the civ's mouths' food beyond `more`.
fn feeds_one_more(w: &World, civ: u32, more: f64, store: usize) -> bool {
    let eats = mouths(w, civ) + UNIT.food;
    levy_feeds(w, civ)
        && settle::store(w, civ, store).map_or(0.0, total) + EPS >= more + PLAN.reserve * eats
        && !givers_at(w, civ, store).is_empty()
}

/// Give hungry armies at their stores a warrior's relief. Raise separate parties while the levy
/// can keep them, then reinforce the first army for battle when the front is close.
pub(super) fn muster(w: &mut World, civ: u32, paths: &mut Paths, give: Give) {
    let c = &w.civs[&civ];
    let capital = c.capital;
    let stores = settle::roots(w, civ);
    let starving = stored(w, civ) + EPS < mouths(w, civ);
    let mut armies = w.units.values().filter(|u| u.civ == civ && u.camp().is_some());
    if let Some(u) = armies.clone().find(|u| starving || (u.hungry > 0 && stores.contains(&u.home))) {
        let order = Order::Disband { unit: u.id, n: Some(1), fighter: None };
        let _ = give(w, civ, Decision::Order(order));
        return;
    }
    if !levy_feeds(w, civ) {
        return;
    }
    let people: f64 = w.clans.values().filter(|k| k.civ == Some(civ)).map(|k| k.people).sum();
    let armed: f64 = armies.clone().map(|u| u.people).sum();
    if armed + 1.0 > PLAN.army * (people + armed) + EPS {
        return;
    }
    let fed = |s| feeds_one_more(w, civ, pack_cap(1.0), s);
    let new_party = armies.clone().count() < PLAN.clan_armies;
    let (into, store) = if new_party {
        let at = if stores.len() > 1 {
            front(w, civ, paths).map(|f| f.0).filter(|&s| fed(s)).unwrap_or(capital)
        } else {
            capital
        };
        (None, at)
    } else {
        let Some(u) = armies.next() else { return };
        let near =
            w.units.values().any(|o| o.civ != civ && o.camp().is_some() && c.claim.binary_search(&o.home).is_ok())
                || civs::alive(w).filter(|o| o.id != civ).any(|o| {
                    stores
                        .iter()
                        .any(|&s| paths.march_path(w, s, o.capital).is_some_and(|p| turns(w, &p, s, 0.0) <= PLAN.march))
                });
        if (!near && u.people + 1.0 > PLAN.party + EPS) || cut_off(w, u.id) {
            return;
        }
        let Some(store) = store_of(w, u.id) else { return };
        (Some(u.id), store)
    };
    if fed(store) {
        let at = (into.is_none() && store != capital).then_some(store);
        let order = Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into, at };
        let _ = give(w, civ, Decision::Order(order));
    }
}
