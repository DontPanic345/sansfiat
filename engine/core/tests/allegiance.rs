mod common;

use common::*;
use engine::allegiance::{freed, step};
use engine::events::By;
use engine::leaning::lean;
use engine::{civs, stats, EventKind, World};

/// Three armed civs on the big world; the clan ids of `n` residents at `home`, 4 people each.
fn scene(n: usize) -> (World, [u32; 3], usize, Vec<u32>) {
    let (mut w, ids, _) = led();
    armed_all(&mut w);
    let home = at_big(-3, 3);
    let clans = (0..n).map(|_| put(&mut w, &[home], 4.0)).collect();
    w.events.clear();
    (w, ids, home, clans)
}

fn kinds_of(w: &World, kind: EventKind) -> Vec<&engine::Event> {
    w.events.iter().filter(|e| e.kind == kind).collect()
}

#[test]
fn an_army_alone_on_unaligned_homes_wins_every_resident_once() {
    let (mut w, [red, ..], home, clans) = scene(2);
    put_camp(&mut w, red, home);
    let joined = w.civs[&red].joined;
    step(&mut w);
    for &k in &clans {
        assert_eq!(w.clans[&k].civ, Some(red));
    }
    let ev = kinds_of(&w, EventKind::ClanJoined);
    assert_eq!(ev.len(), 2);
    assert!(ev.iter().all(|e| e.by == Some(By::Army) && e.civ == Some(red) && e.unit.is_some()));
    assert_eq!(w.civs[&red].joined, joined + 2);
    step(&mut w);
    assert_eq!(kinds_of(&w, EventKind::ClanJoined).len(), 2, "own residents stay with no new event");
}

#[test]
fn passing_by_or_waiting_one_tile_short_wins_nothing() {
    let (mut w, [red, ..], home, clans) = scene(1);
    let near = home + 1;
    put_camp(&mut w, red, near);
    step(&mut w);
    assert_eq!(w.clans[&clans[0]].civ, None);
    assert!(w.events.is_empty());
}

#[test]
fn a_rivals_clan_is_freed_first_and_won_the_next_turn() {
    let (mut w, [red, blue, _], home, clans) = scene(1);
    let k = clans[0];
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    w.clans.get_mut(&k).unwrap().drawn = 2;
    w.clans.get_mut(&k).unwrap().leaning.insert(red, 0.3);
    put_camp(&mut w, red, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None, "freed, not transferred");
    assert_eq!(w.clans[&k].drawn, 0);
    assert_eq!(w.clans[&k].leaning.get(&red), Some(&0.3), "earned leaning kept");
    let f = kinds_of(&w, EventKind::ClanFreed);
    assert_eq!((f.len(), f[0].civ, f[0].other, f[0].clan), (1, Some(blue), Some(red), Some(k)));
    assert!(kinds_of(&w, EventKind::ClanJoined).is_empty(), "no join for the freer");
    // The first visible view after the turn ends, and one more end.
    w.turn += 1;
    assert_eq!(freed(&w, k).map(|f| f.by), Some(red));
    step(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red), "won on the second turn");
    assert!(w.clans[&k].freed.is_none());
    w.turn += 1;
    assert_eq!(freed(&w, k), None);
}

#[test]
fn a_gap_neither_resets_nor_reserves_a_freed_clan() {
    let (mut w, [red, blue, green], home, clans) = scene(1);
    let k = clans[0];
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    let a = put_camp(&mut w, red, home);
    step(&mut w);
    w.turn += 1;
    put_camp(&mut w, red, home + 1);
    step(&mut w);
    w.turn += 1;
    assert_eq!(w.clans[&k].civ, None);
    assert_eq!(freed(&w, k), None, "the marker lasts one completed turn");
    put_camp(&mut w, green, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, Some(green), "another civ can win it");
    let _ = a;
}

#[test]
fn two_civs_scouts_and_zones_act_on_nobody() {
    let (mut w, [red, blue, _], home, clans) = scene(1);
    let k = clans[0];
    put_camp(&mut w, red, home);
    put_camp(&mut w, blue, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None, "both armies: nothing");
    // A zone over the home from an army beside it, and a scout on it.
    put_camp(&mut w, blue, home + 1);
    w.units.get_mut(&camp_id(&w, red)).unwrap().camp_mut().unwrap().held = vec![home, home + 2];
    w.units.get_mut(&camp_id(&w, red)).unwrap().actor.home = home + 2;
    let s = led_scout(&w);
    w.units.get_mut(&s).unwrap().actor.home = home;
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None, "a zone or a scout aligns nobody");
    assert!(w.events.is_empty());
}

#[test]
fn a_fallen_civs_army_cannot_act_and_a_fall_leaves_no_marker() {
    let (mut w, [red, blue, _], home, clans) = scene(1);
    let k = clans[0];
    put_camp(&mut w, red, home);
    w.civs.get_mut(&red).unwrap().fallen = Some((w.turn, blue));
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    // A civ's fall frees its clans with no marker.
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    civs::fall(&mut w, blue, red);
    assert_eq!(w.clans[&k].civ, None);
    assert!(w.clans[&k].freed.is_none());
}

#[test]
fn a_clan_that_moved_is_assessed_at_its_new_home() {
    let (mut w, [red, ..], home, clans) = scene(2);
    let (a, b) = (clans[0], clans[1]);
    let away = at_big(-3, 5);
    w.clans.get_mut(&b).unwrap().actor.home = away;
    put_camp(&mut w, red, home);
    step(&mut w);
    assert_eq!((w.clans[&a].civ, w.clans[&b].civ), (Some(red), None), "not the whole family");
}

#[test]
fn a_freed_clan_leans_as_ever_wherever_its_home_is() {
    let (mut w, [red, blue, _], home, clans) = scene(1);
    let k = clans[0];
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    put_camp(&mut w, red, home);
    step(&mut w);
    w.clans.get_mut(&k).unwrap().leaning.insert(blue, engine::data::LEANING.join * 2.0);
    lean(&mut w);
    assert_eq!(w.clans[&k].civ, Some(blue), "it leans back by the ordinary rule");
    assert!(w.clans[&k].freed.is_none());
}

#[test]
fn land_gives_no_standing_and_a_raised_warrior_moves_none() {
    let (mut w, [red, ..], _, _) = scene(0);
    let on = at_big(-4, 0);
    put(&mut w, &[on], 4.0);
    let before = stats::standing(&w);
    hold_land(&mut w, red, &[on]);
    assert_eq!(stats::standing(&w), before, "a claim over an unaligned home gains nothing");
    w.order(
        red,
        engine::Order::Raise {
            n: 1,
            kind: engine::units::UnitKind::Camp,
            fighter: Default::default(),
            into: None,
            at: None,
        },
    )
    .unwrap();
    assert!((stats::standing(&w)[&red] - before[&red]).abs() < 1e-12, "raising moves nobody");
    let (mine, all) = stats::standing_people(&w);
    let sum: f64 = w.clans.values().filter(|c| c.civ == Some(red)).map(|c| c.people).sum::<f64>()
        + w.units.values().filter(|u| u.civ == red).map(|u| u.people).sum::<f64>();
    assert!((mine[&red] - sum).abs() < 1e-12 && all > sum);
}
