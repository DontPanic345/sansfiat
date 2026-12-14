//! The outlook: the reach line names what the led civ can order now that brings a clan or a rival's
//! land, and says so when nothing does; the capital line names its guard and the nearest rival army.
//! Built maps from `common` (bare plains): Red's capital is at `at_big(-5, 0)`, Blue's at `at_big(5, 0)`.

mod common;

use common::*;
use engine::data::*;
use engine::outlook;
use engine::Order;

#[test]
fn a_claim_over_a_clan_home_brings_no_clan_and_an_army_is_how_it_is_won() {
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
    assert!(!line.contains("brings clan"), "{line}");
    // Red's one army holds the capital, so the way to the clan is a warrior raised.
    let k = outlook::reach(&w, red).clan.expect("a clan is named");
    assert_eq!((k.clan, k.army, k.rival, k.order.as_str()), (id, None, None, r#"{"type":"raise","n":1}"#));
    assert!(line.contains(&format!("raise a warrior to win clan {id} at (-5, 3)")), "{line}");
    // Pressing the claim over its home brings nothing.
    let mut tiles = w.civs[&red].claim.clone();
    tiles.extend([at_big(-5, 2), home]);
    w.order(red, Order::Claim { tiles }).expect("the claim is accepted");
    assert_eq!(engine::claim::tile_civ(&w, home), Some(red));
    assert_eq!(w.clans[&id].civ, None, "the clan is nobody's");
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

/// A clan on `home` of `civ`, 7 people, with a fresh id.
fn clan_on(w: &mut engine::World, home: usize, civ: Option<u32>, id: u32) {
    let mut k = w.clans.values().next().unwrap().clone();
    k.id = id;
    k.civ = civ;
    k.actor.home = home;
    k.actor.territory = vec![home];
    k.actor.market = None;
    k.actor.people = 7.0;
    k.leaning.clear();
    w.clans.insert(id, k);
}

#[test]
fn an_army_off_the_capital_is_sent_to_the_clan_it_wins_soonest() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    w.clans.retain(|_, k| k.civ.is_none() || k.civ == Some(red));
    let army = put_camp(&mut w, red, at_big(-4, 0));
    // An unaligned clan three steps off and a Blue clan three steps off: the second costs a turn more.
    clan_on(&mut w, at_big(-1, 0), None, 9_000);
    clan_on(&mut w, at_big(-4, 3), Some(blue), 9_001);
    let k = outlook::reach(&w, red).clan.expect("a clan is named");
    assert_eq!((k.clan, k.army, k.rival), (9_000, Some(army), None), "three steps beats three and a second turn");
    assert_eq!(k.order, format!(r#"{{"type":"move","unit":{army},"to":{}}}"#, at_big(-1, 0)));
    assert!(
        outlook::reach_line(&w, red).contains(&format!("army {army} to (-1, 0): wins clan 9000")),
        "{}",
        outlook::reach_line(&w, red)
    );
    // Only the rival's clan is left: the line says one more turn makes it Red's.
    w.clans.remove(&9_000);
    let k = outlook::reach(&w, red).clan.expect("a clan is named");
    assert_eq!((k.clan, k.rival), (9_001, Some(blue)));
    let line = outlook::reach_line(&w, red);
    assert!(line.contains("frees Blue's clan 9001") && line.contains("one more turn makes it yours"), "{line}");
    // A rival army standing on its home takes it out of reach.
    put_camp(&mut w, blue, at_big(-4, 3));
    let k = outlook::reach(&w, red).clan;
    assert!(k.as_ref().is_none_or(|k| k.clan != 9_001), "{k:?}");
}
