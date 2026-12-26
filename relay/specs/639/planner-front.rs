use engine::{land::steps, stats, units};
use engine::{Action, Config, EventKind, Phase, World};
use serde_json::json;

fn pick(seed: u32) -> World {
    let mut w = World::new(Config { seed, ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w
}

fn front(seed: u32) {
    let mut w = pick(seed);
    w.act(Action::ChooseCiv { civ: None }).unwrap();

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
        if n < 12 {
            w.act(Action::EndTurn).unwrap();
        }
    }
}

fn main() {
    front(2);
    front(6);
}
