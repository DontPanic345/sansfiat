//! The engine's five promises, over generated games: no sequence of actions panics; a save replays to the same
//! digest; food and people are neither made nor lost outside the rules; no store goes negative; and an action the
//! rules refuse changes nothing, while one they allow does what they say.
//!
//! `PROPERTY_CASES=N` draws N games on each of the seven retro maps and at least N staged ones, the same ones every
//! time; `PROPERTY_MAP=small-2` keeps one map. Add `-- --nocapture` for what each run met. A failure prints the map,
//! the seed, the turn and every action tried.

#[path = "properties/flows.rs"]
mod flows;
#[path = "properties/rules.rs"]
mod rules;
#[path = "properties/support.rs"]
mod support;

use engine::actors::{spoil, spoil_keeping, upkeep};
use engine::data::*;
use engine::market::{total, Basket};
use engine::units::UnitKind;
use engine::{stats, Action, Actor, Order, Phase, Save, World};
use rules::Call;
use support::{draw, real, staged, Play, Rng, Seen, FAMILIES, GIFT, TURNS};

fn met(names: &[&str]) -> Vec<String> {
    names.iter().map(|s| s.to_string()).collect()
}

/// Every order family, taken and refused.
fn every_family() -> Vec<String> {
    FAMILIES.iter().flat_map(|f| [format!("{f} accepted"), format!("{f} refused")]).collect()
}

/// Plays `play` from its pick past its end, `orders` drawn actions a turn: `act` takes each one.
fn play_out(play: &mut Play, orders: usize, mut act: impl FnMut(&mut Play, Action)) {
    let end = play.w.turn + TURNS + 2;
    // At the pick no order holds yet; the driver then leads, whatever was drawn.
    for _ in 0..orders {
        let a = draw(&play.w, &mut play.rng);
        if !matches!(a, Action::ChooseCiv { .. }) {
            act(play, a);
        }
    }
    act(play, Action::EndTurn);
    act(play, Action::ChooseCiv { civ: Some(u32::MAX) });
    let civ = play.w.civs.keys().next().copied();
    act(play, Action::ChooseCiv { civ });
    while play.w.turn < end {
        for _ in 0..orders {
            let a = draw(&play.w, &mut play.rng);
            act(play, a);
        }
        act(play, Action::EndTurn);
    }
    assert!(matches!(play.w.phase, Phase::Over(_)), "the turn limit ends the game");
}

#[test]
fn no_sequence_of_actions_panics() {
    let mut seen = Seen::default();
    for mut play in real().chain(staged(160)) {
        play_out(&mut play, 12, |play, a| {
            let before = play.w.phase;
            let took = play.act(&a).is_ok();
            seen.action(before, &a, took);
            if before != play.w.phase && matches!(a, Action::EndTurn) {
                seen.add("a game ends");
            }
        });
    }
    seen.report("no panic", &every_family());
}

#[test]
fn a_save_replays_to_the_same_digest() {
    let mut seen = Seen::default();
    for mut play in real() {
        play.lead();
        play.act(&Action::SetGift { food: GIFT }).unwrap();
        let (half, end) = (play.w.turn + TURNS / 2, play.w.turn + TURNS + 1);
        let mut midway = None;
        while play.w.turn < end {
            let food = CIV.store_cap * play.rng.unit();
            let _ = play.act(&Action::SetGift { food });
            for _ in 0..8 {
                let a = draw(&play.w, &mut play.rng);
                let took = play.act(&a).is_ok();
                seen.action(play.w.phase, &a, took);
            }
            if play.w.turn == half {
                midway = Some((stats::digest(&play.w), play.w.log.len()));
            }
            play.act(&Action::EndTurn).unwrap();
        }
        let (digest, len) = midway.expect("a turn halfway");
        let text = serde_json::to_string(&play.w.save()).unwrap();
        let save: Save = serde_json::from_str(&text).unwrap();
        assert!(save.log.contains(&Action::SetGift { food: GIFT }), "the gift reads back to the bit");
        // The one replay is read twice: stopped halfway through the save, then on through the rest of it.
        let mut again = World::replay_to(&save, Some(half)).unwrap();
        assert_eq!((again.log.len(), stats::digest(&again)), (len, digest), "halfway, {}", play.name);
        for a in &save.log[len..] {
            again.act(a.clone()).unwrap();
        }
        assert_eq!(stats::digest(&again), stats::digest(&play.w), "at the end, {}", play.name);
        assert!(again == play.w, "what isn't saved is rebuilt too, {}", play.name);
        seen.add("a save replayed");
    }
    seen.report("a save replays", &met(&["setGift accepted", "a save replayed"]));
}

