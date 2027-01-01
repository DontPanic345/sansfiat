//! lever GIFT…: each living civ holding a feast 40 turns past the pick (19 maps, every civ on the AI) has its beer gift set to GIFT for
//! 20 turns, against the same world left alone (gift 4): clans at its capital's market beside the untouched world's, summed.
use engine::data::*; use engine::{Action, Config, Phase, World};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering::SeqCst}};
fn main() {
    let gifts: Vec<f64> = std::env::args().skip(1).map(|g| g.parse().unwrap()).collect();
    let mut maps = vec![("large", 8), ("medium", 8), ("medium", 9), ("small", 2), ("small", 3), ("small", 6), ("small", 9)]; maps.extend((20..32).map(|s| ("small", s)));
    let next = AtomicUsize::new(0); let out = Mutex::new(vec![]);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let i = next.fetch_add(1, SeqCst); if i >= maps.len() { break }
        let mut w = World::new(Config { seed: maps[i].1, radius: size_radius(maps[i].0).unwrap(), ..Config::default() });
        while w.phase == Phase::Pregame { w.run(1); }
        w.act(Action::ChooseCiv { civ: None }).unwrap(); w.run(40);
        let hosts: Vec<(u32, u32)> = engine::civs::alive(&w).filter(|c| w.markets[&c.market].feast > 0.15).map(|c| (c.id, c.market)).collect();
        let go = |civ: Option<(u32, f64)>| -> Vec<Vec<[f64; 5]>> { let mut w = w.clone(); if let Some((c, g)) = civ { w.civs.get_mut(&c).unwrap().beer = g; }
            (0..=20).map(|t| { if t > 0 { w.run(1); } hosts.iter().map(|&(c, m)| { let at: Vec<_> = w.clans.values().filter(|k| k.market == Some(m)).collect();
                [at.len() as f64, at.iter().filter(|k| k.civ == Some(c)).count() as f64, at.iter().filter(|k| k.starving).count() as f64, w.markets.get(&m).map_or(0.0, |m| m.feast), w.civs[&c].store[BEER]] }).collect() }).collect() };
        let still = go(None);
        for (h, &(c, _)) in hosts.iter().enumerate() { let mut rows = vec![still.iter().map(|t| t[h]).collect::<Vec<_>>()]; for &g in &gifts { rows.push(go(Some((c, g))).iter().map(|t| t[h]).collect()); } out.lock().unwrap().push(rows); }
    }); });
    let out = out.into_inner().unwrap(); println!("{} feasting civs", out.len());
    for g in 0..=gifts.len() { print!("gift {:<4}", if g == 0 { "as is".into() } else { gifts[g - 1].to_string() });
        for t in [0, 3, 5, 8, 12, 20] { let f = |k: usize| out.iter().map(|r| r[g][t][k]).sum::<f64>(); let n = out.len() as f64; print!(" | +{t}: {:.0} own {:.0} hungry {:.0} feast {:.2} beer {:.1}", f(0), f(1), f(2), f(3) / n, f(4) / n); } println!(); }
}
