//! Home objectives: group residents by physical home and weigh people against the time and food
//! required to arrive, occupy and return. A threatened home has a deadline set by the rival march.

use std::collections::BTreeMap;

use super::{defence_at, stored};
use crate::civs;
use crate::data::*;
use crate::land::steps;
use crate::market::total;
use crate::units::fight::might;
use crate::units::line::{ring, turns};
use crate::units::paths::{path_cached, within_march, Paths};
use crate::units::{Unit, EPS};
use crate::World;

#[derive(Default)]
struct Home {
    own: f64,
    neutral: f64,
    rival: f64,
    released: bool,
}

pub(super) struct Objective {
    pub tile: usize,
    pub why: String,
}

fn eta(w: &World, paths: &mut Paths, u: &Unit, tile: usize) -> Option<u32> {
    let path = path_cached(w, paths, u.home, tile)?;
    let banked = if u.dest() == Some(tile) { u.banked } else { 0.0 };
    Some(turns(w, &path, u.home, banked))
}

/// An ordered approach, including a march through the home, or a rival already standing there.
fn arrival(w: &World, paths: &mut Paths, rival: &Unit, tile: usize) -> Option<u32> {
    if rival.home == tile {
        return Some(1);
    }
    let path = path_cached(w, paths, rival.home, rival.dest()?)?;
    let index = path.iter().position(|&t| t == tile)?;
    Some(turns(w, &path[..=index], rival.home, rival.banked))
}

/// Find a defensible threatened home first; otherwise choose the greatest population gain per
/// occupation turn. An aligned rival needs an additional end. Empty or already won homes drop
/// out of the list on the next planning turn, as do homes whose residents move away.
pub(super) fn objective(w: &World, civ: u32, id: u32, paths: &mut Paths) -> Option<Objective> {
    let u = &w.units[&id];
    let capital = w.civs[&civ].capital;
    let rivals: Vec<_> = w.units.values().filter(|r| r.civ != civ && r.camp().is_some() && r.people > EPS).collect();
    let friends: Vec<_> = w.units.values().filter(|r| r.id != id && r.civ == civ && r.camp().is_some()).collect();
    let covered = |tile| friends.iter().any(|r| r.dest().unwrap_or(r.home) == tile);
    let march = within_march(w, u.home);
    let supply = ring(w, civ);
    let mut homes: BTreeMap<usize, Home> = BTreeMap::new();
    for k in w.clans.values().filter(|k| k.people > EPS) {
        let h = homes.entry(k.home).or_default();
        match k.civ {
            Some(c) if c == civ => h.own += k.people,
            Some(_) => h.rival += k.people,
            None => {
                h.neutral += k.people;
                h.released |= k.freed.is_some_and(|f| f.by == civ && f.turn == w.turn);
            }
        }
    }
    // A capital is always a defensive objective, even with no resident remaining.
    homes.entry(capital).or_default();
    let attack = u.people * might(u).0;
    let defence = u.people * might(u).1;
    let food = total(&u.store) / (u.people * UNIT.food);
    let stocked = stored(w, civ) >= u.people * UNIT.food;
    let mut best: Option<((bool, bool), f64, Objective)> = None;
    for (tile, h) in homes {
        if covered(tile) || (!march.contains_key(&tile) && tile != u.home) {
            continue;
        }
        let Some(walk) = eta(w, paths, u, tile) else { continue };
        let time = walk.max(1);
        if time > PLAN.march {
            continue;
        }
        let threat = rivals
            .iter()
            .filter_map(|r| {
                let approaching = arrival(w, paths, r, tile).or_else(|| {
                    (tile == capital && steps(w, r.home, tile) <= 1 && attack <= PLAN.edge * r.people * might(r).1)
                        .then_some(1)
                });
                approaching.map(|t| (t, *r))
            })
            .filter(|(t, _)| *t <= PLAN.march)
            .collect::<Vec<_>>();
        let danger: f64 = threat.iter().map(|(_, r)| r.people * might(r).0).sum();
        let enemy = defence_at(w, civ, tile);
        let supplied = stocked && supply.get(&tile).is_some_and(|&s| s <= 1.0);
        let defend = (tile == capital || h.own > EPS)
            && threat.iter().any(|(t, _)| time <= *t)
            && (tile == capital || (defence >= danger && (enemy <= EPS || attack > PLAN.edge * enemy)));
        let ends = time + u32::from(h.rival > EPS);
        // A pack must pay for the walk and an occupation end. Without a reliable line it must
        // also pay for the return; do not assume that living off a tile will work twice.
        let fed =
            if supplied { food + EPS >= f64::from(time) } else { food + EPS >= f64::from(ends + walk) + PLAN.low };
        let gain = h.neutral + h.rival;
        if !defend {
            if tile == capital || gain <= EPS || !fed || enemy * PLAN.edge >= attack {
                continue;
            }
            if civs::alive(w).any(|c| c.capital == tile) {
                continue;
            }
            if danger >= defence
                || rivals.iter().any(|r| steps(w, r.home, tile) <= 1 && r.people * might(r).0 >= defence)
            {
                continue;
            }
            // An enemy zone along the approach can stop the march before the intended home.
            if path_cached(w, paths, u.home, tile)
                .is_some_and(|p| p.iter().any(|&t| t != tile && defence_at(w, civ, t) > EPS))
            {
                continue;
            }
        } else if tile != capital && !fed {
            continue;
        }
        let score = if defend {
            if tile == capital {
                f64::INFINITY
            } else {
                h.own / f64::from(time)
            }
        } else {
            (gain + h.rival) / f64::from(ends)
        };
        let finish = h.released && tile == u.home;
        let priority = (defend, finish);
        if best.as_ref().is_some_and(|(p, v, _)| (*p, *v) >= (priority, score)) {
            continue;
        }
        let why = if defend {
            format!("defends {} with {:.1} people before a rival arrives", w.at(tile), h.own)
        } else if finish {
            format!("holds {} another end to win {:.1} freed people", w.at(tile), gain)
        } else {
            format!("occupies {} for {:.1} people ({} end(s))", w.at(tile), gain, ends)
        };
        best = Some((priority, score, Objective { tile, why }));
    }
    best.map(|(_, _, o)| o)
}