#[test]
fn food_and_people_are_neither_made_nor_lost_outside_the_rules() {
    let mut seen = Seen::default();
    for mut play in real().chain(staged(120)) {
        if play.before.turn < play.founded.turn {
            flows::watch(&mut play.before.clone(), |name, a, b| flows::step(name, a, b, &mut seen));
        } else {
            flows::founding(&play.before, &play.founded);
        }
        play_out(&mut play, 5, |play, a| {
            let before = play.w.clone();
            if matches!(a, Action::EndTurn) && before.phase != Phase::Choose {
                let mut watched = before.clone();
                flows::watch(&mut watched, |name, a, b| flows::step(name, a, b, &mut seen));
                play.act(&a).unwrap();
                assert!(
                    watched.clans == play.w.clans && watched.units == play.w.units,
                    "the turn watched is the turn played"
                );
                assert!(
                    watched.civs == play.w.civs && watched.tiles == play.w.tiles,
                    "the turn watched is the turn played"
                );
            } else if play.act(&a).is_ok() {
                flows::orders(&before, &play.w, &mut seen);
            }
        });
    }
    // The pre-game has its own turns: some of one map's, from its first.
    let mut young = World::new(Config { seed: 5, ..Config::default() });
    for turn in 0..60 {
        if turn % 6 == 0 {
            flows::watch(&mut young.clone(), |name, a, b| flows::step(name, a, b, &mut seen));
        }
        young.act(Action::EndTurn).unwrap();
    }
    let names = [
        "a clan grows",
        "a clan starves",
        "a clan dies",
        "a clan divides",
        "a clan merges",
        "a home is crowded",
        "people move at a festival",
        "fields sown",
        "a source dug",
        "salt keeps a clan's food",
        "salt keeps a store",
        "a store over its cap",
        "a gift given",
        "a store posted",
        "a levy paid",
        "an army trades",
        "a stall left behind",
        "food foraged or pillaged",
        "a unit goes hungry",
        "warriors starve",
        "people fall in a fight",
        "an army surrenders",
        "a capital falls",
        "people raised",
        "people sent home",
        "units' food balances exactly",
    ];
    seen.report("food and people", &met(&names));
}

/// A store like any a game may hold: some of its goods, small and large.
fn store(rng: &mut Rng) -> Basket {
    std::array::from_fn(|_| match rng.below(4) {
        0 => 0.0,
        1 => rng.unit() * 1e-3,
        2 => rng.unit(),
        _ => rng.unit() * 100.0,
    })
}

