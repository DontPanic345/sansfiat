//! The planner's clans: which homes an army walks to stand on, which it stays on, and which it
//! returns to. An army alone on a clan's home wins a free clan in one end, frees a rival's in one and
//! wins it in a second (`allegiance.rs`), so a home is worth its people less the turns it takes:
//!
//! - **Finish**: the army stands alone on a clan it freed this turn: one more end wins it.
//! - **Defend**: an own clan's home a rival army is going to, by its march or by the clan it would
//!   choose itself (the same policy, read for it): the army stands on it first (or with it) when it is
//!   no weaker than the rivals coming, so a rival can't be alone there.
//! - **Win** and **Free**: a home of a free clan or a rival's, the households on one tile counted
//!   together, worth `people × discount^turns` (a person freed is worth `PLAN.freed` of one won) and
//!   at least `PLAN.worth`.
//!
//! A home is passed over when a rival army stands there or arrives first and the army doesn't outweigh
//! it, when the army's line can't feed it there (a party can live off the land), when another army of
//! the civ is on it or on its way, when the clan comes by its leaning anyway, or when leaving would
//! open the civ's capital to a rival army. The army's reason names the home and what it passed over.
//! Orders are the player's own (`Order::Move`): there is no capture the player lacks.

use std::collections::BTreeMap;

use super::Control;
use crate::allegiance;
use crate::civs;
use crate::data::*;
use crate::land::steps;
use crate::units::fight::might;
use crate::units::line::{ring, turns};
use crate::units::paths::{path_cached, Paths};
use crate::units::{Unit, UnitKind, EPS};
use crate::world::World;

/// What an army does at a home.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Stand one more end on a clan it freed.
    Finish,
    /// Stand on an own home before a rival.
    Defend,
    /// Walk to a free clan's home.
    Win,
    /// Walk to a rival's clan's home.
    Free,
}

/// A home weighed for an army: what it is worth and how long it takes.
#[derive(Clone, Debug)]
pub(super) struct Home {
    pub(super) tile: usize,
    pub(super) kind: Kind,
    /// The clans there it acts on, and their people (the freed counted at their weight).
    pub(super) clans: Vec<u32>,
    pub(super) people: f64,
    /// Ends until it is done (the arrival, and the second for a rival's), and the worth after them.
    pub(super) ends: u32,
    pub(super) score: f64,
    /// A rival army's approach (its civ, the turns it takes), if there is one.
    pub(super) rival: Option<(u32, u32)>,
}

/// The weighed homes: the best, and what was passed over with its reason.
pub(super) struct Assessment {
    pub(super) best: Option<Home>,
    pub(super) passed: Vec<(usize, String)>,
}

/// The turns a rival army takes to walk to `tile`: 0 on it.
fn eta(w: &World, paths: &mut Paths, foe: &Unit, tile: usize) -> Option<u32> {
    if foe.home == tile {
        return Some(0);
    }
    let p = path_cached(w, paths, foe.home, tile)?;
    Some(turns(w, &p, foe.home, foe.banked))
}

/// Each rival army of `civ`'s with where it is going: the tile it marches to, or standing, the home it
/// would pick (the planner's own choice for it, `foresee`; no other approach is read into a rival
/// that stands).
fn foes<'a>(w: &'a World, civ: u32, paths: &mut Paths, foresee: bool) -> Vec<(&'a Unit, Option<usize>)> {
    let list: Vec<&Unit> = w
        .units
        .values()
        .filter(|o| o.civ != civ && o.kind() == UnitKind::Camp && o.people > EPS)
        .filter(|o| w.civs.get(&o.civ).is_some_and(|c| !c.is_out()))
        .collect();
    list.into_iter()
        .map(|o| {
            let aim = match o.dest().filter(|&d| d != o.home) {
                Some(d) => Some(d),
                None if foresee => {
                    let c = Control { defend: false, ..Control::default() };
                    assess_by(w, o.civ, o.id, paths, &c, false).best.map(|h| h.tile)
                }
                None => None,
            };
            (o, aim)
        })
        .collect()
}

