mod common;

use common::*;
use engine::actors::{Actor, Carrier};
use engine::civs::{self, levy};
use engine::clans::{adjust, eat, harvest};
use engine::data::*;
use engine::land::regrow;
use engine::units::{self, Unit, UnitKind};
use engine::{Action, Config, EventKind, Order, Phase, World};

#[test]
fn founding_with_no_centre_clan_makes_the_biggest_near_clan_the_civ_and_moves_nothing() {
    let mut w = big();
    let ms = markets3(&mut w);
    let small = put(&mut w, &[at_big(-4, 1)], 5.0);
    // The biggest clan joins Red by a tile of its land, but its home is out of the festival's reach.
    let far = put(&mut w, &[at_big(-1, 0), at_big(-2, 0), at_big(-3, 0)], 20.0);
    found(&mut w, &ms);
    let red = w.civs.values().next().unwrap();
    assert_eq!(w.clans[&far].civ, Some(red.id), "the far clan joined");
    assert_eq!(red.clan, small, "but the near one is the civ");
    assert_eq!(red.capital, at_big(-5, 0), "the capital stays on the site");
    assert_eq!(w.markets[&red.market].tile, at_big(-5, 0), "the market does not move");
    // A civ starts with its scout and nothing else (`founding.md`, The start): no army.
    assert_eq!(red.army.raised, 0);
    assert!(units::camp(&w, red.id).is_none());
    // The scout's people come from the clans, biggest first, and its pack from the store.
    let scout = units::scout(&w, red.id).unwrap();
    assert_eq!(scout.people, f64::from(SCOUT.people));
    assert_eq!(w.clans[&small].people + w.clans[&far].people, 25.0 - f64::from(SCOUT.people));
    // The store holds the endowment less the scout's pack; the rest of it stays there.
    assert!((total(&red.store) - (total(&CIV.endowment) - pack_total(scout.people))).abs() < 1e-9);
    assert!((total(&red.store) + total(&scout.store) - total(&CIV.endowment)).abs() < 1e-9);
    assert_eq!(w.units.values().filter(|u| u.kind() == UnitKind::Camp).count(), 0);
}

#[test]
fn an_army_acts_on_every_clan_at_its_home_in_id_order_and_leaves_the_rest_of_its_zone_alone() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let (home, zone) = (at_big(-3, 0), at_big(-2, 0));
    let unit = put_camp(&mut w, red, home);
    w.units.get_mut(&unit).unwrap().territory.push(zone);
    let first = put(&mut w, &[home], 6.0);
    let second = put(&mut w, &[home], 6.0);
    w.clans.get_mut(&second).unwrap().civ = Some(blue);
    let away = put(&mut w, &[zone], 6.0);
    let win = engine::world::TURN.iter().find(|s| s.name == "win").unwrap().run;
    w.events.clear();

    win(&mut w);
    assert_eq!(w.clans[&first].civ, Some(red));
    assert_eq!((w.clans[&second].civ, w.clans[&second].freed), (None, Some(red)));
    assert_eq!(w.clans[&away].civ, None);
    assert_eq!(w.events.iter().map(|e| e.clan.unwrap()).collect::<Vec<_>>(), vec![first, second]);
    assert_eq!(w.events[0].by, Some(engine::events::By::Army));

    win(&mut w);
    assert_eq!((w.clans[&second].civ, w.clans[&second].freed), (Some(red), None));
    assert_eq!(w.clans[&away].civ, None);
    assert_eq!(w.events.len(), 3, "the clan already aligned produces no new event");
}

fn pack_total(people: f64) -> f64 {
    people * Actor::carry(Carrier::Warrior).pack * UNIT.food
}

#[test]
fn the_civs_clan_stays_on_the_capital_through_adjusting_and_dividing() {
    let (mut w, ids, clans) = three();
    let (red, a) = (ids[0], clans[0]);
    let cap = w.civs[&red].capital;
    assert_eq!(w.civs[&red].clan, a);
    // Its land stretches one way, so a clan would recentre; the civ's stays put.
    {
        let c = w.clans.get_mut(&a).unwrap();
        c.territory = vec![cap, at_big(-4, 0), at_big(-3, 0)];
        c.territory.sort_unstable();
    }
    for t in w.clans[&a].territory.clone() {
        w.tiles[t].claim = Some(a);
    }
    adjust(&mut w);
    assert_eq!(w.clans[&a].home, cap, "pinned to the capital");
    // Dividing: the half holding the capital stays the civ's clan.
    {
        let c = w.clans.get_mut(&a).unwrap();
        c.people = CLAN.split_at + 1.0;
        c.basket = [30.0; N];
    }
    let before = w.clans.len();
    eat(&mut w);
    assert_eq!(w.clans.len(), before + 1, "the clan divided");
    assert_eq!(w.civs[&red].clan, a);
    assert_eq!(w.clans[&a].home, cap);
    let daughter = w.clans.values().find(|c| c.id != a && c.civ == Some(red)).unwrap();
    let (daughter, daughter_home) = (daughter.id, daughter.home);
    assert_ne!(daughter_home, cap);
    // If the civ's clan is gone, the civ's biggest takes its place; the capital stays.
    w.clans.remove(&a);
    civs::upkeep(&mut w);
    assert_eq!(w.civs[&red].clan, daughter);
    assert_eq!(w.civs[&red].capital, cap);
}

/// A harvest a bit over a clan of 4's need, so it grows by less than the most.
const HARVEST: [f64; N] = [1.03, 1.03, 1.03, 1.03, 0.0, 0.0, 0.0];

/// Gives clan `id` a harvest and a basket of it, its people unchanged.
fn harvested(w: &mut World, id: u32, market: Option<u32>, civ: Option<u32>) {
    let c = w.clans.get_mut(&id).unwrap();
    c.harvest = HARVEST;
    c.basket = c.harvest;
    c.market = market;
    c.civ = civ;
}

