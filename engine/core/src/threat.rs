//! The threat to the led civ's capital: rival armies within `THREAT.turns` of it that together outweigh
//! the army on it. Said once as it starts (`EventKind::CapitalThreatened`), while there is still time to
//! bring an army home or raise one. Derived: nothing here is saved, and no rule reads it.

use std::collections::BTreeMap;

use crate::data::THREAT;
use crate::events::{Event, EventKind};
use crate::units::{self, Unit, UnitKind};
use crate::world::World;

/// The rival armies `THREAT.turns` or fewer from `civ`'s capital, with the turns each needs, soonest first;
/// only armies whose own side can overcome the defence of the armies standing there.
pub fn on_capital(w: &World, civ: u32) -> Vec<(u32, &Unit)> {
    let Some(cap) = w.civs.get(&civ).filter(|c| !c.is_out()).map(|c| c.capital) else { return Vec::new() };
    let camps = || w.units.values().filter(|u| u.kind() == UnitKind::Camp && u.people > 0.0);
    let guard: f64 =
        camps().filter(|u| u.civ == civ && u.home == cap).map(|u| units::fight::might(u).1 * u.people).sum();
    let mut near: Vec<(u32, &Unit)> = camps()
        .filter(|u| u.civ != civ)
        .filter_map(|u| {
            let (path, _) = units::path_between(w, u.home, cap)?;
            Some((units::turns(w, &path, u.home, u.banked, u.march()), u))
        })
        .filter(|&(turns, _)| turns <= THREAT.turns)
        .collect();
    near.sort_by_key(|&(turns, u)| (turns, u.id));
    let mut attacks = BTreeMap::new();
    for (_, u) in &near {
        *attacks.entry(u.civ).or_insert(0.0) += units::fight::might(u).0 * u.people;
    }
    near.retain(|(_, u)| attacks[&u.civ] > guard);
    near
}

/// At a turn's end: emits the led civ's threat, unless it was already threatened within `THREAT.quiet` turns
/// and still has a guard.
pub fn warn(w: &mut World) {
    let Some(me) = w.player.filter(|_| w.phase.playing() && w.config.fight) else { return };
    let near = on_capital(w, me);
    let Some(&(turns, first)) = near.first() else { return };
    let people: f64 = near.iter().filter(|(_, u)| u.civ == first.civ).map(|(_, u)| u.people).sum();
    let e = Event::new(EventKind::CapitalThreatened, first.home)
        .civ(me)
        .other(first.civ)
        .unit(first.id)
        .cost(f64::from(turns))
        .amount(people);
    let empty = crate::outlook::capital_guard(w, me) <= 0.0;
    let told = w.threatened.replace((w.turn, empty));
    // Told lately, it is news again only when the last of its guard has left it.
    if told.is_none_or(|(t, was)| t + THREAT.quiet < w.turn || (empty && !was)) {
        w.emit(e);
    }
}
