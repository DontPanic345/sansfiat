//! #782: where each fix bites, for the page, and how often what it fixes still happens. All AI, pick to +200.
//! Copy to engine/core/examples/qa_cases.rs; cargo run --release -p engine --example qa_cases -- medium:9 small:2
use engine::data::*;
use engine::market::weight;
use engine::{Action, Config, Phase, World};
use std::collections::BTreeMap;

fn main() {
    for map in std::env::args().skip(1) {
        let (size, seed) = map.split_once(':').unwrap();
        let mut w =
            World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), ..Config::default() });
        while w.phase == Phase::Pregame {
            w.run(1);
        }
        w.act(Action::ChooseCiv { civ: None }).unwrap();
        let pick = w.turn;
        let (mut herd, mut stay, mut full, mut back) = (vec![], vec![], vec![], vec![]);
        // Herder-turns with no animals; routes that paid days and offered nothing; market-turns with obsidian past
        // 100x, and those of them where a visitor brought some; armies over one animal a person.
        let (mut bare, mut walks, mut empty, mut wild, mut theirs, mut over) = (0, 0, 0, 0, 0, 0);
        let (mut turns, mut starving) = (0u32, 0u32);
        for _ in 0..200 {
            let was: BTreeMap<u32, f64> = w.units.iter().map(|(&i, u)| (i, u.people)).collect();
            let herds: BTreeMap<u32, f64> =
                w.clans.iter().filter(|(_, c)| c.herds > 0.0).map(|(&i, c)| (i, c.stock())).collect();
            let held: BTreeMap<u32, f64> = w.units.iter().map(|(&i, u)| (i, u.beasts)).collect();
            w.run(1);
            let t = w.turn;
            for c in w.clans.values() {
                turns += 1;
                starving += u32::from(c.starving);
                if c.herds > 0.0 {
                    bare += u32::from(c.stock() <= 0.0);
                    if c.carry <= 0.0 && herds.get(&c.id).is_some_and(|&h| h > 1.0) {
                        herd.push(format!(
                            "clan {} turn {t}: {:.2} animals were {:.2}, no herding days",
                            c.id,
                            c.stock(),
                            herds[&c.id]
                        ));
                    }
                }
                if let Some(r) = &c.trading {
                    if r.days > 0.0 {
                        walks += 1;
                        empty += u32::from(weight(&r.offer) <= 1e-9);
                        if r.full > 0.99 && weight(&r.back) > 0.05 {
                            full.push(format!(
                                "clan {} at market {} turn {t}: offer {:.3}, back {:.3}",
                                c.id,
                                r.market,
                                weight(&r.offer),
                                weight(&r.back)
                            ));
                        }
                    } else if c.trade > 0.0 {
                        stay.push(format!("clan {} turn {t}: share {:.2}, nothing to carry, no days", c.id, c.trade));
                    }
                }
            }
            for m in w.markets.values() {
                let p = m.prices[OBSIDIAN];
                if p > 100.0 || p < 0.01 {
                    wild += 1;
                    let rows = m.cleared.iter().flat_map(|c| &c.rows);
                    theirs += u32::from(rows.filter(|r| r.from.is_some()).any(|r| r.brought[OBSIDIAN] > 0.0));
                }
            }
            for (i, u) in &w.units {
                over += u32::from(u.camp().is_some() && u.beasts > u.people * PACK.each + 1e-6);
                if was.get(i).is_some_and(|&p| u.people < p - 0.5) && held[i] > u.people + 0.5 && u.camp().is_some() {
                    back.push(format!(
                        "army {i} turn {t}: {:.1} people were {:.1}, {:.1} animals were {:.1}",
                        u.people, was[i], u.beasts, held[i]
                    ));
                }
            }
        }
        println!("{map} pick {pick}: herders with no animals {bare}; route-turns {walks}, offered nothing {empty}; obsidian past 100x {wild}, a visitor's {theirs}; army-turns over one animal a person {over}; starving {:.4}", f64::from(starving) / f64::from(turns));
        for (name, list) in
            [("herd kept", herd), ("stayed home", stay), ("full load", full), ("army after losses", back)]
        {
            println!("  {name}: {} cases; {}", list.len(), list.iter().take(3).cloned().collect::<Vec<_>>().join("; "));
        }
    }
}
