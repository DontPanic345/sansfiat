//! Civs: what founding makes of the pre-game's centres. Each centre's site market becomes a civ
//! with a capital on it, and the centre's clan its own clan; clans in reach of the market join the
//! civ; the civ keeps one store, which its fed clans levy into and which spoils and is capped.

use std::collections::BTreeSet;
use std::ops::{Deref, DerefMut};

use serde::{Deserialize, Serialize};

use crate::actors::Actor;
use crate::data::*;
use crate::land::{cost_map, is_hearth, passable, steps};
use crate::lots::Lots;
use crate::market::{add, take, total, Basket};
use crate::units::{self, Counters};
use crate::world::World;

pub use crate::claim::tile_civ;

/// A civ. Its store is its actor's (`Deref` to `Actor`), so it spoils as every actor does; its
/// JSON is one flat object (see `CivFlat`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(from = "CivFlat", into = "CivFlat")]
pub struct Civ {
    pub id: u32,
    pub name: String,
    pub color: String,
    /// The founding market; it never fades.
    pub market: u32,
    /// The market's tile: the capital city.
    pub capital: usize,
    /// The turn it was founded.
    pub founded: u32,
    /// The civ as an actor: its store, with home the capital.
    pub actor: Actor,
    /// Goods cut by the cap last turn.
    pub lost: f64,
    /// The civ's own clan: its home is the capital and stays there. If it goes, the civ's biggest
    /// clan takes its place.
    pub clan: u32,
    /// What its army has done, kept here so it outlives any one camp.
    pub army: Counters,
    /// The food the player has set it to keep; `None` is the default (see `keep`).
    pub keep: Option<f64>,
    /// The most food it gives a turn to unaligned clans at its market.
    pub gift: f64,
    /// Food it posted to its market's clearing last turn.
    pub posted: f64,
    /// Food it gave last turn.
    pub given: f64,
    /// Clans that have joined it since founding.
    pub joined: u32,
    /// Food it has given since founding.
    pub gifted: f64,
    /// The tiles the civ has revealed: their hidden trail costs are known to it.
    pub revealed: BTreeSet<usize>,
    /// The land the civ claims, sorted, with its capital (`claim.rs`); every tile of it is its land.
    pub claim: Vec<usize>,
    /// A rival army stands on its capital this turn (`fight.rs`).
    pub pressed: bool,
    /// Every walkable neighbour of its capital is held or stood on by a rival army: its own clans
    /// there harvest nothing and no levy reaches its store (`fight.rs`).
    pub besieged: bool,
    /// The turn its capital fell, and the civ that took it. A fallen civ has no land, no Standing,
    /// no turn and no orders (`fall`).
    pub fallen: Option<(u32, u32)>,
    /// Its signposts, by tile (`settle.rs`): at most `SETTLE.signposts`.
    pub signposts: Vec<crate::settle::Signpost>,
    /// The food the market levy has paid into its store this turn: `trade` zeroes it at the turn's
    /// start and `levy` adds to it. Derived, not saved: `CivFlat` leaves it out and a loaded civ
    /// has 0. A replay recomputes it, so a live world equals its replay, but a live world does not
    /// equal a loaded snapshot of it. Read by the judge's economy group.
    pub levied: f64,
}

impl Civ {
    /// Whether the civ has fallen: its capital was taken with no part of it left there.
    pub fn is_out(&self) -> bool {
        self.fallen.is_some()
    }
}

/// The civs that have not fallen, in id order.
pub fn alive(w: &World) -> impl Iterator<Item = &Civ> {
    w.civs.values().filter(|c| !c.is_out())
}

impl Deref for Civ {
    type Target = Actor;
    fn deref(&self) -> &Actor {
        &self.actor
    }
}

impl DerefMut for Civ {
    fn deref_mut(&mut self) -> &mut Actor {
        &mut self.actor
    }
}

