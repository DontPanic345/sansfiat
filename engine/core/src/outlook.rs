//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) an army of the civ's can
//! win a clan: the clan not the civ's that one of its armies but the one holding the capital can
//! reach soonest, whose home it wins by ending a turn alone on it (a rival's clan takes a second
//! turn), or, with no such army, the clan nearest the capital, to raise a warrior for; and (c) a
//! rival's tile lies inside the civ's ring (`units::ring`: an army's line feeds it there, whatever its
//! size), so an army that ends its turn on it takes it.

use crate::civs;
use crate::land::steps;
use crate::orders::Order;
use crate::units::{self, UnitKind, EPS};
use crate::world::World;

#[derive(Clone, Debug, PartialEq)]
pub struct ArmyTo {
    pub tile: usize,
    pub rival: u32,
    pub capital: bool,
    /// The civ's army nearest the tile by steps; `None` when it has no army.
    pub army: Option<u32>,
}

/// The clan an army of the civ's can win soonest (b), and the order that goes for it.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmyClan {
    pub clan: u32,
    pub home: usize,
    pub people: f64,
    /// The army that goes: `None` when the civ has none to send, and a warrior is raised instead.
    pub army: Option<u32>,
    /// The civ the clan belongs to, when it is a rival's: winning it takes a second turn.
    pub rival: Option<u32>,
}

impl ArmyClan {
    /// The order that goes for the clan: the army moves to its home, or one warrior is raised.
    pub fn order(&self) -> Order {
        match self.army {
            Some(unit) => Order::Move { unit, to: self.home },
            None => Order::Raise { n: 1, kind: UnitKind::Camp, fighter: Default::default(), into: None, at: None },
        }
    }
}

/// What a civ can order now that brings a clan or a rival's land, and the nearest of each kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    /// The clans its gift reaches (a).
    pub gift: usize,
    pub army: Option<ArmyTo>,
    /// The clan an army can win soonest (b).
    pub win: Option<ArmyClan>,
    /// The nearest clan not its own to its capital by steps: (clan, home).
    pub near_clan: Option<(u32, usize)>,
    /// The nearest rival tile to its capital by steps: (tile, rival).
    pub near_rival: Option<(usize, u32)>,
}

impl Reach {
    /// Whether anything the civ can order now brings a clan or a rival's land.
    pub fn any(&self) -> bool {
        self.gift > 0 || self.win.is_some() || self.army.is_some()
    }
}

/// `civ`'s reach now.
pub fn reach(w: &World, civ: u32) -> Reach {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else {
        return Reach { gift: 0, army: None, win: None, near_clan: None, near_rival: None };
    };
    let cap = c.capital;
    let near_clan = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ))
        .min_by_key(|k| (steps(w, cap, k.home), k.home, k.id))
        .map(|k| (k.id, k.home));
    let near_rival = rival_tiles(w, civ).into_iter().min_by_key(|&(t, _)| (steps(w, cap, t), t));
    Reach { gift: civs::gift_reach(w, civ), army: army_to(w, civ), win: army_clan(w, civ), near_clan, near_rival }
}

/// The clan an army of `civ`'s can win soonest (b). The armies are every army but the one holding
/// the capital (the largest whose `home` is the capital, ties to the lower id). A clan counts when it
/// is not the civ's, an army can walk to its home and no rival army stands there; its key is the
/// steps from the army, plus one for a rival's clan (a second turn), then the lower home, then the
/// lower clan id. With no such army the clan nearest the capital by the same key, to raise one for.
pub fn army_clan(w: &World, civ: u32) -> Option<ArmyClan> {
    let c = w.civs.get(&civ).filter(|c| !c.is_out())?;
    let cap = c.capital;
    let armies: Vec<_> = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > EPS)
        .collect();
    let holder = armies
        .iter()
        .filter(|u| u.home == cap)
        .max_by(|a, b| a.people.total_cmp(&b.people).then(b.id.cmp(&a.id)))
        .map(|u| u.id);
    let held = |home: usize| {
        w.units.values().any(|u| u.civ != civ && u.kind() == UnitKind::Camp && u.people > EPS && u.home == home)
    };
    let clans: Vec<_> = w.clans.values().filter(|k| k.civ != Some(civ) && !held(k.home)).collect();
    // The clan each army can win soonest, then the soonest of those.
    let nearest = |from: usize, army: Option<u32>| {
        let seen = units::walkable_from(w, from);
        clans
            .iter()
            .filter(|k| seen[k.home])
            .map(|k| ((steps(w, from, k.home) + i32::from(k.civ.is_some()), k.home, k.id), army))
            .min()
    };
    let by_army = armies.iter().filter(|u| Some(u.id) != holder).filter_map(|u| nearest(u.home, Some(u.id))).min();
    let (key, army) = by_army.or_else(|| nearest(cap, None))?;
    let id = key.2;
    let k = &w.clans[&id];
    Some(ArmyClan { clan: id, home: k.home, people: k.people, army, rival: k.civ })
}

/// Every tile of a standing rival's land, its capital among them, with that rival.
fn rival_tiles(w: &World, civ: u32) -> Vec<(usize, u32)> {
    civs::alive(w).filter(|o| o.id != civ).flat_map(|o| o.claim.iter().map(move |&t| (t, o.id))).collect()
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
                let why = "an army of yours ending its turn on its home wins it";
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
    if let Some(a) = &r.win {
        let (verb, tail) = match a.rival {
            Some(o) => ("frees", format!("{}'s clan {}", name(o), a.clan)),
            None => ("wins", format!("clan {}", a.clan)),
        };
        let more = if a.rival.is_some() { " (one more turn makes it yours)" } else { "" };
        parts.push(match a.army {
            Some(id) => format!("army {id} to {}: {verb} {tail}, {:.1} people{more}", w.at(a.home), a.people),
            None => format!(
                "raise a warrior to {} {tail} at {}{more}",
                if a.rival.is_some() { "free" } else { "win" },
                w.at(a.home)
            ),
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
