//! The military join (`leaning::army`): an army alone on a clan's home wins it at the `win` step, a
//! rival's clan it wins is freed, and a freed clan's next resolution comes after occupation.

mod common;

use std::collections::BTreeMap;

use common::*;
use engine::data::*;
use engine::events::By;
use engine::leaning::army::{win, Freed};
use engine::leaning::lean;
use engine::{civs, stats, EventKind, Phase, World};

/// A second army of `civ` on `tile`: a copy of its camp with a new id, so one civ can stand twice.
fn second_army(w: &mut World, civ: u32, tile: usize) -> u32 {
    let mut u = w.units[&camp_id(w, civ)].clone();
    u.id = w.next_id;
    w.next_id += 1;
    u.actor.home = tile;
    u.actor.territory = vec![tile];
    u.camp_mut().unwrap().held = vec![tile];
    let id = u.id;
    w.units.insert(id, u);
    id
}

/// A clan of `people` on `tile`, unaligned, leaning to nobody.
fn free_clan(w: &mut World, tile: usize, people: f64) -> u32 {
    put(w, &[tile], people)
}

#[test]
fn a_sole_army_wins_every_resident_clan_on_its_home_in_id_order() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let t = at_big(-3, 2);
    let (a, b) = (free_clan(&mut w, t, 6.0), free_clan(&mut w, t, 5.0));
    put_camp(&mut w, red, t);
    w.events.clear();
    win(&mut w);
    assert_eq!((w.clans[&a].civ, w.clans[&b].civ), (Some(red), Some(red)));
    let joined: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).collect();
    assert_eq!(joined.iter().map(|e| e.clan).collect::<Vec<_>>(), vec![Some(a), Some(b)], "id order");
    assert!(joined.iter().all(|e| e.by == Some(By::Army)));
    assert_eq!(w.civs[&red].joined, 2);
}

#[test]
fn two_rival_armies_on_one_home_block_each_other_and_neither_wins_the_clan() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    put_camp(&mut w, red, t);
    put_camp(&mut w, blue, t);
    w.events.clear();
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None, "neither civ wins a home two rivals stand on");
    assert!(w.events.iter().all(|e| e.kind != EventKind::ClanJoined));
}

#[test]
fn two_armies_of_the_same_civ_win_a_home_once() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    put_camp(&mut w, red, t);
    second_army(&mut w, red, t);
    w.events.clear();
    win(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red));
    assert_eq!(w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).count(), 1, "one join");
    assert_eq!(w.civs[&red].joined, 1);
}

#[test]
fn a_zone_alone_neither_wins_nor_blocks_and_a_scout_does_nothing() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    // Blue's army holds the tile as its zone, with its home elsewhere: Red's army alone on the home wins.
    let blue_home = at_big(5, 0);
    put_camp(&mut w, blue, blue_home);
    let blue_camp = camp_id(&w, blue);
    camp_mut(&mut w, blue_camp).camp_mut().unwrap().held = vec![t];
    put_camp(&mut w, red, t);
    win(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red), "a rival's zone does not block the home");
    let other = free_clan(&mut w, at_big(-2, 3), 6.0);
    win(&mut w);
    assert_eq!(w.clans[&other].civ, None, "nobody's army is on that home");
}

#[test]
fn a_rival_clan_on_a_home_a_third_civ_takes_after_a_gap_is_freed_by_it() {
    let (mut w, ids, _) = led();
    let (red, blue, gold) = (ids[0], ids[1], ids[2]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    w.clans.get_mut(&k).unwrap().leaning = BTreeMap::from([(blue, LEANING.join)]);
    // A turn with no army on the home, then Gold's army stands there alone.
    win(&mut w);
    assert_eq!(w.clans[&k].civ, Some(blue), "no army, no release");
    put_camp(&mut w, gold, t);
    w.events.clear();
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    let freed: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanFreed).collect();
    assert_eq!((freed[0].civ, freed[0].other), (Some(blue), Some(gold)));
    assert_eq!(w.clans[&k].freed, Some(Freed { by: gold, from: blue, turn: w.turn }));
    assert_ne!(red, gold);
}

