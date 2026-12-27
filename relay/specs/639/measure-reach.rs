// Scratch native harness. Copy to engine/core/examples/measure-reach/main.rs and
// copy cli/src/sweep_reach.rs beside it as policy.rs. Run with the page save and output directory.
#[path = "policy.rs"]
mod policy;
use engine::data::UNIT;
use engine::events::{By, EventKind};
use engine::{land, stats, units, Action, Config, Phase, Save, World};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path};

fn write(path: &Path, world: &World) {
    fs::write(path, serde_json::to_string(&world.save()).unwrap()).unwrap();
}

fn replay_reach(page: &Path, out: &Path) {
    let mut page: Save = serde_json::from_str(&fs::read_to_string(page).unwrap()).unwrap();
    let from_page = World::replay(&page).unwrap();
    let civ = from_page.player.unwrap();
    let page_digest = stats::digest(&from_page);
    let state_digest = stats::state_digest(&from_page);
    // The page omits the capital root in the paint order. The historical text offer
    // lists it explicitly. Replay the pick and issue the exact historical orders.
    page.log.truncate(page.log.len() - 3);
    let mut w = World::replay(&page).unwrap();
    let opening = policy::orders(&w, civ);
    for action in &opening {
        w.act(action.clone()).unwrap();
    }
    w.act(Action::EndTurn).unwrap();
    assert_eq!(stats::state_digest(&w), state_digest);
    let first_digest = stats::digest(&w);
    while !matches!(w.phase, Phase::Over(_)) {
        for action in policy::orders(&w, civ) {
            let _ = w.act(action);
        }
        w.act(Action::EndTurn).unwrap();
    }
    write(&out.join("reach-red-end.json"), &w);
    let final_digest = stats::digest(&w);
    let replay = World::replay(&w.save()).unwrap();
    assert_eq!(final_digest, stats::digest(&replay));
    let total = replay.clans.values().map(|k| k.people).sum::<f64>()
        + replay.units.values().map(|u| u.people).sum::<f64>();
    let mut people: BTreeMap<_, f64> = replay.civs.keys().map(|&c| (c, 0.0)).collect();
    for clan in replay.clans.values() {
        if let Some(c) = clan.civ {
            *people.get_mut(&c).unwrap() += clan.people;
        }
    }
    for unit in replay.units.values() {
        *people.get_mut(&unit.civ).unwrap() += unit.people;
    }
    let shares: BTreeMap<_, _> = people.iter().map(|(&c, &n)| (c, n / total)).collect();
    let rank = 1 + shares.values().filter(|&&s| s > shares[&civ]).count();
    println!(
        "{}",
        json!({"replay":"small 2 Red","first_digest":first_digest,"page_digest":page_digest,"state_digest":state_digest,"opening":opening,"end":replay.phase,
        "turn":replay.turn,"digest":final_digest,"people":people,"all":total,"shares":shares,"rank":rank,
        "engine_rank":engine::judge::rank_of(&stats::standing(&replay),civ)})
    );
}

