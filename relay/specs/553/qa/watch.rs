//! #553 QA: per-turn invariants and per-civ clan counts, beer on beside off. Copy to engine/core/examples/qawatch.rs
//! (don't commit it there); cargo build --release -p engine --example qawatch; target/release/examples/qawatch small:9 medium:9 ...
use engine::data::*;
use engine::{Action, Config, Phase, World};
use std::collections::BTreeMap;
fn main() {
    for arg in std::env::args().skip(1) {
        let (size, seed) = arg.split_once(':').unwrap();
        let mut w0 = World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), ..Config::default() });
        while w0.phase == Phase::Pregame { w0.run(1); }
        let civs: Vec<(u32, String)> = w0.civs.values().map(|c| (c.id, c.name.clone())).collect();
        for on in [true, false] {
            let mut w = w0.clone();
            w.config.beer = on;
            w.act(Action::ChooseCiv { civ: None }).unwrap();
            let pick = w.turn;
            let (mut brew_turns, mut bad_brew, mut unsettled_field, mut starve_checks, mut bad_starve, mut neg, mut overcap, mut badfeast, mut feasts) = (0, 0, 0, 0, 0, 0, 0, 0, 0);
            let mut grain_beer = (0.0, 0.0);
            let mut unsettled_brew = 0;
            let mut at: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
            let mut max_starve_drop = 0.0f64;
            while w.turn < pick + 200 {
                let prev: BTreeMap<u32, (f64, bool, f64, Option<u32>)> = w.clans.values().map(|c| (c.id, (c.store[BEER], c.settled, c.fields, c.civ))).collect();
                w.run(1);
                for c in w.clans.values() {
                    if c.brewed > 0.0 {
                        brew_turns += 1;
                        grain_beer.0 += c.brewed;
                        grain_beer.1 = f64::max(grain_beer.1, c.brewed / c.people);
                        if c.fields <= 0.0 { bad_brew += 1; }
                        if prev.get(&c.id).is_some_and(|p| !p.1) { unsettled_brew += 1; }
                    }
                    if !c.settled && c.fields > 0.0 { unsettled_field += 1; }
                    if c.store.iter().any(|x| *x < -1e-9) { neg += 1; }
                    if c.starving && c.civ.is_none() {
                        if let Some(p) = prev.get(&c.id) { if p.0 > 0.1 && p.3.is_none() { starve_checks += 1; let ratio = c.store[BEER] / p.0; max_starve_drop = max_starve_drop.max(0.7 - ratio); if ratio < 0.7 - 1e-6 { bad_starve += 1; } } }
                    }
                }
                for c in w.civs.values() { if c.actor.store[BEER] > FEAST.cap + 1e-6 { overcap += 1; } if c.actor.store.iter().any(|x| *x < -1e-9) { neg += 1; } }
                for s in w.settlements.values() { if s.actor.store[BEER] > FEAST.cap + 1e-6 { overcap += 1; } if s.actor.store.iter().any(|x| *x < -1e-9) { neg += 1; } }
                for m in w.markets.values() { if !(-1e-9..=1.0 + 1e-9).contains(&m.feast) || m.usual > 1.0 + 1e-9 { badfeast += 1; } }
                feasts += w.events.iter().filter(|e| e.kind == engine::events::EventKind::FeastHeld && e.turn + 1 >= w.turn && e.turn == w.turn.saturating_sub(1)).count();
                let t = w.turn - pick;
                if [1, 3, 6, 9, 12, 50, 100, 200].contains(&t) {
                    for (id, _) in &civs {
                        let n = w.civs.get(id).map_or(0, |c| w.clans.values().filter(|k| k.market == Some(c.market)).count());
                        at.entry(*id).or_default().push(n);
                    }
                }
            }
            println!("{arg} {} brew_clan_turns {brew_turns} beer {:.0} max/person {:.3} fieldless_brew {bad_brew} unsettled_brew {unsettled_brew} unsettled_with_fields_clanturns {unsettled_field} starving_unaligned_with_beer {starve_checks} lost_more_than_spoil {bad_starve} negative {neg} civstore_over_cap {overcap} feast_out_of_range {badfeast} feast_events {feasts} people {:.0}", if on { "on " } else { "off" }, grain_beer.0, grain_beer.1, w.clans.values().map(|c| c.people).sum::<f64>());
            for (id, name) in &civs { println!("  {name} clans at capital market at +1,3,6,9,12,50,100,200: {:?}", at.get(id).unwrap()); }
        }
    }
}
