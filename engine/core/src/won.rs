//! Armies win or free clans on the tile where they end their turn.

use std::collections::BTreeMap;

use crate::data::TERRAIN;
use crate::events::{By, Event, EventKind};
use crate::units::EPS;
use crate::{leaning, World};

pub(crate) fn win(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    // A tile with armies from different civs has no sole civ, whatever the army sizes.
    let mut camps = BTreeMap::new();
    for u in w.units.values().filter(|u| u.people > EPS && u.camp().is_some() && TERRAIN[w.tiles[u.home].terrain].land)
    {
        let sole = camps.entry(u.home).or_insert(Some(u.civ));
        if *sole != Some(u.civ) {
            *sole = None;
        }
    }
    let clans: Vec<_> = w
        .clans
        .values()
        .filter_map(|k| {
            let civ = camps.get(&k.home).copied().flatten()?;
            (k.civ != Some(civ) && !w.civs[&civ].is_out()).then_some((k.id, civ, k.civ))
        })
        .collect();
    for (id, civ, from) in clans {
        match from {
            None => leaning::come(w, id, civ, By::Army),
            Some(from) => free(w, id, civ, from),
        }
    }
}

fn free(w: &mut World, id: u32, civ: u32, from: u32) {
    let clan = w.clans.get_mut(&id).unwrap();
    clan.civ = None;
    clan.freed = Some(civ);
    clan.leaning.clear();
    clan.gifts.clear();
    clan.drawn = 0;
    let home = clan.home;
    let event = Event::new(EventKind::ClanFreed, home).civ(civ).other(from).clan(id);
    let note = event.text(w);
    w.emit(event);
    w.note(id, note.clone());
    w.note(civ, note.clone());
    w.note(from, note);
}