/// A civ's JSON: the fields a civ has always written, in that order. `store` is the actor's, and
/// the civ's home is its `capital`, so the actor is built from those two when the civ is read.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CivFlat {
    id: u32,
    name: String,
    color: String,
    market: u32,
    capital: usize,
    founded: u32,
    store: Basket,
    lost: f64,
    #[serde(default)]
    clan: u32,
    #[serde(default)]
    army: Counters,
    #[serde(default)]
    keep: Option<f64>,
    #[serde(default)]
    gift: f64,
    #[serde(default)]
    posted: f64,
    #[serde(default)]
    given: f64,
    #[serde(default)]
    joined: u32,
    #[serde(default)]
    gifted: f64,
    #[serde(default)]
    revealed: BTreeSet<usize>,
    #[serde(default)]
    claim: Vec<usize>,
    #[serde(default)]
    pressed: bool,
    #[serde(default)]
    besieged: bool,
    #[serde(default)]
    fallen: Option<(u32, u32)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    signposts: Vec<crate::settle::Signpost>,
    #[serde(default, skip_serializing_if = "Lots::is_empty")]
    lots: Lots,
}

impl From<Civ> for CivFlat {
    fn from(c: Civ) -> Self {
        CivFlat {
            id: c.id,
            name: c.name,
            color: c.color,
            market: c.market,
            capital: c.capital,
            founded: c.founded,
            store: c.actor.store,
            lost: c.lost,
            clan: c.clan,
            army: c.army,
            keep: c.keep,
            gift: c.gift,
            posted: c.posted,
            given: c.given,
            joined: c.joined,
            gifted: c.gifted,
            revealed: c.revealed,
            claim: c.claim,
            pressed: c.pressed,
            besieged: c.besieged,
            fallen: c.fallen,
            signposts: c.signposts,
            lots: c.actor.lots,
        }
    }
}

impl From<CivFlat> for Civ {
    fn from(f: CivFlat) -> Self {
        Civ {
            id: f.id,
            name: f.name,
            color: f.color,
            market: f.market,
            capital: f.capital,
            founded: f.founded,
            actor: Actor { store: f.store, lots: f.lots, ..Actor::new(f.capital, 0.0) },
            lost: f.lost,
            clan: f.clan,
            army: f.army,
            keep: f.keep,
            gift: f.gift,
            posted: f.posted,
            given: f.given,
            joined: f.joined,
            gifted: f.gifted,
            revealed: f.revealed,
            claim: f.claim,
            pressed: f.pressed,
            besieged: f.besieged,
            fallen: f.fallen,
            signposts: f.signposts,
            levied: 0.0,
        }
    }
}

mod founding;
pub use founding::{fall, found};

/// The civ tile `i` counts for in a camp's line: the civ whose camp holds it, else its land's
/// (`tile_civ`). Forage and pillage, and the AI's post, read land without holding.
pub fn holder(w: &World, i: usize) -> Option<u32> {
    w.units.values().find(|u| u.held().contains(&i)).map(|u| u.civ).or_else(|| tile_civ(w, i))
}

/// Every tile whose civ is `civ` (see `tile_civ`), sorted.
pub fn land(w: &World, civ: u32) -> Vec<usize> {
    (0..w.tiles.len()).filter(|&i| tile_civ(w, i) == Some(civ)).collect()
}

/// Whether clan `id` is the own clan of its civ.
pub fn is_civ_clan(w: &World, id: u32) -> bool {
    w.clans.get(&id).and_then(|c| c.civ).and_then(|civ| w.civs.get(&civ)).is_some_and(|c| c.clan == id)
}

/// A civ whose own clan is gone or has left passes it to its biggest clan (ties to the lower
/// id); the capital stays.
pub(crate) fn repair(w: &mut World) {
    let ids: Vec<u32> = alive(w).map(|c| c.id).collect();
    for id in ids {
        if w.clans.get(&w.civs[&id].clan).is_some_and(|c| c.civ == Some(id)) {
            continue;
        }
        let best = w
            .clans
            .values()
            .filter(|c| c.civ == Some(id))
            .min_by(|a, b| b.people.total_cmp(&a.people).then(a.id.cmp(&b.id)))
            .map(|c| c.id);
        if let Some(clan) = best {
            w.civs.get_mut(&id).unwrap().clan = clan;
        }
    }
}

