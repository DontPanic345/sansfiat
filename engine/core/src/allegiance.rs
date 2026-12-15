//! Whose a clan is, by the army on its home. Once a turn, after `units` and `claim`, each camp with
//! people stands on one tile; a tile with the camps of exactly one live civ acts on every clan
//! living there, one transition each from the owner it has: an unaligned clan joins that civ, a
//! rival's clan is freed (unaligned), the civ's own stays. Scouts, a zone beyond the tile, the
//! tile's land owner and the stack's size count for nothing. Leaning stays as it was: a freed clan
//! is an ordinary unaligned clan at the next `lean` step.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::events::{By, Event, EventKind};
use crate::leaning::come;
use crate::world::World;

/// Who freed a clan, and the turn that was completed when it did.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    pub by: u32,
    pub turn: u32,
}

/// The civ that freed clan `id` on the turn just completed: shown for that one turn.
pub fn freed_by(w: &World, id: u32) -> Option<u32> {
    w.clans.get(&id)?.freed.filter(|f| f.turn + 1 == w.turn).map(|f| f.by)
}

/// The civs with a camp of people on each tile, from civs that are not out.
fn armies(w: &World) -> BTreeMap<usize, BTreeSet<u32>> {
    let mut at: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
    for u in w.units.values() {
        if u.camp().is_some() && u.people > crate::units::EPS && w.civs.get(&u.civ).is_some_and(|c| !c.is_out()) {
            at.entry(u.home).or_default().insert(u.civ);
        }
    }
    at
}

/// The `allegiance` step: clans in id order, each resolved once against the armies at its home.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let at = armies(w);
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let c = w.clans.get_mut(&id).unwrap();
        if c.freed.is_some_and(|f| f.turn != w.turn) {
            c.freed = None;
        }
        let (home, own, people) = (c.home, c.civ, c.people);
        let Some(civs) = at.get(&home).filter(|s| s.len() == 1 && people > crate::units::EPS) else { continue };
        let army = *civs.iter().next().unwrap();
        match own {
            None => come(w, id, army, By::Army, false),
            Some(o) if o == army => {}
            Some(o) => free(w, id, o, army),
        }
    }
}

/// `army`'s civ frees clan `id` from civ `from`: it is unaligned, its leaning and gifts kept, its
/// run of defecting turns cleared.
fn free(w: &mut World, id: u32, from: u32, army: u32) {
    let turn = w.turn;
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.drawn = 0;
    c.freed = Some(Freed { by: army, turn });
    let home = c.home;
    w.emit(Event::new(EventKind::ClanFreed, home).civ(from).other(army).clan(id).by(By::Army));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&army].name.clone());
    w.note(id, format!("freed from {old} by {new}'s army: stay alone another end to win it"));
    w.note(from, format!("clan {id} was freed from it by {new}'s army"));
    w.note(army, format!("freed clan {id} from {old}"));
}
