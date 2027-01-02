// The grader's match game: a seat played by one planner against every other civ on the base commit's
// planner, with a defence on top. matches.mjs copies it into a build's `engine/core/examples/` as
// `grade_match.rs`, after grafting the base's planner in as `units::ai_base` (its `ai()` runs with the
// build's `ai` step off).
//
// cargo run --release -p engine --example grade_match -- SIZE SEED SEAT SALTS build|base|both AFTER [defend|plain]
//
// `defend` (the default) has every civ but the seat's answer for its clans after the base planner moves:
// the base planner never defends a clan, so without it any planner that takes clans rates above its twin,
// a rusher most of all. Each turn, a civ's nearest free army within `REACH` steps goes to each clan home
// that was its own and is no longer (to win it back), and to each of its own homes with another civ's
// army within `THREAT` steps, more people first. `plain` plays the base planner alone.
//
// SEAT is 1-based in civ id order at the pick, or `all`. SALTS is a list, `0,1,2`: a salt is that many
// extra rolls of the world's rng after the pick (as `sweep --judge --floor` adds them). `build` seats
// the build's planner (`units::plan`), `base` seats the base's (`units::ai_base::plan`), and `both`
// plays both twins from one pre-game, forked at the pick. One line of JSON a game: the seat's civ,
// every civ's Standing and the seat's share and place AFTER turns past the pick, or at the end.

use engine::orders::Order;
use engine::world::{Action, Phase};
use engine::{land, rng, stats, units, Config, World};
use serde_json::json;
use std::collections::BTreeMap;

// How far an army goes to answer for a clan, and how near another civ's army must be to be a threat.
const REACH: i32 = 10;
const THREAT: i32 = 2;

const RADIUS: [(&str, i32); 3] = [("small", 16), ("medium", 24), ("large", 32)];

// The pre-game, to the pick.
fn to_pick(config: Config) -> World {
    let mut w = World::new(config);
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w
}

// The defence: every civ but `me` sends its nearest free army to each clan it lost and to each of its
// clans under threat. `owner` is each clan's last civ, kept across turns.
fn defend(w: &mut World, me: Option<u32>, owner: &mut BTreeMap<u32, u32>) {
    for c in w.clans.values() {
        if let Some(civ) = c.civ {
            owner.insert(c.id, civ);
        }
    }
    let civs: Vec<u32> = w.civs.iter().filter(|(id, c)| Some(**id) != me && !c.is_out()).map(|(id, _)| *id).collect();
    for civ in civs {
        let mut goals: Vec<(i64, usize)> = w
            .clans
            .values()
            .filter(|c| c.people > 0.0 && owner.get(&c.id) == Some(&civ))
            .filter(|c| {
                c.civ != Some(civ)
                    || w.units.values().any(|u| u.civ != civ && u.camp().is_some() && land::steps(w, u.home, c.home) <= THREAT)
            })
            .map(|c| (-((c.people * 1000.0) as i64), c.home))
            .collect();
        goals.sort();
        goals.dedup_by_key(|g| g.1);
        let mut free: Vec<(u32, usize)> = w.units.values().filter(|u| u.civ == civ && u.camp().is_some()).map(|u| (u.id, u.home)).collect();
        for (_, to) in goals {
            let Some(k) = free.iter().enumerate().map(|(k, f)| (land::steps(w, f.1, to), f.0, k)).filter(|x| x.0 <= REACH).min().map(|x| x.2) else { continue };
            let (unit, _) = free.remove(k);
            let _ = w.order(civ, Order::Move { unit, to });
        }
    }
}

// Every civ not `seat`'s plays the base planner, `seat` the build's or the base's; with `guard`, the others
// also defend their clans.
fn play(mut w: World, seat: usize, salt: u32, base: bool, after: u32, guard: bool) -> World {
    let mut owner = BTreeMap::new();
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
        if guard {
            let me = w.player;
            defend(&mut w, me, &mut owner);
        }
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
    let guard = args.get(6).map(String::as_str) != Some("plain");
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
                let w = play(pick.clone(), seat, salt, base, after, guard);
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

