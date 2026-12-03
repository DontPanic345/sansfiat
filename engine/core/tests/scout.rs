//! The scout: a civ's route search over known and possible costs, its reveals and trails, and its
//! feeding. The maps are built stages of bare plains, with the land a test needs painted on them.

mod common;

use common::{at_big, capital, led_order, led_scout, open_ray, BIG};
use engine::data::*;
use engine::stage::Stage;
use engine::units::{self, UnitKind};
use engine::{Action, EventKind, Order, World};

/// A built map of bare plains (`BIG`): two civs ten steps apart, the first led, the fight off. The
/// first civ's capital is the origin, so the rays and rings of these tests fit the map.
fn lead() -> Stage {
    let mut s = Stage::flat(BIG);
    let ids = s.civs(&[at_big(0, 0), at_big(10, 0)], 14.0);
    s.lead(ids[0]).unwrap();
    s.world_mut().config.fight = false;
    s
}

/// Ends a turn with the led civ's store full: its capital's market may or may not feed it, and these
/// tests are about the scout. (Not for tests that replay: the store is set outside the log.)
fn end_fed(w: &mut World) {
    let me = w.player.unwrap();
    w.civs.get_mut(&me).unwrap().store = [100.0; N];
    // …and the scout's pack, so its feeding is not what these tests are about.
    let id = led_scout(w);
    let full = engine::market::spread(units::cap_of(&w.units[&id]));
    w.units.get_mut(&id).unwrap().store = full;
    w.act(Action::EndTurn).unwrap();
}

fn scout(w: &World) -> &units::Unit {
    units::scout(w, w.player.unwrap()).expect("the player has a scout")
}

fn has_event(w: &World, kind: EventKind) -> bool {
    w.events.iter().any(|e| e.kind == kind)
}

/// Ends turns until the scout's route is done (its trails built, or it can't exist, which clears
/// it); returns how many turns it took.
fn until_route_done(w: &mut World, max: u32) -> u32 {
    for turn in 1..=max {
        end_fed(w);
        let s = scout(w).scout().unwrap();
        if s.route.is_none() || s.built {
            return turn;
        }
    }
    panic!("the route is still searched after {max} turns");
}

#[test]
fn the_scout_is_made_at_the_capital_with_its_packs_from_the_store() {
    let w = lead().into_world();
    let me = w.player.unwrap();
    let (cap, _) = capital(&w);
    let scouts: Vec<_> = w.units.values().filter(|u| u.kind() == UnitKind::Scout).collect();
    assert_eq!(scouts.len(), w.civs.len(), "one scout per civ");
    let s = units::scout(&w, me).unwrap();
    assert_eq!((s.home, s.people, s.scout().unwrap().route), (cap, SCOUT.people as f64, None));
    assert!(units::camp(&w, me).is_none(), "a civ starts with its scout and no army");
}

#[test]
fn a_hidden_route_is_priced_by_what_the_civ_knows() {
    let mut s = lead();
    let (cap, _) = capital(s.world());
    // Six steps out; the third is an unrevealed forest with a trail costing 1, the rest plains.
    let line = open_ray(s.world(), cap, 6);
    s.paint(line[2], FOREST, Some(1.0 * DAY), None);
    let mut w = s.into_world();
    let me = w.player.unwrap();
    let to = line[5];
    let bare = TERRAIN[PLAINS].move_cost.unwrap();
    let forest = TERRAIN[FOREST].move_cost.unwrap();
    let plan = units::route_plan(&w, me, cap, to);
    // Known: the forest is bare; possible: it hides a trail at its cheapest hidden cost, 1.
    assert!((plan.known.as_ref().unwrap().1 - (5.0 * bare + forest)).abs() < 1e-9);
    assert!((plan.possible.as_ref().unwrap().1 - (5.0 * bare + 1.0 * DAY)).abs() < 1e-9);
    assert_eq!(plan.candidates, vec![line[2]], "only the forest could change the answer");
    // Revealed, the same tile is its trail's cost, as known.
    w.civs.get_mut(&me).unwrap().revealed.insert(line[2]);
    let plan = units::route_plan(&w, me, cap, to);
    assert!((plan.known.as_ref().unwrap().1 - (5.0 * bare + 1.0 * DAY)).abs() < 1e-9);
    assert!(plan.candidates.is_empty());
}

