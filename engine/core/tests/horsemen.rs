//! Horsemen (`units/mounts.rs`): raised only from a clan that keeps a herd, with its mount; the march
//! and the food of an army that rides; mounts and animals conserved; and the packs a civ keeps food for.

mod common;

use common::{at, put, R};
use engine::actors::walk_cost;
use engine::data::*;
use engine::stage::Stage;
use engine::units::{self, Unit, UnitKind};
use engine::{civs, Order, World};

/// Two civs on bare plains, the first led, its own clan of 8 herding `herd` animals, 60 grain and 10
/// animals in its store. Returns the world, the civ and the clan.
fn stage(herd: f64) -> (World, u32, u32) {
    let mut s = Stage::flat(R);
    let ids = s.civs(&[at(-5, 0), at(5, -3)], 8.0);
    s.lead(ids[0]).unwrap();
    let mut w = s.into_world();
    w.config.ai = false;
    w.config.exchange = false;
    let clan = civs::own_clan(&w, ids[0]).unwrap();
    keeps(&mut w, clan, herd);
    let c = w.civs.get_mut(&ids[0]).unwrap();
    c.actor.store = [0.0; N];
    c.actor.store[1] = 60.0;
    c.actor.store[ANIMALS] = 10.0;
    (w, ids[0], clan)
}

/// Gives clan `id` a herding share and `herd` animals of stock, or neither.
fn keeps(w: &mut World, id: u32, herd: f64) {
    let k = w.clans.get_mut(&id).unwrap();
    k.herds = if herd > 0.0 { 0.5 } else { 0.0 };
    k.actor.store[ANIMALS] = herd;
}

fn raise(w: &mut World, civ: u32, n: u32, fighter: Fighter, into: Option<u32>) -> Result<(), String> {
    w.order(civ, Order::Raise { n, kind: UnitKind::Camp, fighter, into, at: None })
}

/// An army of `civ` of five of `fighter` on `tile`, an army of its own, its pack full of grain.
fn army(w: &mut World, civ: u32, tile: usize, fighter: Fighter) -> u32 {
    let mut s = Stage::flat(R);
    std::mem::swap(s.world_mut(), w);
    let id = s.army_of(civ, tile, 5.0, fighter);
    *w = s.into_world();
    let u = w.units.get_mut(&id).unwrap();
    let pack = engine::market::total(&u.store);
    u.actor.store = [0.0; N];
    u.actor.store[1] = pack;
    id
}

fn unit(w: &World, id: u32) -> &Unit {
    &w.units[&id]
}

/// Every animal in the stores, the clans, the armies and their packs, and every mount ridden.
fn animals(w: &World) -> f64 {
    let ridden = |u: &Unit| u.camp().map_or(0.0, |c| c.stack[Fighter::Horsemen.index()]) * PACK.mount;
    w.civs.values().map(|c| c.store[ANIMALS]).sum::<f64>()
        + w.clans.values().map(|k| k.store[ANIMALS]).sum::<f64>()
        + w.units.values().map(|u| u.beasts + u.store[ANIMALS] + ridden(u)).sum::<f64>()
}

#[test]
fn a_store_full_of_animals_raises_no_horseman_without_a_herding_clan() {
    let (mut w, civ, clan) = stage(0.0);
    // Animals in the clan's store are food, not a herd, while it has no herding share.
    w.clans.get_mut(&clan).unwrap().actor.store[ANIMALS] = 20.0;
    let why = raise(&mut w, civ, 1, Fighter::Horsemen, None).unwrap_err();
    assert_eq!(why, "none of your clans keeps a herd");
    assert!(w.units.values().all(|u| u.kind() != UnitKind::Camp));
    raise(&mut w, civ, 1, Fighter::Warriors, None).expect("a warrior");
}

#[test]
fn a_herd_under_spare_gives_no_mount() {
    let (mut w, civ, _) = stage(PACK.spare - 0.5);
    let why = raise(&mut w, civ, 1, Fighter::Horsemen, None).unwrap_err();
    assert_eq!(why, "no clan at that store's market has an animal to spare");

    let (mut w, civ, _) = stage(PACK.spare);
    w.config.pack = false;
    assert_eq!(raise(&mut w, civ, 1, Fighter::Horsemen, None).unwrap_err(), "animals carry nothing in this game");
    w.config.pack = true;
    w.civs.get_mut(&civ).unwrap().actor.store = [0.0; N];
    w.civs.get_mut(&civ).unwrap().actor.store[1] = units::pack_cap(1.0);
    assert_eq!(raise(&mut w, civ, 1, Fighter::Horsemen, None).unwrap_err(), "the store can't fill their packs");
}

