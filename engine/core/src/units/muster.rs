//! Muster: how an army and a scout are raised from a civ's clans, and sent back. Raising takes one
//! person from each of the biggest clans able to give (`givers`, `take_people`); a warrior disbanded
//! goes to the civ's own clan (`home_clan`); an army given up, or surrendering to a rival's land, goes
//! whole into a clan (`give_up`, `surrender`). `units/mod.rs` keeps the types, the queries and the
//! `units` step, and re-exports these, so callers name them as before.

use super::camp::CampState;
use super::mounts::{dismount, horsemen, riders};
use super::scout::ScoutState;
use super::{name_of, pack_cap, Unit, UnitKind, UnitState, EPS};
use crate::actors::Actor;
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::land::steps;
use crate::ledger;
use crate::market::{add, take, total, Basket};
use crate::settle;
use crate::world::World;
use serde::Serialize;

impl Unit {
    /// Takes `k` people (at most all) from the unit, an army's from every kind in proportion. Returns
    /// what came off each kind (a scout's as warriors). Every loss of an army's people
    /// goes through here or `take_kind`, so its stack sums to its people.
    pub fn take_people(&mut self, k: f64) -> [f64; Fighter::ALL.len()] {
        let people = self.actor.people;
        let k = k.clamp(0.0, people);
        let out = match &mut self.state {
            UnitState::Camp(c) if people > EPS => {
                let out = c.stack.map(|s| s * k / people);
                for (s, o) in c.stack.iter_mut().zip(out) {
                    *s = (*s - o).max(0.0);
                }
                out
            }
            _ => {
                let mut scouts = [0.0; Fighter::ALL.len()];
                scouts[Fighter::Warriors.index()] = k;
                scouts
            }
        };
        self.actor.people = (people - k).max(0.0);
        out
    }

    /// Takes `k` people of kind `f` (at most all of it) from an army. Returns how many.
    pub fn take_kind(&mut self, f: Fighter, k: f64) -> f64 {
        let Some(c) = self.camp_mut() else { return self.take_people(k)[0] };
        let k = k.clamp(0.0, c.stack[f.index()]);
        c.stack[f.index()] -= k;
        self.actor.people = (self.actor.people - k).max(0.0);
        k
    }

    /// Adds `k` people of kind `f` (an army's stack; other units' people alone).
    pub fn add_people(&mut self, f: Fighter, k: f64) {
        self.actor.people += k;
        if let Some(c) = self.camp_mut() {
            c.stack[f.index()] += k;
        }
    }
}

/// The clans of `civ` that can give a person, biggest first (ties to the lower id).
pub fn givers(w: &World, civ: u32) -> Vec<u32> {
    let mut ids: Vec<u32> =
        w.clans.values().filter(|c| c.civ == Some(civ) && c.people >= UNIT.min_clan).map(|c| c.id).collect();
    ids.sort_by(|a, b| w.clans[b].people.total_cmp(&w.clans[a].people).then(a.cmp(b)));
    ids
}

/// The clans a unit raised at `civ`'s store on `store` comes from: its `givers` that go to that
/// store's market, in their order.
pub fn givers_at(w: &World, civ: u32, store: usize) -> Vec<u32> {
    let market = settle::store(w, civ, store).and_then(|s| s.market);
    givers(w, civ).into_iter().filter(|id| market.is_some() && w.clans[id].market == market).collect()
}

/// The store a raise draws on, by its tile: the one army `into`'s line ends at, else the store on
/// `at`, else the capital. `Err` when `at` is no store of the civ, or the army has no line.
pub fn raise_store(w: &World, civ: u32, into: Option<u32>, at: Option<usize>) -> Result<usize, String> {
    let c = w.civs.get(&civ).ok_or_else(|| format!("{civ} is not a civ"))?;
    if let Some(id) = into {
        return super::line::store_of(w, id).ok_or_else(|| "its line is cut: raise at a store".to_string());
    }
    match at {
        None => Ok(c.capital),
        Some(t) if settle::store(w, civ, t).is_some() => Ok(t),
        Some(_) => Err("raise at a store: your capital or a settlement of yours".to_string()),
    }
}

