//! An army alone on a clan's home can free it or win it for its civ.

use std::collections::BTreeMap;

use crate::data::TERRAIN;
use crate::events::{By, Event, EventKind};
use crate::leaning;
use crate::units::EPS;
use crate::world::World;

/// Resolve the armies' homes after the turn's marches, fights and claims.
pub(crate) fn win(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let mut armies = BTreeMap::new();
    for u in w.units.values().filter(|u| u.people > EPS && u.camp().is_some()) {
        if !TERRAIN[w.tiles[u.home].terrain].land {
            continue;
        }
        let alone = armies.entry(u.home).or_insert(Some(u.civ));
        if *alone != Some(u.civ) {
            *alone = None;
        }
    }
    let homes: Vec<_> = w
        .clans
        .values()
        .filter_map(|k| {
            let civ = armies.get(&k.home).copied().flatten()?;
            (k.civ != Some(civ) && !w.civs[&civ].is_out()).then_some((k.id, civ, k.civ))
        })
        .collect();
    for (id, civ, from) in homes {
        if let Some(from) = from {
            free(w, id, civ, from);
        } else {
            leaning::come(w, id, civ, Some(By::Army));
        }
    }
}

fn free(w: &mut World, id: u32, civ: u32, from: u32) {
    let k = w.clans.get_mut(&id).unwrap();
    let home = k.home;
    k.civ = None;
    k.freed = Some(civ);
    k.leaning.clear();
    k.gifts.clear();
    k.drawn = 0;
    w.emit(Event::new(EventKind::ClanFreed, home).civ(civ).other(from).clan(id));
    let (by, old) = (w.civs[&civ].name.clone(), w.civs[&from].name.clone());
    w.note(id, format!("freed from {old} by {by}'s army"));
    w.note(from, format!("clan {id} was freed from it by {by}'s army"));
    w.note(civ, format!("its army freed clan {id} from {old}"));
}
