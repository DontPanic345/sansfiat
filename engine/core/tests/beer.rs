//! Beer and the feast (`beer.rs`): grain into beer as a job, beer into a civ's store by the levy and out
//! again at its feast, what a feast is worth, and the save.

mod common;

use common::{at, total, R};
use engine::data::*;
use engine::jobs::{self, Job};
use engine::leaning::gift_leaning;
use engine::market::take;
use engine::markets::worths;
use engine::reap::{self, Split};
use engine::stage::Stage;
use engine::{beer, clans, fields, markets, stats, Config, World};

/// A led civ on bare plains whose own clan, on its capital, farms a tame floodplain there, has settled and
/// holds `grain`. Returns the world, the civ and the clan.
fn brewer(grain: f64) -> (World, u32, u32) {
    let mut s = Stage::flat(R);
    let civ = s.civs(&[at(-4, 0), at(4, -3)], 8.0)[0];
    s.lead(civ).unwrap();
    let mut w = s.into_world();
    w.config.ai = false;
    let id = w.civs[&civ].clan;
    let home = w.clans[&id].home;
    w.tiles[home].flood = true;
    w.tiles[home].tame = 1000;
    let c = w.clans.get_mut(&id).unwrap();
    c.settled = true;
    c.fields = 0.5;
    c.actor.store = [0.0; N];
    c.actor.store[GRAIN] = grain;
    // Other foods beside it, so grain past its share of the diet is spare.
    for g in [GAME, FRUIT, FISH] {
        c.actor.store[g] = 4.0;
    }
    c.harvest = [0.0; N];
    w.civs.get_mut(&civ).unwrap().actor.store = [0.0; N];
    (w, civ, id)
}

#[test]
fn a_brewing_clans_grain_falls_by_what_its_beer_took() {
    let (mut w, _, id) = brewer(10.0);
    let before = w.clone();
    clans::harvest(&mut w);
    let c = &w.clans[&id];
    let room = BREW.hold * c.people;
    assert!((c.brewed - room).abs() < 1e-9, "{} brewed, room for {room}", c.brewed);
    assert!((c.brew - c.brewed * BREW.days).abs() < 1e-9, "its days are the beer's");
    assert_eq!(c.basket[BEER], c.brewed);
    // What it reaped, its days spent: the same harvest with no brewing but those days gone.
    let mut same = before.clone();
    same.clans.get_mut(&id).unwrap().brew = c.brew;
    let k = &same.clans[&id];
    let (_, yearly) = reap::walks(&same, k.home, &k.territory);
    let gathers = vec![true; k.territory.len()];
    let reaped =
        reap::reap(&same, id, k.people, &k.larder(), &k.routes, &k.territory, &yearly, Split::actual(k), &gathers);
    let grain = reaped.food()[GRAIN];
    let took = c.brewed * BREW.grain;
    assert!((c.harvest[GRAIN] - (grain - took).max(0.0)).abs() < 1e-9, "growth reads the grain left");
    assert!((c.basket[GRAIN] - (10.0 + grain - took)).abs() < 1e-9, "{} grain", c.basket[GRAIN]);
    // And it never brews what it eats in full.
    let (mut poor, _, id) = brewer(0.0);
    poor.tiles.iter_mut().for_each(|t| (t.flood, t.stock) = (false, [0.0; N]));
    let c = poor.clans.get_mut(&id).unwrap();
    c.actor.store[GRAIN] = CLAN.diet_share * c.actor.people;
    clans::harvest(&mut poor);
    assert_eq!(poor.clans[&id].brewed, 0.0);
}

#[test]
fn beer_spoils_faster_than_grain_and_nobody_eats_it() {
    assert!(GOOD[BEER].spoil > GOOD[GRAIN].spoil && !GOOD[BEER].eaten);
    let (mut w, _, id) = brewer(0.0);
    let c = w.clans.get_mut(&id).unwrap();
    c.actor.store = [0.0; N];
    c.actor.store[BEER] = 6.0;
    assert_eq!(c.eat_by_diet(10.0), 0.0);
    assert_eq!(c.store[BEER], 6.0);
    assert_eq!(total(&c.store), 0.0, "beer is no food");
    // What fills an army's pack takes food alone.
    let mut store = c.store;
    store[GRAIN] = 5.0;
    assert_eq!(take(&mut store, 100.0)[BEER], 0.0);
    assert_eq!(store[BEER], 6.0);
    c.spoil();
    assert!((c.store[BEER] - 6.0 * (1.0 - GOOD[BEER].spoil)).abs() < 1e-9);
}