/// How many of `n` people `civ`'s store on `store` can raise: one from each clan at its market able
/// to give, their packs filled from it. `Err` says what is short.
pub fn can_raise(w: &World, civ: u32, n: u32, store: usize) -> Result<Vec<u32>, String> {
    let from: Vec<u32> = givers_at(w, civ, store).into_iter().take(n as usize).collect();
    let capital = settle::seat(w, civ, store).is_some_and(|s| s.settlement.is_none());
    if from.is_empty() {
        return Err(if capital {
            "no clan has a person to spare".to_string()
        } else {
            "no clan at that settlement's market has a person to spare".to_string()
        });
    }
    filled(w, civ, pack_cap(from.len() as f64), store)?;
    Ok(from)
}

/// `Ok` where `civ`'s store on `store` holds `need` food, the packs of those raised there.
fn filled(w: &World, civ: u32, need: f64, store: usize) -> Result<(), String> {
    if settle::store(w, civ, store).map_or(0.0, |s| total(&s.store)) + EPS >= need {
        return Ok(());
    }
    let capital = settle::seat(w, civ, store).is_some_and(|s| s.settlement.is_none());
    Err(if capital {
        "the store can't fill their packs".to_string()
    } else {
        "that settlement's store can't fill their packs".to_string()
    })
}

/// The food the packs of `k` people of `fighter` take.
fn packs(fighter: Fighter, k: f64) -> f64 {
    pack_cap(k * fighter.rules().eats)
}

/// The clans up to `n` of `fighter` would come from at `civ`'s store on `store`: a horseman from a clan
/// that can mount him (`mounts::riders`), anyone else as `can_raise`. `Err` says what is short.
pub fn can_raise_fighter(w: &World, civ: u32, n: u32, fighter: Fighter, store: usize) -> Result<Vec<u32>, String> {
    if fighter != Fighter::Horsemen {
        return can_raise(w, civ, n, store);
    }
    let from = riders(w, civ, n, store)?;
    filled(w, civ, packs(fighter, from.len() as f64), store)?;
    Ok(from)
}

/// The clan a disbanded warrior goes to: the civ's own, else its biggest.
fn home_clan(w: &World, civ: u32) -> Option<u32> {
    crate::civs::own_clan(w, civ)
}

/// Adds `k` people of `fighter` (each with the pack share taken from the store) to `civ`'s army
/// `into`, or to a new army at the store on `capital` with none. The people have already been taken
/// from their clans.
fn join(w: &mut World, civ: u32, k: f64, pack: Basket, fighter: Fighter, into: Option<u32>, capital: usize) -> u32 {
    let existing = into.filter(|id| w.units.get(id).is_some_and(|u| u.civ == civ && u.camp().is_some()));
    let id = match existing {
        Some(id) => {
            let u = w.units.get_mut(&id).unwrap();
            u.add_people(fighter, k);
            add(&mut u.store, &pack);
            id
        }
        None => {
            let id = w.next_id;
            w.next_id += 1;
            let mut actor = Actor::new(capital, 0.0);
            actor.store = pack;
            let mut unit = Unit {
                id,
                civ,
                actor,
                banked: 0.0,
                hungry: 0,
                state: UnitState::Camp(CampState::new(capital, [0.0; Fighter::ALL.len()])),
                traded: None,
                stall: None,
            };
            unit.add_people(fighter, k);
            w.units.insert(id, unit);
            w.civs.get_mut(&civ).unwrap().army.raised += 1;
            id
        }
    };
    let kind = if existing.is_some() { EventKind::WarriorsRaised } else { EventKind::CampRaised };
    let tile = w.units[&id].home;
    w.emit(Event::new(kind, tile).civ(civ).unit(id));
    let name = fighter.rules().name;
    let text = if existing.is_some() {
        format!("raised {k:.0} more {name}: {:.0} in its army", w.units[&id].people)
    } else {
        format!("raised at {} with {k:.0} {name} from its clans", w.at(tile))
    };
    w.note(id, text);
    id
}

