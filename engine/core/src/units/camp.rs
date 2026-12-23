//! The camp: a civ's army. Its warriors spread over its zone and hold it (`hold`), guarding it with
//! labour set aside, so a rival's line can't pass them. At the end of the turn, on the labour its
//! march and guarding left, it forages the tile (pillages a rival's) and resupplies along the line.
//! Its orders are in `orders.rs`; the zone's rules (`zone_ok`) are here.

use std::collections::BTreeMap;

use super::forage::Ladder;
use super::line::{cut_by, cut_by_rival, cut_off, cutter, line, route, walkable};
use super::{disband, name_of, rival_of, room, store_choice, surrender, Unit, EPS};
use crate::actors::{connected, divide, stride, Route, Walks};
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::land::neighbours;
use crate::market::total;
use crate::settle;
use crate::world::World;

/// The food a camp's last turn put in its pack: from its tile (a rival's is pillaged) and along its line.
/// A reading for the views (`World::came`).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Came {
    pub foraged: f64,
    pub pillaged: f64,
    pub brought: f64,
}

/// A camp's own state: its orders, its zone (`held` and `guard` are the tiles its warriors hold),
/// its switches and what it did last turn.
#[derive(Clone, Debug, PartialEq)]
pub struct CampState {
    /// Where it is going; it moves when the turn ends.
    pub dest: Option<usize>,
    pub auto_forage: bool,
    pub auto_supply: bool,
    /// One-shot orders for this turn's end.
    pub resupply: bool,
    pub forage: bool,
    pub pillage: bool,
    /// What it did last turn, so the feed says when each starts.
    pub cut: bool,
    pub foraging: bool,
    pub supplying: bool,
    /// The tiles of its zone (`territory`) its warriors hold, sorted, and each one's guard share
    /// after its walk, in the same order.
    pub held: Vec<usize>,
    pub guard: Vec<f64>,
    /// Whether the zone was all held last turn, and the civ whose ground cut the line, so the feed
    /// says when each starts.
    pub full: bool,
    pub cut_by: Option<u32>,
    /// Its people by kind (`Fighter`): they sum to the unit's people.
    pub stack: [f64; Fighter::ALL.len()],
    /// Turns since it last took a step: its entrenchment.
    pub still: u32,
    /// Whether it makes bows this turn (build-2).
    pub bows: bool,
    /// The share of its people armed with obsidian (`ARMS`): set at each raising, kept through losses.
    pub armed: f64,
    /// Whether it takes pack animals from its store, or sends them back (`pack::load`).
    pub packs: bool,
    /// The store its line drew on the last turn it supplied, so the note says when it changes (a reading).
    pub(crate) supply_store: Option<usize>,
}

impl CampState {
    /// A camp at `home` with nothing ordered and its switches on, of `stack`.
    pub(crate) fn new(home: usize, stack: [f64; Fighter::ALL.len()]) -> Self {
        CampState {
            dest: None,
            auto_forage: true,
            auto_supply: true,
            resupply: false,
            forage: false,
            pillage: false,
            cut: false,
            foraging: false,
            supplying: false,
            held: vec![home],
            guard: vec![0.0],
            full: false,
            cut_by: None,
            stack,
            still: 0,
            bows: false,
            armed: 0.0,
            packs: false,
            supply_store: None,
        }
    }
}

/// The camp state of unit `id` (the unit is a camp; the callers have checked).
fn cs(w: &World, id: u32) -> &CampState {
    w.units[&id].camp().expect("a camp")
}

pub(crate) fn cs_mut(w: &mut World, id: u32) -> &mut CampState {
    w.units.get_mut(&id).and_then(|u| u.camp_mut()).expect("a camp")
}

