//! A surviving army acts on each living clan at its home after combat and claims.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::data::LEANING;
use crate::events::{By, Event, EventKind};
use crate::world::World;

/// The army civ that freed a clan, and the turn that ended with its release.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    pub by: u32,
    pub turn: u32,
}

/// A fresh turn starts without last turn's release hints.
pub(crate) fn clear_releases(w: &mut World) {
    for clan in w.clans.values_mut() {
        clan.freed = None;
    }
}

/// One assessment of each resident, in clan ID order. Several camps of one civ act together.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let mut armies: BTreeMap<usize, BTreeSet<u32>> = BTreeMap::new();
    for u in w.units.values().filter(|u| u.camp().is_some() && u.people > 0.0) {
        if w.civs.get(&u.civ).is_some_and(|c| !c.is_out()) {
            armies.entry(u.home).or_default().insert(u.civ);
        }
    }
    let residents: Vec<_> = w
        .clans
        .values()
        .filter_map(|c| {
            let here = armies.get(&c.home)?;
            if c.people <= 0.0 || here.len() != 1 {
                return None;
            }
            let by = *here.first().unwrap();
            (c.civ != Some(by)).then_some((c.id, c.civ, by))
        })
        .collect();
    for (id, from, by) in residents {
        match from {
            None => come(w, id, by, By::Army),
            Some(from) => release(w, id, from, by),
        }
    }
    crate::civs::repair(w);
}

fn release(w: &mut World, id: u32, from: u32, by: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.freed = Some(Freed { by, turn: w.turn });
    c.drawn = 0;
    let home = c.home;
    let (old, army) = (w.civs[&from].name.clone(), w.civs[&by].name.clone());
    w.emit(Event::new(EventKind::ClanFreed, home).civ(from).other(by).clan(id).by(By::Army));
    w.note(id, format!("freed from {old} by {army}'s army"));
    w.note(from, format!("clan {id} freed by {army}'s army"));
    w.note(by, format!("its army freed clan {id} from {old}"));
}

/// Clan `id` comes to civ `to` for `by`: its leaning there is at `LEANING.join` and its others are
/// cleared. An unaligned clan joins (`ClanJoined`); a civ's clan leaves it (`ClanLeft`). Notes the
/// clan and each civ.
pub(crate) fn come(w: &mut World, id: u32, to: u32, by: By) {
    let c = w.clans.get_mut(&id).unwrap();
    let (from, home) = (c.civ, c.home);
    c.civ = Some(to);
    c.freed = None;
    c.leaning = BTreeMap::from([(to, LEANING.join)]);
    c.gifts.clear();
    c.drawn = 0;
    let new = w.civs[&to].name.clone();
    let why = by.words(&new);
    w.civs.get_mut(&to).unwrap().joined += 1;
    match from {
        None => {
            w.emit(Event::new(EventKind::ClanJoined, home).civ(to).clan(id).by(by));
            w.note(id, format!("joined {new}: {why}"));
            w.note(to, format!("clan {id} joined it: {why}"));
        }
        Some(from) => {
            w.emit(Event::new(EventKind::ClanLeft, home).civ(from).other(to).clan(id).by(by));
            let old = w.civs[&from].name.clone();
            w.note(id, format!("left {old} for {new}: {why}"));
            w.note(from, format!("clan {id} left it for {new}: {why}"));
            w.note(to, format!("clan {id} left {old} and joined it: {why}"));
        }
    }
}