/// Makes an empty camp at `civ`'s capital, with no people and no pack, for a staged army to be
/// placed in (`Stage::army`): as `join` makes one, but takes nobody from the clans and emits nothing.
pub(crate) fn make_camp(w: &mut World, civ: u32) -> u32 {
    let capital = w.civs[&civ].capital;
    let id = w.next_id;
    w.next_id += 1;
    let unit = Unit {
        id,
        civ,
        actor: Actor::new(capital, 0.0),
        banked: 0.0,
        hungry: 0,
        state: UnitState::Camp(CampState::new(capital, [0.0; Fighter::ALL.len()])),
        traded: None,
        stall: None,
    };
    w.units.insert(id, unit);
    w.civs.get_mut(&civ).unwrap().army.raised += 1;
    id
}

/// Takes `n` people from the civ's clans, one from each in turn, biggest first; round again when
/// there are fewer clans. Returns how many were taken.
pub(crate) fn take_people(w: &mut World, civ: u32, n: u32) -> f64 {
    let mut k = 0.0;
    let mut given: Vec<u32> = Vec::new();
    for _ in 0..n {
        let able = givers(w, civ);
        let Some(&clan) = able.iter().find(|c| !given.contains(c)).or(able.first()) else { break };
        if given.len() >= able.len() {
            given.clear();
        }
        given.push(clan);
        w.clans.get_mut(&clan).unwrap().people -= 1.0;
        k += 1.0;
    }
    k
}

/// Founding's scout: `SCOUT.people` people from the civ's clans, at the capital, its pack from the
/// store after the camp's. It is made with or without an army.
pub fn raise_scout_at_founding(w: &mut World, civ: u32) {
    let k = take_people(w, civ, SCOUT.people);
    if k == 0.0 {
        return;
    }
    let capital = w.civs[&civ].capital;
    make_scout(w, civ, k, capital);
}

/// Makes a scout of `k` people (already taken from their clans) at `civ`'s store on `capital`, its
/// pack from that store. Returns its id.
fn make_scout(w: &mut World, civ: u32, k: f64, capital: usize) -> u32 {
    let pack =
        ledger::with(w, civ, capital, ledger::Cause::Raises, |a| take(&mut a.store, pack_cap(k))).unwrap_or_default();
    let mut actor = Actor::new(capital, k);
    actor.store = pack;
    let id = w.next_id;
    w.next_id += 1;
    let unit = Unit {
        id,
        civ,
        actor,
        banked: 0.0,
        hungry: 0,
        state: UnitState::Scout(ScoutState::new()),
        traded: None,
        stall: None,
    };
    w.units.insert(id, unit);
    id
}

/// Raises a scout of up to `n` people for `civ` at its store on `at` (the capital with none): one
/// person from each of the `n` biggest clans at that store's market able to give, their pack from
/// it. A civ may have any number of scouts. Returns how many people it has.
pub fn raise_scout(w: &mut World, civ: u32, n: u32, at: Option<usize>) -> Result<u32, String> {
    let store = raise_store(w, civ, None, at)?;
    let from = can_raise(w, civ, n, store)?;
    let k = from.len() as f64;
    let name = name_of(w, civ);
    for id in &from {
        w.clans.get_mut(id).unwrap().people -= 1.0;
        w.note(*id, format!("gave a person to {name}'s scout"));
    }
    let id = make_scout(w, civ, k, store);
    let tile = w.units[&id].home;
    w.emit(Event::new(EventKind::ScoutRaised, tile).civ(civ).unit(id));
    w.note(id, format!("raised at {} with {k:.0} people from its clans", w.at(tile)));
    Ok(from.len() as u32)
}

