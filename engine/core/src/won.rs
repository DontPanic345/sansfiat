//! Whose a clan is by armies (`leaning.rs` is whose a clan is by leaning). At the end of a turn, a
//! civ's army standing alone on a clan's home wins every unaligned clan living there and frees every
//! rival's clan there: it goes unaligned, marked with the civ whose army freed it (`Clan.freed`), so
//! winning a rival's clan takes two turns. Only an army's own tile counts, not its zone; a tile with
//! armies of two civs, or only a scout, does nothing. A clan stays won after the army leaves.

use std::collections::{BTreeMap, BTreeSet};

use crate::events::{By, Event, EventKind};
use crate::units::EPS;
use crate::world::World;

/// The `win` step, after `claim`, so it reads the tiles after every march, fight, retreat, fall and
/// taking. For each tile where armies (with people) of exactly one civ stand, by their home, every
/// clan whose home is the tile, in id order: an unaligned clan joins the civ (`leaning::come`, by
/// `By::Army`); a rival's goes unaligned (`free`); the civ's own stays. Nothing before
/// `Phase::Main`, nor for a civ that is out.
pub fn step(w: &mut World) {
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
        let [civ] = civs.into_iter().collect::<Vec<_>>()[..] else { continue };
        if w.civs.get(&civ).is_none_or(|c| c.is_out()) {
            continue;
        }
        let ids: Vec<u32> = w.clans.values().filter(|c| c.home == tile).map(|c| c.id).collect();
        for id in ids {
            match w.clans[&id].civ {
                None => crate::leaning::come(w, id, civ, By::Army),
                Some(own) if own == civ => {}
                Some(rival) => free(w, id, civ, rival),
            }
        }
    }
}

/// `by`'s army frees clan `id` from its civ `from`: the clan goes unaligned with `freed` set to `by`,
/// its leanings and gifts cleared (so `from` can't lean it straight back) and `drawn` 0
/// (`ClanFreed`). Notes the clan and both civs.
fn free(w: &mut World, id: u32, by: u32, from: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = None;
    c.leaning.clear();
    c.gifts.clear();
    c.drawn = 0;
    c.freed = Some(by);
    let home = c.home;
    w.emit(Event::new(EventKind::ClanFreed, home).civ(by).other(from).clan(id));
    let (new, old) = (w.civs[&by].name.clone(), w.civs[&from].name.clone());
    w.note(id, format!("freed from {old} by {new}'s army on its home: one more turn of it makes it {new}'s"));
    w.note(from, format!("clan {id} is freed from it by {new}'s army on its home"));
    w.note(by, format!("its army frees clan {id} from {old}: one more turn there makes it its clan"));
}

/// How a clan came to its civ, and when it was last freed, read off the events.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Came {
    /// What brought it to the civ it last joined, and the turn: its latest `ClanJoined`, or a
    /// `ClanLeft` that took it to a new civ. `None`: it has been its civ's since founding (or its
    /// mother's).
    pub by: Option<(By, u32)>,
    /// The turn of its latest `ClanFreed`, and the civ it was freed from.
    pub freed: Option<(u32, Option<u32>)>,
}

/// Every clan's `Came`, by id, in one pass over the events.
pub fn came(w: &World) -> BTreeMap<u32, Came> {
    let mut out: BTreeMap<u32, Came> = BTreeMap::new();
    for e in &w.events {
        let Some(id) = e.clan else { continue };
        match e.kind {
            EventKind::ClanJoined => out.entry(id).or_default().by = e.by.map(|b| (b, e.turn)),
            EventKind::ClanLeft if e.other.is_some() => out.entry(id).or_default().by = e.by.map(|b| (b, e.turn)),
            EventKind::ClanFreed => out.entry(id).or_default().freed = Some((e.turn, e.other)),
            _ => {}
        }
    }
    out
}
