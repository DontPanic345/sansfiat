//! The threat to the led civ's capital (`threat.rs`), and the tiles a signpost would draw a daughter to.

mod common;

use common::*;
use engine::data::*;
use engine::{settle, threat, Action, EventKind};

#[test]
fn a_stronger_army_near_the_capital_is_said_once_and_again_when_its_guard_leaves() {
    let (mut w, ids, _) = three();
    let (red, blue) = (ids[0], ids[1]);
    w.act(Action::ChooseCiv { civ: Some(red) }).unwrap();
    let cap = w.civs[&red].capital;
    let near = engine::land::neighbours(&w, cap).find(|&j| w.tiles[j].terrain == PLAINS).unwrap();
    let guard = put_camp(&mut w, red, cap);
    let army = put_camp(&mut w, blue, near);
    w.units.get_mut(&guard).unwrap().people = 3.0;
    w.units.get_mut(&army).unwrap().people = 2.0;
    assert!(threat::on_capital(&w, red).is_empty(), "the guard is stronger");
    let third = put_camp(&mut w, ids[2], near);
    w.units.get_mut(&third).unwrap().people = 2.0;
    assert!(threat::on_capital(&w, red).is_empty(), "rivals do not fight as one army");
    w.units.get_mut(&army).unwrap().people = 9.0;
    assert_eq!(threat::on_capital(&w, red).len(), 1);
    let said = |w: &engine::World| w.events.iter().filter(|e| e.kind == EventKind::CapitalThreatened).count();
    threat::warn(&mut w);
    threat::warn(&mut w);
    assert_eq!(said(&w), 1, "once while the guard stays");
    w.units.remove(&guard);
    threat::warn(&mut w);
    threat::warn(&mut w);
    assert_eq!(said(&w), 2, "again when it is empty, and once");
}

#[test]
fn every_signpost_site_takes_a_post_that_draws() {
    let (w, ids, _) = three();
    for &civ in &ids {
        for (t, worth) in settle::sites(&w, civ) {
            assert!(settle::check_post(&w, civ, t).is_ok() && worth > SETTLE.fed, "tile {t}: {worth}");
            assert_eq!(settle::idle(&w, t), None);
        }
    }
}
