//! What the design says of an action before the engine is asked: whether it is taken or refused, and what it does
//! when it is taken. Written from the rules in `docs/design/` and read off the world's public state. It calls no
//! check of the engine's, since `act` calls `validate` and the two agreeing proves nothing.

use engine::data::*;
use engine::land::neighbours;
use engine::market::total;
use engine::units::{Unit, UnitKind};
use engine::{Action, Order, Phase, World};

/// What the rules say of an action. `Open` is a case they don't settle from what is written here: whether an army's
/// line is cut, which a raise into it turns on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Call {
    Taken,
    Refused(&'static str),
    Open,
}
use Call::*;

fn standing(w: &World, civ: u32) -> bool {
    w.civs.get(&civ).is_some_and(|c| c.fallen.is_none())
}

/// The standing civ whose claim holds tile `t`.
fn owner(w: &World, t: usize) -> Option<u32> {
    w.civs.values().find(|c| c.fallen.is_none() && c.claim.contains(&t)).map(|c| c.id)
}

fn is_land(w: &World, t: usize) -> bool {
    TERRAIN[w.tiles[t].terrain].land
}

/// Whether anyone can step onto `t`: open ground, or a built pass.
fn open(w: &World, t: usize) -> bool {
    let tile = &w.tiles[t];
    TERRAIN[tile.terrain].move_cost.is_some() || (tile.trail && tile.trail_cost.is_some())
}

/// The tiles reached from `from` by steps onto tiles `may` allows.
fn reached(w: &World, from: &[usize], may: impl Fn(usize) -> bool) -> Vec<bool> {
    let mut seen = vec![false; w.tiles.len()];
    let mut next: Vec<usize> = from.to_vec();
    from.iter().for_each(|&t| seen[t] = true);
    while let Some(t) = next.pop() {
        for n in neighbours(w, t) {
            if !seen[n] && open(w, n) && may(n) {
                seen[n] = true;
                next.push(n);
            }
        }
    }
    seen
}

/// A civ's stores, by tile: its capital's and its settlements'.
fn stores(w: &World, civ: u32) -> Vec<(usize, u32, f64)> {
    let c = &w.civs[&civ];
    let own = w.settlements.values().filter(|s| s.civ == civ).map(|s| (s.tile, s.market, total(&s.store)));
    std::iter::once((c.capital, c.market, total(&c.store))).chain(own).collect()
}

/// The clans that give a person to a raise of `n` at the store with `market`: the biggest first, one person each.
fn givers(w: &World, civ: u32, market: u32, n: u32) -> Vec<u32> {
    let mut ids: Vec<&engine::Clan> = w.clans.values().collect();
    ids.retain(|c| c.civ == Some(civ) && c.market == Some(market) && c.people >= UNIT.min_clan);
    ids.sort_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)));
    ids.iter().take(n as usize).map(|c| c.id).collect()
}

/// What the rules say of `a` in `w`.
pub fn call(w: &World, a: &Action) -> Call {
    let over = matches!(w.phase, Phase::Over(_));
    match a {
        Action::EndTurn if w.phase == Phase::Choose => return Refused("a civ is to be picked first"),
        Action::EndTurn => return Taken,
        Action::ChooseCiv { .. } if w.phase != Phase::Choose => return Refused("no pick is open"),
        Action::ChooseCiv { civ } if civ.is_some_and(|c| !w.civs.contains_key(&c)) => return Refused("no such civ"),
        Action::ChooseCiv { .. } => return Taken,
        _ => {}
    }
    if over {
        return Refused("the game is over");
    }
    let Some(me) = w.player.filter(|_| w.phase == Phase::Main) else { return Refused("nobody leads") };
    if !standing(w, me) {
        return Refused("the led civ has fallen");
    }
    match a {
        Action::SetKeep { food } if food.is_some_and(|f| !(0.0..f64::INFINITY).contains(&f)) => {
            Refused("no amount to keep")
        }
        Action::SetGift { food } if !(0.0..=CIV.store_cap).contains(food) => Refused("no amount to give"),
        Action::Order { civ, .. } if *civ != me => Refused("a rival's civ"),
        Action::Order { order, .. } => order_call(w, me, order),
        _ => Taken,
    }
}

/// The led civ's unit `id` when its kind may take the order.
fn led(w: &World, me: u32, id: u32, scout: bool, camp: bool) -> Result<&Unit, Call> {
    let u = w.units.get(&id).ok_or(Refused("no such unit"))?;
    if u.civ != me {
        return Err(Refused("a rival's unit"));
    }
    let may = if u.kind() == UnitKind::Scout { scout } else { camp };
    if may {
        Ok(u)
    } else {
        Err(Refused("the wrong kind of unit"))
    }
}

fn order_call(w: &World, me: u32, order: &Order) -> Call {
    match judge(w, me, order) {
        Ok(()) => Taken,
        Err(call) => call,
    }
}

fn need(ok: bool, why: &'static str) -> Result<(), Call> {
    if ok {
        Ok(())
    } else {
        Err(Refused(why))
    }
}

