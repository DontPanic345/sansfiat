mod common;

use common::*;
use engine::events::Event;
use engine::units::{self, Decision};
use engine::{EventKind, Order, World};

fn plan(w: &mut World, civ: u32) {
    units::plan(w, civ, &mut |w, civ, d| match d {
        Decision::Order(order) => w.order(civ, order),
        Decision::Gift(food) => w.set_gift(civ, food),
    });
}

#[test]
fn an_army_intercepts_a_rival_and_returns_to_a_freed_clan_when_it_leaves() {
    let (mut w, [red, blue, _], _) = led();
    let home = at_big(-4, -2);
    let clan = put(&mut w, &[home], 9.0);
    w.clans.get_mut(&clan).unwrap().civ = Some(red);
    let ra = camp_id(&w, red);
    let ba = put_camp(&mut w, blue, at_big(-2, -2));
    w.order(blue, Order::Move { unit: ba, to: home }).unwrap();

    plan(&mut w, red);
    assert_eq!(w.units[&ra].dest(), Some(home));
    w.note(ra, "its line brings food from its capital".to_string());
    assert!(w.notes[&ra].last().unwrap().text.contains(&format!("defends clan {clan}")));

    let k = w.clans.get_mut(&clan).unwrap();
    k.civ = None;
    k.freed = Some(blue);
    w.emit(Event::new(EventKind::ClanFreed, home).civ(blue).other(red).clan(clan));
    put_camp(&mut w, blue, home);
    w.order(blue, Order::Move { unit: ba, to: w.civs[&blue].capital }).unwrap();
    plan(&mut w, red);
    assert_eq!(w.units[&ra].dest(), Some(home));
    assert!(w.notes[&ra].last().unwrap().text.contains(&format!("wins back clan {clan}")));
}

#[test]
fn two_armies_are_sent_to_different_clan_homes() {
    let (mut w, [red, _, _], _) = led();
    let first = camp_id(&w, red);
    let second = w.next_id;
    w.next_id += 1;
    let mut u = w.units[&first].clone();
    u.id = second;
    w.units.insert(second, u);
    let a = at_big(-5, -1);
    let b = at_big(-4, -1);
    put(&mut w, &[a], 10.0);
    put(&mut w, &[b], 8.0);

    plan(&mut w, red);
    assert_eq!(w.units[&first].dest(), Some(a));
    assert_eq!(w.units[&second].dest(), Some(b));
}
