//! The planner's clans: which homes an army wins and which it defends. A clan changes hands when one
//! civ's army stands alone on its home (`allegiance.rs`): an unaligned clan joins at the end of the
//! turn, a rival's is freed and joins the next end the army still stands there. So an army weighs each
//! home by the people it would gain or keep over the turns the walk and the stay take, and picks the
//! best, by the player's own `Move` order.

use super::{defence_at, Decision, Give};
use crate::actors::{Actor, Carrier};
use crate::civs;
use crate::claim;
use crate::clans::Clan;
use crate::data::*;
use crate::land::steps;
use crate::orders::Order;
use crate::units::line::{ring, turns};
use crate::units::paths::{path_cached, reaches, Paths};
use crate::units::{fight, Unit, EPS};
use crate::world::World;

/// A home the army may walk to: what it brings, in people and in turns.
struct Home {
    tile: usize,
    people: f64,
    /// Turns to walk there and to stay until the last clan there is won (or, to defend, one).
    cost: u32,
    defend: bool,
}

/// What army `id` does about clans this turn, if anything: `true` when it has spoken for the army
/// (an order given, or a stay that no later rule may undo).
pub(super) fn direct(w: &mut World, civ: u32, id: u32, packed: bool, paths: &mut Paths, give: Give) -> bool {
    let Some(u) = w.units.get(&id) else { return false };
    let (here, dest, people) = (u.home, u.dest(), u.people);
    let strength = people * fight::might(u).0;
    let capital = w.civs[&civ].capital;
    // It holds through the last end: on a home with a clan not its civ's, alone or outweighing who
    // stands there.
    let unwon = w.clans.values().filter(|k| k.home == here && k.civ != Some(civ) && k.people > EPS).count();
    if dest.is_none() && unwon > 0 && strength > PLAN.edge * defence_at(w, civ, here) {
        w.note(id, format!("holds {}: {unwon} clan(s) there are still to be won", w.at(here)));
        return true;
    }
    let homes = candidates(w, civ, id, strength, paths);
    let mut best: Option<(f64, &Home)> = None;
    for h in &homes {
        let mut rate = h.people / h.cost.max(1) as f64;
        if dest == Some(h.tile) || (dest.is_none() && here == h.tile) {
            rate *= CLAN_PLAN.stick;
        }
        if rate + EPS >= CLAN_PLAN.worth && best.is_none_or(|b| rate > b.0 + EPS) {
            best = Some((rate, h));
        }
    }
    let Some((_, h)) = best else { return false };
    if dest == Some(h.tile) || (dest.is_none() && here == h.tile) {
        return true;
    }
    // An army sets out with its pack full: on its own land it waits for it.
    if !packed && dest.is_none() && !h.defend && civs::tile_civ(w, here) == Some(civ) && here != capital {
        return false;
    }
    let why = if h.defend {
        format!("marches to {} to stand on its clans before a rival army", w.at(h.tile))
    } else {
        format!("marches to {} to win {:.1} people in {} turns", w.at(h.tile), h.people, h.cost)
    };
    w.note(id, why);
    let _ = give(w, civ, Decision::Order(Order::Move { unit: id, to: h.tile }));
    true
}

