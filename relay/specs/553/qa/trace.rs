//! #553 QA: a civ's capital market turn by turn. Copy to engine/core/examples/qatrace.rs; args: size:seed CIVNAME every turns
use engine::data::*;
use engine::{Action, Config, Phase, World};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (size, seed) = a[0].split_once(':').unwrap();
    let mut w0 = World::new(Config { seed: seed.parse().unwrap(), radius: size_radius(size).unwrap(), ..Config::default() });
    while w0.phase == Phase::Pregame { w0.run(1); }
    let id = w0.civs.values().find(|c| c.name == a[1]).unwrap().id;
    let (every, n): (u32, u32) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    for on in [true, false] {
        let mut w = w0.clone();
        w.config.beer = on;
        w.act(Action::ChooseCiv { civ: None }).unwrap();
        println!("beer {on}: t, clans at market (own/other), starving of them, feast, usual, civ beer held, settled brewers there, world clans starving");
        for t in 1..=n {
            w.run(1);
            if t % every != 0 { continue }
            let Some(c) = w.civs.get(&id) else { break };
            let m = &w.markets[&c.market];
            let k: Vec<_> = w.clans.values().filter(|k| k.market == Some(c.market)).collect();
            println!("{t:4} {:3}/{:3} starv {:2} feast {:.2} usual {:.2} beer {:5.1} brewed_there {:.1} out {}", k.iter().filter(|k| k.civ == Some(id)).count(), k.iter().filter(|k| k.civ != Some(id)).count(), k.iter().filter(|k| k.starving).count(), m.feast, m.usual, c.actor.store[BEER], k.iter().map(|k| k.brewed).sum::<f64>(), c.is_out());
        }
    }
}