/// The clan nearest tile `tile` by steps, of any civ (ties to the lower id).
pub fn nearest_clan(w: &World, tile: usize) -> Option<u32> {
    w.clans.values().min_by_key(|k| (steps(w, tile, k.home), k.id)).map(|k| k.id)
}

/// Moves all of unit `id`'s people and its pack into clan `clan`, and removes the unit. It is no
/// fall: the people are the clan's again.
pub fn give_up(w: &mut World, id: u32, clan: u32) {
    let Some(u) = w.units.remove(&id) else { return };
    dismount(w, clan, horsemen(&u));
    if let Some(k) = w.clans.get_mut(&clan) {
        k.people += u.people;
        k.actor.store[ANIMALS] += u.beasts;
        if w.config.exchange {
            let held = k.store;
            k.actor.lots.arrive(&held, &u.store, &u.lots);
        }
        add(&mut k.store, &u.store);
    }
}

/// Army `id` surrenders to civ `by`, whose land cuts its line (`line::cut_by_rival`): its people and
/// pack join `by`'s clan nearest its tile by steps (ties to the lower id). Counted in its civ's
/// `surrendered`, and noted on both civs and the clan. False, and nothing changes, when `by` has no
/// clan to take them.
pub fn surrender(w: &mut World, id: u32, by: u32) -> bool {
    let Some(u) = w.units.get(&id) else { return false };
    let (civ, tile, people) = (u.civ, u.home, u.people);
    let Some(clan) =
        w.clans.values().filter(|k| k.civ == Some(by)).min_by_key(|k| (steps(w, tile, k.home), k.id)).map(|k| k.id)
    else {
        return false;
    };
    give_up(w, id, clan);
    w.civs.get_mut(&civ).unwrap().army.surrendered += 1;
    w.emit(Event::new(EventKind::ArmySurrendered, tile).civ(civ).other(by).unit(id).clan(clan).amount(people));
    let (name, taker) = (name_of(w, civ), name_of(w, by));
    let at = w.at(tile);
    w.note(civ, format!("its army at {at} surrendered to {taker}: {people:.1} people went to its clan {clan}"));
    w.note(by, format!("{name}'s army at {at} surrendered: {people:.1} people joined clan {clan}"));
    w.note(clan, format!("took in {people:.1} people of {name}'s army at {at}"));
    true
}

/// Raises up to `n` of `fighter` for `civ`, into army `into` or a new one at its store on `at` (the
/// capital with none): one person from each of the `n` clans `can_raise_fighter` names, each with his
/// share of the pack from that store, and a horseman with his mount from that clan's herd. An army is added to from the
/// store its line ends at. Archers make their bows on the army they join or make: it marches nothing
/// the turn they are raised (`CampState.bows`). Returns how many.
pub fn raise(
    w: &mut World,
    civ: u32,
    n: u32,
    fighter: Fighter,
    into: Option<u32>,
    at: Option<usize>,
) -> Result<u32, String> {
    let store = raise_store(w, civ, into, at)?;
    let from = can_raise_fighter(w, civ, n, fighter, store)?;
    let k = from.len() as f64;
    let name = name_of(w, civ);
    for id in &from {
        let clan = w.clans.get_mut(id).unwrap();
        clan.people -= 1.0;
        if fighter == Fighter::Horsemen {
            clan.actor.store[ANIMALS] -= PACK.mount;
            w.note(*id, format!("gave a person and an animal to {name}'s horsemen"));
        } else {
            w.note(*id, format!("gave a person to {name}'s warriors"));
        }
    }
    let pack = ledger::with(w, civ, store, ledger::Cause::Raises, |a| take(&mut a.store, packs(fighter, k)))
        .unwrap_or_default();
    let id = join(w, civ, k, pack, fighter, into, store);
    arm(w, civ, store, id, k, fighter == Fighter::Warriors);
    if fighter == Fighter::Archers {
        w.units.get_mut(&id).unwrap().camp_mut().expect("an army").bows = true;
        let tile = w.units[&id].home;
        w.emit(Event::new(EventKind::ArchersRaised, tile).civ(civ).unit(id));
        w.note(id, format!("{k:.0} archers raised: its bows take this turn's labour"));
    }
    if fighter == Fighter::Horsemen {
        let tile = w.units[&id].home;
        w.emit(Event::new(EventKind::HorsemenRaised, tile).civ(civ).unit(id));
    }
    Ok(from.len() as u32)
}

