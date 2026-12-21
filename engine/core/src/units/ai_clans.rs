//! Choose clan homes an army can arrive at in time and hold long enough to win.

use super::ai::{march, Give};
use super::line::{ring, turns};
use super::paths::{path_cached, reaches, Paths};
use super::{fight, Unit, EPS};
use crate::data::*;
use crate::events::EventKind;
use crate::land::{passable, steps};
use crate::market::total;
use crate::settle;
use crate::world::World;
use crate::{civs, claim};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Aim {
    Win,
    Free,
    Finish,
    Recover,
    Retake,
    Defend,
}

impl Aim {
    fn two_turns(self) -> bool {
        matches!(self, Self::Free | Self::Retake)
    }
}

struct Target {
    clan: u32,
    tile: usize,
    people: f64,
    aim: Aim,
    store_steps: i32,
}

pub(super) struct Clans {
    targets: Vec<Target>,
    capitals: Vec<usize>,
    reserved: BTreeSet<usize>,
}

impl Clans {
    pub(super) fn new(w: &World, civ: u32) -> Self {
        let stores = settle::roots(w, civ);
        let capitals: Vec<_> = crate::civs::alive(w).filter(|c| c.id != civ).map(|c| c.capital).collect();
        let lost: BTreeSet<_> = w
            .events
            .iter()
            .rev()
            .take_while(|e| w.turn <= e.turn + PLAN.answer)
            .filter(|e| e.kind == EventKind::ClanFreed && e.other == Some(civ))
            .filter_map(|e| e.clan)
            .collect();
        let targets = w
            .clans
            .values()
            .filter(|k| k.people > EPS && TERRAIN[w.tiles[k.home].terrain].land && passable(w, k.home))
            .filter_map(|k| {
                let store_steps = stores.iter().map(|&s| steps(w, s, k.home)).min()?;
                if store_steps > PLAN.clan_range || capitals.contains(&k.home) {
                    return None;
                }
                let aim = match k.civ {
                    Some(owner) if owner == civ => {
                        w.units.values().any(|o| threatening(o, civ, k.home)).then_some(Aim::Defend)?
                    }
                    Some(_) if lost.contains(&k.id) => Aim::Retake,
                    Some(_) => Aim::Free,
                    None if k.freed == Some(civ) => Aim::Finish,
                    None if k.freed.is_some() && lost.contains(&k.id) => Aim::Recover,
                    None => Aim::Win,
                };
                Some(Target { clan: k.id, tile: k.home, people: k.people, aim, store_steps })
            })
            .collect();
        Self { targets, reserved: BTreeSet::new(), capitals }
    }

    /// Nearby unassigned prospects justify another camp when the existing camps have work.
    pub(super) fn work_near(&self, w: &World, civ: u32, store: usize, armies: usize) -> bool {
        self.targets
            .iter()
            .filter(|t| t.aim != Aim::Defend && steps(w, store, t.tile) <= PLAN.clan_range)
            .filter(|t| !w.units.values().any(|u| assigned(u, civ, t.tile)))
            .take(armies)
            .count()
            >= armies
    }

    pub(super) fn forage_reason(&self, w: &World, here: usize, dest: Option<usize>) -> String {
        let objective = self.targets.iter().find(|t| Some(t.tile) == dest);
        match objective {
            Some(t) => format!("forages at {} before continuing to clan {}", w.at(here), t.clan),
            None => format!("its pack is low: it forages at {} before leaving again", w.at(here)),
        }
    }