fn judge(w: &World, me: u32, order: &Order) -> Result<(), Call> {
    let civ = &w.civs[&me];
    let on_map = |t: usize| t < w.tiles.len();
    let capital = |t: usize| w.civs.values().any(|c| c.fallen.is_none() && c.capital == t);
    match order {
        Order::Raise { n, kind, fighter, into, at } => {
            need(w.config.army && *n > 0, "nobody to raise")?;
            let army = *kind == UnitKind::Camp;
            let bows = civ.claim.iter().any(|&t| w.tiles[t].terrain == FOREST);
            need(!army || *fighter != Fighter::Archers || bows, "no forest for bows")?;
            if let (true, Some(id)) = (army, into) {
                led(w, me, *id, false, true)?;
                return Err(Open);
            }
            let at = at.unwrap_or(civ.capital);
            let Some(&(_, market, food)) = stores(w, me).iter().find(|s| s.0 == at) else {
                return Err(Refused("no store there"));
            };
            let from = givers(w, me, market, *n).len() as f64;
            need(from > 0.0, "no clan to give a person")?;
            need(food + 1e-9 >= from * CARRY.warrior.pack * UNIT.food, "no food for their packs")
        }
        Order::Disband { unit, n, fighter } => {
            let u = led(w, me, *unit, true, true)?;
            if let Some(f) = fighter {
                need(u.camp().is_some_and(|c| c.stack[f.index()] >= 1.0 - 1e-9), "none of that kind")?;
            }
            need(*n != Some(0), "nobody to send home")
        }
        Order::Move { unit, to } => {
            let u = led(w, me, *unit, true, true)?;
            need(on_map(*to) && is_land(w, *to), "off the land")?;
            let on = |t: usize| is_land(w, t) || w.tiles[t].trail;
            need(open(w, *to) && reached(w, &[u.home], on)[*to], "no way there")
        }
        Order::Zone { unit, tiles } => {
            let u = led(w, me, *unit, false, true)?;
            need(tiles.iter().all(|&t| on_map(t)), "off the map")?;
            need(tiles.iter().all(|&t| open(w, t)), "not ground to stand on")?;
            need(!tiles.iter().any(|&t| capital(t)), "over a capital")?;
            let zone = with(tiles, &[u.home]);
            need(zone.len() <= (u.people.floor() as usize).max(1), "more tiles than warriors")?;
            let near = reached(w, &[u.home], |t| zone.contains(&t));
            need(zone.iter().all(|&t| near[t]), "in pieces")
        }
        Order::Switches { unit, .. } | Order::Resupply { unit } => led(w, me, *unit, false, true).map(|_| ()),
        Order::Forage { unit } => {
            let u = led(w, me, *unit, false, true)?;
            need(owner(w, u.home).is_none_or(|c| c == me), "a rival's land")
        }
        Order::Pillage { unit } => {
            let u = led(w, me, *unit, false, true)?;
            need(owner(w, u.home).is_some_and(|c| c != me), "not a rival's land")
        }
        Order::Route { unit, from, to } => {
            led(w, me, *unit, true, false)?;
            let ground = |t: usize| on_map(t) && (is_land(w, t) || w.tiles[t].terrain == MOUNTAIN);
            need(ground(*from) && ground(*to) && from != to, "no route to search")
        }
        Order::ClearRoute { unit } => led(w, me, *unit, true, false).map(|_| ()),
        Order::Claim { tiles } => {
            need(w.config.claims == Claims::All, "claims are off")?;
            need(tiles.iter().all(|&t| on_map(t) && is_land(w, t)), "off the land")?;
            need(
                !tiles.iter().any(|&t| t != civ.capital && (capital(t) || owner(w, t).is_some_and(|c| c != me))),
                "a rival's",
            )?;
            let roots: Vec<usize> = stores(w, me).iter().map(|s| s.0).collect();
            let near = reached(w, &roots, |t| tiles.contains(&t) || roots.contains(&t));
            need(tiles.iter().all(|&t| near[t]), "not joined to a store")
        }
        Order::Signpost { tile } => {
            let t = *tile;
            need(w.config.signposts && on_map(t) && is_land(w, t) && open(w, t), "nowhere to live")?;
            need(owner(w, t).is_none_or(|c| c == me), "a rival's land")?;
            let steps = |o: usize| w.tiles[o].hex().distance(w.tiles[t].hex());
            let seats = w.civs.values().filter(|c| c.fallen.is_none()).map(|c| c.capital);
            let near = seats.chain(w.settlements.values().map(|s| s.tile)).any(|s| steps(s) < SETTLE.spacing);
            need(!near, "too near a seat")?;
            need(w.clans.values().all(|k| k.home != t), "a clan's home")?;
            need(civ.signposts.len() < SETTLE.signposts && civ.signposts.iter().all(|s| s.tile != t), "posted already")
        }
        Order::Unpost { tile } => need(civ.signposts.iter().any(|s| s.tile == *tile), "no signpost there"),
    }
}

/// `tiles` with `more`, sorted, each once.
fn with(tiles: &[usize], more: &[usize]) -> Vec<usize> {
    let mut out = [tiles, more].concat();
    out.sort_unstable();
    out.dedup();
    out
}