#[test]
fn a_route_across_rough_country_is_searched_and_its_trails_built() {
    let mut s = lead();
    let (cap, _) = capital(s.world());
    // Six tiles of forest and hills, each with a hidden trail.
    let line = open_ray(s.world(), cap, 6);
    for (k, &i) in line.iter().enumerate() {
        let terrain = if k % 2 == 0 { FOREST } else { HILLS };
        s.paint(i, terrain, Some(1.0 * DAY), None);
    }
    let mut w = s.into_world();
    // No worn trail on the plains round the ray: the pick's clans have walked some, and a trail on
    // plains would make a way round the ray cheaper than its six trails.
    for t in w.tiles.iter_mut().filter(|t| t.terrain == PLAINS) {
        t.trail = false;
        t.traffic = 0.0;
    }
    w.act(led_order(&w, Order::Route { unit: led_scout(&w), from: cap, to: line[5] })).unwrap();
    let turns = until_route_done(&mut w, 20);
    assert!(turns <= 20, "a 6-tile route within 20 turns, took {turns}");
    let built: Vec<usize> = line.iter().copied().filter(|&i| w.tiles[i].trail).collect();
    assert_eq!(built.len(), 6, "every tile of the route has its trail when the route is found");
    // Six tiles at their hidden cost of 1 once every trail is built.
    assert!(w
        .events
        .iter()
        .any(|e| e.kind == EventKind::ScoutRouteFound && e.cost.is_some_and(|c| (c - 6.0 * DAY).abs() < 1e-9)));
    let me = led_scout(&w);
    let mine = |kind| w.events.iter().any(|e| e.kind == kind && e.unit == Some(me));
    assert!(!mine(EventKind::ScoutHungry) && !mine(EventKind::ScoutStarved));
    assert_eq!(scout(&w).people, SCOUT.people as f64, "no one starved");
}

/// A ring of mountains at distance 3 around the capital, every one of span 2 but `pass`, which
/// spans 1: the capital is in a valley sealed by mountains, bridgeable at one place.
fn sealed_valley(s: &mut Stage, pass: Option<usize>) -> Vec<usize> {
    let (_, ch) = capital(s.world());
    let ring: Vec<usize> = (0..s.world().tiles.len()).filter(|&i| s.world().tiles[i].hex().distance(ch) == 3).collect();
    for &i in &ring {
        let span = if Some(i) == pass { 1 } else { 2 };
        s.paint(i, MOUNTAIN, Some(MAP.mountain_cost), Some(span));
    }
    ring
}

#[test]
fn a_sealed_scout_searches_the_range_from_inside_the_valley() {
    let mut s = lead();
    let (cap, ch) = capital(s.world());
    let line = open_ray(s.world(), cap, 6);
    let (pass, target) = (line[2], line[5]);
    sealed_valley(&mut s, Some(pass));
    let mut w = s.into_world();
    w.act(led_order(&w, Order::Route { unit: led_scout(&w), from: cap, to: target })).unwrap();
    // The scout reveals the range from where it stands, inside the ring, and only leaves it once the
    // pass is built and the walk out is open.
    for _ in 0..40 {
        w.act(Action::EndTurn).unwrap();
        let s = scout(&w);
        if !w.tiles[pass].trail {
            assert!(s.home == cap || w.tiles[s.home].hex().distance(ch) < 3, "it searched from outside the valley");
        }
        if s.scout().unwrap().route.is_none() || s.scout().unwrap().built {
            break;
        }
    }
    assert!(w.tiles[pass].trail, "the pass is built from inside");
}

