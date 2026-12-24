//! The scripted game: the engine's second player, run by `sansfiat digest --lead` and by the wasm
//! build's `Sim::lead_orders` (`cross-build.mjs` checks the two agree).

use crate::data::{Fighter, FEAST, FOREST, HILLS, LEANING, REACH, UNIT};
use crate::world::{Action, Phase};
use crate::{land, outlook, units, Order, World};

/// The scripted game, between turns and before each `EndTurn`. `pick` is the turn `ChooseCiv` was
/// acted, and `n` the turns since. Each order is the led civ's `Action::Order`; its camp or scout is
/// the unit it names.
///
/// 1. At `Choose`: lead the lowest civ id.
/// 2. In `Main`, at `n == 0`, if it has no camp: `Order::Raise { n: UNIT.first, kind: UnitKind::Camp }`, its
///    first army (a refusal is ignored). When `n > 0 && n.is_multiple_of(20)`: `Order::Raise { n: 1, kind: UnitKind::Camp, into, at: None }` into its army, if it has one (a refusal is ignored).
/// 3. When `n == 30`: `Order::Switches` both off; when `n == 40`: both on. When `n > 0 &&
///    n.is_multiple_of(25)`: `Order::Resupply` (a refusal is ignored).
/// 4. If the player's camp has no `dest`: `Order::Move` to the first accepted of the other civs'
///    capitals in civ id order, then its own capital.
/// 5. When `n == 60`: `Order::Disband { n: Some(1) }`, if there is a camp.
/// 6. When `n == 10`: `SetGift` twice the default (`2 × LEANING.gift_default`) and `SetFeast` twice its (`2 × FEAST.gift`); when `n == 50`:
///    `SetKeep { food: Some(5.0) }`; when `n == 70`: `SetKeep { food: None }`.
/// 7. When `n == 2`: `Order::Route` for the scout from the capital to the first forest or hills tile by
///    index seven steps out (ignored when there is none).
/// 8. When `n == 45`, if there is a camp: `Order::Move` to its own tile (it halts), then `Order::Zone`
///    over the first `people − 1` tiles of its line (the capital left out; a refusal is ignored). Rule 4
///    rests while `45 <= n < 55`, so the zone spreads and is held.
#[derive(Default)]
pub struct Lead {
    pick: Option<u32>,
}

