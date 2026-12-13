//! Replay a legal fractional gift on small seed 2 through the save's JSON.
use engine::{stats, Action, Config, Phase, Save, World};

fn main() {
    let mut world = World::new(Config { seed: 2, ..Config::default() });
    while world.phase != Phase::Choose {
        world.act(Action::EndTurn).unwrap();
    }
    let civ = world.civs.keys().next().copied();
    world.act(Action::ChooseCiv { civ }).unwrap();
    let action = serde_json::from_str(r#"{"type":"setGift","food":29.60910943327683853}"#).unwrap();
    world.act(action).unwrap();

    let wire = serde_json::to_string(&world.save()).unwrap();
    let save: Save = serde_json::from_str(&wire).unwrap();
    let replayed = World::replay(&save).unwrap();
    println!("turn {}: {:?} replays as {:?}", world.turn, world.log.last(), replayed.log.last());
    assert_eq!(stats::digest(&world), stats::digest(&replayed));
}