/// The food `civ` keeps in its store out of posting and gifts: what the player set, else what its
/// camp needs: a full pack for its warriors (a new camp's with none), and 0 with `Config.army` off.
pub fn keep(w: &World, civ: u32) -> f64 {
    let Some(c) = w.civs.get(&civ).filter(|c| !c.is_out()) else { return 0.0 };
    match c.keep {
        Some(k) => k,
        None if !w.config.army => 0.0,
        None => units::pack_cap(units::camp(w, civ).map_or(f64::from(UNIT.first), |u| u.people)),
    }
}

/// The clans not `civ`'s own whose market is now its capital market: the clans its gift reaches
/// next time the market meets. Derived, never saved.
pub fn gift_reach(w: &World, civ: u32) -> usize {
    let Some(c) = w.civs.get(&civ) else { return 0 };
    w.clans.values().filter(|k| k.market == Some(c.market) && k.civ != Some(civ)).count()
}

/// The levy at market `mid`, a capital's or a settlement's: each clan there that is the civ's pays
/// `CIV.levy` of the food it brought into the store there (the civ's at its capital, the settlement's own), in
/// id order until the store is at its cap (`CIV.store_cap`, `SETTLE.store_cap`), and `CIV.levy_goods` of the salt
/// and obsidian it brings (`actors::keeps_back`) up to what the store holds of each (`actors::civ_holds`); its harvest drops by the same share, so that growth, which `eat` reckons on
/// the harvest, sees less. (A share of only the harvest beyond need brings next to nothing: clans
/// grow until their harvest just feeds them.) Called by `markets::trade` before the market clears.
/// Nothing with `Config.army` off.
pub fn levy(w: &mut World, mid: u32) {
    if !w.config.army {
        return;
    }
    let seat = crate::settle::of_market(w, mid).map(|s| (s.civ, Some(s.id)));
    let Some((civ, settlement)) = seat.or_else(|| alive(w).find(|c| c.market == mid).map(|c| (c.id, None))) else {
        return;
    };
    if w.civs.get(&civ).is_none_or(|c| c.is_out() || (settlement.is_none() && c.besieged)) {
        return;
    }
    let ids: Vec<u32> =
        w.clans.values().filter(|c| c.market == Some(mid) && c.civ == Some(civ)).map(|c| c.id).collect();
    let (held, cap) = match settlement {
        Some(s) => (total(&w.settlements[&s].store), SETTLE.store_cap),
        None => (total(&w.civs[&civ].store), CIV.store_cap),
    };
    let mut room = (cap - held).max(0.0);
    let mut stored = match settlement {
        Some(s) => w.settlements[&s].store,
        None => w.civs[&civ].store,
    };
    let mut paid_by = Vec::new();
    for id in ids {
        let c = w.clans.get_mut(&id).unwrap();
        let total = total(&c.basket);
        if total <= 0.0 && crate::market::wares(&c.basket) <= 0.0 {
            continue;
        }
        let share = if total > 0.0 { CIV.levy.min(room / total) } else { 0.0 };
        room -= share * total;
        // Salt and obsidian go at their own share of what it brings: not the salt and tools it keeps at home.
        let holds = crate::actors::civ_holds(cap);
        let back = crate::actors::keeps_back(&c.basket, c.people);
        let paid: Basket = std::array::from_fn(|g| {
            let part = if GOOD[g].eaten { share } else { CIV.levy_goods };
            ((c.basket[g] - back[g]) * part).min((holds[g] - stored[g]).max(0.0))
        });
        add(&mut stored, &paid);
        for (f, &p) in paid.iter().enumerate() {
            c.harvest[f] *= 1.0 - share;
            c.basket[f] -= p;
        }
        let sum = crate::market::total(&paid);
        let lots = if w.config.exchange { Some(w.clans[&id].lots.clone()) } else { None };
        match settlement {
            Some(s) => {
                let seat = w.settlements.get_mut(&s).unwrap();
                if let Some(lots) = &lots {
                    seat.lots.arrive(&seat.store, &paid, lots);
                }
                add(&mut seat.store, &paid);
                *w.settle_levied.entry(s).or_insert(0.0) += sum;
            }
            None => {
                let civ_state = w.civs.get_mut(&civ).unwrap();
                if let Some(lots) = &lots {
                    let held = civ_state.store;
                    civ_state.actor.lots.arrive(&held, &paid, lots);
                }
                add(&mut civ_state.store, &paid);
                civ_state.levied += sum;
            }
        }
        w.levied.insert(id, sum);
        paid_by.push((id, share < CIV.levy));
    }
    let place = if settlement.is_some() { "a settlement's market" } else { "its market" };
    if !paid_by.is_empty() {
        w.note(civ, format!("collected its levy at {place}"));
    }
    let name = w.civs[&civ].name.clone();
    let whose = if settlement.is_some() { format!("{name}'s settlement") } else { name };
    for (id, cut) in paid_by {
        let text = if cut {
            format!("paid a cut levy to {whose}: its store is at the cap")
        } else {
            format!("paid a levy to {whose}")
        };
        w.note(id, text);
    }
}

