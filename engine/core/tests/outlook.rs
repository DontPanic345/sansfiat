//! The outlook: the reach line names what the led civ can order now that brings a clan or a rival's
//! land, and says so when nothing does; the capital line names its guard and the nearest rival army.
//! Built maps from `common` (bare plains): Red's capital is at `at_big(-5, 0)`, Blue's at `at_big(5, 0)`.

mod common;

use common::*;
use engine::data::*;
use engine::outlook;
use engine::Order;

#[test]
fn a_claim_over_a_clan_home_is_not_in_reach_and_brings_no_clan() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    // An unaligned clan three steps south of Red's capital.
    let home = at_big(-5, 3);
    let id = 9_000;
    let mut k = w.clans.values().next().unwrap().clone();
    k.id = id;
    k.civ = None;
    k.actor.home = home;
    k.actor.territory = vec![home];
    k.actor.market = None;
    k.actor.people = 7.0;
    k.leaning.clear();
    w.clans.insert(id, k);
    let line = outlook::reach_line(&w, red);
    assert!(!line.contains("claim"), "no claim is offered: {line}");
    // Pressing a claim over its home: the clan stays unaligned.
    let mut tiles = w.civs[&red].claim.clone();
    tiles.extend([at_big(-5, 1), at_big(-5, 2), home]);
    w.order(red, Order::Claim { tiles }).expect("the claim is accepted");
    assert!(w.civs[&red].claim.contains(&home));
    assert_eq!(w.clans[&id].civ, None, "a claim brings no clan");
}

#[test]
fn the_gift_is_in_reach_when_a_clan_not_its_own_trades_at_its_market() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    assert_eq!(outlook::reach(&w, red).gift, 0);
    // A clan of Blue's trades at Red's capital market.
    let market = w.civs[&red].market;
    let k = w.clans.values_mut().find(|k| k.civ == Some(blue)).unwrap();
    k.actor.market = Some(market);
    let r = outlook::reach(&w, red);
    assert_eq!(r.gift, 1);
    assert!(outlook::reach_line(&w, red).contains("the gift reaches 1 clan at your market"));
}

#[test]
fn a_rival_tile_inside_the_ring_is_the_army_reach_and_a_capital_comes_first() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    assert_eq!(outlook::army_to(&w, red), None, "Blue's land ten steps off is past Red's ring");
    // Blue's land runs west to two steps from Red's capital.
    let claim = &mut w.civs.get_mut(&blue).unwrap().claim;
    claim.extend((-3..5).map(|q| at_big(q, 0)));
    claim.sort_unstable();
    claim.dedup();
    let a = outlook::army_to(&w, red).expect("Blue's land two steps off is in reach");
    assert_eq!((a.rival, a.capital), (blue, false));
    assert_eq!(a.tile, at_big(-3, 0), "the cheapest line: the nearest tile");
    // A rival capital in reach comes before a nearer tile.
    w.civs.get_mut(&blue).unwrap().capital = at_big(-1, 0);
    let a = outlook::army_to(&w, red).expect("in reach");
    assert_eq!((a.tile, a.capital), (at_big(-1, 0), true));
    assert!(
        outlook::reach_line(&w, red).contains("can take Blue's capital at (-1, 0)"),
        "{}",
        outlook::reach_line(&w, red)
    );
    assert_eq!(a.army, Some(camp_id(&w, red)), "the army named is Red's");
    if a.capital {
        assert_eq!(w.civs[&a.rival].capital, a.tile);
    }
    let line = outlook::reach_line(&w, red);
    assert!(line.contains(&format!("army {} can take", camp_id(&w, red))), "{line}");
    // With no army the order is to raise one.
    let mut w2 = w.clone();
    w2.units.retain(|_, u| u.civ != red || u.kind() != engine::units::UnitKind::Camp);
    let line = outlook::reach_line(&w2, red);
    assert!(line.contains("raise one and march it there"), "{line}");
}

#[test]
fn nothing_in_reach_says_so_and_names_the_nearest_of_each() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    // Red's land is an island: the sea runs round its first claim.
    let keep = w.civs[&red].claim.clone();
    for i in 0..w.tiles.len() {
        if !keep.contains(&i) && engine::land::steps(&w, w.civs[&red].capital, i) <= 4 {
            w.tiles[i].terrain = SEA;
        }
    }
    let r = outlook::reach(&w, red);
    assert!(!r.any(), "{r:?}");
    assert!(r.near_clan.is_some() && r.near_rival.is_some());
    let line = outlook::reach_line(&w, red);
    assert!(line.starts_with("nothing you can order now brings a clan or a rival's land"), "{line}");
    assert!(line.contains("the nearest clan not yours is clan"), "{line}");
    assert!(line.contains("past every store's reach"), "{line}");
}

#[test]
fn the_capital_line_names_its_guard_and_the_nearest_rival_army() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let line = outlook::capital_line(&w, red);
    assert!(line.starts_with("held by your army"), "{line}");
    assert!(line.contains("'s army of"), "{line}");
    let camp = camp_id(&w, red);
    w.units.remove(&camp);
    let line = outlook::capital_line(&w, red);
    assert!(
        line.starts_with("no army of yours on it: a rival army that ends its turn there takes it, and the game"),
        "{line}"
    );
}

