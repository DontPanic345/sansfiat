//! The outlook: the reach line names what the led civ can order now that brings a clan or a rival's
//! land, and says so when nothing does; the capital line names its guard and the nearest rival army.
//! Built maps from `common` (bare plains): Red's capital is at `at_big(-5, 0)`, Blue's at `at_big(5, 0)`.

mod common;

use common::*;
use engine::data::*;
use engine::outlook;
use engine::Order;

/// A clan not Red's, living alone on `home`, with no leaning.
fn put_clan(w: &mut engine::World, id: u32, home: usize, people: f64, civ: Option<u32>) {
    let mut k = w.clans.values().next().unwrap().clone();
    k.id = id;
    k.civ = civ;
    k.actor.home = home;
    k.actor.territory = vec![home];
    k.actor.market = None;
    k.actor.people = people;
    k.leaning.clear();
    w.clans.insert(id, k);
}

#[test]
fn the_army_part_names_the_army_that_wins_a_clan_soonest_or_a_raise() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-5, 3);
    put_clan(&mut w, 9_000, home, 7.0, None);
    // Red's one army holds its capital, so the order is to raise one for the clan.
    let k = outlook::reach(&w, red).clan.expect("a clan in reach");
    assert_eq!((k.army, k.clan, k.home, k.rival), (None, 9_000, home, None));
    assert!(matches!(k.order, Order::Raise { n: 1, into: None, at: None, .. }), "{:?}", k.order);
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("raise a warrior to win clan 9000 at (-5, 3)"), "{line}");
    assert!(!line.contains("claim"), "{line}");
    // Off the capital, the army is free: it is sent to the home.
    let army = put_camp(&mut w, red, at_big(-5, 1));
    let k = outlook::reach(&w, red).clan.unwrap();
    assert_eq!((k.army, k.clan), (Some(army), 9_000));
    assert_eq!(k.order, Order::Move { unit: army, to: home });
    let line = outlook::reach_line(&w, red);
    assert!(line.contains(&format!("army {army} to (-5, 3): wins clan 9000, 7.0 people")), "{line}");
    // A rival's clan under the army costs one more turn, and is still the soonest at 0 + 1.
    put_clan(&mut w, 9_001, at_big(-5, 1), 4.0, Some(blue));
    let k = outlook::reach(&w, red).clan.unwrap();
    assert_eq!((k.clan, k.rival), (9_001, Some(blue)));
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("frees Blue's clan 9001, 4.0 people (one more turn makes it yours)"), "{line}");
    // A rival's army on a home takes it out of the reach.
    put_camp(&mut w, blue, at_big(-5, 1));
    assert_eq!(outlook::reach(&w, red).clan.unwrap().clan, 9_000);
    // A claim over the home brings no clan.
    let mut tiles = w.civs[&red].claim.clone();
    tiles.extend([at_big(-5, 2), home]);
    w.order(red, Order::Claim { tiles }).expect("the claim is accepted");
    assert_eq!(w.clans[&9_000].civ, None, "the clan stays unaligned");
    assert_eq!(outlook::reach(&w, red).clan.unwrap().clan, 9_000);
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

#[test]
fn the_reach_player_keeps_four_warriors_on_the_capital_and_walks_a_second_army_to_the_clan() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let home = at_big(-5, 3);
    put_clan(&mut w, 9_000, home, 7.0, None);
    w.civs.get_mut(&red).unwrap().store[1] = 200.0;
    let first = outlook::capital_army(&w, red).expect("Red's army holds its capital");
    assert!(w.units[&first].people < JUDGE.reach_guard, "the guard starts short");
    let mut sent = None;
    for turn in 0..12 {
        engine::script::Reach::orders(&mut w);
        let guard = outlook::capital_army(&w, red).expect("an army holds the capital");
        assert!(w.units[&guard].people >= JUDGE.reach_guard - 1e-9, "turn {turn}: the guard is raised to four");
        let others: Vec<u32> = w
            .units
            .values()
            .filter(|u| u.civ == red && u.kind() == engine::UnitKind::Camp && u.id != guard)
            .map(|u| u.id)
            .collect();
        if let Some(&army) = others.first() {
            sent.get_or_insert(army);
        }
        end_turn(&mut w);
        if w.clans[&9_000].civ == Some(red) {
            break;
        }
    }
    let guard = outlook::capital_army(&w, red).expect("an army holds the capital");
    assert!(w.units[&guard].people >= JUDGE.reach_guard - 1e-9, "{} warriors on the capital", w.units[&guard].people);
    let army = sent.expect("a second army was raised");
    assert_eq!(w.units[&army].home, home, "the second army stands on the clan's home");
    assert_eq!(w.clans[&9_000].civ, Some(red), "the army won the clan");
    assert!(w.events.iter().any(|e| e.kind == engine::EventKind::ClanJoined
        && e.clan == Some(9_000)
        && e.by == Some(engine::events::By::Army)));
}
