//! Gifts, staged on bare plains: Red's capital at (−6, 0), its settlement at (−1, 0), Blue's capital at
//! (6, 0). A civ gives at each store's market from that store, shared by the leaning weight of the clans
//! there, after its units have drawn.

mod common;

use common::total;
use engine::clans::new_clan;
use engine::data::*;
use engine::gifts;
use engine::hex::Hex;
use engine::homes;
use engine::map::index;
use engine::markets::{self, trade};
use engine::stage::Stage;
use engine::units::{self, UnitKind};
use engine::{settle, Action, Basket, Order, World};

const RADIUS: i32 = 9;

fn tile(q: i32, r: i32) -> usize {
    index(RADIUS, Hex { q, r }).unwrap()
}

fn food(amount: f64) -> Basket {
    engine::market::spread(amount)
}

/// Red with a settlement, both stores holding 60 food and no unit drawing on them; Blue. Returns the
/// world, Red, the settlement's tile and market.
fn scene() -> (World, u32, usize, u32) {
    let (stage, red, t) = staged();
    let mut w = stage.into_world();
    w.units.clear();
    let mid = settle::at(&w, t).unwrap().market;
    (w, red, t, mid)
}

fn staged() -> (Stage, u32, usize) {
    let mut stage = Stage::flat(RADIUS);
    let ids = stage.civs(&[tile(-6, 0), tile(6, 0)], 5.0);
    let red = ids[0];
    let w = stage.world_mut();
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    w.clans.clear();
    for t in &mut w.tiles {
        t.claim = None;
    }
    let t = tile(-1, 0);
    w.order(red, Order::Signpost { tile: t }).unwrap();
    let id = w.next_id;
    w.next_id += 1;
    let mut c = new_clan(id, t, 4.0);
    c.civ = Some(red);
    homes::claim_land(w, id, &[t]);
    w.clans.insert(id, c);
    settle::step(w);
    let sid = settle::at(w, t).expect("a settlement").id;
    w.clans.remove(&id);
    w.settlements.get_mut(&sid).unwrap().store = food(60.0);
    let c = w.civs.get_mut(&red).unwrap();
    c.store = food(60.0);
    c.keep = Some(0.0);
    (stage, red, t)
}

/// An unaligned clan of `people` on `tile` that came to market `mid` with nothing.
fn visitor(w: &mut World, mid: u32, tile: usize, people: f64) -> u32 {
    let id = w.next_id;
    w.next_id += 1;
    let mut c = new_clan(id, tile, people);
    c.market = Some(mid);
    w.clans.insert(id, c);
    id
}

fn got(w: &World, clan: u32) -> f64 {
    total(&w.clans[&clan].basket)
}

#[test]
fn the_gift_is_shared_between_the_capital_and_a_settlement_by_the_clans_at_each() {
    let (mut w, red, _, smid) = scene();
    let cmid = w.civs[&red].market;
    let a = visitor(&mut w, cmid, tile(-5, 1), 6.0);
    let b = visitor(&mut w, smid, tile(-1, 1), 2.0);
    w.civs.get_mut(&red).unwrap().gift = 8.0;
    assert_eq!(gifts::gift_reach(&w, red), 2);
    trade(&mut w);
    assert!((got(&w, a) - 6.0).abs() < 1e-9, "{}", got(&w, a));
    assert!((got(&w, b) - 2.0).abs() < 1e-9, "{}", got(&w, b));
    assert!((w.civs[&red].given - 8.0).abs() < 1e-9);
    for id in [a, b] {
        assert!(w.clans[&id].leaning[&red] > 0.0, "clan {id} leans to Red");
    }
}

#[test]
fn a_starving_clan_counts_five_times_across_markets() {
    let (mut w, red, _, smid) = scene();
    let cmid = w.civs[&red].market;
    let a = visitor(&mut w, cmid, tile(-5, 1), 5.0);
    let b = visitor(&mut w, smid, tile(-1, 1), 1.0);
    w.clans.get_mut(&b).unwrap().starving = true;
    w.civs.get_mut(&red).unwrap().gift = 10.0;
    trade(&mut w);
    assert!((got(&w, a) - 5.0).abs() < 1e-9 && (got(&w, b) - 5.0).abs() < 1e-9);
}

#[test]
fn what_a_store_cant_give_passes_on_and_what_the_last_cant_stays_unspent() {
    // The capital keeps all it has: the settlement gives the whole gift.
    let (mut w, red, t, smid) = scene();
    let cmid = w.civs[&red].market;
    let a = visitor(&mut w, cmid, tile(-5, 1), 6.0);
    let b = visitor(&mut w, smid, tile(-1, 1), 2.0);
    let c = w.civs.get_mut(&red).unwrap();
    c.keep = Some(60.0);
    c.gift = 8.0;
    trade(&mut w);
    assert_eq!(got(&w, a), 0.0);
    assert!((got(&w, b) - 8.0).abs() < 1e-9);
    assert!((total(&settle::at(&w, t).unwrap().store) - 52.0).abs() < 1e-9, "from the store there");
    // The settlement's store is empty: the capital gives its part, and the rest is unspent.
    let (mut w, red, t, smid) = scene();
    let cmid = w.civs[&red].market;
    let a = visitor(&mut w, cmid, tile(-5, 1), 6.0);
    visitor(&mut w, smid, tile(-1, 1), 2.0);
    let sid = settle::at(&w, t).unwrap().id;
    w.settlements.get_mut(&sid).unwrap().store = [0.0; N];
    w.civs.get_mut(&red).unwrap().gift = 8.0;
    trade(&mut w);
    assert!((got(&w, a) - 6.0).abs() < 1e-9);
    assert!((w.civs[&red].given - 6.0).abs() < 1e-9);
}

