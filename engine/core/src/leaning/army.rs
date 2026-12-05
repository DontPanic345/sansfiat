//! Armies win clans. The `win` step, after `claim`: where exactly one civ has surviving army people
//! on a clan's home, that civ wins the clan. An unaligned clan joins it (`By::Army`); a rival's clan
//! is freed, and becomes unaligned, marked `Freed` with who freed it and from whom. A freed clan's
//! next resolution comes after occupation: a sole army wins it, else the market rule does
//! (`join_lean`), as for any unaligned clan.

use serde::{Deserialize, Serialize};

use std::collections::{BTreeMap, BTreeSet};

use super::{come, join_lean};
use crate::civs;
use crate::events::{By, Event, EventKind};
use crate::units::EPS;
use crate::world::World;

/// A clan freed from a rival by an army: who freed it, the civ it was freed from, and the turn it
/// was freed (the turn's end). A marker of provenance only: it gives no right and no countdown, and
/// a join by any route clears it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    pub by: u32,
    pub from: u32,
    pub turn: u32,
}

/// The `win` step. With fighting on and the game played, each clan on a home that holds the army
/// people of exactly one civ is resolved by that civ, in id order: an unaligned clan joins it (`come`,
/// `By::Army`), a rival's clan is freed (`release`), its own stays. Two civs on a home block one
/// another, and a zone alone does nothing; scouts never count. A freed, still unaligned clan then
/// joins by the market rule (`join_lean`), after occupation, once its release is a turn old.
pub fn win(w: &mut World) {
    if !w.phase.playing() || !w.config.fight {
        return;
    }
    let mut camps: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
    for u in w.units.values() {
        if u.camp().is_some() && u.people > EPS && w.civs.get(&u.civ).is_some_and(|c| !c.is_out()) {
            camps.entry(u.home).or_default().insert(u.civ);
        }
    }
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let (home, own, freed) = {
            let c = &w.clans[&id];
            (c.home, c.civ, c.freed)
        };
        let sole = camps.get(&home).filter(|s| s.len() == 1).and_then(|s| s.first().copied());
        match (own, sole) {
            (None, Some(by)) => come(w, id, by, By::Army, false),
            (None, None) if freed.is_some_and(|f| f.turn < w.turn) => join_lean(w, id),
            (Some(from), Some(by)) if from != by => release(w, id, from, by),
            _ => {}
        }
    }
    civs::repair(w);
}

/// Clan `id`, a rival's (`from`), is freed by `by`'s army on its home: it is unaligned with its
/// leanings and gifts kept and its drawn run reset, its freed record set, and `ClanFreed` emitted
/// (`from` is its civ there, `other` the freeing civ). Notes the clan and both civs.
fn release(w: &mut World, id: u32, from: u32, by: u32) {
    let turn = w.turn;
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.drawn = 0;
    c.freed = Some(Freed { by, from, turn });
    let home = c.home;
    w.emit(Event::new(EventKind::ClanFreed, home).clan(id).civ(from).other(by));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&by].name.clone());
    let at = w.at(home);
    w.note(id, format!("freed from {old} by {new}'s army at {at}"));
    w.note(by, format!("its army freed clan {id} from {old} at {at}"));
    w.note(from, format!("clan {id} was freed from it by {new}'s army at {at}"));
}
