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

/// A listed test by name.
fn listed(name: &str) -> StageTest {
    list().into_iter().find(|t| t.name == name).unwrap()
}

#[test]
fn the_two_clan_cases_hold_and_fail_when_their_scene_is_wrong() {
    // Case one with no march: the army never reaches the home, so its first hold (the join and the freeing) fails.
    let mut t = listed("army-wins-and-frees-homes");
    t.orders.retain(|o| o.order.get("type").and_then(|x| x.as_str()) != Some("move"));
    let why = Run::run_all(&t).unwrap_err();
    assert!(why.contains("failed on turn 1"), "{why}");
    // Case two with Red's army kept on the contested home: Blue is never alone there, so its last hold fails.
    let mut t = listed("contested-homes-change-nothing");
    t.orders.retain(|o| o.order.get("type").and_then(|x| x.as_str()) != Some("move"));
    let why = Run::run_all(&t).unwrap_err();
    assert!(why.contains("failed on turn 3"), "{why}");
    // The Standing hold reads a claim that Red's Raise and Claim really made: the neutral clan on its land counts.
    let mut t = listed("contested-homes-change-nothing");
    t.orders.retain(|o| o.order.get("type").and_then(|x| x.as_str()) != Some("claim"));
    let why = Run::run_all(&t).unwrap_err();
    assert!(why.contains("failed on turn 1"), "{why}");
}

#[test]
fn the_clan_facts_read_every_resident_and_the_turn_that_ended() {
    let held = |fact: serde_json::Value, turns: u32| {
        let mut t = listed("army-wins-and-frees-homes");
        t.turns = turns;
        t.holds = serde_json::from_value::<Vec<Hold>>(json!([{ "end": fact }])).unwrap();
        Run::run_all(&t)
    };
    let h = json!({"mark": "h"});
    // After turn 1: two clans live at h, one Red's, one unaligned and freed by Red this turn.
    assert!(held(json!({"household": {"at": h, "eq": 2}}), 1).is_ok());
    assert!(held(json!({"residents": {"at": h, "civ": 0, "eq": 1}}), 1).is_ok());
    assert!(held(json!({"residents": {"at": h, "eq": 1}}), 1).is_ok());
    assert!(held(json!({"residentsFreedBy": {"at": h, "civ": 0, "eq": 1}}), 1).is_ok());
    assert!(held(json!({"residentsFreedBy": {"at": h, "civ": 1, "eq": 1}}), 1).is_err());
    // After turn 2 the hint is gone and both are Red's.
    assert!(held(json!({"residentsFreedBy": {"at": h, "civ": 0, "eq": 0}}), 2).is_ok());
    assert!(held(json!({"residents": {"at": h, "civ": 0, "eq": 2}}), 2).is_ok());
    // `thisTurn` is the turn that has just ended.
    assert!(held(json!({"events": {"kind": "clanFreed", "thisTurn": true, "eq": 1}}), 1).is_ok());
    assert!(held(json!({"events": {"kind": "clanFreed", "thisTurn": true, "eq": 0}}), 2).is_ok());
    // Standing is a share of one, and a civ with no unaligned people on its land reads zero of them.
    assert!(held(json!({"standing": {"civ": 0, "gt": 0.1, "lt": 0.9}}), 1).is_ok());
    assert!(held(json!({"neutralOnLand": {"civ": 0, "eq": 0}}), 1).is_ok());
    // A clan fact on an unknown civ is a mistake, not false.
    assert!(held(json!({"residents": {"at": h, "civ": 7, "eq": 0}}), 1).is_err());
}
