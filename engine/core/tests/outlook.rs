//! The outlook: the reach line names what the led civ can order now that brings a clan or a rival's
//! land, and says so when nothing does; the capital line names its guard and the nearest rival army.
//! Built maps from `common` (bare plains): Red's capital is at `at_big(-5, 0)`, Blue's at `at_big(5, 0)`.

mod common;

use common::*;
use engine::data::*;
use engine::outlook;
use engine::Order;

#[test]
fn the_army_reach_keeps_the_capital_guard_and_accounts_for_the_freeing_turn() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let cap = w.civs[&red].capital;
    let guard = put_camp(&mut w, red, cap);
    let start = at_big(-5, 1);
    let rival = at_big(-5, 2);
    let unaligned = at_big(-5, 3);
    for (id, home, civ) in [(9_000, rival, Some(blue)), (9_001, unaligned, None)] {
        let mut k = engine::clans::new_clan(id, home, 7.0);
        k.civ = civ;
        w.clans.insert(id, k);
    }
    let raise = outlook::reach(&w, red).army_clan.unwrap();
    assert_eq!((raise.army, raise.clan, raise.rival), (None, 9_000, Some(blue)));
    assert!(matches!(raise.order, Order::Raise { n: 1, into: None, at: None, .. }));
    assert!(raise.line(&w).contains("raise a warrior to win clan 9000 at (-5, 2)"));

    let mut army = w.units[&guard].clone();
    army.id = w.next_id;
    let id = army.id;
    w.units.insert(id, army);
    assert_eq!(outlook::capital_guard(&w, red).unwrap().id, guard, "equal armies leave the lower id on guard");
    assert_eq!(outlook::reach(&w, red).army_clan.unwrap().army, Some(id), "the second army can leave the capital");

    w.units.get_mut(&id).unwrap().actor.home = start;
    let target = outlook::reach(&w, red).army_clan.unwrap();
    assert_eq!(
        (target.army, target.clan, target.rival),
        (Some(id), 9_000, Some(blue)),
        "equal win times use the lower home"
    );
    assert_eq!(target.order, Order::Move { unit: id, to: rival });
    assert!(target.line(&w).contains("frees Blue's clan 9000 (one more turn makes it yours)"));
    w.order(red, target.order).expect("the named move is accepted");

    let blocker = put_camp(&mut w, blue, rival);
    let target = outlook::reach(&w, red).army_clan.unwrap();
    assert_eq!((target.clan, target.home, target.people), (9_001, unaligned, 7.0));
    assert!(target.line(&w).contains("wins clan 9001, 7.0 people"));
    w.units.remove(&blocker);
    w.tiles[rival].terrain = SEA;
    assert_eq!(outlook::reach(&w, red).army_clan.unwrap().clan, 9_001, "unreachable homes are passed over");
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
fn nothing_in_reach_says_so_and_names_the_nearest_rival_land() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    // Red's land is an island: the sea runs round its first claim.
    let keep = w.civs[&red].claim.clone();
    for i in 0..w.tiles.len() {
        if !keep.contains(&i) && engine::land::steps(&w, w.civs[&red].capital, i) <= 4 {
            w.tiles[i].terrain = SEA;
        }
    }
    for k in w.clans.values_mut() {
        k.civ = Some(red);
    }
    let r = outlook::reach(&w, red);
    assert!(!r.any(), "{r:?}");
    assert!(r.near_rival.is_some());
    let line = outlook::reach_line(&w, red);
    assert!(line.starts_with("nothing you can order now brings a clan or a rival's land"), "{line}");
    assert!(line.contains("no clan is left that is not yours"), "{line}");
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
