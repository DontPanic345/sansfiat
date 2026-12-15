//! The outlook: the reach line names what the led civ can order now that brings a clan or a rival's
//! land, and says so when nothing does; the capital line names its guard and the nearest rival army.
//! Built maps from `common` (bare plains): Red's capital is at `at_big(-5, 0)`, Blue's at `at_big(5, 0)`.

mod common;

use common::*;
use engine::data::*;
use engine::outlook;
use engine::Order;

#[test]
fn the_pure_claim_search_names_the_fewest_new_tiles_to_a_home_and_pressing_it_aligns_nobody() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    // An unaligned clan three steps south of Red's capital: its first claim is the ring one step out.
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
    let to = outlook::claim_to(&w, red).expect("a claim reaches the clan");
    assert_eq!((to.clan, to.home), (id, home));
    assert_eq!(to.tiles.len(), 2, "two new tiles: {:?}", to.tiles);
    assert_eq!(to.tiles.last(), Some(&home), "the path ends on the home");
    let line = outlook::reach_line(&w, red);
    assert!(!line.contains("claim"), "a paint is no offer of people: {line}");
    // Pressing it: the claim the line names covers the home, and aligns nobody.
    let mut tiles = w.civs[&red].claim.clone();
    tiles.extend(&to.tiles);
    w.order(red, Order::Claim { tiles }).expect("the named claim is accepted");
    assert_eq!(w.clans[&id].civ, None, "land alone aligns nobody");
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
fn a_home_in_the_ring_is_an_army_order_and_a_freed_clan_is_a_hold_to_finish() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let home = at_big(-3, 0);
    let a = put(&mut w, &[home], 4.0);
    let b = put(&mut w, &[home], 3.0);
    w.clans.get_mut(&b).unwrap().civ = Some(blue);
    // An unaligned clan comes before a rival's at the same home; the order is the nearest army's.
    let h = outlook::home_to(&w, red).expect("a home in the ring");
    assert_eq!((h.clan, h.home, h.owner, h.clans), (a, home, None, 2));
    assert_eq!(h.army, Some(camp_id(&w, red)));
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("can march to (-3, 0)") && line.contains("wins it"), "{line}");
    assert!(!line.contains("claim"), "{line}");
    // A rival's army on the home puts it out of reach; Red's own army alone there is a finish, not an order.
    put_camp(&mut w, blue, home);
    assert_eq!(outlook::home_to(&w, red), None, "a home another civ's army holds is not offered");
    w.units.retain(|_, u| !(u.civ == blue && u.kind() == engine::units::UnitKind::Camp));
    put_camp(&mut w, red, home);
    assert_eq!(outlook::home_to(&w, red).map(|h| h.home), None);
    engine::allegiance::step(&mut w);
    w.turn += 1;
    let f = outlook::finish(&w, red);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!((f[0].clan, f[0].from), (b, Some(blue)));
    let line = outlook::reach_line(&w, red);
    assert!(line.contains(&format!("stay another end to win clan {b}, freed from Blue last turn")), "{line}");
    // Gone when the army leaves.
    put_camp(&mut w, red, home + 1);
    assert!(outlook::finish(&w, red).is_empty());
}
