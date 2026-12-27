//! An army's objectives are the living households at a home. Walking over their
//! ground, a claim and a zone do not win them. Reassess the homes every turn.

use std::collections::BTreeMap;

use super::super::fight;
use super::super::line::{march_costs, ring, turns};
use super::super::paths::{path_cached, Paths};
use super::super::{Unit, EPS};
use crate::civs;
use crate::data::*;
use crate::market::total;
use crate::world::World;

pub(super) struct Objective {
    pub tile: usize,
    pub reason: String,
}

#[derive(Default)]
struct Residents {
    free: f64,
    rival: f64,
    own: f64,
    ids: Vec<u32>,
}

/// An existing destination is a commitment, including a stationary army on the objective.
fn committed(w: &World, u: &Unit, tile: usize) -> bool {
    w.units.values().any(|o| o.id != u.id && o.civ == u.civ && o.camp().is_some() && o.dest().unwrap_or(o.home) == tile)
}

/// Marches use the same cost, banked labour and cheapest path as the camp. A halt takes an end,
/// too, but its arrival time is zero for comparing the two armies' approaches.
fn arrival(w: &World, paths: &mut Paths, u: &Unit, tile: usize, avoid: bool) -> Option<u32> {
    if tile == u.home {
        return Some(0);
    }
    let path = path_cached(w, paths, u.home, tile)?;
    // An enemy on the road stops the march. Only assess combat at the objective itself.
    if avoid
        && path
            .iter()
            .take(path.len().saturating_sub(1))
            .any(|&t| w.units.values().any(|o| o.civ != u.civ && o.camp().is_some() && o.home == t))
    {
        return None;
    }
    Some(turns(w, &path, u.home, if u.dest() == Some(tile) { u.banked } else { 0.0 }))
}

/// An army already there, or ordered there soon enough to interfere with the occupation.
fn approaching(w: &World, paths: &mut Paths, o: &Unit, tile: usize, within: u32) -> bool {
    o.home == tile || (o.dest() == Some(tile) && arrival(w, paths, o, tile, false).is_some_and(|n| n <= within))
}

/// An uncovered capital threatened by an actual march or an army within one end. Holding a
/// capital takes priority over the people at any other home.
pub(super) fn capital_guard(w: &World, u: &Unit, paths: &mut Paths) -> Option<Objective> {
    let tile = w.civs[&u.civ].capital;
    if committed(w, u, tile) {
        return None;
    }
    let foe = w.units.values().filter(|o| o.civ != u.civ && o.camp().is_some()).find(|o| {
        approaching(w, paths, o, tile, PLAN.march)
            || (o.dest().is_none()
                && u.people * fight::might(u).0 <= PLAN.edge * o.people * fight::might(o).1
                && crate::land::steps(w, o.home, tile) <= PLAN.home_warning
                && arrival(w, paths, o, tile, false).is_some_and(|n| n <= 1))
    })?;
    Some(Objective { tile, reason: format!("guards its capital against army {}", foe.id) })
}

/// Whether a packed march can finish its occupation. A supply line at the destination pays
/// for stationary ends; otherwise carry the food for them and a turn to leave.
fn supplied(pack: f64, walk: u32, ends: u32, fed: bool) -> bool {
    let need = if fed { walk } else { walk.max(1) + ends - 1 + 1 };
    pack + EPS >= f64::from(need)
}

