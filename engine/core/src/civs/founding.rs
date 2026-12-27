//! The founding reach and the consequences of a capital falling.

use super::Civ;
use crate::actors::Actor;
use crate::claim;
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::land::{cost_map, passable, path, steps};
use crate::market::{add, take, total};
use crate::markets::reach;
use crate::units::{self, Counters};
use crate::world::{Phase, World};
use std::collections::{BTreeMap, BTreeSet};

/// At founding, each clan going to a festival that isn't a capital's switches to the capital
/// market whose path from its home costs no more than its festival's (the cheapest, ties to the
/// lower id), and takes that path as its route, so the new markets start with the clans around
/// them; each market's traders are counted again for it. After that the clans choose as ever.
fn switch_to_capitals(w: &mut World) {
    let capitals: Vec<(u32, usize)> = w.civs.values().map(|c| (c.market, c.capital)).collect();
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let c = &w.clans[&id];
        let Some(festival) = c.market.filter(|m| !capitals.iter().any(|&(cm, _)| cm == *m)) else { continue };
        let near = cost_map(w, &[c.home], MARKET.reach_walk / 2.0, |i| passable(w, i));
        let Some(&cost) = w.markets.get(&festival).and_then(|m| near.get(&m.tile)) else { continue };
        let best = capitals
            .iter()
            .filter_map(|&(mid, tile)| near.get(&tile).filter(|&&k| k <= cost).map(|&k| (k, mid)))
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let Some((_, mid)) = best else { continue };
        let to = w.markets[&mid].tile;
        let Some((path, cost)) = path(w, c.home, to, |i| passable(w, i)) else { continue };
        let (route, walkers) = crate::markets::route(w, c, mid, path, cost);
        let c = w.clans.get_mut(&id).unwrap();
        c.market = Some(mid);
        c.walkers = walkers;
        c.routes = vec![route];
    }
    // Last turn's traders, as the clans now stand, so the next choice sees who switched.
    for m in w.markets.values_mut() {
        m.traders = w.clans.values().filter(|c| c.market == Some(m.id)).count();
    }
}

/// Founding, once, as the pre-game ends: a civ on each centre's site market (the k-th takes
/// `CIVS[k]`), clans in reach joining the nearest, a civ with no clan taking the nearest unaligned
/// one, each civ's own clan, and the phase `Choose`. Draws no random numbers.
pub fn found(w: &mut World) {
    let (centres, centre_clans) = w.end.as_ref().map(|e| (e.centres.clone(), e.clans.clone())).unwrap_or_default();
    // Each civ and its centre's clan, if the site had one.
    let mut owns: Vec<(u32, Option<u32>)> = Vec::new();
    for (k, mid) in centres.into_iter().enumerate() {
        let (Some(&(name, color)), Some(m)) = (CIVS.get(k), w.markets.get(&mid)) else { continue };
        let capital = m.tile;
        let id = w.next_id;
        w.next_id += 1;
        let civ = Civ {
            id,
            name: name.to_string(),
            color: color.to_string(),
            market: mid,
            capital,
            founded: w.turn,
            actor: Actor { store: CIV.endowment, ..Actor::new(capital, 0.0) },
            lost: 0.0,
            clan: 0,
            army: Counters::default(),
            revealed: BTreeSet::new(),
            keep: None,
            gift: LEANING.gift_default,
            posted: 0.0,
            given: 0.0,
            joined: 0,
            gifted: 0.0,
            claim: vec![capital],
            pressed: false,
            besieged: false,
            fallen: None,
            signposts: Vec::new(),
            levied: 0.0,
        };
        w.civs.insert(id, civ);
        w.emit(Event::new(EventKind::CivFounded, capital).civ(id).market(mid));
        owns.push((id, centre_clans.get(k).copied().flatten().filter(|c| w.clans.contains_key(c))));
    }

    let reaches: Vec<(u32, BTreeMap<usize, f64>)> = w.civs.values().map(|c| (c.id, reach(w, c.capital))).collect();
    let joins: Vec<(u32, u32)> = w
        .clans
        .values()
        .filter_map(|c| {
            let mut best: Option<(u32, f64)> = None;
            for (id, r) in &reaches {
                let cost = c.territory.iter().filter_map(|t| r.get(t)).copied().min_by(f64::total_cmp);
                // Civs come in id order, so only a strictly cheaper one replaces.
                if let Some(cost) = cost {
                    if best.is_none_or(|(_, b)| cost < b) {
                        best = Some((*id, cost));
                    }
                }
            }
            best.map(|(id, _)| (c.id, id))
        })
        .collect();
    for &(clan, civ) in &joins {
        let k = w.clans.get_mut(&clan).unwrap();
        k.civ = Some(civ);
        k.leaning = BTreeMap::from([(civ, LEANING.join)]);
        let name = w.civs[&civ].name.clone();
        w.note(clan, format!("joined {name} at founding: in reach of its capital"));
    }
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    for id in ids {
        let n = joins.iter().filter(|j| j.1 == id).count();
        let at = w.at(w.civs[&id].capital);
        w.note(id, format!("founded at {at} with {n} clan(s) in reach"));
    }

    let ids: Vec<u32> = w.civs.keys().copied().collect();
    for id in ids {
        if w.clans.values().any(|c| c.civ == Some(id)) {
            continue;
        }
        let capital = w.civs[&id].capital;
        let nearest = w
            .clans
            .values()
            .filter(|c| c.civ.is_none())
            .min_by_key(|c| (steps(w, c.home, capital), c.id))
            .map(|c| c.id);
        if let Some(clan) = nearest {
            let k = w.clans.get_mut(&clan).unwrap();
            k.civ = Some(id);
            k.leaning = BTreeMap::from([(id, LEANING.join)]);
        }
    }
    // Each civ's own clan: its centre's clan, whose home is the capital; for a site the top-up
    // found without one, the biggest that joined with its home in reach of the capital (ties to
    // the lower id), else its biggest. Nothing moves: the clan's festival stays where it was.
    for (id, own) in owns {
        if let Some(clan) = own {
            let k = w.clans.get_mut(&clan).unwrap();
            k.civ = Some(id);
            k.leaning = BTreeMap::from([(id, LEANING.join)]);
            w.civs.get_mut(&id).unwrap().clan = clan;
            w.note(clan, "is its civ's own clan: its home is the capital".to_string());
            continue;
        }
        let near = reach(w, w.civs[&id].capital);
        let joined = |near_only: bool| {
            w.clans
                .values()
                .filter(|c| c.civ == Some(id) && (!near_only || near.contains_key(&c.home)))
                .min_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)))
                .map(|c| c.id)
        };
        let Some(clan) = joined(true).or_else(|| joined(false)) else { continue };
        w.civs.get_mut(&id).unwrap().clan = clan;
    }
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    for id in ids {
        crate::settling::found(w, id);
    }
    // Civ clans are drawn to their capitals now, so routes are laid again; then the clans at least
    // as close to a capital switch to it.
    crate::markets::go(w);
    switch_to_capitals(w);
    // Each civ claims its first claim (or its capital alone) and raises its scout, and nothing else: its
    // army is its own to raise (`founding.md`, The start). A later civ's claim leaves an earlier one's.
    let ids: Vec<u32> = w.civs.keys().copied().collect();
    for &id in &ids {
        let claim = if claim::may_claim(w, id) { claim::first(w, id) } else { vec![w.civs[&id].capital] };
        w.civs.get_mut(&id).unwrap().claim = claim;
    }
    for id in ids {
        units::raise_scout_at_founding(w, id);
    }
    w.phase = Phase::Choose;
}

