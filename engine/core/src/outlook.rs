//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) an army of its own can
//! win a clan not its own (`army_clan`): an army that ends its turn alone on a clan's home wins it,
//! or frees a rival's so that one more turn wins it (`won.rs`); with no army free for it, the order
//! to raise one, and (c) a rival's tile lies inside the civ's ring (`units::ring`: an army's line
//! feeds it there, whatever its size), so an army that ends its turn on it takes it. A claim brings
//! no clan, so the reach never names one.

use crate::civs;
use crate::claim;
use crate::data::*;
use crate::land::steps;
use crate::orders::Order;
use crate::units::{self, UnitKind, EPS};
use crate::world::World;

/// The clan not the civ's that one of its armies can win soonest (b), and the order that sends it.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyClan {
    /// The army sent; `None` when no army is free for it and the order raises one at the capital.
    pub army: Option<u32>,
    /// The clan, its home and its people.
    pub clan: u32,
    pub home: usize,
    pub people: f64,
    /// The rival whose clan it is: the army frees it, and a second turn there wins it.
    pub rival: Option<u32>,
    /// `{"type":"move","unit":U,"to":T}`, or `{"type":"raise","n":1}` with no army.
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
    /// The clan an army can win soonest (b).
    pub clan: Option<ArmyClan>,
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
        self.clan.is_some() || self.gift > 0 || self.army.is_some()
    }
}

/// `civ`'s reach now.
pub fn reach(w: &World, civ: u32) -> Reach {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else {
        return Reach { clan: None, gift: 0, army: None, near_clan: None, near_rival: None };
    };
    let cap = c.capital;
    let near_clan = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ))
        .min_by_key(|k| (steps(w, cap, k.home), k.home, k.id))
        .map(|k| (k.id, k.home));
    let near_rival = rival_tiles(w, civ).into_iter().min_by_key(|&(t, _)| (steps(w, cap, t), t));
    Reach { clan: army_clan(w, civ), gift: civs::gift_reach(w, civ), army: army_to(w, civ), near_clan, near_rival }
}

/// Every tile of a standing rival's land, its capital among them, with that rival.
fn rival_tiles(w: &World, civ: u32) -> Vec<(usize, u32)> {
    civs::alive(w).filter(|o| o.id != civ).flat_map(|o| o.claim.iter().map(move |&t| (t, o.id))).collect()
}

/// The army holding `civ`'s capital: the largest whose home is the capital, ties to the lower id.
pub fn capital_army(w: &World, civ: u32) -> Option<u32> {
    let cap = w.civs.get(&civ)?.capital;
    w.units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > EPS && u.home == cap)
        .min_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)))
        .map(|u| u.id)
}

/// An army part's key: steps to the home (plus one for a rival's clan), the home, the clan.
type Key = (i32, usize, u32);

/// The clan not `civ`'s that one of its armies can win soonest (b). The armies are every army of
/// its but the one holding its capital (`capital_army`). The key is steps from the army to the
/// clan's home, plus one for a rival's clan (a second turn there), then the lower home, then the
/// lower clan id; only a home the army can walk to and where no rival army stands. With no such
/// army, the clan nearest the capital by the same key, and the order to raise one warrior.
pub fn army_clan(w: &World, civ: u32) -> Option<ArmyClan> {
    let c = w.civs.get(&civ).filter(|c| !c.is_out())?;
    let held = |t: usize| {
        w.units.values().any(|u| u.civ != civ && u.kind() == UnitKind::Camp && u.people > EPS && u.home == t)
    };
    let targets: Vec<&crate::clans::Clan> = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ) && TERRAIN[w.tiles[k.home].terrain].land && !held(k.home))
        .collect();
    if targets.is_empty() {
        return None;
    }
    let key = |from: usize, k: &crate::clans::Clan| (steps(w, from, k.home) + i32::from(k.civ.is_some()), k.home, k.id);
    let guard = capital_army(w, civ);
    let mut froms: Vec<(Option<u32>, usize)> = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > EPS && Some(u.id) != guard)
        .map(|u| (Some(u.id), u.home))
        .collect();
    if froms.is_empty() {
        froms.push((None, c.capital));
    }
    // The best so far: its key, the army sent (`None`: a raise) and the clan.
    let mut best: Option<(Key, Option<u32>, &crate::clans::Clan)> = None;
    for (army, from) in froms {
        let walk = units::reachable(w, from);
        for &k in &targets {
            if k.home != from && !walk[k.home] {
                continue;
            }
            let kk = key(from, k);
            if best.as_ref().is_none_or(|(b, a, _)| (kk, army) < (*b, *a)) {
                best = Some((kk, army, k));
            }
        }
    }
    let (_, army, k) = best?;
    let order = match army {
        Some(unit) => Order::Move { unit, to: k.home },
        None => Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Fighter::Warriors, into: None, at: None },
    };
    Some(ArmyClan { army, clan: k.id, home: k.home, people: k.people, rival: k.civ, order })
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
                let why = match claim::tile_civ(w, home) {
                    Some(o) if o != civ => {
                        format!("its home is {}'s land, which an army ending its turn there takes", name(o))
                    }
                    _ => "no army of yours can walk to its home, or a rival army stands on it".to_string(),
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
    if let Some(k) = &r.clan {
        let at = w.at(k.home);
        parts.push(match (k.army, k.rival) {
            (Some(a), None) => format!("army {a} to {at}: wins clan {}, {:.1} people", k.clan, k.people),
            (Some(a), Some(o)) => format!(
                "army {a} to {at}: frees {}'s clan {}, {:.1} people (one more turn makes it yours)",
                name(o),
                k.clan,
                k.people
            ),
            (None, None) => format!("raise a warrior to win clan {} at {at}", k.clan),
            (None, Some(o)) => format!("raise a warrior to free {}'s clan {} at {at}", name(o), k.clan),
        });
    }
    if r.gift > 0 {
        parts.push(format!("the gift reaches {} at your market", plural(r.gift, "clan")));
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