#[test]
fn a_sealed_valley_gets_its_pass_built_and_its_route_found() {
    let mut s = lead();
    let (cap, _) = capital(s.world());
    let line = open_ray(s.world(), cap, 6);
    let (pass, target) = (line[2], line[5]);
    sealed_valley(&mut s, Some(pass));
    let mut w = s.into_world();
    w.act(led_order(&w, Order::Route { unit: led_scout(&w), from: cap, to: target })).unwrap();
    let turns = until_route_done(&mut w, 40);
    assert!(turns <= 40, "a mountain pass within 40 turns, took {turns}");
    assert!(w.tiles[pass].trail, "the pass is built");
    assert!(has_event(&w, EventKind::ScoutPassFound), "the pass is found");
    assert!(has_event(&w, EventKind::ScoutRouteFound));
    assert!(!has_event(&w, EventKind::ScoutNoRoute));
    assert_eq!(scout(&w).people, SCOUT.people as f64, "no one starved");
}

#[test]
fn no_route_can_exist_through_a_wall_no_mountain_of_which_can_be_bridged() {
    let mut s = lead();
    let (cap, _) = capital(s.world());
    let target = open_ray(s.world(), cap, 6)[5];
    sealed_valley(&mut s, None);
    let mut w = s.into_world();
    w.act(led_order(&w, Order::Route { unit: led_scout(&w), from: cap, to: target })).unwrap();
    until_route_done(&mut w, 60);
    assert!(has_event(&w, EventKind::ScoutNoRoute), "the scout says no route can exist");
    assert!(!w.tiles.iter().any(|t| t.trail && t.terrain == MOUNTAIN), "no pass is built");
}

#[test]
fn a_built_trail_cuts_the_camps_and_the_clans_walks() {
    let mut s = lead();
    let (cap, _) = capital(s.world());
    let line = open_ray(s.world(), cap, 4);
    for &i in &line {
        s.paint(i, FOREST, Some(1.0 * DAY), None);
    }
    let mut w = s.into_world();
    let to = line[3];
    let before = units::path_between(&w, cap, to).unwrap().1;
    for &i in &line {
        w.tiles[i].trail = true;
    }
    let after = units::path_between(&w, cap, to).unwrap().1;
    assert!(after < before, "a built trail makes the camp's walk cheaper: {after} vs {before}");
    assert!((after - 4.0 * DAY).abs() < 1e-9, "a trail brings each forest to its hidden cost");
}

/// Two civs, Red led, on the bare plains of `BIG`, no AI: Red's capital at (−10, 0), Blue's at (10, 0).
/// Blue's scout is moved to `at` with 30 grain in its pack and `dest` as its destination, as a rival's scout is set.
fn rivals(at: (i32, i32), dest: (i32, i32)) -> Stage {
    let mut s = Stage::flat(BIG);
    let ids = s.civs(&[at_big(-10, 0), at_big(10, 0)], 14.0);
    s.lead(ids[0]).unwrap();
    s.world_mut().config.ai = false;
    let w = s.world_mut();
    let id = units::scout(w, ids[1]).expect("Blue's scout").id;
    let u = w.units.get_mut(&id).unwrap();
    u.actor.home = at_big(at.0, at.1);
    u.actor.territory = vec![u.actor.home];
    u.actor.store = [0.0; N];
    u.actor.store[1] = 30.0;
    u.scout_mut().unwrap().dest = Some(at_big(dest.0, dest.1));
    s
}

#[test]
fn a_rival_army_on_a_scouts_tile_kills_it_on_the_turn_it_stands_there() {
    let mut s = rivals((0, 0), (0, 0));
    let red = s.world().player.unwrap();
    s.army(red, at_big(0, 0), 3.0);
    let blue = *s.world().civs.keys().find(|&&c| c != red).unwrap();
    assert!(units::scout(s.world(), blue).is_some());
    s.turn(1).unwrap();
    let w = s.into_world();
    assert!(units::scout(&w, blue).is_none(), "Blue's scout is dead");
    assert_eq!(w.events.iter().filter(|e| e.kind == EventKind::ScoutKilled).count(), 1);
}

