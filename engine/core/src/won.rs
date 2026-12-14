//! A clan won by an army. At the end of a turn (the `win` step, after `claim`), where armies of one
//! civ stand on a clan's home tile and no army of another does, every clan living there is acted on,
//! in id order: an unaligned clan joins the civ (`leaning::come`, by army); a rival's clan goes
//! unaligned, marked `freed` by the civ, its leanings and gifts cleared so its old civ cannot lean it
//! straight back; the civ's own clan stays as it is. A zone's other tiles, a rival's zone over the
//! tile and a scout do nothing: only a camp standing on the tile (`Unit.home`) counts.

use std::collections::{BTreeMap, BTreeSet};

use crate::events::{By, Event, EventKind};
use crate::leaning;
use crate::units::EPS;
use crate::world::World;

/// The `win` step: see the module doc. Nothing before `Phase::Main`, nor for a civ that has fallen.
pub fn win(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let mut on: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
    for u in w.units.values() {
        if u.camp().is_some() && u.people > EPS {
            on.entry(u.home).or_default().insert(u.civ);
        }
    }
    for (tile, civs) in on {
        let mut it = civs.into_iter();
        let (Some(civ), None) = (it.next(), it.next()) else { continue };
        if w.civs[&civ].is_out() {
            continue;
        }
        let ids: Vec<u32> = w.clans.values().filter(|c| c.home == tile).map(|c| c.id).collect();
        for id in ids {
            match w.clans[&id].civ {
                None => leaning::come(w, id, civ, By::Army, false),
                Some(own) if own != civ => free(w, id, own, civ),
                Some(_) => {}
            }
        }
    }
}

/// `civ`'s army frees clan `id` from `from`: it is unaligned, marked freed by `civ`, with no leanings.
fn free(w: &mut World, id: u32, from: u32, civ: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    let home = c.home;
    c.civ = None;
    c.freed = Some(civ);
    c.leaning.clear();
    c.gifts.clear();
    c.drawn = 0;
    w.emit(Event::new(EventKind::ClanFreed, home).civ(civ).other(from).clan(id));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&civ].name.clone());
    w.note(id, format!("freed from {old} by {new}'s army standing on its home: one more turn makes it {new}'s"));
    w.note(from, format!("clan {id} freed from it by {new}'s army"));
    w.note(civ, format!("its army freed clan {id} from {old}: one more turn makes it its own"));
}
