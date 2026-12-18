//! Armies free and win clans on the tile where they end the turn.

use std::collections::BTreeMap;

use crate::data::TERRAIN;
use crate::events::{By, Event, EventKind};
use crate::units::EPS;
use crate::{leaning, World};

pub fn win(w: &mut World) {
    if !w.phase.playing() {
        return;
    }

    let mut homes = BTreeMap::new();
    for u in w.units.values().filter(|u| u.people > EPS && u.camp().is_some()) {
        if TERRAIN[w.tiles[u.home].terrain].land {
            homes
                .entry(u.home)
                .and_modify(|owner| {
                    if *owner != Some(u.civ) {
                        *owner = None;
                    }
                })
                .or_insert(Some(u.civ));
        }
    }

    let targets: Vec<_> = w
        .clans
        .values()
        .filter_map(|c| {
            let civ = homes.get(&c.home).copied().flatten()?;
            (!w.civs[&civ].is_out() && c.civ != Some(civ)).then_some((c.id, c.home, civ, c.civ))
        })
        .collect();
    for (id, home, civ, former) in targets {
        if let Some(former) = former {
            let clan = w.clans.get_mut(&id).unwrap();
            clan.civ = None;
            clan.freed = Some(civ);
            clan.leaning.clear();
            clan.gifts.clear();
            clan.drawn = 0;
            let event = Event::new(EventKind::ClanFreed, home).civ(civ).other(former).clan(id);
            let text = event.text(w);
            for subject in [id, civ, former] {
                w.note(subject, text.clone());
            }
            w.emit(event);
        } else {
            leaning::come(w, id, civ, By::Army);
        }
    }
}
