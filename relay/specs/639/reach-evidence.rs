// Copy to engine/cli/examples/reach_evidence.rs and run from the repo root:
// cargo run --manifest-path engine/Cargo.toml -p sansfiat --release --example reach_evidence
#[path = "../src/sweep_reach.rs"]
mod sweep_reach;

use engine::{land::steps, stats, units};
use engine::{Action, Config, EventKind, Phase, Save, World};
use serde_json::json;
use std::{fs, path::Path};

const DIR: &str = "relay/specs/639/field";

fn pick(seed: u32) -> World {
    let mut w = World::new(Config { seed, ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w
}

fn save(w: &World, name: &str) {
    fs::write(Path::new(DIR).join(name), serde_json::to_string(&w.save()).unwrap()).unwrap();
}

fn reach() {
    let mut w = pick(2);
    let civ = 453;
    w.act(Action::ChooseCiv { civ: Some(civ) }).unwrap();
    let first = w.log.len();
    sweep_reach::orders(&mut w);
    println!("opening {}", json!(&w.log[first..]));
    w.act(Action::EndTurn).unwrap();
    save(&w, "reach-native-opening.json");
    if Path::new(DIR).join("reach-opening.json").exists() {
        let page: Save =
            serde_json::from_str(&fs::read_to_string(Path::new(DIR).join("reach-opening.json")).unwrap()).unwrap();
        let web = World::replay(&page).unwrap();
        assert_eq!(stats::standing(&web), stats::standing(&w));
        assert_eq!(web.civs[&civ].claim, w.civs[&civ].claim);
        assert_eq!(web.clans[&429].civ, w.clans[&429].civ);
        assert_eq!(web.units, w.units);
        println!(
            "checkpoint {}",
            json!({"turn":w.turn,"standing":stats::standing(&w),"capital":w.civs[&civ].capital,"clan429":w.clans[&429],"units":w.units.values().filter(|u|u.civ==civ).collect::<Vec<_>>(),"page_digest":stats::digest(&web),"reach_digest":stats::digest(&w)})
        );
    }
    while w.phase == Phase::Main {
        sweep_reach::orders(&mut w);
        w.act(Action::EndTurn).unwrap();
    }
    save(&w, "reach-red-end.json");
    let replay = World::replay(&w.save()).unwrap();
    assert_eq!(stats::digest(&replay), stats::digest(&w));
    let total =
        replay.clans.values().map(|k| k.people).sum::<f64>() + replay.units.values().map(|u| u.people).sum::<f64>();
    let shares: Vec<_> = replay
        .civs
        .keys()
        .map(|&id| {
            let people = replay.clans.values().filter(|k| k.civ == Some(id)).map(|k| k.people).sum::<f64>()
                + replay.units.values().filter(|u| u.civ == id).map(|u| u.people).sum::<f64>();
            (id, people, people / total)
        })
        .collect();
    let mine = shares.iter().find(|s| s.0 == civ).unwrap();
    let rank = 1 + shares.iter().filter(|s| s.2 > mine.2).count();
    println!(
        "independent end {}",
        json!({"turn":replay.turn,"phase":replay.phase,"total":total,"shares":shares,"rank":rank,"digest":stats::digest(&replay)})
    );
}

fn front(seed: u32) {
    let mut w = pick(seed);
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    save(&w, &format!("front-{seed}-pick.json"));
    for n in 0..=12 {
        let camps: Vec<_> = w.units.values().filter(|u| u.camp().is_some()).collect();
        let mut rows = Vec::new();
        for u in &camps {
            let ring = units::ring(&w, u.civ);
            let mut homes: Vec<_> = w
                .clans
                .values()
                .filter(|k| {
                    k.civ != Some(u.civ)
                        && !w.civs.values().any(|c| c.capital == k.home)
                        && ring.get(&k.home).is_some_and(|&s| s < 1.0)
                })
                .map(|k| (steps(&w, u.home, k.home), k.id, k.home, k.civ, k.people))
                .collect();
            homes.sort_by_key(|k| (k.0, k.1));
            homes.truncate(4);
            let threatened: Vec<_> = w
                .clans
                .values()
                .filter(|k| k.civ == Some(u.civ) && k.home != w.civs[&u.civ].capital)
                .filter_map(|k| {
                    let rival = camps.iter().filter(|r| r.civ != u.civ).min_by_key(|r| steps(&w, r.home, k.home))?;
                    let d = steps(&w, rival.home, k.home);
                    (d <= 2 || rival.camp().unwrap().dest == Some(k.home))
                        .then_some((k.id, k.home, k.people, rival.id, d))
                })
                .collect();
            rows.push(json!({"army":u.id,"civ":u.civ,"home":u.home,"dest":u.camp().unwrap().dest,"people":u.people,"notes":w.notes.get(&u.id),"eligibleNearby":homes,"threatenedOwn":threatened}));
        }
        let events: Vec<_> = w
            .events
            .iter()
            .filter(|e| {
                e.turn + 1 == w.turn
                    && matches!(
                        e.kind,
                        EventKind::ClanJoined
                            | EventKind::ClanFreed
                            | EventKind::ClanLeft
                            | EventKind::ArmySurrendered
                            | EventKind::Skirmish
                            | EventKind::Retreated
                            | EventKind::WarriorsStarved
                            | EventKind::CapitalFell
                    )
            })
            .collect();
        println!(
            "front {}",
            json!({"seed":seed,"offset":n,"turn":w.turn,"standing":stats::standing(&w),"people":stats::summary(&w).people,"armies":rows,"events":events})
        );
        if n == 4 || n == 8 || n == 12 {
            save(&w, &format!("front-{seed}-{n}.json"));
        }
        if n < 12 {
            w.act(Action::EndTurn).unwrap();
        }
    }
}

fn main() {
    reach();
    front(2);
    front(6);
}