#[test]
fn brewing_is_a_job_whose_days_come_out_of_the_others() {
    let (w, _, id) = brewer(10.0);
    let c = w.clans[&id].clone();
    let rows = |days: f64| {
        let mut w = w.clone();
        w.clans.get_mut(&id).unwrap().brew = days;
        let gathers = vec![true; c.territory.len()];
        let yearly = vec![0.0; c.territory.len()];
        let j = jobs::of_clan(&w, id, c.people, &[], &c.territory, &yearly, Split::planned(&c), &gathers);
        let of = |job: Job| j.get(job).work.iter().sum::<f64>();
        [of(Job::Gather), of(Job::Fields), of(Job::Brew)]
    };
    let [gather, field, none] = rows(0.0);
    let [g, f, brew] = rows(2.0);
    assert_eq!(none, 0.0);
    assert!((brew - 2.0).abs() < 1e-9);
    assert!(g < gather && f < field, "{g} < {gather}, {f} < {field}");
    assert!((g + f + brew - gather - field).abs() < 1e-9, "the same days in all");
    // Only a settled clan with fields that isn't starving brews.
    let shut: [fn(&mut engine::Clan); 3] = [|c| c.settled = false, |c| c.fields = 0.0, |c| c.starving = true];
    for close in shut {
        let mut w = w.clone();
        close(w.clans.get_mut(&id).unwrap());
        clans::harvest(&mut w);
        assert_eq!((w.clans[&id].brew, w.clans[&id].brewed), (0.0, 0.0));
    }
    // With beer off, nobody does.
    let mut off = w.clone();
    off.config.beer = false;
    clans::harvest(&mut off);
    assert_eq!((off.clans[&id].brew, off.clans[&id].brewed), (0.0, 0.0));
}

#[test]
fn beer_is_conserved_from_the_harvest_to_the_store_to_the_feast() {
    let (mut w, civ, id) = brewer(20.0);
    w.civs.get_mut(&civ).unwrap().actor.store[BEER] = 3.0;
    let held = |w: &World| w.clans[&id].basket[BEER] + w.civs[&civ].store[BEER];
    clans::harvest(&mut w);
    let brewed = w.clans[&id].brewed;
    let before = held(&w);
    assert!((before - 3.0 - brewed).abs() < 1e-9 && brewed > 0.0);
    markets::trade(&mut w);
    // The levy takes it all into the store, which gives up to `Civ.beer`; the clan there drinks it.
    assert_eq!(w.clans[&id].basket[BEER], 0.0);
    let given = (3.0 + brewed).min(w.civs[&civ].beer);
    assert!((before - held(&w) - given).abs() < 1e-9, "{} drunk, {given} given", before - held(&w));
    assert!(w.markets[&w.civs[&civ].market].feast > 0.0);
}

/// A stranger's clan at a civ's market, which holds `beer`.
fn stranger(beer: f64) -> (World, u32, u32) {
    let (mut w, civ, own) = brewer(0.0);
    let id = w.next_id;
    w.next_id += 1;
    let mut c = w.clans[&own].clone();
    c.id = id;
    c.civ = None;
    c.settled = false;
    c.fields = 0.0;
    c.leaning.clear();
    w.clans.insert(id, c);
    for c in w.clans.values_mut() {
        c.basket = [0.0; N];
    }
    w.civs.get_mut(&civ).unwrap().actor.store[BEER] = beer;
    (w, civ, id)
}

