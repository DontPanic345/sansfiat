//! Whose a clan is by armies. At the end of a turn, on a tile where camp armies of one civ stand
//! (by `home`) and no rival's, every clan whose home is that tile changes: an unaligned one joins the
//! civ (`By::Army`); a rival's goes unaligned, marked as freed by the civ (`Clan.freed`), so winning
//! a rival's clan takes two turns; the civ's own stays. A scout wins nothing, and a zone's other
//! tiles do nothing. The `win` step runs after `claim`, so it reads the tile after every march and
//! fight.

use std::collections::BTreeMap;

use crate::events::{By, Event, EventKind};
use crate::leaning::come;
use crate::units::EPS;
use crate::world::World;

/// The tiles an army of exactly one civ stands on, with that civ.
fn held(w: &World) -> BTreeMap<usize, Option<u32>> {
    let mut at: BTreeMap<usize, Option<u32>> = BTreeMap::new();
    for u in w.units.values().filter(|u| u.camp().is_some() && u.people > EPS) {
        at.entry(u.home)
            .and_modify(|c| {
                if *c != Some(u.civ) {
                    *c = None
                }
            })
            .or_insert(Some(u.civ));
    }
    at
}

/// The `win` step: see the module.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let held = held(w);
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let (home, own) = (w.clans[&id].home, w.clans[&id].civ);
        let Some(&Some(civ)) = held.get(&home) else { continue };
        if w.civs[&civ].is_out() || own == Some(civ) {
            continue;
        }
        match own {
            None => come(w, id, civ, By::Army),
            Some(from) => free(w, id, from, civ),
        }
    }
}

/// `civ`'s army frees clan `id` from `from`: it is unaligned, its leanings and gifts gone.
fn free(w: &mut World, id: u32, from: u32, civ: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    let home = c.home;
    c.civ = None;
    c.leaning.clear();
    c.gifts.clear();
    c.drawn = 0;
    c.freed = Some(civ);
    w.emit(Event::new(EventKind::ClanFreed, home).civ(civ).other(from).clan(id));
    let (new, old) = (w.civs[&civ].name.clone(), w.civs[&from].name.clone());
    w.note(id, format!("freed from {old} by {new}'s army: one more turn makes it {new}'s"));
    w.note(civ, format!("its army freed clan {id} from {old}"));
    w.note(from, format!("clan {id} was freed from it by {new}'s army"));
}
