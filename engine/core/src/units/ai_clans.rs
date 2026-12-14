//! The planner's clans: which clans' homes a civ's parties go to stand on (`ai.rs` runs it). A clan
//! is won by an army standing alone on its home at a turn's end (`won.rs`): an unaligned one at once,
//! a rival's in two turns. So the planner reads every clan home near its stores as a target, worth
//! its clans' people by what an army there would do for them (`Aim`), and sends each party (every
//! army but its first, `camp`) to the one worth most for the walk, one party a home.

use std::collections::BTreeMap;

use super::ai::{direct, Decision, Give};
use super::line::store_of;
use super::paths::{in_walk, Paths};
use super::{UnitKind, EPS};
use crate::civs;
use crate::data::*;
use crate::land::steps;
use crate::market::total;
use crate::orders::Order;
use crate::settle;
use crate::world::World;

/// What an army on a clan home does for the civ, by the clan there worth the most.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Aim {
    /// Wins an unaligned clan at the turn's end.
    Win,
    /// Wins a clan freed by a rival before that rival's second turn makes it theirs.
    Back(u32),
    /// Keeps standing on a clan it freed: one more turn makes it the civ's.
    Hold,
    /// Frees a rival's clan, which that rival's armies are too far to answer.
    Free(u32),
    /// Stands against a rival's army on, or marching to, one of its own clans' homes.
    Defend(u32),
}

/// A clan home worth an army: its tile, the clan there worth most, the people of all the clans
/// there it would gain, their worth (people by the aim's weight), the rival strength it would
/// fight there, and the steps from the civ's nearest store.
#[derive(Clone, Debug)]
pub(super) struct Target {
    pub home: usize,
    pub clan: u32,
    pub people: f64,
    pub aim: Aim,
    pub worth: f64,
    pub need: f64,
    pub far: i32,
}

/// The armies standing on each tile, and marching to it: civ, people and defending strength.
type Armies = BTreeMap<usize, Vec<(u32, f64)>>;

/// `civ`'s targets: every clan home on land within `PLAN.clan_reach` steps of one of its stores where
/// an army of its would gain something, by aim: an unaligned clan (`Win`, or `Back` when a rival
/// freed it), a clan it freed (`Hold`), a rival's clan with none of that rival's armies within
/// `PLAN.answer` steps (`Free`), and its own clan with a rival army on or marching to its home
/// (`Defend`). A home where its own army already stands is a target too: the party there keeps it.
/// Unaligned clans under a rival army that didn't free them are left: the rival wins them this turn.
pub(super) fn targets(w: &World, civ: u32) -> Vec<Target> {
    let stores = settle::roots(w, civ);
    let (mut on, mut coming): (Armies, Armies) = (BTreeMap::new(), BTreeMap::new());
    for u in w.units.values().filter(|u| u.camp().is_some() && u.people > EPS) {
        let d = u.people * super::fight::might(u).1.max(FIGHTERS[0].defence);
        on.entry(u.home).or_default().push((u.civ, d));
        if let Some(to) = u.dest().filter(|&t| t != u.home) {
            coming.entry(to).or_default().push((u.civ, d));
        }
    }
    let rival_near = |rival: u32, home: usize| {
        on.iter().any(|(&t, v)| v.iter().any(|&(c, _)| c == rival) && steps(w, t, home) <= PLAN.answer)
    };
    let mut homes: BTreeMap<usize, Vec<&crate::clans::Clan>> = BTreeMap::new();
    for k in w.clans.values().filter(|k| TERRAIN[w.tiles[k.home].terrain].land) {
        homes.entry(k.home).or_default().push(k);
    }
    let mut out = Vec::new();
    for (home, clans) in homes {
        let Some(far) = stores.iter().map(|&s| steps(w, s, home)).min().filter(|&d| d <= PLAN.clan_reach) else {
            continue;
        };
        let here: Vec<(u32, f64)> = on.get(&home).cloned().unwrap_or_default();
        let rivals_here: Vec<(u32, f64)> = here.iter().copied().filter(|&(c, _)| c != civ).collect();
        let rivals_coming: Vec<(u32, f64)> =
            coming.get(&home).into_iter().flatten().copied().filter(|&(c, _)| c != civ).collect();
        let need: f64 = rivals_here.iter().map(|r| r.1).sum();
        let (mut best, mut worth, mut people): (Option<(f64, u32, Aim)>, f64, f64) = (None, 0.0, 0.0);
        for k in clans {
            let aim = match (k.civ, k.freed) {
                (Some(own), _) if own == civ => match rivals_here.first().or(rivals_coming.first()) {
                    Some(&(r, _)) => Aim::Defend(r),
                    None => continue,
                },
                (None, Some(by)) if by == civ => Aim::Hold,
                (None, Some(by)) => Aim::Back(by),
                (None, None) if rivals_here.is_empty() => Aim::Win,
                (None, None) => continue,
                (Some(rival), _) if far <= PLAN.free_reach && !rival_near(rival, home) && rivals_here.is_empty() => {
                    Aim::Free(rival)
                }
                (Some(_), _) => continue,
            };
            let weight = match aim {
                Aim::Win => 1.0,
                Aim::Back(_) | Aim::Hold => PLAN.back,
                Aim::Free(_) => PLAN.free,
                Aim::Defend(_) => PLAN.defend,
            };
            worth += k.people * weight;
            people += k.people;
            if best.is_none_or(|b| k.people * weight > b.0) {
                best = Some((k.people * weight, k.id, aim));
            }
        }
        let Some((_, clan, aim)) = best else { continue };
        // An army marching there is met there: count it with the ones on it.
        let need = need + rivals_coming.iter().map(|r| r.1).sum::<f64>();
        out.push(Target { home, clan, people, aim, worth, need, far });
    }
    out
}

