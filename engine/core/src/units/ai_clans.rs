//! The planner's clans: which clans an army goes to win and which it goes to defend. A clan is won
//! by an army alone on its home at the end of a turn (`won.rs`): at once when it is unaligned, in two
//! turns when it is a rival's. So the civ's armies are sent each to one home, and a small party,
//! which lives off the land, is raised for a home no army is near.
//!
//! A home is a *target*: the unaligned clans living there, a rival's, and the civ's own that a rival
//! army stands on or marches to (or that a rival freed on the civ's land). Each army weighs the
//! targets it can walk to on its pack: the people it would win (or defend, `PLAN.defend` times over),
//! against the turns it walks and waits. Armies and targets are paired best first, so no two armies
//! go to one home.

use std::collections::{BTreeMap, BTreeSet};

use super::ai::{armed, feeds_one_more, mouths, stored, Decision, Give};
use super::line::ring;
use super::paths::within_turns;
use super::{camp, fight, pack_cap, UnitKind, EPS};
use crate::civs;
use crate::claim;
use crate::data::*;
use crate::land::{neighbours, steps};
use crate::market::total;
use crate::orders::Order;
use crate::settle;
use crate::world::World;

/// What an army goes to a home for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Aim {
    /// Unaligned clans: they join at once.
    Take,
    /// A rival's clans: the first turn frees them, the second wins them.
    Free,
    /// The civ's own, a rival army on or marching to them.
    Defend,
    /// A clan a rival freed on the civ's land: the civ's army wins it back once the rival leaves.
    Back,
}

/// An army's errand: the home it goes to, the clan it is for, and why.
#[derive(Clone, Debug)]
pub(super) struct Mission {
    pub tile: usize,
    pub clan: u32,
    pub aim: Aim,
    /// People the errand wins or saves, before the defend weight.
    pub people: f64,
    /// Turns it walks.
    pub walk: u32,
    /// Its worth: people over the turns it takes.
    pub score: f64,
}

impl Mission {
    /// The reason an army carries the order: the clan, its people and what it is for.
    pub(super) fn why(&self, w: &World) -> String {
        let at = w.at(self.tile);
        let (clan, people) = (self.clan, self.people);
        let go = if self.walk == 0 { "stands on" } else { "goes to" };
        match self.aim {
            Aim::Take => format!("{go} clan {clan} at {at}: wins its {people:.1} people, who have no civ"),
            Aim::Free => {
                format!("{go} clan {clan} at {at}: frees a rival's {people:.1} people, and wins them next turn")
            }
            Aim::Defend => format!("{go} clan {clan} at {at}: a rival army threatens its {people:.1} people"),
            Aim::Back => {
                format!("{go} clan {clan} at {at}: a rival freed its {people:.1} people, and it wins them back")
            }
        }
    }
}

/// One home and who lives there.
struct Target {
    tile: usize,
    /// The biggest clan of each kind there: unaligned, a rival's, the civ's own to defend.
    take: Option<(u32, f64)>,
    free: Option<(u32, f64)>,
    save: Option<(u32, f64)>,
    back: Option<(u32, f64)>,
    /// A rival army stands on the home.
    held: bool,
    /// The strength of the rival armies on the home or marching to it.
    contested: f64,
    /// The strength of the rival armies within `PLAN.answer` steps of the home.
    answer: f64,
}

fn bigger(slot: &mut Option<(u32, f64)>, id: u32, people: f64, sum: &mut f64) {
    *sum += people;
    if slot.is_none_or(|(_, p)| people > p) {
        *slot = Some((id, people));
    }
}

/// What the civ's planning weighs over a turn: the targets and its ring, found once.
pub(super) struct Weighed {
    ts: Vec<Target>,
    /// The civ's ring, found when first read.
    ring: std::cell::OnceCell<BTreeMap<usize, f64>>,
    civ: u32,
}

/// The targets and the ring of `civ` for this turn, found once.
pub(super) fn weighed(w: &World, civ: u32) -> Weighed {
    Weighed { ts: targets(w, civ), ring: Default::default(), civ }
}

