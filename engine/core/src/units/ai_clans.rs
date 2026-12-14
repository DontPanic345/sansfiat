//! The planner's clans: which clan an army goes to win or defend. A clan is won by an army standing
//! alone on its home at the end of a turn (`won.rs`), so the planner sends armies to homes: one per
//! clan, so several clans are won at once.

use super::line::turns;
use super::paths::{path_cached, Paths};
use super::{UnitKind, EPS};
use crate::data::*;
use crate::land::steps;
use crate::world::World;

/// A clan an army of the civ goes to, and why.
pub struct Goal {
    pub home: usize,
    pub note: String,
}

/// The strength of the armies standing on `tile`, each defending, other than `civ`'s.
fn held_by_rivals(w: &World, civ: u32, tile: usize) -> f64 {
    w.units
        .values()
        .filter(|o| o.civ != civ && o.kind() == UnitKind::Camp && o.people > EPS && o.home == tile)
        .map(|o| o.people * super::fight::might(o).1)
        .sum()
}

/// Whether a rival army stands on or marches to `tile`.
fn rival_at(w: &World, civ: u32, tile: usize) -> Option<u32> {
    w.units
        .values()
        .find(|o| {
            o.civ != civ && o.kind() == UnitKind::Camp && o.people > EPS && (o.home == tile || o.dest() == Some(tile))
        })
        .map(|o| o.civ)
}

/// The capital's guard: while a rival army stands or marches within `PLAN.keep` steps of the
/// capital, an army wins no clan unless another army of its civ stands on the capital; with none
/// there it goes to stand on it. `None` when no rival is near.
fn keeper(w: &World, civ: u32, id: u32) -> Option<Option<Goal>> {
    let cap = w.civs[&civ].capital;
    let near = w.units.values().find(|o| {
        o.civ != civ
            && o.kind() == UnitKind::Camp
            && o.people > EPS
            && w.civs.get(&o.civ).is_some_and(|r| r.capital != o.home)
            && (steps(w, o.home, cap) <= PLAN.keep || o.dest().is_some_and(|d| steps(w, d, cap) <= PLAN.keep))
    })?;
    let guarded = w
        .units
        .values()
        .any(|u| u.id != id && u.civ == civ && u.kind() == UnitKind::Camp && u.people > EPS && u.home == cap);
    let note = format!("keeps its capital: a rival army is at {}", w.at(near.home));
    Some((!guarded).then_some(Goal { home: cap, note }))
}

/// The clan army `id` of `civ` goes to, from where it stands, with its strength `strength`. Own
/// clans a rival army is on or marching to come first, the worth of the clan first; then clans not
/// its own, the best in people against turns (a rival's clan a turn dearer, and only when its owner's
/// armies are `PLAN.answer` steps off). Never a clan another army of its civ stands on or goes to,
/// a home it can't outweigh, or one `PLAN.clan_march` turns off.
pub fn goal(w: &World, civ: u32, id: u32, strength: f64, paths: &mut Paths) -> Option<Goal> {
    let from = w.units.get(&id)?.home;
    if let Some(keep) = keeper(w, civ, id) {
        return keep;
    }
    let taken = |tile: usize| {
        w.units.values().any(|o| {
            o.id != id && o.civ == civ && o.kind() == UnitKind::Camp && (o.home == tile || o.dest() == Some(tile))
        })
    };
    let mut best: Option<(f64, usize, String)> = None;
    let mut cands: Vec<&crate::Clan> =
        w.clans.values().filter(|k| k.civ != Some(civ) && !taken(k.home) || k.civ == Some(civ)).collect();
    cands.sort_by_key(|k| (steps(w, from, k.home), k.id));
    for k in cands.into_iter().take(PLAN.looks) {
        let own = k.civ == Some(civ);
        let foe = rival_at(w, civ, k.home);
        if own && (foe.is_none() || taken(k.home)) {
            continue;
        }
        if strength <= PLAN.edge * held_by_rivals(w, civ, k.home) {
            continue;
        }
        if let Some(r) = k.civ.filter(|&r| r != civ) {
            let answered = w.units.values().any(|o| {
                o.civ == r && o.kind() == UnitKind::Camp && o.people > EPS && steps(w, o.home, k.home) <= PLAN.answer
            });
            if answered {
                continue;
            }
        }
        let Some(p) = path_cached(w, paths, from, k.home).or_else(|| (from == k.home).then(Vec::new)) else {
            continue;
        };
        let t = turns(w, &p, from, 0.0);
        if t > PLAN.clan_march {
            continue;
        }
        let cost = f64::from(t) + 1.0 + f64::from(u8::from(k.civ.is_some_and(|c| c != civ)));
        let worth = (k.people + 1.0) / cost * if own { PLAN.defend } else { 1.0 };
        let name = match (own, k.civ) {
            (true, _) => format!("defends clan {} at {}: a rival army is on it", k.id, w.at(k.home)),
            (false, Some(r)) => {
                let who = w.civs.get(&r).map_or_else(|| "a rival".to_string(), |c| c.name.clone());
                format!(
                    "goes to free clan {} of {who} at {}: {} turns off, no army of theirs near",
                    k.id,
                    w.at(k.home),
                    t
                )
            }
            (false, None) => {
                format!("goes to win clan {} at {}: {:.0} people, {} turns off", k.id, w.at(k.home), k.people, t)
            }
        };
        if best.as_ref().is_none_or(|b| (worth, std::cmp::Reverse(k.home)) > (b.0, std::cmp::Reverse(b.1))) {
            best = Some((worth, k.home, name));
        }
    }
    best.map(|(_, home, note)| Goal { home, note })
}

/// Whether `civ` has a clan to send one more army to, from its capital: a goal no army of its civ
/// stands on or goes to.
pub fn unserved(w: &World, civ: u32, paths: &mut Paths) -> bool {
    let c = &w.civs[&civ];
    let armies = w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > EPS).count();
    if armies >= PLAN.armies {
        return false;
    }
    let taken = |tile: usize| {
        w.units
            .values()
            .any(|o| o.civ == civ && o.kind() == UnitKind::Camp && (o.home == tile || o.dest() == Some(tile)))
    };
    let mut near: Vec<&crate::Clan> = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ) && !taken(k.home) && held_by_rivals(w, civ, k.home) <= EPS)
        .collect();
    near.sort_by_key(|k| (steps(w, c.capital, k.home), k.id));
    near.into_iter().take(PLAN.looks).any(|k| {
        k.civ.is_none_or(|r| {
            !w.units
                .values()
                .any(|o| o.civ == r && o.kind() == UnitKind::Camp && steps(w, o.home, k.home) <= PLAN.answer)
        }) && path_cached(w, paths, c.capital, k.home).is_some_and(|p| turns(w, &p, c.capital, 0.0) <= PLAN.clan_march)
    })
}
