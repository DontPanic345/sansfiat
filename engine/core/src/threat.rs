//! The threat to the led civ's capital: rival armies within `THREAT.turns` of it that together outweigh
//! the army on it. Said once as it starts (`EventKind::CapitalThreatened`), while there is still time to
//! bring an army home or raise one. Derived: nothing here is saved, and no rule reads it.

use crate::data::THREAT;
use crate::events::{Event, EventKind};
use crate::units::{self, Unit, UnitKind};
use crate::world::World;

/// The rival armies `THREAT.turns` or fewer from `civ`'s capital, with the turns each needs, soonest first;
/// empty unless their attack together is more than the defence of the civ's armies standing there.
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
    let attack: f64 = near.iter().map(|(_, u)| units::fight::might(u).0 * u.people).sum();
    if attack > guard {
        near
    } else {
        Vec::new()
    }
}

/// At a turn's end: emits the led civ's threat, unless it was already threatened within `THREAT.quiet` turns.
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
    let told = w.threatened.replace(w.turn);
    if told.is_none_or(|t| t + THREAT.quiet < w.turn) {
        w.emit(e);
    }
}