/// The homes of clans not the civ's, and the civ's own that are under threat, by tile.
fn targets(w: &World, civ: u32) -> Vec<Target> {
    let capitals: Vec<usize> = civs::alive(w).map(|c| c.capital).collect();
    let foes: Vec<&super::Unit> =
        w.units.values().filter(|o| o.civ != civ && o.camp().is_some() && o.people > EPS).collect();
    let mut out: Vec<Target> = Vec::new();
    let mut sums: Vec<[f64; 4]> = Vec::new();
    for k in w.clans.values() {
        if capitals.contains(&k.home) {
            continue;
        }
        let aim = match k.civ {
            None => 0,
            Some(c) if c != civ => 1,
            _ => 2,
        };
        let mine_lost = k.civ.is_none() && k.freed.is_some_and(|f| f != civ) && civs::tile_civ(w, k.home) == Some(civ);
        let threatened = k.civ == Some(civ) && foes.iter().any(|o| o.home == k.home || o.dest() == Some(k.home));
        if aim == 2 && !threatened {
            continue;
        }
        let i = match out.iter().position(|t| t.tile == k.home) {
            Some(i) => i,
            None => {
                let strength = |f: &dyn Fn(&super::Unit) -> bool| -> f64 {
                    foes.iter().filter(|o| f(o)).map(|o| o.people * fight::might(o).1).sum()
                };
                out.push(Target {
                    tile: k.home,
                    take: None,
                    free: None,
                    save: None,
                    back: None,
                    held: foes.iter().any(|o| o.home == k.home),
                    contested: strength(&|o| o.home == k.home || o.dest() == Some(k.home)),
                    answer: 0.0,
                });
                sums.push([0.0; 4]);
                out.len() - 1
            }
        };
        let t = &mut out[i];
        let s = &mut sums[i];
        if mine_lost {
            bigger(&mut t.back, k.id, k.people, &mut s[3]);
        } else if aim == 2 && threatened {
            bigger(&mut t.save, k.id, k.people, &mut s[2]);
        } else if aim == 0 {
            bigger(&mut t.take, k.id, k.people, &mut s[0]);
        } else if aim == 1 {
            bigger(&mut t.free, k.id, k.people, &mut s[1]);
        }
    }
    // A slot holds its biggest clan; the worth is the sum, kept in the people of the slot's first.
    for (t, s) in out.iter_mut().zip(sums) {
        if let Some(x) = &mut t.take {
            x.1 = s[0];
        }
        if let Some(x) = &mut t.free {
            x.1 = s[1];
        }
        if let Some(x) = &mut t.save {
            x.1 = s[2];
        }
        if let Some(x) = &mut t.back {
            x.1 = s[3];
        }
    }
    out.retain(|t| t.take.is_some() || t.free.is_some() || t.save.is_some() || t.back.is_some());
    for t in out.iter_mut().filter(|t| t.free.is_some()) {
        t.answer =
            foes.iter().filter(|o| steps(w, o.home, t.tile) <= PLAN.answer).map(|o| o.people * fight::might(o).1).sum();
    }
    out
}

/// What an army of `strength` weighs at `t` from `from` (where it walks by `walk` turns), or `None`:
/// the aim that serves most there, the clan and the score. `None` when it can't go: the rivals there
/// outweigh it, or a rival's home with armies near enough to answer in the two turns it takes.
fn weigh(t: &Target, strength: f64, walk: u32) -> Option<Mission> {
    let thr = if t.held { PLAN.edge } else { 1.0 };
    if strength + EPS < thr * t.contested {
        return None;
    }
    let mut best: Option<Mission> = None;
    let mut consider = |aim: Aim, (clan, people): (u32, f64), weight: f64, dwell: u32| {
        let score = weight * people / (walk + dwell) as f64;
        if best.as_ref().is_none_or(|b| score > b.score) {
            best = Some(Mission { tile: t.tile, clan, aim, people, walk, score });
        }
    };
    if let Some(x) = t.save {
        consider(Aim::Defend, x, PLAN.defend, 1);
    }
    if let Some(x) = t.back {
        consider(Aim::Back, x, PLAN.defend, 1);
    }
    if let Some(x) = t.take {
        consider(Aim::Take, x, 1.0, 1);
    }
    if let Some(x) = t.free.filter(|_| strength + EPS >= PLAN.edge * t.answer) {
        consider(Aim::Free, x, 1.0, 2);
    }
    best
}