/// An unaligned clan of 7 on `home`, as clan `id`.
fn unaligned(w: &mut engine::World, id: u32, home: usize) {
    let mut k = w.clans.values().next().unwrap().clone();
    k.id = id;
    k.civ = None;
    k.actor.home = home;
    k.actor.territory = vec![home];
    k.actor.market = None;
    k.actor.people = 7.0;
    k.leaning.clear();
    w.clans.insert(id, k);
}

#[test]
fn the_army_part_names_the_army_that_wins_the_nearest_clan_and_the_raise_when_none_can() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    unaligned(&mut w, 9_000, at_big(-5, 3));
    unaligned(&mut w, 9_001, at_big(-2, 3));
    // The one army holds the capital: the order is to raise a warrior for the nearest clan.
    let win = outlook::reach(&w, red).win.expect("a clan to win");
    assert_eq!((win.clan, win.army, win.rival), (9_000, None, None));
    assert_eq!(
        win.order(),
        Order::Raise { n: 1, kind: engine::units::UnitKind::Camp, fighter: Default::default(), into: None, at: None }
    );
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("raise a warrior to win clan 9000 at (-5, 3)"), "{line}");
    // A second army, off the capital: it wins the clan nearest to it, not the capital's.
    let mut u = w.units[&camp_id(&w, red)].clone();
    u.id = 9_100;
    u.actor.home = at_big(-2, 2);
    u.actor.territory = vec![at_big(-2, 2)];
    u.camp_mut().unwrap().held = vec![at_big(-2, 2)];
    w.units.insert(9_100, u);
    let win = outlook::reach(&w, red).win.unwrap();
    assert_eq!((win.clan, win.army), (9_001, Some(9_100)));
    assert_eq!(win.order(), Order::Move { unit: 9_100, to: at_big(-2, 3) });
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("army 9100 to (-2, 3): wins clan 9001, 7.0 people"), "{line}");
    // A rival's clan costs a second turn: it is named as freed, and one more turn makes it the civ's.
    w.clans.get_mut(&9_001).unwrap().civ = Some(blue);
    let win = outlook::reach(&w, red).win.unwrap();
    assert_eq!((win.clan, win.rival), (9_001, Some(blue)));
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("frees Blue's clan 9001") && line.contains("one more turn makes it yours"), "{line}");
    // A rival army standing on a home rules it out.
    put_camp(&mut w, blue, at_big(-2, 3));
    assert_ne!(outlook::reach(&w, red).win.unwrap().clan, 9_001);
}

/// The people of the largest army of `civ` on its capital.
fn garrison(w: &engine::World, civ: u32) -> f64 {
    let cap = w.civs[&civ].capital;
    w.units
        .values()
        .filter(|u| u.civ == civ && u.kind() == engine::units::UnitKind::Camp && u.home == cap)
        .map(|u| u.people)
        .fold(0.0, f64::max)
}

#[test]
fn the_reach_player_keeps_four_warriors_on_the_capital_and_walks_a_second_army_at_the_clan() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let clan = at_big(-5, 3);
    unaligned(&mut w, 9_000, clan);
    let held = camp_id(&w, red);
    w.units.get_mut(&held).unwrap().people = 2.0;
    // Its store holds grain for the packs, and its clans have people to spare.
    w.civs.get_mut(&red).unwrap().store[1] = 200.0;
    for k in w.clans.values_mut().filter(|k| k.civ == Some(red)) {
        k.actor.people = 30.0;
    }
    let armies = |w: &engine::World| {
        w.units.values().filter(|u| u.civ == red && u.kind() == engine::units::UnitKind::Camp).count()
    };
    // The first turn: the one army holds the capital with two warriors, so one is raised into it; and
    // the Reach line names a raise for the clan, which makes a second army at the capital.
    engine::script::Reach::orders(&mut w);
    let raises: Vec<&Order> = w
        .log
        .iter()
        .filter_map(|a| match a {
            engine::Action::Order { order: o @ Order::Raise { .. }, .. } => Some(o),
            _ => None,
        })
        .collect();
    assert!(raises.iter().any(|o| matches!(o, Order::Raise { into: Some(id), .. } if *id == held)), "{raises:?}");
    assert!(raises.iter().any(|o| matches!(o, Order::Raise { into: None, .. })), "{raises:?}");
    assert_eq!(armies(&w), 2, "the raise for the clan is a second army");
    // Then the garrison fills to four and stays there, and the second army walks to the clan and wins it.
    for _ in 0..6 {
        w.act(engine::Action::EndTurn).unwrap();
        engine::script::Reach::orders(&mut w);
    }
    assert!(garrison(&w, red) >= 4.0 - 1e-9, "the capital's army holds four: {}", garrison(&w, red));
    assert_eq!(w.units[&held].home, w.civs[&red].capital, "the garrison stays on the capital");
    let second = w.units.values().find(|u| u.civ == red && u.kind() == engine::units::UnitKind::Camp && u.id != held);
    assert!(
        w.log.iter().any(|a| matches!(a, engine::Action::Order { civ, order: Order::Move { unit, to } }
            if *civ == red && *to == clan && Some(*unit) == second.map(|u| u.id))),
        "the second army was sent to the clan's home"
    );
    assert!(
        w.events.iter().any(|e| e.kind == engine::EventKind::ClanJoined
            && e.clan == Some(9_000)
            && e.civ == Some(red)
            && e.by == Some(engine::events::By::Army)),
        "the second army won the clan on its home"
    );
}
