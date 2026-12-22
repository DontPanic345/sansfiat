//! Herds in the judge: per civ and in total, the clans that herd and their animals and what their land
//! carries at +100 and +200; the animals' share of the food harvested from the pick to +200; the mean
//! Standing over +101 to +200; the tiles a person and the reach of herders, farmers and gatherers at +200;
//! the starving clan-turns; and the festival-turns where animals traded. `Watch` reads these after each
//! turn and reports them as the `herds` group; the world is only read.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::data::{ANIMALS, GOOD, N};
use crate::fields;
use crate::herds;
use crate::land;
use crate::world::World;

/// The clans of one kind at +200: how many, their people, the tiles they claim and the steps from home
/// to their furthest territory tile, summed over the clans.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Group {
    pub clans: u32,
    pub people: f64,
    pub tiles: f64,
    pub reach: f64,
}

impl Group {
    /// Adds `o`'s counts to these.
    pub fn add(&mut self, o: &Group) {
        self.clans += o.clans;
        self.people += o.people;
        self.tiles += o.tiles;
        self.reach += o.reach;
    }

    /// The tiles a person holds: pooled tiles over pooled people, 0 with no people.
    pub fn tiles_per_person(&self) -> f64 {
        if self.people > 0.0 {
            self.tiles / self.people
        } else {
            0.0
        }
    }

    /// The mean steps from home to the furthest tile, over the clans; 0 with none.
    pub fn mean_reach(&self) -> f64 {
        if self.clans > 0 {
            self.reach / f64::from(self.clans)
        } else {
            0.0
        }
    }
}

/// The herd counts of one civ's clans (or of every clan, for the total), summed over the turns read.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct HerdCiv {
    /// Clans with a herd (`Clan.herds` above 0) at +100 and +200, and their animals and what their land
    /// carries (`Clan.carry`).
    pub herding_100: u32,
    pub herding_200: u32,
    pub animals_100: f64,
    pub animals_200: f64,
    pub carry_100: f64,
    pub carry_200: f64,
    /// The animals harvested, and the food harvested, from the pick to +200.
    pub animal_harvest: f64,
    pub food_harvest: f64,
    /// Herders (`herds::herder`), farmers (`fields::farmer`) and gatherers at +200.
    pub herders: Group,
    pub farmers: Group,
    pub gatherers: Group,
    /// Starving clan-turns and clan-turns of herders, and of the other clans.
    pub herders_starving: u32,
    pub herders_turns: u32,
    pub others_starving: u32,
    pub others_turns: u32,
}

impl HerdCiv {
    /// Adds `o`'s counts to these.
    pub fn add(&mut self, o: &HerdCiv) {
        self.herding_100 += o.herding_100;
        self.herding_200 += o.herding_200;
        self.animals_100 += o.animals_100;
        self.animals_200 += o.animals_200;
        self.carry_100 += o.carry_100;
        self.carry_200 += o.carry_200;
        self.animal_harvest += o.animal_harvest;
        self.food_harvest += o.food_harvest;
        self.herders.add(&o.herders);
        self.farmers.add(&o.farmers);
        self.gatherers.add(&o.gatherers);
        self.herders_starving += o.herders_starving;
        self.herders_turns += o.herders_turns;
        self.others_starving += o.others_starving;
        self.others_turns += o.others_turns;
    }

    /// The animals' share of the food harvested from the pick to +200; 0 with no food.
    pub fn animal_share(&self) -> f64 {
        if self.food_harvest > 0.0 {
            self.animal_harvest / self.food_harvest
        } else {
            0.0
        }
    }
}

/// The herds group: per civ (every civ at the pick or founded since), the total over every clan
/// (unaligned clans too), each civ's mean Standing over +101 to +200, and the festival-turns where
/// animals traded (over every market, so not per civ).
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct HerdScores {
    pub civs: BTreeMap<u32, HerdCiv>,
    pub total: HerdCiv,
    pub standing_window: BTreeMap<u32, f64>,
    pub festival_animal_turns: u32,
}

/// The herd counts as the watch carries them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Herds {
    /// Counts by the clan's civ at the turn's end; `None` holds unaligned clans.
    by: BTreeMap<Option<u32>, HerdCiv>,
    /// The civs at the pick or founded since.
    civs: Vec<u32>,
    turns: u32,
    festival_animal_turns: u32,
}

/// The food a clan harvested this turn: what its people eat.
fn food(harvest: &[f64; N]) -> f64 {
    (0..N).filter(|&g| GOOD[g].eaten).map(|g| harvest[g]).sum()
}

/// The steps from a clan's home to its furthest territory tile.
fn reach(w: &World, home: usize, territory: &[usize]) -> f64 {
    territory.iter().map(|&t| land::steps(w, home, t)).max().unwrap_or(0) as f64
}

impl Herds {
    /// The civs at the pick.
    pub(crate) fn pick(w: &World) -> Herds {
        Herds { civs: w.civs.keys().copied().collect(), ..Default::default() }
    }

    /// Scores the turn that has just ended.
    pub(crate) fn turn(&mut self, w: &World) {
        self.turns += 1;
        let now = self.turns;
        for c in w.civs.keys() {
            if !self.civs.contains(c) {
                self.civs.push(*c);
            }
        }
        for c in w.clans.values() {
            let f = self.by.entry(c.civ).or_default();
            if now <= 200 {
                f.animal_harvest += c.harvest[ANIMALS];
                f.food_harvest += food(&c.harvest);
            }
            if herds::herder(c) {
                f.herders_turns += 1;
                f.herders_starving += c.starving as u32;
            } else {
                f.others_turns += 1;
                f.others_starving += c.starving as u32;
            }
            if now == 100 && c.herds > 0.0 {
                f.herding_100 += 1;
                f.animals_100 += c.stock();
                f.carry_100 += c.carry;
            }
            if now == 200 {
                if c.herds > 0.0 {
                    f.herding_200 += 1;
                    f.animals_200 += c.stock();
                    f.carry_200 += c.carry;
                }
                let kind = if herds::herder(c) {
                    &mut f.herders
                } else if fields::farmer(c) {
                    &mut f.farmers
                } else {
                    &mut f.gatherers
                };
                kind.clans += 1;
                kind.people += c.people;
                kind.tiles += c.territory.len() as f64;
                kind.reach += reach(w, c.home, &c.territory);
            }
        }
        self.festival_animal_turns += w.markets.values().filter(|m| m.ware[ANIMALS] > 0.0).count() as u32;
    }

    /// The group's scores: per civ, the total over every clan, each civ's mean Standing over +101 to +200
    /// (from the watch's Standing, index `k` k turns on), and the festival-turns.
    pub(crate) fn scores(&self, standing: &[BTreeMap<u32, f64>]) -> HerdScores {
        let civs: BTreeMap<u32, HerdCiv> =
            self.civs.iter().map(|&id| (id, self.by.get(&Some(id)).cloned().unwrap_or_default())).collect();
        let mut total = HerdCiv::default();
        for f in self.by.values() {
            total.add(f);
        }
        let standing_window = self
            .civs
            .iter()
            .map(|&id| {
                let win: Vec<f64> = standing.iter().skip(101).take(100).filter_map(|s| s.get(&id).copied()).collect();
                let mean = if win.is_empty() { 0.0 } else { win.iter().sum::<f64>() / win.len() as f64 };
                (id, mean)
            })
            .collect();
        HerdScores { civs, total, standing_window, festival_animal_turns: self.festival_animal_turns }
    }
}
