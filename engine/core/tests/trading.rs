//! A clan visiting a second market (`markets::clearing`): it posts a row there as every owner does, its wares go
//! out and what they buy comes back, and both loads fit its walkers.

mod common;

use std::collections::BTreeMap;

use common::*;
use engine::data::*;
use engine::lots::{Lot, Lots};
use engine::market::weight;
use engine::markets::clearing::{members, trade_with, Owner, Settled, Trip, Visit};
use engine::markets::{by_market, trade};
use engine::reap::{self, Split};
use engine::stage_test::{list, Run};
use engine::{Action, World};

type Basket = [f64; N];

/// A clan of four at `tile` whose festival is `market`, holding `goods`.
fn clan(w: &mut World, tile: usize, market: u32, goods: &[(usize, f64)]) -> u32 {
    let id = put(w, &[tile], 4.0);
    let c = w.clans.get_mut(&id).unwrap();
    c.market = Some(market);
    for &(g, amount) in goods {
        c.basket[g] = amount;
    }
    id
}

/// A trip with salt out from `from` to `to`, at `capacity` of weight, by a clan that wants food there and holds
/// its salt dear at home.
fn trip(from: u32, to: u32, capacity: f64) -> Visit {
    let mut gain = [0.0; N];
    gain[SALT] = 1.0;
    let worth: Basket = std::array::from_fn(|g| if GOOD[g].eaten { 1.0 } else { 0.0 });
    let mut worth_home = worth;
    worth_home[SALT] = 2.0;
    Visit { from, to, capacity, days: 3.0, gain, worth, worth_home }
}

/// Two festivals, home's id the lower when `home_first`, and a trader at home with `salt` last traded there. Two
/// clans at the far one have food to spare and want salt; one at home has food. Returns the world, home, the far
/// market and the trader.
fn scene(home_first: bool, salt: f64) -> (World, u32, u32, u32) {
    let mut w = big();
    let (a, b) = (at_big(-5, 0), at_big(5, 0));
    let (home, far) = if home_first {
        let home = open(&mut w, a);
        (home, open(&mut w, b))
    } else {
        let far = open(&mut w, b);
        (open(&mut w, a), far)
    };
    let trader = clan(&mut w, at_big(-5, 1), home, &[(GRAIN, 4.0), (SALT, salt)]);
    let lot = Lot { good: SALT, source: at_big(-6, 0), markets: vec![home], share: 1.0 };
    w.clans.get_mut(&trader).unwrap().actor.lots = Lots(vec![lot]);
    clan(&mut w, at_big(-5, -1), home, &[(GRAIN, 9.0), (GAME, 3.0)]);
    for t in [at_big(5, 1), at_big(5, -1)] {
        clan(&mut w, t, far, &[(GRAIN, 30.0), (GAME, 10.0)]);
    }
    (w, home, far, trader)
}

fn held(w: &World) -> Basket {
    std::array::from_fn(|g| w.clans.values().map(|c| c.basket[g]).sum())
}

fn row(w: &World, market: u32, owner: Owner) -> &Settled {
    let mut rows = w.markets[&market].cleared.iter().flat_map(|c| &c.rows).filter(|r| r.owner == owner);
    let row = rows.next().expect("a row");
    assert!(rows.next().is_none(), "one row an owner at a market");
    row
}

/// What holds of any trip: each market's rows balance good by good, nothing is below zero, the trip is its row,
/// and both loads fit.
fn sound(w: &World, t: &Trip) {
    for m in w.markets.values() {
        for c in &m.cleared {
            for g in 0..N {
                assert!(c.rows.iter().map(|r| r.net[g]).sum::<f64>().abs() < 1e-9, "good {g} balances");
                assert!(c.rows.iter().all(|r| r.brought[g] >= 0.0 && r.kept[g] >= -1e-12));
                assert!(c.rows.iter().all(|r| r.brought[g] + r.net[g] >= -1e-12));
            }
        }
    }
    assert!(w.clans.values().all(|c| c.basket.iter().all(|&v| v >= -1e-12)));
    assert!(weight(&t.offer) <= t.capacity + 1e-9, "out {} of {}", weight(&t.offer), t.capacity);
    assert!(weight(&t.back) <= t.capacity + 1e-9, "back {} of {}", weight(&t.back), t.capacity);
    if !w.markets[&t.to].cleared.is_empty() {
        let r = row(w, t.to, Owner::Clan(t.clan));
        assert_eq!((r.from, r.brought, r.net), (Some(t.from), t.offer, t.net()));
    }
}

