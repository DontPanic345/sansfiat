//! Allegiance changes at the resident's physical home after army movement and claims.
use crate::data::LEANING;
use crate::events::By;
use crate::{Event, EventKind, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Freed {
    pub by: u32,
    pub turn: u32,
}

pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    let mut armies = BTreeMap::new();
    for u in w.units.values().filter(|u| u.camp().is_some() && u.people > 0.0 && !w.civs[&u.civ].is_out()) {
        armies
            .entry(u.home)
            .and_modify(|c| {
                if *c != Some(u.civ) {
                    *c = None;
                }
            })
            .or_insert(Some(u.civ));
    }
    let ids: Vec<_> = w.clans.keys().copied().collect();
    for id in ids {
        let c = &w.clans[&id];
        let Some(Some(by)) = armies.get(&c.home).copied() else { continue };
        if c.people <= 0.0 {
            continue;
        }
        match c.civ {
            None => come(w, id, by, By::Army),
            Some(own) if own != by => release(w, id, own, by),
            _ => {}
        }
    }
}

fn release(w: &mut World, id: u32, from: u32, by: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.drawn = 0;
    c.freed = Some(Freed { by, turn: w.turn + 1 });
    let home = c.home;
    let old = w.civs[&from].name.clone();
    let new = w.civs[&by].name.clone();
    w.emit(Event::new(EventKind::ClanFreed, home).civ(from).other(by).clan(id).by(By::Army));
    w.note(id, format!("freed from {old} by {new}'s army"));
    w.note(from, format!("clan {id} freed by {new}'s army"));
    w.note(by, format!("army freed clan {id} from {old}"));
}

pub(crate) fn expire(w: &mut World) {
    for c in w.clans.values_mut() {
        if c.freed.is_some_and(|f| f.turn != w.turn) {
            c.freed = None;
        }
    }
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
