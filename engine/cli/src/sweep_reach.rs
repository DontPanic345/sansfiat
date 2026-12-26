//! The historical claim-and-guard player: the two orders from the starting position.

use engine::data::{Fighter, REACH_GUARD};
use engine::{outlook, Action, Order, Phase, UnitKind, World};

pub(crate) fn orders(w: &mut World) {
    let (Phase::Main, Some(civ)) = (w.phase, w.player) else { return };
    let c = &w.civs[&civ];
    let capital = c.capital;
    let camps = w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp);
    let guard: f64 = camps.clone().filter(|u| u.home == capital).map(|u| u.people).sum();
    let raise = |into| Action::Order {
        civ,
        order: Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into, at: None },
    };
    // The historical script reads the capital line, which displays the guard to one decimal.
    let shown_guard = format!("{guard:.1}").parse::<f64>().expect("a numeric guard");
    let muster = (shown_guard < REACH_GUARD)
        .then(|| {
            camps
                .clone()
                .filter(|u| u.home == capital)
                .chain(camps.filter(|u| u.home != capital))
                .map(|u| raise(Some(u.id)))
                .chain(std::iter::once(raise(None)))
                .find(|a| w.validate(a).is_ok())
        })
        .flatten();
    let claim = outlook::claim_to(w, civ).map(|path| {
        let mut tiles = c.claim.clone();
        tiles.extend(path.tiles);
        Action::Order { civ, order: Order::Claim { tiles } }
    });
    for action in muster.into_iter().chain(claim) {
        w.act(action).expect("the Reach orders are legal from the start of the turn");
    }
}
