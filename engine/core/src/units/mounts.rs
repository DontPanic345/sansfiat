//! Mounts: a horseman comes from a clan of the civ that keeps a herd. The clan gives a person and
//! `PACK.mount` animals of its breeding stock (`Clan::stock`); the animals go home with the horseman
//! when the army sends him back or gives up, and are lost when he falls. `muster` raises him as it does
//! any fighter. With `Config.pack` off nobody rides.

use super::muster::givers_at;
use super::{Unit, EPS};
use crate::data::*;
use crate::world::World;

/// Up to `n` of `civ`'s clans that can give a rider to its store on `store`, biggest herd first (ties to
/// the lower id), one rider a clan: of the clans that go to that store's market and can give a person
/// (`givers_at`), those with `PACK.spare` animals of stock or more. `Err` says why there is none.
pub fn riders(w: &World, civ: u32, n: u32, store: usize) -> Result<Vec<u32>, String> {
    if !w.config.pack {
        return Err("animals carry nothing in this game".to_string());
    }
    if !w.clans.values().any(|k| k.civ == Some(civ) && k.stock() > 0.0) {
        return Err("none of your clans keeps a herd".to_string());
    }
    let mut ids = givers_at(w, civ, store);
    ids.retain(|id| w.clans[id].stock() + EPS >= PACK.spare);
    ids.sort_by(|a, b| w.clans[b].stock().total_cmp(&w.clans[a].stock()).then(a.cmp(b)));
    ids.truncate(n as usize);
    if ids.is_empty() {
        return Err("no clan at that store's market has an animal to spare".to_string());
    }
    Ok(ids)
}

/// Gives clan `clan` back the mounts of `riders` horsemen, as animals in its store.
pub(super) fn dismount(w: &mut World, clan: u32, riders: f64) {
    if let Some(k) = w.clans.get_mut(&clan) {
        k.actor.store[ANIMALS] += riders * PACK.mount;
    }
}

/// The horsemen in unit `u` (none in a scout).
pub(super) fn horsemen(u: &Unit) -> f64 {
    u.camp().map_or(0.0, |c| c.stack[Fighter::Horsemen.index()])
}

/// `civ`'s first army by id with no horsemen in it: the one its walkers are raised into.
pub(crate) fn foot_army(w: &World, civ: u32) -> Option<&Unit> {
    w.units.values().find(|u| u.civ == civ && u.camp().is_some() && horsemen(u) <= EPS)
}
