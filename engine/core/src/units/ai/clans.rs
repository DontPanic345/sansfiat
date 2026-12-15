//! Which clans an army wins and which it keeps. A clan follows the one civ whose army stands alone
//! on its home (`allegiance.rs`), so the planner walks an army onto the home worth the walk, holds
//! it through the second end when the clan was a rival's, and stands on a friendly home a rival
//! army is closing on. Every pick is read from the world the player sees: homes, people, the
//! armies and their orders. The orders are the player's own `Move`s.

use super::*;

/// What the clan reading tells an army to do.
pub(super) enum Step {
    /// Stand where it is: the reason.
    Stay(String),
    /// March to the tile: the reason.
    Go(usize, String),
}

/// A tile where a civ's army is, or is bound.
fn bound(u: &super::super::Unit) -> usize {
    u.dest().unwrap_or(u.home)
}

/// Whether another army of `civ` already stands on `tile` or is bound for it.
fn committed(w: &World, civ: u32, id: u32, tile: usize) -> bool {
    w.units.values().any(|o| o.civ == civ && o.id != id && o.camp().is_some() && o.people > EPS && bound(o) == tile)
}

/// Whether another civ's army stands on `tile`.
fn rival_on(w: &World, civ: u32, tile: usize) -> bool {
    w.units.values().any(|o| o.civ != civ && o.camp().is_some() && o.people > EPS && o.home == tile)
}

/// The people clans of other civs, or none, would give `civ` on `tile`, and the ends it takes:
/// one for an unaligned clan, two for a rival's (freed, then won).
fn prize(w: &World, civ: u32, tile: usize) -> (f64, u32) {
    let (mut people, mut ends) = (0.0, 0);
    for k in w.clans.values().filter(|k| k.home == tile && k.actor.people > EPS) {
        match k.civ {
            None => (people, ends) = (people + k.actor.people, ends.max(1)),
            Some(c) if c != civ => (people, ends) = (people + k.actor.people, 2),
            _ => {}
        }
    }
    (people, ends)
}

/// An army standing on a home it is winning keeps standing while no rival's army shares it.
pub(super) fn hold(w: &World, civ: u32, id: u32) -> Option<Step> {
    let u = &w.units[&id];
    if u.dest().is_some_and(|d| d != u.home) || rival_on(w, civ, u.home) {
        return None;
    }
    let (people, ends) = prize(w, civ, u.home);
    (ends > 0 && people + EPS >= PLAN.worth).then(|| {
        Step::Stay(format!("holds {} people's home at {}: one more end wins it", people.round(), w.at(u.home)))
    })
}

/// A friendly clan home a rival army is closing on, that this army reaches first or with it, and
/// no other army of the civ covers: it stands on it. It declines when the rival outweighs it by
/// `PLAN.edge` or its pack is short on its own land (`ready`), and an army alone on the capital with a rival beside it stays.
pub(super) fn defend(w: &World, civ: u32, id: u32, ready: bool, paths: &mut Paths) -> Option<Step> {
    let u = &w.units[&id];
    let (here, strength) = (u.home, u.people * super::super::fight::might(u).1);
    let capital = w.civs[&civ].capital;
    let mut best: Option<(u32, usize, f64, u32)> = None;
    for k in w.clans.values().filter(|k| k.civ == Some(civ) && k.actor.people + EPS >= PLAN.worth && k.home != capital)
    {
        let h = k.home;
        let rival = w
            .units
            .values()
            .filter(|o| o.civ != civ && o.camp().is_some() && o.people > EPS)
            .filter(|o| o.civ != civ)
            .map(|o| (steps(w, bound(o), h), o))
            .filter(|&(s, _)| s <= PLAN.alarm)
            .min_by_key(|&(s, o)| (s, o.id));
        let Some((close, foe)) = rival else { continue };
        let theirs = foe.people * super::super::fight::might(foe).1;
        if committed(w, civ, id, h) || (here != h && (!ready || strength * PLAN.edge < theirs)) {
            continue;
        }
        let walk =
            if here == h { 0 } else { path_cached(w, paths, here, h).map_or(u32::MAX, |p| turns(w, &p, here, 0.0)) };
        if here != h && (walk > PLAN.march || walk as i32 > close) {
            continue;
        }
        let key = (k.id, h, k.actor.people, close as u32);
        if best.is_none_or(|b| key.2 > b.2) {
            best = Some(key);
        }
    }
    let (clan, h, people, close) = best?;
    if here == h {
        return Some(Step::Stay(format!("stands on clan {clan}'s home: a rival is {close} steps off")));
    }
    // Leaving the capital with a rival at its edge is the hold-the-land rule's, not this one's.
    if here == capital && w.units.values().filter(|o| o.civ == civ && o.home == capital).count() <= 1 {
        return None;
    }
    Some(Step::Go(
        h,
        format!(
            "marches to clan {clan}'s home at {} to keep its {} people: a rival is {close} steps off",
            w.at(h),
            people.round()
        ),
    ))
}

/// The home of unaligned or rival clans worth the walk, as people won per turn it takes (the walk
/// plus the ends), nearest first on ties; nothing a rival army shares or holds with `PLAN.edge`
/// to spare, nothing another army of the civ is bound for, nothing past the pack unless a party.
pub(super) fn win(w: &World, civ: u32, id: u32, strength: f64, party: bool, paths: &mut Paths) -> Option<Step> {
    let here = w.units[&id].home;
    let mut homes: Vec<usize> = w.clans.values().filter(|k| k.actor.people > EPS).map(|k| k.home).collect();
    homes.sort_unstable();
    homes.dedup();
    let mut best: Option<(f64, usize, f64)> = None;
    for h in homes {
        let (people, ends) = prize(w, civ, h);
        if ends == 0 || people + EPS < PLAN.worth || h == here || committed(w, civ, id, h) {
            continue;
        }
        if civs::alive(w).any(|o| o.capital == h) || !TERRAIN[w.tiles[h].terrain].land {
            continue;
        }
        if rival_on(w, civ, h) || strength <= PLAN.edge * defence_at(w, civ, h) {
            continue;
        }
        let Some(p) = path_cached(w, paths, here, h) else { continue };
        let walk = turns(w, &p, here, 0.0);
        if !(party || walk <= PLAN.march) || !reaches(w, paths, here, h) {
            continue;
        }
        let rate = people / (walk + ends) as f64;
        if best.is_none_or(|b| rate > b.0 + EPS) {
            best = Some((rate, h, people));
        }
    }
    let (_, h, people) = best?;
    Some(Step::Go(h, format!("marches to the home at {} to win {} people", w.at(h), people.round())))
}
