//! The herd (`herds.rs`, `jobs.rs`): how a herd breeds and what its land carries, the days that follow
//! it, the breeding stock kept out of the larder, the lean, a herd's start, the notch on the steady yield,
//! wide land, and the herd that goes with a daughter, a move and a merge.

use engine::clans::{adjust, eat, harvest, new_clan};
use engine::data::*;
use engine::dividing::divide_land;
use engine::hex::Hex;
use engine::jobs::{jobs, Job};
use engine::map::index;
use engine::reap::{reap, value_at, walks, Head, Reaped, Split};
use engine::stage::{open_market, Stage};
use engine::{herds, EventKind, World};

const EPS: f64 = 1e-9;
const RADIUS: i32 = 8;

fn at(q: i32, r: i32) -> usize {
    index(RADIUS, Hex { q, r }).unwrap()
}

/// A flat map of bare plains at fertility 1, a civ founded far from where the tests put their clans.
fn founded() -> (World, u32) {
    let mut s = Stage::flat(RADIUS);
    let civ = s.civs(&[at(5, -5)], 6.0)[0];
    let mut w = s.into_world();
    for t in &mut w.tiles {
        t.fertility = 1.0;
    }
    (w, civ)
}

/// Puts a clan of `civ` with `people` on `tiles` (its home first), holding them, at herding share `share`
/// with `animals` in its store.
fn hold(w: &mut World, civ: u32, tiles: &[usize], people: f64, share: f64, animals: f64) -> u32 {
    let id = w.next_id;
    w.next_id += 1;
    let mut c = new_clan(id, tiles[0], people);
    c.territory = tiles.to_vec();
    c.territory.sort_unstable();
    c.civ = Some(civ);
    c.herds = share;
    c.store[ANIMALS] = animals;
    for &t in tiles {
        w.tiles[t].claim = Some(id);
    }
    w.clans.insert(id, c);
    id
}

/// Four plains tiles around (-2, 0).
fn grass() -> Vec<usize> {
    vec![at(-2, 0), at(-1, 0), at(-2, 1), at(-1, -1)]
}

/// What clan `id` would reap with `split` and an empty larder.
fn reaps(w: &World, id: u32, split: Split) -> Reaped {
    let c = &w.clans[&id];
    let (_, yearly) = walks(w, c.home, &c.territory);
    reap(w, id, c.people, &[0.0; N], &[], &c.territory, &yearly, split, &vec![true; c.territory.len()])
}

fn herding(share: f64, head: f64) -> Split {
    Split { fields: 0.0, herds: share, head: Head::Stock(head), trade: 0.0 }
}

#[test]
fn a_herd_breeds_by_the_logistic_step_toward_what_its_land_carries_and_never_past_it() {
    assert!((herds::breed(5.0, 20.0) - HERD.breed * 5.0 * 0.75).abs() < EPS);
    let mut h = 1.0;
    for _ in 0..200 {
        h += herds::breed(h, 20.0);
        assert!(h <= 20.0 + EPS, "{h}");
    }
    assert!((h - 20.0).abs() < 1e-6);
    // Above it, it falls toward it and no further.
    assert!(21.0 + herds::breed(21.0, 20.0) >= 20.0);
    assert_eq!(200.0 + herds::breed(200.0, 20.0), 20.0);
    // With nothing to carry it neither breeds nor dies, and all of it is there to take.
    assert_eq!(herds::breed(7.0, 0.0), 0.0);
    assert_eq!(herds::take(7.0, 0.0, 0.0), 7.0);
    assert_eq!(herds::take(5.0, 1.0, 20.0), 0.0, "under its keep nothing is taken");
    assert_eq!(herds::take(10.0, herds::breed(10.0, 20.0), 20.0), HERD.breed * 20.0 / 4.0, "the steady yield");
}

#[test]
fn what_a_herd_carries_is_the_less_of_each_tiles_grass_and_days() {
    let (mut w, _) = founded();
    let (plains, hills) = (at(-2, 0), at(-1, 0));
    w.tiles[hills].terrain = HILLS;
    assert_eq!(herds::graze(&w, plains), HERD.graze[PLAINS]);
    w.tiles[plains].fertility = 0.5;
    assert_eq!(herds::graze(&w, plains), HERD.graze[PLAINS] * 0.5);
    let k = herds::carries(&w, &[plains, hills], &[100.0, 0.25]);
    assert!((k - HERD.graze[PLAINS] * 0.5 - 0.25 * HERD.tend).abs() < EPS, "{k}");
}

