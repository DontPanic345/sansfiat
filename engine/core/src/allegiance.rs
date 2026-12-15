//! Whose a clan is, by the army on its home. At the end of a playing turn, after the units have
//! marched and fought and the claim has settled, each living clan is read against the camps that
//! stand on its home tile: when the camps there are all of one civ, that civ acts on the clan once
//! (`step`). An unaligned clan joins it; a rival's is freed; its own stays. Camps of two civs on the
//! tile, no camp, or only a scout, change nothing. Land does not enter: the tile's owner and the
//! rest of an army's zone count for nothing. Leaning (`leaning.rs`) is the other way a clan joins.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::events::{By, Event, EventKind};
use crate::leaning::come;
use crate::world::World;

/// Who freed a clan, and the turn that ended when they did. It lasts that turn only: the next
/// `step` clears it, as does a join.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    pub civ: u32,
    pub turn: u32,
}

/// The civ that freed clan `id` in the turn that has just ended, while it is still the news: `None`
/// for a clan that was never freed by an army, was freed earlier, or has joined a civ since.
pub fn freed_by(w: &World, id: u32) -> Option<u32> {
    let c = w.clans.get(&id)?;
    let f = c.freed.filter(|f| f.turn + 1 >= w.turn)?;
    c.civ.is_none().then_some(f.civ)
}

/// The civs whose camps stand on each tile at this moment: a camp with people, of a civ that has not
/// fallen, on its own tile. A scout is not a camp, and a camp's zone is not its tile.
pub fn occupiers(w: &World) -> BTreeMap<usize, BTreeSet<u32>> {
    let mut out: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
    for u in w.units.values() {
        if u.camp().is_some() && u.people > 1e-9 && w.civs.get(&u.civ).is_some_and(|c| !c.is_out()) {
            out.entry(u.home).or_default().insert(u.civ);
        }
    }
    out
}

/// The `allegiance` step, after `claim`: every clan in id order, once, from its owner as it stands.
/// A free clan on a home where one civ's army stands alone joins that civ (`By::Army`); a clan of
/// another civ there is freed (`ClanFreed`, civ `None`, its leanings kept, `freed` set), and the
/// army that freed it wins it the next turn it is still alone there, or any later turn. Nothing
/// before `Phase::Main`.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let turn = w.turn;
    for c in w.clans.values_mut() {
        if c.freed.is_some_and(|f| f.turn < turn) {
            c.freed = None;
        }
    }
    let on = occupiers(w);
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let c = &w.clans[&id];
        let Some(civs) = on.get(&c.home).filter(|s| s.len() == 1 && c.people > 0.0) else { continue };
        let (home, owner, army) = (c.home, c.civ, *civs.iter().next().unwrap());
        match owner {
            None => come(w, id, army, By::Army),
            Some(a) if a == army => {}
            Some(from) => free(w, id, from, army, home),
        }
    }
}

/// Army civ `by` frees clan `id` of civ `from`: it is unaligned, its leaning and gifts stay as they
/// were, its run of drawn turns goes, and `freed` names `by` for this turn.
fn free(w: &mut World, id: u32, from: u32, by: u32, home: usize) {
    let turn = w.turn;
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.drawn = 0;
    c.freed = Some(Freed { civ: by, turn });
    w.emit(Event::new(EventKind::ClanFreed, home).civ(from).other(by).clan(id).by(By::Army));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&by].name.clone());
    w.note(id, format!("freed from {old}: {new}'s army stands alone on its home"));
    w.note(from, format!("clan {id} was freed by {new}'s army standing alone on its home"));
    w.note(by, format!("freed clan {id} of {old}: it wins it if its army stays alone there"));
}
