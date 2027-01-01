//! The planner's riders: when a civ raises horsemen, how many, and what they do that its foot army
//! doesn't. A party gathers at its store, where its horses eat, rides for land and clans, and turns
//! back while its pack still feeds the ride.

use super::ai::{armed, front, levied, mouths, stored, Decision, Give};
use super::line::{store_of, turns};
use super::mounts::horsemen;
use super::paths::{path_cached, Paths};
use super::{can_raise_fighter, cap_of, cut_off, foot_army, pack_cap, Unit, UnitKind, EPS};
use crate::civs;
use crate::data::*;
use crate::market::total;
use crate::orders::Order;
use crate::settle;
use crate::world::World;

/// Whether army `u` rides: all its people are horsemen.
pub(super) fn rides(u: &Unit) -> bool {
    u.people > EPS && horsemen(u) + EPS >= u.people
}

/// `civ`'s party of horsemen.
fn party(w: &World, civ: u32) -> Option<&Unit> {
    w.units.values().find(|u| u.civ == civ && rides(u))
}

/// The party's size. A party at a store that can't feed it, or whose civ's stores can't feed the civ's
/// mouths a turn, sends a rider home. Else, once the civ has a foot army, it raises one rider at a time up to
/// `RIDERS.most`, from its party's store or a new party at its front store: while its armies are under
/// `PLAN.army` of its people, its levy covers its mouths and the rider's `PLAN.feed` times over (or fills
/// its store), and the store holds his pack and `PLAN.reserve` turns of food.
pub(super) fn muster(w: &mut World, civ: u32, paths: &mut Paths, give: Give) {
    let eats = Fighter::Horsemen.rules().eats * UNIT.food;
    let seen = party(w, civ).map(|u| (u.id, u.people, u.hungry, u.home));
    let stores = settle::roots(w, civ);
    if let Some((id, _, hungry, home)) = seen {
        let short = stored(w, civ) + EPS < mouths(w, civ);
        if stores.contains(&home) && (hungry > 0 || short) {
            w.note(id, "the store can't feed its horses: a rider goes home".to_string());
            let _ = give(w, civ, Decision::Order(Order::Disband { unit: id, n: Some(1), fighter: None }));
            return;
        }
        if hungry > 0 || cut_off(w, id) {
            return;
        }
    }
    if foot_army(w, civ).is_none() || seen.is_some_and(|s| s.1 + 1.0 > RIDERS.most + EPS) {
        return;
    }
    let people: f64 = w.clans.values().filter(|k| k.civ == Some(civ)).map(|k| k.people).sum();
    let all = armed(w, civ);
    if all + 1.0 > PLAN.army * (people + all) + EPS {
        return;
    }
    let all_eat = mouths(w, civ) + eats;
    let levy = levied(w, civ);
    let full = total(&w.civs[&civ].store) + EPS >= PLAN.full * CIV.store_cap;
    if levy + EPS < PLAN.feed * all_eat && !(full && levy + EPS >= all_eat) {
        return;
    }
    let capital = w.civs[&civ].capital;
    let can = |w: &World, s: usize| {
        settle::store(w, civ, s).map_or(0.0, |x| total(&x.store)) + EPS
            >= pack_cap(Fighter::Horsemen.rules().eats) + PLAN.reserve * all_eat
            && can_raise_fighter(w, civ, 1, Fighter::Horsemen, s).is_ok()
    };
    let into = seen.map(|s| s.0);
    let at = match into {
        Some(id) => store_of(w, id),
        None => front(w, civ, paths).map(|f| f.0).filter(|&s| can(w, s)).or(Some(capital)),
    };
    let Some(store) = at.filter(|&s| can(w, s)) else { return };
    let at = if into.is_some() || store == capital { None } else { Some(store) };
    let _ = give(
        w,
        civ,
        Decision::Order(Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Horsemen, into, at }),
    );
}

/// Why party `id`, away from its store on `home`, turns back: off its land, its pack feeds fewer turns
/// than the ride home takes. Once it rides home it keeps on until its pack is full.
pub(super) fn turn_back(w: &World, id: u32, home: usize, paths: &mut Paths) -> Option<String> {
    let u = &w.units[&id];
    if u.home == home {
        return None;
    }
    let pack = total(&u.store);
    let full = PLAN.packed * u.eats() * CARRY.warrior.pack;
    if u.dest() == Some(home) && pack + EPS < full {
        return Some("rides home to fill its pack".to_string());
    }
    let p = path_cached(w, paths, u.home, home)?;
    let left = turns(w, &p, u.home, 0.0, u.march());
    let own = civs::tile_civ(w, u.home) == Some(u.civ);
    (!own && pack + EPS < u.eats() * f64::from(left))
        .then(|| format!("its pack feeds {:.0} more turns and home is {left} away: it turns back", pack / u.eats()))
}

/// Turns' ride: the farthest a party goes, so that its full pack, deeper with animals, feeds it out and
/// home again; no more than `PLAN.march`.
pub(super) fn reach(u: &Unit) -> u32 {
    ((cap_of(u) / u.eats().max(EPS) / 2.0 + EPS) as u32).min(PLAN.march)
}

/// Why army `id` leaves its rivals alone: a party with fewer than `RIDERS.set` riders, to the nearest whole
/// one, so a party the last fight wore down still rides. It waits at its store, or wins clans no civ has.
pub(super) fn gathers(w: &World, id: u32) -> Option<String> {
    let u = &w.units[&id];
    let waits = rides(u) && u.people.round() + EPS < RIDERS.set;
    waits.then(|| format!("{:.0} of the {:.0} riders of a party: they wait at their store", u.people, RIDERS.set))
}
