//! QA #551: all-AI games on the given maps, pick to +TURNS (default 200), one pass each. Every 10 turns a row per
//! civ; every turn, checks on armies. Copy to engine/core/examples/qa_watch.rs (don't commit it there), then
//! from engine/: cargo run --release -p engine --example qa_watch -- medium:9 small:6 [off]
use engine::data::*;
use engine::units::{self, UnitKind};
use engine::{Action, Config, Phase, World};
use std::collections::BTreeMap;

fn main() {
    let off = std::env::args().any(|a| a == "off");
    let turns: u32 = std::env::var("TURNS").ok().and_then(|t| t.parse().ok()).unwrap_or(200);
    for m in std::env::args().skip(1).filter(|a| a != "off") {
        let (size, seed) = m.split_once(':').unwrap();
        let mut w = World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), ..Config::default() });
        while w.phase == Phase::Pregame { w.run(1); }
        w.config.pack = !off;
        w.act(Action::ChooseCiv { civ: None }).unwrap();
        let pick = w.turn;
        println!("== {m} pick {pick} pack {}", !off);
        println!("+t civ armies people riders beasts excess bareRing bestRing hungry riderArmiesAway");
        // unit -> (tile, turns there off a store, hungry turns)
        let mut still: BTreeMap<u32, (usize, u32)> = BTreeMap::new();
        let (mut maxstill, mut bad, mut excess_turns, mut army_turns, mut excess_days) = (0, Vec::new(), 0u32, 0u32, 0.0);
        while w.turn < pick + turns {
            w.run(1);
            for u in w.units.values().filter(|u| u.kind() == UnitKind::Camp) {
                army_turns += 1;
                let c = u.camp().unwrap();
                let sum: f64 = c.stack.iter().sum();
                if (sum - u.people).abs() > 1e-6 || u.beasts < -1e-9 || !u.beasts.is_finite() { bad.push(format!("t{} unit {} stack {sum} people {} beasts {}", w.turn, u.id, u.people, u.beasts)); }
                let ex = u.beasts - u.people * PACK.each;
                if ex > 0.5 { excess_turns += 1; excess_days += (ex / HERD.tend).max(0.0); }
                if w.units.values().any(|_| false) {}
                let at_store = engine::settle::roots(&w, u.civ).contains(&u.home);
                let e = still.entry(u.id).or_insert((u.home, 0));
                if e.0 == u.home && !at_store { e.1 += 1 } else { *e = (u.home, 0) }
                if e.1 > maxstill { maxstill = e.1 }
                if e.1 == 50 { bad.push(format!("t{} unit {} of civ {} stood 50 turns off a store on {}", w.turn, u.id, u.civ, u.home)); }
            }
            if (w.turn - pick) % 10 != 0 { continue }
            for (&c, civ) in &w.civs {
                if civ.is_out() { println!("+{} {c} fallen", w.turn - pick); continue }
                let army: Vec<_> = w.units.values().filter(|u| u.civ == c && u.kind() == UnitKind::Camp).collect();
                let ring = units::ring(&w, c);
                let best = army.iter().map(|u| u.stretch()).fold(1.0, f64::min);
                println!("+{} {c} {} {:.1} {:.1} {:.1} {:.1} {} {} {} {}", w.turn - pick, army.len(),
                    army.iter().map(|u| u.people).sum::<f64>(),
                    army.iter().map(|u| u.camp().unwrap().stack[Fighter::Horsemen.index()]).sum::<f64>(),
                    army.iter().map(|u| u.beasts).sum::<f64>(),
                    army.iter().map(|u| (u.beasts - u.people).max(0.0)).sum::<f64>(),
                    ring.values().filter(|&&s| s < 1.0).count(), ring.values().filter(|&&s| s * best < 1.0).count(),
                    army.iter().filter(|u| u.hungry > 0).count(),
                    army.iter().filter(|u| u.camp().unwrap().stack[Fighter::Horsemen.index()] > 0.0 && !engine::settle::roots(&w, c).contains(&u.home)).count());
            }
        }
        println!("army-turns {army_turns}; with >0.5 animals over one a person {excess_turns}, keeping days on the excess {excess_days:.0}; longest stand off a store {maxstill}");
        for b in bad.iter().take(12) { println!("BAD {b}") }
    }
}
