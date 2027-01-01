//! The ledger: for every store and good, what it held before a turn plus its entry is what it holds after.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use engine::data::*;
use engine::{ledger, settle, Basket, Config, Phase, World};

fn stores(w: &World) -> BTreeMap<(u32, usize), Basket> {
    engine::civs::alive(w)
        .flat_map(|c| settle::roots(w, c.id).into_iter().map(move |t| (c.id, t)))
        .filter_map(|(c, t)| settle::store(w, c, t).map(|s| ((c, t), s.store)))
        .collect()
}

/// Plays `size`'s `seed` for `turns` turns past the pick, all on the AI, and checks the ledger against
/// each store. Returns the causes that wrote an entry.
fn play(size: &str, seed: u32, turns: u32) -> BTreeSet<&'static str> {
    let mut w = World::new(Config { seed, radius: size_radius(size).unwrap(), ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    let mut seen = BTreeSet::new();
    for turn in 0..turns {
        let before = stores(&w);
        let owners: BTreeMap<usize, u32> = before.keys().map(|&(c, t)| (t, c)).collect();
        w.run(1);
        for (&(civ, tile), after) in &stores(&w) {
            // A store taken this turn starts afresh, with what it was taken holding.
            if owners.get(&tile).is_some_and(|&o| o != civ) {
                continue;
            }
            let held = before.get(&(civ, tile)).copied().unwrap_or_default();
            let entry = ledger::of(&w, civ, tile);
            let sum = entry.sum();
            for g in 0..N {
                assert!(
                    (held[g] + sum[g] - after[g]).abs() < 1e-6,
                    "{size} {seed} turn {turn}, civ {civ} store {tile}, good {g}: {} + {} != {} ({entry:?})",
                    held[g],
                    sum[g],
                    after[g]
                );
            }
            seen.extend(entry.rows().iter().filter(|(_, b)| b.iter().any(|&v| v != 0.0)).map(|r| r.0));
        }
    }
    seen
}

#[test]
fn the_ledger_adds_up_to_every_stores_change() {
    let mut seen = play("small", 2, 60);
    seen.extend(play("medium", 9, 60));
    for cause in ["levy", "market", "gift", "armies", "scouts", "raises", "spoiled"] {
        assert!(seen.contains(cause), "no {cause} in the run: {seen:?}");
    }
}
