//! One-off accounting probe for the control and the spoilage experiment.
use engine::data::{size_radius, GRAIN, SALT};
use engine::market::total;
use engine::{Action, Config, Phase, World, N, TURN};

fn probe(size: &str, seed: u32) {
    let config = Config {
        seed,
        radius: size_radius(size).unwrap(),
        limit: Some(12),
        ..Config::default()
    };
    let mut world = World::new(config);
    let mut checks = 0;
    let mut minimum = 0.0_f64;
    let mut trade_delta = 0.0_f64;
    let mut location = String::new();
    loop {
        if world.phase == Phase::Choose {
            let civ = world.civs.keys().next().copied().unwrap();
            world.act(Action::ChooseCiv { civ: Some(civ) }).unwrap();
        }
        if matches!(world.phase, Phase::Over(_)) {
            break;
        }
        if world.turn < 3 || world.phase == Phase::Main {
            let mut observed = world.clone();
            let mut previous = 0.0;
            for step in TURN {
                (step.run)(&mut observed);
                let baskets = observed
                    .clans
                    .values()
                    .map(|clan| {
                        if matches!(step.name, "harvest" | "trade") {
                            &clan.basket
                        } else {
                            &clan.store
                        }
                    })
                    .chain(observed.civs.values().map(|civ| &civ.store))
                    .chain(observed.units.values().map(|unit| &unit.store))
                    .chain(observed.settlements.values().map(|s| &s.store))
                    .chain(
                        observed
                            .units
                            .values()
                            .filter_map(|u| u.stall.as_ref().map(|s| &s.food)),
                    );
                let mut food = 0.0;
                for basket in baskets {
                    food += total(basket);
                    for &amount in basket {
                        assert!(amount.is_finite());
                        if amount < minimum {
                            minimum = amount;
                            location = format!("{} {}", world.turn, step.name);
                        }
                    }
                }
                if step.name == "trade" {
                    trade_delta = trade_delta.max((food - previous).abs());
                }
                previous = food;
                checks += 1;
            }
        }
        world.act(Action::EndTurn).unwrap();
    }
    println!("{size} {seed} pick {} checkpoints {checks} min {minimum:e} {location} trade delta {trade_delta:e}", world.picked.unwrap());
}

fn main() {
    let mut basket = [0.0; N];
    basket[GRAIN] = 100.0;
    basket[SALT] = 0.0035;
    engine::actors::spoil(&mut basket);
    println!("salt after spoilage: {:?}", basket[SALT]);
    for (size, seeds) in engine::stage::RETRO {
        for &seed in seeds {
            probe(size, seed);
        }
    }
}