/// The people of `k` raised that the obsidian `s` holds arms: each warrior takes `ARMS.each` of it
/// while it lasts, and it is used up.
fn blades(s: &mut Basket, k: f64, warriors: bool) -> f64 {
    let mut armed = 0.0;
    for g in (0..N).filter(|&g| warriors && GOOD[g].uses == Use::Arms) {
        let more = (s[g] / ARMS.each).min(k - armed);
        s[g] -= more * ARMS.each;
        armed += more;
    }
    armed
}

/// The armed share of `people`, `k` of them just raised with `armed` of those armed, whose share before
/// was `before`: its armed people over all its people.
fn share_armed(people: f64, k: f64, before: f64, armed: f64) -> f64 {
    if people > 0.0 {
        ((people - k).max(0.0) * before + armed) / people
    } else {
        0.0
    }
}

/// Arms the `k` people just raised into army `id` from `civ`'s store on `store` (`blades`).
fn arm(w: &mut World, civ: u32, store: usize, id: u32, k: f64, warriors: bool) {
    let Some(armed) = ledger::with(w, civ, store, ledger::Cause::Raises, |a| blades(&mut a.store, k, warriors)) else {
        return;
    };
    let u = w.units.get_mut(&id).unwrap();
    let people = u.people;
    let c = u.camp_mut().expect("an army");
    c.armed = share_armed(people, k, c.armed, armed);
    if armed > 0.0 {
        w.note(id, format!("{armed:.1} of its {k:.0} new warriors took obsidian blades from the store"));
    }
}

/// What a raise would add to an army's strength, its attack and defence, before it is ordered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct RaiseAdds {
    /// The people it would raise.
    pub people: f64,
    /// Those the store's obsidian would arm.
    pub armed: f64,
    pub attack: f64,
    pub defence: f64,
    /// The part of `attack` and `defence` the obsidian adds.
    pub obsidian_attack: f64,
    pub obsidian_defence: f64,
}

/// What `raise` with the same arguments would add to the army's strength (`fight::total_might`, so
/// entrenchment is left out): the strength after less the strength before, since `armed` is a share of
/// the whole army. `Err` as `raise`.
pub fn raise_adds(
    w: &World,
    civ: u32,
    n: u32,
    fighter: Fighter,
    into: Option<u32>,
    at: Option<usize>,
) -> Result<RaiseAdds, String> {
    let store = raise_store(w, civ, into, at)?;
    let from = can_raise_fighter(w, civ, n, fighter, store)?;
    let k = from.len() as f64;
    let mut held = settle::store(w, civ, store).map(|s| s.store).unwrap_or_default();
    let armed = blades(&mut held, k, fighter == Fighter::Warriors);
    let existing = into.and_then(|id| w.units.get(&id)).filter(|u| u.civ == civ && u.camp().is_some());
    let before = existing.map_or((0.0, 0.0), super::fight::total_might);
    let after = |armed: f64| {
        let mut u = existing.cloned().unwrap_or_else(|| Unit {
            id: 0,
            civ,
            actor: Actor::new(store, 0.0),
            banked: 0.0,
            hungry: 0,
            state: UnitState::Camp(CampState::new(store, [0.0; Fighter::ALL.len()])),
            traded: None,
            stall: None,
        });
        u.add_people(fighter, k);
        let people = u.people;
        let c = u.camp_mut().expect("an army");
        c.armed = share_armed(people, k, c.armed, armed);
        super::fight::total_might(&u)
    };
    let (with, without) = (after(armed), after(0.0));
    Ok(RaiseAdds {
        people: k,
        armed,
        attack: with.0 - before.0,
        defence: with.1 - before.1,
        obsidian_attack: with.0 - without.0,
        obsidian_defence: with.1 - without.1,
    })
}