#[test]
fn a_scout_outside_a_rivals_zone_walks_round_it_and_never_onto_a_held_tile() {
    // Red's army at (0, 0) holds (0, −1), (0, 1) and its own tile: a wall across the way from (3, 0) to (−3, 0).
    let mut s = rivals((3, 0), (-3, 0));
    let red = s.world().player.unwrap();
    let blue = *s.world().civs.keys().find(|&&c| c != red).unwrap();
    let camp = s.army(red, at_big(0, 0), 6.0);
    s.order(red, Order::Zone { unit: camp, tiles: vec![at_big(0, -1), at_big(0, 1)] }).unwrap();
    for _ in 0..6 {
        s.turn(1).unwrap();
        let w = s.world();
        let scout = units::scout(w, blue).expect("Blue's scout lives");
        assert!(!units::shut(w, blue).contains_key(&scout.home), "the scout is on a held tile");
    }
    let scout = units::scout(s.world(), blue).unwrap();
    assert_eq!(scout.home, at_big(-3, 0), "it walked round the zone to its destination");
}

#[test]
fn a_scout_with_five_turns_in_its_pack_walks_to_its_store_once_and_builds_its_routes_trails() {
    // Red's capital at (−10, 0), the scout at (−5, 0) with 10 grain, the route to (2, 0) through four forest
    // tiles (−4..−1, 0) whose hidden trail costs one day each, between walls of mountain. The store is kept
    // at 50 grain every turn.
    let mut s = Stage::flat(BIG);
    let ids = s.civs(&[at_big(-10, 0), at_big(10, 0)], 14.0);
    let red = ids[0];
    s.lead(red).unwrap();
    s.world_mut().config.ai = false;
    let (from, to) = (at_big(-10, 0), at_big(2, 0));
    let trail: Vec<usize> = (-4..=-1).map(|q| at_big(q, 0)).collect();
    for &t in &trail {
        s.paint(t, FOREST, Some(DAY), None);
    }
    for q in -4..=0 {
        s.paint(at_big(q, -1), MOUNTAIN, Some(MAP.mountain_cost), None);
    }
    for q in -4..=-1 {
        s.paint(at_big(q, 1), MOUNTAIN, Some(MAP.mountain_cost), None);
    }
    let id = units::scout(s.world(), red).unwrap().id;
    let w = s.world_mut();
    let u = w.units.get_mut(&id).unwrap();
    u.actor.home = at_big(-5, 0);
    u.actor.territory = vec![u.actor.home];
    u.actor.store = [0.0; N];
    u.actor.store[1] = 10.0;
    w.act(Action::Order { civ: red, order: Order::Route { unit: id, from, to } }).unwrap();
    let (mut homings, mut was, mut built_on, mut walked_back) = (0, false, None, false);
    for turn in 1..=40 {
        let w = s.world_mut();
        w.civs.get_mut(&red).unwrap().store = [0.0; N];
        w.civs.get_mut(&red).unwrap().store[1] = 50.0;
        w.act(Action::EndTurn).unwrap();
        let sc = units::scout(w, red).expect("the scout lives");
        assert_eq!(sc.hungry, 0, "hungry on turn {turn}");
        let homing = sc.scout().unwrap().homing;
        if homing && !was && built_on.is_none() {
            homings += 1;
        }
        was = homing;
        walked_back |= matches!(sc.scout().unwrap().doing, units::Doing::Back(_));
        if sc.scout().unwrap().built && built_on.is_none() {
            built_on = Some(turn);
        }
    }
    assert_eq!(homings, 1, "it walked to its store once before its trails were built");
    assert!(built_on.is_some_and(|t| t <= 10), "its trails are built by turn 10: {built_on:?}");
    assert!(trail.iter().all(|&t| s.world().tiles[t].trail), "every tile of the route has its trail");
    assert!(walked_back, "it went back to its search after the store");
}