/// One army's weighed errands, best first: the army `id`, standing on `from` with `people` and the
/// strength `strength`, a `party` when it is small enough to live off the land (else it keeps to
/// where its line feeds it), `main` when it is the army that holds the capital (it goes only to a
/// home within `PLAN.sortie` steps of the capital). `sticks` is the home it already goes to.
#[allow(clippy::too_many_arguments)]
fn errands(
    w: &World,
    civ: u32,
    ts: &[Target],
    from: usize,
    strength: f64,
    party: bool,
    main: bool,
    sticks: Option<usize>,
    pack: f64,
    wt: &Weighed,
) -> Vec<Mission> {
    let capital = w.civs[&civ].capital;
    // One search from the army finds every home it can walk to on its pack, short of `PLAN.low` turns
    // of it, and the days each takes.
    let trek = (pack - PLAN.low).floor().max(0.0) as u32;
    let reach = within_turns(w, from, trek.max(1));
    // A larger army goes only where its line feeds it.
    let fed = |t: &Target| {
        let ring = wt.ring.get_or_init(|| ring(w, wt.civ));
        ring.get(&t.tile).is_some_and(|&share| share <= PLAN.reach)
    };
    let mut out = Vec::new();
    for t in ts {
        if main && t.save.is_none() && t.back.is_none() && steps(w, capital, t.tile) > PLAN.sortie {
            continue;
        }
        let Some(&days) = reach.get(&t.tile) else { continue };
        let walk = (days / UNIT.labour - 1e-6).ceil().max(0.0) as u32;
        if !party && !fed(t) && t.save.is_none() && t.back.is_none() {
            continue;
        }
        if let Some(mut m) = weigh(t, strength, walk) {
            if sticks == Some(t.tile) {
                m.score *= PLAN.stick;
            }
            if m.score + EPS >= PLAN.worth {
                out.push(m);
            }
        }
    }
    out.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.tile.cmp(&b.tile)));
    out
}

/// The turns of its eating an army's pack holds.
fn pack_turns(u: &super::Unit) -> f64 {
    total(&u.store) / (u.people.max(EPS) * UNIT.food)
}

/// The armies the civ may send: each camp that isn't hungry nor cut off from its store by a rival.
fn free_armies(w: &World, civ: u32) -> Vec<u32> {
    w.units
        .values()
        .filter(|u| u.civ == civ && u.camp().is_some_and(|c| c.cut_by.is_none()) && u.hungry == 0)
        .map(|u| u.id)
        .collect()
}

/// The errand each of `civ`'s free armies goes on: the weighed errands of every army, paired best
/// first, an army to one home and a home to one army.
pub(super) fn missions(w: &World, civ: u32, wt: &Weighed) -> BTreeMap<u32, Mission> {
    let ts = &wt.ts;
    if ts.is_empty() {
        return BTreeMap::new();
    }
    let main = camp(w, civ).map(|u| u.id);
    let mut out = BTreeMap::new();
    let mut used = BTreeSet::new();
    let mut pairs: Vec<(f64, u32, Mission)> = Vec::new();
    for id in free_armies(w, civ) {
        let u = &w.units[&id];
        let strength = u.people * fight::might(u).0;
        let party = u.people <= PLAN.party + EPS;
        let sticks = u.dest().or(Some(u.home));
        for m in errands(w, civ, ts, u.home, strength, party, main == Some(id), sticks, pack_turns(u), wt) {
            pairs.push((m.score, id, m));
        }
    }
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.tile.cmp(&b.2.tile)));
    for (_, id, m) in pairs {
        if out.contains_key(&id) || used.contains(&m.tile) {
            continue;
        }
        used.insert(m.tile);
        out.insert(id, m);
    }
    out
}

