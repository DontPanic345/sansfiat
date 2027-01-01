//! The judge's beer group (`judge_beer.rs`): what it counts in a played game from the pick to +200, that it
//! scores the same twice, and that beer stays out of the goods group.

use engine::beer;
use engine::civs;
use engine::data::*;
use engine::judge::Watch;
use engine::towns;
use engine::{Action, Config, Phase, World};

/// A game on the seed-2 map from its pick, watched to +200, with the civs it holds.
fn played() -> (World, Vec<u32>, Watch) {
    let mut w = World::new(Config { seed: 2, radius: 16, army: true, gifts: true, zone: true, ..Config::default() });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    let civs: Vec<u32> = w.civs.keys().copied().collect();
    let mut watch = Watch::new(&w);
    let pick = w.turn;
    for _ in 0..200 {
        w.run(1);
        watch.turn(&w);
    }
    assert_eq!(w.turn, pick + 200, "the game runs 200 turns past the pick");
    (w, civs, watch)
}

#[test]
fn the_group_counts_what_the_game_holds_at_200() {
    let (w, civs, watch) = played();
    let b = watch.scores(&w, &civs).beer;

    // The same counts read straight off the world at +200.
    let at_civ = |m: u32| beer::host(&w, m).is_some();
    let clans = w.clans.values().filter(|c| c.market.is_some_and(at_civ)).count() as u32;
    let capitals: Vec<usize> = civs::alive(&w).map(|c| c.capital).collect();
    let capital_towns = towns::towns(&w).iter().filter(|t| capitals.contains(&t.tile)).count() as u32;
    assert!(clans > 0, "the game has clans at a civ's market to count");
    assert_eq!(b.total.clans_200, clans, "the clans at a civ's markets at +200");
    assert_eq!(b.total.capital_town_200, capital_towns, "the capitals that read as towns at +200");
    assert_eq!(b.capitals_200, capitals.len() as u32, "the civs alive at +200");

    // The per-civ counts add up to the total, and the feasts agree with the civs that held one.
    let per_civ: u32 = b.civs.values().map(|c| c.clans_200).sum();
    assert_eq!(per_civ, b.total.clans_200, "the civs' clans add to the total");
    assert_eq!(b.civs_feasting > 0, b.total.feast_turns > 0, "a feast is held by a civ");
    assert_eq!(b.first_feast.is_some(), b.total.feast_turns > 0, "a first feast exists when feasts were held");
    assert!(b.total.feast_turns <= 200, "a turn holds a feast at most once in all");
}

#[test]
fn a_game_scores_the_same_beer_twice() {
    let (w, civs, watch) = played();
    let (w2, civs2, watch2) = played();
    assert_eq!(
        watch.scores(&w, &civs).beer,
        watch2.scores(&w2, &civs2).beer,
        "the same game gives the same beer group"
    );
}

#[test]
fn beer_is_left_out_of_the_salt_and_obsidian_counts() {
    let (w, civs, watch) = played();
    let names: Vec<String> = watch.scores(&w, &civs).goods.goods.into_iter().map(|g| g.good).collect();
    assert_eq!(names, ["salt", "obsidian"], "the goods that are dug and not eaten: salt and obsidian");
    assert!(!GOOD[BEER].eaten && GOOD[BEER].dig == 0.0, "beer is not eaten and not dug, so it is no ware");
}