/// The turns until a rival army is on `tile` (it is, or it is going there), if it is.
fn coming(w: &World, paths: &mut Paths, foe: &(&Unit, Option<usize>), tile: usize) -> Option<u32> {
    (foe.0.home == tile || foe.1 == Some(tile)).then(|| eta(w, paths, foe.0, tile)).flatten()
}

/// The first rival army to be on `tile` by turn `by` that army `id` (attacking with `strength`) doesn't
/// outweigh by `PLAN.edge`, with its civ and the turns it takes.
fn opposed(
    w: &World,
    paths: &mut Paths,
    foes: &[(&Unit, Option<usize>)],
    tile: usize,
    strength: f64,
    by: u32,
) -> Option<(u32, u32)> {
    let mut first: Option<(u32, u32, u32)> = None;
    for f in foes {
        let Some(n) = coming(w, paths, f, tile).filter(|&n| n <= by) else { continue };
        if strength > PLAN.edge * f.0.people * might(f.0).1 {
            continue;
        }
        if first.is_none_or(|x| (n, f.0.id) < (x.0, x.1)) {
            first = Some((n, f.0.id, f.0.civ));
        }
    }
    first.map(|(n, _, civ)| (civ, n))
}

/// A rival army that could be on `civ`'s capital within `by` turns, or is marching on it, while no army
/// of the civ but `id` stands on it: leaving would open it.
fn capital_open(
    w: &World,
    civ: u32,
    id: u32,
    paths: &mut Paths,
    foes: &[(&Unit, Option<usize>)],
    by: u32,
) -> Option<u32> {
    let capital = w.civs[&civ].capital;
    let me = w.units.get(&id)?;
    let covered =
        w.units.values().any(|o| o.id != id && o.civ == civ && o.kind() == UnitKind::Camp && o.home == capital);
    if me.home != capital || covered {
        return None;
    }
    let near = |paths: &mut Paths, f: &(&Unit, Option<usize>)| {
        f.1 == Some(capital) && eta(w, paths, f.0, capital).is_some()
            || (f.1.is_none() && eta(w, paths, f.0, capital).is_some_and(|n| n <= by))
    };
    foes.iter().find(|f| near(paths, f)).map(|f| f.0.civ)
}

/// Every home army `id` of `civ` could act on, the best first, with what it passed over and why.
pub(super) fn assess(w: &World, civ: u32, id: u32, paths: &mut Paths, ctl: &Control) -> Assessment {
    assess_by(w, civ, id, paths, ctl, true)
}