/// `civ`'s capital falls to `by`'s army (`fight.rs` finds it: a rival army on the capital and no
/// army of `civ` there). Its claim is cleared; its clans
/// go unaligned with their leanings cleared; its armies and scouts disband to the nearest clan by
/// steps; its store fills the packs of `by`'s armies on the tile in id order, and the rest is lost.
/// Its capital's market is an ordinary festival from then on (`markets::fade`). Notes both civs and
/// emits `CapitalFell`.
pub fn fall(w: &mut World, civ: u32, by: u32) {
    let capital = w.civs[&civ].capital;
    let turn = w.turn;
    {
        let c = w.civs.get_mut(&civ).unwrap();
        c.fallen = Some((turn, by));
        c.claim.clear();
        c.pressed = false;
        c.besieged = false;
    }
    crate::settle::fallen(w, civ);
    let clans: Vec<u32> = w.clans.values().filter(|k| k.civ == Some(civ)).map(|k| k.id).collect();
    for id in clans {
        let k = w.clans.get_mut(&id).unwrap();
        k.civ = None;
        k.freed = None;
        k.leaning.clear();
        w.note(id, "its civ has fallen: it is unaligned".to_string());
    }
    let units: Vec<(u32, usize)> = w.units.values().filter(|u| u.civ == civ).map(|u| (u.id, u.home)).collect();
    for (id, home) in units {
        match units::nearest_clan(w, home) {
            Some(clan) => units::give_up(w, id, clan),
            None => {
                w.units.remove(&id);
            }
        }
    }
    // The store: the taking civ's armies on the capital fill their packs in id order.
    let armies: Vec<u32> = w
        .units
        .values()
        .filter(|u| u.civ == by && u.kind() == units::UnitKind::Camp && u.home == capital)
        .map(|u| u.id)
        .collect();
    for id in armies {
        let room = (units::pack_cap(w.units[&id].people) - total(&w.units[&id].store)).max(0.0);
        let amount = room.min(total(&w.civs[&civ].store));
        let got = take(&mut w.civs.get_mut(&civ).unwrap().store, amount);
        add(&mut w.units.get_mut(&id).unwrap().store, &got);
    }
    w.civs.get_mut(&civ).unwrap().store = [0.0; N];
    w.emit(Event::new(EventKind::CapitalFell, capital).civ(civ).other(by));
    let (name, taker) = (w.civs[&civ].name.clone(), w.civs[&by].name.clone());
    let at = w.at(capital);
    w.note(civ, format!("its capital at {at} fell to {taker}'s army: no army of its own stood on it"));
    w.note(by, format!("took {name}'s capital at {at}"));
}