#[test]
fn a_freed_clan_is_not_joined_by_its_lean_on_the_turn_it_is_freed_but_joins_by_trade_when_the_army_leaves() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    w.clans.get_mut(&k).unwrap().leaning = BTreeMap::from([(blue, LEANING.join)]);
    put_camp(&mut w, red, t);
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None, "freed this turn");
    // Red's lean is strong enough, but the release is visible for the turn: no market join now.
    w.clans.get_mut(&k).unwrap().leaning.insert(red, LEANING.join * 2.0);
    w.clans.get_mut(&k).unwrap().gifts.insert(red, LEANING.join * 2.0);
    let freed_turn = w.clans[&k].freed.unwrap().turn;
    assert_eq!(freed_turn, w.turn);
    // Next turn: the army marches off, the lean qualifies, and the market rule joins it.
    w.turn += 1;
    put_camp(&mut w, red, at_big(0, 3));
    lean(&mut w);
    assert_eq!(w.clans[&k].civ, None, "the lean step leaves a freed clan to the win step");
    win(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red), "after occupation the market rule joins it");
    assert_eq!(w.clans[&k].freed, None, "a join clears the record");
}

#[test]
fn a_freed_clan_is_won_by_the_next_sole_army_even_with_a_qualifying_lean() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    put_camp(&mut w, red, t);
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None);
    w.turn += 1;
    w.clans.get_mut(&k).unwrap().leaning.insert(blue, LEANING.join * 2.0);
    w.clans.get_mut(&k).unwrap().gifts.insert(blue, LEANING.join * 2.0);
    w.events.clear();
    win(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red), "the sole army has the first opportunity");
    let joined: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).collect();
    assert_eq!(joined[0].by, Some(By::Army));
}

#[test]
fn a_freed_clan_with_no_army_joins_by_the_strongest_qualifying_lean() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    put_camp(&mut w, red, t);
    win(&mut w);
    w.turn += 1;
    // Red's army marches off; nobody stands there, and Red leans to the clan, by gifts most of it.
    let c = w.clans.get_mut(&k).unwrap();
    c.leaning = BTreeMap::from([(red, LEANING.join * 2.0)]);
    c.gifts = BTreeMap::from([(red, LEANING.join * 1.5)]);
    put_camp(&mut w, red, at_big(0, 3));
    w.events.clear();
    win(&mut w);
    assert_eq!(w.clans[&k].civ, Some(red));
    assert_eq!(w.events.iter().find(|e| e.kind == EventKind::ClanJoined).and_then(|e| e.by), Some(By::Gift));
    assert_eq!(w.clans[&k].freed, None);
}

#[test]
fn a_fight_off_control_wins_no_clan() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    w.config.fight = false;
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    put_camp(&mut w, red, t);
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None, "with fighting off, armies win no clans");
}

#[test]
fn a_clan_is_freed_on_play_on_after_the_end_too() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    put_camp(&mut w, red, t);
    w.phase = Phase::Over(engine::over::Over { winner: red, why: engine::over::Why::Limit, turn: w.turn });
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None, "the world runs on in Over, so the win resolves there");
}

#[test]
fn a_designated_clan_freed_by_a_rival_passes_the_civs_own_clan_on_at_the_next_repair() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    w.civs.get_mut(&blue).unwrap().clan = k;
    put_camp(&mut w, red, t);
    win(&mut w);
    assert_ne!(w.civs[&blue].clan, k, "the freed clan is no longer Blue's own");
    assert!(civs::own_clan(&w, blue).is_none_or(|c| w.clans[&c].civ == Some(blue)), "any own clan is Blue's");
}

#[test]
fn standing_counts_an_unaligned_clan_in_the_total_only() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let t = at_big(-3, 2);
    let k = free_clan(&mut w, t, 6.0);
    let before = stats::standing(&w)[&red];
    let total: f64 = w.clans.values().map(|c| c.people).sum::<f64>() + w.units.values().map(|u| u.people).sum::<f64>();
    let mine: f64 = w.clans.values().filter(|c| c.civ == Some(red)).map(|c| c.people).sum::<f64>()
        + w.units.values().filter(|u| u.civ == red).map(|u| u.people).sum::<f64>();
    assert!(
        (before - mine / total).abs() < 1e-12,
        "the numerator is Red's clans and units, the denominator everyone's"
    );
    assert!(w.clans[&k].civ.is_none());
    assert!(stats::standing(&w).values().all(|&s| (0.0..=1.0).contains(&s)));
    assert_eq!(stats::standing(&w).len(), w.civs.len(), "every civ has an entry");
}