/// How good target `t` is for an army on `from`: its worth over the walk, the steps to it and
/// `PLAN.far` of its steps from the nearest store (where the line would feed the army from), one
/// more turn for a rival's clan.
pub(super) fn score(w: &World, from: usize, t: &Target) -> f64 {
    let extra = if matches!(t.aim, Aim::Free(_)) { 1.0 } else { 0.0 };
    t.worth / (1.0 + extra + steps(w, from, t.home) as f64 + PLAN.far * t.far as f64)
}

/// How many times the rival armies' strength on target `t` an army's must be to go there: `PLAN.contest`
/// on its own clan's home or a clan a rival freed, `PLAN.edge` elsewhere.
fn edge(t: &Target) -> f64 {
    if matches!(t.aim, Aim::Defend(_) | Aim::Back(_)) {
        PLAN.contest
    } else {
        PLAN.edge
    }
}

/// Whether army `id` can stand on target `t`: there are no rival armies there, or its strength is
/// `edge` times theirs.
fn strong_enough(w: &World, id: u32, t: &Target) -> bool {
    let u = &w.units[&id];
    t.need <= EPS || u.people * super::fight::might(u).0 + EPS >= edge(t) * t.need
}

/// Each party's target: the pairs of party and target taken best first by `score` (`PLAN.keep` times
/// for the home a party is marching to), one party a home
/// and one home a party, among the targets it is strong enough for and can walk to. A party left
/// without one is not in the map.
pub(super) fn assign(w: &World, parties: &[u32], targets: &[Target], paths: &mut Paths) -> BTreeMap<u32, usize> {
    let mut pairs: Vec<(f64, u32, usize)> = Vec::new();
    for &id in parties {
        let (from, dest) = (w.units[&id].home, w.units[&id].dest());
        for (i, t) in targets.iter().enumerate() {
            if strong_enough(w, id, t) {
                let keep = if dest == Some(t.home) { PLAN.keep } else { 1.0 };
                pairs.push((keep * score(w, from, t), id, i));
            }
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut out: BTreeMap<u32, usize> = BTreeMap::new();
    let mut taken = vec![false; targets.len()];
    for (_, id, i) in pairs {
        if out.contains_key(&id) || taken[i] {
            continue;
        }
        if out.len() == parties.len() {
            break;
        }
        // A party already marching to the home keeps to it.
        let (from, dest) = (w.units[&id].home, w.units[&id].dest());
        if dest == Some(targets[i].home) || in_walk(w, paths, from, targets[i].home) {
            out.insert(id, i);
            taken[i] = true;
        }
    }
    out
}

/// The parties of `civ`: its armies but its first (`camp`), the one that holds its capital.
pub(super) fn parties(w: &World, civ: u32) -> Vec<u32> {
    let main = super::camp(w, civ).map(|u| u.id);
    w.units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && Some(u.id) != main)
        .map(|u| u.id)
        .collect()
}

/// The store a new party for `civ` is raised at: the one nearest the best target none of its
/// parties would go to, worth `PLAN.worth` people, that one warrior is strong enough for and walks
/// to from that store within `PLAN.walk` turns; while the civ has fewer than `PLAN.parties` parties.
pub(super) fn party_store(w: &World, civ: u32, targets: &[Target], paths: &mut Paths) -> Option<usize> {
    let parties = parties(w, civ);
    if parties.len() >= PLAN.parties {
        return None;
    }
    let mine = assign(w, &parties, targets, paths);
    let stores = settle::roots(w, civ);
    let mut open: Vec<(f64, usize, usize)> = targets
        .iter()
        .enumerate()
        .filter(|(i, t)| !mine.values().any(|j| j == i) && t.worth >= PLAN.worth)
        .filter(|(_, t)| FIGHTERS[0].attack + EPS >= edge(t) * t.need)
        .filter(|(_, t)| !w.units.values().any(|u| u.civ == civ && u.camp().is_some() && u.home == t.home))
        .filter_map(|(_, t)| {
            let s = *stores.iter().min_by_key(|&&s| (steps(w, s, t.home), s))?;
            Some((score(w, s, t), s, t.home))
        })
        .collect();
    open.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    open.into_iter().take(PLAN.looks).find(|&(_, s, h)| in_walk(w, paths, s, h)).map(|(_, s, _)| s)
}

/// The note an army going to target `t` leaves: the clan, where, and why.
pub(super) fn why(w: &World, t: &Target, here: bool) -> String {
    let at = w.at(t.home);
    let name = |c: u32| w.civs.get(&c).map_or("a rival".to_string(), |c| c.name.clone());
    let go = if here { "stands on" } else { "goes to" };
    let (n, p) = (t.clan, t.people);
    match t.aim {
        Aim::Win => format!("{go} clan {n}'s home at {at} to win it: {p:.0} people, unaligned"),
        Aim::Back(by) => {
            format!("{go} clan {n}'s home at {at} to win it before {}: freed by its army, {p:.0} people", name(by))
        }
        Aim::Hold => {
            format!("{go} clan {n}'s home at {at}: it freed it, one more turn makes its {p:.0} people its own")
        }
        Aim::Free(r) => {
            format!(
                "{go} clan {n}'s home at {at} to free it from {}: {p:.0} people, no army of {} near",
                name(r),
                name(r)
            )
        }
        Aim::Defend(r) => {
            format!("{go} clan {n}'s home at {at} to stand against {}'s army: {p:.0} people of its own", name(r))
        }
    }
}

/// Each party's turn: it is fed first (`feed`), then goes to the clan home `assign` gives it, or
/// stands on it, noting why (`why`); a party with none goes home to disband (`idle`), or with
/// fighting off plays as the first army does (`direct`).
pub(super) fn send(w: &mut World, civ: u32, targets: &[Target], paths: &mut Paths, give: Give) {
    let parties = parties(w, civ);
    let aims = assign(w, &parties, targets, paths);
    for id in parties {
        let aim = aims.get(&id).map(|&i| &targets[i]);
        if feed(w, civ, id, give, aim.map(|t| (t.home, t.clan))) {
            continue;
        }
        match aim {
            Some(t) if w.units[&id].home == t.home => {
                let text = why(w, t, true);
                w.note(id, text);
                if w.units[&id].dest().is_some() {
                    let _ = give(w, civ, Decision::Order(Order::Move { unit: id, to: t.home }));
                }
            }
            Some(t) => {
                let text = why(w, t, false);
                go(w, civ, id, give, t.home, text);
            }
            None if w.config.fight => idle(w, civ, id, give),
            None => direct(w, civ, id, paths, give),
        }
    }
}

/// A party with no clan worth its walk goes home to its store and gives its warriors back to the
/// clans there, to eat from the levy no more.
fn idle(w: &mut World, civ: u32, id: u32, give: Give) {
    let home = store_of(w, id).unwrap_or(w.civs[&civ].capital);
    if w.units[&id].home == home {
        let _ = give(w, civ, Decision::Order(Order::Disband { unit: id, n: None, fighter: None }));
    } else {
        go(w, civ, id, give, home, "no clan worth its walk: it goes home to disband".to_string());
    }
}

/// Army `id` marches to `to`, noting `why`, unless it is there or on its way.
pub(super) fn go(w: &mut World, civ: u32, id: u32, give: Give, to: usize, why: String) {
    let Some((home, dest)) = w.units.get(&id).map(|u| (u.home, u.dest())) else { return };
    if dest == Some(to) || (dest.is_none() && home == to) {
        return;
    }
    w.note(id, why);
    let _ = give(w, civ, Decision::Order(Order::Move { unit: id, to }));
}

/// Feeds army `id` (`direct`'s first need), true when that took its turn: off its store with its line
/// cut, hungry, or low with the land bare, it marches home; low off its own land on a tile with food,
/// it halts there and lives off it. A party bound for clan `bound`'s home nearer than its store
/// presses on to it hungry. Each note names the store, or the clan it is bound for.
pub(super) fn feed(w: &mut World, civ: u32, id: u32, give: Give, bound: Option<(usize, u32)>) -> bool {
    let Some(u) = w.units.get(&id) else { return true };
    let (here, dest, people, hungry) = (u.home, u.dest(), u.people, u.hungry);
    let home = store_of(w, id).unwrap_or(w.civs[&civ].capital);
    let name = settle::store_name(w, civ, home);
    let then = bound.map_or(String::new(), |(t, k)| format!(", then on to clan {k}'s home at {}", w.at(t)));
    if here != home && u.camp().is_some_and(|c| c.cut_by.is_some()) {
        go(w, civ, id, give, home, format!("a rival cuts its line: it marches home to {name}{then}"));
        return true;
    }
    let ground = civs::tile_civ(w, here);
    let low = total(&u.store) < PLAN.low * people * UNIT.food;
    if low && ground != Some(civ) && w.tiles[here].fallow == 0 && total(&w.tiles[here].stock) > EPS {
        if dest.is_some() {
            let on = bound.map_or(String::new(), |(t, k)| format!(" on its way to clan {k}'s home at {}", w.at(t)));
            w.note(id, format!("its pack is low: it halts to live off the land{on}"));
            let _ = give(w, civ, Decision::Order(Order::Move { unit: id, to: here }));
        }
        let order = if ground.is_some() { Order::Pillage { unit: id } } else { Order::Forage { unit: id } };
        let _ = give(w, civ, Decision::Order(order));
        return true;
    }
    let nearer = bound.is_some_and(|(t, _)| steps(w, here, t) < steps(w, here, home));
    if here != home && !nearer && (hungry > 0 || (low && ground != Some(civ))) {
        let why = if hungry > 0 { "hungry" } else { "its pack is low and the land here is bare" };
        go(w, civ, id, give, home, format!("{why}: it marches home to {name}{then}"));
        return true;
    }
    false
}
