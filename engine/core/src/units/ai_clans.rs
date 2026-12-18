//! Assigns reachable clan homes to armies, with first call on an army for threatened homes.

use std::collections::{BTreeMap, BTreeSet};

use super::ai::defence_at;
use super::fight::might;
use super::line::{ring, turns};
use super::paths::{path_cached, reaches, Paths};
use crate::data::{PLAN, TERRAIN};
use crate::events::EventKind;
use crate::land::steps;
use crate::World;
use crate::{civs, claim};

pub(super) struct ClanPlans {
    former: BTreeSet<u32>,
    assigned: BTreeSet<usize>,
}

pub(super) struct Goal {
    pub tile: usize,
    clan: u32,
    pub defend: bool,
    why: &'static str,
}

impl Goal {
    pub fn reason(&self, w: &World) -> String {
        format!("{} clan {} at {}", self.why, self.clan, w.at(self.tile))
    }
}

impl ClanPlans {
    pub fn new(w: &World, civ: u32) -> Self {
        let mut former = BTreeMap::new();
        for e in w.events.iter().rev().take_while(|e| w.turn.saturating_sub(e.turn) <= PLAN.clan_memory) {
            if e.kind == EventKind::ClanFreed {
                if let Some(id) = e.clan {
                    former.entry(id).or_insert(e.other);
                }
            }
        }
        Self {
            former: former.into_iter().filter_map(|(id, owner)| (owner == Some(civ)).then_some(id)).collect(),
            assigned: BTreeSet::new(),
        }
    }

    pub fn reserve(&mut self, tile: usize) {
        self.assigned.insert(tile);
    }

    pub fn choose(&self, w: &World, id: u32, store: usize, paths: &mut Paths, defence_only: bool) -> Option<Goal> {
        let u = &w.units[&id];
        let rivals: Vec<_> = w.units.values().filter(|r| r.civ != u.civ && r.camp().is_some()).collect();
        let strength = u.people * might(u).0;
        let mut choices = Vec::new();
        for k in w.clans.values() {
            let tile = k.home;
            let distance = steps(w, u.home, tile);
            let supply = steps(w, store, tile);
            if self.assigned.contains(&tile)
                || supply > PLAN.clan_range
                || distance > PLAN.clan_range
                || !TERRAIN[w.tiles[tile].terrain].land
            {
                continue;
            }
            let threat = rivals.iter().filter(|r| r.home == tile || r.dest() == Some(tile));
            let own = k.civ == Some(u.civ);
            let recover = k.civ.is_none() && k.freed.is_some() && self.former.contains(&k.id);
            let defend = recover || own;
            if (own && threat.clone().next().is_none()) || (defence_only && !defend) {
                continue;
            }
            let enemy = k.civ.is_some() && !own;
            if !w.config.fight && rivals.iter().any(|r| r.home == tile)
                || strength <= PLAN.edge * defence_at(w, u.civ, tile)
                || threat.clone().any(|r| strength <= PLAN.edge * r.people * might(r).1)
                || (enemy
                    && rivals.iter().any(|r| {
                        Some(r.civ) == k.civ
                            && steps(w, r.home, tile) <= PLAN.clan_answer
                            && strength <= PLAN.edge * r.people * might(r).1
                    }))
            {
                continue;
            }
            let why = if own {
                "intercepts a rival at"
            } else if recover {
                "wins back its freed"
            } else if k.freed == Some(u.civ) && tile == u.home {
                "holds one more turn to win freed"
            } else if enemy {
                "marches to free an exposed rival"
            } else {
                "marches to win"
            };
            let score = k.people / (1 + distance + supply + i32::from(enemy)) as f64;
            choices.push((tile == u.home && k.freed == Some(u.civ), score, Goal { tile, clan: k.id, defend, why }));
        }
        choices.sort_by(|(hold_a, a, x), (hold_b, b, y)| {
            hold_b.cmp(hold_a).then(y.defend.cmp(&x.defend)).then(b.total_cmp(a)).then(x.clan.cmp(&y.clan))
        });
        choices
            .into_iter()
            .take(PLAN.clan_paths)
            .filter_map(|(hold, _, goal)| {
                if !reaches(w, paths, u.home, goal.tile) {
                    return None;
                }
                let path = path_cached(w, paths, u.home, goal.tile)?;
                let march = turns(w, &path, u.home, 0.0);
                let rival_eta = rivals
                    .iter()
                    .filter(|r| r.home == goal.tile || r.dest() == Some(goal.tile))
                    .map(|r| path_cached(w, paths, r.home, goal.tile).map_or(u32::MAX, |p| turns(w, &p, r.home, 0.0)))
                    .min();
                if rival_eta.is_some_and(|eta| march > eta.saturating_add(u32::from(goal.defend))) {
                    return None;
                }
                let clan = &w.clans[&goal.clan];
                let occupation = u32::from(clan.civ.is_some_and(|owner| owner != u.civ));
                let supply = steps(w, store, goal.tile) as f64;
                let score = clan.people / (1.0 + (march + occupation) as f64 + supply);
                (u.people <= PLAN.party || !super::past_reach(w, id, goal.tile)).then_some((hold, score, goal))
            })
            .max_by(|(hold_a, a, x), (hold_b, b, y)| {
                hold_a.cmp(hold_b).then(x.defend.cmp(&y.defend)).then(a.total_cmp(b)).then(y.clan.cmp(&x.clan))
            })
            .map(|(_, _, goal)| goal)
    }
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
