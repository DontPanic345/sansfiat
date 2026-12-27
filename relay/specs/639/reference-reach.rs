#[path = "reach_policy.rs"]
mod policy;
use engine::{judge::rank_of, stats, Action, Config, Phase, World};
use serde_json::json;
fn main() {
    let maps = engine::stage::RETRO;
    let rows = std::thread::scope(|scope| {
        let handles: Vec<_> = maps.into_iter().flat_map(|(size,seeds)| seeds.iter().map(move |&seed| (size,seed))).map(|(size,seed)| scope.spawn(move || {
            let mut pick = World::new(Config { seed, radius: engine::data::size_radius(size).unwrap(), ..Config::default() });
            while pick.phase == Phase::Pregame { pick.run(1); }
            let mut watched = pick.clone();
            watched.act(Action::ChooseCiv { civ:None }).unwrap();
            while !matches!(watched.phase,Phase::Over(_)) { watched.run(1); }
            let Phase::Over(ai_end) = watched.phase else { unreachable!() };
            let ai = stats::standing(&watched);
            let mut rows = Vec::new();
            for &civ in pick.civs.keys() {
                let mut w = pick.clone();
                w.act(Action::ChooseCiv { civ:Some(civ) }).unwrap();
                while !matches!(w.phase,Phase::Over(_)) {
                    for action in policy::orders(&w,civ) { let _ = w.act(action); }
                    w.act(Action::EndTurn).unwrap();
                }
                let Phase::Over(end) = w.phase else { unreachable!() };
                let standing = stats::standing(&w);
                rows.push(json!({"civ":civ,"ai":{"standing":ai[&civ],"rank":rank_of(&ai,civ),"end":ai_end},"reach":{"standing":standing[&civ],"rank":rank_of(&standing,civ),"end":end}}));
            }
            eprintln!("{size} {seed} finished");
            json!({"size":size,"seed":seed,"pick":pick.turn,"rows":rows})
        })).collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap())
            .collect::<Vec<_>>()
    });
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
}