fn near(a: &Basket, b: &Basket) {
    for g in 0..N {
        assert!((a[g] - b[g]).abs() < 1e-9, "{}: {} against {}", GOODS[g], a[g], b[g]);
    }
}

#[test]
fn a_visitor_sells_salt_for_food_whichever_market_clears_first() {
    for home_first in [true, false] {
        let (mut w, home, far, id) = scene(home_first, 2.0);
        let (all, had) = (held(&w), w.clans[&id].basket);
        let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, 4.0))])).remove(&id).expect("its trip");
        sound(&w, &t);
        near(&held(&w), &all);
        assert_eq!((t.from, t.to, t.days), (home, far, 3.0));
        let net = t.net();
        assert!(net[SALT] < -0.1 && total(&net) > 0.1, "home first {home_first}: {net:?}");
        // One balance across both clearings: what it had, and what each row's net made of it.
        let at_home = row(&w, home, Owner::Clan(id)).net;
        near(&w.clans[&id].basket, &std::array::from_fn(|g| had[g] + at_home[g] + net[g]));
        // Its salt last changed hands at home, so all it sold crossed, and its buyers' lots say the way.
        let r = row(&w, far, Owner::Clan(id));
        assert!(r.crossing && (r.crossed[SALT] + net[SALT]).abs() < 1e-9);
        let buyers = w.clans.values().filter(|c| c.market == Some(far));
        for b in buyers {
            let lot = b.lots.of(SALT).next().expect("a lot");
            assert_eq!((lot.source, lot.markets.clone()), (at_big(-6, 0), vec![home, far]));
        }
    }
}

#[test]
fn salt_never_traded_before_hasnt_crossed() {
    let (mut w, home, far, id) = scene(true, 2.0);
    w.markets.get_mut(&home).unwrap().goods.clear();
    w.clans.get_mut(&id).unwrap().actor.lots = Lots::dug(SALT, at_big(-6, 0));
    let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, 4.0))])).remove(&id).unwrap();
    assert!(t.net()[SALT] < -0.1);
    let r = row(&w, far, Owner::Clan(id));
    assert!(!r.crossing && r.crossed == [0.0; N]);
}

#[test]
fn a_return_too_heavy_is_a_smaller_exchange_and_the_rest_stays_with_its_owners() {
    for home_first in [true, false] {
        for capacity in [0.6, 0.05] {
            let (mut w, home, far, id) = scene(home_first, 6.0);
            for c in w.clans.values_mut().filter(|c| c.market == Some(far)) {
                c.basket[GRAIN] = 400.0;
            }
            let all = held(&w);
            let free = trade_with(&mut w.clone(), &BTreeMap::from([(id, trip(home, far, 1e6))])).remove(&id).unwrap();
            assert!(weight(&free.back) > 2.0 * capacity, "unbounded it would carry {}", weight(&free.back));
            let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, capacity))])).remove(&id).unwrap();
            sound(&w, &t);
            near(&held(&w), &all);
            assert!(weight(&t.back) > 0.8 * capacity, "it fills its load: {} of {capacity}", weight(&t.back));
            assert!(t.net()[SALT] < 0.0);
        }
    }
}

#[test]
fn two_traders_share_the_buyers() {
    for home_first in [true, false] {
        let (mut w, home, far, a) = scene(home_first, 3.0);
        let b = clan(&mut w, at_big(-4, 0), home, &[(GRAIN, 4.0), (SALT, 3.0)]);
        let food = |t: &Trip| total(&t.net());
        for capacity in [6.0, 0.5] {
            let mut w = w.clone();
            let all = held(&w);
            let alone = trade_with(&mut w.clone(), &BTreeMap::from([(a, trip(home, far, capacity))]));
            let both =
                trade_with(&mut w, &BTreeMap::from([(a, trip(home, far, capacity)), (b, trip(home, far, capacity))]));
            assert_eq!(both.len(), 2);
            both.values().for_each(|t| sound(&w, t));
            near(&held(&w), &all);
            assert!(both.values().all(|t| food(t) > 0.01));
            let rate = |t: &Trip| food(t) / -t.net()[SALT];
            assert!(rate(&both[&a]) < 0.9 * rate(&alone[&a]), "each sells dearer alone");
        }
    }
}