#[test]
fn the_levy_comes_only_from_clans_walking_to_the_capital_out_of_their_basket_before_growth() {
    let (mut w, ids, clans) = three();
    let (red, a) = (ids[0], clans[0]);
    let mid = w.civs[&red].market;
    let walker = put(&mut w, &[at_big(-4, 1)], 4.0);
    let stayer = put(&mut w, &[at_big(-6, 1)], 4.0);
    // Far from Red's land, so it is a stranger to the civ whatever the claims are.
    let stranger = put(&mut w, &[at_big(-9, -3)], 4.0);
    let twin = put(&mut w, &[at_big(-7, -1)], 4.0);
    harvested(&mut w, walker, Some(mid), Some(red));
    harvested(&mut w, stayer, None, Some(red));
    harvested(&mut w, stranger, Some(mid), None);
    harvested(&mut w, twin, None, None);
    w.clans.get_mut(&a).unwrap().harvest = [0.0; N];
    w.civs.get_mut(&red).unwrap().store = [0.0; N];
    let s = total(&w.clans[&walker].basket);
    assert!(CIV.levy * s < CIV.store_cap);
    levy(&mut w, mid);
    let paid = total(&w.civs[&red].store);
    assert!((paid - CIV.levy * s).abs() < 1e-9, "{paid} vs {}", CIV.levy * s);
    assert!((total(&w.clans[&walker].harvest) - (total(&HARVEST) - paid)).abs() < 1e-9);
    for id in [stayer, stranger, twin] {
        assert_eq!(w.clans[&id].harvest, HARVEST, "clan {id} paid nothing");
    }
    // Out of the harvest, so the levied clan grows less than the same clan unlevied.
    let (before, after) = (w.clans[&twin].people, w.clans[&walker].people);
    assert_eq!(before, after);
    eat(&mut w);
    assert!(w.clans[&twin].people > before, "the unlevied clan grows");
    assert!(w.clans[&walker].people < w.clans[&twin].people, "the levied clan grows less");
}

#[test]
fn the_civs_own_clan_always_walks_to_the_capitals_market() {
    let (mut w, ids, clans) = three();
    engine::markets::go(&mut w);
    let c = &w.clans[&clans[0]];
    assert_eq!(c.market, Some(w.civs[&ids[0]].market));
    assert_eq!(c.routes.len(), 1);
    assert_eq!(c.routes[0].cost, 0.0);
}

#[test]
fn raising_drops_n_clans_by_one_each() {
    let (mut w, ids, clans) = led();
    let red = ids[0];
    let b = put(&mut w, &[at_big(-6, 1)], 6.0);
    let c = put(&mut w, &[at_big(-4, 1)], 4.0);
    let d = put(&mut w, &[at_big(-7, -1)], 1.5);
    // A unit is raised from the clans that go to its store's market.
    let market = Some(w.civs[&red].market);
    for id in [b, c, d] {
        let k = w.clans.get_mut(&id).unwrap();
        k.civ = Some(red);
        k.market = market;
    }
    let people = |w: &World, id: u32| w.clans[&id].people;
    let before = [people(&w, clans[0]), people(&w, b), people(&w, c), people(&w, d)];
    w.civs.get_mut(&red).unwrap().store = CIV.endowment;
    let (camp_before, store_before) = (units::camp(&w, red).unwrap().people, total(&w.civs[&red].store));
    let into = Some(units::camp(&w, red).unwrap().id);
    w.act(led_order(&w, Order::Raise { n: 2, kind: UnitKind::Camp, fighter: Default::default(), into, at: None }))
        .unwrap();
    // The two biggest that can give gave one each; the third gave nothing, nor the one under UNIT.min_clan.
    let able = [clans[0], b, c];
    let mut order = [0, 1, 2];
    order.sort_by(|&x, &y| before[y].total_cmp(&before[x]).then(able[x].cmp(&able[y])));
    let gave = |k: usize| people(&w, able[k]) - before[k];
    assert_eq!([gave(order[0]), gave(order[1]), gave(order[2])], [-1.0, -1.0, 0.0]);
    assert_eq!(people(&w, d), before[3]);
    let camp = units::camp(&w, red).unwrap();
    assert_eq!(camp.people, camp_before + 2.0);
    assert!(
        (total(&w.civs[&red].store) - (store_before - pack_total(2.0))).abs() < 1e-9,
        "their packs came from the store"
    );
    assert_eq!(kinds(&w, EventKind::WarriorsRaised), 1);
    assert_eq!(w.units.values().filter(|u| u.kind() == UnitKind::Camp).count(), 3, "still one camp a civ");
    // The store can't fill the packs.
    w.civs.get_mut(&red).unwrap().store = [0.0; N];
    assert!(w
        .act(led_order(
            &w,
            Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None }
        ))
        .is_err());
    assert!(w
        .act(led_order(
            &w,
            Order::Raise { n: 0, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None }
        ))
        .is_err());
}

#[test]
fn raising_with_no_camp_makes_one_at_the_capital() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    w.act(led_order(&w, Order::Disband { unit: led_camp(&w), n: None, fighter: None })).unwrap();
    assert!(units::camp(&w, red).is_none());
    fill_stores(&mut w);
    w.act(led_order(
        &w,
        Order::Raise { n: 3, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None },
    ))
    .unwrap();
    let camp = units::camp(&w, red).unwrap();
    assert_eq!(camp.tile(), w.civs[&red].capital);
    assert_eq!(camp.people, 1.0, "only one clan to give");
    assert_eq!(kinds(&w, EventKind::CampRaised), 1);
    assert_eq!(w.civs[&red].army.raised, 2);
}

#[test]
fn disbanding_returns_the_warriors_to_the_civs_clan() {
    let (mut w, ids, clans) = led();
    let red = ids[0];
    // A bigger clan of the civ is nearer the camp, but they go to the civ's own.
    let near = put(&mut w, &[at_big(-2, 0)], 9.0);
    w.clans.get_mut(&near).unwrap().civ = Some(red);
    put_camp(&mut w, red, at_big(-2, 1));
    let own = w.clans[&clans[0]].people;
    let held = total(&units::camp(&w, red).unwrap().store);
    w.act(led_order(&w, Order::Disband { unit: led_camp(&w), n: Some(2), fighter: None })).unwrap();
    assert_eq!(w.clans[&clans[0]].people, own + 2.0);
    assert_eq!(w.clans[&near].people, 9.0);
    let camp = units::camp(&w, red).unwrap();
    assert_eq!(camp.people, 1.0);
    assert!((total(&w.clans[&clans[0]].store) - held * 2.0 / 3.0).abs() < 1e-9, "their share of the pack went too");
    assert!((total(&camp.store) - held / 3.0).abs() < 1e-9);
    w.act(led_order(&w, Order::Disband { unit: led_camp(&w), n: None, fighter: None })).unwrap();
    assert!(units::camp(&w, red).is_none());
    assert_eq!(w.clans[&clans[0]].people, own + 3.0);
    assert_eq!(w.civs[&red].army.lost, 0, "disbanding is not starving");
    assert_eq!(kinds(&w, EventKind::WarriorsDisbanded), 2);
    // A scout is disbanded like an army, to the civ's own clan.
    assert_eq!(w.act(led_order(&w, Order::Disband { unit: led_scout(&w), n: None, fighter: None })), Ok(()));
    assert!(units::scout(&w, red).is_none());
    fill_stores(&mut w);
    w.act(led_order(
        &w,
        Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None },
    ))
    .unwrap();
}

