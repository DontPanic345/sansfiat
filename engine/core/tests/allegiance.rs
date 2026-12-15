//! Who wins a clan at its home (`allegiance.rs`): a camp alone on a clan's home tile at the end of a
//! turn frees a rival's clan and wins a free one.

mod common;

use common::*;
use engine::allegiance::{self, freed_by};
use engine::data::*;
use engine::events::By;
use engine::leaning::lean;
use engine::{civs, units, Action, Config, EventKind, Phase, World};

fn civ_of(w: &World, id: u32) -> Option<u32> {
    w.clans[&id].civ
}

/// A second camp of `civ` on `tile`, beside the one it has.
fn another_camp(w: &mut World, civ: u32, tile: usize) -> u32 {
    let mut u = w.units[&camp_id(w, civ)].clone();
    u.id = w.next_id;
    w.next_id += 1;
    u.actor.home = tile;
    u.camp_mut().unwrap().held = vec![tile];
    w.units.insert(u.id, u);
    w.next_id - 1
}

/// A clan of `people` on `tile` that belongs to `civ`, or to nobody.
fn clan_of(w: &mut World, tile: usize, civ: Option<u32>) -> u32 {
    let id = put(w, &[tile], 5.0);
    w.clans.get_mut(&id).unwrap().civ = civ;
    id
}

#[test]
fn an_army_alone_on_a_free_clans_home_wins_every_clan_there_once_and_approaching_wins_none() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let home = at_big(-3, 2);
    let (a, b) = (clan_of(&mut w, home, None), clan_of(&mut w, home, None));
    let near = clan_of(&mut w, at_big(-3, 3), None);
    put_camp(&mut w, red, at_big(-3, 3));
    allegiance::step(&mut w);
    assert_eq!((civ_of(&w, a), civ_of(&w, b)), (None, None), "one tile short wins nothing");
    assert_eq!(civ_of(&w, near), Some(red), "the clan under the army is won");
    w.events.clear();
    put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!((civ_of(&w, a), civ_of(&w, b)), (Some(red), Some(red)));
    let joined: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).collect();
    assert_eq!(
        joined.iter().map(|e| (e.clan, e.civ, e.by)).collect::<Vec<_>>(),
        vec![(Some(a), Some(red), Some(By::Army)), (Some(b), Some(red), Some(By::Army))]
    );
    let name = w.civs[&red].name.clone();
    assert_eq!(joined[0].text(&w), format!("Clan {a} joins {name}: {name}'s army stands alone on its home"));
}

#[test]
fn a_stack_of_one_civ_acts_once_and_a_stack_of_two_acts_not_at_all() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, None);
    put_camp(&mut w, red, home);
    another_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), Some(red));
    assert_eq!(kinds(&w, EventKind::ClanJoined), 1, "one resolution for a stack of one civ");
    assert_eq!(w.civs[&red].joined, 1);
    // Two civs: nothing changes, either way round.
    let (m, free) = (clan_of(&mut w, at_big(-2, 3), Some(blue)), clan_of(&mut w, at_big(-2, 3), None));
    put_camp(&mut w, red, at_big(-2, 3));
    put_camp(&mut w, blue, at_big(-2, 3));
    w.events.clear();
    allegiance::step(&mut w);
    assert_eq!((civ_of(&w, m), civ_of(&w, free)), (Some(blue), None), "two armies align nobody");
    assert!(w.events.is_empty());
}

#[test]
fn a_rivals_clan_is_freed_then_won_and_each_clan_at_a_mixed_home_takes_one_step() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let (free, rival, own) =
        (clan_of(&mut w, home, None), clan_of(&mut w, home, Some(blue)), clan_of(&mut w, home, Some(red)));
    w.clans.get_mut(&rival).unwrap().leaning.insert(red, 0.3);
    w.clans.get_mut(&rival).unwrap().gifts.insert(red, 0.2);
    w.clans.get_mut(&rival).unwrap().drawn = 2;
    put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!((civ_of(&w, free), civ_of(&w, rival), civ_of(&w, own)), (Some(red), None, Some(red)));
    assert_eq!(w.clans[&rival].freed.map(|f| f.civ), Some(red));
    assert_eq!(w.clans[&rival].drawn, 0);
    assert_eq!(w.clans[&rival].leaning.get(&red), Some(&0.3), "its leaning is kept");
    assert_eq!(w.clans[&rival].gifts.get(&red), Some(&0.2), "and the gifts that bought it");
    let freed: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanFreed).collect();
    assert_eq!(freed.len(), 1);
    assert_eq!((freed[0].clan, freed[0].civ, freed[0].other), (Some(rival), Some(blue), Some(red)));
    assert_eq!(kinds(&w, EventKind::ClanJoined), 1, "no join for the freeing civ");
    assert_eq!(kinds(&w, EventKind::ClanLeft), 0);
    assert_eq!(w.civs[&red].joined, 1, "only the free clan counts as a join");
    // Still there next end: the freed clan is won.
    w.events.clear();
    w.turn += 1;
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, rival), Some(red));
    assert_eq!(w.clans[&rival].freed, None, "joining clears it");
    assert_eq!(kinds(&w, EventKind::ClanJoined), 1);
    assert_eq!(kinds(&w, EventKind::ClanFreed), 0);
}