#[test]
fn no_store_goes_negative() {
    // The store that went under zero before salt's use was bound.
    let mut thin: Basket = [0.0; N];
    (thin[GRAIN], thin[SALT]) = (100.0, 0.0035);
    let mut seen = Seen::default();
    let mut rng = Rng(7);
    for case in 0..40_000 {
        let mut was = if case == 0 { thin } else { store(&mut rng) };
        match case % 5 {
            1 => was[SALT] = total(&was) * rng.unit() / KEEPING.keeps,
            2 => was[SALT] = total(&was) * (1.0 + rng.unit()) / KEEPING.keeps,
            3 => {
                was = if rng.chance(0.5) {
                    [0.0; N]
                } else {
                    std::array::from_fn(|g| if g == SALT { was[g] } else { 0.0 })
                }
            }
            _ => {}
        }
        let back = rng.pick(&[0.0, was[SALT] * 0.37, was[SALT], f64::INFINITY]);
        let mut kept = [was, was, was];
        spoil(&mut kept[0]);
        spoil_keeping(&mut kept[1], back);
        let mut actor = Actor::new(0, 1.0);
        actor.store = was;
        upkeep(&mut actor, back, 30.0);
        kept[2] = actor.store;
        for (by, now) in ["spoil", "spoil_keeping", "upkeep"].iter().zip(kept) {
            // Nothing under zero, however little; what it kept may round up in its last place.
            let ok = (0..N).all(|g| now[g] >= 0.0 && now[g] <= was[g] * (1.0 + 1e-15));
            assert!(ok, "case {case}: {by} with {back} held back made {was:?} into {now:?}");
        }
        let food = total(&was);
        seen.add(match was[SALT] * KEEPING.keeps {
            _ if food == 0.0 => "an empty store",
            0.0 => "no salt",
            s if s < food => "salt runs out first",
            _ => "food runs out first",
        });
        if back > 0.0 {
            seen.add("salt held back");
        }
    }
    for mut play in real().chain(staged(120)) {
        flows::no_negative(&play.w, "the pick");
        play_out(&mut play, 6, |play, a| {
            if matches!(a, Action::EndTurn) && play.w.phase != Phase::Choose {
                flows::watch(&mut play.w.clone(), |name, _, b| flows::no_negative(b, name));
                seen.add("turns watched");
            }
            let _ = play.act(&a);
            flows::no_negative(&play.w, &format!("{a:?}"));
        });
    }
    let names = ["an empty store", "no salt", "salt runs out first", "food runs out first", "salt held back"];
    seen.report("no store goes negative", &met(&names));
}

#[test]
fn an_action_the_rules_refuse_changes_nothing_and_one_they_allow_does_what_they_say() {
    let mut seen = Seen::default();
    for mut play in real().chain(staged(160)) {
        play_out(&mut play, 10, |play, a| {
            let before = play.w.clone();
            let call = rules::call(&before, &a);
            let valid = before.validate(&a);
            let took = play.act(&a);
            assert_eq!(valid, took, "validate and act agree on {a:?}");
            match (call, &took) {
                (Call::Taken, Err(e)) => panic!("{a:?} is allowed, but was refused: {e}"),
                (Call::Refused(why), Ok(())) => panic!("{a:?} was taken, but {why}"),
                (Call::Open, _) => seen.add("left open: a raise into an army"),
                (Call::Refused(why), _) => seen.add(format!("refused: {why}")),
                _ => {}
            }
            seen.action(before.phase, &a, took.is_ok());
            if took.is_err() {
                assert!(play.w == before, "a refused {a:?} changes nothing");
                return;
            }
            let (last, rest) = play.w.log.split_last().expect("a logged action");
            assert!(*last == a && *rest == before.log[..], "{a:?} is logged once, last");
            rules::did(&before, &a, &play.w);
            flows::no_negative(&play.w, &format!("{a:?}"));
            if !matches!(a, Action::EndTurn) {
                flows::orders(&before, &play.w, &mut Seen::default());
            }
        });
    }
    // A watched game has nobody to give the orders.
    let mut watched = staged(1).next().unwrap();
    watched.act(&Action::ChooseCiv { civ: None }).unwrap();
    let civ = *watched.w.civs.keys().next().unwrap();
    let raise = Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at: None };
    for a in [Action::SetGift { food: 1.0 }, Action::SetKeep { food: None }, Action::Order { civ, order: raise }] {
        assert_eq!(rules::call(&watched.w, &a), Call::Refused("nobody leads"));
        assert!(watched.act(&a).is_err(), "{a:?} while watching");
    }
    let mut names = every_family();
    names.extend(met(&["in over, accepted", "in over, refused", "in choose, refused", "endTurn refused"]));
    seen.report("the rules hold", &names);
}
