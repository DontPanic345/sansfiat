//! The Reach player the judge leads a civ with: the m5 retro's claim-and-guard policy
//! (`relay/retro/m5/game/reach.py`) through `World::act`, as the led player's door.
//!
//! Each turn it reads the starting position, then: with fewer than `REACH.guard` warriors at its
//! capital it tries one legal warrior raise, into the capital army when there is one; then it sends
//! the claim that joins the nearest clan home in reach (`outlook::reach_claim`). No marching, gifts
//! or oracle.

use engine::data::Fighter;
use engine::data::REACH;
use engine::outlook::reach_claim;
use engine::units::UnitKind;
use engine::{Action, Order, Phase, World};

/// The orders Reach gives the led civ this turn, in the order it gives them: raise, then claim.
pub(crate) fn plan(w: &World) -> Vec<Order> {
    let (Phase::Main, Some(me)) = (w.phase, w.player) else { return Vec::new() };
    let Some(c) = w.civs.get(&me) else { return Vec::new() };
    let cap = c.capital;
    let guard: f64 = camps(w, me).filter(|u| u.home == cap).map(|u| u.people).sum();
    let claim = reach_claim(w, me);
    let mut out = Vec::new();
    if guard < REACH.guard {
        let raise = |into| Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into, at: None };
        let into = camps(w, me).find(|u| u.home == cap).map(|u| u.id);
        let ok = |o: &Order| w.validate(&Action::Order { civ: me, order: o.clone() }).is_ok();
        if let Some(o) = into.map(|id| raise(Some(id))).filter(ok) {
            out.push(o);
        } else if ok(&raise(None)) {
            out.push(raise(None));
        }
    }
    out.extend(claim.map(|tiles| Order::Claim { tiles }));
    out
}

fn camps(w: &World, me: u32) -> impl Iterator<Item = &engine::units::Unit> {
    w.units.values().filter(move |u| u.civ == me && u.kind() == UnitKind::Camp)
}

/// Gives the orders of `plan`; a refusal is passed over as the script's would be.
pub(crate) fn orders(w: &mut World) {
    let Some(me) = w.player else { return };
    for order in plan(w) {
        let _ = w.act(Action::Order { civ: me, order });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::retro::to_pick;
    use engine::{Config, Phase};

    /// Red on small 2 from the pick: the opening is a raise into a new army, then the claim when a home is in reach.
    #[test]
    fn opening_on_small_2() {
        let mut w = to_pick(Config { seed: 2, radius: 16, ..Config::default() });
        let red = *w.civs.keys().next().unwrap();
        w.act(Action::ChooseCiv { civ: Some(red) }).unwrap();
        let plan = plan(&w);
        eprintln!("opening: {}", serde_json::to_string(&plan).unwrap());
        assert!(matches!(plan.first(), Some(Order::Raise { n: 1, into: None, .. })), "{plan:?}");
        assert!(plan.iter().skip(1).all(|o| matches!(o, Order::Claim { .. })));
        let before = w.civs[&red].claim.len();
        orders(&mut w);
        let after = w.civs[&red].claim.len();
        eprintln!("claim {before} -> {after}, units {}", w.units.values().filter(|u| u.civ == red).count());
        w.act(Action::EndTurn).unwrap();
        let again = plan_after(&w);
        eprintln!("next: {again}");
    }

    /// Not a check: `REACH_TRACE=seed,civ,turns,out` plays Reach to `turns` after the pick, writes the
    /// lines it gave (`play --game` input) to `out` and a bounded trace to stderr.
    #[test]
    #[ignore]
    fn trace() {
        let spec = std::env::var("REACH_TRACE").expect("REACH_TRACE=seed,civ,turns,out");
        let f: Vec<&str> = spec.split(',').collect();
        let (seed, k, turns): (u32, usize, u32) = (f[0].parse().unwrap(), f[1].parse().unwrap(), f[2].parse().unwrap());
        let mut w = to_pick(Config { seed, radius: 16, ..Config::default() });
        let me = *w.civs.keys().nth(k - 1).unwrap();
        w.act(Action::ChooseCiv { civ: Some(me) }).unwrap();
        let pick = w.turn;
        let mut lines = String::new();
        let mut seen = w.log.len();
        while w.turn < pick + turns && !matches!(w.phase, Phase::Over(_)) {
            let t = w.turn - pick;
            for o in plan(&w) {
                let ok = w.act(Action::Order { civ: me, order: o.clone() }).is_ok();
                let j = serde_json::to_string(&o).unwrap();
                lines += &format!("{j}\n");
                let j = if j.len() > 90 { format!("{}…", &j[..90]) } else { j };
                eprintln!("+{t} order {j} ok={ok}");
            }
            lines += "end\n";
            w.act(Action::EndTurn).unwrap();
            let c = &w.civs[&me];
            let mine = w.clans.values().filter(|k| k.civ == Some(me)).count();
            let people: f64 = w.clans.values().filter(|k| k.civ == Some(me)).map(|k| k.people).sum();
            let armies: Vec<String> = w
                .units
                .values()
                .filter(|u| u.civ == me && u.kind() == UnitKind::Camp)
                .map(|u| format!("{}@{}:{:.1}", u.id, u.home, u.people))
                .collect();
            let rivals_home = w
                .clans
                .values()
                .filter(|k| k.civ.is_some_and(|o| o != me) && !w.civs[&k.civ.unwrap()].is_out())
                .filter(|k| k.home != w.civs[&k.civ.unwrap()].capital)
                .count();
            let threatened = w
                .clans
                .values()
                .filter(|k| k.civ == Some(me))
                .filter(|k| w.units.values().any(|u| u.civ != me && u.kind() == UnitKind::Camp && u.home == k.home))
                .count();
            eprintln!(
                "+{} claim {} clans {} people {:.1} armies [{}] rival-noncapital-homes {} own-homes-under-rival-army {} cap {}",
                t + 1, c.claim.len(), mine, people, armies.join(" "), rivals_home, threatened, c.capital
            );
            let n = w.log.len();
            let _ = (seen, n);
            seen = n;
        }
        std::fs::write(f[3], lines).unwrap();
    }

    fn plan_after(w: &World) -> String {
        serde_json::to_string(&plan(w)).unwrap()
    }
}
