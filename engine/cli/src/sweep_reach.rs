//! The milestone 5 Reach control: guard the capital and paint the connected claim offer.

use engine::data::{Fighter, REACH};
use engine::{outlook, Action, Order, UnitKind, World};

/// Read both offers before either order acts, as the historical text player does.
pub(crate) fn orders(w: &World, civ: u32) -> Vec<Action> {
    let capital = w.civs[&civ].capital;
    let armies: Vec<_> = w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp).collect();
    let guard: f64 = armies.iter().filter(|u| u.home == capital).map(|u| u.people).sum();
    let action = |order| Action::Order { civ, order };
    let mut orders = Vec::new();
    // The capital line in the original text player prints one decimal place.
    if format!("{guard:.1}").parse::<f64>().expect("a guard's people are a number") < REACH.guard {
        let into = armies
            .iter()
            .filter(|u| u.home == capital)
            .chain(armies.iter().filter(|u| u.home != capital))
            .map(|u| Some(u.id))
            .chain(std::iter::once(None));
        if let Some(raise) = into
            .map(|into| action(Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into, at: None }))
            .find(|a| w.validate(a).is_ok())
        {
            orders.push(raise);
        }
    }
    let mut tiles = w.civs[&civ].claim.clone();
    if w.validate(&action(Order::Claim { tiles: tiles.clone() })).is_ok() {
        if let Some(to) = outlook::claim_to(w, civ) {
            tiles.extend(to.tiles);
            tiles.sort_unstable();
            tiles.dedup();
            orders.push(action(Order::Claim { tiles }));
        }
    }
    orders
}
