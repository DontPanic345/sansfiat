//! #554 QA: AC3's readings and hunger on seeds nobody tuned on, trade on against off from creation.
//! Copy to engine/core/examples/qa_wide.rs; from engine:
//!   cargo run --release -p engine --example qa_wide -- small 100 111
use engine::data::*;
use engine::judge::Watch;
use engine::{Action, Config, Phase, World};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (size, from, to) = (a[0].as_str(), a[1].parse::<u32>().unwrap(), a[2].parse::<u32>().unwrap());
    let mut sum = [[0.0f64; 8]; 2];
    for seed in from..=to {
        for (k, trade) in [true, false].into_iter().enumerate() {
            let mut w = World::new(Config { seed, radius: size_radius(size).unwrap(), trade, ..Config::default() });
            while w.phase == Phase::Pregame {
                w.run(1);
            }
            w.act(Action::ChooseCiv { civ: None }).unwrap();
            let mut watch = Watch::new(&w);
            let (mut hungry, mut turns, mut crossing) = (0u32, 0u32, 0u32);
            for _ in 0..200 {
                w.run(1);
                watch.turn(&w);
                for m in w.markets.values() {
                    for c in &m.cleared {
                        crossing += c.rows.iter().filter(|r| r.crossing).count() as u32;
                    }
                }
                for c in w.clans.values() {
                    turns += 1;
                    hungry += u32::from(c.starving);
                }
            }
            let s = watch.scores(&w, &w.civs.keys().copied().collect::<Vec<_>>());
            let g = &s.goods.goods;
            let v = [
                g[0].mean_steps_200,
                g[1].mean_steps_200,
                100.0 * crossing as f64 / s.trade.trades.max(1) as f64,
                100.0 * hungry as f64 / turns as f64,
                w.clans.values().map(|c| c.people).sum::<f64>(),
                w.clans.values().filter(|c| c.civ.is_some()).count() as f64,
                0.0,
                0.0,
            ];
            for (s, v) in sum[k].iter_mut().zip(v) {
                *s += v;
            }
            println!("{size} {seed} trade={trade} salt={:.2} obsidian={:.2} crossing={:.2}% starving={:.2}% people={:.0} civ-clans={}", v[0], v[1], v[2], v[3], v[4], v[5]);
        }
    }
    let n = (to - from + 1) as f64;
    for (k, name) in ["on", "off"].iter().enumerate() {
        let m: Vec<String> = sum[k][..6].iter().map(|x| format!("{:.2}", x / n)).collect();
        println!("mean {name}: salt, obsidian, crossing%, starving%, people, civ-clans = {m:?}");
    }
}