/// Checks that taking `act` made `b` of `a` as the rules promise.
pub fn did(a: &World, act: &Action, b: &World) {
    let me = b.player;
    match act {
        Action::EndTurn => assert_eq!(b.turn, a.turn + 1, "a turn passes"),
        Action::ChooseCiv { civ } => {
            assert_eq!((b.player, b.phase, b.picked), (*civ, Phase::Main, Some(a.turn)), "the pick is made")
        }
        Action::SetKeep { food } => assert_eq!(b.civs[&me.unwrap()].keep, *food, "the keep is set"),
        Action::SetGift { food } => assert_eq!(b.civs[&me.unwrap()].gift, *food, "the gift is set"),
        Action::Order { civ, order } => ordered(a, *civ, order, b),
    }
    if !matches!(act, Action::EndTurn) {
        assert_eq!((a.turn, &a.tiles, a.rng), (b.turn, &b.tiles, b.rng), "an order moves no land, turn or luck");
    }
}

fn ordered(a: &World, civ: u32, order: &Order, b: &World) {
    let camp = |id: &u32| b.units[id].camp().expect("a camp");
    match order {
        Order::Raise { n, kind, fighter, into, at } => {
            let new: Vec<&Unit> = b.units.values().filter(|u| !a.units.contains_key(&u.id)).collect();
            let joins = into.filter(|_| *kind == UnitKind::Camp);
            let (id, was) = match joins {
                Some(id) => (id, a.units[&id].people),
                None => (new[0].id, 0.0),
            };
            assert_eq!(new.len(), usize::from(joins.is_none()), "one new unit, or none");
            let u = &b.units[&id];
            let lost: Vec<u32> = a.clans.values().filter(|c| b.clans[&c.id].people != c.people).map(|c| c.id).collect();
            assert!(!lost.is_empty() && lost.len() <= *n as usize, "one to {n} clans give: {lost:?}");
            assert!(lost.iter().all(|c| a.clans[c].people - b.clans[c].people == 1.0), "one person a clan");
            assert!((u.people - was - lost.len() as f64).abs() < 1e-9, "all of them join it");
            assert_eq!((u.civ, u.kind()), (civ, *kind));
            if joins.is_none() {
                let store = at.unwrap_or(a.civs[&civ].capital);
                let market = stores(a, civ).iter().find(|s| s.0 == store).expect("a store").1;
                let mut from = givers(a, civ, market, *n);
                from.sort_unstable();
                assert_eq!((lost, u.home), (from, store), "the biggest clans of the store's market give");
                assert!((total(&u.store) - u.people * CARRY.warrior.pack * UNIT.food).abs() < 1e-9, "packs are full");
            }
            if *kind == UnitKind::Camp {
                let of = |w: &World| w.units.get(&id).map_or(0.0, |u| u.camp().unwrap().stack[fighter.index()]);
                assert!((of(b) - of(a) - (u.people - was)).abs() < 1e-9, "they are {fighter:?}");
            }
        }
        Order::Disband { unit, n, fighter } => {
            let u = &a.units[unit];
            let of = fighter.map_or(u.people, |f| u.camp().unwrap().stack[f.index()]);
            let gone = n.map_or(of, |n| f64::from(n).min(of));
            let left = b.units.get(unit).map_or(0.0, |u| u.people);
            assert!((u.people - gone - left).abs() < 1e-9, "{gone} of {} go home, {left} stay", u.people);
        }
        Order::Move { unit, to } => {
            let home = a.units[unit].home;
            assert_eq!(b.units[unit].dest(), (*to != home).then_some(*to), "it marches there");
            assert_eq!(b.units[unit].home, home, "when the turn ends");
        }
        Order::Zone { unit, tiles } => {
            assert_eq!(b.units[unit].territory, with(tiles, &[a.units[unit].home]), "its zone is what was painted")
        }
        Order::Switches { unit, forage, supply } => {
            assert_eq!((camp(unit).auto_forage, camp(unit).auto_supply), (*forage, *supply))
        }
        Order::Resupply { unit } => assert!(camp(unit).resupply),
        Order::Forage { unit } => assert!(camp(unit).forage),
        Order::Pillage { unit } => assert!(camp(unit).pillage),
        Order::Route { unit, from, to } => assert_eq!(b.units[unit].scout().unwrap().route, Some((*from, *to))),
        Order::ClearRoute { unit } => assert_eq!(b.units[unit].scout().unwrap().route, None),
        Order::Claim { tiles } => {
            let roots: Vec<usize> = stores(a, civ).iter().map(|s| s.0).collect();
            assert_eq!(b.civs[&civ].claim, with(tiles, &roots), "the claim is what was painted");
        }
        Order::Signpost { tile } => assert!(b.civs[&civ].signposts.iter().any(|s| s.tile == *tile)),
        Order::Unpost { tile } => assert!(b.civs[&civ].signposts.iter().all(|s| s.tile != *tile)),
    }
    let rivals = |w: &World| w.civs.values().filter(|c| c.id != civ).cloned().collect::<Vec<_>>();
    assert_eq!(rivals(a), rivals(b), "an order leaves the other civs alone");
}
