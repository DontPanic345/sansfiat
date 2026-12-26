mod common;

use common::*;
use engine::{
    allegiance, civs,
    events::By,
    inspect::{inspect, Target},
    leaning, stats, EventKind,
};

#[test]
fn armies_assess_each_resident_once_by_distinct_civ_and_current_home() {
    let (mut w, [red, blue, gold], _) = led();
    let home = at_big(0, 0);
    let away = at_big(0, 1);
    let free = put(&mut w, &[home], 6.0);
    let rival = put(&mut w, &[home], 7.0);
    let own = put(&mut w, &[home], 8.0);
    let zone = put(&mut w, &[away], 9.0);
    w.clans.get_mut(&rival).unwrap().civ = Some(blue);
    w.clans.get_mut(&own).unwrap().civ = Some(red);
    let army = put_camp(&mut w, red, home);
    let mut stack = w.units[&army].clone();
    stack.id = w.next_id;
    w.next_id += 1;
    w.units.insert(stack.id, stack);
    w.units.get_mut(&army).unwrap().camp_mut().unwrap().held.push(away);
    put_camp(&mut w, blue, home);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&free].civ, None);
    assert_eq!(w.clans[&rival].civ, Some(blue));
    put_camp(&mut w, blue, at_big(5, 0));
    let scout = engine::units::scout(&w, gold).unwrap().id;
    w.units.get_mut(&scout).unwrap().home = home;
    let before = stats::standing(&w);
    let all = w.clans.values().map(|c| c.people).sum::<f64>() + w.units.values().map(|u| u.people).sum::<f64>();
    allegiance::step(&mut w);
    assert_eq!(w.clans[&free].civ, Some(red));
    assert_eq!(w.clans[&rival].civ, None);
    assert_eq!(w.clans[&own].civ, Some(red));
    assert_eq!(w.clans[&zone].civ, None);
    assert!((stats::standing(&w)[&blue] - before[&blue] + 7.0 / all).abs() < 1e-12);
    assert_eq!(w.events.iter().filter(|e| e.clan == Some(rival) && e.kind == EventKind::ClanFreed).count(), 1);
    w.turn += 1;
    assert_eq!(inspect(&w, Target::Id(rival)).unwrap()["freedBy"], red);
    let mut gap = w.clone();
    gap.units.retain(|_, u| u.civ != red || u.camp().is_none());
    allegiance::step(&mut gap);
    assert_eq!(gap.clans[&rival].civ, None);
    gap.turn += 1;
    assert!(inspect(&gap, Target::Id(rival)).unwrap()["freedBy"].is_null());
    put_camp(&mut gap, gold, home);
    allegiance::step(&mut gap);
    assert_eq!(gap.clans[&rival].civ, Some(gold), "no claimant lock");
    allegiance::step(&mut w);
    assert_eq!(w.clans[&rival].civ, Some(red));
    assert!(w.clans[&rival].freed.is_none());
    w.clans.get_mut(&zone).unwrap().home = home;
    allegiance::step(&mut w);
    assert_eq!(w.clans[&zone].civ, Some(red));
    w.units.retain(|_, u| u.civ != red || u.camp().is_none());
    let neutral = put(&mut w, &[home], 4.0);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&neutral].civ, None, "a scout alone does nothing");
    assert_eq!(w.clans[&rival].civ, Some(red));
}

#[test]
fn release_preserves_market_credit_and_fall_has_no_marker() {
    let (mut w, [red, blue, gold], _) = led();
    let home = at_big(4, 0);
    let id = put(&mut w, &[home], 6.0);
    let other = put(&mut w, &[at_big(0, 1)], 6.0);
    hold_land(&mut w, blue, &[home]);
    let c = w.clans.get_mut(&id).unwrap();
    c.civ = Some(blue);
    let credit = engine::data::LEANING.join * 2.0;
    c.leaning.insert(blue, credit);
    c.leaning.insert(gold, credit);
    c.gifts.insert(blue, credit);
    c.drawn = 2;
    w.clans.get_mut(&other).unwrap().civ = Some(blue);
    put_camp(&mut w, red, home);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&id].drawn, 0);
    assert_eq!(w.clans[&id].leaning[&blue], credit);
    assert_eq!(w.clans[&id].gifts[&blue], credit);
    put_camp(&mut w, red, at_big(-5, 0));
    leaning::lean(&mut w);
    assert_eq!(w.clans[&id].civ, Some(blue));
    assert!(w.clans[&id].freed.is_none());
    assert!(w.events.iter().any(|e| e.clan == Some(id) && e.kind == EventKind::ClanJoined && e.by == Some(By::Gift)));
    let mut defeated = w.units[&camp_id(&w, blue)].clone();
    defeated.home = w.clans[&other].home;
    civs::fall(&mut w, blue, red);
    w.units.insert(defeated.id, defeated);
    allegiance::step(&mut w);
    assert_eq!(w.clans[&other].civ, None);
    assert!(w.clans[&other].freed.is_none());
}

#[test]
fn the_release_turn_and_its_expiry_replay_on_the_small_two_front() {
    use engine::script::Auto;
    use engine::{Action, Config, Order, Phase, World};
    let mut w =
        World::new(Config { seed: 2, radius: engine::data::size_radius("small").unwrap(), ..Config::default() });
    while w.phase != Phase::Choose {
        w.run(1);
    }
    let gold = *w.civs.keys().nth(2).unwrap();
    let blue = *w.civs.keys().nth(1).unwrap();
    w.act(Action::ChooseCiv { civ: Some(gold) }).unwrap();
    for _ in 0..9 {
        Auto::orders(&mut w);
        end_turn(&mut w);
    }
    let army = led_camp(&w);
    let clan = 482;
    assert_eq!(w.clans[&clan].civ, Some(blue));
    assert_eq!(w.clans[&clan].home, 134);
    w.act(led_order(&w, Order::Move { unit: army, to: 134 })).unwrap();
    end_turn(&mut w);
    assert_eq!(w.turn, 291);
    assert_eq!(w.clans[&clan].civ, None);
    assert_eq!(inspect(&w, Target::Id(clan)).unwrap()["freedBy"], gold);
    let saved = serde_json::to_string(&w.save()).unwrap();
    let mut replay = World::replay(&serde_json::from_str(&saved).unwrap()).unwrap();
    assert_eq!(stats::digest(&w), stats::digest(&replay));
    assert_eq!(inspect(&replay, Target::Id(clan)).unwrap()["freedBy"], gold);
    let mut hold = replay.clone();
    end_turn(&mut hold);
    assert_eq!(hold.clans[&clan].civ, Some(gold));
    assert!(inspect(&hold, Target::Id(clan)).unwrap()["freedBy"].is_null());
    let capital = replay.civs[&gold].capital;
    replay.act(led_order(&replay, Order::Move { unit: army, to: capital })).unwrap();
    end_turn(&mut replay);
    assert_eq!(replay.turn, 292);
    assert_eq!(replay.clans[&clan].civ, None);
    assert!(inspect(&replay, Target::Id(clan)).unwrap()["freedBy"].is_null());
    assert!(replay.clans[&clan].freed.is_none());
}