/// The homes army `id` could win or defend now, each with its worth.
fn candidates(w: &World, civ: u32, id: u32, strength: f64, paths: &mut Paths) -> Vec<Home> {
    let from = w.units[&id].home;
    let capital = w.civs[&civ].capital;
    let ring = ring(w, civ);
    let rivals: Vec<&Unit> =
        w.units.values().filter(|o| o.civ != civ && o.camp().is_some() && o.people > EPS).collect();
    let others: Vec<&Unit> = w.units.values().filter(|o| o.civ == civ && o.id != id && o.camp().is_some()).collect();
    // The capital under a rival's march, with no other army of the civ standing on it: this army stays.
    let uncovered = rivals.iter().any(|o| o.dest() == Some(capital) || o.home == capital)
        && !others.iter().any(|o| o.home == capital && o.dest().is_none());
    if uncovered {
        return Vec::new();
    }
    let mut tiles: Vec<usize> = w.clans.values().filter(|k| k.people > EPS).map(|k| k.home).collect();
    tiles.sort_unstable();
    tiles.dedup();
    let mut out = Vec::new();
    for t in tiles {
        if civs::alive(w).any(|o| o.capital == t)
            || others.iter().any(|o| o.dest() == Some(t) || (o.home == t && o.dest().is_none()))
        {
            continue;
        }
        let clans: Vec<&Clan> = w.clans.values().filter(|k| k.home == t && k.people > EPS).collect();
        let theirs: f64 = clans.iter().filter(|k| k.civ != Some(civ)).map(|k| k.people).sum();
        let own: f64 = clans.iter().filter(|k| k.civ == Some(civ)).map(|k| k.people).sum();
        let way = if t == from {
            Some(Vec::new())
        } else if reaches(w, paths, from, t) {
            path_cached(w, paths, from, t)
        } else {
            None
        };
        let Some(way) = way else { continue };
        let walk = turns(w, &way, from, 0.0);
        let held = defence_at(w, civ, t);
        // The rivals that stand there or march there, and those that can come while this army walks
        // and stays and that it does not outweigh.
        let mut first = u32::MAX;
        let mut opposed = false;
        for o in &rivals {
            let aims = o.home == t || o.dest() == Some(t);
            if !aims && steps(w, o.home, t) > PLAN.march as i32 {
                continue;
            }
            let Some(q) = (o.home == t).then(Vec::new).or_else(|| path_cached(w, paths, o.home, t)) else { continue };
            let theirs_in = turns(w, &q, o.home, 0.0);
            if aims {
                first = first.min(theirs_in);
            }
            if o.home != t && strength <= PLAN.edge * o.people * fight::might(o).1 && theirs_in <= walk + 1 {
                opposed = true;
            }
        }
        if own > EPS && theirs <= EPS {
            // Defend: a rival is on it or marching to it, and this army is there first or outweighs it.
            if first == u32::MAX || (walk > first && first > 0) || (first == 0 && strength <= PLAN.edge * held) {
                continue;
            }
            out.push(Home { tile: t, people: own, cost: walk + 1, defend: true });
            continue;
        }
        if theirs <= EPS || opposed || (held > EPS && strength <= PLAN.edge * held) {
            continue;
        }
        let rival_owned = clans.iter().any(|k| k.civ.is_some_and(|c| c != civ));
        // A rival's clan is freed at the first end and won at the second.
        let ends = if rival_owned { 2 } else { 1 };
        // Past its line's reach it lives on its pack: out, the stay and back.
        let fed = ring.get(&t).is_some_and(|&share| share <= PLAN.reach)
            || f64::from(2 * walk + ends) <= Actor::carry(Carrier::Warrior).pack;
        if t != from && (walk > PLAN.march || !fed) {
            continue;
        }
        out.push(Home { tile: t, people: theirs, cost: walk + ends, defend: false });
    }
    out
}

/// The rival land army `id` would take: a tile of a rival's land, not a capital and not the
/// tile it stands on, whose defenders it outweighs by `PLAN.edge`; inside `civ`'s ring where its
/// line takes no more than `PLAN.reach` of its days, or anywhere it can walk when it is a `party`,
/// small enough to live off the land. The nearest, a rival clan's home counting two steps nearer
/// than its ground and that two nearer than bare land.
pub(super) fn raid(w: &World, civ: u32, id: u32, strength: f64, party: bool, paths: &mut Paths) -> Option<usize> {
    let from = w.units[&id].home;
    let grounds: Vec<(usize, bool)> = w
        .clans
        .values()
        .filter(|k| k.civ.is_some_and(|c| c != civ))
        .flat_map(|k| k.territory.iter().map(move |&t| (t, t == k.home)))
        .collect();
    let ring = ring(w, civ);
    let mut tiles: Vec<(i32, usize)> = civs::alive(w)
        .filter(|o| o.id != civ)
        .flat_map(|o| claim::held(w, o.id).into_iter().filter(move |&t| t != o.capital))
        .filter(|&t| t != from && TERRAIN[w.tiles[t].terrain].land && w.tiles[t].fallow == 0)
        .filter(|&t| civs::tile_civ(w, t).is_some_and(|c| c != civ))
        .filter(|t| party || ring.get(t).is_some_and(|&share| share <= PLAN.reach))
        .map(|t| {
            let kind = match (grounds.iter().any(|&(g, home)| g == t && home), grounds.iter().any(|&(g, _)| g == t)) {
                (true, _) => 0,
                (false, true) => 2,
                _ => 4,
            };
            (steps(w, from, t) + kind, t)
        })
        .collect();
    tiles.sort_unstable();
    tiles
        .into_iter()
        .take(PLAN.looks)
        .find(|&(_, t)| strength > PLAN.edge * defence_at(w, civ, t) && reaches(w, paths, from, t))
        .map(|(_, t)| t)
}