/// One camp's march. Returns the labour the march left.
pub(super) fn camp_march(w: &mut World, id: u32, rivals: &BTreeMap<usize, Vec<u32>>) -> f64 {
    let people = w.units[&id].people;
    let exchange = w.config.exchange;
    let u = w.units.get_mut(&id).unwrap();
    // With exchange on, an army's wares are its pay: they keep none of its food.
    crate::actors::spoil_keeping(&mut u.actor.store, if exchange { f64::INFINITY } else { 0.0 });
    if let Some(s) = u.stall.as_mut() {
        crate::actors::spoil(&mut s.food);
    }
    // Making bows takes the turn's labour: no march (`bows` is cleared at the turn's end).
    if cs(w, id).bows {
        let c = cs_mut(w, id);
        c.still += 1;
        return 0.0;
    }

    // The march. Every warrior walks, so a step costs one warrior's labour and the camp's labour
    // left is that, times the warriors. A march not done leaves nothing. A faster army (`Unit::march`)
    // walks further on the same day; what it leaves unwalked is still a share of that one day.
    let mut left = people * UNIT.labour;
    let mut arrived = false;
    let mut moved = false;
    let lost = {
        let home = w.units[&id].home;
        let holds = |u: &Unit| u.held().contains(&home);
        !holds(&w.units[&id]) && w.units.values().any(|o| o.civ != w.units[&id].civ && holds(o))
    };
    if lost {
        // The tile a rival holds once the fight has settled: the march doesn't walk on through the winner.
        w.units.get_mut(&id).unwrap().banked = 0.0;
        left = 0.0;
        let c = cs_mut(w, id);
        c.still += 1;
        return left;
    } else if let Some((full, _)) = route(w, id) {
        // Arriving on a tile where a rival has people contests it: the march ends there this turn.
        let civ = w.units[&id].civ;
        let stop = full.iter().position(|t| rivals.get(t).is_some_and(|cs| cs.iter().any(|&c| c != civ)));
        let tiles: Vec<usize> = full[..stop.map_or(full.len(), |k| k + 1)].to_vec();
        let u = &w.units[&id];
        let march = u.march();
        let (taken, rest) = stride(w, u.home, &tiles, u.banked + UNIT.labour * march, 0.0);
        moved = taken > 0;
        if taken > 0 {
            // The march wears each tile it steps on, as a scout's march does.
            for &t in &tiles[..taken] {
                w.tiles[t].traffic += people;
                w.tiles[t].used = true;
            }
            let u = w.units.get_mut(&id).unwrap();
            u.actor.home = tiles[taken - 1];
            u.actor.territory = vec![u.actor.home];
            let home = u.actor.home;
            let c = cs_mut(w, id);
            c.held = vec![home];
            c.guard = vec![0.0];
        }
        if taken == tiles.len() && tiles.len() < full.len() {
            w.units.get_mut(&id).unwrap().banked = 0.0;
            left = 0.0;
            let at = w.at(w.units[&id].home);
            w.note(id, format!("stopped at {at}: a rival's people are there"));
        } else if taken == tiles.len() {
            cs_mut(w, id).dest = None;
            w.units.get_mut(&id).unwrap().banked = 0.0;
            left = rest / march * people;
            arrived = true;
        } else {
            w.units.get_mut(&id).unwrap().banked = rest;
            left = 0.0;
        }
    } else {
        cs_mut(w, id).dest = None;
        w.units.get_mut(&id).unwrap().banked = 0.0;
    }
    let c = cs_mut(w, id);
    c.still = if moved { 0 } else { c.still + 1 };
    if arrived {
        let at = w.at(w.units[&id].home);
        w.note(id, format!("arrived at {at}"));
    }
    left
}

/// The labour a camp sets aside to guard: `UNIT.guarding` a warrior. Spent only when it is
/// deployed (its zone is more than its own tile); undeployed, its warriors guard their tile anyway.
fn guarding(u: &Unit) -> f64 {
    u.people * UNIT.guarding
}