#[test]
fn the_days_a_herd_takes_follow_its_size() {
    let (mut w, civ) = founded();
    let id = hold(&mut w, civ, &grass(), 6.0, 0.5, 0.0);
    for t in grass() {
        w.tiles[t].stock[GAME] = 100.0;
    }
    let gathered = |r: &Reaped| r.takes.iter().map(|t| t[GAME]).sum::<f64>();
    let without = gathered(&reaps(&w, id, herding(0.0, 0.0)));
    let carry = reaps(&w, id, herding(0.5, 0.0)).carry;
    let none = gathered(&reaps(&w, id, herding(0.5, 0.0)));
    let half = gathered(&reaps(&w, id, herding(0.5, carry / 2.0)));
    let full = gathered(&reaps(&w, id, herding(0.5, carry)));
    let c = &w.clans[&id];
    let (_, yearly) = walks(&w, c.home, &c.territory);
    let row = jobs(&w, 6.0, &[], &c.territory, &yearly, herding(0.5, 0.0), &[true; 4], false, 0.0, (0, 0.0));
    assert_eq!(row.get(Job::Herd).share, 0.5);
    assert!((none - without).abs() < EPS, "no animals, no days: {none} and {without}");
    assert!(full < half && half < none, "a bigger herd leaves less for gathering: {none} {half} {full}");
}

#[test]
fn a_short_clan_eats_from_its_stock_at_most_the_lean_share() {
    for (stock, grain, ate) in [(20.0, 4.0, 0.8), (2.0, 0.0, 0.5), (20.0, 10.0, 0.0)] {
        let (mut w, civ) = founded();
        let id = hold(&mut w, civ, &grass(), 6.0, 0.5, stock);
        let c = w.clans.get_mut(&id).unwrap();
        c.basket = [0.0; N];
        c.basket[GRAIN] = grain;
        // What the meal alone gives.
        let mut meal = c.actor.clone();
        meal.store = c.basket;
        let got = meal.eat_by_diet(6.0);
        eat(&mut w);
        let c = &w.clans[&id];
        let short = (CLAN.stable_at * 6.0 - got).max(0.0);
        assert!((stock - c.store[ANIMALS] - short.min(HERD.lean * stock)).abs() < EPS, "{stock} {grain}");
        if ate > 0.0 {
            assert!(c.fed_ratio * 6.0 > got + EPS, "the animals fed it");
        }
    }
}

#[test]
fn the_breeding_stock_is_no_food_and_only_the_take_goes_to_the_festival() {
    let (mut w, civ) = founded();
    let tiles = grass();
    let herder = hold(&mut w, civ, &tiles, 6.0, 0.5, 60.0);
    let other = hold(&mut w, civ, &[at(-3, 3)], 6.0, 0.0, 0.0);
    assert_eq!(w.clans[&herder].stock(), 60.0);
    assert_eq!(w.clans[&herder].larder()[ANIMALS], 0.0);
    // The festival's load is the same with a herd ten times the size.
    let m = open_market(&mut w, tiles[0]);
    let load = |w: &mut World, stock: f64| {
        w.clans.get_mut(&herder).unwrap().store[ANIMALS] = stock;
        let l = engine::markets::load_to(w, &w.clans[&herder], m, DAY);
        (l.share, l.gain)
    };
    let big = load(&mut w, 600.0);
    assert_eq!(load(&mut w, 60.0), big);
    harvest(&mut w);
    let c = &w.clans[&herder];
    let take = c.harvest[ANIMALS];
    assert!(take > 0.0 && c.carry > 0.0);
    assert_eq!(c.basket[ANIMALS], take, "the basket holds the take, not the herd");
    let left = c.stock();
    assert!((left - (60.0 + herds::breed(60.0, c.carry) - take)).abs() < EPS, "the rest stays: {left}");

    // Its surplus is offered to trade; the stock isn't, nor is it levied: the capital's market takes
    // its share of the basket alone.
    let market = w.markets.get_mut(&m).unwrap();
    market.goods = vec![GRAIN, ANIMALS];
    for id in [herder, other] {
        w.clans.get_mut(&id).unwrap().market = Some(m);
    }
    w.clans.get_mut(&other).unwrap().basket = [0.0; N];
    w.clans.get_mut(&other).unwrap().basket[GRAIN] = 20.0;
    engine::markets::trade(&mut w);
    let traded = w.markets[&m].ware[ANIMALS];
    assert!(traded > 0.0 && traded <= take + EPS, "{traded} of {take}");
    assert_eq!(w.clans[&herder].stock(), left);

    // A full meal from the basket leaves the stock whole: the stock doesn't spoil.
    let c = w.clans.get_mut(&herder).unwrap();
    c.basket = [0.0; N];
    c.basket[GRAIN] = 6.0;
    c.basket[FISH] = 6.0;
    eat(&mut w);
    assert!((w.clans[&herder].stock() - left).abs() < EPS);
}

