//! Run as an example in engine/core on 263a1d2 with the two #554 probe patches.
use engine::data::{size_radius, OBSIDIAN};
use engine::judge::Watch;
use engine::market::weight;
use engine::{Action, Config, Phase, World};
use std::collections::BTreeSet;

fn main() {
    for (size, seed) in [
        ("small", 2),
        ("small", 3),
        ("small", 6),
        ("small", 9),
        ("medium", 8),
        ("medium", 9),
        ("large", 8),
    ] {
        for trade in [false, true] {
            let mut w = World::new(Config {
                seed,
                radius: size_radius(size).unwrap(),
                trade,
                ..Config::default()
            });
            while w.phase == Phase::Pregame {
                w.run(1);
            }
            w.act(Action::ChooseCiv { civ: None }).unwrap();
            let mut watch = Watch::new(&w);
            let mut crossed = 0;
            let mut crossed_last = 0;
            let mut packs = BTreeSet::new();
            let mut max_fill = 0.0_f64;
            let (mut hungry, mut clan_turns) = (0, 0);
            for _ in 0..200 {
                w.run(1);
                watch.turn(&w);
                crossed_last = w.markets.values().map(|m| m.crossed.1).sum::<u32>();
                crossed += crossed_last;
                packs.extend(
                    w.units
                        .values()
                        .filter(|u| u.camp().is_some() && u.store[OBSIDIAN] > 1e-9)
                        .map(|u| u.id),
                );
                for c in w.clans.values() {
                    clan_turns += 1;
                    hungry += u32::from(c.starving);
                    if let Some(t) = c.trading.as_ref().filter(|t| t.walkers() > 1e-9) {
                        max_fill = max_fill.max(weight(&t.back) / (t.walkers() * t.load));
                    }
                }
            }
            let s = watch.scores(&w, &w.civs.keys().copied().collect::<Vec<_>>());
            let goods = &s.goods.goods;
            println!("{size} {seed} trade={trade} salt={} obsidian={} cross={crossed}/{} last={crossed_last}/{} hungry={hungry}/{clan_turns} stores={} armies={} foreign={} max_fill={max_fill}",
                goods[0].mean_steps_200, goods[1].mean_steps_200, s.trade.trades, s.trade.trades_200,
                s.beer.total.wares_200, packs.len(), s.trade.army_turns_foreign);
        }
    }
}
