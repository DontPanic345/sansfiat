//! Pack animals: the one rule for what a person carries with animals to lead (`carries`), which the
//! line, the pack and the pay read through `Actor::carry` and a clan's festival walk through
//! `Clan::carry`; and an army's turn with its animals (`load`). An army's animals are `Actor.beasts`:
//! nothing eats, levies or trades them. `Config.pack` off is the control.

use crate::actors::Carrier;
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::ledger;
use crate::settle;
use crate::units::{self, EPS};
use crate::world::World;

/// What one person of `by`'s kind carries where `people` lead `animals`: `PACK.loads` more loads and
/// `PACK.deep` more pack for each animal a person, up to `PACK.each`.
pub fn carries(by: Carrier, animals: f64, people: f64) -> Carry {
    let base = by.base();
    let b = if people > 0.0 { (animals / people).min(PACK.each) } else { 0.0 };
    Carry { load: base.load * (1.0 + PACK.loads * b), pack: base.pack * (1.0 + PACK.deep * b) }
}

/// The days a turn keeping `animals` takes, at the herd's own rate.
pub fn keeping(animals: f64) -> f64 {
    animals / HERD.tend
}

/// The days a turn unit `unit`'s animals save it: a turn of its food on its line with a bare load,
/// less with theirs. 0 where it stands on its store or has no line.
pub fn saves(w: &World, unit: u32) -> f64 {
    let Some(u) = w.units.get(&unit) else { return 0.0 };
    let Some((_, cost, _)) = units::line(w, unit) else { return 0.0 };
    u.eats() * cost * (1.0 / Carrier::Warrior.base().load - 1.0 / u.carry(Carrier::Warrior).load)
}

/// An army's turn with its animals, before its line is read. Some wear out. Then, with a line open to
/// a store of its civ (never a stall), an army told to pack takes animals from that store, up to
/// `PACK.each` a person; one told not to puts all of its own there, as food. They walk, so bringing
/// them takes no labour.
pub(crate) fn load(w: &mut World, id: u32) {
    if !w.config.pack {
        return;
    }
    let Some(u) = w.units.get_mut(&id) else { return };
    u.actor.beasts *= 1.0 - PACK.wear;
    let (civ, home, had, people, eats) = (u.civ, u.home, u.beasts, u.people, u.eats());
    let on = u.camp().is_some_and(|c| c.packs);
    if !on && had <= 0.0 {
        return;
    }
    let Some((path, _, carry)) = units::store_line(w, id) else { return };
    if carry + EPS < eats {
        return;
    }
    let end = path.last().copied().unwrap_or(home);
    let Some(held) = settle::store(w, civ, end).map(|s| s.store[ANIMALS]) else { return };
    let moved = if on { (PACK.each * people - had).max(0.0).min(held) } else { -had };
    ledger::with(w, civ, end, ledger::Cause::Animals, |a| a.store[ANIMALS] -= moved);
    w.units.get_mut(&id).expect("the army").actor.beasts += moved;
    if !on {
        w.note(id, format!("sent {had:.1} pack animals back to the store"));
    } else if had <= 0.0 && moved > 0.0 {
        w.note(id, format!("took {moved:.1} pack animals from the store"));
        w.emit(Event::new(EventKind::PackAnimals, home).civ(civ).unit(id));
    }
}

/// Why army `id`, told to pack, leads no animals: the reason `load` took none, or `None` when it leads
/// some, isn't told to, or takes them as the turn ends.
pub fn why_none(w: &World, id: u32) -> Option<&'static str> {
    let u = w.units.get(&id)?;
    if !u.camp().is_some_and(|c| c.packs) || u.beasts >= 0.05 {
        return None;
    }
    if !w.config.pack {
        return Some("pack animals are off in this game");
    }
    let Some((path, _, carry)) = units::store_line(w, id) else {
        return Some("its line is cut: no store can send animals");
    };
    if carry + EPS < u.eats() {
        return Some("its line can't carry a turn's food, so no animals walk to it");
    }
    let end = path.last().copied().unwrap_or(u.home);
    let held = settle::store(w, u.civ, end).map_or(0.0, |s| s.store[ANIMALS]);
    (held <= EPS).then_some("no animals in the store")
}