impl Lead {
    /// Gives the scripted game's orders for the current turn, then leaves the turn to the caller.
    pub fn orders(&mut self, w: &mut World) {
        if w.phase == Phase::Choose {
            let first = w.civs.keys().next().copied();
            w.act(Action::ChooseCiv { civ: first }).expect("a civ can be chosen at the pick");
            self.pick = Some(w.turn);
        }
        let (Some(pick), Some(me)) = (self.pick, w.player) else { return };
        if w.phase != Phase::Main {
            return;
        }
        let n = w.turn - pick;
        let order = |order: Order| Action::Order { civ: me, order };
        let camp = |w: &World| units::camp(w, me).map(|u| u.id);
        let scout = |w: &World| units::scout(w, me).map(|u| u.id);
        if n == 0 && camp(w).is_none() {
            let _ = w.act(order(Order::Raise {
                n: UNIT.first,
                kind: units::UnitKind::Camp,
                fighter: Fighter::Warriors,
                into: None,
                at: None,
            }));
        }
        if n > 0 && n.is_multiple_of(20) {
            let into = camp(w);
            let _ = w.act(order(Order::Raise {
                n: 1,
                kind: units::UnitKind::Camp,
                fighter: Fighter::Warriors,
                into,
                at: None,
            }));
        }
        if let (30, Some(unit)) = (n, camp(w)) {
            let _ = w.act(order(Order::Switches { unit, forage: false, supply: false }));
        }
        if let (40, Some(unit)) = (n, camp(w)) {
            let _ = w.act(order(Order::Switches { unit, forage: true, supply: true }));
        }
        if let (true, Some(unit)) = (n > 0 && n.is_multiple_of(25), camp(w)) {
            let _ = w.act(order(Order::Resupply { unit }));
        }
        let targets: Vec<usize> = w
            .civs
            .values()
            .filter(|c| c.id != me)
            .map(|c| c.capital)
            .chain(std::iter::once(w.civs[&me].capital))
            .collect();
        if n == 2 {
            let cap = w.civs[&me].capital;
            let target = (0..w.tiles.len())
                .find(|&i| matches!(w.tiles[i].terrain, FOREST | HILLS) && land::steps(w, i, cap) == 7);
            if let (Some(to), Some(unit)) = (target, scout(w)) {
                let _ = w.act(order(Order::Route { unit, from: cap, to }));
            }
        }
        if let Some(unit) = camp(w)
            .filter(|&id| w.units[&id].camp().is_some_and(|c| c.dest.is_none()))
            .filter(|_| !(45..55).contains(&n))
        {
            for &to in &targets {
                if w.act(order(Order::Move { unit, to })).is_ok() {
                    break;
                }
            }
        }
        if n == 45 {
            if let Some((id, home, people)) = units::camp(w, me).map(|u| (u.id, u.home, u.people)) {
                let _ = w.act(order(Order::Move { unit: id, to: home }));
                if let Some((path, _, _)) = units::line(w, id) {
                    let capital = w.civs[&me].capital;
                    let k = (people as usize).saturating_sub(1);
                    let tiles: Vec<usize> = path.into_iter().filter(|&t| t != capital).take(k).collect();
                    let _ = w.act(order(Order::Zone { unit: id, tiles }));
                }
            }
        }
        if let (60, Some(unit)) = (n, camp(w)) {
            let _ = w.act(order(Order::Disband { unit, n: Some(1), fighter: None }));
        }
        if n == 10 {
            let _ = w.act(Action::SetGift { food: 2.0 * LEANING.gift_default });
            let _ = w.act(Action::SetFeast { beer: 2.0 * FEAST.gift });
        }
        if n == 50 {
            let _ = w.act(Action::SetKeep { food: Some(5.0) });
        }
        if n == 70 {
            let _ = w.act(Action::SetKeep { food: None });
        }
    }
}

/// The automatic player: a led civ played by the planner (`units::plan`), every decision given
/// through `World::act` as a player's is, so it is logged and a save of its game replays. The judge
/// leads each civ with it beside the idle control.
pub struct Auto;

impl Auto {
    /// Gives the led civ's orders for the current turn, then leaves the turn to the caller. Nothing
    /// before the pick, when watching, or after the end.
    pub fn orders(w: &mut World) {
        let (Phase::Main, Some(me)) = (w.phase, w.player) else { return };
        units::plan(w, me, &mut |w, civ, d| match d {
            units::Decision::Order(order) => w.act(Action::Order { civ, order }),
            units::Decision::Gift(food) => w.act(Action::SetGift { food }),
        });
    }
}

/// The offers one batch of views makes a civ, each kind's first match: what the M5 script reads off
/// the text view, read from the world instead (`Offers::read`).
#[derive(Clone, Debug, Default, PartialEq)]
struct Offers {
    /// The first positive capital guard, as the capital line displays it (one decimal).
    guard: Option<f64>,
    /// The first army warriors can be raised into.
    into: Option<u32>,
    /// Whether a new army of warriors at the capital is offered.
    new_army: bool,
    /// The first claim in reach: the claim's tiles with the claim-in-reach's tiles, sorted, in full.
    claim: Option<Vec<usize>>,
}