fn armies(w: &World) -> Vec<Value> {
    let caps: Vec<_> = w.civs.values().map(|c| c.capital).collect();
    let camps: Vec<_> = w
        .units
        .values()
        .filter(|u| u.camp().is_some() && u.people > 0.0)
        .collect();
    camps.iter().map(|a| {
        // The same pack or ring reach as the page; record legal non-capital choices.
        let ring = units::ring(w, a.civ);
        let packed = units::march_costs(w, a.home, units::pack_turns(w, a.id).floor() * UNIT.labour);
        let mut targets = Vec::new();
        let mut threats = Vec::new();
        for k in w.clans.values().filter(|k| !caps.contains(&k.home) && k.people > 0.0) {
            let distance = land::steps(w, a.home, k.home);
            if k.civ != Some(a.civ)
                && (packed.contains_key(&k.home) || ring.get(&k.home).is_some_and(|&s| s < 1.0))
                && !camps.iter().any(|o| o.civ != a.civ && o.home == k.home)
                && w.check_order(a.civ, &engine::Order::Move { unit:a.id, to:k.home }).is_ok()
            {
                targets.push(json!({"id":k.id,"home":k.home,"civ":k.civ,"people":k.people,"steps":distance,
                    "ring":ring.get(&k.home),"pack_cost":packed.get(&k.home),"freed":k.freed}));
            }
            if k.civ == Some(a.civ) {
                let foes: Vec<_> = camps.iter().filter(|o| o.civ != a.civ &&
                    (land::steps(w,o.home,k.home) <= 2 || o.dest() == Some(k.home)))
                    .map(|o| json!({"id":o.id,"civ":o.civ,"at":o.home,"dest":o.dest(),"people":o.people})).collect();
                if !foes.is_empty() {
                    threats.push(json!({"id":k.id,"home":k.home,"people":k.people,"steps":distance,"foes":foes}));
                }
            }
        }
        json!({"id":a.id,"civ":a.civ,"home":a.home,"dest":a.dest(),"people":a.people,"pack_turns":units::pack_turns(w,a.id),
            "targets":targets,"threats":threats,"notes":w.notes.get(&a.id)})
    }).collect()
}

fn trace(seed: u32, out: &Path) {
    let mut w = World::new(Config {
        seed,
        radius: 16,
        ..Config::default()
    });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    let pick = w.turn;
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let mut rows = Vec::new();
    for offset in 0..=12 {
        let before = armies(&w);
        let people: BTreeMap<_, _> = w
            .civs
            .keys()
            .map(|&c| {
                (
                    c,
                    w.clans
                        .values()
                        .filter(|k| k.civ == Some(c))
                        .map(|k| k.people)
                        .sum::<f64>(),
                )
            })
            .collect();
        let clans: BTreeMap<_, _> = w
            .clans
            .values()
            .map(|k| (k.id, (k.civ, k.home, k.people)))
            .collect();
        let counters = w.orders.clone();
        let start = w.events.len();
        w.run(1);
        let events: Vec<_> = w.events[start..].iter().filter(|e|
            e.by == Some(By::Army) || matches!(e.kind,EventKind::CapitalFell|EventKind::Skirmish|EventKind::Retreated|EventKind::ArmySurrendered|EventKind::WarriorsStarved))
            .map(|e| json!({"event":e,"text":e.text(&w),"before":e.clan.and_then(|k|clans.get(&k)),"after":e.clan.and_then(|k|w.clans.get(&k)).map(|k|(k.civ,k.home,k.people))})).collect();
        let mut orders = BTreeMap::new();
        for (&civ, kinds) in &w.orders {
            let diff: BTreeMap<_, _> = kinds
                .iter()
                .filter_map(|(kind, &count)| {
                    let prior = counters
                        .get(&civ)
                        .and_then(|k| k.get(kind))
                        .copied()
                        .unwrap_or(0);
                    (count > prior).then_some((kind, count - prior))
                })
                .collect();
            orders.insert(civ, diff);
        }
        let after: Vec<_> = w.units.values().filter(|u|u.camp().is_some()).map(|a|json!({
            "id":a.id,"civ":a.civ,"home":a.home,"dest":a.dest(),"people":a.people,
            "reasons":w.notes.get(&a.id).map(|notes|notes.iter().filter(|n|n.turn==w.turn-1).collect::<Vec<_>>())
        })).collect();
        rows.push(json!({"offset":offset,"turn":w.turn-1,"before":before,"clan_people":people,"orders":orders,"after":after,"events":events,"standing_after":stats::standing(&w)}));
    }
    fs::write(
        out.join(format!("small-{seed}-front.json")),
        serde_json::to_string(&json!({"seed":seed,"pick":pick,"rows":rows})).unwrap(),
    )
    .unwrap();
}

fn main() {
    let args: Vec<_> = std::env::args().collect();
    let out = Path::new(&args[2]);
    if args[1] != "--front-only" {
        replay_reach(Path::new(&args[1]), out);
    }
    trace(2, out);
    trace(6, out);
}
