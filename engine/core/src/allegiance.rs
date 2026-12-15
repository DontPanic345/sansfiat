//! Whose a clan is, by the army at its home. At the end of a playing turn (the `allegiance` step,
//! after `units` and `claim`) each clan whose home holds the camps of exactly one civ is acted on
//! once: an unaligned clan joins that civ (`By::Army`), a rival's clan is freed (`ClanFreed`, with
//! a `Freed` marker for the turn), and the civ's own clan stays. Camps of two civs, scouts, a zone
//! and the owner of the tile act on nobody. A civ that has fallen has no army that acts.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::events::{Event, EventKind};
use crate::leaning::come;
use crate::units::EPS;
use crate::world::World;

/// Who freed a clan, and the turn it was done (the turn counter's value while the step ran). It
/// shows for the one completed turn, until the next `allegiance` step or the clan's joining.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    pub by: u32,
    pub turn: u32,
}

/// The civs with a camp of living people on each tile, in id order.
pub fn presence(w: &World) -> BTreeMap<usize, BTreeSet<u32>> {
    let mut at: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
    for u in w.units.values() {
        if u.camp().is_some() && u.people > EPS && w.civs.get(&u.civ).is_some_and(|c| !c.is_out()) {
            at.entry(u.home).or_default().insert(u.civ);
        }
    }
    at
}

/// The civ whose camps alone stand on `tile`, if any.
pub fn sole_civ(w: &World, tile: usize) -> Option<u32> {
    let civs = presence(w).remove(&tile)?;
    (civs.len() == 1).then(|| *civs.first().unwrap())
}

/// The freed marker of clan `id` for the turn the view shows: set by the turn just completed.
pub fn freed(w: &World, id: u32) -> Option<Freed> {
    w.clans.get(&id)?.freed.filter(|f| f.turn + 1 == w.turn)
}

/// The `allegiance` step: clears last turn's markers, then reads each tile's sole civ once and
/// applies one transition to each living clan whose home it is, in clan id order. Nothing before
/// `Phase::Main`.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    for c in w.clans.values_mut() {
        c.freed = None;
    }
    let at = presence(w);
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let (home, people, owner) = {
            let c = &w.clans[&id];
            (c.home, c.people, c.civ)
        };
        let Some(civs) = at.get(&home).filter(|s| s.len() == 1 && people > EPS) else { continue };
        let a = *civs.first().unwrap();
        let unit = w
            .units
            .values()
            .find(|u| u.civ == a && u.camp().is_some() && u.home == home && u.people > EPS)
            .map(|u| u.id);
        match owner {
            None => {
                come(w, id, a, crate::events::By::Army);
                if let Some(e) = w.events.last_mut().filter(|e| e.kind == EventKind::ClanJoined && e.clan == Some(id)) {
                    e.unit = unit;
                }
            }
            Some(b) if b != a => free(w, id, b, a, unit),
            Some(_) => {}
        }
    }
}

/// Clan `id` of `from` is freed by `by`'s army `unit`: unaligned, its leanings kept, its run of
/// drawn turns cleared, and marked. If it was `from`'s own clan, `from` passes that on (`civs`).
fn free(w: &mut World, id: u32, from: u32, by: u32, unit: Option<u32>) {
    let turn = w.turn;
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.drawn = 0;
    c.freed = Some(Freed { by, turn });
    let home = c.home;
    w.emit(Event::new(EventKind::ClanFreed, home).civ(from).other(by).clan(id).unit(unit));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&by].name.clone());
    w.note(id, format!("freed from {old} by {new}'s army at its home: unaligned"));
    w.note(from, format!("clan {id} was freed from it by {new}'s army at its home"));
    w.note(by, format!("its army freed clan {id} from {old}: stay another turn to win it"));
}