/// The spread and the holding, for every camp at once, after the march: each camp's held tiles
/// still in its zone, its own tile and the zone tiles next to them are its candidates; its guarding
/// is divided over them (`divide`, each share paying its walk inside them at `UNIT.inside`), and a
/// tile whose share falls under `UNIT.guard` isn't held (its own tile always is, unless taken). A
/// tile two camps of one civ want goes to the larger share; a tie stays with the camp that held it,
/// else the lower id. Between civs the fight decides (`fight::step`). Returns the labour each deployed camp spent guarding.
pub(super) fn hold(w: &mut World) -> BTreeMap<u32, f64> {
    // (tile, unit, civ, share, held last turn)
    let mut want: Vec<(usize, u32, u32, f64, bool)> = Vec::new();
    let mut spent = BTreeMap::new();
    for u in w.units.values() {
        let Some(c) = u.camp() else { continue };
        let zone = &u.actor.territory;
        let mut was: Vec<usize> =
            c.held.iter().copied().filter(|t| zone.binary_search(t).is_ok() || *t == u.home).collect();
        if !was.contains(&u.home) {
            was.push(u.home);
        }
        let mut cand: Vec<usize> = zone
            .iter()
            .copied()
            .filter(|&t| was.contains(&t) || neighbours(w, t).into_iter().any(|j| was.contains(&j)))
            .chain(std::iter::once(u.home))
            .collect();
        cand.sort_unstable();
        cand.dedup();
        let walks = Walks::new(w, u.home, &cand);
        let shares = divide(u.people, guarding(u), &[], &walks.yearly(UNIT.inside));
        for (k, &t) in cand.iter().enumerate() {
            if t == u.home || shares[k] + EPS >= UNIT.guard {
                want.push((t, u.id, u.civ, shares[k], c.held.contains(&t)));
            }
        }
        if zone.len() > 1 {
            spent.insert(u.id, guarding(u));
        }
    }
    let mut held: BTreeMap<u32, Vec<(usize, f64)>> = w.units.keys().map(|&id| (id, Vec::new())).collect();
    for &(t, id, civ, share, was) in &want {
        let beaten = want.iter().any(|&(t2, id2, civ2, share2, was2)| {
            t2 == t
                && id2 != id
                && civ2 == civ
                && (share2 > share + EPS || (share2 + EPS >= share && ((was2 && !was) || (was2 == was && id2 < id))))
        });
        if !beaten {
            held.get_mut(&id).unwrap().push((t, share));
        }
    }
    for (id, tiles) in held {
        let Some(c) = w.units.get_mut(&id).and_then(|u| u.camp_mut()) else { continue };
        c.held = tiles.iter().map(|&(t, _)| t).collect();
        c.guard = tiles.iter().map(|&(_, g)| g).collect();
    }
    spent
}

