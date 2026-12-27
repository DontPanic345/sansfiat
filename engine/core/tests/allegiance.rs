//! Occupation reads the surviving armies and current homes after the unit and claim steps.
mod common;

use common::*;
use engine::allegiance;
use engine::data::*;
use engine::events::By;
use engine::inspect::{inspect, Target};
use engine::{civs, leaning, stats, EventKind, World};

#[test]
fn sole_army_civ_acts_once_on_each_resident_and_only_at_its_home() {
    let (mut w, [red, blue, gold], _) = led();
    let home = at_big(0, 0);
    let near = at_big(0, 1);
    let army = put_camp(&mut w, red, home);
    let stack = w.next_id;
    w.next_id += 1;
    let mut copy = w.units[&army].clone();
    copy.id = stack;
    w.units.insert(stack, copy);
    let a = put(&mut w, &[home], 4.0);
    let b = put(&mut w, &[home], 5.0);
    let rival = put(&mut w, &[home], 6.0);
    let own = put(&mut w, &[home], 7.0);
    let zone = put(&mut w, &[near], 8.0);
    let scout_only = put(&mut w, &[at_big(0, 2)], 9.0);
    let moving = put(&mut w, &[at_big(1, 0)], 10.0);
    w.clans.get_mut(&rival).unwrap().civ = Some(blue);
    w.clans.get_mut(&rival).unwrap().drawn = 2;
    w.clans.get_mut(&own).unwrap().civ = Some(red);
    w.clans.get_mut(&moving).unwrap().home = home;
    w.units.get_mut(&army).unwrap().camp_mut().unwrap().held = vec![home, near];
    let scout = engine::units::scout(&w, gold).unwrap().id;
    w.units.get_mut(&scout).unwrap().home = at_big(0, 2);
    let enemy = put_camp(&mut w, blue, home);
    allegiance::step(&mut w);
    assert_eq!(kinds(&w, EventKind::ClanJoined), 0);
    assert_eq!(kinds(&w, EventKind::ClanFreed), 0);
    w.units.get_mut(&enemy).unwrap().home = near;
    w.units.get_mut(&enemy).unwrap().camp_mut().unwrap().held = vec![near, home];
    w.units.get_mut(&scout).unwrap().home = home;
    // A different scout remains on the scout-only resident.
    let scout = engine::units::scout(&w, red).unwrap().id;
    w.units.get_mut(&scout).unwrap().home = at_big(0, 2);
    // The rival zone can cover the home; its army is on a different tile.
    w.clans.get_mut(&zone).unwrap().home = at_big(1, -1);
    w.units.get_mut(&army).unwrap().camp_mut().unwrap().held.push(at_big(1, -1));
    let before = stats::standing(&w);
    let total: f64 = w.clans.values().map(|c| c.people).chain(w.units.values().map(|u| u.people)).sum();
    let joined = w.civs[&red].joined;
    allegiance::step(&mut w);
    for id in [a, b, own, moving] {
        assert_eq!(w.clans[&id].civ, Some(red), "resident {id}");
    }
    for id in [rival, zone, scout_only] {
        assert_eq!(w.clans[&id].civ, None, "resident {id}");
    }
    assert_eq!(w.clans[&rival].freed.unwrap().by, red);
    assert_eq!(w.clans[&rival].drawn, 0);
    assert_eq!(w.civs[&red].joined, joined + 3);
    let after = stats::standing(&w);
    assert!((before[&blue] - after[&blue] - 6.0 / total).abs() < 1e-12);
    assert!((after[&red] - before[&red] - 19.0 / total).abs() < 1e-12);
    let events: Vec<_> = w.events.iter().map(|e| (e.clan, e.kind, e.by)).collect();
    assert_eq!(
        events,
        vec![
            (Some(a), EventKind::ClanJoined, Some(By::Army)),
            (Some(b), EventKind::ClanJoined, Some(By::Army)),
            (Some(rival), EventKind::ClanFreed, Some(By::Army)),
            (Some(moving), EventKind::ClanJoined, Some(By::Army)),
        ]
    );
    println!(
        "mixed residents {:?}; numerator deltas Red +19 Blue -6, denominator {total}, standing {before:?} -> {after:?}",
        [a, b, rival, own, zone, scout_only, moving]
    );
    // A second end alone wins it. A gap is interchangeable with staying.
    let mut gap = w.clone();
    for id in [army, stack] {
        gap.units.get_mut(&id).unwrap().home = at_big(-1, 0);
    }
    allegiance::step(&mut gap);
    assert_eq!(gap.clans[&rival].civ, None);
    for id in [army, stack] {
        gap.units.get_mut(&id).unwrap().home = home;
    }
    allegiance::step(&mut gap);
    allegiance::step(&mut w);
    for branch in [&mut w, &mut gap] {
        assert_eq!(branch.clans[&rival].civ, Some(red));
        assert_eq!(branch.clans[&rival].freed, None);
        for id in [army, stack] {
            branch.units.get_mut(&id).unwrap().home = at_big(-1, 0);
        }
        allegiance::step(branch);
        assert_eq!(branch.clans[&rival].civ, Some(red));
    }
}

