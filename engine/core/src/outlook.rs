//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) an army can win
//! a clan by standing on its home, or (c) a rival's tile lies inside the civ's ring (`units::ring`: an army's line feeds it there,
//! whatever its size), so an army that ends its turn on it takes it.

use std::collections::BTreeSet;

use crate::civs;
use crate::data::*;
use crate::land::steps;
use crate::orders::Order;
use crate::units::paths::{reaches, Paths};
use crate::units::{self, UnitKind};
use crate::world::World;

/// The clan an army can win soonest, or the clan to raise a warrior for (b).
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyClan {
    pub army: Option<u32>,
    pub clan: u32,
    pub home: usize,
    pub people: f64,
    pub rival: Option<u32>,
    pub order: Order,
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

/// What a civ can order now that brings a clan or a rival's land, and the nearest of each kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub army_clan: Option<ArmyClan>,
    /// The clans its gift reaches (a).
    pub gift: usize,
    pub army: Option<ArmyTo>,
    /// The nearest rival tile to its capital by steps: (tile, rival).
    pub near_rival: Option<(usize, u32)>,
}

impl Reach {
    /// Whether anything the civ can order now brings a clan or a rival's land.
    pub fn any(&self) -> bool {
        self.army_clan.is_some() || self.gift > 0 || self.army.is_some()
    }
}

/// `civ`'s reach now.
pub fn reach(w: &World, civ: u32) -> Reach {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else {
        return Reach { army_clan: None, gift: 0, army: None, near_rival: None };
    };
    let cap = c.capital;
    let near_rival = rival_tiles(w, civ).into_iter().min_by_key(|&(t, _)| (steps(w, cap, t), t));
    Reach { army_clan: army_clan(w, civ, cap), gift: civs::gift_reach(w, civ), army: army_to(w, civ), near_rival }
}

/// Every tile of a standing rival's land, its capital among them, with that rival.
fn rival_tiles(w: &World, civ: u32) -> Vec<(usize, u32)> {
    civs::alive(w).filter(|o| o.id != civ).flat_map(|o| o.claim.iter().map(move |&t| (t, o.id))).collect()
}

/// The army and clan with the fewest steps and a turn to free a rival's clan.
fn army_clan(w: &World, civ: u32, cap: usize) -> Option<ArmyClan> {
    let camps = || w.units.values().filter(|u| u.kind() == UnitKind::Camp && u.people > units::EPS);
    let guard = camps()
        .filter(|u| u.civ == civ && u.home == cap)
        .max_by(|a, b| a.people.total_cmp(&b.people).then(b.id.cmp(&a.id)))
        .map(|u| u.id);
    let blocked: BTreeSet<_> = camps().filter(|u| u.civ != civ).map(|u| u.home).collect();
    let clans = || w.clans.values().filter(|k| k.civ != Some(civ));
    let key = |from, k: &crate::clans::Clan| (steps(w, from, k.home) + i32::from(k.civ.is_some()), k.home, k.id);
    let suggestion = |army, k: &crate::clans::Clan, order| ArmyClan {
        army,
        clan: k.id,
        home: k.home,
        people: k.people,
        rival: k.civ,
        order,
    };
    let mut paths = Paths::new();
    let mut best = None;
    for u in camps().filter(|u| u.civ == civ && Some(u.id) != guard) {
        for k in clans().filter(|k| !blocked.contains(&k.home)) {
            let rank = (key(u.home, k), u.id);
            if best.is_none_or(|(prev, _, _)| rank < prev) && reaches(w, &mut paths, u.home, k.home) {
                best = Some((rank, u.id, k));
            }
        }
    }
    if let Some((_, id, k)) = best {
        return Some(suggestion(Some(id), k, Order::Move { unit: id, to: k.home }));
    }
    let k = clans().min_by_key(|k| key(cap, k))?;
    Some(suggestion(
        None,
        k,
        Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at: None },
    ))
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
    reach(w, civ).line(w)
}

impl Reach {
    /// The orders in reach, as shown in both views.
    pub fn line(&self, w: &World) -> String {
        let r = self;
        let name = |o: u32| w.civs.get(&o).map_or_else(|| format!("civ {o}"), |c| c.name.clone());
        if !r.any() {
            let rival = match r.near_rival {
            None => "no rival has land".to_string(),
            Some((t, o)) => format!(
                "the nearest rival land is {}'s at {}, past every store's reach: a settlement or a trail toward it brings it nearer",
                name(o),
                w.at(t)
            ),
        };
            return format!(
                "nothing you can order now brings a clan or a rival's land; no clan is left that is not yours; {rival}"
            );
        }
        let mut parts = Vec::new();
        if let Some(k) = &r.army_clan {
            parts.push(match (k.army, k.rival) {
                (Some(id), Some(rival)) => format!(
                    "army {id} to {}: frees {}'s clan {} (one more turn makes it yours)",
                    w.at(k.home),
                    name(rival),
                    k.clan
                ),
                (Some(id), None) => {
                    format!("army {id} to {}: wins clan {}, {:.1} people", w.at(k.home), k.clan, k.people)
                }
                (None, _) => format!("raise a warrior to win clan {} at {}", k.clan, w.at(k.home)),
            });
        }
        if r.gift > 0 {
            parts.push(format!("the gift reaches {} at your market", plural(r.gift, "clan")));
        }
        if let Some(a) = &r.army {
            let what =
                if a.capital { format!("{}'s capital", name(a.rival)) } else { format!("{}'s land", name(a.rival)) };
            parts.push(match a.army {
                Some(id) => format!("army {id} can take {what} at {}: march it there", w.at(a.tile)),
                None => format!("an army can take {what} at {}: raise one and march it there", w.at(a.tile)),
            });
        }
        format!("in reach: {}", parts.join("; "))
    }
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