#[test]
fn with_no_buyer_its_wares_come_home_and_gain_nothing() {
    for home_first in [true, false] {
        let (mut w, home, far, id) = scene(home_first, 2.0);
        w.clans.retain(|_, c| c.market == Some(home));
        let all = held(&w);
        let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, 4.0))])).remove(&id).unwrap();
        sound(&w, &t);
        near(&held(&w), &all);
        assert!(t.offer[SALT] > 0.1);
        assert_eq!((t.net(), t.unsold()), ([0.0; N], t.offer));
        assert_eq!(t.days, 3.0, "the walk is still walked");
    }
}

#[test]
fn a_visitor_never_offers_what_its_household_keeps() {
    let (mut w, home, far, id) = scene(false, 2.0);
    let c = w.clans.get_mut(&id).unwrap();
    c.basket[GRAIN] = 24.0;
    c.basket[OBSIDIAN] = 5.0;
    c.basket[BEER] = 1.0;
    let (basket, back) = (c.basket, engine::actors::keeps_back(&c.basket, c.people));
    assert!(back[SALT] > 0.0 && back[OBSIDIAN] > 0.0);
    let mut v = trip(home, far, 100.0);
    v.gain = [1.0; N];
    let t = trade_with(&mut w, &BTreeMap::from([(id, v)])).remove(&id).unwrap();
    near(&t.offer, &std::array::from_fn(|g| if g == SALT || g == OBSIDIAN { basket[g] - back[g] } else { 0.0 }));
}

#[test]
fn a_visit_is_no_attendance_and_only_a_real_second_market_is_one() {
    let (mut w, home, far, id) = scene(true, 2.0);
    let visits = BTreeMap::from([(id, trip(home, far, 4.0))]);
    let m = members(&w, &visits);
    assert_eq!(m[&far].visiting, vec![id]);
    assert!(m[&home].home.contains(&id) && !m[&far].home.contains(&id));
    for (mid, ids) in by_market(&w) {
        assert_eq!(m[&mid].home, ids);
    }
    for v in [trip(home, home, 4.0), trip(far, home, 4.0), trip(home, 9999, 4.0), trip(home, far, 0.0)] {
        assert!(members(&w, &BTreeMap::from([(id, v)])).values().all(|m| m.visiting.is_empty()));
    }
    trade_with(&mut w, &visits);
    assert_eq!((w.markets[&home].traders, w.markets[&far].traders), (2, 2));
}

#[test]
fn a_visitor_trades_beside_an_army_buying_into_its_stall() {
    let (mut w, civs, _) = three();
    let (home, far) = (open(&mut w, at_big(0, 3)), open(&mut w, at_big(0, 7)));
    let id = clan(&mut w, at_big(0, 4), home, &[(GRAIN, 4.0), (SALT, 3.0)]);
    clan(&mut w, at_big(1, 6), far, &[(GRAIN, 30.0), (GAME, 9.0)]);
    let army = put_camp(&mut w, civs[0], at_big(0, 7));
    let u = camp_mut(&mut w, army);
    u.actor.store = [0.0; N];
    u.actor.store[SALT] = 2.0;
    let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, 1.0))])).remove(&id).unwrap();
    sound(&w, &t);
    assert!(total(&t.net()) > 0.0);
    let (net, u) = (row(&w, far, Owner::Unit(army)).net, &w.units[&army]);
    assert!((total(&u.stall.as_ref().expect("a stall").food) - total(&net)).abs() < 1e-9 && total(&net) > 0.0);
    assert!((u.store[SALT] - (2.0 + net[SALT])).abs() < 1e-9);
}

