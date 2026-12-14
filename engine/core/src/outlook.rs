//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) an army of its own can
//! win a clan: it ends a turn alone on the clan's home (a rival's clan takes a second turn), and (c) a
//! rival's tile lies inside the civ's ring (`units::ring`: an army's line feeds it there, whatever its
//! size), so an army that ends its turn on it takes it.

use crate::civs;
use crate::land::steps;
use crate::units::{self, UnitKind};
use crate::world::World;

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

/// The clan an army (b) can win soonest, with the order that does it.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyClan {
    /// The army to send; `None` when the civ has none to spare, and the order raises one.
    pub army: Option<u32>,
    pub clan: u32,
    pub home: usize,
    pub people: f64,
    /// The civ the clan is now, when it is a rival's.
    pub rival: Option<u32>,
    /// The order, as JSON.
    pub order: String,
}

/// What a civ can order now that brings a clan or a rival's land, and the nearest of each kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    /// The clans its gift reaches (a).
    pub gift: usize,
    pub army: Option<ArmyTo>,
    /// The clan an army can win soonest (b).
    pub army_clan: Option<ArmyClan>,
    /// The nearest clan not its own to its capital by steps: (clan, home).
    pub near_clan: Option<(u32, usize)>,
    /// The nearest rival tile to its capital by steps: (tile, rival).
    pub near_rival: Option<(usize, u32)>,
}

impl Reach {
    /// Whether anything the civ can order now brings a clan or a rival's land.
    pub fn any(&self) -> bool {
        self.gift > 0 || self.army.is_some() || self.army_clan.is_some()
    }
}

/// `civ`'s reach now.
pub fn reach(w: &World, civ: u32) -> Reach {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else {
        return Reach { gift: 0, army: None, army_clan: None, near_clan: None, near_rival: None };
    };
    let cap = c.capital;
    let near_clan = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ))
        .min_by_key(|k| (steps(w, cap, k.home), k.home, k.id))
        .map(|k| (k.id, k.home));
    let near_rival = rival_tiles(w, civ).into_iter().min_by_key(|&(t, _)| (steps(w, cap, t), t));
    Reach { gift: civs::gift_reach(w, civ), army: army_to(w, civ), army_clan: army_clan(w, civ), near_clan, near_rival }
}

/// Every tile of a standing rival's land, its capital among them, with that rival.
fn rival_tiles(w: &World, civ: u32) -> Vec<(usize, u32)> {
    civs::alive(w).filter(|o| o.id != civ).flat_map(|o| o.claim.iter().map(move |&t| (t, o.id))).collect()
}

/// The clan not `civ`'s that one of its armies can win soonest (b), leaving out the army that holds
/// the capital (the largest whose home is the capital, ties to the lower id). The key is steps from
/// the army to the home, plus one for a rival's clan, then the lower home, then the lower clan id;
/// only homes the army reaches and where no rival army stands. With no such army: the clan nearest
/// the capital by the same key, and the order that raises one warrior.
pub fn army_clan(w: &World, civ: u32) -> Option<ArmyClan> {
    let cap = w.civs.get(&civ).filter(|c| !c.is_out())?.capital;
    let armies: Vec<&units::Unit> =
        w.units.values().filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > 0.0).collect();
    let holder = armies
        .iter()
        .filter(|u| u.home == cap)
        .max_by(|a, b| a.people.total_cmp(&b.people).then(b.id.cmp(&a.id)))
        .map(|u| u.id);
    let held = |home: usize| {
        w.units.values().any(|u| u.civ != civ && u.kind() == UnitKind::Camp && u.people > 0.0 && u.home == home)
    };
    let clans: Vec<&crate::Clan> = w.clans.values().filter(|k| k.civ != Some(civ) && !held(k.home)).collect();
    let key = |from: usize, k: &crate::Clan| (steps(w, from, k.home) + i32::from(k.civ.is_some()), k.home, k.id);
    let best = armies
        .iter()
        .filter(|u| Some(u.id) != holder)
        .flat_map(|u| {
            let seen = units::reachable_from(w, u.home);
            clans.iter().filter(move |k| seen[k.home]).map(move |&k| (key(u.home, k), u.id, k))
        })
        .min_by_key(|&(k, id, _)| (k, id));
    if let Some((_, id, k)) = best {
        let order = format!("{{\"type\":\"move\",\"unit\":{id},\"to\":{}}}", k.home);
        return Some(ArmyClan { army: Some(id), clan: k.id, home: k.home, people: k.people, rival: k.civ, order });
    }
    let seen = units::reachable_from(w, cap);
    let k = clans.iter().filter(|k| seen[k.home]).min_by_key(|k| key(cap, k))?;
    let order = "{\"type\":\"raise\",\"n\":1}".to_string();
    Some(ArmyClan { army: None, clan: k.id, home: k.home, people: k.people, rival: k.civ, order })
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
                let why = "an army that ends its turn on its home wins it";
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
    if let Some(a) = &r.army_clan {
        let at = w.at(a.home);
        parts.push(match (a.army, a.rival) {
            (Some(id), None) => format!("army {id} to {at}: wins clan {}, {:.1} people", a.clan, a.people),
            (Some(id), Some(o)) => {
                format!("army {id} to {at}: frees {}'s clan {} (one more turn makes it yours)", name(o), a.clan)
            }
            (None, _) => format!("raise a warrior to win clan {} at {at}", a.clan),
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
