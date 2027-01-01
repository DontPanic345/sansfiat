//! #553 QA D3: a civ's leaning from its market's clans, by food gift and beer gift. args: size:seed CIVNAME turns
use engine::data::*;
use engine::{Action, Config, Phase, World};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (size, seed) = a[0].split_once(':').unwrap();
    let mut w0 = World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), ..Config::default() });
    while w0.phase == Phase::Pregame { w0.run(1); }
    let id = w0.civs.values().find(|c| c.name == a[1]).unwrap().id;
    let n: u32 = a[2].parse().unwrap();
    for (food, beer) in [(0.0, 0.0), (2.0, 0.0), (0.0, 4.0), (2.0, 4.0)] {
        let mut w = w0.clone();
        w.act(Action::ChooseCiv { civ: Some(id) }).unwrap();
        w.act(Action::SetGift { food }).unwrap();
        w.act(Action::SetFeast { beer }).unwrap();
        for _ in 0..n { w.run(1); }
        let (mut lean, mut who) = (0.0, 0);
        for c in w.clans.values() { if let Some(l) = c.leaning.get(&id) { if c.civ != Some(id) && *l > 0.0 { lean += l; who += 1; } } }
        let given = w.civs[&id].gifted;
        println!("{} {} +{n}: food gift {food} beer {beer}: {who} clans not its own lean to it, total {lean:.2}; food given {given:.1}; joined {}", a[0], a[1], w.civs[&id].joined);
    }
}
