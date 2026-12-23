//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) a live army of its can
//! walk to the home of a clan not its own and win it there (`leaning::army::win`: the army alone on
//! the home, one turn end for an unaligned clan, two for a rival's), and (c) a rival's tile lies
//! inside the civ's ring (`units::ring`: an army's line feeds it there, whatever its size), so an
//! army that ends its turn on it takes it. A claim alone brings no clan.

use std::collections::{BTreeMap, VecDeque};

use crate::civs;
use crate::claim;
use crate::data::*;
use crate::land::{neighbours, steps};
use crate::units::{self, UnitKind};
use crate::world::World;

/// How many clans the reach line names after the soonest.
const NEXT: usize = 2;

/// The fewest new claim tiles that join a clan's home (b).
#[derive(Clone, Debug, PartialEq)]
pub struct ClaimTo {
    /// The clan whose home the claim ends on, and that home.
    pub clan: u32,
    pub home: usize,
    /// The new tiles, from the civ's land out to the home.
    pub tiles: Vec<usize>,
    /// The clans not the civ's whose homes the new tiles cover, and their people.
    pub clans: usize,
    pub people: f64,
}

/// The rival tile an army could take (c): a rival capital when one is in reach, else the tile whose
/// line is cheapest.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyTo {
    pub tile: usize,
    pub rival: u32,
    pub capital: bool,
    /// The civ's army nearest the tile by steps; `None` when it has no army.
    pub army: Option<u32>,
}

/// The soonest clan home an army of the civ's can act on (b): the army (`None` when the civ has none,
/// so it would be raised at its capital), its walk in turns and the turn ends there the clan needs.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeTo {
    pub clan: u32,
    pub home: usize,
    pub army: Option<u32>,
    /// The army's tile, where the walk starts.
    pub from: usize,
    pub walk: u32,
    /// Turn ends on the home before the clan is won: 1 for an unaligned clan, 2 for a rival's.
    pub ends: u32,
    /// The civ whose army stands on the home (so it must clear first), if any.
    pub blocked_by: Option<u32>,
    /// The civ the clan is aligned to now, if a rival's.
    pub rival: Option<u32>,
}

/// What a civ can order now that brings a clan or a rival's land, and the nearest of each kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub home: Option<HomeTo>,
    /// The next clans' homes after it, `NEXT` at most.
    pub next: Vec<HomeTo>,
    /// The clans its gift reaches (a).
    pub gift: usize,
    pub army: Option<ArmyTo>,
    /// The nearest clan not its own to its capital by steps: (clan, home).
    pub near_clan: Option<(u32, usize)>,
    /// The nearest rival tile to its capital by steps: (tile, rival).
    pub near_rival: Option<(usize, u32)>,
}

impl Reach {
    /// Whether anything the civ can order now brings a clan or a rival's land.
    pub fn any(&self) -> bool {
        self.home.is_some() || self.gift > 0 || self.army.is_some()
    }
}

/// `civ`'s reach now.
pub fn reach(w: &World, civ: u32) -> Reach {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else {
        return Reach { home: None, next: Vec::new(), gift: 0, army: None, near_clan: None, near_rival: None };
    };
    let cap = c.capital;
    let near_clan = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ))
        .min_by_key(|k| (steps(w, cap, k.home), k.home, k.id))
        .map(|k| (k.id, k.home));
    let near_rival = rival_tiles(w, civ).into_iter().min_by_key(|&(t, _)| (steps(w, cap, t), t));
    let mut homes = homes_to(w, civ).into_iter();
    Reach {
        home: homes.next(),
        next: homes.filter(|h| h.blocked_by.is_none()).take(NEXT).collect(),
        gift: crate::gifts::gift_reach(w, civ),
        army: army_to(w, civ),
        near_clan,
        near_rival,
    }
}

/// Every tile of a standing rival's land, its capital among them, with that rival.
fn rival_tiles(w: &World, civ: u32) -> Vec<(usize, u32)> {
    civs::alive(w).filter(|o| o.id != civ).flat_map(|o| o.claim.iter().map(move |&t| (t, o.id))).collect()
}

