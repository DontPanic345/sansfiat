//! The planner's clans: which clans an army of a civ goes to win or defend, by the rule that an army
//! standing alone on a clan's home wins it (`won.rs`). Each turn `aims` lists the clans worth the
//! walk, a clan of its own a rival's army is on or marching to first, then the rest by people against
//! distance, and gives each to the nearest army that can take it. A target no army has is `spare`:
//! `raise_for` raises a party for it. `ai.rs` calls both.

use std::collections::BTreeMap;

use super::ai::defence_at;
use super::line::turns;
use super::paths::{path_cached, Paths};
use super::{camp, pack_cap, UnitKind, EPS};
use crate::civs;
use crate::claim;
use crate::data::*;
use crate::land::{neighbours, steps};
use crate::orders::Order;
use crate::settle;
use crate::world::World;

/// A clan an army goes to win or defend.
#[derive(Clone, Debug)]
pub(super) struct Target {
    pub clan: u32,
    pub home: usize,
    pub people: f64,
    /// A clan of the civ's own a rival's army is on or marching to.
    pub defend: bool,
    /// The rival the clan belongs to, to be freed.
    pub rival: Option<u32>,
    /// Its worth: its people, weighted by what taking or defending it is worth.
    pub worth: f64,
    /// Steps from the nearest store of the civ.
    pub from_store: i32,
}

/// An army's aim: the target, and the army's reason.
#[derive(Clone, Debug)]
pub(super) struct Aim {
    pub target: Target,
    pub why: String,
}

/// The turn's aims: army to aim, and the targets no army has, best first.
pub(super) struct Aims {
    pub by_army: BTreeMap<u32, Aim>,
    pub spare: Vec<Target>,
}

/// The clans `civ` would win or defend, with their worth.
fn targets(w: &World, civ: u32) -> Vec<Target> {
    let stores = settle::roots(w, civ);
    let rivals: Vec<&super::Unit> =
        w.units.values().filter(|u| u.civ != civ && u.camp().is_some() && u.people > EPS).collect();
    let mut out = Vec::new();
    for k in w.clans.values() {
        if k.civ == Some(civ) {
            let threat = rivals.iter().any(|o| o.home == k.home || o.dest() == Some(k.home));
            if threat {
                out.push(Target {
                    clan: k.id,
                    home: k.home,
                    people: k.people,
                    defend: true,
                    rival: None,
                    worth: k.people * PLAN.defend,
                    from_store: 0,
                });
            }
            continue;
        }
        // A rival's army on the home, or marching to it, is a fight the walk doesn't win.
        if rivals.iter().any(|o| o.home == k.home || o.dest() == Some(k.home)) {
            continue;
        }
        let rival = k.civ;
        if let Some(o) = rival {
            // The owner's army near enough answers within the two turns.
            let answered = rivals.iter().any(|a| a.civ == o && steps(w, a.home, k.home) <= PLAN.answer);
            if answered {
                continue;
            }
        }
        let from_store = stores.iter().map(|&s| steps(w, s, k.home)).min().unwrap_or(i32::MAX);
        if from_store > PLAN.range {
            continue;
        }
        let weight = if rival.is_some() { PLAN.swing } else { 1.0 };
        out.push(Target {
            clan: k.id,
            home: k.home,
            people: k.people,
            defend: false,
            rival,
            worth: k.people * weight,
            from_store,
        });
    }
    out
}