/// `assess`; `foresee` reads where each rival army that stands would go (not when that is itself the
/// forecast).
fn assess_by(w: &World, civ: u32, id: u32, paths: &mut Paths, ctl: &Control, foresee: bool) -> Assessment {
    let mut out = Assessment { best: None, passed: Vec::new() };
    let Some(u) = w.units.get(&id) else { return out };
    if !ctl.clans || !w.config.clans {
        return out;
    }
    let (here, strength) = (u.home, u.people * might(u).0);
    let pack = crate::market::total(&u.store) / (u.people * UNIT.food).max(EPS);
    let capital = w.civs[&civ].capital;
    let rivals = foes(w, civ, paths, foresee);
    let on = allegiance::occupiers(w);
    let others: Vec<&Unit> = w
        .units
        .values()
        .filter(|o| o.id != id && o.civ == civ && o.kind() == UnitKind::Camp && o.people > EPS)
        .collect();
    let rival_capitals: Vec<usize> = civs::alive(w).filter(|o| o.id != civ).map(|o| o.capital).collect();

    // Each home with clans, by tile: the free people, the rival's and the own, and who they are.
    #[derive(Default)]
    struct Tile {
        free: f64,
        rival: f64,
        own: f64,
        freed: f64,
        ids: Vec<u32>,
        own_ids: Vec<u32>,
        keen: bool,
    }
    let mut tiles: BTreeMap<usize, Tile> = BTreeMap::new();
    for k in w.clans.values().filter(|k| k.people > EPS) {
        let t = tiles.entry(k.home).or_default();
        match k.civ {
            Some(c) if c == civ => {
                t.own += k.people;
                t.own_ids.push(k.id);
            }
            Some(_) => {
                t.rival += k.people;
                t.ids.push(k.id);
            }
            None => {
                t.free += k.people;
                t.ids.push(k.id);
                if allegiance::freed_by(w, k.id) == Some(civ) {
                    t.freed += k.people;
                }
                // A clan leaning to the civ strongly enough joins it at the next lean step anyway.
                let lean = k.leaning.get(&civ).copied().unwrap_or(0.0);
                t.keen |= lean * (1.0 - LEANING.fade) >= LEANING.join
                    && k.leaning.iter().all(|(&o, &v)| o == civ || v < lean);
            }
        }
    }
    let ring = ring(w, civ);
    let fed = |h: usize, a: u32| ring.get(&h).is_some_and(|&s| s <= PLAN.reach) || pack >= a as f64 + PLAN.low;
    let mut cands: Vec<Home> = Vec::new();
    let pass = |tile: usize, why: String, out: &mut Assessment| out.passed.push((tile, why));

    // The distance of each tile in turns, found once.
    let walk = |paths: &mut Paths, tile: usize| -> Option<u32> {
        if tile == here {
            return Some(0);
        }
        let p = path_cached(w, paths, here, tile)?;
        Some(turns(w, &p, here, u.banked))
    };

    // Finish and Win/Free: the nearest `PLAN.looks` homes of clans not the civ's.
    let mut near: Vec<(i32, usize)> =
        tiles.iter().filter(|(_, t)| t.free + t.rival > EPS).map(|(&h, _)| (steps(w, here, h), h)).collect();
    near.sort_unstable();
    for &(_, h) in near.iter().take(PLAN.looks) {
        let t = &tiles[&h];
        let clans: Vec<u32> = t.ids.iter().copied().filter(|c| !ctl.skip.contains(c)).collect();
        if clans.is_empty() || rival_capitals.contains(&h) {
            continue;
        }
        let ids = |clans: &[u32]| clans.iter().map(|c| format!("{c}")).collect::<Vec<_>>().join(", ");
        let Some(a) = walk(paths, h) else { continue };
        let finishing = a == 0 && t.freed > EPS && on.get(&h).is_some_and(|s| s.len() == 1);
        let kind = if finishing {
            Kind::Finish
        } else if t.rival > EPS {
            Kind::Free
        } else {
            Kind::Win
        };
        let ends = a.max(1) + u32::from(kind == Kind::Free);
        let people = match kind {
            Kind::Finish => t.freed,
            _ => t.free + PLAN.freed * t.rival,
        };
        let score = people * libm::pow(PLAN.discount, ends as f64);
        let at = w.at(h);
        let label = format!(
            "clan{} {} at {at} ({:.1} people, {} ends)",
            if clans.len() > 1 { "s" } else { "" },
            ids(&clans),
            t.free + t.rival,
            ends
        );
        if score < PLAN.worth {
            pass(h, format!("{label}: not worth the walk"), &mut out);
            continue;
        }
        if kind != Kind::Finish {
            if let Some(o) = others.iter().find(|o| o.home == h || o.dest() == Some(h)) {
                pass(h, format!("{label}: its army {} has it", o.id), &mut out);
                continue;
            }
            if t.keen && t.rival <= EPS {
                pass(h, format!("{label}: it leans here and comes by the market"), &mut out);
                continue;
            }
            if !fed(h, a) {
                pass(h, format!("{label}: its pack and line can't feed it there"), &mut out);
                continue;
            }
            if let Some((rc, n)) = opposed(w, paths, &rivals, h, strength, ends) {
                let name = w.civs[&rc].name.clone();
                pass(h, format!("{label}: {name}'s army is there in {n} turns and outweighs it"), &mut out);
                continue;
            }
            if let Some(rc) = capital_open(w, civ, id, paths, &rivals, 2 * ends) {
                let name = w.civs[&rc].name.clone();
                pass(h, format!("{label}: it would leave the capital open to {name}'s army"), &mut out);
                continue;
            }
        }
        let rival = rivals.iter().filter_map(|f| coming(w, paths, f, h).map(|n| (f.0.civ, n))).min_by_key(|&(_, n)| n);
        cands.push(Home { tile: h, kind, clans, people, ends, score, rival });
    }

    // Defend: an own home a rival army is coming to, reached first or with it.
    if ctl.defend && w.config.defend {
        for (&h, t) in tiles.iter().filter(|(&h, t)| t.own > EPS && h != capital) {
            let Some((rc, n)) = rivals
                .iter()
                .filter_map(|f| coming(w, paths, f, h).map(|n| (f.0.civ, n, f.0.id)))
                .filter(|&(_, n, _)| n > 0)
                .min_by_key(|&(_, n, id)| (n, id))
                .map(|(c, n, _)| (c, n))
            else {
                continue;
            };
            let label = format!(
                "clan{} {} at {} ({:.1} people)",
                if t.own_ids.len() > 1 { "s" } else { "" },
                t.own_ids.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", "),
                w.at(h),
                t.own
            );
            let name = w.civs[&rc].name.clone();
            let Some(a) = walk(paths, h) else { continue };
            if a > n.max(1) && h != here {
                pass(h, format!("{label}: {name}'s army is there in {n} turns, before it"), &mut out);
                continue;
            }
            if others.iter().any(|o| o.home == h || o.dest() == Some(h)) {
                continue;
            }
            // Credible: this army, defending, is no weaker than the rival armies coming at it.
            let theirs: f64 = rivals
                .iter()
                .filter(|f| coming(w, paths, f, h).is_some_and(|m| m <= n + 1))
                .map(|f| f.0.people * might(f.0).0)
                .sum();
            if u.people * might(u).1 + EPS < theirs {
                pass(h, format!("{label}: {name}'s army outweighs it"), &mut out);
                continue;
            }
            if h != here && !fed(h, a) {
                pass(h, format!("{label}: its line can't feed it there"), &mut out);
                continue;
            }
            let ends = a.max(1);
            let people = t.own * PLAN.keep;
            let score = people * libm::pow(PLAN.discount, ends as f64);
            cands.push(Home {
                tile: h,
                kind: Kind::Defend,
                clans: t.own_ids.clone(),
                people: t.own,
                ends,
                score,
                rival: Some((rc, n)),
            });
        }
    }
    // A home it is marching to counts a turn nearer: it doesn't change its mind for a gain under a turn's.
    let held = |h: &Home| if u.dest() == Some(h.tile) { h.score / PLAN.discount } else { h.score };
    cands.sort_by(|a, b| held(b).total_cmp(&held(a)).then(a.tile.cmp(&b.tile)));
    out.best = cands.first().cloned();
    out
}

