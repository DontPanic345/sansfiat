//! #551's led harness: each civ of the seven retro maps led by a player who raises 2 (or 4) warriors onto the
//! capital and does nothing more, for 60 turns: the turn after the pick its capital falls. The AI plays the rest.
//! Copy to engine/core/examples/led.rs (don't commit it there), then from engine/:
//!   cargo build --release -p engine --example led
//!   target/release/examples/led off on
//! `off` is the control (`Config.pack` off). About 30 s a setting. SMALL=12 plays small maps 20 to 31 instead, as packs.rs does.
use engine::data::*;
use engine::{units, Action, Config, Order, Phase, UnitKind, World};
const R: [(&str, u32); 7] = [("large", 8), ("medium", 8), ("medium", 9), ("small", 2), ("small", 3), ("small", 6), ("small", 9)];
fn main() {
    let sets: Vec<String> = std::env::args().skip(1).collect();
    let maps: Vec<(&str, u32)> = match std::env::var("SMALL") { Ok(n) => (20..20 + n.parse::<u32>().unwrap()).map(|s| ("small", s)).collect(), Err(_) => R.to_vec() };
    let rows: Vec<(String, f64, u32, Option<u32>)> = std::thread::scope(|s| {
        let runs: Vec<_> = maps.iter().map(|&(size, seed)| (size, seed, &sets)).map(|(size, seed, sets)| s.spawn(move || map(size, seed, sets))).collect();
        runs.into_iter().flat_map(|r| r.join().unwrap()).collect()
    });
    for set in &sets {
        for want in [2.0, 4.0] {
            let of: Vec<_> = rows.iter().filter(|r| &r.0 == set && r.1 == want).collect();
            let mut falls: Vec<(u32, u32)> = of.iter().filter_map(|r| r.3.map(|t| (t, r.2))).collect();
            falls.sort();
            println!("{set}, {want} warriors: {} of {} fell, (turn, civ) {falls:?}", falls.len(), of.len());
        }
    }
}
fn map(size: &str, seed: u32, sets: &[String]) -> Vec<(String, f64, u32, Option<u32>)> {
    let mut base = World::new(Config { seed, radius: size_radius(size).unwrap(), ..Config::default() });
    while base.phase == Phase::Pregame { base.run(1); }
    let civs: Vec<u32> = { let mut c = base.clone(); c.act(Action::ChooseCiv { civ: None }).unwrap(); c.civs.keys().copied().collect() };
    let mut out = Vec::new();
    for set in sets { for &me in &civs { for want in [2.0, 4.0] {
        let mut w = base.clone();
        w.config.pack = set != "off";
        w.act(Action::ChooseCiv { civ: Some(me) }).unwrap();
        let pick = w.turn;
        while w.turn < pick + 60 && !w.civs[&me].is_out() && !matches!(w.phase, Phase::Over(_)) {
            let army = units::camp(&w, me).map(|u| (u.id, u.people));
            if army.map_or(0.0, |a| a.1) < want {
                let order = Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: army.map(|a| a.0), at: None };
                let _ = w.act(Action::Order { civ: me, order });
            }
            w.act(Action::EndTurn).unwrap();
        }
        out.push((set.clone(), want, me, w.civs[&me].is_out().then(|| w.turn - pick)));
    }}}
    out
}