/// The rest of one camp's turn, after the spread: on the labour left (less its guarding) the
/// one-shot orders, auto-forage, auto-supply (or only the line, if the switches are off), and last
/// eat.
pub(super) fn camp_turn(w: &mut World, id: u32, left: f64) {
    let civ = w.units[&id].civ;
    // Keeping its animals comes first off the labour left.
    let mut ladder = Ladder::new((left - crate::pack::keeping(w.units[&id].beasts)).max(0.0));

    // The zone held, and when it is first all held.
    let tile = w.units[&id].home;
    {
        let (size, held) = (w.units[&id].actor.territory.len(), cs(w, id).held.len());
        let beyond = held.saturating_sub(1) as u32;
        let full = size > 1 && held == size;
        let first = full && !cs(w, id).full;
        cs_mut(w, id).full = full;
        w.civs.get_mut(&civ).unwrap().army.held += beyond;
        if first {
            w.emit(Event::new(EventKind::Held, tile).civ(civ).unit(id).other(size as u32));
            w.note(id, format!("holds its zone of {size} tiles"));
        }
    }

    // With no stall stocked to feed it a turn, its pay comes first.
    let pays = w.config.exchange && (cs(w, id).auto_supply || cs(w, id).resupply);
    let eats = w.units[&id].eats();
    if pays && crate::exchange::market_end(w, &w.units[&id]).is_none_or(|(_, food)| food + EPS < eats) {
        let used = crate::exchange::pay(w, id, ladder.left);
        ladder.spend(used);
    }

    crate::pack::load(w, id);
    // The line, and whether it can feed the camp; cut by an army when it could without held ground.
    let line_now = line(w, id);
    let cut = cut_off(w, id);
    let by = if cut && !cut_by(w, id, false) { Some(cutter(w, id)) } else { None };
    {
        let u = w.units.get_mut(&id).unwrap();
        u.actor.routes = match &line_now {
            Some((p, cost, _)) if !p.is_empty() => vec![Route { to: p[p.len() - 1], path: p.clone(), cost: *cost }],
            _ => Vec::new(),
        };
    }
    if cut {
        w.civs.get_mut(&civ).unwrap().army.cut_off += 1;
    }
    if let Some(by) = by {
        w.civs.get_mut(&civ).unwrap().army.cut_by_army += 1;
        if cs(w, id).cut_by != Some(by) {
            w.emit(Event::new(EventKind::LineCut, tile).civ(civ).unit(id).other(by));
            let name = name_of(w, by);
            w.note(id, format!("its line is cut by {name}'s army"));
        }
    } else if cut && (!cs(w, id).cut || cs(w, id).cut_by.is_some()) {
        w.emit(Event::new(EventKind::CampCutOff, tile).civ(civ).unit(id));
        w.note(id, "its line is cut: it can't carry a turn's food for its warriors".to_string());
    }
    {
        let c = cs_mut(w, id);
        c.cut = cut;
        c.cut_by = by;
    }

    let need = w.units[&id].eats();
    let mut foraged = 0.0;
    let mut pillaged = 0.0;
    let mut brought = 0.0;
    let rival = rival_of(w, &w.units[&id]);

    // One-shot orders, on this turn's leftover, with the switches off or on.
    let (once_forage, once_pillage, once_supply) = {
        let c = cs(w, id);
        (c.forage, c.pillage, c.resupply)
    };
    {
        let c = cs_mut(w, id);
        c.forage = false;
        c.pillage = false;
        c.resupply = false;
    }
    if (once_forage && !rival) || (once_pillage && rival) {
        let rate = if rival { UNIT.pillage } else { UNIT.forage };
        let food = ladder.strip(w, id, room(&w.units[&id]), rate);
        if rival {
            pillaged += food;
        } else {
            foraged += food;
        }
    }
    if once_supply {
        brought += ladder.supply(w, id, room(&w.units[&id]));
    }
    // Auto-forage covers what eating needs this turn that the pack doesn't.
    if cs(w, id).auto_forage {
        let short = (need - total(&w.units[&id].store)).max(0.0);
        let rate = if rival { UNIT.pillage } else { UNIT.forage };
        let food = ladder.strip(w, id, short.min(room(&w.units[&id])), rate);
        if rival {
            pillaged += food;
        } else {
            foraged += food;
        }
    }
    // Auto-supply covers what eating needs that foraging didn't, then fills the pack.
    if cs(w, id).auto_supply {
        brought += ladder.supply(w, id, room(&w.units[&id]));
    }
    // More pay comes on the labour left.
    if pays {
        let used = crate::exchange::pay(w, id, ladder.left);
        ladder.spend(used);
    }

    w.came.insert(id, Came { foraged, pillaged, brought });
    {
        let a = &mut w.civs.get_mut(&civ).unwrap().army;
        a.foraged += foraged;
        a.pillaged += pillaged;
        a.resupplied += brought;
        if foraged > 0.0 {
            a.foraged_tiles += 1;
        }
        if pillaged > 0.0 {
            a.pillaged_tiles += 1;
        }
    }
    if brought > 0.0 {
        let people = w.units[&id].people;
        for &t in line_now.iter().flat_map(|(p, _, _)| p) {
            w.tiles[t].traffic += people;
            w.tiles[t].used = true;
        }
    }
    let (was_foraging, was_supplying) = (cs(w, id).foraging, cs(w, id).supplying);
    let (now_foraging, now_supplying) = (foraged + pillaged > 0.0, brought > 0.0);
    let at = w.at(tile);
    if now_foraging && !was_foraging {
        let kind = if pillaged > 0.0 { EventKind::CampPillaged } else { EventKind::CampForaged };
        w.emit(Event::new(kind, tile).civ(civ).unit(id));
        let verb = if pillaged > 0.0 { "pillages" } else { "forages" };
        w.note(id, format!("{verb} at {at}"));
    }
    // The store the line ends at, read off the line the step computed: the note names it when supplying
    // starts and when the store changes, and walks the stores only then.
    let drawn = line_now.as_ref().and_then(|(p, _, _)| {
        let end = p.last().copied().unwrap_or(tile);
        settle::store(w, civ, end).map(|_| end)
    });
    let drawn = if now_supplying { drawn } else { None };
    if now_supplying && !was_supplying {
        w.emit(Event::new(EventKind::CampResupplied, tile).civ(civ).unit(id));
    }
    if now_supplying && (!was_supplying || drawn != cs(w, id).supply_store) {
        let text = match drawn {
            Some(s) => supply_note(w, id, s),
            None => "its line brings food to the camp".to_string(),
        };
        w.note(id, text);
    }
    {
        let c = cs_mut(w, id);
        c.foraging = now_foraging;
        c.supplying = now_supplying;
        c.supply_store = drawn;
    }

    // Eating, from the pack in proportion to what it holds.
    let u = w.units.get_mut(&id).unwrap();
    let eaten = u.eat_by_share(need);
    let covered = total(&eaten) / need;
    let fed = total(&eaten) + EPS >= need;
    u.hungry = if fed { 0 } else { u.hungry + 1 };
    let hungry = u.hungry;
    if !fed {
        w.civs.get_mut(&civ).unwrap().army.hungry += 1;
    }
    if hungry == 1 {
        w.emit(Event::new(EventKind::CampHungry, tile).civ(civ).unit(id));
        w.note(id, format!("went hungry: its pack covered {:.0}% of its need", covered * 100.0));
    }
    cs_mut(w, id).bows = false;
    // An army hungry `FIGHT.surrender` turns in a row whose line a rival's land cuts surrenders whole,
    // before hunger takes a warrior (with fighting on, `Config.fight`). An army still on the march
    // has somewhere to go, and one fighting on its tile this turn stands, so neither does.
    let home = w.units[&id].home;
    if hungry >= FIGHT.surrender
        && w.config.fight
        && w.units[&id].camp().is_some_and(|c| c.dest.is_none())
        && !w.contested.contains(&home)
    {
        if let Some(by) = cut_by_rival(w, id) {
            if surrender(w, id, by) {
                return;
            }
        }
    }
    if hungry >= UNIT.hungry_turns {
        w.civs.get_mut(&civ).unwrap().army.starved += 1;
        disband(w, id, Some(1), true);
    }
}

