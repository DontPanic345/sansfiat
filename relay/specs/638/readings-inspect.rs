// Stream inspect readings from one native replay per map. readings.py builds this outside the engine.
use engine::events::{Event, EventKind};
use engine::{civs, inspect, stats, units, Config, Phase, World};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn army_walks(w: &World, event: &Event) -> Value {
    let walks: Vec<_> = w
        .units
        .values()
        .filter(|u| Some(u.civ) == event.other && u.camp().is_some())
        .map(|u| {
            let turns = units::path_between(w, u.home, event.tile)
                .map(|(path, _)| units::turns(w, &path, u.home, 0.0));
            json!([u.id, turns])
        })
        .collect();
    json!([event.clan, event.other, walks])
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let radius = args[1].parse().unwrap();
    let seed = args[2].parse().unwrap();
    let pick: u32 = args[3].parse().unwrap();
    let sample_reasons = args[4] == "reasons";
    let mut w = World::new(Config {
        seed,
        radius,
        ..Config::default()
    });
    w.run(pick);
    assert_eq!(w.phase, Phase::Choose);
    assert!(w.end.is_some());

    while w.turn <= pick + 200 {
        let camps: Vec<_> = w.units.values().filter(|u| u.camp().is_some()).collect();
        let reasons: Vec<_> = camps
            .iter()
            .filter(|_| sample_reasons && w.turn > pick && (w.turn - pick).is_multiple_of(20))
            .map(|u| {
                let reading = inspect::inspect(&w, inspect::Target::Id(u.id)).unwrap();
                json!([u.id, u.civ, reading["at"], u.dest(), reading["notes"][0]])
            })
            .collect();
        let walkers: Vec<_> = w
            .events
            .iter()
            .rev()
            .take_while(|e| e.turn + 1 == w.turn)
            .filter(|e| e.kind == EventKind::ClanFreed)
            .map(|e| army_walks(&w, e))
            .collect();
        let clans: BTreeMap<_, _> = w
            .clans
            .iter()
            .map(|(&id, k)| (id, (k.home, k.civ)))
            .collect();
        let armies: Vec<_> = camps.iter().map(|u| (u.id, u.civ, u.home)).collect();
        let claims: BTreeMap<_, _> = civs::alive(&w)
            .flat_map(|c| c.claim.iter().map(|&tile| (tile, c.id)))
            .collect();
        let alive: Vec<_> = civs::alive(&w).map(|c| c.id).collect();
        let standing = stats::standing(&w);
        println!(
            "{}",
            json!({
                "turn": w.turn, "clans": clans, "armies": armies, "claims": claims,
                "civs": w.civs.iter().map(|(&id, c)| (id, &c.name)).collect::<BTreeMap<_, _>>(),
                "standing": standing, "alive": alive, "walks": walkers, "reasons": reasons,
                "pregame": w.end,
            })
        );
        if w.turn == pick + 200 {
            break;
        }
        w.run(1);
    }
}
