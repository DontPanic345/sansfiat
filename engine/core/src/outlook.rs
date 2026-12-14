//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) one of its armies can win
//! a clan not its own by ending a turn on its home (`ArmyClan`, `won.rs`), and (c) a rival's tile lies
//! inside the civ's ring (`units::ring`: an army's line feeds it there, whatever its size), so an army
//! that ends its turn on it takes it. With no army free to go, (b) names the clan nearest the capital
//! and the order to raise a warrior.

use crate::civs;
use crate::land::steps;
use crate::units::{self, UnitKind};
use crate::world::World;

/// The clan not the civ's that one of its armies can win soonest (b), or, with no such army, the
/// clan nearest its capital and the order to raise one.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyClan {
    /// The army that goes; `None` when the civ has none free (the order raises a warrior).
    pub army: Option<u32>,
    pub clan: u32,
    pub home: usize,
    pub people: f64,
    /// The rival whose clan it is: winning it takes a second turn.
    pub rival: Option<u32>,
    /// The order that brings it, as JSON.
    pub order: String,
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
    /// The clan an army wins soonest (b).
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

/// The clan an army of `civ`'s can win soonest (b). The armies are every army but the one holding the
/// capital (the largest whose home is the capital, ties to the lower id). A clan's key is the steps
/// from the army to its home, plus one for a rival's clan (a second turn), then the lower home, then
/// the lower clan id; only a home the army reaches, where no rival army stands. With no such army,
/// the clan nearest the capital by the same key and the order to raise a warrior.
pub fn army_clan(w: &World, civ: u32) -> Option<ArmyClan> {
    let c = w.civs.get(&civ).filter(|c| !c.is_out())?;
    let cap = c.capital;
    let camps = |u: &&crate::units::Unit| u.kind() == UnitKind::Camp && u.people > units::EPS;
    let holder = w
        .units
        .values()
        .filter(camps)
        .filter(|u| u.civ == civ && u.home == cap)
        .min_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)))
        .map(|u| u.id);
    let held = |home: usize| w.units.values().filter(camps).any(|u| u.civ != civ && u.home == home);
    let best = |from: usize| {
        let reach = units::reach_map(w, from);
        w.clans
            .values()
            .filter(|k| k.civ != Some(civ) && reach[k.home] && !held(k.home))
            .min_by_key(|k| (steps(w, from, k.home) + i32::from(k.civ.is_some()), k.home, k.id))
            .map(|k| (steps(w, from, k.home) + i32::from(k.civ.is_some()), k))
    };
    let mut pick: Option<(i32, &crate::clans::Clan, u32)> = None;
    for u in w.units.values().filter(camps).filter(|u| u.civ == civ && Some(u.id) != holder) {
        let Some((key, k)) = best(u.home) else { continue };
        if pick.as_ref().is_none_or(|p| (key, k.home, k.id, u.id) < (p.0, p.1.home, p.1.id, p.2)) {
            pick = Some((key, k, u.id));
        }
    }
    let (army, k, order) = match pick {
        Some((_, k, id)) => (Some(id), k, format!(r#"{{"type":"move","unit":{id},"to":{}}}"#, k.home)),
        None => (None, best(cap)?.1, r#"{"type":"raise","n":1}"#.to_string()),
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
                let why = "an army of yours ending a turn on its home wins it";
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
    if r.gift > 0 {
        parts.push(format!("the gift reaches {} at your market", plural(r.gift, "clan")));
    }
    if let Some(k) = &r.clan {
        let at = w.at(k.home);
        parts.push(match (k.army, k.rival) {
            (Some(id), None) => format!("army {id} to {at}: wins clan {}, {:.1} people", k.clan, k.people),
            (Some(id), Some(o)) => format!(
                "army {id} to {at}: frees {}'s clan {}, {:.1} people (one more turn makes it yours)",
                name(o),
                k.clan,
                k.people
            ),
            (None, None) => format!("raise a warrior to win clan {} at {at}", k.clan),
            (None, Some(o)) => format!("raise a warrior to free {}'s clan {} at {at}", name(o), k.clan),
        });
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
