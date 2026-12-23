//! Pack animals (`pack.rs`): the one rule read by the line, the pack and the festival walk; what it
//! saves and costs; the animals conserved from store to army and home again; and the control.

mod common;

use common::{at, R};
use engine::actors::{carriers, walk_cost, Carrier};
use engine::data::*;
use engine::markets::load_to;
use engine::stage::Stage;
use engine::units::{self, Unit};
use engine::{civs, pack, Order, World};

const PEOPLE: f64 = 5.0;

/// Two civs on bare plains, the first led, with an army of `PEOPLE` of its own `steps` from its
/// capital, holding 10 animals in its store. Nothing but the orders given moves it.
fn stage(steps: i32) -> (World, u32, u32) {
    let mut s = Stage::flat(R);
    let ids = s.civs(&[at(-4, 0), at(4, -3)], 8.0);
    s.lead(ids[0]).unwrap();
    let id = s.army(ids[0], at(-4 + steps, 0), PEOPLE);
    let mut w = s.into_world();
    w.config.ai = false;
    w.config.exchange = false;
    // Its pack is grain, so no animals are in it.
    let pack = units::cap_of(&w.units[&id]);
    let u = w.units.get_mut(&id).unwrap();
    u.actor.store = [0.0; N];
    u.actor.store[1] = pack;
    let c = w.civs.get_mut(&ids[0]).unwrap();
    c.actor.store = [0.0; N];
    c.actor.store[1] = 60.0;
    c.actor.store[ANIMALS] = 10.0;
    (w, ids[0], id)
}

fn army(w: &World, id: u32) -> &Unit {
    &w.units[&id]
}

/// Every animal in the stores, the clans, the armies and their packs.
fn animals(w: &World) -> f64 {
    w.civs.values().map(|c| c.store[ANIMALS]).sum::<f64>()
        + w.clans.values().map(|k| k.store[ANIMALS]).sum::<f64>()
        + w.units.values().map(|u| u.beasts + u.store[ANIMALS]).sum::<f64>()
}

fn pack(w: &mut World, civ: u32, unit: u32, on: bool) {
    w.order(civ, Order::Pack { unit, on }).unwrap();
}

#[test]
fn one_rule_is_read_by_the_line_the_pack_and_the_festival_walk() {
    let (mut w, civ, id) = stage(4);
    let (_, cost, bare) = units::line(&w, id).unwrap();
    let cap = units::cap_of(army(&w, id));
    w.units.get_mut(&id).unwrap().actor.beasts = PEOPLE;
    let (_, _, carry) = units::line(&w, id).unwrap();
    assert!((carry - 3.0 * bare).abs() < 1e-9, "the line carries {carry}, bare {bare}");
    assert!((units::cap_of(army(&w, id)) - 1.5 * cap).abs() < 1e-9);
    // More than one a person carries nothing more.
    w.units.get_mut(&id).unwrap().actor.beasts = 2.0 * PEOPLE;
    assert_eq!(units::line(&w, id).unwrap(), (units::line(&w, id).unwrap().0, cost, carry));
    assert!((army(&w, id).stretch() - 1.0 / 3.0).abs() < 1e-9);

    // A clan's herd carries to its festival by the same rule: the same food, a third of the walkers.
    let clan = civs::own_clan(&w, civ).unwrap();
    let k = w.clans.get_mut(&clan).unwrap();
    k.herds = 0.5;
    k.actor.store = [0.0; N];
    k.actor.store[1] = 20.0 * k.actor.people;
    k.actor.store[ANIMALS] = k.actor.people;
    let load = k.carry(Carrier::Clan).load;
    assert!((load - 3.0 * CARRY.clan.load).abs() < 1e-9);
    let market = w.civs[&civ].market;
    let with = load_to(&w, &w.clans[&clan], market, 0.0);
    w.config.pack = false;
    let without = load_to(&w, &w.clans[&clan], market, 0.0);
    assert_eq!(with.share, without.share);
    assert!(with.walkers < without.walkers, "{} walkers with its herd, {} without", with.walkers, without.walkers);
    assert!(carriers(12.0, load) < carriers(12.0, CARRY.clan.load));
}

#[test]
fn an_animal_is_priced_in_days() {
    let (mut w, _, id) = stage(4);
    assert_eq!(pack::saves(&w, id), 0.0);
    w.units.get_mut(&id).unwrap().actor.beasts = PEOPLE;
    let (_, cost, _) = units::line(&w, id).unwrap();
    let bare = PEOPLE * cost / CARRY.warrior.load;
    assert!((pack::saves(&w, id) - bare * 2.0 / 3.0).abs() < 1e-9);
    assert_eq!(pack::keeping(PEOPLE), PEOPLE / HERD.tend);
    // On its store there is no walk to save.
    let (home, _, at_home) = stage(0);
    assert_eq!(pack::saves(&home, at_home), 0.0);
}