/// A new party of one warrior: where to raise it and the errand it would go on. The best errand,
/// from the civ's stores, of a home no army has: the store the walk is shortest from. `None` while
/// the civ has `PLAN.parties` armies' worth of parties, an army with no errand, or nothing worth it.
pub(super) fn party(
    w: &World,
    civ: u32,
    wt: &Weighed,
    taken: &BTreeMap<u32, Mission>,
    stores: &[usize],
) -> Option<(usize, Mission)> {
    let armies: Vec<u32> =
        w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp).map(|u| u.id).collect();
    let main = camp(w, civ)?.id;
    let parties = armies.iter().filter(|&&id| id != main).count();
    if parties >= PLAN.parties || armies.iter().any(|&id| id != main && !taken.contains_key(&id)) {
        return None;
    }
    let skip: BTreeSet<usize> = taken.values().map(|m| m.tile).collect();
    let ts = &wt.ts;
    let mut best: Option<(usize, Mission)> = None;
    for &s in stores {
        for m in errands(w, civ, ts, s, 1.0, true, false, None, CARRY.warrior.pack, wt) {
            if skip.contains(&m.tile) {
                continue;
            }
            if best.as_ref().is_none_or(|(_, b)| m.score > b.score) {
                best = Some((s, m));
            }
            break;
        }
    }
    best
}

/// A new party of one warrior for a clan no army goes to (`ai_clans::party`), raised at the store the
/// walk is shortest from, when the civ can feed it and its armies stay under `PLAN.army` of its
/// people. Whether it raised one.
pub(super) fn raise_party(
    w: &mut World,
    civ: u32,
    wt: &Weighed,
    missions: &std::collections::BTreeMap<u32, Mission>,
    give: Give,
) -> bool {
    let people: f64 = w.clans.values().filter(|k| k.civ == Some(civ)).map(|k| k.people).sum();
    if armed(w, civ) + 1.0 > PLAN.army * (people + armed(w, civ)) + EPS || stored(w, civ) + EPS < mouths(w, civ) {
        return false;
    }
    let stores: Vec<usize> =
        settle::roots(w, civ).into_iter().filter(|&s| feeds_one_more(w, civ, pack_cap(1.0), s)).collect();
    let Some((store, m)) = party(w, civ, wt, missions, &stores) else { return false };
    let capital = w.civs[&civ].capital;
    let order = Order::Raise {
        n: 1,
        kind: UnitKind::Camp,
        fighter: Fighter::Warriors,
        into: None,
        at: (store != capital).then_some(store),
    };
    let was = w.units.len();
    let _ = give(w, civ, Decision::Order(order));
    let raised = w.units.len() > was;
    if raised {
        let text = format!("raised at {}: a party for clan {} at {}", w.at(store), m.clan, w.at(m.tile));
        if let Some(id) = w.units.keys().next_back().copied() {
            w.note(id, text);
        }
    }
    raised
}

/// The army that holds `civ`'s capital while a rival army is within `PLAN.guard` steps of it: the
/// largest of its armies on the capital, else the one nearest it (ties to the lower id). `None` while
/// no rival army is near. A capital no army stands on falls to whoever walks onto it.
pub(super) fn holder(w: &World, civ: u32) -> Option<u32> {
    let capital = w.civs[&civ].capital;
    let near = w
        .units
        .values()
        .any(|o| o.civ != civ && o.camp().is_some() && o.people > EPS && steps(w, o.home, capital) <= PLAN.guard);
    if !near {
        return None;
    }
    w.units
        .values()
        .filter(|u| u.civ == civ && u.camp().is_some())
        .min_by(|a, b| {
            (steps(w, a.home, capital), std::cmp::Reverse((a.people * 1000.0) as i64), a.id).cmp(&(
                steps(w, b.home, capital),
                std::cmp::Reverse((b.people * 1000.0) as i64),
                b.id,
            ))
        })
        .map(|u| u.id)
}

