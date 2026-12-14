//! The scripted game: two equal worlds led by two `Lead`s end equal, and the log holds the orders
//! the script gives.

mod common;

use common::*;
use engine::script::{Lead, Reach};
use engine::{Action, Config, Order, Phase, UnitKind, World};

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

/// Red's camps as (id, people, home).
fn camps(w: &World, red: u32) -> Vec<(u32, f64, usize)> {
    w.units.values().filter(|u| u.civ == red && u.kind() == UnitKind::Camp).map(|u| (u.id, u.people, u.home)).collect()
}

#[test]
fn reach_keeps_four_warriors_on_the_capital_and_sends_a_second_army_to_the_clan_the_line_names() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    w.clans.retain(|_, k| k.civ == Some(red));
    let mut k = w.clans.values().next().unwrap().clone();
    k.id = 9_000;
    k.civ = None;
    k.actor.home = at_big(-5, 3);
    k.actor.territory = vec![at_big(-5, 3)];
    k.actor.market = None;
    k.actor.people = 7.0;
    k.leaning.clear();
    w.clans.insert(9_000, k);
    let cap = w.civs[&red].capital;
    let mut sent = false;
    for _ in 0..40 {
        Reach::orders(&mut w);
        w.act(Action::EndTurn).unwrap();
        let armies = camps(&w, red);
        sent |= armies.iter().any(|&(_, _, home)| home != cap);
        if sent {
            break;
        }
    }
    let armies = camps(&w, red);
    let holder = armies.iter().filter(|a| a.2 == cap).map(|a| a.1).fold(0.0, f64::max);
    assert!(holder >= 4.0 - 1e-9, "the capital's army has four warriors: {armies:?}");
    let clan = at_big(-5, 3);
    let walking = w
        .units
        .values()
        .any(|u| u.civ == red && u.home != cap && (u.home == clan || u.camp().is_some_and(|c| c.dest == Some(clan))));
    assert!(walking, "the second army walks to the clan's home: {armies:?}");
    assert!(sent, "a second army is raised: {armies:?}");
}