#[test]
fn beer_buys_more_leaning_than_its_weight_in_food() {
    let (mut w, civ, id) = stranger(4.0);
    markets::trade(&mut w);
    let people: f64 = w.clans.values().filter(|c| c.market == Some(w.civs[&civ].market)).map(|c| c.people).sum();
    let c = &w.clans[&id];
    let share = c.people / people;
    let lean = c.leaning[&civ];
    assert!((lean - gift_leaning(FEAST.worth * 4.0 * share, c.people, false)).abs() < 1e-9);
    assert_eq!(c.gifts[&civ], lean);
    // As much food by weight buys less.
    let food = 4.0 * GOOD[BEER].weight / GOOD[GRAIN].weight;
    assert!(lean > gift_leaning(food * share, c.people, false));
    // The civ's own clan drinks and leans no further.
    assert!(!w.clans[&w.civs[&civ].clan].leaning.contains_key(&civ) || w.clans[&w.civs[&civ].clan].gifts.is_empty());
}

#[test]
fn a_feast_adds_its_draw_to_a_festivals_worth() {
    let (mut w, civ, id) = stranger(0.0);
    let market = w.civs[&civ].market;
    let worth = |w: &World| worths(w, &w.clans[&id]).iter().find(|x| x.0 == market).unwrap().1;
    let plain = worth(&w);
    let mut with = |feast: f64, usual: f64| {
        let m = w.markets.get_mut(&market).unwrap();
        (m.feast, m.usual) = (feast, usual);
        (worth(&w), w.markets[&market].clone())
    };
    // The clan lives beside the market, so it walks nothing.
    assert!((with(1.0, 1.0).0 - plain - FEAST.draw).abs() < 1e-9);
    assert_eq!(with(0.0, 0.0).0, plain);
    // Short of what clans are used to, it is worth less than a market that never held one.
    assert!((with(0.0, 0.5).0 - plain + 0.5 * FEAST.miss * FEAST.draw).abs() < 1e-9);
    // It fades with the walk, to nothing.
    let m = with(1.0, 1.0).1;
    assert!((beer::draw(&m, FEAST.far / 2.0) - FEAST.draw / 2.0).abs() < 1e-9);
    assert_eq!(beer::draw(&m, FEAST.far * 1.5), 0.0);
}

#[test]
fn clans_get_used_to_a_feast_at_once_and_forget_it_slowly() {
    let (mut w, civ, _) = stranger(FEAST.cap);
    let market = w.civs[&civ].market;
    w.civs.get_mut(&civ).unwrap().beer = FEAST.cap;
    for _ in 0..3 {
        w.civs.get_mut(&civ).unwrap().actor.store[BEER] = FEAST.cap;
        markets::trade(&mut w);
        assert!(beer::draw(&w.markets[&market], 0.0) > 0.0);
    }
    w.civs.get_mut(&civ).unwrap().beer = 0.0;
    let mut draws = Vec::new();
    for _ in 0..80 {
        markets::trade(&mut w);
        draws.push(beer::draw(&w.markets[&market], 0.0));
    }
    assert!(draws[..3].iter().any(|&d| d < 0.0), "a few turns after the last cup it is missed: {draws:?}");
    // Never 0, but under a day nobody speaks of it.
    let m = &w.markets[&market];
    assert!(draws[79] < 0.0 && !beer::missed(m) && !beer::held(m));
    assert!(draws[79] > draws[9] && draws[79] > -0.05 * FEAST.draw, "and then forgotten: {draws:?}");
}

#[test]
fn a_loaded_world_runs_on_as_the_saved_one_does() {
    let mut w = World::new(Config { seed: 9, radius: size_radius("small").unwrap(), ..Config::default() });
    while w.phase == engine::Phase::Pregame {
        w.run(1);
    }
    w.run(8);
    let civ = *w.civs.keys().next().unwrap();
    w.civs.get_mut(&civ).unwrap().beer = 6.0;
    assert!(w.clans.values().any(|c| c.brew > 0.0), "a clan brews");
    assert!(w.markets.values().any(|m| m.feast > 0.0 && m.feasted.is_some()), "a feast is held");
    let mut loaded: World = serde_json::from_str(&serde_json::to_string(&w).unwrap()).unwrap();
    // The sowers' index is derived, never saved.
    fields::index_sowers(&mut loaded);
    let of = |w: &World| w.civs[&civ].beer;
    assert_eq!(of(&loaded), 6.0);
    for _ in 0..10 {
        w.run(1);
        loaded.run(1);
        assert_eq!(stats::digest(&w), stats::digest(&loaded), "turn {}", w.turn);
    }
}