/// A tile a claim of `civ`'s may cover: land, no rival's land, and no rival's capital.
fn claimable(w: &World, civ: u32, i: usize) -> bool {
    TERRAIN[w.tiles[i].terrain].land
        && claim::tile_civ(w, i).is_none_or(|o| o == civ)
        && !civs::alive(w).any(|o| o.id != civ && o.capital == i)
}

/// The fewest new claim tiles that join the home of a clan not `civ`'s (b): a walk out from its land
/// over claimable tiles, each new tile one. Ties go to the bigger clan, then the lower tile. A path
/// `claim::check` refuses is passed over for the next.
pub fn claim_to(w: &World, civ: u32) -> Option<ClaimTo> {
    let c = w.civs.get(&civ)?;
    if !claim::may_claim(w, civ) {
        return None;
    }
    let n = w.tiles.len();
    let mut own = vec![false; n];
    for t in c.claim.iter().copied().chain(crate::settle::roots(w, civ)) {
        own[t] = true;
    }
    // 0-1 walk: a tile of its land costs nothing to cross, a new one costs one.
    let mut cost = vec![u32::MAX; n];
    let mut before = vec![usize::MAX; n];
    let mut queue = VecDeque::new();
    for t in (0..n).filter(|&t| own[t]) {
        cost[t] = 0;
        queue.push_back(t);
    }
    while let Some(i) = queue.pop_front() {
        for j in neighbours(w, i) {
            if !claimable(w, civ, j) {
                continue;
            }
            let step = u32::from(!own[j]);
            if cost[i] + step < cost[j] {
                cost[j] = cost[i] + step;
                before[j] = i;
                if step == 0 {
                    queue.push_front(j);
                } else {
                    queue.push_back(j);
                }
            }
        }
    }
    let mut homes: Vec<(u32, f64, usize, u32)> = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ) && cost[k.home] != u32::MAX && cost[k.home] > 0)
        .map(|k| (cost[k.home], k.people, k.home, k.id))
        .collect();
    homes.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.total_cmp(&a.1)).then(a.2.cmp(&b.2)));
    homes.into_iter().find_map(|(_, _, home, clan)| {
        let mut tiles = Vec::new();
        let mut t = home;
        while !own[t] {
            tiles.push(t);
            t = before[t];
        }
        tiles.reverse();
        let mut all = c.claim.clone();
        all.extend(&tiles);
        claim::check(w, civ, &all).ok()?;
        let covered: Vec<&crate::clans::Clan> =
            w.clans.values().filter(|k| k.civ != Some(civ) && tiles.contains(&k.home)).collect();
        Some(ClaimTo { clan, home, clans: covered.len(), people: covered.iter().map(|k| k.people).sum(), tiles })
    })
}

/// The soonest clan home an army of `civ`'s can act on (b). Each live army (or, with none, the capital
/// where one would be raised) walks to every clan's home that isn't `civ`'s, by the cheapest legal
/// camp path (`units::path_between`) and its turns (`units::turns`). An unaligned clan needs one turn
/// end on its home, a rival's two; arrival is the walk plus those ends. A home another civ's army
/// stands on is blocked and comes last; then the soonest arrival, the one-turn clan on a tie, then the
/// lower id. Nothing when the game is a no-fight control, which has no military capture.
pub fn home_to(w: &World, civ: u32) -> Option<HomeTo> {
    homes_to(w, civ).into_iter().next()
}