#[test]
fn a_rider_and_his_mount_leave_the_herding_clan_with_the_biggest_herd_first() {
    let (mut w, civ, clan) = stage(3.0);
    let bigger = put(&mut w, &[at(-4, 0)], 8.0);
    let market = w.civs[&civ].market;
    let k = w.clans.get_mut(&bigger).unwrap();
    (k.civ, k.market) = (Some(civ), Some(market));
    keeps(&mut w, bigger, 6.0);
    let all = animals(&w);
    raise(&mut w, civ, 1, Fighter::Horsemen, None).expect("a horseman");
    assert_eq!(w.clans[&bigger].stock(), 5.0);
    assert_eq!((w.clans[&bigger].people, w.clans[&clan].stock()), (7.0, 3.0));
    let id = units::camp(&w, civ).unwrap().id;
    assert_eq!(unit(&w, id).camp().unwrap().stack[Fighter::Horsemen.index()], 1.0);
    assert_eq!(unit(&w, id).eats(), 1.5 * UNIT.food);
    assert!((engine::market::total(&unit(&w, id).store) - 1.5 * units::pack_cap(1.0)).abs() < 1e-9);
    assert!((animals(&w) - all).abs() < 1e-9);
    // One rider a clan.
    raise(&mut w, civ, 5, Fighter::Horsemen, Some(id)).expect("two more");
    assert_eq!(unit(&w, id).people, 3.0);
    assert_eq!((w.clans[&bigger].stock(), w.clans[&clan].stock()), (4.0, 2.0));
}

#[test]
fn a_mixed_army_walks_at_a_warriors_pace() {
    let (mut w, civ, _) = stage(0.0);
    let start = at(-4, 0);
    let horse = army(&mut w, civ, start, Fighter::Horsemen);
    let mut mixed = w.clone();
    let c = mixed.units.get_mut(&horse).unwrap();
    c.add_people(Fighter::Warriors, 1.0);
    for (w, steps) in [(&mut w, 7), (&mut mixed, 3)] {
        w.order(civ, Order::Move { unit: horse, to: at(4, 0) }).unwrap();
        units::step(w);
        assert_eq!(unit(w, horse).home, at(-4 + steps, 0));
    }
    assert_eq!((unit(&w, horse).march(), unit(&mixed, horse).march()), (2.0, 1.0));
}

#[test]
fn what_is_left_of_the_day_after_arriving_is_a_days_labour() {
    let (mut w, civ, _) = stage(0.0);
    let id = army(&mut w, civ, at(-5, 0), Fighter::Horsemen);
    w.order(civ, Order::Switches { unit: id, forage: false, supply: true }).unwrap();
    w.units.get_mut(&id).unwrap().actor.store = [0.0; N];
    w.order(civ, Order::Move { unit: id, to: at(-1, 0) }).unwrap();
    units::step(&mut w);
    assert_eq!(unit(&w, id).home, at(-1, 0));
    // Four days' walk in half of them: of its day and a half a rider left, not three.
    let (_, cost, carry) = units::line(&w, id).unwrap();
    assert_eq!(cost, walk_cost(4.0 * DAY, 1.0));
    let left = (2.0 * UNIT.labour - 4.0 * DAY) / 2.0;
    let brought = w.civs[&civ].army.resupplied;
    let want = carry * left / UNIT.labour;
    assert!((brought - want).abs() < 1e-9, "brought {brought}, a day's share {want}");
}

#[test]
fn mounts_and_animals_go_home_with_their_riders() {
    let (mut w, civ, _) = stage(0.0);
    let id = army(&mut w, civ, at(-4, 0), Fighter::Horsemen);
    w.units.get_mut(&id).unwrap().actor.beasts = 5.0;
    let clan = civs::own_clan(&w, civ).unwrap();
    let all = animals(&w);
    units::disband(&mut w, id, Some(2), false);
    assert!((w.clans[&clan].store[ANIMALS] - 2.0 * (PACK.mount + 1.0)).abs() < 1e-9);
    assert!((animals(&w) - all).abs() < 1e-9);

    let rival = *w.civs.keys().find(|&&c| c != civ).unwrap();
    let mut surrendered = w.clone();
    assert!(units::surrender(&mut surrendered, id, rival));
    assert!((animals(&surrendered) - all).abs() < 1e-9);
    units::give_up(&mut w, id, clan);
    assert!((w.clans[&clan].store[ANIMALS] - 5.0 * (PACK.mount + 1.0)).abs() < 1e-9);
    assert!((animals(&w) - all).abs() < 1e-9);
}

#[test]
fn a_horsemans_ring_is_narrower_by_what_he_eats() {
    let (mut w, civ, _) = stage(0.0);
    let id = army(&mut w, civ, at(-5, 0), Fighter::Horsemen);
    let (bare, ridden) = (units::ring(&w, civ), units::ring_of(&w, id));
    assert!(!bare.is_empty());
    for (tile, share) in &bare {
        assert!((ridden[tile] - 1.5 * share).abs() < 1e-9);
    }
}

#[test]
fn a_civ_keeps_back_a_pack_for_each_army() {
    let (mut w, civ, _) = stage(0.0);
    assert_eq!(civs::keep(&w, civ), units::pack_cap(f64::from(UNIT.first)));
    let foot = army(&mut w, civ, at(-5, 0), Fighter::Warriors);
    assert_eq!(civs::keep(&w, civ), units::cap_of(unit(&w, foot)));
    let horse = army(&mut w, civ, at(-4, 0), Fighter::Horsemen);
    assert_ne!(foot, horse);
    assert_eq!(civs::keep(&w, civ), units::pack_cap(5.0) + 1.5 * units::pack_cap(5.0));
}