/// The note a camp's line writes when it draws on store `s`: the store and its days, and each other store
/// with its days, or why it was passed over (under a turn of food, cut off).
fn supply_note(w: &World, id: u32, s: usize) -> String {
    let civ = w.units[&id].civ;
    let choice = store_choice(w, id);
    let holds = choice.iter().find(|c| c.0 == s).is_some_and(|c| c.2);
    let why = if holds {
        "the least labour of the stores that hold a turn of its food"
    } else {
        "no store holds a turn of its food: the least labour"
    };
    let days = choice.iter().find(|c| c.0 == s).and_then(|c| c.1).map_or(String::new(), |d| format!(", {d:.1} days"));
    let others: Vec<String> = choice
        .iter()
        .filter(|c| c.0 != s)
        .map(|&(o, days, holds)| {
            let name = settle::seat(w, civ, o).map_or_else(String::new, |s| s.name(w));
            match (days, holds) {
                (None, _) => format!("{name} cut off"),
                (Some(d), true) => format!("{name} {d:.1} days"),
                (Some(d), false) => format!("{name} {d:.1} days, under a turn of its food"),
            }
        })
        .collect();
    let rest = if others.is_empty() { String::new() } else { format!(" (other stores: {})", others.join(", ")) };
    format!(
        "its line brings food from {}{days}: {why}{rest}",
        settle::seat(w, civ, s).map_or_else(String::new, |x| x.name(w))
    )
}

/// The zone `tiles` (the painted ones; the camp's own may be left out) with the camp's tile, sorted.
pub(crate) fn zone_of(home: usize, tiles: &[usize]) -> Vec<usize> {
    let mut zone: Vec<usize> = tiles.iter().copied().chain(std::iter::once(home)).collect();
    zone.sort_unstable();
    zone.dedup();
    zone
}

/// The most tiles a camp's zone may have, its own included: one a warrior.
pub fn zone_cap(u: &Unit) -> usize {
    (u.people.floor() as usize).max(1)
}

/// Whether `tiles` may be camp `u`'s zone: walkable land that is no civ's capital, at most
/// `zone_cap` tiles with the camp's own, connected to it.
pub(crate) fn zone_ok(w: &World, u: &Unit, tiles: &[usize]) -> Result<Vec<usize>, String> {
    if let Some(&t) = tiles.iter().find(|&&t| t >= w.tiles.len()) {
        return Err(format!("{t} is not a tile"));
    }
    if tiles.iter().any(|&t| !walkable(w, t)) {
        return Err("a zone can only cover land a camp can walk".to_string());
    }
    if tiles.iter().any(|&t| crate::civs::alive(w).any(|c| c.capital == t)) {
        return Err("a zone can't cover a capital".to_string());
    }
    let zone = zone_of(u.home, tiles);
    if zone.len() > zone_cap(u) {
        return Err(format!("{} warriors can hold at most {} tiles", u.people, zone_cap(u)));
    }
    if !connected(w, u.home, &zone) {
        return Err("a zone must be connected to the camp".to_string());
    }
    Ok(zone)
}
