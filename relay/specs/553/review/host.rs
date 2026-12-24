//! #553 review: does a feast pay its host? Each civ of small FROM..FROM+N pours GIFT from the pick (others as they are), every civ on
//! the AI, 100 turns: clans at its capital's market, its own clans, its share of people, and starving of the world's clans, summed.
//! Also how often a stale feast is still named. Copy to engine/core/examples/host.rs; args: FROM N GIFT...
use engine::data::*; use engine::{beer, Action, Config, Phase, World};
use std::sync::{Mutex, atomic::{AtomicU32, Ordering::SeqCst}};
fn main() {
    let a: Vec<f64> = std::env::args().skip(1).map(|x| x.parse().unwrap()).collect();
    let (from, n, gifts) = (a[0] as u32, a[1] as u32, a[2..].to_vec());
    let next = AtomicU32::new(0); let out = Mutex::new((vec![[0.0f64; 5]; gifts.len()], [0u32; 6], vec![0u32; gifts.len()]));
    std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop {
        let i = next.fetch_add(1, SeqCst); if i >= n { break }
        let mut w0 = World::new(Config { seed: from + i, radius: size_radius("small").unwrap(), ..Config::default() });
        while w0.phase == Phase::Pregame { w0.run(1); }
        w0.act(Action::ChooseCiv { civ: None }).unwrap();
        for id in w0.civs.keys().copied().collect::<Vec<_>>() {
            let mut base = 0.0;
            for (k, &g) in gifts.iter().enumerate() {
                let mut w = w0.clone(); w.civs.get_mut(&id).unwrap().beer = g;
                let mut stale = [0u32; 6];
                for _ in 0..100 {
                    let before: std::collections::BTreeMap<u32, Option<u32>> = w.clans.iter().map(|(&i, c)| (i, c.market)).collect();
                    let was = w.markets.clone();
                    w.run(1);
                    for c in w.clans.values() { if let Some(&b) = before.get(&c.id) { if b != c.market {
                        if let Some(m) = c.market.and_then(|m| was.get(&m)) { if m.feast > 0.0 { stale[0] += 1; if m.feast < 0.01 { stale[1] += 1; } } }
                        if let Some(m) = b.and_then(|m| was.get(&m)) { let d = beer::draw(m, 0.0); if d < 0.0 { stale[2] += 1; if d > -DAY { stale[3] += 1; } } } } } }
                    for m in was.values() { let d = beer::draw(m, 0.0); if d < 0.0 { stale[4] += 1; if d > -DAY { stale[5] += 1; } } }
                }
                let c = &w.civs[&id];
                let all: f64 = w.clans.values().map(|c| c.people).sum();
                let own = w.clans.values().filter(|k| k.civ == Some(id)).map(|k| k.people).sum::<f64>();
                let share = own / all * 100.0;
                let row = [w.clans.values().filter(|k| k.market == Some(c.market)).count() as f64, w.clans.values().filter(|k| k.civ == Some(id)).count() as f64, share, w.clans.values().filter(|k| k.starving).count() as f64 / w.clans.len() as f64 * 100.0, c.is_out() as u32 as f64];
                if k == 0 { base = share }
                let mut o = out.lock().unwrap();
                for j in 0..5 { o.0[k][j] += row[j]; }
                for j in 0..6 { o.1[j] += stale[j]; }
                if share > base { o.2[k] += 1; }
            }
        }
        let mut o = out.lock().unwrap(); let _ = &mut o;
    }); });
    let (rows, s, better) = out.into_inner().unwrap();
    for (k, g) in gifts.iter().enumerate() { println!("gift {g:<4} clans at market {:.0} own clans {:.0} share sum {:.1} starving sum {:.1} out {:.0} share above gift {} in {}", rows[k][0], rows[k][1], rows[k][2], rows[k][3], rows[k][4], gifts[0], better[k]); }
    println!("moves to a market with feast > 0: {}, of them feast < 0.01: {}; moves from a market with draw < 0: {}, of them under a day: {}; market-turns with draw < 0: {}, of them under a day: {}", s[0], s[1], s[2], s[3], s[4], s[5]);
}