    /// First protect a clan we can save, or finish one already freed. Among the other homes,
    /// price people against march time, an extra turn on a rival clan, and distance from supply.
    pub(super) fn direct(&mut self, w: &mut World, id: u32, paths: &mut Paths, give: Give, defend: bool) -> bool {
        let u = &w.units[&id];
        let civ = u.civ;
        let rivals: Vec<_> =
            w.units.values().filter(|o| o.civ != civ && o.camp().is_some() && o.people > EPS).collect();
        let mut short: Vec<_> = self
            .targets
            .iter()
            .filter(|t| (t.aim >= Aim::Recover) == defend && !self.reserved.contains(&t.tile))
            .filter(|t| !w.units.values().any(|o| o.id != id && assigned(o, civ, t.tile)))
            .filter_map(|t| {
                let distance = steps(w, u.home, t.tile);
                if distance > PLAN.clan_range || !reaches(w, paths, u.home, t.tile) {
                    return None;
                }
                let value = value(t, distance as f64 / UNIT.labour, u.dest() == Some(t.tile));
                Some((t, value))
            })
            .collect();
        short.sort_unstable_by(|(a, av), (b, bv)| rank(a, *av, b, *bv));
        let best = short
            .into_iter()
            .take(PLAN.clan_looks)
            .filter_map(|(t, _)| {
                let path = path_cached(w, paths, u.home, t.tile)?;
                if path.iter().any(|tile| self.capitals.contains(tile)) {
                    return None;
                }
                // A sideways march loses the work banked towards the existing destination.
                let committed = u.dest() == Some(t.tile);
                let eta = turns(w, &path, u.home, if committed { u.banked } else { 0.0 }).max(1);
                if !Self::feasible(w, paths, u, &rivals, t, &path, eta) {
                    return None;
                }
                Some((t, eta, value(t, f64::from(eta), committed)))
            })
            .min_by(|(a, _, av), (b, _, bv)| rank(a, *av, b, *bv));
        let Some((t, eta, _)) = best else { return false };
        let why = match t.aim {
            Aim::Defend => format!("defends clan {}: it can reach its home before the rival wins it", t.clan),
            Aim::Recover => format!("returns to clan {}: a rival freed it and its home can be taken back", t.clan),
            Aim::Retake => format!("marches to take back clan {}: a rival won it and its home can be held", t.clan),
            Aim::Finish => format!("secures clan {}: one turn alone on its home wins it", t.clan),
            Aim::Free => format!("marches to free clan {}: its home can be held for both turns", t.clan),
            Aim::Win => format!("marches to win clan {}: {:.1} people, {eta} turns away", t.clan, t.people),
        };
        self.reserved.insert(t.tile);
        march(w, civ, id, give, t.tile, why);
        true
    }

    fn feasible(
        w: &World,
        paths: &mut Paths,
        u: &Unit,
        rivals: &[&Unit],
        t: &Target,
        path: &[usize],
        eta: u32,
    ) -> bool {
        let theirs = if t.aim >= Aim::Recover && t.aim != Aim::Defend {
            rivals
                .iter()
                .filter(|o| (o.home == t.tile || o.held().contains(&t.tile)) && o.dest().is_none_or(|d| d == t.tile))
                .map(|o| o.people * fight::might(o).1)
                .sum()
        } else {
            defence_at(w, u.civ, t.tile)
        };
        let ours = u.people * fight::might(u).0;
        if path.iter().any(|&tile| tile != t.tile && rivals.iter().any(|o| o.home == tile)) {
            return false;
        }
        if t.aim < Aim::Recover && t.aim != Aim::Finish {
            // A party may forage when it arrives. A larger army must stay within a feeding line.
            let away = eta + u32::from(t.aim.two_turns());
            if away > PLAN.march && u.people > PLAN.party + EPS
                || (u.people > PLAN.party + EPS && super::past_reach(w, u.id, t.tile))
            {
                return false;
            }
        }
        if t.aim == Aim::Finish && u.home == t.tile && theirs <= EPS {
            return true;
        }
        if t.aim == Aim::Defend {
            let mut arrival = u32::MAX;
            let mut threat = 0.0;
            for o in rivals.iter().copied().filter(|o| threatening(o, u.civ, t.tile)) {
                if let Some(when) = arrival_at(w, paths, o, t.tile) {
                    arrival = arrival.min(when);
                    threat += o.people * fight::might(o).0;
                }
            }
            return arrival != u32::MAX
                && eta <= arrival.saturating_add(1)
                && ours >= PLAN.intercept * threat.max(theirs);
        }
        if theirs > EPS {
            // An almost evenly matched relief force can still contest a freed clan this turn.
            if t.aim == Aim::Recover && eta == 1 && ours >= PLAN.intercept * theirs {
                return true;
            }
            if ours <= PLAN.edge * theirs {
                return false;
            }
        }
        let owner = w.clans[&t.clan].civ;
        for o in rivals {
            let committed = o.dest() == Some(t.tile);
            let can_answer = t.aim.two_turns()
                && owner == Some(o.civ)
                && ours <= PLAN.edge * o.people * fight::might(o).1
                && steps(w, o.home, t.tile) <= steps(w, u.home, t.tile) + UNIT.post as i32;
            if (committed || can_answer)
                && arrival_at(w, paths, o, t.tile).is_some_and(|when| {
                    when <= eta + u32::from(t.aim.two_turns()) && ours <= PLAN.edge * o.people * fight::might(o).1
                })
            {
                return false;
            }
        }
        // With a nearly empty pack, take a nearby home only if its line or ground can feed us.
        total(&u.store) + EPS >= UNIT.food * u.people * f64::from(eta.min(PLAN.march))
            || !super::past_reach(w, u.id, t.tile)
            || (u.people <= PLAN.party + EPS && w.tiles[t.tile].fallow == 0 && eta <= PLAN.march)
    }
}

