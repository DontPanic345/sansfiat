//! choice SEED CIV_INDEX SIZE SCHED…: a led civ with 4+ warriors; SCHED "4" or "4x20,0x15,8x25": the beer gift, turn by turn ("off": no beer).
use engine::data::*; use engine::{units, Action, Config, Order, Phase, UnitKind, World};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, k, size) = (a[1].parse().unwrap(), a[2].parse::<usize>().unwrap(), &a[3]);
    let every: u32 = std::env::var("EVERY").map_or(3, |x| x.parse().unwrap());
    let mut base = World::new(Config { seed, radius: size_radius(size).unwrap(), ..Config::default() });
    while base.phase == Phase::Pregame { base.run(1); }
    let me = *base.civs.keys().nth(k).unwrap();
    for set in &a[4..] {
        let mut w = base.clone(); w.config.beer = set != "off"; w.act(Action::ChooseCiv { civ: Some(me) }).unwrap(); let pick = w.turn;
        let mut plan: Vec<f64> = vec![];
        if set != "off" { for p in set.split(',') { let (g, n) = p.split_once('x').unwrap_or((p, "60")); for _ in 0..n.parse().unwrap() { plan.push(g.parse().unwrap()) } } }
        let (cap, m) = (w.civs[&me].capital, w.civs[&me].market);
        println!("== {set}: {} {me} capital {cap}", w.civs[&me].name);
        let mut was: std::collections::BTreeMap<u32, u32> = Default::default();
        while w.turn < pick + 80 && !w.civs[&me].is_out() && !matches!(w.phase, Phase::Over(_)) {
            let t = w.turn - pick;
            if let Some(g) = plan.get(t as usize).or(plan.last()) { w.act(Action::SetFeast { beer: *g }).unwrap(); }
            let army = units::camp(&w, me).map(|u| (u.id, u.people));
            if army.map_or(0.0, |a| a.1) < 5.0 { let order = Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: army.map(|a| a.0), at: None }; let _ = w.act(Action::Order { civ: me, order }); }
            w.act(Action::EndTurn).unwrap();
            let t = t + 1;
            let now: Vec<_> = w.clans.values().filter(|c| c.market == Some(m)).collect();
            let new = now.iter().filter(|c| !was.contains_key(&c.id)).count(); let gone = was.keys().filter(|i| w.clans.get(i).is_none_or(|c| c.market != Some(m))).count();
            let homes: Vec<_> = w.clans.values().filter(|c| c.home == cap).collect();
            let all = w.clans.len() as f64; let st = w.clans.values().filter(|c| c.starving).count() as f64 / all * 100.0;
            let others: Vec<String> = w.civs.values().filter(|c| c.id != me).map(|c| format!("{}{} f{:.2}/{}", c.name, if c.is_out() { "✝" } else { "" }, w.markets.get(&c.market).map_or(0.0, |m| m.feast), w.clans.values().filter(|k| k.market == Some(c.market)).count())).collect();
            if t % every == 0 { let mk = &w.markets[&m]; println!("+{t:<2} gift {:<4} store {:5.1} feast {:.2} at {:<2} (+{new} -{gone}) mine {:<2} starving {} walk {:.1} | homes {:<2} starving {} town {} | food {:.1} | all starving {st:.1}% | {}", w.civs[&me].beer, w.civs[&me].store[BEER], mk.feast, now.len(), now.iter().filter(|c| c.civ == Some(me)).count(), now.iter().filter(|c| c.starving).count(), now.iter().map(|c| c.routes.iter().map(|r| r.cost).sum::<f64>()).sum::<f64>() / DAY / now.len().max(1) as f64, homes.len(), homes.iter().filter(|c| c.starving).count(), engine::towns::towns(&w).iter().any(|t| t.tile == cap), (0..N).filter(|&g| GOOD[g].eaten).map(|g| w.civs[&me].store[g]).sum::<f64>(), others.join(", ")); }
            was = now.iter().map(|c| (c.id, 0)).collect();
        }
        println!("end +{} out {}", w.turn - pick, w.civs[&me].is_out());
    }
}