#[test]
fn a_camp_at_the_capital_fills_with_no_labour() {
    let (mut w, ids, _) = three();
    let red = ids[0];
    no_scout(&mut w, red);
    let id = camp_id(&w, red);
    assert_eq!(units::line(&w, id), Some((Vec::new(), 0.0, f64::INFINITY)));
    assert!(!units::cut_off(&w, id));
    fill_stores(&mut w);
    let store = total(&w.civs[&red].store);
    camp_mut(&mut w, id).store = [0.0; N];
    units::step(&mut w);
    // Filled to the pack, at nothing, then fed.
    let want = pack_total(3.0).min(store);
    let camp = units::camp(&w, red).unwrap();
    assert!((total(&camp.store) - (want - 3.0)).abs() < 1e-9, "{}", total(&camp.store));
    assert!((total(&w.civs[&red].store) - (store - want)).abs() < 1e-9);
    assert_eq!(camp.hungry, 0);
    assert!((w.civs[&red].army.resupplied - want).abs() < 1e-9);
}

/// A flat world with a Red civ (capital at (-5, 0)) and a camp of `people` at `tile`, dest `dest`.
fn marcher(people: f64, tile: usize, dest: usize) -> (World, u32) {
    let (mut w, ids, _) = three();
    let id = put_camp(&mut w, ids[0], tile);
    let c = camp_mut(&mut w, id);
    c.people = people;
    c.camp_mut().unwrap().dest = Some(dest);
    (w, ids[0])
}

#[test]
fn a_camp_of_six_marches_as_far_in_a_turn_as_a_camp_of_two() {
    let (mut w2, red) = marcher(2.0, at_big(-4, 3), at_big(4, 3));
    let (mut w6, _) = marcher(6.0, at_big(-4, 3), at_big(4, 3));
    units::step(&mut w2);
    units::step(&mut w6);
    let (a, b) = (units::camp(&w2, red).unwrap().tile(), units::camp(&w6, red).unwrap().tile());
    assert_eq!(a, b);
    assert_eq!(steps(&w2, a, at_big(-4, 3)), 3, "three plains steps on 3.5 labour");
    // A march that isn't done leaves nothing: neither forages nor supplies.
    assert_eq!(w2.civs[&red].army.resupplied, 0.0);
    assert!((units::camp(&w6, red).unwrap().banked - 0.5 * DAY).abs() < 1e-9);
}

#[test]
fn a_far_camps_line_costs_more_and_carries_less() {
    let (mut w, ids, _) = three();
    let id = camp_id(&w, ids[0]);
    let cap = w.civs[&ids[0]].capital;
    let mut seen = Vec::new();
    for k in [1, 2, 5, 6] {
        let tile = at_big(-5 + k, 0);
        put_camp(&mut w, ids[0], tile);
        let (path, cost, carry) = units::line(&w, id).unwrap();
        assert_eq!(path.len() as i32, k);
        assert_eq!(*path.last().unwrap(), cap);
        assert!((cost - 2.0 * f64::from(k) * DAY).abs() < 1e-9);
        assert!((carry - 3.0 * UNIT.labour * Actor::carry(Carrier::Warrior).load / cost).abs() < 1e-9);
        seen.push((cost, carry, units::cut_off(&w, id)));
    }
    assert!(seen.windows(2).all(|p| p[0].0 < p[1].0 && p[0].1 > p[1].1));
    // Cut off once the line costs more than a warrior's labour carries of their food, whatever the
    // camp's size: at the tuned numbers five plains steps out is fed and six is not.
    for s in &seen {
        assert_eq!(s.2, s.0 > UNIT.labour * Actor::carry(Carrier::Warrior).load / UNIT.food, "{s:?}");
    }
    assert_eq!(seen.iter().map(|s| s.2).collect::<Vec<_>>(), [false, false, false, true]);
}

/// A corridor of land along r = 0 from Red's capital (-5, 0) to (9, 0), Blue's (5, 0) in the middle.
fn corridor() -> (World, u32, u32) {
    let mut w = big();
    for i in 0..w.tiles.len() {
        let t = &w.tiles[i];
        if !(t.r == 0 && (-5..=9).contains(&t.q)) {
            w.tiles[i].terrain = SEA;
        }
    }
    let ms = [open(&mut w, at_big(-5, 0)), open(&mut w, at_big(5, 0))];
    put(&mut w, &[at_big(-5, 0)], 14.0);
    put(&mut w, &[at_big(5, 0)], 14.0);
    found(&mut w, &ms);
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    armed_all(&mut w);
    // Blue holds the corridor from its capital to seven tiles east: the land the line can't pass.
    hold_land(&mut w, ids[1], &[at_big(3, 0), at_big(4, 0), at_big(6, 0), at_big(7, 0)]);
    // Red holds the corridor from its capital to one tile east of it.
    hold_land(&mut w, ids[0], &[at_big(-4, 0), at_big(-3, 0), at_big(-2, 0), at_big(-1, 0)]);
    (w, ids[0], ids[1])
}

#[test]
fn a_line_through_rival_land_is_refused() {
    let (mut w, red, blue) = corridor();
    let id = camp_id(&w, red);
    assert_eq!(civs::tile_civ(&w, at_big(7, 0)), Some(blue));
    // Beyond Blue's land, the only way home is through it.
    put_camp(&mut w, red, at_big(9, 0));
    assert_eq!(units::line(&w, id), None);
    assert!(units::cut_off(&w, id));
    // The camp's own tile never blocks: just over the border, it still draws.
    put_camp(&mut w, red, at_big(3, 0));
    assert_eq!(civs::tile_civ(&w, at_big(3, 0)), Some(blue));
    let (path, _, _) = units::line(&w, id).expect("a line from a tile of rival land");
    assert_eq!(path.len(), 8);
    // And on the near side it's a line.
    put_camp(&mut w, red, at_big(0, 0));
    assert!(units::line(&w, id).is_some());
    // The unit's turn records it.
    put_camp(&mut w, red, at_big(9, 0));
    units::step(&mut w);
    assert_eq!(w.civs[&red].army.cut_off, 1);
    assert_eq!(kinds(&w, EventKind::CampCutOff), 1);
    units::step(&mut w);
    assert_eq!(w.civs[&red].army.cut_off, 2);
    assert_eq!(kinds(&w, EventKind::CampCutOff), 1, "announced when it starts");
}

