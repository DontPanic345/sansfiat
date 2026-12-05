//! The planner's clans (`units/ai_clans.rs`): the home an army goes to win and the home of its own
//! clans it stands on against a rival, on the built map of `common`.

mod common;

use common::*;
use engine::units::{self, Decision};
use engine::{Action, Order, World};

/// A copy of clan `of`, homed on `tile` and of civ `civ`.
fn clan_at(w: &mut World, of: u32, tile: usize, civ: Option<u32>) -> u32 {
    let mut k = w.clans[&of].clone();
    let id = w.next_id;
    w.next_id += 1;
    k.id = id;
    k.actor.home = tile;
    k.actor.territory = vec![tile];
    k.civ = civ;
    w.clans.insert(id, k);
    id
}

fn moves(w: &mut World, civ: u32) -> Vec<(u32, usize)> {
    let mut seen = Vec::new();
    units::plan(w, civ, &mut |w, civ, d| {
        if let Decision::Order(Order::Move { unit, to }) = &d {
            seen.push((*unit, *to));
        }
        match d {
            Decision::Order(order) => w.order(civ, order),
            Decision::Gift(food) => w.set_gift(civ, food),
        }
    });
    seen
}

#[test]
fn an_army_marches_to_win_an_unaligned_clan() {
    let (mut w, ids, clans) = three();
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let home = at_big(-3, 0);
    clan_at(&mut w, clans[0], home, None);
    let army = units::camp(&w, ids[0]).unwrap().id;
    assert!(moves(&mut w, ids[0]).contains(&(army, home)));
}

#[test]
fn an_army_stands_on_its_clans_home_against_a_rival() {
    let (mut w, ids, clans) = three();
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let home = at_big(-2, 0);
    clan_at(&mut w, clans[0], home, Some(ids[0]));
    let blue = units::camp(&w, ids[1]).unwrap().id;
    w.units.get_mut(&blue).unwrap().actor.home = at_big(-1, 0);
    let army = units::camp(&w, ids[0]).unwrap().id;
    assert!(moves(&mut w, ids[0]).contains(&(army, home)));
}

#[test]
fn an_army_whose_store_cannot_fill_its_pack_sets_out_with_what_it_has() {
    let (mut w, ids, clans) = three();
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let home = at_big(-3, 0);
    clan_at(&mut w, clans[0], home, None);
    let army = units::camp(&w, ids[0]).unwrap().id;
    let capital = w.civs[&ids[0]].capital;
    let people = w.units[&army].people;
    // Half a pack, more than the planner's low mark, and an empty store at the capital: waiting there
    // fills nothing.
    let u = w.units.get_mut(&army).unwrap();
    u.actor.home = capital;
    u.store = engine::Basket::default();
    u.store[0] = units::pack_cap(people) / 2.0;
    w.civs.get_mut(&ids[0]).unwrap().store = engine::Basket::default();
    assert!(moves(&mut w, ids[0]).contains(&(army, home)));
}
