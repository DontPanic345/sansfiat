//! Whose a clan is, by armies. At the end of a turn (the `win` step, after the units and the claim
//! have moved, fought and taken), a civ's army alone on a clan's home wins it. An unaligned clan
//! there joins the civ (`ClanJoined`, by `By::Army`); a rival's goes unaligned, marked freed by the
//! civ (`ClanFreed`), and one more turn of the army there makes it the civ's. A clan of the army's
//! own civ stays as it is. Only the tile the army stands on counts, by its `home`, not its zone; a
//! tile with armies of two civs wins nothing, and a scout never wins a clan. A clan stays its civ's
//! when the army leaves.

use std::collections::BTreeMap;

use crate::events::{By, Event, EventKind};
use crate::leaning::come;
use crate::units::EPS;
use crate::world::World;

/// The `win` step. Nothing before `Phase::Main`, and nothing for a civ that is out.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    // The civs whose armies stand on each tile; an army with no people stands nowhere.
    let mut standing: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for u in w.units.values().filter(|u| u.camp().is_some() && u.actor.people > EPS) {
        let civs = standing.entry(u.home).or_default();
        if !civs.contains(&u.civ) {
            civs.push(u.civ);
        }
    }
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let home = w.clans[&id].home;
        let Some(&[civ]) = standing.get(&home).map(Vec::as_slice) else { continue };
        if w.civs[&civ].is_out() {
            continue;
        }
        match w.clans[&id].civ {
            None => come(w, id, civ, By::Army),
            Some(own) if own == civ => {}
            Some(from) => free(w, id, from, civ),
        }
    }
}

/// Clan `id`, civ `from`'s, goes unaligned, freed by civ `by`: its leanings and gifts are cleared, so
/// `from` cannot lean it back before the army's second turn. Emits `ClanFreed` and notes the clan and
/// both civs.
fn free(w: &mut World, id: u32, from: u32, by: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    let home = c.home;
    c.civ = None;
    c.leaning.clear();
    c.gifts.clear();
    c.drawn = 0;
    c.freed = Some(by);
    w.emit(Event::new(EventKind::ClanFreed, home).civ(by).other(from).clan(id));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&by].name.clone());
    let at = w.at(home);
    w.note(id, format!("freed from {old} by {new}'s army at {at}: one more turn makes it {new}'s"));
    w.note(from, format!("clan {id} was freed from it by {new}'s army at {at}"));
    w.note(by, format!("its army freed {old}'s clan {id} at {at}: one more turn makes it its own"));
}
