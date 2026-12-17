//! A civ's outlook, for the led civ's panel and the text view: what it can order now that brings a
//! clan or a rival's land (the reach line), and who could take its capital (the capital line).
//! Derived from the world each time it is read, never saved.
//!
//! In reach is any of (a) its gift reaches a clan (`civs::gift_reach`), (b) an army reaches the home of
//! a clan not its own (an army that ends its turn alone on its home wins it, `leaning::align`), and
//! (c) a rival's tile lies inside the civ's ring (`units::ring`: an army's line feeds it there,
//! whatever its size), so an army that ends its turn on it takes it.

use crate::civs;
use crate::claim;
use crate::land::steps;
use crate::units::{self, UnitKind};
use crate::world::World;

/// The clan an army could win (b): the nearest clan not the civ's, whose home is inside its ring.
#[derive(Clone, Debug, PartialEq)]
pub struct ClanTo {
    pub clan: u32,
    pub home: usize,
    /// The civ the clan belongs to; `None` when unaligned (one turn to win it; a rival's takes two).
    pub rival: Option<u32>,
    pub people: f64,
    /// The civ's army nearest the home by steps; `None` when it has no army.
    pub army: Option<u32>,
    /// Its home is inside the civ's ring: the line feeds an army there; else a party lives off the land.
    pub fed: bool,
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
    pub clan: Option<ClanTo>,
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
    Reach { clan: clan_to(w, civ), gift: civs::gift_reach(w, civ), army: army_to(w, civ), near_clan, near_rival }
}

/// Every tile of a standing rival's land, its capital among them, with that rival.
fn rival_tiles(w: &World, civ: u32) -> Vec<(usize, u32)> {
    civs::alive(w).filter(|o| o.id != civ).flat_map(|o| o.claim.iter().map(move |&t| (t, o.id))).collect()
}

/// The clan not `civ`'s (b) an army would win: of the clans no civ's own clan, within `NEAR` steps of
/// the capital and walkable to, the ones inside its ring (`units::ring`, share under one: its line feeds
/// an army there) first, then the rest, a party living off the land; each by steps, then the bigger
/// clan, then the lower home.
pub fn clan_to(w: &World, civ: u32) -> Option<ClanTo> {
    const NEAR: i32 = 6;
    let cap = w.civs.get(&civ)?.capital;
    let ring = units::ring(w, civ);
    let k = w
        .clans
        .values()
        .filter(|k| k.civ != Some(civ) && !civs::is_civ_clan(w, k.id))
        .filter(|k| steps(w, cap, k.home) <= NEAR && units::path_between(w, cap, k.home).is_some())
        .min_by(|a, b| {
            let line = |k: &crate::clans::Clan| ring.get(&k.home).is_none_or(|&s| s >= 1.0);
            line(a)
                .cmp(&line(b))
                .then(steps(w, cap, a.home).cmp(&steps(w, cap, b.home)))
                .then(b.people.total_cmp(&a.people))
                .then(a.home.cmp(&b.home))
        })?;
    let army = w
        .units
        .values()
        .filter(|u| u.civ == civ && u.kind() == UnitKind::Camp && u.people > 0.0)
        .min_by_key(|u| (steps(w, u.home, k.home), u.id))
        .map(|u| u.id);
    let fed = ring.get(&k.home).is_some_and(|&s| s < 1.0);
    Some(ClanTo { clan: k.id, home: k.home, rival: k.civ, people: k.people, army, fed })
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
                    Some(o) if o != civ => format!("its home is {}'s land, which an army ending its turn there takes", name(o)),
                    _ => "an army ending its turn alone on its home wins it, but its line can't reach: a settlement toward it brings it nearer"
                        .to_string(),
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
        let turns = if k.rival.is_some() { "two turns there: unaligned, then yours" } else { "one turn there" };
        let turns =
            if k.fed { turns.to_string() } else { format!("{turns}; past its line: a small party lives off the land") };
        let whose = k.rival.map_or("an unaligned clan".to_string(), |o| format!("{}'s clan", name(o)));
        parts.push(match k.army {
            Some(id) => format!(
                "army {id} can win {whose} {}, {:.1} people, at {}: march it there, {turns}",
                k.clan,
                k.people,
                w.at(k.home)
            ),
            None => format!(
                "an army can win {whose} {}, {:.1} people, at {}: raise one and march it there, {turns}",
                k.clan,
                k.people,
                w.at(k.home)
            ),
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
