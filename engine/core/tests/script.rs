//! The scripted game: two equal worlds led by two `Lead`s end equal, and the log holds the orders
//! the script gives.

mod common;

use common::*;
use engine::data::Fighter;
use engine::outlook;
use engine::script::{Lead, Reach};
use engine::{Action, Config, Order, Phase, World};

/// The small map at its pick: the pre-game ended, no civ chosen yet.
fn small() -> World {
    let mut w = World::new(Config { seed: 2, radius: 16, ..Config::default() });
    while w.phase != Phase::Choose {
        w.act(Action::EndTurn).unwrap();
    }
    w
}

#[test]
fn two_leads_on_equal_worlds_end_equal() {
    let (mut a, mut b) = (small(), small());
    let (mut la, mut lb) = (Lead::default(), Lead::default());
    for _ in 0..80 {
        la.orders(&mut a);
        a.act(Action::EndTurn).expect("ending a turn is allowed once the orders are given");
        lb.orders(&mut b);
        b.act(Action::EndTurn).expect("ending a turn is allowed once the orders are given");
    }
    assert_eq!(a.log, b.log);
    assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap());
}

#[test]
fn the_script_logs_the_orders_it_gives() {
    let mut w = small();
    let mut lead = Lead::default();
    for _ in 0..80 {
        lead.orders(&mut w);
        w.act(Action::EndTurn).expect("ending a turn is allowed once the orders are given");
    }
    let orders: Vec<&Order> = w
        .log
        .iter()
        .filter_map(|a| match a {
            Action::Order { order, .. } => Some(order),
            _ => None,
        })
        .collect();
    assert!(orders.iter().any(|o| matches!(o, Order::Raise { .. })), "a Raise");
    assert!(orders.iter().any(|o| matches!(o, Order::Move { .. })), "a Move");
    assert!(orders.iter().any(|o| matches!(o, Order::Route { .. })), "a Route");
    assert!(orders.iter().any(|o| matches!(o, Order::Zone { .. })), "a Zone");
    assert!(orders.iter().any(|o| matches!(o, Order::Disband { .. })), "a Disband");
    assert!(w.log.iter().any(|a| matches!(a, Action::SetGift { .. })), "a SetGift");
    assert!(w.log.iter().any(|a| matches!(a, Action::SetKeep { .. })), "a SetKeep");
}

#[test]
fn reach_keeps_four_warriors_at_the_capital_and_sends_the_second_army_to_the_named_clan() {
    let (mut w, [red, _, _], _) = led();
    let cap = w.civs[&red].capital;
    let guard = led_camp(&w);
    let home = at_big(-5, 2);
    hearth(&mut w, home, 20.0);
    let clan = put(&mut w, &[home], 7.0);
    fill_stores(&mut w);
    assert_eq!(outlook::reach(&w, red).army_clan.unwrap().clan, clan);
    let warriors = |w: &World| w.units[&guard].camp().unwrap().stack[Fighter::Warriors.index()];
    assert_eq!(warriors(&w), 3.0);
    Reach::orders(&mut w);
    assert_eq!(warriors(&w), 4.0, "Reach raises one into the guard");
    let named = outlook::reach(&w, red).army_clan.unwrap();
    let army = named.army.expect("Reach raises a second army");
    assert_ne!(army, guard);
    assert_eq!(named.order, Order::Move { unit: army, to: home });
    w.act(Action::EndTurn).unwrap();
    for _ in 0..3 {
        let named = outlook::reach(&w, red).army_clan.unwrap();
        assert_eq!((named.army, named.clan), (Some(army), clan));
        let log = w.log.len();
        Reach::orders(&mut w);
        assert_eq!(&w.log[log..], &[Action::Order { civ: red, order: named.order }]);
        w.act(Action::EndTurn).unwrap();
        assert_eq!((w.units[&guard].home, warriors(&w)), (cap, 4.0));
        if w.clans[&clan].civ == Some(red) {
            break;
        }
    }
    assert_eq!(w.units[&army].home, home);
    assert_eq!(w.clans[&clan].civ, Some(red));
}
