//! The planner's land: the claim it wants and widens, and the signposts it puts up and takes down.

use super::ai::{armed, Decision, Give};
use super::EPS;
use crate::civs;
use crate::claim;
use crate::data::*;
use crate::land::{neighbours, steps};
use crate::orders::Order;
use crate::settle;
use crate::world::World;

/// The land: the claim (`claim_plan`) is sent when it differs from the civ's, where `Config.claims`
/// lets it claim.
pub(super) fn land(w: &mut World, civ: u32, give: Give) {
    if claim::may_claim(w, civ) {
        let want = claim_plan(w, civ);
        if want != w.civs[&civ].claim {
            let _ = give(w, civ, Decision::Order(Order::Claim { tiles: want }));
        }
    }
}

/// The signposts: a signpost none of the civ's clans has come to live on in `SETTLE.plan_stale` turns is removed; and every
/// `SETTLE.plan_every` turns, while the civ keeps fewer than `SETTLE.signposts`, one is posted on the
/// site the planner likes best (`signpost_plan`).
pub(super) fn signposts(w: &mut World, civ: u32, give: Give) {
    if !settle::open(w) {
        return;
    }
    let stale: Vec<usize> =
        w.civs[&civ].signposts.iter().filter(|s| s.turn + SETTLE.plan_stale <= w.turn).map(|s| s.tile).collect();
    for tile in stale {
        let _ = give(w, civ, Decision::Order(Order::Unpost { tile }));
    }
    if !(w.turn + civ).is_multiple_of(SETTLE.plan_every) || w.civs[&civ].signposts.len() >= SETTLE.signposts {
        return;
    }
    if let Some(tile) = signpost_plan(w, civ) {
        let _ = give(w, civ, Decision::Order(Order::Signpost { tile }));
    }
}

/// The sites the planner weighs for `civ`'s next signpost, best first: the tiles a signpost may stand
/// on within `SETTLE.plan_range` steps of its capital or a settlement, at least `SETTLE.spacing` steps
/// from its other signposts, that nobody holds and that a clan can walk to from one of those seats
/// within `SETTLE.reach`, each with its worth as a site (`settle::worth`, above `SETTLE.fed`); ties to
/// the nearer a seat and then the lower tile.
pub fn signpost_sites(w: &World, civ: u32) -> Vec<(f64, usize)> {
    let c = &w.civs[&civ];
    let roots = settle::roots(w, civ);
    let near = crate::land::cost_map(w, &roots, SETTLE.reach, |i| crate::land::passable(w, i));
    let mut sites: Vec<(f64, usize)> = near
        .keys()
        .copied()
        .filter(|&t| w.tiles[t].claim.is_none())
        .filter(|&t| roots.iter().any(|&r| steps(w, r, t) <= SETTLE.plan_range))
        .filter(|&t| c.signposts.iter().all(|s| steps(w, s.tile, t) >= SETTLE.spacing))
        .filter(|&t| settle::check_post(w, civ, t).is_ok())
        .map(|t| (settle::worth(w, t), t))
        .filter(|&(v, _)| v > SETTLE.fed)
        .collect();
    let d = |t: usize| roots.iter().map(|&r| steps(w, r, t)).min();
    sites.sort_by(|a, b| b.0.total_cmp(&a.0).then(d(a.1).cmp(&d(b.1))).then(a.1.cmp(&b.1)));
    sites
}

/// The tile the planner would post `civ`'s next signpost on: the best of `signpost_sites`.
pub fn signpost_plan(w: &World, civ: u32) -> Option<usize> {
    signpost_sites(w, civ).first().map(|&(_, t)| t)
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
    if w.config.army && armed(w, civ) * PLAN.hold + EPS >= (tiles.len() + PLAN.widen) as f64 {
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