impl Offers {
    /// Reads what `w` offers `me` now into each kind not yet read. Gated as the text view gates its
    /// legal list (`cli/src/view.rs`, `view_land.rs`): the claim only when the current claim holds.
    fn read(&mut self, w: &World, me: u32) {
        if w.phase != Phase::Main || !w.civs.get(&me).is_some_and(|c| !c.is_out()) {
            return;
        }
        if self.guard.is_none() {
            let g = outlook::capital_guard(w, me);
            if g > 0.0 {
                self.guard = Some(format!("{g:.1}").parse().expect("a formatted number reads back"));
            }
        }
        let raise = |into: Option<u32>| Order::Raise {
            n: 1,
            kind: units::UnitKind::Camp,
            fighter: Fighter::Warriors,
            into,
            at: None,
        };
        let offered = |o: Order| w.validate(&Action::Order { civ: me, order: o }).is_ok();
        if self.into.is_none() {
            self.into = w
                .units
                .values()
                .filter(|u| u.civ == me && u.kind() == units::UnitKind::Camp)
                .map(|u| u.id)
                .find(|&id| offered(raise(Some(id))));
        }
        self.new_army |= offered(raise(None));
        if self.claim.is_none() {
            let claimed = w.civs[&me].claim.clone();
            if offered(Order::Claim { tiles: claimed.clone() }) {
                if let Some(to) = outlook::claim_to(w, me) {
                    let mut all = claimed;
                    all.extend(&to.tiles);
                    all.sort_unstable();
                    all.dedup();
                    self.claim = Some(all);
                }
            }
        }
    }
}

/// The M5 Reach script as a player of its own (`relay/retro/m5/game/reach.py`): the retro's
/// two-rule player, kept as measured. Each turn it reads the batch the last turn's views made (the
/// world before its orders, after each accepted order, and after End turn), then gives: one warrior
/// raised into the first army offered in that batch when the capital holds under `REACH.guard`
/// (else a new army at the capital, if offered), then the first claim in reach offered, as it was
/// offered, even if the world has moved on since. A refused order changes nothing.
#[derive(Default)]
pub struct Reach {
    /// The offers the last turn's views made, which the next turn's orders read first.
    last: Offers,
}

impl Reach {
    /// Gives the Reach player's orders for the current turn, then leaves the turn to the caller.
    /// Nothing before the pick, or after the end.
    pub fn orders(&mut self, w: &mut World) {
        let (Phase::Main, Some(me)) = (w.phase, w.player) else { return };
        let mut batch = self.last.clone();
        batch.read(w, me);
        let mut this = Offers::default();
        this.read(w, me);
        if batch.guard.unwrap_or(0.0) < REACH.guard {
            let order = match (batch.into, batch.new_army) {
                (Some(id), _) => Some(Order::Raise {
                    n: 1,
                    kind: units::UnitKind::Camp,
                    fighter: Fighter::Warriors,
                    into: Some(id),
                    at: None,
                }),
                (None, true) => Some(Order::Raise {
                    n: 1,
                    kind: units::UnitKind::Camp,
                    fighter: Fighter::Warriors,
                    into: None,
                    at: None,
                }),
                (None, false) => None,
            };
            if let Some(order) = order {
                let _ = w.act(Action::Order { civ: me, order });
                this.read(w, me);
            }
        }
        if let Some(tiles) = batch.claim {
            let _ = w.act(Action::Order { civ: me, order: Order::Claim { tiles } });
            this.read(w, me);
        }
        self.last = this;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Config, Phase};

    /// The small map at the pick, its first civ chosen and its first turn's world ready for orders.
    fn small() -> World {
        let mut w = World::new(Config { seed: 2, radius: 16, ..Config::default() });
        while w.phase != Phase::Choose {
            w.act(Action::EndTurn).unwrap();
        }
        let first = *w.civs.keys().next().expect("a civ");
        w.act(Action::ChooseCiv { civ: Some(first) }).expect("a civ can be led at the pick");
        w
    }

    /// The lagged claim: a claim the batch read before the world moved on is still the one sent.
    /// The world takes the claim, so a fresh read no longer offers it, but the batch keeps it.
    #[test]
    fn a_batch_keeps_the_claim_it_read_after_the_world_moves_on() {
        let mut w = small();
        let me = w.player.expect("a led civ");
        let mut read = Offers::default();
        read.read(&w, me);
        let claim = read.claim.clone().expect("the pick offers a claim in reach on small 2");
        w.act(Action::Order { civ: me, order: Order::Claim { tiles: claim.clone() } })
            .expect("the offered claim is accepted");
        let mut batch = read.clone();
        batch.read(&w, me);
        assert_eq!(batch.claim, Some(claim.clone()), "the batch keeps the claim it read first");
        let mut now = Offers::default();
        now.read(&w, me);
        assert_ne!(now.claim, Some(claim), "the world no longer offers the same claim");
    }
}
