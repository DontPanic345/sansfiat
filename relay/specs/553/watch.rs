//! #553's watch: a led civ that does nothing, 60 turns from the pick: its beer, its feast and who walks to its capital's market.
//! Copy to engine/core/examples/watch.rs (don't commit it there): `watch SEED CIV_INDEX SIZE off on`, as `watch 9 2 small off on`
//! for Gold on small 9. A clan marked * isn't the civ's.
use engine::data::*; use engine::{Action, Config, Phase, World};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, k, size) = (a[1].parse().unwrap(), a[2].parse::<usize>().unwrap(), &a[3]);
    let mut base = World::new(Config { seed, radius: size_radius(size).unwrap(), ..Config::default() });
    while base.phase == Phase::Pregame { base.run(1); }
    let civ = *base.civs.keys().nth(k).unwrap();
    for set in &a[4..] {
        
        let mut w = base.clone(); w.config.beer = set != "off"; w.act(Action::ChooseCiv { civ: Some(civ) }).unwrap(); let pick = w.turn;
        println!("== {set}: civ {civ} capital {} market {} pick {pick}", w.civs[&civ].capital, w.civs[&civ].market);
        let mut was: Vec<u32> = vec![];
        while w.turn < pick + 60 && !matches!(w.phase, Phase::Over(_)) {
            w.act(Action::EndTurn).unwrap();
            let c = &w.civs[&civ]; let m = c.market; let cap = c.capital;
            let now: Vec<u32> = w.clans.values().filter(|c| c.market == Some(m)).map(|c| c.id).collect();
            let came: Vec<String> = now.iter().filter(|i| !was.contains(i)).map(|i| format!("{i}{}", if w.clans[i].civ == Some(civ) { "" } else { "*" })).collect();
            let t = w.turn - pick;
            if t <= 12 || t % 10 == 0 {
                let br: Vec<String> = w.clans.values().filter(|c| c.brewed > 0.01 && c.market == Some(m)).take(4).map(|c| format!("{}:{:.2}/{:.2}", c.id, c.brewed, c.store[BEER])).collect();
                println!("+{t} clans {} homes {} feast {:.2} beer {:.2} brewers {} [{}] came {}", now.len(), w.clans.values().filter(|c| c.home == cap).count(), w.markets[&m].feast, w.civs[&civ].store[BEER], w.clans.values().filter(|c| c.brewed > 0.01 && c.civ == Some(civ)).count(), br.join(" "), came.join(","));
            }
            was = now;
        }
    }
}
