//! #551's harness: the seven retro maps, every civ on the AI, from the pick to +200, one JSON line a map.
//! Copy to engine/core/examples/packs.rs (don't commit it there), then from engine/:
//!   cargo build --release -p engine --example packs
//!   target/release/examples/packs off on > /tmp/r.txt; python3 ../relay/specs/551/read.py < /tmp/r.txt
//! `off` is the control (`Config.pack` off); any other name runs with it on. SMALL=12 plays small maps
//! 20 to 31 instead, which nothing was tuned on. A setting takes about 25 s on the retro maps, 8 s on the small ones.
use engine::data::*;
use engine::events::{By, EventKind};
use engine::judge::Watch;
use engine::units::{self, UnitKind};
use engine::{Action, Config, Phase, World};
use std::sync::{atomic::{AtomicUsize, Ordering}, Mutex};
const R: [(&str, u32); 7] = [("large", 8), ("medium", 8), ("medium", 9), ("small", 2), ("small", 3), ("small", 6), ("small", 9)];
fn main() {
    let extra = std::env::var("SMALL").ok();
    let _ = extra; let maps: Vec<(&str, u32)> = match std::env::var("MAPS") { Ok(m) => m.split(',').map(|x| { let (z, n) = x.split_once(':').unwrap(); let z: &'static str = match z { "small" => "small", "medium" => "medium", _ => "large" }; (z, n.parse().unwrap()) }).collect(), Err(_) => R.to_vec() };
    let sets: Vec<String> = std::env::args().skip(1).collect();
    let pool = |n: usize, f: &(dyn Fn(usize) + Sync)| { let next = AtomicUsize::new(0); std::thread::scope(|s| for _ in 0..4 { s.spawn(|| loop { let i = next.fetch_add(1, Ordering::SeqCst); if i >= n { break } f(i) }); }) };
    let picks: Vec<Mutex<Option<World>>> = maps.iter().map(|_| Mutex::new(None)).collect();
    pool(maps.len(), &|i| {
        let mut w = World::new(Config { seed: maps[i].1, radius: size_radius(maps[i].0).unwrap(), ..Config::default() });
        while w.phase == Phase::Pregame { w.run(1); }
        *picks[i].lock().unwrap() = Some(w);
    });
    pool(maps.len() * sets.len(), &|n| {
        let (m, s) = (n / sets.len(), n % sets.len());
        let name = &sets[s];
        let mut w = picks[m].lock().unwrap().clone().unwrap();
        w.config.pack = name != "off";
        println!("{name}\t{}{}\t{}", maps[m].0, maps[m].1, one(w));
    });
}
fn one(mut w: World) -> String {
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let pick = w.turn;
    let civs: Vec<u32> = w.civs.keys().copied().collect();
    let mut watch = Watch::new(&w);
    let mut per: Vec<[f64; 9]> = vec![[0.0; 9]; civs.len()];
    let (mut starve, mut ct) = (0u32, 0u32);
    let (mut at, mut hu, mut far, mut farh, mut out, mut outh) = (0u32, 0u32, 0u32, 0u32, 0u32, 0u32);
    // Horsemen: their army-turns, those off the civ's post and stores, the claimed tiles they took, the clans they won.
    let (mut hor, mut haway, mut hclaim, mut hwins, mut mark) = (0u32, 0u32, 0.0, 0u32, w.events.len());
    let horse = |u: &units::Unit| u.camp().is_some_and(|c| c.stack[Fighter::Horsemen.index()] > 1e-9);
    while w.turn < pick + 200 {
        w.run(1);
        watch.turn(&w);
        for e in &w.events[mark..] {
            match e.kind {
                EventKind::ClaimTaken if e.unit.and_then(|u| w.units.get(&u)).is_some_and(horse) => hclaim += e.amount.unwrap_or(0.0),
                EventKind::ClanJoined if e.by == Some(By::Army) && w.units.values().any(|u| Some(u.civ) == e.civ && u.home == e.tile && horse(u)) => hwins += 1,
                _ => {}
            }
        }
        mark = w.events.len();
        for (c, at) in w.units.values().filter(|u| horse(u)).map(|u| (u.civ, u.home)) {
            hor += 1;
            haway += (at != units::post(&w, c) && !engine::settle::roots(&w, c).contains(&at)) as u32;
        }
        for c in w.clans.values() { ct += 1; starve += c.starving as u32; }
        let sample = (w.turn - pick) % 10 == 0;
        for (i, &c) in civs.iter().enumerate() {
            if w.civs[&c].is_out() { continue }
            let p = &mut per[i];
            p[0] += 1.0;
            p[1] += w.civs[&c].store[ANIMALS];
            p[2] += engine::market::total(&w.civs[&c].store);
            p[3] += w.clans.values().filter(|k| k.civ == Some(c)).map(|k| k.stock()).sum::<f64>();
            let army: Vec<_> = w.units.values().filter(|u| u.civ == c && u.kind() == UnitKind::Camp).collect();
            p[4] += army.iter().map(|u| u.beasts).sum::<f64>();
            p[5] += army.iter().map(|u| u.people).sum::<f64>();
            p[8] += army.iter().map(|u| u.camp().unwrap().stack[Fighter::Horsemen.index()]).sum::<f64>();
            let need = sample || army.iter().any(|u| u.home != w.civs[&c].capital);
            if !need { at += army.len() as u32; hu += army.iter().filter(|u| u.hungry > 0).count() as u32; continue }
            let ring = units::ring(&w, c);
            let cap = units::ring_capital(&w, c);
            for u in &army {
                let h = (u.hungry > 0) as u32;
                at += 1; hu += h;
                if cap.get(&u.home).is_none_or(|&s| s >= 1.0) { far += 1; farh += h; }
                if ring.get(&u.home).is_none_or(|&s| s * u.stretch() >= 1.0) { out += 1; outh += h; }
            }
            if sample {
                let k = army.iter().map(|u| u.stretch()).fold(1.0, f64::min);
                let held = engine::claim::held(&w, c);
                p[6] += ring.values().filter(|&&s| s * k < 1.0).count() as f64 / 20.0;
                p[7] += held.iter().filter(|t| ring.get(t).is_some_and(|&s| s * k < 1.0)).count() as f64 / 20.0;
            }
        }
    }
    let s = watch.scores(&w, &civs);
    let v = serde_json::to_value(&s).unwrap();
    // Does it end early: conquest before the limit.
    let civ: Vec<_> = civs.iter().zip(&per).map(|(c, p)| serde_json::json!({"id": c, "n": p[0], "store_an": p[1] / p[0], "store": p[2] / p[0], "herd": p[3] / p[0], "beasts": p[4] / p[0], "army": p[5] / p[0], "ring": p[6], "held": p[7], "horse": p[8] / p[0]})).collect();
    serde_json::json!({"civs": civ, "taken": s.fight.taken, "fallen": s.fight.fallen, "surr": s.fight.surrendered, "caps": v["end"]["capitals_fallen"], "over": v["end"]["over"], "land": v["motion"]["land_changed"], "claimtaken": v["motion"]["claim_taken"], "clans": v["motion"]["clans_changed"], "wins": v["motion"]["army_wins"], "swings": v["doubt"]["swings"], "leads": v["doubt"]["lead_changes"], "aligned": v["standing"]["aligned_200"], "orders": v["decisions"]["orders_per_100"], "kinds": v["decisions"]["by_kind"], "at": at, "hu": hu, "far": far, "farh": farh, "out": out, "outh": outh, "jfar": v["supply"]["total"]["army_far"], "jfarh": v["supply"]["total"]["army_far_hungry"], "falls": w.civs.values().filter_map(|c| c.fallen.map(|f| f.0 - pick)).collect::<Vec<_>>(), "starve": starve, "ct": ct, "hor": hor, "haway": haway, "hclaim": hclaim, "hwins": hwins, "lost": w.civs.values().map(|c| c.army.lost).sum::<u32>()}).to_string()
}
