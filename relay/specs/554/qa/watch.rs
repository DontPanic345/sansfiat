//! #554 QA: all-AI watch of a retro map, reading every route and clearing row each turn.
//! Copy to engine/core/examples/qa_watch.rs; from engine:
//!   cargo run --release -p engine --example qa_watch -- small:2 medium:9 [--turns 300]
use engine::data::*;
use engine::market::weight;
use engine::markets::clearing::Owner;
use engine::{civs, trading, Action, Config, Phase, World};
use std::collections::{BTreeMap, BTreeSet};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let turns: u32 = args.iter().position(|a| a == "--turns").map_or(300, |i| args[i + 1].parse().unwrap());
    for map in args.iter().filter(|a| a.contains(':')) {
        let (size, seed) = map.split_once(':').unwrap();
        for trade in [true, false] {
            run(size, seed.parse().unwrap(), trade, turns);
        }
    }
}

fn run(size: &str, seed: u32, trade: bool, turns: u32) {
    let mut w = World::new(Config { seed, radius: size_radius(size).unwrap(), trade, ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let start = w.turn;
    let (mut clan_turns, mut starving, mut route_turns, mut offered, mut got_back, mut gave_only) = (0, 0, 0, 0, 0, 0);
    let (mut over_labour, mut max_bal, mut dup, mut missing_row, mut same_market, mut rival_inner, mut bad_ends) =
        (0, 0.0f64, 0, 0, 0, 0, 0);
    let (mut full, mut max_share, mut cuts) = (BTreeSet::new(), 0.0f64, Vec::new());
    let (mut max_route_age, mut kept_losing) = (0, Vec::new());
    let mut losing: BTreeMap<u32, u32> = BTreeMap::new();
    let mut prev: BTreeMap<u32, (u32, f64, f64)> = BTreeMap::new();
    // share change after a trip, by the sign of the food it brought: (up, same, down)
    let mut change = [[0u32; 3]; 2];
    let (mut net_food, mut days) = (0.0, 0.0);
    let mut windows = Vec::new();
    let mut unexplained = Vec::new();
    let mut empty = 0;
    let mut win = (0u32, 0u32, 0u32);
    for n in 1..=turns {
        w.run(1);
        let mut rows: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        for m in w.markets.values() {
            for cl in &m.cleared {
                let mut net = [0.0; N];
                for r in &cl.rows {
                    for g in 0..N {
                        net[g] += r.net[g];
                    }
                    if let Owner::Clan(id) = r.owner {
                        *rows.entry((m.id, id)).or_insert(0) += 1;
                    }
                }
                for g in 0..N {
                    max_bal = max_bal.max(net[g].abs());
                }
            }
        }
        dup += rows.values().filter(|&&v| v > 1).count();
        for c in w.clans.values() {
            clan_turns += 1;
            starving += c.starving as u32;
            win.0 += 1;
            win.1 += c.starving as u32;
            if c.worked.iter().sum::<f64>() > c.people * CLAN.work * 1.15 {
                over_labour += 1;
            }
            if trading::trader(c) {
                full.insert(c.id);
            }
            max_share = max_share.max(c.trade);
            if let Some(e) = &c.route_end {
                if e.why == trading::Why::Cut && e.turn + 1 == w.turn {
                    cuts.push((w.turn - start, c.id, e.tile, e.by));
                }
            }
            let Some(t) = &c.trading else {
                losing.remove(&c.id);
                prev.remove(&c.id);
                continue;
            };
            route_turns += 1;
            win.2 += 1;
            max_route_age = max_route_age.max(t.age);
            if t.market == t.home || Some(t.home) != c.market {
                same_market += 1;
            }
            let (a, b) = (&w.markets.get(&t.home), &w.markets.get(&t.market));
            if a.map(|m| m.tile) != t.path.first().copied() || b.map(|m| m.tile) != t.path.last().copied() {
                bad_ends += 1;
            }
            if let Some(v) = c.civ {
                let k = t.path.len().saturating_sub(1);
                // Read after the turn: a claim or an army's move this turn may have crossed it since `go`.
                if t.path.iter().take(k).skip(1).any(|&i| civs::holder(&w, i).is_some_and(|h| h != v)) {
                    rival_inner += 1;
                }
            }
            if t.days > 0.0 {
                empty += (weight(&t.offer) <= 1e-9) as u32;
                offered += (weight(&t.offer) > 1e-9) as u32;
                if weight(&t.offer) > 1e-9 {
                    let gained: f64 = (0..N).map(|g| (t.back[g] - t.offer[g]).max(0.0)).sum();
                    got_back += (gained > 1e-9) as u32;
                    gave_only += (gained <= 1e-9 && (0..N).any(|g| t.offer[g] - t.back[g] > 1e-9)) as u32;
                }
                if !rows.contains_key(&(t.home, c.id)) || !rows.contains_key(&(t.market, c.id)) {
                    missing_row += 1;
                    let has = |m: u32| !w.markets[&m].cleared.is_empty();
                    if has(t.home) && has(t.market) {
                        unexplained.push((n, c.id, t.home, t.market, rows.contains_key(&(t.home, c.id)), rows.contains_key(&(t.market, c.id)), weight(&t.offer), t.days));
                    }
                }
                net_food += t.realised;
                days += t.days;
                if weight(&t.back) > t.days / t.cost * t.load * (1.0 + 1e-6) {
                    max_bal = 99.0;
                }
            }
            let l = losing.entry(c.id).or_insert(0);
            *l = if t.days > 0.0 && t.realised <= 1e-9 { *l + 1 } else { 0 };
            if *l == 5 {
                kept_losing.push((n, c.id, t.rate, c.trade, t.realised));
            }
            if let Some(&(market, share, realised)) = prev.get(&c.id) {
                if market == t.market {
                    let way = if c.trade > share + 1e-9 { 0 } else if c.trade < share - 1e-9 { 2 } else { 1 };
                    change[(realised <= 1e-9) as usize][way] += 1;
                }
            }
            prev.insert(c.id, (t.market, c.trade, t.realised));
        }
        if n % 50 == 0 {
            windows.push(format!("+{n}: starving {}/{} routes {}", win.1, win.0, win.2));
            win = (0, 0, 0);
        }
    }
    println!("== {size} {seed} trade={trade} turns={turns}");
    println!(" clans {} people {:.0} starving {starving}/{clan_turns} = {:.2}%", w.clans.len(), w.clans.values().map(|c| c.people).sum::<f64>(), 100.0 * starving as f64 / clan_turns as f64);
    println!(" route-turns {route_turns} offered {offered} gained {got_back} gave-for-nothing {gave_only} food/day {:.3} (net {net_food:.1} over {days:.0} days)", if days > 0.0 { net_food / days } else { 0.0 });
    println!(" empty offers {empty}; missing row with both markets cleared {} {:?}", unexplained.len(), unexplained.iter().take(6).collect::<Vec<_>>());
    println!(" full traders {} {:?} max share {max_share:.2} max route age {max_route_age}", full.len(), full.iter().take(8).collect::<Vec<_>>());
    println!(" over-labour {over_labour} max balance err {max_bal:.2e} dup rows {dup} missing row {missing_row} bad pair {same_market} bad path ends {bad_ends} rival inner after turn {rival_inner}");
    println!(" share next turn after a gaining trip up/same/down {:?}; after a no-gain trip {:?}", change[0], change[1]);
    println!(" cuts {} {:?}", cuts.len(), cuts.iter().take(12).collect::<Vec<_>>());
    println!(" 5 no-gain trips running {} {:?}", kept_losing.len(), kept_losing.iter().take(6).collect::<Vec<_>>());
    println!(" {}", windows.join(" | "));
}