/// Read each tile's people together. Defence of an imminently attacked home is urgent; beyond
/// that, compare people won per end, counting the extra end for a rival clan and the people
/// taken from its former civ. A sole army present can finish a release without a new move.
pub(super) fn choose(w: &World, u: &Unit, paths: &mut Paths) -> Option<Objective> {
    let mut homes: BTreeMap<usize, Residents> = BTreeMap::new();
    for k in w.clans.values().filter(|k| k.people > EPS) {
        let r = homes.entry(k.home).or_default();
        match k.civ {
            Some(c) if c == u.civ => r.own += k.people,
            Some(_) => r.rival += k.people,
            None => r.free += k.people,
        }
        r.ids.push(k.id);
    }
    let pack = total(&u.store) / (u.people * UNIT.food);
    let budget = (f64::from(PLAN.march) * UNIT.labour) + u.banked;
    let costs = march_costs(w, u.home, budget);
    let supply = ring(w, u.civ);
    let enemies: Vec<_> = w.units.values().filter(|o| o.civ != u.civ && o.camp().is_some()).collect();

    let mut best_defence = None;
    let mut candidates = Vec::new();
    for (tile, r) in homes {
        if !TERRAIN[w.tiles[tile].terrain].land || civs::alive(w).any(|c| c.capital == tile) || committed(w, u, tile) {
            continue;
        }
        let Some(cost) = costs.get(&tile) else { continue };
        let fed = supply.get(&tile).is_some_and(|&share| share < 1.0);
        let banked = if u.dest() == Some(tile) { u.banked } else { 0.0 };
        let estimate = ((cost - banked) / UNIT.labour - EPS).ceil().max(1.0);
        // A rival with orders to this home is a direct threat, independent of the claim.
        if r.own > EPS {
            for &o in &enemies {
                if !approaching(w, paths, o, tile, PLAN.home_warning as u32) {
                    continue;
                }
                let Some(walk) = arrival(w, paths, u, tile, true) else { continue };
                let enemy_walk = arrival(w, paths, o, tile, false).unwrap_or(0);
                let strength = u.people * fight::might(u).0;
                let theirs = o.people * fight::might(o).0;
                if walk.max(1) > enemy_walk.max(1) || strength < FIGHT.retreat * theirs || !supplied(pack, walk, 1, fed)
                {
                    continue;
                }
                let score = r.own / f64::from(walk.max(1));
                if best_defence.as_ref().is_none_or(|(v, _)| score > *v) {
                    best_defence = Some((
                        score,
                        Objective {
                            tile,
                            reason: format!(
                                "defends clans {:?} ({:.1} people) against army {} arriving in {} ends",
                                r.ids,
                                r.own,
                                o.id,
                                enemy_walk.max(1)
                            ),
                        },
                    ));
                }
            }
        }
        if r.free + r.rival <= EPS {
            continue;
        }
        let ends = if r.rival > EPS { 2 } else { 1 };
        let value = r.free + PLAN.rival_people * r.rival;
        if !supplied(pack, if tile == u.home { 0 } else { estimate as u32 }, ends, fed) {
            continue;
        }
        let score = value / (estimate + f64::from(ends - 1));
        let completing = tile == u.home && r.free > EPS;
        candidates.push((completing, score, tile, r, ends, fed, value));
    }
    if let Some((_, objective)) = best_defence {
        return Some(objective);
    }

    // Check prospects with actual walking time and opposition, in order of their optimistic
    // value per end. Once a confirmed score beats the remaining bounds, no longer search.
    candidates.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2)));
    let mut best = None;
    for (completing, upper, tile, r, ends, fed, value) in candidates {
        if best.as_ref().is_some_and(|(score, _)| *score >= upper) {
            break;
        }
        let Some(walk) = arrival(w, paths, u, tile, true) else { continue };
        let finish = walk.max(1) + ends - 1;
        if walk > PLAN.march || !supplied(pack, walk, ends, fed) {
            continue;
        }
        let opposition: f64 = enemies
            .iter()
            .filter(|o| approaching(w, paths, o, tile, finish) || o.held().contains(&tile))
            .map(|o| o.people * fight::might(o).1)
            .sum();
        if opposition > EPS && u.people * fight::might(u).0 <= PLAN.edge * opposition {
            continue;
        }
        let score = value / f64::from(finish);
        if best.as_ref().is_none_or(|(v, _)| score > *v) {
            let verb = if tile == u.home { "holds" } else { "marches to" };
            let objective = Objective {
                tile,
                reason: format!(
                    "{verb} clan homes {:?}: {:.1} free and {:.1} rival people, {} ends to win",
                    r.ids, r.free, r.rival, finish
                ),
            };
            if completing {
                return Some(objective);
            }
            best = Some((score, objective));
        }
    }
    best.map(|(_, objective)| objective)
}