/// A rich capital's market as the far one: its own clan pays the levy and an unaligned one takes the gift, and the
/// visitor trades with them and the store, taking part in neither.
#[test]
fn a_visitor_trades_beside_the_levy_the_gift_and_the_store() {
    let (mut w, civs, _) = led();
    let civ = civs[0];
    let far = w.civs[&civ].market;
    let home = open(&mut w, at_big(0, 3));
    let id = clan(&mut w, at_big(0, 4), home, &[(GRAIN, 4.0), (SALT, 3.0)]);
    let guest = clan(&mut w, at_big(1, 3), far, &[(GRAIN, 30.0), (GAME, 9.0)]);
    let own = clan(&mut w, at_big(1, 4), far, &[(GRAIN, 30.0), (GAME, 9.0)]);
    w.clans.get_mut(&own).unwrap().civ = Some(civ);
    let c = w.civs.get_mut(&civ).unwrap();
    c.store = [0.0; N];
    c.store[GRAIN] = 90.0;
    c.gift = 5.0;
    c.beer = 0.0;
    let mut plain = w.clone();
    trade(&mut plain);
    let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, 3.0))])).remove(&id).unwrap();
    sound(&w, &t);
    assert!(total(&t.net()) > 0.0 && t.net()[SALT] < 0.0);
    assert_eq!(w.levied, plain.levied, "the levy is the same");
    assert!(w.levied.contains_key(&own) && !w.levied.contains_key(&id));
    assert_eq!(w.civs[&civ].given, plain.civs[&civ].given, "and the gift");
    assert!(w.civs[&civ].given > 0.0 && w.clans[&guest].gifts.contains_key(&civ));
    assert!(!w.clans[&id].gifts.contains_key(&civ), "none of it to the visitor");
    for owner in [Owner::Clan(guest), Owner::Clan(own), Owner::Civ(civ), Owner::Clan(id)] {
        row(&w, far, owner);
    }
    assert_eq!(w.markets[&far].traders, plain.markets[&far].traders);
    let seen = engine::inspect::inspect(&w, engine::inspect::Target::Id(far)).unwrap();
    let rows = seen["cleared"][0]["rows"].as_array().unwrap();
    assert!(rows.iter().any(|r| r["owner"]["clan"] == id && r["from"] == home));
    assert!(!serde_json::to_string(&w).unwrap().contains("\"crossing\""), "the rows aren't saved");
}

/// What a clan of six on five fed tiles reaps with `share` of its days to trading, `brew` days meant for beer and
/// `nursing` days its children take.
fn worked(share: f64, brew: f64, nursing: f64) -> (f64, bool) {
    let mut w = big();
    let tiles = [at_big(0, 0), at_big(1, 0), at_big(-1, 0)];
    for &t in &tiles {
        w.tiles[t].stock = [20.0, 20.0, 20.0, 20.0, 20.0, 0.0, 0.0, 0.0, 0.0];
    }
    let id = put(&mut w, &tiles, 6.0);
    let c = w.clans.get_mut(&id).unwrap();
    (c.brew, c.nursing) = (brew, nursing);
    let c = c.clone();
    let (walks, yearly) = reap::walks(&w, c.home, &c.territory);
    let split = Split { trade: share, ..Split::default() };
    let gathers = vec![true; walks.tiles.len()];
    let r = reap::reap(&w, id, c.people, &c.larder(), &c.routes, &walks.tiles, &yearly, split, &gathers);
    let c = w.clans.get_mut(&id).unwrap();
    c.worked = r.worked;
    (total(&r.food()) + r.brewing, engine::trading::trader(c))
}

#[test]
fn only_every_working_day_to_trading_makes_a_trader() {
    assert_eq!(worked(1.0, 0.0, 0.0), (0.0, true));
    for share in [0.5, 0.95] {
        let (made, trader) = worked(share, 0.0, 0.0);
        assert!(made > 0.0 && !trader, "{share}");
    }
    let (made, trader) = worked(1.0, 2.0, 0.0);
    assert!(made > 0.0 && !trader, "brewing is a job");
    assert!(!worked(1.0, 0.0, 1e6).1, "no working days");
}