#[test]
fn foraging_strips_a_tile_so_a_clan_harvests_nothing_there_for_fallow_turns() {
    let (mut w, ids, _) = three();
    let red = ids[0];
    let t = at_big(-1, 4);
    w.tiles[t].cap = [0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    w.tiles[t].stock = [0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let id = put_camp(&mut w, red, t);
    {
        let c = camp_mut(&mut w, id);
        c.store = [0.0; N];
        c.camp_mut().unwrap().auto_supply = false;
    }
    let clan = put(&mut w, &[t], 6.0);
    units::step(&mut w);
    // It took what eating needed this turn and the tile is stripped.
    assert!((w.civs[&red].army.foraged - 3.0).abs() < 1e-9, "{}", w.civs[&red].army.foraged);
    assert_eq!(w.civs[&red].army.foraged_tiles, 1);
    // Only the food it took leaves: a third of the tile, which rests a third of the fallow turns.
    assert_eq!((w.tiles[t].stock, w.tiles[t].fallow), ([0.0, 7.0, 0.0, 0.0, 0.0, 0.0, 0.0], 2));
    assert_eq!(units::camp(&w, red).unwrap().hungry, 0);
    assert_eq!(kinds(&w, EventKind::CampForaged), 1);
    // (It stops foraging, or it would strip what is left of the tile as soon as it rests no more.)
    camp_mut(&mut w, id).camp_mut().unwrap().auto_forage = false;
    for turn in 1..=w.tiles[t].fallow {
        regrow(&mut w);
        harvest(&mut w);
        assert_eq!(total(&w.clans[&clan].harvest), 0.0, "turn {turn}: nothing to harvest");
        units::step(&mut w);
    }
    assert_eq!(w.tiles[t].fallow, 0);
    regrow(&mut w);
    harvest(&mut w);
    assert!(total(&w.clans[&clan].harvest) > 0.0, "and then it yields again");
}

#[test]
fn pillage_yields_more_than_forage() {
    let take = |pillage: bool| {
        let (mut w, ids, _) = led();
        let red = ids[0];
        let t = if pillage { at_big(4, 0) } else { at_big(0, 3) };
        assert_eq!(civs::tile_civ(&w, t), if pillage { Some(ids[1]) } else { None });
        w.tiles[t].cap = [0.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        w.tiles[t].unworn = w.tiles[t].cap;
        w.tiles[t].stock = [0.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        // With the fight on, the camp would take Blue's tile and it would be
        // nobody's to pillage; off, no land is taken and the tile stays Blue's.
        w.config.fight = false;
        let id = put_camp(&mut w, red, t);
        camp_mut(&mut w, id).store = [0.0; N];
        let unit = led_camp(&w);
        w.act(led_order(&w, Order::Switches { unit, forage: false, supply: false })).unwrap();
        assert!(
            w.act(led_order(&w, if pillage { Order::Forage { unit } } else { Order::Pillage { unit } })).is_err(),
            "the wrong one is refused"
        );
        w.act(led_order(&w, if pillage { Order::Pillage { unit } } else { Order::Forage { unit } })).unwrap();
        end_turn(&mut w);
        let a = &w.civs[&red].army;
        (a.foraged, a.pillaged, w.tiles[t].fallow)
    };
    let (forage, none, fallow) = take(false);
    assert!((forage - 3.5 * 3.0 * UNIT.forage * DAY).abs() < 1e-9 && none == 0.0 && fallow > 0);
    let (none, pillage, fallow) = take(true);
    assert!((pillage - 3.5 * 3.0 * UNIT.pillage * DAY).abs() < 1e-9 && none == 0.0 && fallow > 0);
    assert!(pillage > forage);
}

#[test]
fn with_the_switches_off_it_neither_forages_nor_supplies() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    no_scout(&mut w, red);
    let t = at_big(-3, 1);
    w.tiles[t].stock = [0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let id = put_camp(&mut w, red, t);
    camp_mut(&mut w, id).store = [0.0; N];
    w.act(led_order(&w, Order::Switches { unit: led_camp(&w), forage: false, supply: false })).unwrap();
    fill_stores(&mut w);
    let store = w.civs[&red].store;
    units::step(&mut w);
    assert_eq!(w.tiles[t].stock, [0.0, 10.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    assert_eq!(w.civs[&red].store, store);
    let camp = units::camp(&w, red).unwrap();
    assert_eq!((total(&camp.store), camp.hungry), (0.0, 1));
    // The one-shot resupply works with the switch off.
    w.act(led_order(&w, Order::Resupply { unit: led_camp(&w) })).unwrap();
    units::step(&mut w);
    assert!(w.civs[&red].army.resupplied > 0.0, "it brought food along the line");
    assert!(total(&w.civs[&red].store) < total(&store));
    // With the switches on, the empty pack is covered by foraging.
    camp_mut(&mut w, id).store = [0.0; N];
    w.act(led_order(&w, Order::Switches { unit: led_camp(&w), forage: true, supply: true })).unwrap();
    units::step(&mut w);
    assert!(w.civs[&red].army.foraged > 0.0);
}

#[test]
fn hunger_loses_warriors() {
    let (mut w, ids, clans) = led();
    let red = ids[0];
    let id = put_camp(&mut w, red, at_big(-5, 8));
    {
        let c = camp_mut(&mut w, id);
        c.store = [0.0; N];
        c.camp_mut().unwrap().auto_forage = false;
        c.camp_mut().unwrap().auto_supply = false;
    }
    let own = w.clans[&clans[0]].people;
    for _ in 1..UNIT.hungry_turns {
        units::step(&mut w);
    }
    assert_eq!(units::camp(&w, red).unwrap().people, 3.0, "hungry, not yet starving");
    assert_eq!(kinds(&w, EventKind::CampHungry), 1, "announced once");
    units::step(&mut w);
    assert_eq!(units::camp(&w, red).unwrap().people, 2.0, "one warrior a turn");
    assert_eq!(w.clans[&clans[0]].people, own + 1.0);
    units::step(&mut w);
    units::step(&mut w);
    assert!(units::camp(&w, red).is_none());
    let a = &w.civs[&red].army;
    assert_eq!((a.starved, a.lost, a.hungry), (3, 1, 5));
    let camp_starved = w.events.iter().filter(|e| e.kind == EventKind::WarriorsStarved && e.unit == Some(id)).count();
    assert_eq!(camp_starved, 3);
    assert_eq!(w.clans[&clans[0]].people, own + 3.0, "they went home");
    // Fed again, the count starts over.
    fill_stores(&mut w);
    w.act(led_order(
        &w,
        Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None },
    ))
    .unwrap();
}

#[test]
fn a_fed_camp_starts_its_hungry_count_again() {
    let (mut w, ids, _) = three();
    let id = camp_id(&w, ids[0]);
    {
        let c = camp_mut(&mut w, id);
        c.hungry = 2;
        c.store = [0.0; N];
    }
    fill_stores(&mut w);
    units::step(&mut w);
    assert_eq!(camp_mut(&mut w, id).hungry, 0, "at the capital the store fills the pack");
}

#[test]
fn with_the_army_off_no_camp_is_founded_and_nothing_is_levied() {
    let mut w = big();
    w.config.army = false;
    let ms = markets3(&mut w);
    let a = put(&mut w, &[at_big(-5, 0)], 8.0);
    found(&mut w, &ms);
    let red = *w.civs.keys().next().unwrap();
    // No camp, but the one civ with a clan to give has its scout.
    assert!(w.units.values().all(|u| u.kind() == UnitKind::Scout), "no camp");
    assert_eq!(w.units.len(), 1);
    // The scout's two people come from the civ's only clan, and its pack from the store.
    assert_eq!(w.clans[&a].people, 8.0 - SCOUT.people as f64);
    assert!((total(&w.civs[&red].store) - (total(&CIV.endowment) - pack_total(SCOUT.people as f64))).abs() < 1e-9);
    let mid = w.civs[&red].market;
    harvested(&mut w, a, Some(mid), Some(red));
    w.civs.get_mut(&red).unwrap().store = [0.0; N];
    levy(&mut w, mid);
    assert_eq!(w.civs[&red].store, [0.0; N]);
    assert_eq!(w.clans[&a].harvest, HARVEST);
    w.act(Action::ChooseCiv { civ: Some(red) }).unwrap();
    assert!(
        w.act(led_order(
            &w,
            Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None }
        ))
        .is_err(),
        "armies are off"
    );
    w.act(Action::ChooseCiv { civ: None }).unwrap_err();
    // The AI raises none either.
    let mut v = big();
    v.config.army = false;
    let ms = markets3(&mut v);
    put(&mut v, &[at_big(-5, 0)], 8.0);
    found(&mut v, &ms);
    v.phase = Phase::Main;
    units::ai(&mut v);
    assert!(v.units.values().all(|u| u.kind() == UnitKind::Scout), "the AI raises no camp");
}

#[test]
fn the_ai_raises_an_army_it_can_feed_and_leaves_the_players_alone() {
    let (mut w, ids, clans) = three();
    w.phase = Phase::Main;
    // The AI leads Blue and Gold; Red is the player's: its camp is left alone.
    w.player = Some(ids[0]);
    w.act(led_order(&w, Order::Disband { unit: led_camp(&w), n: None, fighter: None })).unwrap();
    w.units.remove(&camp_id(&w, ids[1]));
    w.clans.get_mut(&clans[1]).unwrap().people = 30.0;
    // A store with the pack but no levy to feed a warrior: none is raised.
    fill_stores(&mut w);
    units::ai(&mut w);
    assert!(units::camp(&w, ids[0]).is_none(), "not the player's civ");
    assert!(units::camp(&w, ids[1]).is_none(), "no levy, no army");
    // A levy that covers its mouths and one more, and a store that holds the pack: one warrior, at the capital.
    let c = w.civs.get_mut(&ids[1]).unwrap();
    c.store = [0.0, CIV.store_cap, 0.0, 0.0, 0.0, 0.0, 0.0];
    c.levied = 50.0;
    units::ai(&mut w);
    assert!(units::camp(&w, ids[0]).is_none(), "not the player's civ");
    let blue = units::camp(&w, ids[1]).expect("its army");
    assert_eq!((blue.people, blue.tile()), (1.0, w.civs[&ids[1]].capital));
    assert_eq!(w.civs[&ids[1]].army.raised, 2, "its first camp, from three(), and this one");
}

#[test]
fn a_real_map_replays_with_the_camp_under_orders() {
    let mut w = World::new(Config { seed: 2, radius: 16, army: true, gifts: true, zone: true, ..Config::default() });
    while w.phase != Phase::Choose {
        w.act(Action::EndTurn).unwrap();
    }
    // A civ starts with its scout and nothing else: no camp at the pick (`founding.md`, The start).
    assert_eq!(w.units.values().filter(|u| u.kind() == UnitKind::Camp).count(), 0, "no camp at the pick");
    let me = *w.civs.keys().next().unwrap();
    w.act(Action::ChooseCiv { civ: Some(me) }).unwrap();
    let pick = w.turn;
    for _ in 0..120 {
        let n = w.turn - pick;
        if n == 0 {
            // The store at the pick (the endowment less the scout's pack) fills one warrior's pack, not three.
            let _ = w.act(led_order(
                &w,
                Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None },
            ));
        }
        let camp = units::camp(&w, me).map(|u| u.id);
        if n > 0 && n.is_multiple_of(20) {
            let _ = w.act(led_order(
                &w,
                Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None },
            ));
        }
        if let (3, Some(unit)) = (n, camp) {
            let to = w.civs.values().find(|c| c.id != me).unwrap().capital;
            let _ = w.act(led_order(&w, Order::Move { unit, to }));
        }
        if let (1, Some(unit)) = (n, camp) {
            let _ = w.act(led_order(&w, Order::Switches { unit, forage: false, supply: false }));
        }
        if let (2, Some(unit)) = (n, camp) {
            let _ = w.act(led_order(&w, Order::Switches { unit, forage: true, supply: true }));
        }
        if let (4, Some(unit)) = (n, camp) {
            let _ = w.act(led_order(&w, Order::Resupply { unit }));
        }
        if let (5, Some(unit)) = (n, camp) {
            let _ = w.act(led_order(&w, Order::Disband { unit, n: Some(1), fighter: None }));
        }
        end_turn(&mut w);
        for u in w.units.values() {
            assert!(TERRAIN[w.tiles[u.tile()].terrain].land, "camp {} is off land", u.id);
        }
        for c in w.civs.values() {
            assert!(total(&c.store) <= CIV.store_cap + 1e-9);
        }
    }
    assert!(w.log.iter().any(|a| matches!(a, Action::Order { order: Order::Move { .. }, .. })));
    assert!(w.log.iter().any(|a| matches!(a, Action::Order { order: Order::Disband { .. }, .. })));
    assert!(w.events.iter().any(|e| e.kind == EventKind::CampRaised));
    let json = serde_json::to_string(&w.save()).unwrap();
    let save: engine::Save = serde_json::from_str(&json).unwrap();
    let r = World::replay(&save).unwrap();
    assert_eq!(r, w);
    assert_eq!(r.events, w.events);
    // The orders' JSON is the page's: one `order` action naming its civ, and the order's own `type`.
    let order = |o: Order| Action::Order { civ: 1, order: o };
    assert_eq!(
        serde_json::to_string(&order(Order::Move { unit: 12, to: 5 })).unwrap(),
        r#"{"type":"order","civ":1,"order":{"type":"move","unit":12,"to":5}}"#
    );
    assert_eq!(
        serde_json::to_string(&order(Order::Raise {
            n: 2,
            kind: UnitKind::Camp,
            fighter: Default::default(),
            into: None,
            at: None,
        }))
        .unwrap(),
        r#"{"type":"order","civ":1,"order":{"type":"raise","n":2,"kind":"camp"}}"#
    );
    assert_eq!(
        serde_json::to_string(&order(Order::Disband { unit: 12, n: None, fighter: None })).unwrap(),
        r#"{"type":"order","civ":1,"order":{"type":"disband","unit":12,"n":null}}"#
    );
    assert_eq!(
        serde_json::to_string(&order(Order::Switches { unit: 12, forage: true, supply: false })).unwrap(),
        r#"{"type":"order","civ":1,"order":{"type":"switches","unit":12,"forage":true,"supply":false}}"#
    );
    assert_eq!(
        serde_json::to_string(&order(Order::Pillage { unit: 12 })).unwrap(),
        r#"{"type":"order","civ":1,"order":{"type":"pillage","unit":12}}"#
    );
    let wire = r#"{"type":"order","civ":1,"order":{"type":"move","unit":12,"to":5}}"#;
    assert_eq!(serde_json::from_str::<Action>(wire).unwrap(), order(Order::Move { unit: 12, to: 5 }));
    // An old save, with no army field, loads with the army on.
    let old = r#"{"seed":1,"radius":16}"#;
    assert!(serde_json::from_str::<Config>(old).unwrap().army);
}

#[test]
fn the_control_run_has_no_army_and_never_levies() {
    let mut w = World::new(Config { seed: 2, radius: 16, army: false, gifts: true, zone: true, ..Config::default() });
    w.run(400);
    assert!(w.phase == Phase::Main && w.turn > w.end.as_ref().unwrap().turn + 50);
    // Founding raises a scout with or without an army, and on this map it lives on (it did not on
    // main): what is checked is that no camp is raised.
    assert!(w.units.values().all(|u| u.kind() == UnitKind::Scout), "only scouts, which founding raises either way");
    for c in w.civs.values() {
        assert_eq!(c.army.raised, 0);
        assert!(total(&c.store) <= total(&CIV.endowment), "only spoiling: nothing came in");
    }
}

#[test]
fn on_a_real_map_the_ai_armies_on_their_own_land_are_fed_by_their_line() {
    let mut w = World::new(Config {
        seed: 2,
        radius: size_radius("small").unwrap(),
        army: true,
        gifts: true,
        zone: true,
        ..Config::default()
    });
    while w.phase == Phase::Pregame {
        w.run(1);
    }
    w.act(Action::ChooseCiv { civ: None }).unwrap();
    // Each civ's first army is raised here, as its own Raise would; the planner keeps or grows it.
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    for id in ids {
        armed(&mut w, id);
    }
    // The planner sends an army abroad on its pack and home when it runs low, so only an army
    // standing on its own land within its line's reach is read, each turn: its line feeds it there.
    let mut read = 0;
    for _ in 0..100 {
        w.run(1);
        for u in w.units.values().filter(|u| {
            u.camp().is_some() && civs::tile_civ(&w, u.tile()) == Some(u.civ) && !units::past_reach(&w, u.id, u.tile())
        }) {
            assert!(u.people > 0.0, "civ {}'s army has {} warriors", u.civ, u.people);
            assert!(!units::cut_off(&w, u.id), "civ {}'s army is fed by its line (turn {})", u.civ, w.turn);
            read += 1;
        }
    }
    assert!(read > 0, "an army stands on its own land");
}

fn held(w: &World, civ: u32) -> Vec<usize> {
    units::camp(w, civ).unwrap().held().to_vec()
}

#[test]
fn a_zone_must_be_connected_within_its_cap_and_clear_of_capitals() {
    let (mut w, ids, _) = led();
    put_camp(&mut w, ids[0], at_big(-4, 0));
    let zone = |w: &World, tiles: &[(i32, i32)]| {
        led_order(w, Order::Zone { unit: led_camp(w), tiles: tiles.iter().map(|&(q, r)| at_big(q, r)).collect() })
    };
    let err = |w: &World, a: Action| w.validate(&a).unwrap_err();
    assert!(err(&w, zone(&w, &[(-5, 0)])).contains("capital"));
    assert!(err(&w, zone(&w, &[(-2, 0)])).contains("connected"));
    assert!(err(&w, zone(&w, &[(-3, 0), (-2, 0), (-1, 0)])).contains("at most 3"), "three warriors, three tiles");
    w.tiles[at_big(-3, 1)].terrain = SEA;
    assert!(err(&w, zone(&w, &[(-3, 1)])).contains("land"));
    // The camp's own tile may be listed or left out.
    w.act(zone(&w, &[(-3, 0), (-2, 0)])).unwrap();
    w.act(zone(&w, &[(-4, 0), (-3, 0), (-2, 0)])).unwrap();
    assert_eq!(units::camp(&w, ids[0]).unwrap().territory, vec![at_big(-4, 0), at_big(-3, 0), at_big(-2, 0)]);
    assert_eq!(kinds(&w, EventKind::Deployed), 2);
    w.act(led_order(&w, Order::Zone { unit: led_camp(&w), tiles: Vec::new() })).unwrap();
    assert_eq!(units::camp(&w, ids[0]).unwrap().territory, vec![at_big(-4, 0)], "none undeploys");
}

#[test]
fn the_camps_tile_is_held_and_the_spread_fills_one_ring_a_turn_until_a_move_clears_it() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let home = at_big(-3, 0);
    put_camp(&mut w, red, home);
    w.act(led_order(&w, Order::Zone { unit: led_camp(&w), tiles: vec![at_big(-2, 0), at_big(-1, 0)] })).unwrap();
    assert_eq!(held(&w, red), vec![home], "only its own tile at first");
    units::step(&mut w);
    assert_eq!(held(&w, red), vec![home, at_big(-2, 0)], "one ring");
    assert_eq!(kinds(&w, EventKind::Held), 0);
    units::step(&mut w);
    assert_eq!(held(&w, red), vec![home, at_big(-2, 0), at_big(-1, 0)], "two rings");
    assert_eq!(kinds(&w, EventKind::Held), 1);
    let u = units::camp(&w, red).unwrap();
    assert_eq!(u.camp().unwrap().guard.len(), 3);
    assert!(u.camp().unwrap().guard.iter().all(|&g| g >= UNIT.guard), "{:?}", u.camp().unwrap().guard);
    assert_eq!(w.civs[&red].army.held, 1 + 2);
    units::step(&mut w);
    assert_eq!(kinds(&w, EventKind::Held), 1, "announced once");
    // Unpainting drops a tile at once.
    w.act(led_order(&w, Order::Zone { unit: led_camp(&w), tiles: vec![at_big(-2, 0)] })).unwrap();
    assert_eq!(held(&w, red), vec![home, at_big(-2, 0)]);
    // Moving undeploys.
    w.act(led_order(&w, Order::Move { unit: led_camp(&w), to: at_big(-3, 3) })).unwrap();
    let u = units::camp(&w, red).unwrap();
    assert_eq!((u.territory.clone(), u.held().to_vec()), (vec![home], vec![home]));
}

#[test]
fn guarding_costs_labour_only_when_deployed() {
    let supplied = |deploy: bool| {
        let (mut w, ids, _) = led();
        put_camp(&mut w, ids[0], at_big(-2, 0));
        let id = camp_id(&w, ids[0]);
        camp_mut(&mut w, id).store = [0.0; N];
        w.civs.get_mut(&ids[0]).unwrap().store = [0.0, 50.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        if deploy {
            w.act(led_order(&w, Order::Zone { unit: led_camp(&w), tiles: vec![at_big(-1, 0)] })).unwrap();
        }
        units::step(&mut w);
        w.civs[&ids[0]].army.resupplied
    };
    let (off, on) = (supplied(false), supplied(true));
    let (cost, need) = (2.0 * 3.0 * DAY, 3.0 * UNIT.food);
    assert!(
        (off - (3.0 * UNIT.labour * Actor::carry(Carrier::Warrior).load / cost).min(pack_total(3.0))).abs() < 1e-9,
        "{off}"
    );
    assert!(
        (on - (3.0 * (UNIT.labour - UNIT.guarding) * Actor::carry(Carrier::Warrior).load / cost)).abs() < 1e-9,
        "{on}"
    );
    assert!(on < off && on + 1e-9 >= need, "guarding leaves less, but enough to eat: {on} {off}");
}

/// A corridor of land along r = 0 from Red's capital (-5, 0) to (9, 0), and Blue's capital just off
/// it at (5, -1), so Red's camp beyond Blue's land can only come home through it.
fn corridor_off() -> (World, u32, u32) {
    let mut w = big();
    for i in 0..w.tiles.len() {
        let t = &w.tiles[i];
        if !((t.r == 0 && (-5..=9).contains(&t.q)) || (t.q, t.r) == (5, -1)) {
            w.tiles[i].terrain = SEA;
        }
    }
    let ms = [open(&mut w, at_big(-5, 0)), open(&mut w, at_big(5, -1))];
    put(&mut w, &[at_big(-5, 0)], 14.0);
    put(&mut w, &[at_big(5, -1)], 14.0);
    found(&mut w, &ms);
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    armed_all(&mut w);
    (w, ids[0], ids[1])
}

#[test]
fn a_rivals_held_tile_blocks_the_line_and_ones_own_on_rival_land_does_not() {
    let (mut w, red, blue) = corridor();
    let id = put_camp(&mut w, red, at_big(-1, 0));
    assert!(units::line(&w, id).is_some());
    put_camp(&mut w, blue, at_big(-3, 0));
    assert_eq!(civs::holder(&w, at_big(-3, 0)), Some(blue), "held land is the holder's");
    assert_eq!(civs::tile_civ(&w, at_big(-3, 0)), Some(red), "but still Red's land");
    assert_eq!(units::line(&w, id), None, "Blue's held tile on Red's own land cuts it");
    units::step(&mut w);
    assert_eq!(kinds(&w, EventKind::LineCut), 1);
    let red_cut = w.events.iter().filter(|e| e.kind == EventKind::CampCutOff && e.civ == Some(red)).count();
    assert_eq!(red_cut, 0, "cut by an army, not by land");
    let e = w.events.iter().find(|e| e.kind == EventKind::LineCut).unwrap();
    assert_eq!(e.other, Some(blue));
    assert!(e.text(&w).contains("is cut by"), "{}", e.text(&w));
    assert_eq!(w.civs[&red].army.cut_by_army, 1);
    // The line's ends never block it: Blue holding Red's capital or Red's camp's own tile.
    put_camp(&mut w, blue, at_big(-5, 0));
    assert!(units::line(&w, id).is_some(), "the capital end");
    put_camp(&mut w, blue, at_big(-1, 0));
    assert!(units::line(&w, id).is_some(), "the camp's end");

    let (mut w, red, blue) = corridor_off();
    let id = put_camp(&mut w, red, at_big(9, 0));
    let blues: Vec<usize> = (0..=9).map(|q| at_big(q, 0)).filter(|&t| civs::tile_civ(&w, t) == Some(blue)).collect();
    assert!(!blues.is_empty());
    assert_eq!(units::line(&w, id), None, "Blue's land blocks it");
    let c = camp_mut(&mut w, id);
    c.camp_mut().unwrap().held = blues.iter().copied().chain(std::iter::once(at_big(9, 0))).collect();
    c.camp_mut().unwrap().held.sort_unstable();
    assert!(units::line(&w, id).is_some(), "Red's own held tiles on Blue's land let it through");
}

#[test]
fn the_larger_guard_share_takes_a_contested_tile_and_a_tie_stays_with_the_holder() {
    let contest = |red_people: f64, blue_holds: bool| {
        let (mut w, ids, _) = three();
        let (red, blue) = (ids[0], ids[1]);
        let mid = at_big(1, 3);
        let r = put_camp(&mut w, red, at_big(0, 3));
        let b = put_camp(&mut w, blue, at_big(2, 3));
        camp_mut(&mut w, r).people = red_people;
        camp_mut(&mut w, r).actor.territory = vec![at_big(0, 3), mid];
        camp_mut(&mut w, b).actor.territory = vec![mid, at_big(2, 3)];
        if blue_holds {
            camp_mut(&mut w, b).camp_mut().unwrap().held = vec![mid, at_big(2, 3)];
        }
        units::step(&mut w);
        (held(&w, red).contains(&mid), held(&w, blue).contains(&mid), units::camp(&w, red).unwrap().territory.clone())
    };
    let (r, b, zone) = contest(6.0, true);
    assert!(r && !b, "the thicker guard takes it from the holder");
    assert!(zone.contains(&at_big(1, 3)));
    let (r, b, _) = contest(3.0, true);
    assert!(!r && b, "a tie stays with the holder");
    let (r, b, _) = contest(3.0, false);
    assert!(r && !b, "a fresh tie to the lower civ id");
    let (r, b, zone) = contest(2.0, false);
    assert!(!r && b, "the thinner guard loses it");
    assert!(zone.contains(&at_big(1, 3)), "but keeps it in its zone");
}

#[test]
fn a_deployed_camp_on_rival_land_still_pillages() {
    let (mut w, ids, _) = led();
    let red = ids[0];
    let t = at_big(4, 1);
    assert_eq!(civs::tile_civ(&w, t), Some(ids[1]));
    w.tiles[t].stock = [0.0, 50.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    let id = put_camp(&mut w, red, t);
    camp_mut(&mut w, id).store = [0.0; N];
    w.act(led_order(&w, Order::Zone { unit: led_camp(&w), tiles: vec![at_big(3, 1)] })).unwrap();
    units::step(&mut w);
    assert!(held(&w, red).contains(&t));
    assert!(w.civs[&red].army.pillaged > 0.0 && w.civs[&red].army.foraged == 0.0);
}

#[test]
fn a_camp_cut_by_an_army_eats_its_pack_then_forages() {
    let (mut w, red, blue) = corridor();
    let t = at_big(-1, 0);
    let id = put_camp(&mut w, red, t);
    w.tiles[t].stock = [0.0, 50.0, 0.0, 0.0, 0.0, 0.0, 0.0];
    put_camp(&mut w, blue, at_big(-3, 0));
    let full = total(&units::camp(&w, red).unwrap().store);
    assert!(full >= 3.0 * UNIT.food * 2.0);
    units::step(&mut w);
    let a = &w.civs[&red].army;
    assert_eq!((a.foraged, a.resupplied), (0.0, 0.0), "it eats from its pack");
    assert!(total(&units::camp(&w, red).unwrap().store) < full);
    let mut turns = 1;
    while w.civs[&red].army.foraged == 0.0 {
        units::step(&mut w);
        turns += 1;
        assert!(turns < 20);
    }
    assert!(turns >= 3, "the pack lasted {turns} turns first");
    assert_eq!(w.civs[&red].army.resupplied, 0.0);
    assert!(w.units.contains_key(&id));
}

#[test]
fn a_unit_serialises_its_34_flat_fields_in_the_old_order_whatever_its_kind() {
    const KEYS: [&str; 34] = [
        "id",
        "civ",
        "kind",
        "people",
        "home",
        "store",
        "territory",
        "routes",
        "market",
        "dest",
        "banked",
        "hungry",
        "auto_forage",
        "auto_supply",
        "resupply",
        "forage",
        "pillage",
        "cut",
        "foraging",
        "supplying",
        "held",
        "guard",
        "full",
        "cut_by",
        "route",
        "heard",
        "blocked",
        "built",
        "stack",
        "still",
        "bows",
        "armed",
        "homing",
        "back",
    ];
    let (w, ids, _) = three();
    let camp = units::camp(&w, ids[0]).expect("a camp");
    let scout = units::scout(&w, ids[0]).expect("a scout");
    for u in [camp, scout] {
        let json = serde_json::to_string(u).unwrap();
        assert_eq!(keys_in_order(&json), KEYS.map(String::from), "{json}");
        let back: Unit = serde_json::from_str(&json).unwrap();
        assert_eq!(serde_json::to_string(&back).unwrap(), json, "a unit reads back to what it wrote");
    }
    // A camp writes the scout's fields at their defaults; a scout writes the camp's as they were set.
    let v: serde_json::Value = serde_json::to_value(camp).unwrap();
    assert_eq!((&v["route"], &v["heard"], &v["blocked"]), (&serde_json::Value::Null, &false.into(), &false.into()));
    let v: serde_json::Value = serde_json::to_value(scout).unwrap();
    assert_eq!(
        (&v["dest"], &v["auto_forage"], &v["auto_supply"], &v["held"], &v["guard"], &v["full"], &v["cut_by"]),
        (
            &serde_json::Value::Null,
            &true.into(),
            &true.into(),
            &serde_json::json!([]),
            &serde_json::json!([]),
            &false.into(),
            &serde_json::Value::Null,
        )
    );
}

/// Red's army of 6 on (0, 0) bound for (2, 0), Blue's of 12 on the same tile, on the one-tile
/// corridor: `red_holds` says which of them the fight left holding it.
fn two_on_a_tile(red_holds: bool) -> (World, u32) {
    let (mut w, red, blue) = corridor();
    let t = at_big(0, 0);
    let r = put_camp(&mut w, red, t);
    let b = put_camp(&mut w, blue, t);
    for (id, n, holds) in [(r, 6.0, red_holds), (b, 12.0, !red_holds)] {
        let u = camp_mut(&mut w, id);
        u.actor.people = n;
        let c = u.camp_mut().unwrap();
        c.stack = [n, 0.0];
        c.held = if holds { vec![t] } else { vec![] };
        c.guard = if holds { vec![0.0] } else { vec![] };
    }
    camp_mut(&mut w, r).camp_mut().unwrap().dest = Some(at_big(2, 0));
    (w, r)
}

#[test]
fn a_march_that_lost_its_tile_does_not_walk_on_through_the_winner() {
    let (mut w, r) = two_on_a_tile(false);
    units::step(&mut w);
    assert!(w.tiles[w.units[&r].home].q <= 0, "Red does not march on past Blue");
}

#[test]
fn a_march_that_won_its_tile_walks_on() {
    let (mut w, r) = two_on_a_tile(true);
    units::step(&mut w);
    assert!(w.tiles[w.units[&r].home].q > 0, "the winner marches on");
}

#[test]
fn an_armys_march_wears_each_tile_it_steps_on_by_its_people() {
    let from = at_big(-4, 3);
    let (mut w, red) = marcher(4.0, from, at_big(4, 3));
    assert!(w.tiles.iter().all(|t| t.traffic == 0.0));
    units::step(&mut w);
    let at = units::camp(&w, red).unwrap().home;
    let steps = w.tiles[from].hex().distance(w.tiles[at].hex());
    assert!(steps > 0, "it marched");
    let worn: Vec<usize> = (0..w.tiles.len()).filter(|&i| w.tiles[i].traffic > 0.0).collect();
    assert_eq!(worn.len() as i32, steps, "a tile a step: not the one it left");
    assert!(worn.iter().all(|&i| w.tiles[i].traffic == 4.0 && w.tiles[i].used) && worn.contains(&at));
}