/// Every clan home an army of `civ`'s can act on, each with the army soonest there, in `home_to`'s order.
pub fn homes_to(w: &World, civ: u32) -> Vec<HomeTo> {
    if !w.config.fight {
        return Vec::new();
    }
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else { return Vec::new() };
    let armies: Vec<(Option<u32>, usize)> = {
        let mut a: Vec<(Option<u32>, usize)> = w
            .units
            .values()
            .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > 0.0)
            .map(|u| (Some(u.id), u.home))
            .collect();
        a.sort_by_key(|&(id, _)| id);
        if a.is_empty() {
            a.push((None, c.capital));
        }
        a
    };
    let mut best: BTreeMap<u32, HomeTo> = BTreeMap::new();
    let key = |h: &HomeTo| (h.blocked_by.is_some(), h.walk + h.ends, h.ends, h.clan);
    for (army, from) in armies {
        for k in w.clans.values().filter(|k| k.civ != Some(civ)) {
            let walk = if from == k.home {
                0
            } else {
                let Some((path, _)) = units::path_between(w, from, k.home) else { continue };
                units::turns(w, &path, from, 0.0, army.and_then(|id| w.units.get(&id)).map_or(1.0, |u| u.march()))
            };
            let ends = if k.civ.is_none() { 1 } else { 2 };
            let blocked_by = w
                .units
                .values()
                .find(|u| u.civ != civ && u.kind() == UnitKind::Camp && u.people > 0.0 && u.home == k.home)
                .map(|u| u.civ);
            let to = HomeTo { clan: k.id, home: k.home, army, from, walk, ends, blocked_by, rival: k.civ };
            if best.get(&k.id).is_none_or(|b| key(&to) < key(b)) {
                best.insert(k.id, to);
            }
        }
    }
    let mut homes: Vec<HomeTo> = best.into_values().collect();
    homes.sort_by_key(key);
    homes
}

/// The rival tile an army of `civ`'s could take (c): inside its ring, a rival capital first, else
/// the tile whose line is cheapest (then the lower tile).
pub fn army_to(w: &World, civ: u32) -> Option<ArmyTo> {
    let ring = units::ring(w, civ);
    let (tile, rival) = rival_tiles(w, civ)
        .into_iter()
        .filter_map(|(t, o)| ring.get(&t).filter(|&&s| s < 1.0).map(|&s| (t, o, s)))
        .min_by(|a, b| {
            let cap = |t: usize, o: u32| w.civs[&o].capital != t;
            cap(a.0, a.1).cmp(&cap(b.0, b.1)).then(a.2.total_cmp(&b.2)).then(a.0.cmp(&b.0))
        })
        .map(|(t, o, _)| (t, o))?;
    let army = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > 0.0)
        .min_by_key(|u| (steps(w, u.home, tile), u.id))
        .map(|u| u.id);
    Some(ArmyTo { tile, rival, capital: w.civs[&rival].capital == tile, army })
}

/// The reach line in words: the nearest thing in reach of each kind with the order that takes it,
/// or, when none holds, that nothing the civ can order now brings a clan or a rival's land, with the
/// nearest of each and what would bring it nearer.
pub fn reach_line(w: &World, civ: u32) -> String {
    let r = reach(w, civ);
    let name = |o: u32| w.civs.get(&o).map_or_else(|| format!("civ {o}"), |c| c.name.clone());
    let clan_of = |id: u32| w.clans.get(&id).map_or(0.0, |k| k.people);
    if !r.any() {
        let clan = match r.near_clan {
            None => "no clan is left that is not yours".to_string(),
            Some((id, home)) => {
                let why = if w.config.fight {
                    "no army of yours can walk to its home: water or a rival's camp is between, and a settlement or a trail toward it brings it nearer".to_string()
                } else {
                    "this game has no military capture, so no army wins it".to_string()
                };
                format!(
                    "the nearest clan not yours is clan {id} of {:.1} at {}, {} steps off: {why}",
                    clan_of(id),
                    w.at(home),
                    steps(w, w.civs[&civ].capital, home)
                )
            }
        };
        let rival = match r.near_rival {
            None => "no rival has land".to_string(),
            Some((t, o)) => format!(
                "the nearest rival land is {}'s at {}, past every store's reach: a settlement or a trail toward it brings it nearer",
                name(o),
                w.at(t)
            ),
        };
        return format!("nothing you can order now brings a clan or a rival's land; {clan}; {rival}");
    }
    let mut parts = Vec::new();
    if let Some(h) = &r.home {
        let next: Vec<String> = r
            .next
            .iter()
            .map(|h| {
                let whose = h.rival.map_or(String::new(), |o| format!(", {}'s,", name(o)));
                format!("clan {}{whose} at {} in {}", h.clan, w.at(h.home), h.walk + h.ends)
            })
            .collect();
        let or = if next.is_empty() { String::new() } else { format!("; or {}", next.join(", ")) };
        parts.push(format!("{}{or}", home_words(w, h)));
    }
    if r.gift > 0 {
        parts.push(format!("the gift reaches {} at your markets", plural(r.gift, "clan")));
    }
    if let Some(a) = &r.army {
        let what = if a.capital { format!("{}'s capital", name(a.rival)) } else { format!("{}'s land", name(a.rival)) };
        parts.push(match a.army {
            Some(id) => format!("army {id} can take {what} at {}: march it there", w.at(a.tile)),
            None => format!("an army can take {what} at {}: raise one and march it there", w.at(a.tile)),
        });
    }
    format!("in reach: {}", parts.join("; "))
}