/// The `civs` step, after eating: each civ's own clan is checked, its store spoils and what is
/// over the cap is lost.
pub fn upkeep(w: &mut World) {
    repair(w);
    crate::settle::upkeep(w);
    let ids: Vec<u32> = alive(w).map(|c| c.id).collect();
    for id in ids {
        let back = crate::exchange::pay_back(w, id, w.civs[&id].capital);
        let civ = w.civs.get_mut(&id).unwrap();
        crate::actors::spoil_keeping(&mut civ.store, back);
        let total = total(&civ.store);
        let mut lost = 0.0;
        if total > CIV.store_cap {
            take(&mut civ.store, total - CIV.store_cap);
            lost = total - CIV.store_cap;
        }
        civ.lost = lost;
        if lost > 0.0 {
            w.note(id, "its store is over its cap: food is lost".to_string());
        }
    }
}

/// What the pick shows of one civ.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Card {
    pub civ: u32,
    pub name: String,
    pub color: String,
    /// The capital's tile and hex.
    pub capital: usize,
    pub q: i32,
    pub r: i32,
    /// Its clans and their people.
    pub clans: usize,
    pub people: f64,
    /// Hearths on its land.
    pub hearths: usize,
    /// The three commonest terrains on its land and their share, ties by terrain index.
    pub terrain: Vec<(String, f64)>,
    /// Hex steps from its capital to the nearest other capital; none with no other civ.
    pub rival_steps: Option<i32>,
    /// Whether any other capital can be reached over passable land.
    pub rival_by_land: bool,
    /// The turn limit in force, in turns after the pick (`over::limit`).
    pub limit: u32,
}

/// One card per civ, in id order.
pub fn cards(w: &World) -> Vec<Card> {
    let owner: Vec<Option<u32>> = (0..w.tiles.len()).map(|i| tile_civ(w, i)).collect();
    w.civs
        .values()
        .map(|c| {
            let mine: Vec<usize> = (0..w.tiles.len()).filter(|&i| owner[i] == Some(c.id)).collect();
            let mut counts = [0usize; TERRAIN.len()];
            for &i in &mine {
                counts[w.tiles[i].terrain] += 1;
            }
            let mut order: Vec<usize> = (0..TERRAIN.len()).filter(|&t| counts[t] > 0).collect();
            order.sort_by_key(|&t| (std::cmp::Reverse(counts[t]), t));
            let terrain = order
                .into_iter()
                .take(3)
                .map(|t| (TERRAIN[t].name.to_string(), counts[t] as f64 / mine.len() as f64))
                .collect();
            let rivals: Vec<usize> = w.civs.values().filter(|o| o.id != c.id).map(|o| o.capital).collect();
            let by_land = cost_map(w, &[c.capital], f64::INFINITY, |i| passable(w, i));
            let h = w.tiles[c.capital].hex();
            let mine_clans = w.clans.values().filter(|k| k.civ == Some(c.id));
            Card {
                civ: c.id,
                name: c.name.clone(),
                color: c.color.clone(),
                capital: c.capital,
                q: h.q,
                r: h.r,
                clans: mine_clans.clone().count(),
                people: mine_clans.map(|k| k.people).sum(),
                hearths: mine.iter().filter(|&&i| is_hearth(&w.tiles[i])).count(),
                terrain,
                rival_steps: rivals.iter().map(|&t| steps(w, c.capital, t)).min(),
                rival_by_land: rivals.iter().any(|t| by_land.contains_key(t)),
                limit: crate::over::limit(w),
            }
        })
        .collect()
}