/// The reason an army gives for the order that follows `home`: the home and its people, the kind of
/// act, the rival that is coming and what was passed over (the first two).
pub(super) fn reason(w: &World, home: &Home, passed: &[(usize, String)]) -> String {
    let at = w.at(home.tile);
    let ids = home.clans.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(", ");
    let n = home.clans.len();
    let who = format!("clan{} {ids}", if n > 1 { "s" } else { "" });
    let mut s = match home.kind {
        Kind::Finish => {
            format!(
                "stays on {who}'s home at {at}: one more end alone there wins its {:.1} people it freed",
                home.people
            )
        }
        Kind::Defend => {
            let rival = home
                .rival
                .map_or(String::new(), |(c, t)| format!(" before {}'s army, {t} turns away", w.civs[&c].name));
            format!("stands on {who}'s home at {at} to keep its {:.1} people{rival}", home.people)
        }
        Kind::Win => {
            format!("goes to {who}'s home at {at} to win its people: {:.1} in {} ends", home.people, home.ends)
        }
        Kind::Free => {
            format!(
                "goes to {who}'s home at {at} to free and win a rival's people: {:.1} in {} ends",
                home.people, home.ends
            )
        }
    };
    if home.kind == Kind::Win || home.kind == Kind::Free {
        if let Some((c, t)) = home.rival {
            s.push_str(&format!("; {}'s army could be there in {t}", w.civs[&c].name));
        }
    }
    for (_, why) in passed.iter().take(2) {
        s.push_str(&format!("; passes over {why}"));
    }
    s
}
