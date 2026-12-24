//! #553's harness: the seven retro maps, every civ on the AI, from the pick to +200: a line of totals a setting.
//! Copy to engine/core/examples/beer.rs (don't commit it there), then from engine/:
//!   cargo build --release -p engine --example beer
//!   target/release/examples/beer off on            # 20 s; V=1 adds a line a map and where feasts were held
//!   SMALL=12 target/release/examples/beer off on   # small maps 20 to 31, which nothing was tuned on
//!   FROM=40 SMALL=24 target/release/examples/beer off on   # small maps 40 to 63: 40 s; build-4 and the review only
//! `off` is the control (`Config.beer` off). Reads build-1's `Config.beer`, `Clan.brewed` and `Market.feast`.
//! Columns: probe.md. The sketch's version, which takes its numbers as arguments, is in probe.diff.
use engine::data::*;
use engine::judge::Watch;
use engine::{towns, settle, Action, Config, Phase, World};
use std::collections::BTreeSet;
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
const R: [(&str, u32); 7] = [("large", 8), ("medium", 8), ("medium", 9), ("small", 2), ("small", 3), ("small", 6), ("small", 9)];
fn main() {
    let maps: Vec<(&str, u32)> = match std::env::var("SMALL") { Ok(n) => ({ let f: u32 = std::env::var("FROM").map_or(20, |x| x.parse().unwrap()); f..f + n.parse::<u32>().unwrap() }).map(|s| ("small", s)).collect(), Err(_) => R.to_vec() };
    let sets: Vec<String> = std::env::args().skip(1).collect();
    let pool = |n: usize, f: &(dyn Fn(usize) + Sync)| { let next = AtomicUsize::new(0); std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::SeqCst); if i >= n { break } f(i) }); }) };
    let picks: Vec<Mutex<Option<World>>> = maps.iter().map(|_| Mutex::new(None)).collect();
    pool(maps.len(), &|i| {
        let mut w = World::new(Config { seed: maps[i].1, radius: size_radius(maps[i].0).unwrap(), ..Config::default() });
        while w.phase == Phase::Pregame { w.run(1); }
        *picks[i].lock().unwrap() = Some(w);
    });
    let out: Mutex<Vec<(usize, usize, Vec<f64>)>> = Mutex::new(vec![]);
    pool(maps.len() * sets.len(), &|k| {
        let (m, s) = (k / sets.len(), k % sets.len());
        let mut w = picks[m].lock().unwrap().clone().unwrap();
        w.config.beer = sets[s] != "off";
        let v = one(w);
        out.lock().unwrap().push((s, m, v));
    });
    let mut o = out.into_inner().unwrap();
    o.sort_by_key(|r| (r.0, r.1));
    println!("{}", NAMES.iter().map(|n| format!("{n:>9}")).collect::<String>());
    for (k, set) in sets.iter().enumerate() {
        let rows: Vec<&Vec<f64>> = o.iter().filter(|r| r.0 == k).map(|r| &r.2).collect();
        if std::env::var("V").is_ok() { for r in &rows { println!("{}", r.iter().map(|x| format!("{x:9.2}")).collect::<String>()); } }
        println!("{} {set}", (0..NAMES.len()).map(|i| { let t: f64 = rows.iter().map(|r| r[i]).sum(); if NAMES[i].ends_with('%') { format!("{:9.2}", t / rows.len() as f64) } else { format!("{t:9.1}") } }).collect::<String>());
    }
}
const NAMES: [&str; 17] = ["capT200", "capTurns", "alive", "atciv200", "share%", "atcivAvg", "atcap200", "towns200", "brewers", "beerMade", "feastT", "starve%", "people", "joined", "land", "clans200", "caphomes"];
fn one(mut w: World) -> Vec<f64> {
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let pick = w.turn;
    let mut watch = Watch::new(&w);
    let (mut capt, mut at, mut made, mut feast, mut st, mut ct, mut chg) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let civm = |w: &World| -> BTreeSet<u32> { engine::civs::alive(w).map(|c| c.market).chain(w.settlements.values().map(|s| s.market)).collect() };
    let capts = |w: &World| { let caps: BTreeSet<usize> = engine::civs::alive(w).map(|c| c.capital).collect(); towns::towns(w).iter().filter(|t| caps.contains(&t.tile)).count() as f64 };
    let mut seen: std::collections::BTreeMap<usize, (u32, u32, usize)> = Default::default();
    let mut own: std::collections::BTreeMap<u32, Option<u32>> = Default::default();
    while w.turn < pick + 200 {
        w.run(1); watch.turn(&w);
        let cm = civm(&w);
        capt += capts(&w) / 200.0;
        at += w.clans.values().filter(|c| c.market.is_some_and(|m| cm.contains(&m))).count() as f64 / 200.0;
        for m in w.markets.values().filter(|m| m.feast > 0.0) { let n = w.clans.values().filter(|c| c.market == Some(m.id)).count(); let e = seen.entry(m.tile).or_insert((w.turn - pick, 0, 0)); e.1 += 1; e.2 = e.2.max(n); }
        made += w.clans.values().map(|c| c.brewed).sum::<f64>() / 200.0;
        feast += w.markets.values().map(|m| m.feast).sum::<f64>() / 200.0;
        for c in w.clans.values() { ct += 1.0; st += c.starving as u8 as f64; if own.insert(c.id, c.civ).is_some_and(|o| o != c.civ) { chg += 1.0; } }
    }
    let _ = settle::roots(&w, 0);
    if std::env::var("V").is_ok() { let caps: Vec<String> = w.civs.values().map(|c| format!("{} {} cap {} first/turns/most {:?} settled {}", c.name, c.id, c.capital, seen.get(&c.capital), w.clans.values().filter(|k| k.civ == Some(c.id) && k.settled).count())).collect(); println!("r{} seed {} pick {pick} | {} | tiles {}", w.config.radius, w.config.seed, caps.join(" | "), seen.len()); }
    let cm = civm(&w);
    let caps: BTreeSet<u32> = engine::civs::alive(&w).map(|c| c.market).collect();
    let atn = w.clans.values().filter(|c| c.market.is_some_and(|m| cm.contains(&m))).count() as f64;
    let capat: BTreeSet<usize> = engine::civs::alive(&w).map(|c| c.capital).collect();
    vec![capts(&w), capt, caps.len() as f64, atn, 100.0 * atn / w.clans.len() as f64, at,
        w.clans.values().filter(|c| c.market.is_some_and(|m| caps.contains(&m))).count() as f64,
        towns::towns(&w).len() as f64, w.clans.values().filter(|c| c.settled && c.fields > 0.0).count() as f64, made, feast, 100.0 * st / ct,
        w.clans.values().map(|c| c.people).sum(), w.civs.values().map(|c| c.joined as f64).sum(), chg, w.clans.len() as f64,
        w.clans.values().filter(|c| capat.contains(&c.home)).count() as f64]
}