/// `civ`'s aims for this turn.
pub(super) fn aims(w: &World, civ: u32, paths: &mut Paths) -> Aims {
    let list = targets(w, civ);
    let mut pairs: Vec<(f64, usize, u32)> = Vec::new();
    // Its first army keeps the capital and the land, and answers a rival's army; the parties take clans.
    let keeper = camp(w, civ).map(|u| u.id);
    for u in w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > EPS) {
        let at = u.dest().unwrap_or(u.home);
        for (i, t) in list.iter().enumerate() {
            if !t.defend && (u.people > PLAN.party + EPS || Some(u.id) == keeper) {
                continue;
            }
            if t.defend {
                // It answers a rival it outweighs, standing on the home before the rival wins it.
                let theirs = defence_at(w, civ, t.home).max(rival_march(w, civ, t.home));
                if u.people * super::fight::might(u).0 <= PLAN.edge * theirs {
                    continue;
                }
            }
            let d = steps(w, at, t.home);
            if d > PLAN.range {
                continue;
            }
            // The army already there or on its way has the clan before a nearer one.
            pairs.push((t.worth / (1.0 + d as f64 + t.from_store as f64), i, u.id));
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut by_army = BTreeMap::new();
    let mut taken = vec![false; list.len()];
    for (_, i, id) in pairs {
        if taken[i] || by_army.contains_key(&id) {
            continue;
        }
        let from = w.units[&id].home;
        // A party's pack carries it a few turns off a store: the walk from the army and from a store.
        let stores = settle::roots(w, civ);
        if !walks(w, paths, from, list[i].home)
            || !stores.iter().any(|&s| steps(w, s, list[i].home) <= PLAN.range && walks(w, paths, s, list[i].home))
        {
            continue;
        }
        taken[i] = true;
        by_army.insert(id, Aim { why: why(w, &list[i]), target: list[i].clone() });
    }
    let mut spare: Vec<Target> = list.into_iter().zip(taken).filter(|(t, d)| !d && !t.defend).map(|(t, _)| t).collect();
    spare.sort_by(|a, b| {
        let key = |t: &Target| t.worth / (1.0 + t.from_store as f64);
        key(b).total_cmp(&key(a)).then(a.clan.cmp(&b.clan))
    });
    Aims { by_army, spare }
}

/// Whether a party can walk from `from` to `to` within `PLAN.trip` turns, on its pack.
fn walks(w: &World, paths: &mut Paths, from: usize, to: usize) -> bool {
    from == to || path_cached(w, paths, from, to).is_some_and(|p| turns(w, &p, from, 0.0) <= PLAN.trip)
}

/// The strength of the rival armies marching to `tile`.
fn rival_march(w: &World, civ: u32, tile: usize) -> f64 {
    w.units
        .values()
        .filter(|o| o.civ != civ && o.camp().is_some() && o.dest() == Some(tile))
        .map(|o| o.people * super::fight::might(o).1)
        .sum()
}

fn why(w: &World, t: &Target) -> String {
    let at = w.at(t.home);
    if t.defend {
        return format!("goes to defend clan {} at {at}: a rival's army is on or marching to its home", t.clan);
    }
    match t.rival {
        Some(o) => format!(
            "goes to free {}'s clan {} of {:.1} at {at}: no army of theirs is near, and it is won the turn after",
            super::name_of(w, o),
            t.clan,
            t.people
        ),
        None => format!(
            "goes to win clan {} of {:.1} at {at}: unaligned, {} steps from its stores",
            t.clan, t.people, t.from_store
        ),
    }
}

/// The civ's parties out for clans.
pub(super) fn out_for_clans(aims: &Aims) -> usize {
    aims.by_army.len()
}

/// Raises one warrior for the best spare target, at the store nearest it that can feed one more, when
/// the civ has fewer than `PLAN.parties` out. True when it raised.
pub(super) fn raise_for(w: &mut World, civ: u32, aims: &Aims, paths: &mut Paths, give: super::Give) -> bool {
    if aims.spare.is_empty() || out_for_clans(aims) >= PLAN.parties {
        return false;
    }
    // With a rival's army on or beside its land it keeps its people for its first army.
    let claim = &w.civs[&civ].claim;
    let beset = w.units.values().any(|o| {
        o.civ != civ
            && o.camp().is_some()
            && o.people > EPS
            && (claim.binary_search(&o.home).is_ok()
                || crate::land::neighbours(w, o.home).any(|n| claim.binary_search(&n).is_ok()))
    });
    // Its first army is raised first: parties wait until it is a party's size.
    let first = camp(w, civ).map_or(0.0, |u| u.people);
    if beset || first + EPS < PLAN.party {
        return false;
    }
    // The cap on its armed people: the same share of its people as the army's.
    let people: f64 = w.clans.values().filter(|k| k.civ == Some(civ)).map(|k| k.people).sum();
    let armed = super::ai::armed(w, civ);
    if armed + 1.0 > PLAN.army * (people + armed) + EPS {
        return false;
    }
    let capital = w.civs[&civ].capital;
    let roots = settle::roots(w, civ);
    // The best spare target with a store that can feed a warrior and send it there.
    let store = aims.spare.iter().find_map(|t| {
        roots
            .iter()
            .copied()
            .filter(|&s| steps(w, s, t.home) <= PLAN.range && walks(w, paths, s, t.home))
            .filter(|&s| super::ai::feeds_one_more(w, civ, pack_cap(1.0), s))
            .min_by_key(|&s| (steps(w, s, t.home), s))
    });
    let Some(store) = store else { return false };
    let at = (store != capital).then_some(store);
    let order = Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at };
    give(w, civ, super::Decision::Order(order)).is_ok()
}

