//! #554 QA: traders that pay the walk and offer nothing, and how far market prices run. Trade on against off.
//! Copy to engine/core/examples/qa_prices.rs; cargo run --release -p engine --example qa_prices -- medium:9 small:2
use engine::data::*;
use engine::market::weight;
use engine::{Action, Config, Phase, World};

fn main() {
    for map in std::env::args().skip(1) {
        let (size, seed) = map.split_once(':').unwrap();
        for trade in [true, false] {
            let mut w = World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), trade, ..Config::default() });
            while w.phase == Phase::Pregame {
                w.run(1);
            }
            w.act(Action::ChooseCiv { civ: None }).unwrap();
            let (mut routes, mut empty, mut market_turns, mut wild) = (0u32, 0u32, 0u32, [0u32; 2]);
            let mut max = [(0.0f64, 0u32, 0u32); 2];
            let start = w.turn;
            for _ in 0..300 {
                w.run(1);
                for c in w.clans.values() {
                    if let Some(t) = c.trading.as_ref().filter(|t| t.days > 0.0) {
                        routes += 1;
                        empty += (weight(&t.offer) <= 1e-9) as u32;
                    }
                }
                for m in w.markets.values() {
                    market_turns += 1;
                    for (k, g) in [SALT, OBSIDIAN].into_iter().enumerate() {
                        let p = m.prices[g];
                        wild[k] += (p > 100.0 || p < 0.01) as u32;
                        let far = p.max(1.0 / p);
                        if far > max[k].0 {
                            max[k] = (far, w.turn - start, m.id);
                        }
                    }
                }
            }
            println!("{map} trade={trade}: route-turns {routes} offered-nothing {empty}; market-turns {market_turns}, salt price past 100x {} obsidian {}; widest salt {:.0}x (+{} market {}), obsidian {:.0}x (+{} market {})",
                wild[0], wild[1], max[0].0, max[0].1, max[0].2, max[1].0, max[1].1, max[1].2);
        }
    }
}
