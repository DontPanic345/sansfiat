//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! Clan orders use a living army and its legal march, or a gift at the market. Land uses the ring.

use std::collections::VecDeque;

use crate::civs;
use crate::claim;
use crate::data::*;
use crate::land::{neighbours, steps};
use crate::units::{self, UnitKind};
use crate::world::World;

/// The fewest new claim tiles that cover a clan’s home, for the historical claim policy.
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

/// The rival tile an army could take: a rival capital when one is in reach, else the tile whose
/// line is cheapest.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyTo {
    pub tile: usize,
    pub rival: u32,
    pub capital: bool,
    /// The civ's nearest legal march; `None` when it can raise at the capital.
    pub army: Option<u32>,
}

/// An army order to a living clan's home. An absent army id means raise at the capital.
#[derive(Clone, Debug, PartialEq)]
pub struct HomeArmy {
    pub clan: u32,
    pub home: usize,
    pub army: Option<u32>,
    pub hold: bool,
}

/// A civ’s available army and gift objectives, and nearby clans and land.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub home: Option<HomeArmy>,
    /// The clans its gift reaches.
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
        return Reach { home: None, gift: 0, army: None, near_clan: None, near_rival: None };
    };
    let cap = c.capital;
    let near_clan = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ))
        .min_by_key(|k| (steps(w, cap, k.home), k.home, k.id))
        .map(|k| (k.id, k.home));
    let near_rival = rival_tiles(w, civ).into_iter().min_by_key(|&(t, _)| (steps(w, cap, t), t));
    Reach { home: home_army(w, civ), gift: civs::gift_reach(w, civ), army: army_to(w, civ), near_clan, near_rival }
}

/// A hold on the release turn comes first, then the nearest legal march within the pack or supply ring.
fn home_army(w: &World, civ: u32) -> Option<HomeArmy> {
    let armies: Vec<_> = w.units.values().filter(|u| u.civ == civ && u.camp().is_some() && u.people > 0.0).collect();
    let can_raise = armies.is_empty() && can_raise_at_capital(w, civ);
    let cap = w.civs[&civ].capital;
    let mut origins: Vec<_> = armies
        .iter()
        .map(|u| {
            let budget = units::pack_turns(w, u.id).floor() * UNIT.labour;
            (Some(u.id), u.home, units::march_costs(w, u.home, budget))
        })
        .collect();
    if can_raise {
        let budget = (units::pack_cap(1.0) / UNIT.food).floor() * UNIT.labour;
        origins.push((None, cap, units::march_costs(w, cap, budget)));
    }
    if origins.is_empty() {
        return None;
    }
    let ring = units::ring(w, civ);
    let mut targets = Vec::new();
    for k in w.clans.values().filter(|k| k.civ != Some(civ) && k.people > 0.0) {
        let contested =
            w.units.values().any(|u| u.civ != civ && u.home == k.home && u.camp().is_some() && u.people > 0.0);
        if contested {
            continue;
        }
        for (army, from, march) in &origins {
            let hold = army.is_some() && k.freed.is_some_and(|f| f.by == civ) && *from == k.home;
            if march.contains_key(&k.home) || ring.get(&k.home).is_some_and(|&s| s < 1.0) {
                targets.push((!hold, steps(w, *from, k.home), k.id, *army, k.home));
            }
        }
    }
    targets.sort_unstable();
    targets.into_iter().find_map(|(march, _, clan, army, home)| {
        match army {
            Some(unit) => w.check_order(civ, &crate::Order::Move { unit, to: home }).ok()?,
            None => {
                units::path_between(w, cap, home)?;
            }
        }
        Some(HomeArmy { clan, home, army, hold: !march })
    })
}

fn can_raise_at_capital(w: &World, civ: u32) -> bool {
    w.check_order(
        civ,
        &crate::Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at: None },
    )
    .is_ok()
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

/// The fewest new claim tiles that cover the home of a clan not `civ`'s: a walk out from its land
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

/// The rival tile an army of `civ`'s could take: inside its ring, a rival capital first, else
/// the tile whose line is cheapest (then the lower tile).
pub fn army_to(w: &World, civ: u32) -> Option<ArmyTo> {
    let ring = units::ring(w, civ);
    let mut targets: Vec<_> = rival_tiles(w, civ)
        .into_iter()
        .filter_map(|(t, o)| ring.get(&t).filter(|&&s| s < 1.0).map(|&s| (t, o, s)))
        .collect();
    targets.sort_by(|a, b| {
        let cap = |t: usize, o: u32| w.civs[&o].capital != t;
        cap(a.0, a.1).cmp(&cap(b.0, b.1)).then(a.2.total_cmp(&b.2)).then(a.0.cmp(&b.0))
    });
    let armies: Vec<_> =
        w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > 0.0).collect();
    let raise = armies.is_empty() && can_raise_at_capital(w, civ);
    for (tile, rival, _) in targets {
        let army = armies
            .iter()
            .filter(|u| w.check_order(civ, &crate::Order::Move { unit: u.id, to: tile }).is_ok())
            .min_by_key(|u| (steps(w, u.home, tile), u.id))
            .map(|u| u.id);
        if army.is_some() || (raise && units::path_between(w, w.civs[&civ].capital, tile).is_some()) {
            return Some(ArmyTo { tile, rival, capital: w.civs[&rival].capital == tile, army });
        }
    }
    None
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
                let why = "march an army to its home when within reach, or draw it through your market";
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
                "the nearest rival land is {}'s at {}, beyond a feasible march now: a settlement or a trail toward it may bring it nearer",
                name(o),
                w.at(t)
            ),
        };
        return format!("nothing you can order now brings a clan or a rival's land; {clan}; {rival}");
    }
    let mut parts = Vec::new();
    if let Some(k) = &r.home {
        let home = w.at(k.home);
        parts.push(if k.hold {
            format!("hold army {} alone at {home} another turn to win clan {}", k.army.unwrap(), k.clan)
        } else {
            let action = if w.clans[&k.clan].civ.is_none() { "join" } else { "free" };
            let order =
                k.army.map_or_else(|| "raise an army and march it".to_string(), |id| format!("march army {id}"));
            format!("{order} to clan {}'s home at {home}: end there alone to {action} it", k.clan)
        });
    }
    if r.gift > 0 {
        parts.push(format!("the gift reaches {} at your market", plural(r.gift, "clan")));
    }
    if let Some(a) = &r.army {
        let what = if a.capital { format!("{}'s capital", name(a.rival)) } else { format!("{}'s land", name(a.rival)) };
        parts.push(match a.army {
            Some(id) => format!("army {id} can take {what} at {}: march it there and end unopposed", w.at(a.tile)),
            None => {
                format!("an army can take {what} at {}: raise one and march it there and end unopposed", w.at(a.tile))
            }
        });
    }
    format!("in reach: {}", parts.join("; "))
}

/// The capital line in words: the civ's army on its capital, if any, what happens without one, and
/// the rival army nearest it by steps.
pub fn capital_line(w: &World, civ: u32) -> String {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else { return String::new() };
    let cap = c.capital;
    let guard: f64 = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.home == cap)
        .map(|u| u.people)
        .sum();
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

fn plural(n: usize, word: &str) -> String {
    if n == 1 {
        format!("1 {word}")
    } else {
        format!("{n} {word}s")
    }
}
