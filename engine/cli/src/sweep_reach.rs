//! The Reach control of the sweep's led games: the retro's hand-played policy
//! (`relay/retro/m5/game/reach.py`) as a native player, and the four-way rows that set each civ's
//! Standing and place under it beside the AI's, idle's and the planner's.
//!
//! Each turn before the end it reads the starting position, as the text script does: with fewer than
//! `REACH.guard` warriors on its capital it makes one legal warrior raise (into the army at the
//! capital, else another army, else a new army at the capital), then sends the claim that
//! `outlook::claim_to` finds, joined to the current claim, if it is legal. It never marches, gifts or
//! looks at what the world will do.

use engine::data::{Fighter, REACH};
use engine::outlook;
use engine::units::UnitKind;
use engine::{Action, Order, World};

use crate::sweep_judge::MapJudged;
use crate::sweep_led::LedRun;

/// The warriors of `civ`'s armies on its capital.
fn guard(w: &World, civ: u32) -> f64 {
    let cap = w.civs[&civ].capital;
    w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.home == cap).map(|u| u.people).sum()
}

/// The raise orders the policy tries, in order: into the army at the capital, into another army by
/// unit id, then a new army at the capital.
fn raises(w: &World, civ: u32) -> Vec<Order> {
    let cap = w.civs[&civ].capital;
    let into = |id| Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: Some(id), at: None };
    let mut camps: Vec<(bool, u32)> = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp)
        .map(|u| (u.home != cap, u.id))
        .collect();
    camps.sort_unstable();
    let mut out: Vec<Order> = camps.into_iter().map(|(_, id)| into(id)).collect();
    out.push(Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at: None });
    out
}

/// One turn of the Reach player's orders for `civ`, in the order: raise, then claim. The claim is read
/// before the raise, as the text view the script reads shows both. The orders that went through are
/// returned.
pub(crate) fn orders(w: &mut World, civ: u32) -> Vec<Order> {
    let claim = outlook::claim_order(w, civ);
    let mut done = Vec::new();
    let mut act = |w: &mut World, order: Order| {
        if w.act(Action::Order { civ, order: order.clone() }).is_ok() {
            done.push(order);
        }
    };
    if guard(w, civ) < REACH.guard {
        if let Some(r) =
            raises(w, civ).into_iter().find(|r| w.validate(&Action::Order { civ, order: r.clone() }).is_ok())
        {
            act(w, r);
        }
    }
    if let Some(tiles) = claim {
        act(w, Order::Claim { tiles });
    }
    done
}

/// The four-way rows as text: a line a civ, each source's Standing, place and horizon.
pub(crate) fn print_rows(maps: &[MapJudged]) {
    println!("four-way (Standing #place @turn/why; AI = watched all-AI game at its end, idle = led no orders, piece = led by script::Auto, reach = led by the two-rule policy):");
    for m in maps {
        for g in &m.led {
            let name = m.names.get(&g.civ).map_or("?", |n| n.as_str());
            let cell = |r: &LedRun| format!("{:.4} #{} @{}/{}", r.standing, r.rank, r.turn, r.why);
            println!(
                "  {:<6} seed {:>3} #{} {:<8} AI {} | idle {} | piece {} | reach {}",
                m.size,
                m.seed,
                g.civ,
                name,
                cell(&g.ai),
                cell(&g.idle),
                cell(&g.auto),
                cell(&g.reach)
            );
        }
    }
}
