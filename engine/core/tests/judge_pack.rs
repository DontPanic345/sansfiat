//! The judge's pack group (`judge_pack.rs`): what it counts in a staged world, and that a played map scores
//! the same group twice.

mod common;

use common::{at, R};
use engine::data::Fighter;
use engine::events::{By, Event, EventKind};
use engine::judge::Watch;
use engine::stage::Stage;
use engine::{units, Action, Config, Phase, World};

/// Two civs on bare plains, the first with a horsemen army of five with four animals two tiles out from its
/// capital. The world's planner is off, so nothing moves but what the test does. Returns the world, the civ
/// and the army.
fn staged() -> (World, u32, u32) {
    let mut s = Stage::flat(R);
    let ids = s.civs(&[at(-5, 0), at(5, -3)], 8.0);
    let army = s.army_of(ids[0], at(-2, 0), 5.0, Fighter::Horsemen);
    let mut w = s.into_world();
    w.config.ai = false;
    w.units.get_mut(&army).unwrap().beasts = 4.0;
    (w, ids[0], army)
}

/// Ten turns of the watch with nothing changing: one sample, and ten army-turns of horsemen.
fn ten_turns(w: &World, watch: &mut Watch) {
    for _ in 0..10 {
        watch.turn(w);
    }
}

#[test]
fn the_group_counts_a_staged_horse_army_its_animals_and_its_turns_away() {
    let (mut w, civ, army) = staged();
    assert_ne!(units::post(&w, civ), at(-2, 0), "the army stands off the post");
    let k = w.units[&army].stretch();
    let mut watch = Watch::new(&w);
    ten_turns(&w, &mut watch);
    let p = &watch.scores(&w, &[civ]).pack.civs[&civ];
    assert_eq!(p.samples, 1, "one sample, at +10");
    assert_eq!(p.animals_mean, 4.0, "the army's four animals");
    assert_eq!(p.horsemen_mean, 5.0, "the army's five horsemen");
    assert_eq!((p.horse_turns, p.horse_away), (10, 10), "ten army-turns of horsemen, all away from the post");
    let ring = units::ring(&w, civ);
    let want = ring.values().filter(|&&s| s * k < 1.0).count() as f64;
    assert_eq!(p.ring_mean, want, "the ring at the army's stretch {k:.3}");
    assert!(p.claimed_ring_mean <= p.ring_mean, "the claimed ring is inside the ring");

    // A claimed tile the horsemen take, and a clan they win on its home (the army's own tile).
    let rival = *w.civs.keys().find(|&&c| c != civ).unwrap();
    let clan = *w.clans.keys().next().unwrap();
    let home = w.units[&army].home;
    w.emit(Event::new(EventKind::ClaimTaken, home).civ(rival).other(civ).unit(army).amount(2.0));
    w.emit(Event::new(EventKind::ClanJoined, home).civ(civ).clan(clan).by(By::Army));
    // A third kind of event the group does not count: a tile lost to a rival's warrior is no horsemen's.
    w.emit(Event::new(EventKind::ClaimTaken, home).civ(civ).other(rival).unit(u32::MAX).amount(3.0));
    watch.turn(&w);
    let p = &watch.scores(&w, &[civ]).pack.civs[&civ];
    assert_eq!(p.claim_taken, 2, "the tiles the horsemen took, and not the unknown unit's");
    assert_eq!(p.clans_won, 1, "the clan they won on their home");
    assert_eq!(p.horse_turns, 11, "the eleventh turn counts too");
    assert_eq!(p.samples, 1, "no sample between +10 and +20");
}

#[test]
fn an_army_at_the_post_is_not_away_and_an_army_without_horsemen_is_no_horse() {
    let (mut w, civ, army) = staged();
    let post = units::post(&w, civ);
    w.units.get_mut(&army).unwrap().home = post;
    let mut watch = Watch::new(&w);
    ten_turns(&w, &mut watch);
    let p = &watch.scores(&w, &[civ]).pack.civs[&civ];
    assert_eq!(p.horse_turns, 10);
    assert_eq!(p.horse_away, 0, "at the post, the horsemen are not away");

    let (mut w, civ, army) = staged();
    w.units.get_mut(&army).unwrap().camp_mut().unwrap().stack[Fighter::Horsemen.index()] = 0.0;
    let mut watch = Watch::new(&w);
    ten_turns(&w, &mut watch);
    let p = &watch.scores(&w, &[civ]).pack.civs[&civ];
    assert_eq!(p.horse_turns, 0, "no horsemen, no army-turns of them");
    assert_eq!(p.horsemen_mean, 0.0);
}

#[test]
fn a_played_map_scores_the_same_pack_group_twice() {
    let run = || {
        let mut w =
            World::new(Config { seed: 2, radius: 16, army: true, gifts: true, zone: true, ..Config::default() });
        while w.phase == Phase::Pregame {
            w.run(1);
        }
        w.act(Action::ChooseCiv { civ: None }).unwrap();
        let civs: Vec<u32> = w.civs.keys().copied().collect();
        let mut watch = Watch::new(&w);
        for _ in 0..30 {
            w.run(1);
            watch.turn(&w);
        }
        watch.scores(&w, &civs).pack
    };
    let (a, b) = (run(), run());
    assert_eq!(a, b);
    assert!(a.civs.values().all(|c| c.samples == 3), "sampled at +10, +20 and +30");
    assert_eq!(a.total.samples, 3 * a.civs.len() as u32);
}