#[test]
fn founder_can_be_freed_and_fall_precedes_occupation() {
    let (mut w, [red, blue, _], [_, founder, _]) = led();
    let home = at_big(0, 0);
    w.clans.get_mut(&founder).unwrap().home = home;
    let distant = put(&mut w, &[at_big(4, 2)], 6.0);
    w.clans.get_mut(&distant).unwrap().civ = Some(blue);
    let army = put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&founder].civ, None);
    assert_eq!(w.civs[&blue].clan, distant);
    // Fall releases the outlying clan without a marker. Stale armies of a fallen civ cannot act.
    let stale = w.units[&camp_id(&w, blue)].clone();
    let cap = w.civs[&blue].capital;
    let at_cap = put(&mut w, &[cap], 6.0);
    w.clans.get_mut(&at_cap).unwrap().civ = Some(blue);
    w.units.get_mut(&army).unwrap().home = cap;
    civs::fall(&mut w, blue, red);
    w.units.insert(stale.id, stale);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&distant].civ, None);
    assert_eq!(w.clans[&distant].freed, None);
    assert_eq!(w.clans[&at_cap].civ, Some(red));
    assert_eq!(w.clans[&at_cap].freed, None);
}

#[test]
fn a_released_resident_can_join_by_earned_credit_on_any_land() {
    let (mut w, [red, blue, gold], _) = led();
    let home = at_big(-4, 0);
    hold_land(&mut w, red, &[home]);
    let id = put(&mut w, &[home], 6.0);
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = Some(red);
    c.drawn = 2;
    let strong = LEANING.join / (1.0 - LEANING.fade) * 1.01;
    c.leaning.insert(blue, strong);
    c.leaning.insert(gold, strong);
    c.gifts.insert(blue, strong * 0.7);
    let army = put_camp(&mut w, blue, home);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&id].civ, None);
    assert_eq!(w.clans[&id].leaning[&blue], strong);
    assert_eq!(w.clans[&id].gifts[&blue], strong * 0.7);
    assert_eq!(inspect(&w, Target::Id(id)).unwrap()["freedBy"], blue);
    assert_eq!(inspect(&w, Target::Tile(home)).unwrap()["civ"], red);
    w.units.get_mut(&army).unwrap().home = at_big(-3, 0);
    leaning::lean(&mut w);
    assert_eq!(w.clans[&id].civ, Some(blue));
    assert_eq!(w.clans[&id].freed, None);
    assert_eq!(w.events.last().unwrap().by, Some(By::Gift));
    println!(
        "released {id}: credit {strong}, gift {}, after fade {}, tie {blue}/{gold}, gift join {blue}",
        strong * 0.7,
        strong * (1.0 - LEANING.fade)
    );
}

#[test]
fn a_real_game_replays_the_army_join_at_a_neutral_home() {
    let mut w = World::new(engine::Config { seed: 2, radius: size_radius("small").unwrap(), ..Default::default() });
    while w.phase != engine::Phase::Choose {
        w.run(1);
    }
    let red = 453;
    w.act(engine::Action::ChooseCiv { civ: Some(red) }).unwrap();
    let before = stats::standing(&w);
    w.act(led_order(
        &w,
        engine::Order::Raise { n: 1, kind: engine::UnitKind::Camp, fighter: Default::default(), into: None, at: None },
    ))
    .unwrap();
    assert_eq!(stats::standing(&w), before);
    let army = led_camp(&w);
    w.act(led_order(&w, engine::Order::Move { unit: army, to: 307 })).unwrap();
    end_turn(&mut w);
    assert_eq!(w.clans[&429].civ, None);
    end_turn(&mut w);
    assert_eq!(w.clans[&429].civ, Some(red));
    let copy = World::replay(&w.save()).unwrap();
    assert_eq!(stats::digest(&copy), stats::digest(&w));
}