/// Sends `n` of camp `id`'s people (all with `None`) back to its civ's own clan, with their share of
/// the pack: of kind `fighter` (all of it with `n` none), else of every kind in proportion. With no
/// clan to take them they are lost. All of them removes the camp. `starved` picks the event and, if
/// it empties the camp, counts it lost.
pub fn disband(w: &mut World, id: u32, n: Option<u32>, starved: bool) {
    disband_kind(w, id, n, None, starved);
}

/// As `disband`, of kind `fighter` when it names one.
pub fn disband_kind(w: &mut World, id: u32, n: Option<u32>, fighter: Option<Fighter>, starved: bool) {
    let Some((civ, was)) = w.units.get(&id).map(|u| (u.civ, u.kind())) else { return };
    let people = w.units[&id].people;
    let of = match (fighter, w.units[&id].camp()) {
        (Some(f), Some(c)) => c.stack[f.index()],
        _ => people,
    };
    let k = n.map_or(of, |n| f64::from(n).min(of));
    if k <= 0.0 {
        return;
    }
    let tile = w.units[&id].home;
    let amount = total(&w.units[&id].store) * k / people;
    let mut share = take(&mut w.units.get_mut(&id).unwrap().store, amount);
    // The pack's wares leave in the same proportion, with their lots.
    for g in (0..N).filter(|&g| !GOOD[g].eaten) {
        let pack = &mut w.units.get_mut(&id).unwrap().store;
        share[g] = pack[g] * k / people;
        pack[g] -= share[g];
    }
    // Those who leave take their share of the animals, and the riders among them their mounts.
    let mounted = horsemen(&w.units[&id]);
    let beasts = w.units[&id].beasts * k / people;
    {
        let u = w.units.get_mut(&id).unwrap();
        u.actor.beasts -= beasts;
        match fighter {
            Some(f) => {
                u.take_kind(f, k);
            }
            None => {
                u.take_people(k);
            }
        }
    }
    let dismounted = mounted - horsemen(&w.units[&id]);
    let clan = home_clan(w, civ);
    if let Some(clan) = clan {
        dismount(w, clan, dismounted);
    }
    if let Some(c) = clan.and_then(|id| w.clans.get_mut(&id)) {
        c.people += k;
        c.actor.store[ANIMALS] += beasts;
        if w.config.exchange {
            let (held, lots) = (c.store, w.units[&id].lots.clone());
            c.actor.lots.arrive(&held, &share, &lots);
        }
        add(&mut c.store, &share);
    }
    if k + EPS >= people {
        w.units.remove(&id);
        if starved && was == UnitKind::Camp {
            w.civs.get_mut(&civ).unwrap().army.lost += 1;
        }
    }
    let kind = if starved { EventKind::WarriorsStarved } else { EventKind::WarriorsDisbanded };
    let left = if k + EPS >= people { 0.0 } else { people - k };
    w.emit(Event::new(kind, tile).civ(civ).unit(id).clan(clan).amount(starved.then_some(left)));
    let home = clan.map_or_else(|| "they are lost".to_string(), |c| format!("they rejoin clan {c}"));
    let who = match fighter {
        Some(f) => f.rules().name,
        None => "warrior(s)",
    };
    let mounts = if fighter.is_none() && dismounted > EPS {
        format!(", {dismounted:.1} of them horsemen with their mounts")
    } else {
        String::new()
    };
    let text = if starved {
        format!("lost {k:.0} {who}{mounts} to hunger; {home}")
    } else {
        format!("sent {k:.0} {who}{mounts} back; {home}")
    };
    w.note(id, text);
}
