//! #554 review: route-turns, empty trips, repeats after an empty trip, wild obsidian prices, hunger, Standing.
use engine::data::*;
use engine::market::weight;
use engine::{Action, Config, Phase, World};
use std::collections::BTreeMap;
fn main() {
    let turns: u32 = std::env::var("T").map_or(200, |v| v.parse().unwrap());
    for map in std::env::args().skip(1) {
        let (size, seed) = map.split_once(':').unwrap();
        for trade in [true, false] {
            if !trade && std::env::var("ON").is_ok() { continue; }
            let mut w = World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), trade, ..Config::default() });
            while w.phase == Phase::Pregame { w.run(1); }
            w.act(Action::ChooseCiv { civ: None }).unwrap();
            let (mut routes, mut empty, mut grew, mut wild, mut mt, mut starve, mut ct) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
            let mut none = 0u32;
            let mut last: BTreeMap<u32, (u32, f64)> = BTreeMap::new();
            for _ in 0..turns {
                w.run(1);
                let mut now = BTreeMap::new();
                for c in w.clans.values() {
                    ct += 1;
                    starve += c.starving as u32;
                    let Some(t) = c.trading.as_ref().filter(|t| t.days > 0.0) else { continue };
                    routes += 1;
                    if let Some(&(m, s)) = last.get(&c.id) { grew += (m == t.market && c.trade > s + 1e-9) as u32; }
                    let cap = t.days / t.cost * t.load; none += (weight(&t.offer) <= 1e-9 * cap) as u32;
                    if t.full < 0.02 { empty += 1; now.insert(c.id, (t.market, c.trade)); }
                }
                last = now;
                for m in w.markets.values() { mt += 1; wild += (m.prices[OBSIDIAN] > 100.0 || m.prices[OBSIDIAN] < 0.01) as u32; }
            }
            let all: f64 = w.clans.values().map(|c| c.people).sum();
            let mut by: BTreeMap<u32, f64> = BTreeMap::new();
            for c in w.clans.values() { if let Some(v) = c.civ { *by.entry(v).or_default() += c.people / all; } }
            let top = by.values().cloned().fold(0.0, f64::max);
            println!("{map} trade={trade} routes {routes} offered_none {none} exchanged_none {empty} grew_after_empty {grew} wild {wild}/{mt} starving {:.4} aligned {:.4} top {top:.4}", starve as f64 / ct as f64, by.values().sum::<f64>());
        }
    }
}
