//! The planner's clans (`units/ai/clans.rs`): which homes an army walks to, stays on and returns to,
//! read on the built map of `common` (bare plains; Red's capital at `at_big(-5, 0)`, Blue's at
//! `at_big(5, 0)`, Gold's at `at_big(0, -10)`, each with an army of three).

mod common;

use common::*;
use engine::allegiance;
use engine::data::*;
use engine::units::{self, Control, Decision};
use engine::{Action, Order, World};

/// A second army for `civ` on its capital, so the capital is no prize.
fn garrison(w: &mut World, civ: u32, people: f64) {
    let tile = w.civs[&civ].capital;
    let mut u = units::camp(w, civ).expect("a camp to copy").clone();
    u.id = w.next_id;
    w.next_id += 1;
    u.actor.people = people;
    u.actor.home = tile;
    u.actor.territory = vec![tile];
    u.actor.store = [0.0, units::pack_cap(people), 0.0, 0.0, 0.0, 0.0, 0.0];
    u.hungry = 0;
    u.banked = 0.0;
    let c = u.camp_mut().unwrap();
    c.stack = [people, 0.0];
    c.held = vec![tile];
    c.guard = vec![0.0];
    c.dest = None;
    c.still = 0;
    w.units.insert(u.id, u);
}

/// Three civs, watched: every civ is the planner's, and Blue and Gold keep a garrison on their capitals.
fn watched() -> (World, [u32; 3], [u32; 3]) {
    let (mut w, ids, clans) = three();
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    garrison(&mut w, ids[1], 12.0);
    garrison(&mut w, ids[2], 12.0);
    for id in ids {
        let c = w.civs.get_mut(&id).unwrap();
        c.store = [0.0, CIV.store_cap, 0.0, 0.0, 0.0, 0.0, 0.0];
        c.levied = 100.0;
    }
    (w, ids, clans)
}

/// One turn of planning for `civ` as `ctl` says, applied as the AI applies it; what it ordered.
fn planned(w: &mut World, civ: u32, ctl: &Control) -> Vec<Order> {
    let mut seen = Vec::new();
    units::plan_by(w, civ, ctl, &mut |w, civ, d| match d {
        Decision::Order(order) => {
            seen.push(order.clone());
            w.order(civ, order)
        }
        Decision::Gift(food) => w.set_gift(civ, food),
    });
    seen
}

/// The tile `civ`'s army is ordered to, if it was ordered anywhere.
fn goes(orders: &[Order]) -> Option<usize> {
    orders.iter().find_map(|o| if let Order::Move { to, .. } = o { Some(*to) } else { None })
}

/// Stands `civ`'s army on `tile` with `people` and a full pack, nothing ordered.
fn stand(w: &mut World, civ: u32, tile: usize, people: f64) -> u32 {
    let id = put_camp(w, civ, tile);
    let u = camp_mut(w, id);
    u.actor.people = people;
    u.actor.store = [0.0, units::pack_cap(people), 0.0, 0.0, 0.0, 0.0, 0.0];
    let c = u.camp_mut().unwrap();
    c.stack = [people, 0.0];
    c.dest = None;
    id
}

/// An unaligned clan of `people` with its home on `tile`.
fn free_clan(w: &mut World, tile: usize, people: f64) -> u32 {
    let id = put(w, &[tile], people);
    w.clans.get_mut(&id).unwrap().civ = None;
    id
}

/// A clan of `people` with its home on `tile`, of `civ`.
fn clan_of(w: &mut World, tile: usize, people: f64, civ: u32) -> u32 {
    let id = free_clan(w, tile, people);
    w.clans.get_mut(&id).unwrap().civ = Some(civ);
    id
}

/// The reasons the planner gave army `id` this turn.
fn said(w: &World, id: u32) -> String {
    w.notes.get(&id).map_or(String::new(), |n| {
        n.iter().filter(|n| n.turn == w.turn).map(|n| n.text.as_str()).collect::<Vec<_>>().join(" | ")
    })
}

#[test]
fn an_army_goes_to_the_home_worth_the_walk_and_names_what_it_passed_over() {
    let (mut w, ids, _) = watched();
    let red = ids[0];
    let army = stand(&mut w, red, at_big(-5, 0), 4.0);
    let (near, far) = (at_big(-6, 2), at_big(-9, 3));
    let small = free_clan(&mut w, near, 1.0);
    let big = free_clan(&mut w, far, 9.0);
    let orders = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&orders), Some(far), "{orders:?}: the nine people, though farther");
    let why = said(&w, army);
    assert!(why.contains(&format!("clan {big}")) && why.contains(&format!("clan {small}")), "{why}");
    assert!(why.contains("passes over") && why.contains("not worth the walk"), "{why}");
}