/// The holder goes to its capital, or stays on it. False when it is away and hungry or cut off, and
/// feeds itself first.
pub(super) fn hold(w: &mut World, civ: u32, id: u32, give: Give) -> bool {
    let capital = w.civs[&civ].capital;
    let u = &w.units[&id];
    if u.home == capital && u.dest().is_none() {
        return true;
    }
    if u.hungry > 0 || u.camp().is_some_and(|c| c.cut_by.is_some()) {
        return false;
    }
    // A rival army at its capital's door that it outweighs it meets: that is `direct`'s second need.
    let strength = u.people * super::fight::might(u).0;
    let door = w.units.values().any(|o| {
        o.civ != civ
            && o.camp().is_some()
            && o.people > EPS
            && steps(w, o.home, capital) <= 1
            && strength > PLAN.edge * o.people * super::fight::might(o).1
    });
    if door {
        return false;
    }
    let moving = u.dest() != Some(capital);
    w.note(id, "a rival army is near its capital: it holds it".to_string());
    if moving {
        let _ = give(w, civ, Decision::Order(Order::Move { unit: id, to: capital }));
    }
    true
}

/// A party with no clan worth its walk goes home to its store and, standing on it, disbands.
pub(super) fn idle_party(w: &mut World, civ: u32, id: u32, home: usize, give: Give) {
    if w.units[&id].home == home {
        w.note(id, "no clan is worth its walk: it disbands".to_string());
        let _ = give(w, civ, Decision::Order(Order::Disband { unit: id, n: None, fighter: None }));
    } else if w.units[&id].dest() != Some(home) {
        w.note(id, "no clan is worth its walk: it goes home".to_string());
        let _ = give(w, civ, Decision::Order(Order::Move { unit: id, to: home }));
    }
}

/// The claim the planner wants for `civ` this turn, from the one it has. It leaves the tiles a rival
/// army holds or stands on (with `Config.fight` on). Its armies hold its land, `PLAN.hold` tiles a
/// person: while they are enough for a wider claim it widens by `PLAN.widen` tiles: the land next
/// to the claim, nobody's, nearest a clan's home it doesn't yet claim. Sorted, with the capital,
/// connected to it.
pub fn claim_plan(w: &World, civ: u32) -> Vec<usize> {
    let c = &w.civs[&civ];
    let rival: Vec<usize> = w
        .units
        .values()
        .filter(|u| w.config.fight && u.civ != civ && u.camp().is_some())
        .flat_map(|u| u.held().iter().copied().chain(std::iter::once(u.home)))
        .collect();
    let mut tiles: Vec<usize> = c.claim.iter().copied().filter(|t| !rival.contains(t)).collect();
    if w.config.army && armed(w, civ) * PLAN.hold + EPS >= (tiles.len() + PLAN.widen) as f64 {
        // The clans' homes the claim doesn't cover, whoever's they are.
        let homes: Vec<usize> = w.clans.values().map(|k| k.home).filter(|h| tiles.binary_search(h).is_err()).collect();
        let near = |t: usize| homes.iter().map(|&h| steps(w, t, h)).min();
        let mut edge: Vec<(i32, i32, usize)> = tiles
            .iter()
            .flat_map(|&t| neighbours(w, t))
            .filter(|&t| {
                tiles.binary_search(&t).is_err()
                    && TERRAIN[w.tiles[t].terrain].land
                    && !rival.contains(&t)
                    && civs::tile_civ(w, t).is_none()
            })
            .filter_map(|t| near(t).filter(|&d| d <= PLAN.widen_reach).map(|d| (d, steps(w, c.capital, t), t)))
            .collect();
        edge.sort_unstable();
        edge.dedup();
        tiles.extend(edge.into_iter().take(PLAN.widen).map(|(_, _, t)| t));
    }
    tiles.sort_unstable();
    tiles.dedup();
    claim::connected_part(w, civ, &tiles)
}

/// The land: the claim (`claim_plan`) is sent when it differs from the civ's, where `Config.claims`
/// lets it claim.
pub(super) fn land(w: &mut World, civ: u32, give: Give) {
    if claim::may_claim(w, civ) {
        let want = claim_plan(w, civ);
        if want != w.civs[&civ].claim {
            let _ = give(w, civ, Decision::Order(Order::Claim { tiles: want }));
        }
    }
}