#[test]
fn a_trading_walk_is_stopped_by_what_stops_a_line() {
    let (mut w, civs, _) = three();
    let (from, mid, end) = (at_big(-5, 0), at_big(-1, 0), at_big(2, 0));
    // One strip of land from the first civ's capital east.
    for i in 0..w.tiles.len() {
        if !(-5..=2).any(|q| at_big(q, 0) == i) {
            w.tiles[i].terrain = SEA;
        }
    }
    let market = open(&mut w, end);
    let army = put_camp(&mut w, civs[0], end);
    let theirs = put_camp(&mut w, civs[1], at_big(5, 0));
    for c in w.civs.values_mut() {
        c.claim = vec![c.capital];
    }
    let route = |w: &World, civ| engine::trading::reached(w, from, civ).contains_key(&market);
    let line = |w: &World| engine::units::line(w, army).is_some();
    let both = |w: &World, open: bool, what: &str| {
        assert_eq!((route(w, Some(civs[0])), line(w)), (open, open), "{what}");
    };
    both(&w, true, "open ground");
    let claim = |w: &mut World, tile: usize| w.civs.get_mut(&civs[1]).unwrap().claim.push(tile);
    let mut cut = w.clone();
    claim(&mut cut, mid);
    cut.civs.get_mut(&civs[1]).unwrap().claim.sort_unstable();
    both(&cut, false, "a rival's land");
    assert!(route(&cut, None), "a clan of no civ minds nobody's land");
    camp_mut(&mut cut, army).camp_mut().unwrap().held = vec![end, mid];
    both(&cut, true, "its own army holding a rival's land");
    let mut held = w.clone();
    camp_mut(&mut held, theirs).camp_mut().unwrap().held = vec![mid];
    both(&held, false, "a rival's army on nobody's ground");
    let mut ends = w.clone();
    claim(&mut ends, end);
    claim(&mut ends, from);
    ends.civs.get_mut(&civs[1]).unwrap().claim.sort_unstable();
    both(&ends, true, "the ends are never blocked");
}

/// The visitor's leaning to the first civ after a clearing at its capital's market (`capital`) or at a plain one,
/// with `capacity` of walkers, the store there posting food.
fn leaning_after(capital: bool, capacity: f64) -> (f64, bool) {
    let (mut w, civs, _) = led();
    let civ = civs[0];
    let far = if capital { w.civs[&civ].market } else { open(&mut w, at_big(3, 3)) };
    let home = open(&mut w, at_big(0, 3));
    let id = clan(&mut w, at_big(0, 4), home, &[(GRAIN, 4.0), (SALT, 3.0)]);
    if !capital {
        clan(&mut w, at_big(3, 4), far, &[(GRAIN, 30.0), (GAME, 9.0)]);
    }
    let c = w.civs.get_mut(&civ).unwrap();
    c.store = [0.0; N];
    c.store[GRAIN] = 90.0;
    (c.gift, c.beer) = (0.0, 0.0);
    let t = trade_with(&mut w, &BTreeMap::from([(id, trip(home, far, capacity))])).remove(&id);
    let bought = t.is_some_and(|t| total(&t.net()) > 0.0);
    (w.clans[&id].leaning.get(&civ).copied().unwrap_or(0.0), bought)
}

#[test]
fn a_visitor_leans_to_a_civ_that_posted_for_the_food_it_gained() {
    let (gained, bought) = leaning_after(true, 3.0);
    assert!(bought && gained > 0.0, "{gained}");
    assert_eq!(leaning_after(true, 1e-12).0, 0.0, "nothing gained, nothing leaned");
    assert_eq!(leaning_after(false, 3.0), (0.0, true), "no civ posted");
}

/// The cut stage with no claim given keeps trading, whichever of its two markets clears first.
#[test]
fn with_no_claim_the_route_goes_on_in_either_market_order() {
    for far_last in [false, true] {
        let mut test = list().into_iter().find(|t| t.name == "rival-land-cuts-a-route").unwrap();
        test.orders.clear();
        let (mut w, _) = Run::new(&test).unwrap();
        let id = w.clans.values().find(|c| c.trading.is_some()).unwrap().id;
        let route = |w: &World| w.clans[&id].trading.clone().expect("a route");
        if far_last {
            let (was, now) = (route(&w).market, w.next_id);
            w.next_id += 1;
            let mut m = w.markets.remove(&was).unwrap();
            m.id = now;
            w.markets.insert(now, m);
            w.clans.get_mut(&id).unwrap().trading.as_mut().unwrap().market = now;
        }
        assert_eq!(route(&w).market > route(&w).home, far_last);
        let mut bought = 0.0;
        for _ in 0..2 {
            w.act(Action::EndTurn).unwrap();
            let t = route(&w);
            assert!(t.days > 0.0 && weight(&t.offer) > 0.0, "far last {far_last}: {t:?}");
            bought += (t.back[GRAIN] - t.offer[GRAIN]).max(0.0);
        }
        assert!(bought > 0.01, "far last {far_last}: {bought}");
    }
}
