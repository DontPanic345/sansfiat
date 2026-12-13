// The #547 benchmark's probe: one all-AI game, a line of JSON per turn from the pick on.
// grade.py copies it into an arm's `engine/core/examples/` and runs it there, so it builds
// against that arm's engine. It reads the world through its serde names, which every arm
// inherits from the base commit, and through `World::new`, `World::run` and
// `stats::standing`, which the base commit has. It never changes the world. `moves` is the
// turn's `ClanJoined` and `ClanLeft` events, so the grader can tell a leaning from a rule.
//
// With SAVE, it writes the game's save there at the end, so `sansfiat inspect` can read any unit's
// reasons at any turn. With `near`, each line also gives each army what was around it, for the
// judged decision moments: the clan homes within `NEAR` steps (none at a capital), with each
// one's civ, people, steps and the armies on it, and the steps from the army's civ's capital to
// the nearest rival army.
//
// cargo run --release -p engine --example bench547 -- SEED RADIUS TURNS [SAVE|-] [near]

use engine::{land, stats, Config, World};

/// How far around an army `near` looks, in steps.
const NEAR: i32 = 12;
use serde_json::{json, Value};

fn get<'a>(v: &'a Value, k: &str) -> &'a Value {
    v.get(k).unwrap_or(&Value::Null)
}

// A map's values as a list, or a list as itself.
fn rows(v: &Value) -> Vec<&Value> {
    match v {
        Value::Object(m) => m.values().collect(),
        Value::Array(a) => a.iter().collect(),
        _ => vec![],
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: u32| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let mut config = Config::default();
    config.seed = num(0, 2);
    config.radius = num(1, 16) as i32;
    let turns = num(2, 560);
    let near = args.get(4).map(String::as_str) == Some("near");
    let mut w = World::new(config);
    let mut picked = false;
    let mut seen = 0;
    while w.turn < turns {
        w.run(1);
        let v = serde_json::to_value(&w).expect("a world serialises");
        // This turn's joins and leavings, with what brought each: the events since the last turn.
        // `events` isn't serialised with the world, so read it straight.
        let events = serde_json::to_value(&w.events).expect("events serialise");
        let events = rows(&events);
        let moves: Vec<Value> = events
            .iter()
            .skip(seen)
            .filter(|e| matches!(get(e, "kind").as_str().map(str::to_lowercase).as_deref(), Some("clanjoined" | "clanleft")))
            .map(|e| json!([get(e, "clan"), get(e, "kind"), get(e, "civ"), get(e, "other"), get(e, "by")]))
            .collect();
        seen = events.len();
        let phase = get(&v, "phase").as_str().unwrap_or("").to_string();
        if !picked && w.player.is_none() && phase != "pregame" && phase != "choose" {
            picked = true;
        }
        if !picked {
            continue;
        }
        let clans: Vec<Value> = rows(get(&v, "clans"))
            .iter()
            .map(|c| json!([get(c, "id"), get(c, "home"), get(c, "civ"), get(c, "people"), get(c, "freed")]))
            .collect();
        let units: Vec<Value> = rows(get(&v, "units"))
            .iter()
            .map(|u| json!([get(u, "id"), get(u, "civ"), get(u, "kind"), get(u, "home"), get(u, "dest"), get(u, "people")]))
            .collect();
        let civs: Vec<Value> = rows(get(&v, "civs"))
            .iter()
            .map(|c| json!([get(c, "id"), get(c, "name"), get(c, "capital"), get(c, "fallen"), get(c, "claim")]))
            .collect();
        let standing: Value = stats::standing(&w).into_iter().map(|(k, s)| (k.to_string(), json!(s))).collect::<serde_json::Map<_, _>>().into();
        let mut line = json!({ "turn": w.turn, "phase": phase, "clans": clans, "units": units, "civs": civs, "standing": standing, "moves": moves });
        if near {
            line["near"] = around(&w);
        }
        println!("{line}");
    }
    if let Some(path) = args.get(3).filter(|p| p.as_str() != "-") {
        std::fs::write(path, serde_json::to_string(&w.save()).expect("a save serialises")).expect("the save is written");
    }
}

// Each army's surroundings: `[id, civ, at, dest, homes, threat]`, where `homes` is
// `[tile, civ, people, steps, [civs with an army on it]]` for each clan home within `NEAR` steps
// that isn't at a capital, and `threat` is the steps from its civ's capital to the nearest rival
// army, with its civ's armies within 2 steps of that capital.
fn around(w: &World) -> Value {
    let capitals: Vec<usize> = w.civs.values().map(|c| c.capital).collect();
    let camps: Vec<_> = w.units.values().filter(|u| u.camp().is_some() && u.people > 0.0).collect();
    let on = |tile: usize| -> Vec<u32> {
        let mut v: Vec<u32> = camps.iter().filter(|u| u.home == tile).map(|u| u.civ).collect();
        v.dedup();
        v
    };
    camps
        .iter()
        .filter(|u| Some(u.civ) != w.player)
        .map(|u| {
            let homes: Vec<Value> = w
                .clans
                .values()
                .filter(|c| c.people > 0.0 && !capitals.contains(&c.home))
                .filter_map(|c| {
                    let d = land::steps(w, u.home, c.home);
                    (d <= NEAR).then(|| json!([c.home, c.civ, (c.people * 10.0).round() / 10.0, d, on(c.home)]))
                })
                .collect();
            let capital = w.civs.get(&u.civ).map(|c| c.capital);
            let threat = capital.map(|cap| {
                let rival = camps.iter().filter(|o| o.civ != u.civ).map(|o| land::steps(w, cap, o.home)).min();
                let guards = camps.iter().filter(|o| o.civ == u.civ && land::steps(w, cap, o.home) <= 2).count();
                json!([rival, guards])
            });
            let dest = serde_json::to_value(&**u).ok().map(|v| get(&v, "dest").clone()).unwrap_or(Value::Null);
            json!([u.id, u.civ, u.home, dest, homes, threat])
        })
        .collect()
}