fn assigned(u: &Unit, civ: u32, tile: usize) -> bool {
    u.civ == civ && u.camp().is_some() && (u.dest() == Some(tile) || (u.dest().is_none() && u.home == tile))
}

fn threatening(u: &Unit, civ: u32, tile: usize) -> bool {
    u.civ != civ && u.camp().is_some() && (u.home == tile || u.dest() == Some(tile))
}

fn arrival_at(w: &World, paths: &mut Paths, u: &Unit, tile: usize) -> Option<u32> {
    let path = path_cached(w, paths, u.home, tile)?;
    Some(turns(w, &path, u.home, if u.dest() == Some(tile) { u.banked } else { 0.0 }).max(1))
}

fn value(t: &Target, eta: f64, committed: bool) -> f64 {
    let extra = f64::from(t.aim.two_turns());
    let gain = if t.aim.two_turns() { PLAN.rival_clan } else { 1.0 };
    let march = if committed { eta * PLAN.committed } else { eta };
    t.people * gain / (1.0 + march + extra + PLAN.supply_cost * f64::from(t.store_steps))
}

fn rank(a: &Target, av: f64, b: &Target, bv: f64) -> std::cmp::Ordering {
    let priority = |t: &Target| t.aim >= Aim::Finish;
    priority(b).cmp(&priority(a)).then(bv.total_cmp(&av)).then(a.tile.cmp(&b.tile)).then(a.clan.cmp(&b.clan))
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

/// The tile where army `id` would stand across rival army `foe`'s line: the first tile of that line
/// past the rival's own that is no capital and not the rival's land, that it can walk to without
/// passing that army, where nobody of a rival's stands, and where its own line would carry its
/// food. `None` when the rival has no line or no such tile.
pub(super) fn across(w: &World, civ: u32, id: u32, foe: u32, paths: &mut Paths) -> Option<usize> {
    let o = w.units.get(&foe)?;
    let line = &o.actor.routes.first()?.path;
    let from = w.units[&id].home;
    line.iter().copied().find(|&t| {
        t != o.home
            && !civs::alive(w).any(|c| c.capital == t)
            && TERRAIN[w.tiles[t].terrain].land
            && civs::tile_civ(w, t) != Some(o.civ)
            && !super::past_reach(w, id, t)
            && (t == from || path_cached(w, paths, from, t).is_some_and(|p| !p.contains(&o.home)))
            && defence_at(w, civ, t) <= EPS
    })
}

/// The strength an army of `civ` entering `tile` would fight: the rival armies standing there,
/// each defending.
pub(super) fn defence_at(w: &World, civ: u32, tile: usize) -> f64 {
    w.units
        .values()
        .filter(|o| o.civ != civ && o.camp().is_some() && (o.home == tile || o.held().contains(&tile)))
        .map(|o| o.people * super::fight::might(o).1)
        .sum()
}
