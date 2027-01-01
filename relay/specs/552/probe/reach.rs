//! #552's harness: small 61288 and the seven retro maps to +100, per civ: the turns a gift has someone to reach at
//! the capital's market and at any of its stores' markets, the herds, and what moved the capital's store by step.
//! This file is relay/specs/552/probe/reach.rs: copy it to engine/core/examples/reach.rs (don't commit it there), then from engine/:
//!   cargo build --release -p engine --example reach && target/release/examples/reach [ai|idle]
//! `ai` watches all three; `idle` leads each civ in turn and orders nothing. About 20 s.
use engine::data::*;
use engine::market::total;
use engine::world::TURN;
use engine::{settle, Action, Config, Phase, World};
const R: [(&str, u32); 8] = [("small", 61288), ("small", 2), ("small", 3), ("small", 6), ("small", 9), ("medium", 8), ("medium", 9), ("large", 8)];
fn main() {
    let idle = std::env::args().nth(1).as_deref() == Some("idle");
    println!("map civ | turns | others at capital, at any store (turns; mean clans) | settlement-turns | herd clans, animals at end | store: levy+trade+gift, spoil+cap, ai, units (mean a turn); given; store mean | people start-end");
    std::thread::scope(|s| {
        let hs: Vec<_> = R.iter().map(|&(z, seed)| s.spawn(move || map(z, seed, idle))).collect();
        for h in hs { print!("{}", h.join().unwrap()); }
    });
}
fn map(z: &str, seed: u32, idle: bool) -> String {
    let mut base = World::new(Config { seed, radius: size_radius(z).unwrap(), ..Config::default() });
    while base.phase == Phase::Pregame { base.run(1); }
    let civs: Vec<u32> = base.civs.keys().copied().collect();
    let games: Vec<Option<u32>> = if idle { civs.iter().map(|&c| Some(c)).collect() } else { vec![None] };
    let mut out = String::new();
    for g in games {
        let mut w = base.clone();
        w.act(Action::ChooseCiv { civ: g }).unwrap();
        for me in g.map_or(civs.clone(), |c| vec![c]) {
            let mut w = w.clone();
            let p0: f64 = w.clans.values().filter(|k| k.civ == Some(me)).map(|k| k.people).sum();
            let (mut n, mut cap, mut any, mut capn, mut anyn, mut st) = (0u32, 0u32, 0u32, 0usize, 0usize, 0usize);
            let mut by = [0.0f64; 4];
            let (mut given, mut stock) = (0.0, 0.0);
            while n < 100 && !w.civs[&me].is_out() && w.phase == Phase::Main {
                for step in TURN {
                    let a = total(&w.civs[&me].actor.store);
                    (step.run)(&mut w);
                    let d = total(&w.civs[&me].actor.store) - a;
                    match step.name { "trade" => by[0] += d, "civs" => by[1] += d, "ai" => by[2] += d, "units" => by[3] += d, _ => {} }
                }
                w.turn += 1;
                n += 1;
                let mids: Vec<u32> = settle::of(&w, me).map(|s| s.market).collect();
                let at = |m: u32| w.clans.values().filter(|k| k.market == Some(m) && k.civ != Some(me)).count();
                let c = at(w.civs[&me].market);
                let a = c + mids.iter().map(|&m| at(m)).sum::<usize>();
                cap += (c > 0) as u32; any += (a > 0) as u32; capn += c; anyn += a; st += mids.len();
                given += w.civs[&me].given; stock += total(&w.civs[&me].actor.store);
            }
            let f = f64::from(n.max(1));
            let herd: Vec<f64> = w.clans.values().filter(|k| k.civ == Some(me) && k.store[ANIMALS] > 0.5).map(|k| k.store[ANIMALS]).collect();
            let p1: f64 = w.clans.values().filter(|k| k.civ == Some(me)).map(|k| k.people).sum();
            out += &format!("{z}{seed} {} {me} | {n} | {cap} ({:.1}), {any} ({:.1}) | {st} | {}, {:.0} | {:.2}, {:.2}, {:.2}, {:.2}; {:.2}; {:.1} | {p0:.0}-{p1:.0}\n",
                w.civs[&me].name, capn as f64 / f, anyn as f64 / f, herd.len(), herd.iter().sum::<f64>(), by[0] / f, by[1] / f, by[2] / f, by[3] / f, given / f, stock / f);
        }
    }
    out
}
