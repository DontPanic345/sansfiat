// The #547 benchmark's rival: one game where one seat is led and the rest play on the AI.
// grade.py copies it into an arm's `engine/core/examples/` and runs it there, so the arm's own AI
// plays every other seat. The led seat plays the arm's planner (`units::plan`, as `script::Auto`
// does), so its gifts, claims, musters, defence of its capital and attacks are the AI's. In
// `greedy` mode, each time the planner sends an army to a clan's home away from a capital, to win
// it or to defend it, the army goes instead to the nearest such home not its own that no other
// army of the seat was sent to this turn, which is all the strategy the scripted player has: it never defends a clan
// and never weighs one clan against another. `ai` mode passes every order through, so the two
// modes differ only in which clans the seat's armies go for. It uses only what the base commit
// has: `World::act`, `units::plan`, `land::steps` and `stats::standing`.
//
// cargo run --release -p engine --example bench547rival -- SEED RADIUS AFTER SEAT ai|greedy
//
// SEAT is 1-based, in civ id order at the pick. It prints one line of JSON when the game ends or
// AFTER turns past the pick have passed: the seat's civ, every civ's Standing, the seat's place,
// and how many of the planner's clan moves the script redirected.

use engine::world::{Action, Phase};
use engine::{land, stats, units, Order, World, Config};
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let num = |i: usize, d: u32| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    let mut config = Config::default();
    config.seed = num(0, 2);
    config.radius = num(1, 16) as i32;
    let after = num(2, 200);
    let seat = num(3, 1) as usize;
    let greedy = args.get(4).map(String::as_str) == Some("greedy");
    let mut w = World::new(config);
    let mut pick = None;
    let (mut clan_moves, mut redirected) = (0usize, 0usize);
    // A game that never reaches the pick has nothing to score.
    while w.turn < 2000 {
        if w.phase == Phase::Choose {
            let civ = w.civs.keys().nth(seat - 1).copied();
            w.act(Action::ChooseCiv { civ }).expect("a civ can be chosen at the pick");
            pick = Some(w.turn);
        }
        if let (Some(p), Some(me)) = (pick, w.player) {
            if w.turn >= p + after || w.phase != Phase::Main {
                break;
            }
            let mut sent: Vec<usize> = Vec::new();
            units::plan(&mut w, me, &mut |w, civ, d| match d {
                units::Decision::Order(Order::Move { unit, to }) if greedy && clan_move(w, unit, to) => {
                    clan_moves += 1;
                    let goal = nearest(w, civ, unit, &sent).unwrap_or(to);
                    redirected += usize::from(goal != to);
                    sent.push(goal);
                    w.act(Action::Order { civ, order: Order::Move { unit, to: goal } })
                }
                units::Decision::Order(order) => w.act(Action::Order { civ, order }),
                units::Decision::Gift(food) => w.act(Action::SetGift { food }),
            });
        }
        w.act(Action::EndTurn).expect("ending a turn is always allowed");
    }
    let me = w.player;
    let standing: Vec<(u32, f64)> = stats::standing(&w).into_iter().collect();
    let mine = standing.iter().find(|(c, _)| Some(*c) == me).map(|(_, s)| *s).unwrap_or(0.0);
    let place = 1 + standing.iter().filter(|(c, s)| Some(*c) != me && *s > mine).count();
    let total: f64 = standing.iter().map(|(_, s)| s.max(0.0)).sum();
    println!(
        "{}",
        json!({
            "seat": seat, "civ": me, "mode": if greedy { "greedy" } else { "ai" },
            "pick": pick, "turn": w.turn, "clan_moves": clan_moves, "redirected": redirected, "place": place, "civs": standing.len(),
            "share": if total > 0.0 { mine.max(0.0) / total } else { 0.0 },
            "standing": standing.iter().map(|(c, s)| (c.to_string(), json!(s))).collect::<serde_json::Map<_, _>>(),
        })
    );
}

// Whether a tile is a civ's capital: a march there is on the capital, not on a clan.
fn capital(w: &World, tile: usize) -> bool {
    w.civs.values().any(|c| c.capital == tile)
}

// Whether the planner's move sends army `unit` to the home of a clan that isn't at a capital.
fn clan_move(w: &World, unit: u32, to: usize) -> bool {
    w.units.get(&unit).is_some_and(|u| u.camp().is_some())
        && !capital(w, to)
        && w.clans.values().any(|c| c.home == to && c.people > 0.0)
}

// The nearest clan home to army `unit` that isn't `civ`'s, isn't at a capital and isn't in `sent`
// (more people first on a tie, then the lower tile).
fn nearest(w: &World, civ: u32, unit: u32, sent: &[usize]) -> Option<usize> {
    let at = w.units.get(&unit)?.home;
    w.clans
        .values()
        .filter(|c| c.civ != Some(civ) && c.people > 0.0 && !capital(w, c.home) && !sent.contains(&c.home))
        .map(|c| (land::steps(w, at, c.home), -((c.people * 1000.0) as i64), c.home))
        .min()
        .map(|g| g.2)
}