#[test]
fn a_gift_at_a_settlement_conserves_every_good() {
    let (mut w, red, t, smid) = scene();
    visitor(&mut w, smid, tile(-1, 1), 2.0);
    let held = |w: &World| -> Basket {
        std::array::from_fn(|g| settle::at(w, t).unwrap().store[g] + w.clans.values().map(|c| c.basket[g]).sum::<f64>())
    };
    w.civs.get_mut(&red).unwrap().gift = 3.0;
    let before = held(&w);
    trade(&mut w);
    for (b, a) in before.iter().zip(held(&w)) {
        assert!((a - b).abs() < 1e-9);
    }
}

#[test]
fn a_store_feeds_its_army_before_it_gives_at_the_capital_and_at_a_settlement() {
    for at_settlement in [false, true] {
        let (mut stage, red, t) = staged();
        let home = if at_settlement { t } else { stage.world().civs[&red].capital };
        let army = stage.army(red, home, 3.0);
        let mut w = stage.into_world();
        w.units.retain(|_, u| u.kind() == UnitKind::Camp);
        w.units.get_mut(&army).unwrap().store = [0.0; N];
        let u = &w.units[&army];
        let draw = units::cap_of(u) + u.eats();
        assert!((gifts::held_back(&w, red, home) - draw).abs() < 1e-9, "the pack's room and a turn's eating");
        let mid = if at_settlement { settle::at(&w, t).unwrap().market } else { w.civs[&red].market };
        visitor(&mut w, mid, tile(-2, 2), 6.0);
        let store = draw + 4.0;
        if at_settlement {
            let sid = settle::at(&w, t).unwrap().id;
            w.settlements.get_mut(&sid).unwrap().store = food(store);
        } else {
            w.civs.get_mut(&red).unwrap().store = food(store);
        }
        w.civs.get_mut(&red).unwrap().gift = 10.0;
        trade(&mut w);
        assert!((w.civs[&red].given - 4.0).abs() < 1e-9, "the gift takes what is left: {}", w.civs[&red].given);
    }
}

#[test]
fn the_keep_holds_only_the_capital() {
    let (mut w, red, t, _) = scene();
    w.civs.get_mut(&red).unwrap().keep = Some(7.0);
    let capital = w.civs[&red].capital;
    assert_eq!(gifts::held_back(&w, red, capital), 7.0);
    assert_eq!(gifts::held_back(&w, red, t), 0.0);
}

#[test]
fn a_scout_draws_two_turns_eating_or_on_an_errand_a_quarter_pack() {
    let (stage, red, _) = staged();
    let mut w = stage.into_world();
    let capital = w.civs[&red].capital;
    w.units.retain(|_, u| u.kind() == UnitKind::Scout && u.civ == red);
    let id = *w.units.keys().next().expect("a scout");
    w.units.get_mut(&id).unwrap().store = [0.0; N];
    let u = &w.units[&id];
    assert!((gifts::held_back(&w, red, capital) - 2.0 * u.eats()).abs() < 1e-9);
    w.order(red, Order::Move { unit: id, to: tile(-4, 0) }).unwrap();
    let u = &w.units[&id];
    assert!((gifts::held_back(&w, red, capital) - SCOUT.out * units::cap_of(u)).abs() < 1e-9);
}

#[test]
fn a_gift_that_reaches_nobody_names_the_nearest_market_from_the_nearest_store() {
    let (mut w, red, t, _) = scene();
    assert_eq!(gifts::gift_reach(&w, red), 0);
    assert_eq!(gifts::gift_near(&w, red), None, "no market has a clan that isn't Red's");
    assert!(gifts::reach_words(&w, red).contains("no reachable market has"));
    // One market two steps from the settlement, one three from the capital and further from it.
    let near = markets::raise(&mut w, tile(1, 0));
    let far = markets::raise(&mut w, tile(-6, 3));
    visitor(&mut w, near, tile(1, 1), 3.0);
    visitor(&mut w, far, tile(-6, 4), 3.0);
    let n = gifts::gift_near(&w, red).unwrap();
    assert_eq!((n.market, n.from, n.steps, n.clans), (near, t, 2, 1));
    let words = gifts::reach_words(&w, red);
    assert!(words.contains("(1, 0)") && words.contains("2 steps from your settlement at (-1, 0)"), "{words}");
}
