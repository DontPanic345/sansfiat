//! The fresh rule's ordered witness on small 2 (review-maps.md, "A scout on a retro map"). Not a
//! listed test: copy it into engine/core/tests/ and run
//! `cargo test --release -p engine --test witness -- --nocapture`. It prints scout #458's tile on
//! turn 285: trapped at (-6, 5) on main, clear at (-7, 6) with the fresh rule.

use engine::stage::Stage;
use engine::{Action, Order};

#[test]
fn witness() {
    let mut w = Stage::retro("small", 2).unwrap().into_world();
    w.config.ai = false;
    w.act(Action::ChooseCiv { civ: Some(454) }).unwrap();
    let give = |w: &mut engine::World, civ: u32, o: Order| {
        if w.player == Some(civ) {
            w.act(Action::Order { civ, order: o }).unwrap()
        } else {
            w.order(civ, o).unwrap()
        }
    };
    give(&mut w, 454, serde_json::from_str(r#"{"type":"raise","n":8}"#).unwrap());
    give(&mut w, 454, Order::Move { unit: 459, to: 257 });
    give(&mut w, 455, Order::Move { unit: 458, to: 230 });
    for _ in 0..3 {
        w.act(Action::EndTurn).unwrap();
    }
    let at = |w: &engine::World, id: u32| {
        let t = &w.tiles[w.units[&id].home];
        (t.q, t.r)
    };
    println!("turn {}: army #459 at {:?}, scout #458 at {:?}", w.turn, at(&w, 459), at(&w, 458));
    give(&mut w, 454, Order::Zone { unit: 459, tiles: vec![230, 257] });
    w.act(Action::EndTurn).unwrap();
    let held = w.units[&459].camp().unwrap().held.clone();
    let doing = engine::units::doing_text(&w, &w.units[&458]);
    println!("turn {}: #459 holds {held:?}, scout #458 at {:?}: {doing}", w.turn, at(&w, 458));
    for n in w.notes.get(&458).into_iter().flatten().filter(|n| n.turn + 1 >= w.turn) {
        println!("  note: {}", n.text);
    }
}
