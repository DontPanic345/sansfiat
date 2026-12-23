//! The planner's clans: which clan home an army wins and which of its own clans' homes it defends.
//! A clan is won by the sole civ with an army on its home at a turn end: an unaligned clan at the
//! first, a rival's at the second (freed at the first). An army of the civ standing on its own clan's
//! home blocks a rival's there, so defending is standing on the home.

use super::line::{path_between, turns};
use super::paths::within_march;
use super::EPS;
use crate::data::*;
use crate::land::steps;
use crate::world::World;
use std::collections::BTreeMap;

/// A home the planner sends army `id` to: the tile, the people there, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeGoal {
    pub home: usize,
    pub people: f64,
    pub defend: bool,
}

/// The strength rival armies (not `civ`'s) bring to `tile`, each defending.
fn guard(w: &World, civ: u32, tile: usize) -> f64 {
    w.units
        .values()
        .filter(|o| o.civ != civ && o.camp().is_some() && o.people > EPS && o.home == tile)
        .map(|o| o.people * super::fight::might(o).1)
        .sum()
}

/// Turns army `id` walks to `to`: 0 when it is there, `None` when it can't reach it.
fn walk(w: &World, from: usize, to: usize, march: f64) -> Option<u32> {
    if from == to {
        return Some(0);
    }
    let (p, _) = path_between(w, from, to)?;
    Some(turns(w, &p, from, 0.0, march))
}

/// The people at each clan home, by the clans' civ (`None` unaligned).
fn homes(w: &World) -> BTreeMap<usize, Vec<(Option<u32>, f64)>> {
    let mut h: BTreeMap<usize, Vec<(Option<u32>, f64)>> = BTreeMap::new();
    for k in w.clans.values() {
        h.entry(k.home).or_default().push((k.civ, k.people));
    }
    h
}

/// The home of `civ`'s clans army `id` defends: one a rival army stands on, is bound for, or is
/// within `HOMES.danger` steps of, that the army walks to in `PLAN.march` turns and, where a rival
/// already stands on it, outweighs. The most of its people at stake, then the nearest.
pub fn defend(w: &World, civ: u32, id: u32, strength: f64) -> Option<HomeGoal> {
    let (from, march) = w.units.get(&id).map(|u| (u.home, u.march()))?;
    let mut best: Option<(f64, u32, usize)> = None;
    let within = within_march(w, from, PLAN.march, march);
    for (home, clans) in homes(w) {
        let ours: f64 = clans.iter().filter(|c| c.0 == Some(civ)).map(|c| c.1).sum();
        if ours <= EPS || !within.contains_key(&home) {
            continue;
        }
        let near = w.units.values().any(|o| {
            o.civ != civ
                && o.camp().is_some()
                && o.people > EPS
                && (o.dest() == Some(home) || steps(w, o.home, home) <= HOMES.danger)
        });
        if !near {
            continue;
        }
        let on = guard(w, civ, home);
        if on > EPS && strength <= on {
            continue;
        }
        let Some(t) = walk(w, from, home, march).filter(|&t| t <= PLAN.march) else { continue };
        if best.is_none_or(|b| ours > b.0 + EPS || ((ours - b.0).abs() <= EPS && t < b.1)) {
            best = Some((ours, t, home));
        }
    }
    best.map(|(people, _, home)| HomeGoal { home, people, defend: true })
}

/// The clan home army `id` goes to win: a home with clans not `civ`'s, no more than `far`
/// turns' walk away, with no rival's clans on it where `free`, not a rival's capital, whose standing rivals it outweighs by
/// `PLAN.edge`. Scored by the people it brings over a turn, the people there over its walk and the
/// turn ends that win them (one for an unaligned clan, two for a rival's), a rival's people counting
/// `HOMES.rival` more for the Standing they cost the rival.
pub fn take(w: &World, civ: u32, id: u32, strength: f64, far: u32, free: bool) -> Option<HomeGoal> {
    let (from, march) = w.units.get(&id).map(|u| (u.home, u.march()))?;
    let mut best: Option<(f64, usize, f64)> = None;
    let within = within_march(w, from, far, march);
    for (home, clans) in homes(w) {
        let (mut value, mut people, mut ends) = (0.0, 0.0, 0u32);
        for &(c, n) in clans.iter().filter(|c| c.0 != Some(civ)) {
            people += n;
            if c.is_some() {
                value += n * HOMES.rival;
                ends = 2;
            } else {
                value += n;
                ends = ends.max(1);
            }
        }
        let capital = crate::civs::alive(w).any(|c| c.id != civ && c.capital == home);
        if people <= EPS
            || (free && ends == 2)
            || capital
            || !within.contains_key(&home)
            || !TERRAIN[w.tiles[home].terrain].land
        {
            continue;
        }
        // Another army of its own is on it already.
        if w.units.values().any(|o| {
            o.civ == civ
                && o.id != id
                && o.camp().is_some()
                && (o.dest() == Some(home) || (o.dest().is_none() && o.home == home))
        }) {
            continue;
        }
        let on = guard(w, civ, home);
        if on > EPS && strength <= PLAN.edge * on {
            continue;
        }
        let Some(t) = walk(w, from, home, march).filter(|&t| t <= far) else { continue };
        let score = value / f64::from(t + ends);
        if best.is_none_or(|b| score > b.0 + EPS) {
            best = Some((score, home, people));
        }
    }
    best.map(|(_, home, people)| HomeGoal { home, people, defend: false })
}