#[test]
fn a_release_marker_is_visible_after_end_and_replays_for_one_turn() {
    let mut w = World::new(engine::Config { seed: 2, radius: size_radius("small").unwrap(), ..Default::default() });
    while w.phase != engine::Phase::Choose {
        w.run(1);
    }
    w.act(engine::Action::ChooseCiv { civ: Some(455) }).unwrap();
    w.act(led_order(
        &w,
        engine::Order::Raise { n: 2, kind: engine::UnitKind::Camp, fighter: Default::default(), into: None, at: None },
    ))
    .unwrap();
    let army = led_camp(&w);
    w.act(led_order(&w, engine::Order::Move { unit: army, to: 410 })).unwrap();
    for _ in 0..4 {
        end_turn(&mut w);
    }
    let id = 300;
    let freed = w.clans[&id].freed.expect("Gold releases clan 300 on the fourth end of the march");
    assert_eq!(freed.turn + 1, w.turn);
    let reading = inspect(&w, Target::Id(id)).unwrap();
    assert_eq!(reading["civ"], serde_json::Value::Null);
    assert_eq!(reading["freedBy"], freed.by);
    let save = serde_json::to_string(&w.save()).unwrap();
    let replay = World::replay(&serde_json::from_str(&save).unwrap()).unwrap();
    assert_eq!(stats::digest(&w), stats::digest(&replay));
    assert_eq!(inspect(&replay, Target::Id(id)).unwrap(), reading);
    println!("small 2 led Gold: release at post-end turn {}, clan {id}, marker {freed:?}", w.turn);
    end_turn(&mut w);
    assert!(w.clans.get(&id).is_none_or(|c| c.freed != Some(freed)));
}

fn plan(w: &mut World, civ: u32) {
    engine::units::plan(w, civ, &mut |w, civ, decision| match decision {
        engine::units::Decision::Order(order) => w.order(civ, order),
        engine::units::Decision::Gift(food) => w.set_gift(civ, food),
    });
}

#[test]
fn planner_values_residents_together_and_rechecks_the_home() {
    let (mut w, [red, blue, _], _) = led();
    let army = put_camp(&mut w, red, at_big(-4, 0));
    let neutral = at_big(-4, 1);
    let target = at_big(-2, 0);
    let free = put(&mut w, &[neutral], 4.0);
    assert_eq!(w.clans[&free].civ, None);
    let a = put(&mut w, &[target], 6.0);
    let b = put(&mut w, &[target], 6.0);
    for id in [a, b] {
        w.clans.get_mut(&id).unwrap().civ = Some(blue);
    }
    assert_ne!(civs::tile_civ(&w, target), Some(blue));
    plan(&mut w, red);
    assert_eq!(w.units[&army].dest(), Some(target));
    let moved = at_big(-2, 1);
    for id in [a, b] {
        w.clans.get_mut(&id).unwrap().home = moved;
    }
    plan(&mut w, red);
    assert_eq!(w.units[&army].dest(), Some(moved));
    engine::units::step(&mut w);
    assert_eq!(w.units[&army].home, moved);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&a].civ, None);
    assert_eq!(w.clans[&b].civ, None);
    plan(&mut w, red);
    assert_eq!(w.units[&army].dest(), None, "finish the occupation of both homes");
    engine::units::step(&mut w);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&a].civ, Some(red));
    assert_eq!(w.clans[&b].civ, Some(red));
}

#[test]
fn planner_declines_a_held_home_and_intercepts_an_announced_attack() {
    let (mut w, [red, blue, gold], _) = led();
    let army = put_camp(&mut w, red, at_big(-4, 0));
    let target = at_big(-1, 0);
    let rival = put(&mut w, &[target], 20.0);
    w.clans.get_mut(&rival).unwrap().civ = Some(blue);
    put_camp(&mut w, blue, target);
    let free = at_big(-4, 1);
    put(&mut w, &[free], 4.0);
    plan(&mut w, red);
    assert_eq!(w.units[&army].dest(), Some(free), "an equal opposing stack blocks the richer home");

    let threatened = at_big(-2, 0);
    let own = put(&mut w, &[threatened], 7.0);
    w.clans.get_mut(&own).unwrap().civ = Some(red);
    let attacker = put_camp(&mut w, gold, at_big(-2, -2));
    w.order(gold, engine::Order::Move { unit: attacker, to: threatened }).unwrap();
    plan(&mut w, red);
    assert_eq!(w.units[&army].dest(), Some(threatened), "a home under an imminent attack comes first");
    engine::units::step(&mut w);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&own].civ, Some(red));
    assert_eq!(w.units[&army].home, threatened);
}
