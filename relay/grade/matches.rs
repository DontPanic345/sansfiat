// The grader's match game: a seat played by one planner against every other civ on the base commit's
// planner. matches.mjs copies it into a build's `engine/core/examples/` as `grade_match.rs`, after
// grafting the base's planner in as `units::ai_base` (its `ai()` runs with the build's `ai` step off).
//
// cargo run --release -p engine --example grade_match -- SIZE SEED SEAT SALTS build|base|both AFTER
//
// SEAT is 1-based in civ id order at the pick, or `all`. SALTS is a list, `0,1,2`: a salt is that many
// extra rolls of the world's rng after the pick (as `sweep --judge --floor` adds them). `build` seats
// the build's planner (`units::plan`), `base` seats the base's (`units::ai_base::plan`), and `both`
// plays both twins from one pre-game, forked at the pick. One line of JSON a game: the seat's civ,
// every civ's Standing and the seat's share and place AFTER turns past the pick, or at the end.

use engine::world::{Action, Phase};
use engine::{rng, stats, units, Config, World};
use serde_json::json;

const RADIUS: [(&str, i32); 3] = [("small", 16), ("medium", 24), ("large", 32)];

// The pre-game, to the pick.
fn to_pick(config: Config) -> World {
    let mut w = World::new(config);
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w
}

// Every civ not `seat`'s plays the base planner, `seat` the build's or the base's.
fn play(mut w: World, seat: usize, salt: u32, base: bool, after: u32) -> World {
    let civ = w.civs.keys().nth(seat - 1).copied();
    w.act(Action::ChooseCiv { civ }).expect("a civ can be chosen at the pick");
    for _ in 0..salt {
        rng::rand(&mut w.rng);
    }
    w.config.ai = false;
    let start = w.turn;
    while w.turn < start + after && w.phase == Phase::Main {
        if let Some(me) = w.player {
            if base {
                units::ai_base::plan(&mut w, me, &mut |w, civ, d| match d {
                    units::ai_base::Decision::Order(order) => w.act(Action::Order { civ, order }),
                    units::ai_base::Decision::Gift(food) => w.act(Action::SetGift { food }),
                });
            } else {
                units::plan(&mut w, me, &mut |w, civ, d| match d {
                    units::Decision::Order(order) => w.act(Action::Order { civ, order }),
                    units::Decision::Gift(food) => w.act(Action::SetGift { food }),
                });
            }
        }
        units::ai_base::ai(&mut w);
        w.act(Action::EndTurn).expect("ending a turn is always allowed");
    }
    w
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let size = args.first().map(String::as_str).unwrap_or("small");
    let radius = RADIUS.iter().find(|r| r.0 == size).map_or(16, |r| r.1);
    let mut config = Config::default();
    config.seed = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(2);
    config.radius = radius;
    let salts: Vec<u32> = args.get(3).map_or(vec![0], |s| s.split(',').filter_map(|x| x.parse().ok()).collect());
    let mode = args.get(4).map(String::as_str).unwrap_or("both");
    let after: u32 = args.get(5).and_then(|s| s.parse().ok()).unwrap_or(200);
    let pick = to_pick(config);
    let seats = pick.civs.len();
    let wanted: Vec<usize> = match args.get(2).map(String::as_str) {
        Some("all") | None => (1..=seats).collect(),
        Some(s) => vec![s.parse().expect("a seat is a number or all")],
    };
    for &salt in &salts {
        for &seat in &wanted {
            for base in [false, true] {
                if (mode == "build" && base) || (mode == "base" && !base) {
                    continue;
                }
                let w = play(pick.clone(), seat, salt, base, after);
                let me = w.player;
                let standing: Vec<(u32, f64)> = stats::standing(&w).into_iter().collect();
                let mine = standing.iter().find(|(c, _)| Some(*c) == me).map(|(_, s)| *s).unwrap_or(0.0);
                let place = 1 + standing.iter().filter(|(c, s)| Some(*c) != me && *s > mine).count();
                let total: f64 = standing.iter().map(|(_, s)| s.max(0.0)).sum();
                println!(
                    "{}",
                    json!({
                        "map": format!("{size}:{}", config.seed), "seat": seat, "salt": salt, "mode": if base { "base" } else { "build" },
                        "civ": me, "turn": w.turn, "place": place, "civs": standing.len(),
                        "share": if total > 0.0 { mine.max(0.0) / total } else { 0.0 },
                        "standing": standing.iter().map(|(c, s)| (c.to_string(), json!(s))).collect::<serde_json::Map<_, _>>(),
                    })
                );
            }
        }
    }
}