#[test]
fn the_easel_planner_has_no_clan_choice() {
    let (mut w, ids, _) = watched();
    let red = ids[0];
    stand(&mut w, red, at_big(-5, 0), 4.0);
    free_clan(&mut w, at_big(-7, 2), 8.0);
    let on = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&on), Some(at_big(-7, 2)), "on, it goes to the home");
    let (mut w, ids, _) = watched();
    stand(&mut w, ids[0], at_big(-5, 0), 4.0);
    free_clan(&mut w, at_big(-7, 2), 8.0);
    w.config.clans = false;
    let home = w.clans.values().find(|k| k.people == 8.0).unwrap().home;
    assert_ne!(goes(&planned(&mut w, ids[0], &Control::default())), Some(home), "off in the world");
    let (mut w, ids, _) = watched();
    stand(&mut w, ids[0], at_big(-5, 0), 4.0);
    free_clan(&mut w, at_big(-7, 2), 8.0);
    let ctl = Control { clans: false, ..Control::default() };
    let home = w.clans.values().find(|k| k.people == 8.0).unwrap().home;
    assert_ne!(goes(&planned(&mut w, ids[0], &ctl)), Some(home), "off for a fork");
}

#[test]
fn it_passes_over_a_home_a_rival_army_reaches_first_and_one_another_army_has() {
    let (mut w, ids, _) = watched();
    let (red, blue) = (ids[0], ids[1]);
    garrison(&mut w, red, 12.0);
    let army = stand(&mut w, red, at_big(-5, 0), 3.0);
    let (contested, free) = (at_big(-9, 3), at_big(-5, 4));
    let a = free_clan(&mut w, contested, 9.0);
    let b = free_clan(&mut w, free, 6.0);
    // Blue's larger army is marching onto the contested home, nearer to it than Red's.
    let foe = stand(&mut w, blue, at_big(-11, 3), 8.0);
    camp_mut(&mut w, foe).camp_mut().unwrap().dest = Some(contested);
    let orders = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&orders), Some(free), "{orders:?}");
    let why = said(&w, army);
    assert!(why.contains(&format!("clan {a}")) && why.contains("outweighs it"), "{why}");
    assert!(why.contains(&format!("clan {b}")), "{why}");
}

#[test]
fn it_stays_one_more_end_on_the_clan_it_freed_and_wins_it() {
    let (mut w, ids, _) = watched();
    let (red, blue) = (ids[0], ids[1]);
    let army = stand(&mut w, red, at_big(-5, 0), 3.0);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, 7.0, blue);
    put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!((w.clans[&k].civ, allegiance::freed_by(&w, k)), (None, Some(red)), "the first end frees it");
    let orders = planned(&mut w, red, &Control::default());
    assert!(!orders.iter().any(|o| matches!(o, Order::Move { to, .. } if *to != home)), "{orders:?}");
    assert!(said(&w, army).contains("one more end"), "{}", said(&w, army));
    allegiance::step(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red), "the second wins it");
}

#[test]
fn it_stands_on_an_own_home_before_the_rival_marching_onto_it_and_not_when_that_is_yielded() {
    let build = || {
        let (mut w, ids, _) = watched();
        let (red, blue) = (ids[0], ids[1]);
        let army = stand(&mut w, red, at_big(-5, 0), 5.0);
        let own = at_big(-2, 3);
        let k = clan_of(&mut w, own, 7.0, red);
        // Red has a better home to win, as far from the capital: only the rival's approach changes it.
        let prize = free_clan(&mut w, at_big(-8, 3), 4.0);
        let foe = stand(&mut w, blue, at_big(3, 3), 5.0);
        camp_mut(&mut w, foe).camp_mut().unwrap().dest = Some(own);
        (w, red, army, own, k, prize)
    };
    let (mut w, red, army, own, k, _) = build();
    let orders = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&orders), Some(own), "{orders:?}");
    let why = said(&w, army);
    assert!(why.contains(&format!("clan {k}")) && why.contains("before Blue's army"), "{why}");
    let (mut w, red, _, own, _, prize) = build();
    let orders = planned(&mut w, red, &Control { defend: false, ..Control::default() });
    assert_ne!(goes(&orders), Some(own), "yielding the defence: {orders:?}");
    assert_eq!(goes(&orders), Some(w.clans[&prize].home), "it takes the prize instead");
}

