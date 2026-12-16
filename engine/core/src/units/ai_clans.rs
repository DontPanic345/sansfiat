//! The planner's clans: which clan home an army goes to stand on. An army that ends its turn alone
//! on a clan's home wins the unaligned clans there and frees a rival's, which a second turn wins
//! (`leaning::stand`), so the planner weighs each home by the people it brings over the walk: a
//! clan of its own that a rival's army stands on first, then the unaligned, then a rival's at
//! `PLAN.rival_clan`. It passes over a home another of its armies stands on or marches to, and one
//! whose defenders it doesn't outweigh by `PLAN.edge`.

use std::collections::BTreeMap;

use super::line::ring;
use super::paths::{reaches, Paths};
use super::{UnitKind, EPS};
use crate::civs;
use crate::data::*;
use crate::land::steps;
use crate::world::World;

/// A home worth winning: its tile, its worth (people, weighted) and what the army does there.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ClanHome {
    pub tile: usize,
    pub worth: f64,
    pub why: String,
}

/// The armies of each civ standing on each tile.
fn standing(w: &World) -> BTreeMap<usize, Vec<u32>> {
    let mut at: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for u in w.units.values().filter(|u| u.kind() == UnitKind::Camp && u.people > EPS) {
        let civs = at.entry(u.home).or_default();
        if !civs.contains(&u.civ) {
            civs.push(u.civ);
        }
    }
    at
}

/// The strength `civ`'s army would fight on `tile`: the rival armies standing there, each defending.
fn defence(w: &World, civ: u32, tile: usize) -> f64 {
    w.units
        .values()
        .filter(|o| o.civ != civ && o.camp().is_some() && (o.home == tile || o.held().contains(&tile)))
        .map(|o| o.people * super::fight::might(o).1)
        .sum()
}

/// The clan home army `id` of `civ` would go to stand on, of `strength` in attack: inside its ring
/// where its line takes no more than `PLAN.reach` of its days (anywhere it can walk when it is a
/// `party`), weighed by worth over the steps there plus one; `None` when no home is worth it. Its
/// own tile counts while it still acts on a clan there, so the army stays.
pub(super) fn clan_home(w: &World, civ: u32, id: u32, strength: f64, party: bool, paths: &mut Paths) -> Option<ClanHome> {
    let from = w.units.get(&id)?.home;
    let at = standing(w);
    // Where its other armies stand or march: those homes are seen to.
    let taken: Vec<usize> = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.id != id && u.kind() == UnitKind::Camp)
        .flat_map(|u| std::iter::once(u.home).chain(u.dest()))
        .collect();
    let name = |c: u32| w.civs.get(&c).map_or_else(|| format!("civ {c}"), |c| c.name.clone());
    let mut homes: BTreeMap<usize, (f64, String)> = BTreeMap::new();
    for k in w.clans.values() {
        let on = at.get(&k.home).map(Vec::as_slice).unwrap_or_default();
        let rival_on = on.iter().any(|&c| c != civ);
        let (worth, why) = match k.civ {
            Some(c) if c == civ && rival_on => {
                (PLAN.defend * k.people, format!("a rival army stands on its clan {}'s home", k.id))
            }
            Some(c) if c == civ => continue,
            None if k.freed.is_some_and(|f| f.from == civ) => {
                (PLAN.defend * k.people, format!("wins back clan {}, which a rival army freed", k.id))
            }
            None => (k.people, format!("wins clan {}", k.id)),
            Some(c) => (PLAN.rival_clan * k.people, format!("frees {}'s clan {}, to win it", name(c), k.id)),
        };
        let e = homes.entry(k.home).or_insert((0.0, String::new()));
        if worth > e.0 {
            e.1 = why;
        }
        e.0 += worth;
    }
    let ring = ring(w, civ);
    let mut best: Vec<(f64, usize, String)> = homes
        .into_iter()
        .filter(|&(t, _)| t == from || !taken.contains(&t))
        .filter(|&(t, _)| TERRAIN[w.tiles[t].terrain].land && !civs::alive(w).any(|o| o.id != civ && o.capital == t))
        .filter(|(t, _)| t == &from || party || ring.get(t).is_some_and(|&share| share <= PLAN.reach))
        .map(|(t, (worth, why))| (worth / (1 + steps(w, from, t)) as f64, t, why))
        .collect();
    best.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    best.into_iter()
        .take(PLAN.looks)
        .find(|&(_, t, _)| strength > PLAN.edge * defence(w, civ, t) && (t == from || reaches(w, paths, from, t)))
        .map(|(worth, tile, why)| ClanHome { tile, worth, why })
}

/// Whether `civ` has a clan home worth a band: one inside its ring, not its own, that no army of its
/// own stands on or marches to, and no rival's army defends.
pub(super) fn wants_band(w: &World, civ: u32) -> bool {
    let ring = ring(w, civ);
    let taken: Vec<usize> = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp)
        .flat_map(|u| std::iter::once(u.home).chain(u.dest()))
        .collect();
    w.clans.values().any(|k| {
        k.civ != Some(civ)
            && !taken.contains(&k.home)
            && ring.get(&k.home).is_some_and(|&share| share <= PLAN.reach)
            && defence(w, civ, k.home) <= EPS
    })
}
