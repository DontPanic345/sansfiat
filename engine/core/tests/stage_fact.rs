//! The hold vocabulary: a comparison's bounds, and `not`, `all` and `any` on a built world.

use engine::stage_test::{list, Cmp, Fact, Hold, Run, StageTest};
use serde_json::json;

#[test]
fn a_comparison_holds_every_bound_it_gives() {
    let band: Cmp = serde_json::from_value(json!({"gt": 2, "lt": 8})).unwrap();
    assert!(band.holds(5.0).unwrap());
    assert!(!band.holds(8.0).unwrap() && !band.holds(2.0).unwrap());
    let eq = Cmp { eq: Some(0.3), ..Cmp::default() };
    assert!(eq.holds(0.1 + 0.2).unwrap(), "eq holds within 1e-6");
    assert!(Cmp::default().holds(1.0).is_err(), "a comparison needs a bound");
    assert_eq!(band.words(), "more than 2 and less than 8");
}

/// The ring's stage with `holds` in place of its own, played for `turns` turns.
fn ring_with(holds: serde_json::Value, turns: u32) -> Result<(), String> {
    let mut t: StageTest = list().into_iter().find(|t| t.name == "ring-starves-an-army").unwrap();
    t.holds = serde_json::from_value::<Vec<Hold>>(holds).unwrap();
    t.turns = turns;
    Run::run_all(&t)
}

#[test]
fn not_all_and_any_read_the_world_as_they_say() {
    let red = json!({"armyAt": {"civ": 0, "at": {"mark": "R"}}});
    let away = json!({"armyAt": {"civ": 1, "at": {"mark": "R"}}});
    let people = json!({"armyPeople": {"civ": 0, "eq": 8}});
    assert!(ring_with(json!([{"every": {"all": [red, people]}}]), 1).is_ok());
    assert!(ring_with(json!([{"every": {"all": [red, away]}}]), 1).is_err());
    assert!(ring_with(json!([{"every": {"any": [away, red]}}]), 1).is_ok());
    assert!(ring_with(json!([{"every": {"any": [away, {"not": red}]}}]), 1).is_err());
    // "Whenever A, B": every turn, not A or B.
    let whenever = json!({"any": [{"not": {"heldBy": {"at": {"mark": "4"}, "civ": 1}}}, {"lineCut": {"civ": 0}}]});
    assert!(ring_with(json!([{"every": whenever}]), 5).is_ok());
    assert!(ring_with(json!([{"every": {"landOf": {"at": {"mark": "R"}, "civ": null}}}]), 1).is_ok());
    assert!(ring_with(json!([{"every": {"heldBy": {"at": {"mark": "c"}, "civ": null}}}]), 1).is_ok());
    // Today's event form still parses.
    let f: Fact = serde_json::from_value(json!({"events": {"kind": "scoutKilled", "eq": 1}})).unwrap();
    assert!(matches!(f, Fact::Events { .. }));
}