#[test]
fn a_herd_starts_from_the_game_on_its_clans_tiles_and_from_the_wild_beyond() {
    let want = HERD.start * 10.0;
    // Ample game, too little, none; and with animals already in the larder.
    for (game, had) in [([15.0, 5.0], 0.0), ([1.0, 1.0], 0.0), ([0.0, 0.0], 0.0), ([15.0, 5.0], 2.0)] {
        let (mut w, civ) = founded();
        let (a, b, near) = (at(-2, 0), at(-1, 0), at(0, 0));
        let id = hold(&mut w, civ, &[a, b], 10.0, 0.5, had);
        w.tiles[a].stock[GAME] = game[0];
        w.tiles[b].stock[GAME] = game[1];
        w.tiles[near].stock[GAME] = 9.0;
        herds::start(&mut w, id);
        assert_eq!(w.clans[&id].stock(), want, "{game:?}");
        let all = game[0] + game[1];
        let paid = (want - had).min(all);
        for (t, g) in [(a, game[0]), (b, game[1])] {
            let debit = if all > 0.0 { paid * g / all } else { 0.0 };
            assert!((w.tiles[t].stock[GAME] - (g - debit)).abs() < EPS, "{game:?}");
        }
        assert_eq!(w.tiles[near].stock[GAME], 9.0, "a neighbour's game is left");
    }
}

#[test]
fn the_notch_weighs_the_steady_herd_and_not_the_new_herds_first_turn() {
    let (mut w, civ) = founded();
    let id = hold(&mut w, civ, &grass(), 6.0, 0.0, 0.0);
    let c = w.clans[&id].clone();
    let (notch, start) = (HERD.notch, HERD.start * 6.0);
    let now = value_at(&w, &c, &c.territory, Split::planned(&c));
    let steady = value_at(&w, &c, &c.territory, Split { herds: notch, ..Split::planned(&c) });
    let new = value_at(&w, &c, &c.territory, herding(notch, start));
    assert!(steady > now + HERD.margin, "the herd it would have feeds it better: {steady} {now}");
    assert!(new <= now + HERD.margin, "the herd it would start with does not: {new} {now}");
    herds::notch(&mut w, id);
    let c = &w.clans[&id];
    assert_eq!((c.herds, c.stock()), (notch, start), "it takes herding up");
    let said: Vec<String> = w.events.iter().filter(|e| e.kind == EventKind::ClanHerding).map(|e| e.text(&w)).collect();
    assert_eq!(said, [format!("Clan {id} takes up herding at (-2, 0)")]);
}

#[test]
fn only_a_civs_fed_clan_on_three_grass_tiles_takes_up_a_herd() {
    let taken = |change: &dyn Fn(&mut World, u32)| {
        let (mut w, civ) = founded();
        let id = hold(&mut w, civ, &grass()[..3], 6.0, 0.0, 0.0);
        change(&mut w, id);
        herds::notch(&mut w, id);
        w.clans[&id].herds > 0.0
    };
    assert!(taken(&|_, _| {}));
    assert!(!taken(&|w, id| w.clans.get_mut(&id).unwrap().civ = None), "unaligned");
    assert!(!taken(&|w, id| w.clans.get_mut(&id).unwrap().starving = true), "starving");
    assert!(!taken(&|w, id| w.clans.get_mut(&id).unwrap().fields = 0.1), "it farms");
    assert!(!taken(&|w, _| w.tiles[at(-1, 0)].terrain = MOUNTAIN), "two grass tiles");
    assert!(!taken(&|w, _| w.config.herds = false), "herds off");
}

#[test]
fn a_herder_that_starves_or_is_crowded_off_its_grass_drops_a_notch_to_none() {
    let (mut w, civ) = founded();
    let id = hold(&mut w, civ, &grass()[..2], 6.0, 0.2, 9.0);
    herds::notch(&mut w, id);
    assert_eq!(w.clans[&id].herds, 0.1);
    herds::notch(&mut w, id);
    let c = &w.clans[&id];
    assert_eq!((c.herds, c.stock(), c.larder()[ANIMALS]), (0.0, 0.0, 9.0), "its animals are food");
    assert!(w.notes[&id].iter().any(|n| n.text.contains("gave up its herd")));
}