#[test]
fn keeping_comes_off_the_labour_before_the_line() {
    let (mut w, civ, id) = stage(6);
    let u = w.units.get_mut(&id).unwrap();
    u.actor.store = [0.0; N];
    u.actor.beasts = PEOPLE;
    u.camp_mut().unwrap().packs = true;
    // None in the store to replace the ones that wear out.
    w.civs.get_mut(&civ).unwrap().actor.store[ANIMALS] = 0.0;
    units::step(&mut w);
    let beasts = PEOPLE * (1.0 - PACK.wear);
    let carry = pack::carries(Carrier::Warrior, beasts, PEOPLE).load;
    let cost = walk_cost(6.0 * DAY, 1.0);
    // The ladder reads the animals before the turn's wear.
    let days = PEOPLE * UNIT.labour - PEOPLE / HERD.tend;
    let brought = w.civs[&civ].army.resupplied;
    assert!((brought - days * carry / cost).abs() < 1e-9, "brought {brought}, {} days at {carry}", days);
}

#[test]
fn animals_are_conserved_and_wear() {
    let (mut w, civ, id) = stage(2);
    w.order(civ, Order::Switches { unit: id, forage: false, supply: false }).unwrap();
    let all = animals(&w);
    pack(&mut w, civ, id, true);
    units::step(&mut w);
    assert_eq!(army(&w, id).beasts, PEOPLE);
    assert!((animals(&w) - all).abs() < 1e-9);
    // Some wear out each turn, and it takes more in their place.
    units::step(&mut w);
    assert!((army(&w, id).beasts - PEOPLE).abs() < 1e-9);
    assert!((animals(&w) - (all - PACK.wear * PEOPLE)).abs() < 1e-9);
    // Sent back, they are food in the store its line ends at.
    let (all, stored) = (animals(&w), w.civs[&civ].store[ANIMALS]);
    pack(&mut w, civ, id, false);
    units::step(&mut w);
    assert_eq!(army(&w, id).beasts, 0.0);
    assert!((w.civs[&civ].store[ANIMALS] - stored - PEOPLE * (1.0 - PACK.wear)).abs() < 1e-9);
    assert!((animals(&w) - (all - PACK.wear * PEOPLE)).abs() < 1e-9);
}

#[test]
fn a_cut_line_moves_nothing_and_nothing_eats_an_armys_animals() {
    let (mut w, civ, id) = stage(2);
    // A civ with no store to reach: its animals stay where they are, and only wear.
    w.civs.get_mut(&civ).unwrap().actor.store = [0.0; N];
    let far = at(4, -2);
    let u = w.units.get_mut(&id).unwrap();
    u.actor.home = far;
    u.actor.territory = vec![far];
    u.actor.store = [0.0; N];
    u.actor.beasts = 0.5;
    w.units.get_mut(&id).unwrap().camp_mut().unwrap().held = vec![far];
    w.units.get_mut(&id).unwrap().camp_mut().unwrap().dest = None;
    for t in &mut w.tiles {
        t.stock = [0.0; N];
    }
    pack(&mut w, civ, id, false);
    units::step(&mut w);
    assert!(units::cut_off(&w, id), "the stage's army is past its line");
    assert!((army(&w, id).beasts - 0.5 * (1.0 - PACK.wear)).abs() < 1e-9);
    assert_eq!(army(&w, id).hungry, 1);
}

#[test]
fn people_who_go_home_take_their_animals() {
    let (mut w, civ, id) = stage(2);
    w.units.get_mut(&id).unwrap().actor.beasts = PEOPLE;
    let all = animals(&w);
    let clan = civs::own_clan(&w, civ).unwrap();
    let had = w.clans[&clan].store[ANIMALS];
    units::disband(&mut w, id, Some(2), false);
    assert!((army(&w, id).beasts - 3.0).abs() < 1e-9);
    assert!((w.clans[&clan].store[ANIMALS] - had - 2.0).abs() < 1e-9);
    assert!((animals(&w) - all).abs() < 1e-9);

    // Surrender and giving up move all of them, and so does a fall.
    let rival = *w.civs.keys().find(|&&c| c != civ).unwrap();
    let mut surrendered = w.clone();
    assert!(units::surrender(&mut surrendered, id, rival));
    assert!((animals(&surrendered) - all).abs() < 1e-9);
    w.civs.get_mut(&civ).unwrap().actor.store = [0.0; N];
    let held = animals(&w);
    civs::fall(&mut w, civ, rival);
    assert!(w.units.values().all(|u| u.civ != civ));
    assert!((animals(&w) - held).abs() < 1e-9);
}

#[test]
fn off_is_the_control() {
    let (mut w, civ, id) = stage(2);
    w.config.pack = false;
    let refused = w.order(civ, Order::Pack { unit: id, on: true }).unwrap_err();
    assert_eq!(refused, "animals carry nothing in this game");
    w.units.get_mut(&id).unwrap().camp_mut().unwrap().packs = true;
    units::step(&mut w);
    assert_eq!(army(&w, id).beasts, 0.0);
}

#[test]
fn the_planner_puts_animals_on_an_armys_line() {
    let (mut w, civ, id) = stage(2);
    w.config.ai = true;
    units::plan(&mut w, civ, &mut |w, civ, d| match d {
        units::Decision::Order(order) => w.order(civ, order),
        units::Decision::Gift(food) => w.set_gift(civ, food),
    });
    assert!(army(&w, id).camp().unwrap().packs);
    w.units.get_mut(&id).unwrap().camp_mut().unwrap().packs = false;
    w.config.pack = false;
    units::plan(&mut w, civ, &mut |w, civ, d| match d {
        units::Decision::Order(order) => w.order(civ, order),
        units::Decision::Gift(food) => w.set_gift(civ, food),
    });
    assert!(!army(&w, id).camp().unwrap().packs);
}