/// The people of `civ`'s camps on its capital: the warriors the capital line counts as held.
pub fn capital_guard(w: &World, civ: u32) -> f64 {
    let Some(cap) = w.civs.get(&civ).map(|c| c.capital) else { return 0.0 };
    w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.home == cap).map(|u| u.people).sum()
}

/// The capital line in words: the civ's army on its capital, if any, what happens without one, and
/// the rival army nearest it by steps.
pub fn capital_line(w: &World, civ: u32) -> String {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else { return String::new() };
    let cap = c.capital;
    let guard = capital_guard(w, civ);
    let held = if guard > 0.0 {
        format!("held by your army, {guard:.1} warriors")
    } else {
        "no army of yours on it: a rival army that ends its turn there takes it, and the game".to_string()
    };
    let rival = w
        .units
        .values()
        .filter(|u| u.civ != civ && u.kind() == UnitKind::Camp && u.people > 0.0)
        .filter(|u| w.civs.get(&u.civ).is_some_and(|o| !o.is_out()))
        .min_by_key(|u| (steps(w, u.home, cap), u.id));
    let near = match rival {
        Some(u) => format!("{}'s army of {:.1} is {} steps away", w.civs[&u.civ].name, u.people, steps(w, u.home, cap)),
        None => "no rival army stands".to_string(),
    };
    format!("{held}; {near}")
}

/// The home part of the reach line: the army that wins the clan, its march and the turn ends.
fn home_words(w: &World, h: &HomeTo) -> String {
    let name = |o: u32| w.civs.get(&o).map_or_else(|| format!("civ {o}"), |c| c.name.clone());
    let ends =
        if h.ends == 1 { "one turn end on its home".to_string() } else { "two turn ends on its home".to_string() };
    let freeing = match h.rival {
        Some(o) => format!(" (it is {}'s: the first turn end frees it)", name(o)),
        None => String::new(),
    };
    let blocked = match h.blocked_by {
        Some(o) => format!("; {}'s army stands on that home and must leave before it can be won", name(o)),
        None => String::new(),
    };
    let on = format!("clan {} at {}", h.clan, w.at(h.home));
    let blocked = match w.clans.get(&h.clan).filter(|k| k.starving || k.fed_ratio < 0.995) {
        Some(k) => format!("{blocked}; it is fed {:.0}%, so people may leave it", k.fed_ratio * 100.0),
        None => blocked,
    };
    match h.army {
        Some(id) if h.walk == 0 => format!("army {id} stands on {on}: end turn there to win it{freeing}{blocked}"),
        Some(id) => format!(
            "army {id} can win {on} in {} turns: {} to march there, then {ends}{freeing}{blocked}",
            h.walk + h.ends,
            plural(h.walk as usize, "turn")
        ),
        None => format!(
            "raise an army at your capital and march it to {on}: {} to march, then {ends}{freeing}{blocked}",
            plural(h.walk as usize, "turn")
        ),
    }
}

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}