#[test]
fn a_clan_whose_herd_is_gone_is_no_herder_and_may_start_again() {
    let (mut w, civ) = founded();
    let id = hold(&mut w, civ, &grass(), 6.0, 0.5, 9.0);
    // Its children take every day of a turn, as far walks do, so its land carries nothing and the harvest takes the herd.
    w.clans.get_mut(&id).unwrap().nursing = 6.0 * CLAN.work;
    harvest(&mut w);
    let c = &w.clans[&id];
    assert_eq!((c.carry, c.stock(), c.harvest[ANIMALS], c.herds), (0.0, 0.0, 9.0, 0.5));
    w.clans.get_mut(&id).unwrap().nursing = 0.0;
    herds::notch(&mut w, id);
    assert_eq!(w.clans[&id].herds, 0.0, "it gives up its whole share");
    assert!(w.notes[&id].iter().any(|n| n.text.contains("no animals are left")));
    // Free of it, it takes herding up as any clan does, with a herd.
    w.clans.get_mut(&id).unwrap().store = [0.0; N];
    herds::notch(&mut w, id);
    let c = &w.clans[&id];
    assert_eq!((c.herds, c.stock()), (HERD.notch, HERD.start * 6.0));
}

#[test]
fn a_herder_holds_land_three_steps_out_and_others_two() {
    assert_eq!((HERD.radius, CLAN.territory_radius), (3, 2));
    for (share, radius) in [(0.0, 2), (HERD.herder, 3), (1.0, 3)] {
        let mut c = new_clan(1, 0, 6.0);
        c.herds = share;
        assert_eq!(herds::radius(&c), radius, "share {share}");
    }
}

#[test]
fn a_herd_is_divided_with_a_daughter_moves_with_its_clan_and_comes_in_a_merge() {
    // Division: half the animals and the mother's share.
    let (mut w, civ) = founded();
    let tiles = vec![at(-3, 0), at(-2, 0), at(-1, 0), at(-2, 1), at(-1, -1), at(-3, 1)];
    let id = hold(&mut w, civ, &tiles, 8.0, 0.4, 12.0);
    divide_land(&mut w, id);
    let d = w.clans.values().find(|c| c.parent == Some(id)).expect("a daughter");
    assert_eq!((d.herds, d.stock(), w.clans[&id].stock()), (0.4, 6.0, 6.0));

    // A move: its herd and share go with it.
    let (mut w, civ) = founded();
    let home = at(-2, 0);
    let id = hold(&mut w, civ, &[home], 6.0, 0.5, 3.0);
    for t in [at(-2, 2), at(-2, 1), at(-1, 1)] {
        w.tiles[t].cap[GAME] = 30.0;
        w.tiles[t].stock[GAME] = 30.0;
    }
    let c = w.clans.get_mut(&id).unwrap();
    (c.starving, c.hungry) = (true, CLAN.patience);
    adjust(&mut w);
    let c = &w.clans[&id];
    assert_ne!(c.home, home, "it moved on");
    assert!(c.stock() >= 3.0 && c.herds > 0.0, "{} {}", c.stock(), c.herds);

    // A merge brings its animals.
    let (mut w, civ) = founded();
    let big = hold(&mut w, civ, &grass(), 4.0, 0.5, 7.0);
    let small = hold(&mut w, civ, &[at(-3, 3)], 1.5, 0.5, 5.0);
    let m = open_market(&mut w, at(-2, 0));
    for id in [big, small] {
        w.clans.get_mut(&id).unwrap().market = Some(m);
    }
    engine::markets::people(&mut w);
    assert!(!w.clans.contains_key(&small), "merged");
    assert_eq!(w.clans[&big].stock(), 12.0);
}

#[test]
fn over_a_small_game_no_clan_farms_and_herds_at_once() {
    let mut w = Stage::retro("small", 2).unwrap().into_world();
    w.act(engine::Action::ChooseCiv { civ: None }).unwrap();
    let mut herders = 0;
    for _ in 0..60 {
        w.run(1);
        for c in w.clans.values() {
            assert!(c.fields == 0.0 || c.herds == 0.0, "turn {}: clan {}", w.turn, c.id);
            herders += u32::from(c.herds > 0.0);
        }
    }
    assert!(herders > 0, "some clan herds");
}