#[test]
fn a_gap_neither_resets_nor_reserves_the_clan() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, Some(blue));
    put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), None);
    put_camp(&mut w, red, at_big(-3, 4));
    for _ in 0..3 {
        w.turn += 1;
        allegiance::step(&mut w);
    }
    assert_eq!(civ_of(&w, k), None, "it waits");
    assert_eq!(w.clans[&k].freed, None, "the marker went with the turn");
    // Blue's army can win it back first.
    put_camp(&mut w, blue, home);
    w.turn += 1;
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), Some(blue), "no claimant lock");
    // And Red returning frees it again.
    put_camp(&mut w, red, home);
    put_camp(&mut w, blue, at_big(-3, 5));
    w.turn += 1;
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), None);
    w.turn += 1;
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), Some(red));
}

#[test]
fn a_scout_a_zone_and_a_fallen_civs_army_align_nobody_and_a_moved_home_is_read_where_it_is() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, None);
    let scout = units::scout(&w, red).unwrap().id;
    w.units.get_mut(&scout).unwrap().actor.home = home;
    // A zone that covers the home but stands elsewhere.
    let camp = put_camp(&mut w, red, at_big(-3, 3));
    w.units.get_mut(&camp).unwrap().camp_mut().unwrap().held = vec![at_big(-3, 3), home];
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), None, "neither a scout nor a zone aligns");
    // A fallen civ's army cannot act.
    put_camp(&mut w, blue, home);
    w.civs.get_mut(&blue).unwrap().fallen = Some((0, red));
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), None);
    // The clan moves to where Red stands: it is read there.
    w.clans.get_mut(&k).unwrap().actor.home = at_big(-3, 3);
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), Some(red));
    assert!(!allegiance::occupiers(&w).contains_key(&home));
}

#[test]
fn a_scout_alone_on_a_rivals_clan_leaves_it_and_land_gives_no_cover() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, Some(blue));
    let claim = &mut w.civs.get_mut(&red).unwrap().claim;
    claim.push(home);
    claim.sort_unstable();
    assert_eq!(engine::claim::tile_civ(&w, home), Some(red));
    let scout = units::scout(&w, red).unwrap().id;
    w.units.get_mut(&scout).unwrap().actor.home = home;
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), Some(blue), "on Red's land with Red's scout, still Blue's");
}

#[test]
fn the_marker_names_the_freeing_civ_for_the_turn_that_ended_only_and_a_fall_sets_none() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, Some(blue));
    let far = clan_of(&mut w, at_big(4, 4), Some(blue));
    put_camp(&mut w, red, home);
    end_turn(&mut w);
    assert_eq!(freed_by(&w, k), Some(red), "at the first view after the end");
    assert_eq!(civ_of(&w, k), None);
    put_camp(&mut w, red, at_big(-3, 4));
    end_turn(&mut w);
    assert_eq!(freed_by(&w, k), None, "one more end and it is gone");
    assert_eq!(w.clans[&k].freed, None);
    // A fall frees the far clan with no marker.
    civs::fall(&mut w, blue, red);
    assert_eq!(civ_of(&w, far), None);
    assert_eq!(w.clans[&far].freed, None);
    assert_eq!(freed_by(&w, far), None);
}

