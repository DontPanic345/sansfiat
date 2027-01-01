//! Pack animals and horsemen in the judge. Per civ, every ten turns from the pick to +200: its ring at its
//! best-supplied army's stretch and the claimed tiles in it, its pack animals and its horsemen. Each turn:
//! the army-turns of horsemen, and those away from the civ's post and stores, where riders wait. Also the
//! claimed tiles horsemen took and the clans they won. `Watch` reads these after each turn and reports them
//! as the `pack` group; the world is only read.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::civs::alive;
use crate::claim;
use crate::data::Fighter;
use crate::events::{By, EventKind};
use crate::settle;
use crate::units::{self, Unit, UnitKind};
use crate::world::World;

/// A civ is sampled every this many turns, up to +200.
const EVERY: u32 = 10;
const TO: u32 = 200;

/// One civ over the watch: the means over its samples, and the horsemen's counts.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PackCiv {
    /// Samples taken while the civ was alive, and the means over them: its ring tiles (share under one at
    /// its best-supplied army's stretch, or bare with no army), those it claims, its pack animals and its
    /// horsemen.
    pub samples: u32,
    pub ring_mean: f64,
    pub claimed_ring_mean: f64,
    pub animals_mean: f64,
    pub horsemen_mean: f64,
    /// Army-turns with horsemen, those away from the civ's post and its stores, the claimed tiles its
    /// horsemen took, and the clans its horsemen won on their home.
    pub horse_turns: u32,
    pub horse_away: u32,
    pub claim_taken: u32,
    pub clans_won: u32,
}

/// The pack group: per civ (every civ at the pick or founded since), and the total over them.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct PackScores {
    pub civs: BTreeMap<u32, PackCiv>,
    pub total: PackCiv,
}

/// A civ's sums as the watch carries them.
#[derive(Clone, Debug, Default)]
struct Sums {
    samples: u32,
    ring: f64,
    claimed: f64,
    animals: f64,
    horsemen: f64,
    horse_turns: u32,
    horse_away: u32,
    claim_taken: u32,
    clans_won: u32,
}

impl Sums {
    fn add(&mut self, o: &Sums) {
        self.samples += o.samples;
        self.ring += o.ring;
        self.claimed += o.claimed;
        self.animals += o.animals;
        self.horsemen += o.horsemen;
        self.horse_turns += o.horse_turns;
        self.horse_away += o.horse_away;
        self.claim_taken += o.claim_taken;
        self.clans_won += o.clans_won;
    }

    fn civ(&self) -> PackCiv {
        let mean = |sum: f64| if self.samples > 0 { sum / f64::from(self.samples) } else { 0.0 };
        PackCiv {
            samples: self.samples,
            ring_mean: mean(self.ring),
            claimed_ring_mean: mean(self.claimed),
            animals_mean: mean(self.animals),
            horsemen_mean: mean(self.horsemen),
            horse_turns: self.horse_turns,
            horse_away: self.horse_away,
            claim_taken: self.claim_taken,
            clans_won: self.clans_won,
        }
    }
}

/// The pack counts as the watch carries them.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pack {
    sums: BTreeMap<u32, Sums>,
    /// Turns scored since the pick.
    turns: u32,
    /// The index of the first event not yet scored.
    mark: usize,
}

/// Whether an army carries horsemen.
fn horse(u: &Unit) -> bool {
    u.camp().is_some_and(|c| c.stack[Fighter::Horsemen.index()] > units::EPS)
}

impl Pack {
    /// The counts at the pick: a civ for each civ then.
    pub(crate) fn pick(w: &World) -> Pack {
        Pack { sums: w.civs.keys().map(|&id| (id, Sums::default())).collect(), turns: 0, mark: w.events.len() }
    }

    /// Scores the turn that has just ended.
    pub(crate) fn turn(&mut self, w: &World) {
        self.turns += 1;
        let now = self.turns;
        for e in &w.events[self.mark..] {
            match e.kind {
                EventKind::ClaimTaken => {
                    if let Some(u) = e.unit.and_then(|u| w.units.get(&u)).filter(|u| horse(u)) {
                        self.sums.entry(u.civ).or_default().claim_taken += e.amount.unwrap_or(0.0) as u32;
                    }
                }
                EventKind::ClanJoined if e.by == Some(By::Army) => {
                    if let Some(civ) = e.civ {
                        if w.units.values().any(|u| u.civ == civ && u.home == e.tile && horse(u)) {
                            self.sums.entry(civ).or_default().clans_won += 1;
                        }
                    }
                }
                _ => {}
            }
        }
        self.mark = w.events.len();

        for u in w.units.values().filter(|u| horse(u)) {
            let s = self.sums.entry(u.civ).or_default();
            s.horse_turns += 1;
            let post = units::post(w, u.civ);
            s.horse_away += (u.home != post && !settle::roots(w, u.civ).contains(&u.home)) as u32;
        }

        if now.is_multiple_of(EVERY) && now <= TO {
            for c in alive(w) {
                let armies: Vec<&Unit> =
                    w.units.values().filter(|u| u.civ == c.id && u.kind() == UnitKind::Camp).collect();
                let k = armies.iter().map(|u| u.stretch()).reduce(f64::min).unwrap_or(1.0);
                let ring = units::ring(w, c.id);
                let inside = |t: &usize| ring.get(t).is_some_and(|&s| s * k < 1.0);
                let s = self.sums.entry(c.id).or_default();
                s.samples += 1;
                s.ring += ring.values().filter(|&&share| share * k < 1.0).count() as f64;
                s.claimed += claim::held(w, c.id).iter().filter(|t| inside(t)).count() as f64;
                s.animals += armies.iter().map(|u| u.beasts).sum::<f64>();
                s.horsemen +=
                    armies.iter().filter_map(|u| u.camp()).map(|c| c.stack[Fighter::Horsemen.index()]).sum::<f64>();
            }
        }
    }

    /// The group's scores: per civ, and the total over civs.
    pub(crate) fn scores(&self) -> PackScores {
        let mut all = Sums::default();
        for s in self.sums.values() {
            all.add(s);
        }
        PackScores { civs: self.sums.iter().map(|(&id, s)| (id, s.civ())).collect(), total: all.civ() }
    }
}
