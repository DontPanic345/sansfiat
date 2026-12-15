mod common;

use common::*;
use engine::allegiance::{freed_by, step};
use engine::data::*;
use engine::events::By;
use engine::{claim, stats, units, EventKind, World};

/// Red's, Blue's and Gold's camps are at their capitals; `put` clans for the tests.
fn evts(w: &World, kind: EventKind) -> usize {
    w.events.iter().filter(|e| e.kind == kind).count()
}

fn extra_camp(w: &mut World, civ: u32, tile: usize) -> u32 {
    let mut u = w.units[&camp_id(w, civ)].clone();
    u.id = w.next_id;
    w.next_id += 1;
    let id = u.id;
    u.actor.home = tile;
    w.units.insert(id, u);
    id
}

#[test]
fn an_army_alone_wins_an_unaligned_clan_once_however_many_stand_there_and_whatever_the_land() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let cap = w.civs[&blue].capital;
    claim::set(&mut w, blue, vec![cap, home]);
    let (a, b) = (put(&mut w, &[home], 6.0), put(&mut w, &[home], 4.0));
    put_camp(&mut w, red, home);
    let second = extra_camp(&mut w, red, home);
    assert_eq!(w.units[&second].home, home);
    w.events.clear();
    step(&mut w);
    assert_eq!((w.clans[&a].civ, w.clans[&b].civ), (Some(red), Some(red)));
    assert_eq!(evts(&w, EventKind::ClanJoined), 2, "one join each");
    assert!(w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).all(|e| e.by == Some(By::Army)));
    assert_eq!(w.civs[&red].joined, 2);
    w.events.clear();
    step(&mut w);
    assert_eq!(evts(&w, EventKind::ClanJoined) + evts(&w, EventKind::ClanFreed), 0, "own clans stay");
}

#[test]
fn a_rivals_clan_is_freed_then_won_and_each_resident_follows_its_own_owner() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let (rival, free, own) = (put(&mut w, &[home], 6.0), put(&mut w, &[home], 5.0), put(&mut w, &[home], 4.0));
    w.clans.get_mut(&rival).unwrap().civ = Some(blue);
    w.clans.get_mut(&own).unwrap().civ = Some(red);
    w.clans.get_mut(&rival).unwrap().drawn = 2;
    w.clans.get_mut(&rival).unwrap().leaning.insert(blue, LEANING.join);
    put_camp(&mut w, red, home);
    w.events.clear();
    step(&mut w);
    assert_eq!((w.clans[&rival].civ, w.clans[&free].civ, w.clans[&own].civ), (None, Some(red), Some(red)));
    assert_eq!(w.clans[&rival].drawn, 0);
    assert_eq!(w.clans[&rival].leaning.get(&blue), Some(&LEANING.join), "earned leaning stays");
    assert_eq!(evts(&w, EventKind::ClanFreed), 1);
    assert_eq!(evts(&w, EventKind::ClanJoined), 1, "the freed clan is no join for Red");
    let e = w.events.iter().find(|e| e.kind == EventKind::ClanFreed).unwrap();
    assert_eq!((e.clan, e.civ, e.other, e.by), (Some(rival), Some(blue), Some(red), Some(By::Army)));
    // The marker shows the first view after the end and not the one after.
    assert_eq!(freed_by(&w, rival), None, "mid-turn");
    w.turn += 1;
    assert_eq!(freed_by(&w, rival), Some(red));
    assert_eq!(freed_by(&w, free), None);
    w.events.clear();
    step(&mut w);
    assert_eq!(w.clans[&rival].civ, Some(red), "the second end wins it");
    assert_eq!(freed_by(&w, rival), None, "joining clears the marker");
    w.turn += 1;
    assert_eq!(freed_by(&w, rival), None);
}

#[test]
fn a_gap_neither_resets_nor_reserves_and_the_marker_lasts_one_turn() {
    let (mut w, ids, _) = led();
    let (red, blue, gold) = (ids[0], ids[1], ids[2]);
    let home = at_big(-3, 2);
    let k = put(&mut w, &[home], 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    put_camp(&mut w, red, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    w.turn += 1;
    put_camp(&mut w, red, at_big(-8, 2));
    step(&mut w);
    w.turn += 1;
    assert_eq!((w.clans[&k].civ, freed_by(&w, k)), (None, None), "it stays free, with no hint");
    put_camp(&mut w, gold, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, Some(gold), "anyone may win a free clan");
}

#[test]
fn contested_homes_scouts_zones_and_departures_align_nobody() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = put(&mut w, &[home], 6.0);
    // Two civs' armies: nothing.
    put_camp(&mut w, red, home);
    put_camp(&mut w, blue, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    // A scout alone: nothing.
    put_camp(&mut w, red, at_big(-8, 2));
    put_camp(&mut w, blue, at_big(8, 2));
    let s = units::scout(&w, red).unwrap().id;
    w.units.get_mut(&s).unwrap().actor.home = home;
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    // An army whose zone covers the home but stands next door: nothing.
    let next = at_big(-2, 2);
    put_camp(&mut w, red, next);
    w.units.get_mut(&camp_id(&w, red)).unwrap().camp_mut().unwrap().held = vec![next, home];
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    // One civ remains and the scout is no veto; an army on a civ's land is no matter either.
    let cap = w.civs[&blue].capital;
    claim::set(&mut w, blue, vec![cap, home]);
    put_camp(&mut w, red, home);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red));
    // It stays after the army leaves.
    put_camp(&mut w, red, at_big(-8, 2));
    step(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red));
    assert_eq!(claim::tile_civ(&w, home), Some(blue), "the tile is Blue's still");
}

#[test]
fn a_clan_moved_is_assessed_at_its_new_home_and_a_fallen_civs_army_cannot_act() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let (old, new) = (at_big(-3, 2), at_big(-2, 4));
    let k = put(&mut w, &[old], 6.0);
    put_camp(&mut w, red, old);
    w.clans.get_mut(&k).unwrap().actor.home = new;
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None, "the army is at the old home");
    w.civs.get_mut(&blue).unwrap().fallen = Some((w.turn, red));
    put_camp(&mut w, blue, new);
    step(&mut w);
    assert_eq!(w.clans[&k].civ, None, "an out civ's army cannot act");
}

#[test]
fn raising_and_unit_people_keep_standing_and_a_freed_clan_leaves_only_its_owners_numerator() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = put(&mut w, &[home], 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    let (num, all) = stats::standing_people(&w);
    put_camp(&mut w, red, home);
    step(&mut w);
    let (num2, all2) = stats::standing_people(&w);
    assert_eq!(all, all2);
    assert_eq!(num2[&blue], num[&blue] - 6.0);
    assert_eq!(num2[&red], num[&red]);
}