#[test]
fn a_freed_clan_leans_on_at_the_ordinary_rule_and_a_join_forgets_who_freed_it() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 2);
    let k = clan_of(&mut w, home, Some(blue));
    put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), None);
    let strong = LEANING.join / (1.0 - LEANING.fade) * 1.001;
    let c = w.clans.get_mut(&k).unwrap();
    c.leaning.insert(blue, strong);
    c.gifts.insert(blue, strong);
    w.events.clear();
    lean(&mut w);
    assert_eq!(civ_of(&w, k), Some(blue), "Blue's earned leaning wins it with the army still on the home");
    assert_eq!(w.clans[&k].freed, None);
    let joined: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).collect();
    assert_eq!((joined[0].civ, joined[0].by), (Some(blue), Some(By::Gift)));
    // Then Red's army, alone, frees it again.
    allegiance::step(&mut w);
    assert_eq!(civ_of(&w, k), None);
}

#[test]
fn a_save_with_occupation_replays_to_the_same_world() {
    let mut w =
        World::new(Config { seed: 2, radius: engine::data::size_radius("small").unwrap(), ..Config::default() });
    while w.phase != Phase::Choose {
        w.run(1);
    }
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    for _ in 0..60 {
        w.act(Action::EndTurn).unwrap();
    }
    let r = World::replay(&w.save()).expect("the save replays");
    assert_eq!(engine::stats::digest(&r), engine::stats::digest(&w));
    let ids: Vec<_> = w.clans.iter().map(|(id, c)| (*id, c.civ, c.freed)).collect();
    assert_eq!(ids, r.clans.iter().map(|(id, c)| (*id, c.civ, c.freed)).collect::<Vec<_>>());
}

/// Standing as the page's sums read it: aligned clans' people and units' people over everyone's.
fn sums(w: &World, civ: u32) -> (f64, f64, f64) {
    let all = w.clans.values().map(|c| c.people).sum::<f64>() + w.units.values().map(|u| u.people).sum::<f64>();
    let mine = w.clans.values().filter(|c| c.civ == Some(civ)).map(|c| c.people).sum::<f64>()
        + w.units.values().filter(|u| u.civ == civ).map(|u| u.people).sum::<f64>();
    (mine, all, mine / all)
}

#[test]
fn on_small_2_painting_a_clans_home_and_raising_a_warrior_move_no_standing_and_no_allegiance() {
    let mut w =
        World::new(Config { seed: 2, radius: engine::data::size_radius("small").unwrap(), ..Config::default() });
    while w.phase != Phase::Choose {
        w.run(1);
    }
    let red = *w.civs.keys().next().unwrap();
    w.act(Action::ChooseCiv { civ: Some(red) }).unwrap();
    let log = |w: &World, what: &str| {
        let (n, d, s) = sums(w, red);
        let units: f64 = w.units.values().filter(|u| u.civ == red).map(|u| u.people).sum();
        println!(
            "{what}: turn {} Red {n:.9} / {d:.9} = {s:.12}; units {units:.3}; clan 429 civ {:?} on tile {:?}",
            w.turn,
            w.clans.get(&429).map(|c| c.civ),
            engine::claim::tile_civ(w, w.clans[&429].home)
        );
        assert_eq!(engine::stats::standing(w)[&red], s, "stats::standing is the page's sum: {what}");
    };
    log(&w, "pick");
    let (_, _, before) = sums(&w, red);
    assert_eq!(w.clans[&429].civ, None);
    let to = engine::outlook::claim_to(&w, red).expect("a claim in reach");
    assert_eq!((to.clan, w.clans[&429].home), (429, 307), "the claim in reach is tile 307 and clan 429");
    let mut tiles = w.civs[&red].claim.clone();
    tiles.extend(&to.tiles);
    w.act(led_order(&w, engine::Order::Claim { tiles })).unwrap();
    log(&w, "after paint");
    assert_eq!(engine::claim::tile_civ(&w, 307), Some(red));
    assert_eq!(w.clans[&429].civ, None);
    assert_eq!(sums(&w, red).2, before, "paint moves no Standing");
    w.act(led_order(
        &w,
        engine::Order::Raise { n: 1, kind: units::UnitKind::Camp, fighter: Default::default(), into: None, at: None },
    ))
    .unwrap();
    log(&w, "after raise");
    assert!((sums(&w, red).2 - before).abs() < 1e-12, "raising moves one person inside the numerator");
    end_turn(&mut w);
    log(&w, "after an empty end");
    assert_eq!(w.clans[&429].civ, None, "nothing wins it without an army or leaning");
}
