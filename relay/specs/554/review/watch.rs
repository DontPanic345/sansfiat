// Read the job at the end of each turn on a watched map. Run as an engine example.
use engine::{data::size_radius, markets::clearing::Owner, Config, World};
use std::collections::BTreeMap;

fn main() {
    for (size, seed) in [("medium", 9), ("small", 404)] {
        let mut w = World::new(Config {
            seed,
            radius: size_radius(size).unwrap(),
            ..Config::default()
        });
        let mut empty = BTreeMap::new();
        let (mut observed, mut repeated, mut absent, mut visits) = (0, 0, 0, 0);
        for _ in 0..600 {
            w.run(1);
            for (id, (home, far)) in std::mem::take(&mut empty) {
                observed += 1;
                let next = w.clans.get(&id).and_then(|c| c.trading.as_ref());
                if next.is_some_and(|t| t.home == home && t.market == far) {
                    repeated += 1;
                }
                if observed <= 3 {
                    println!("{size} {seed} turn {} clan {id}: empty learned route {home}-{far}, next destination {:?}",
                        w.turn, next.map(|t| t.market));
                }
            }
            for c in w.clans.values() {
                let Some(t) = c.trading.as_ref().filter(|t| t.days > 0.0) else {
                    continue;
                };
                visits += 1;
                for market in [t.home, t.market] {
                    let posted = w.markets[&market]
                        .cleared
                        .iter()
                        .flat_map(|cl| &cl.rows)
                        .filter(|r| r.owner == Owner::Clan(c.id))
                        .count();
                    absent += u32::from(posted != 1);
                }
                if t.turns >= engine::data::TRADING.learn && t.full == 0.0 {
                    empty.insert(c.id, (t.home, t.market));
                }
            }
            if size == "medium" && (327..=340).contains(&w.turn) {
                if let Some(c) = w.clans.get(&100) {
                    println!(
                        "turn {} clan 100: share {:.2}, route {:?}",
                        w.turn,
                        c.trade,
                        c.trading.as_ref().map(|t| (t.home, t.market, t.realised))
                    );
                }
            }
        }
        println!("{size} {seed}: {observed} empty learned routes, {repeated} repeated the pair next turn; {visits} trips, {absent} missing or duplicate owner rows.");
    }
}
