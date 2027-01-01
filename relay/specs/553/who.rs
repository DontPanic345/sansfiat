//! who off|on…: the 19 maps, pick to +200: clan-turns and starving share by where a clan goes: a civ's market (own clans by walk length, strangers, capital homes) or not.
use engine::data::*; use engine::{Action, Config, Phase, World};
use std::sync::{Mutex, atomic::{AtomicUsize, Ordering::SeqCst}};
fn main() {
    let mut maps = vec![("large", 8), ("medium", 8), ("medium", 9), ("small", 2), ("small", 3), ("small", 6), ("small", 9)]; maps.extend((20..32).map(|s| ("small", s)));
    for set in std::env::args().skip(1) {
    let next = AtomicUsize::new(0); let sum = Mutex::new([[0.0f64; 3]; 8]);
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let i = next.fetch_add(1, SeqCst); if i >= maps.len() { break }
        let mut w = World::new(Config { seed: maps[i].1, radius: size_radius(maps[i].0).unwrap(), ..Config::default() });
        w.config.beer = set != "off";
        while w.phase == Phase::Pregame { w.run(1); }
        w.act(Action::ChooseCiv { civ: None }).unwrap();
        let mut r = [[0.0; 3]; 8];
        for _ in 0..200 { w.run(1);
            let host: std::collections::BTreeMap<u32, u32> = w.markets.keys().filter_map(|&m| engine::beer::host(&w, m).map(|h| (m, h.0))).collect();
            for c in w.clans.values() {
                let walk = c.routes.iter().map(|r| r.cost).sum::<f64>() / DAY; let at = c.market.and_then(|m| host.get(&m));
                let k = match at { Some(h) if c.civ == Some(*h) => if walk == 0.0 { 0 } else if walk < 4.0 { 1 } else if walk < 8.0 { 2 } else { 3 }, Some(_) => 4, None if c.civ.is_some() => 5, None if c.market.is_some() => 6, None => 7 };
                r[k][0] += 1.0; r[k][1] += c.starving as u8 as f64; r[k][2] += c.settled as u8 as f64; } }
        let mut s = sum.lock().unwrap(); for k in 0..8 { for j in 0..3 { s[k][j] += r[k][j]; } }
    }); });
    let r = sum.into_inner().unwrap(); let n: f64 = r.iter().map(|x| x[0]).sum();
    println!("== {set}: all starving {:.2}%", 100.0 * r.iter().map(|x| x[1]).sum::<f64>() / n);
    for (k, l) in ["own, walks 0", "own, walk <4 days", "own, 4-8", "own, 8+", "strangers at a civ's market", "a civ's, elsewhere", "unaligned, at a festival", "unaligned, none"].iter().enumerate() { println!("{l:<30} {:5.1}% of clan-turns  starving {:5.2}%  settled {:3.0}%", 100.0 * r[k][0] / n, 100.0 * r[k][1] / r[k][0], 100.0 * r[k][2] / r[k][0]); }
    }
}