/// The armies of `civ` with no aim, past its first, that no spare target wants: they are disbanded.
pub(super) fn surplus(w: &World, civ: u32, aims: &Aims) -> Vec<u32> {
    if !aims.spare.is_empty() {
        return Vec::new();
    }
    let first = camp(w, civ).map(|u| u.id);
    w.units
        .values()
        .filter(|u| u.civ == civ && u.camp().is_some() && Some(u.id) != first && !aims.by_army.contains_key(&u.id))
        .filter(|u| u.people <= PLAN.party + EPS)
        .map(|u| u.id)
        .collect()
}

/// The claim the planner wants for `civ` this turn, from the one it has. It leaves the tiles a rival
/// army holds or stands on (with `Config.fight` on). Its armies hold its land, `PLAN.hold` tiles a
/// person: while they are enough for a wider claim it widens by `PLAN.widen` tiles: the land next
/// to the claim, nobody's, nearest a clan's home it doesn't yet claim. Sorted, with the capital,
/// connected to it.
pub fn claim_plan(w: &World, civ: u32) -> Vec<usize> {
    let c = &w.civs[&civ];
    let rival: Vec<usize> = w
        .units
        .values()
        .filter(|u| w.config.fight && u.civ != civ && u.camp().is_some())
        .flat_map(|u| u.held().iter().copied().chain(std::iter::once(u.home)))
        .collect();
    let mut tiles: Vec<usize> = c.claim.iter().copied().filter(|t| !rival.contains(t)).collect();
    if w.config.army && super::ai::armed(w, civ) * PLAN.hold + EPS >= (tiles.len() + PLAN.widen) as f64 {
        // The clans' homes the claim doesn't cover, whoever's they are.
        let homes: Vec<usize> = w.clans.values().map(|k| k.home).filter(|h| tiles.binary_search(h).is_err()).collect();
        let near = |t: usize| homes.iter().map(|&h| steps(w, t, h)).min();
        let mut edge: Vec<(i32, i32, usize)> = tiles
            .iter()
            .flat_map(|&t| neighbours(w, t))
            .filter(|&t| {
                tiles.binary_search(&t).is_err()
                    && TERRAIN[w.tiles[t].terrain].land
                    && !rival.contains(&t)
                    && civs::tile_civ(w, t).is_none()
            })
            .filter_map(|t| near(t).filter(|&d| d <= PLAN.widen_reach).map(|d| (d, steps(w, c.capital, t), t)))
            .collect();
        edge.sort_unstable();
        edge.dedup();
        tiles.extend(edge.into_iter().take(PLAN.widen).map(|(_, _, t)| t));
    }
    tiles.sort_unstable();
    tiles.dedup();
    claim::connected_part(w, civ, &tiles)
}