#[test]
fn it_does_not_defend_a_home_a_stronger_army_reaches_first() {
    let (mut w, ids, _) = watched();
    let (red, blue) = (ids[0], ids[1]);
    let army = stand(&mut w, red, at_big(-5, 0), 2.0);
    let own = at_big(-2, 3);
    clan_of(&mut w, own, 7.0, red);
    let foe = stand(&mut w, blue, at_big(1, 3), 12.0);
    camp_mut(&mut w, foe).camp_mut().unwrap().dest = Some(own);
    let orders = planned(&mut w, red, &Control::default());
    assert_ne!(goes(&orders), Some(own), "{orders:?}: two people are no wall against twelve");
    assert!(said(&w, army).is_empty() || !said(&w, army).contains("stands on"), "{}", said(&w, army));
}

#[test]
fn it_does_not_leave_its_capital_open_to_a_rival_army() {
    let (mut w, ids, _) = watched();
    let (red, blue) = (ids[0], ids[1]);
    stand(&mut w, red, at_big(-5, 0), 4.0);
    let k = free_clan(&mut w, at_big(-3, 2), 8.0);
    assert!(goes(&planned(&mut w, red, &Control::default())).is_some(), "with nobody near it goes");
    let (mut w, ids, _) = watched();
    stand(&mut w, ids[0], at_big(-5, 0), 4.0);
    free_clan(&mut w, at_big(-3, 2), 8.0);
    // Blue's army marching on Red's capital: a home won in a couple of ends isn't worth it.
    let foe = stand(&mut w, blue, at_big(-1, 0), 6.0);
    camp_mut(&mut w, foe).camp_mut().unwrap().dest = Some(w.civs[&ids[0]].capital);
    let orders = planned(&mut w, ids[0], &Control::default());
    assert_ne!(goes(&orders), Some(w.clans[&k].home), "{orders:?}");
}

#[test]
fn it_redirects_when_the_clan_moves_its_home() {
    let (mut w, ids, _) = watched();
    let red = ids[0];
    let army = stand(&mut w, red, at_big(-5, 0), 4.0);
    let (first, second) = (at_big(-3, 2), at_big(-8, 3));
    let k = free_clan(&mut w, first, 8.0);
    let orders = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&orders), Some(first));
    // The clan moves its home (as a clan does): the march is read again from where it stands.
    w.clans.get_mut(&k).unwrap().home = second;
    w.clans.get_mut(&k).unwrap().territory = vec![second];
    let orders = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&orders), Some(second), "{orders:?}");
    assert!(said(&w, army).contains(&w.at(second)), "{}", said(&w, army));
}

#[test]
fn two_households_on_one_home_are_worth_one_walk() {
    let (mut w, ids, _) = watched();
    let red = ids[0];
    stand(&mut w, red, at_big(-5, 0), 4.0);
    let shared = at_big(-9, 3);
    let (a, b) = (free_clan(&mut w, shared, 2.5), free_clan(&mut w, shared, 2.5));
    // A lone clan of five two steps nearer is no better than the two together.
    let lone = free_clan(&mut w, at_big(-6, 2), 3.0);
    let orders = planned(&mut w, red, &Control::default());
    assert_eq!(goes(&orders), Some(shared), "{orders:?}: five people there against three here");
    let _ = (a, b, lone);
}

#[test]
fn the_automatic_player_and_the_ai_take_the_same_home_by_the_players_own_orders() {
    // Watched, Red is the AI's; led, it is the automatic player's, whose order is the player's own `Move`.
    let fixture = |led: bool| {
        let (mut w, ids, _) = if led { common::led() } else { three() };
        if !led {
            w.act(Action::ChooseCiv { civ: None }).unwrap();
        }
        garrison(&mut w, ids[1], 12.0);
        garrison(&mut w, ids[2], 12.0);
        for id in ids {
            let c = w.civs.get_mut(&id).unwrap();
            c.store = [0.0, CIV.store_cap, 0.0, 0.0, 0.0, 0.0, 0.0];
            c.levied = 100.0;
        }
        stand(&mut w, ids[0], at_big(-5, 0), 4.0);
        free_clan(&mut w, at_big(-7, 2), 8.0);
        free_clan(&mut w, at_big(-9, 3), 3.0);
        (w, ids[0])
    };
    let (mut ai, red) = fixture(false);
    let by_ai = goes(&planned(&mut ai, red, &Control::default()));
    let (mut led, red) = fixture(true);
    engine::script::Auto::orders(&mut led);
    let by_auto = led.log.iter().find_map(|a| match a {
        Action::Order { order: Order::Move { to, .. }, .. } => Some(*to),
        _ => None,
    });
    assert_eq!(by_ai, Some(at_big(-7, 2)));
    assert_eq!(by_auto, by_ai, "the same home, and the player's own order in the log of {red}");
}
