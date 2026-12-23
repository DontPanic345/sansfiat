//! `sweep --judge`'s pack animals against the no-pack control (`Config.pack` off): per civ with mean pack
//! animals above 0.1, its ring tiles and claimed ring tiles beside its own in the control, and how many
//! gain; per map and over the maps, the claimed tiles taken, the land changed, the people fallen, the
//! capitals fallen, the conquests before the limit, the earliest fall after the pick, the hungry share of
//! the armies outside the capital's ring, the camps lost and the starving clan-turns; and the horsemen's
//! turns away, the tiles they took and the clans they won. Every number is in the JSON; the text prints
//! each beside its control, with no verdict.

use engine::judge::Scores;
use engine::World;
use serde::Serialize;

use crate::sweep_judge::{MapJudged, Report};

/// A civ's pack animals must average above this over its samples for it to be paired.
const ANIMALS: f64 = 0.1;

/// One civ with pack animals, its ring and claimed ring tiles in the run and in its own control.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CivPack {
    pub(crate) id: u32,
    pub(crate) animals: f64,
    pub(crate) ring: f64,
    pub(crate) ring_control: f64,
    pub(crate) claimed: f64,
    pub(crate) claimed_control: f64,
    pub(crate) gain_ring: f64,
    pub(crate) gain_claimed: f64,
}

/// The paired civs: how many, their mean ring and claimed ring tiles in the run and the control, and how
/// many gain in each.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Pairs {
    pub(crate) n: u32,
    pub(crate) ring: f64,
    pub(crate) ring_control: f64,
    pub(crate) ring_gaining: u32,
    pub(crate) claimed: f64,
    pub(crate) claimed_control: f64,
    pub(crate) claimed_gaining: u32,
}

/// What a run did, summed over its civs and turns: the counts the control is read beside.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Counts {
    pub(crate) claim_taken: u32,
    pub(crate) land_changed: u32,
    pub(crate) fight_taken: u32,
    pub(crate) capitals_fallen: u32,
    pub(crate) conquests: u32,
    /// The earliest capital fall, in turns after the pick (`None` with none).
    pub(crate) earliest_fall: Option<u32>,
    pub(crate) army_far: u32,
    pub(crate) army_far_hungry: u32,
    pub(crate) camps_lost: u32,
    pub(crate) starving: u32,
    pub(crate) clan_turns: u32,
    /// The horsemen's army-turns, those away from the post and stores, the tiles they took and the clans
    /// they won (all 0 in the control, where nobody rides).
    pub(crate) horse_turns: u32,
    pub(crate) horse_away: u32,
    pub(crate) horse_claims: u32,
    pub(crate) clans_won: u32,
}

impl Counts {
    /// Adds `o`'s counts to these; the earliest fall is the least of the two.
    fn add(&mut self, o: &Counts) {
        self.claim_taken += o.claim_taken;
        self.land_changed += o.land_changed;
        self.fight_taken += o.fight_taken;
        self.capitals_fallen += o.capitals_fallen;
        self.conquests += o.conquests;
        self.earliest_fall = match (self.earliest_fall, o.earliest_fall) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.army_far += o.army_far;
        self.army_far_hungry += o.army_far_hungry;
        self.camps_lost += o.camps_lost;
        self.starving += o.starving;
        self.clan_turns += o.clan_turns;
        self.horse_turns += o.horse_turns;
        self.horse_away += o.horse_away;
        self.horse_claims += o.horse_claims;
        self.clans_won += o.clans_won;
    }

    /// The hungry share of the army-turns outside the capital's ring; 0 with none.
    pub(crate) fn far_hungry_share(&self) -> f64 {
        if self.army_far > 0 {
            f64::from(self.army_far_hungry) / f64::from(self.army_far)
        } else {
            0.0
        }
    }
}

/// One map's pack animals against its control.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct MapPacks {
    pub(crate) civs: Vec<CivPack>,
    pub(crate) pairs: Pairs,
    pub(crate) run: Counts,
    pub(crate) control: Counts,
}

/// Over the maps: the pairs pooled, and the counts summed.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TotalPacks {
    pub(crate) civs: Vec<CivPack>,
    pub(crate) pairs: Pairs,
    pub(crate) run: Counts,
    pub(crate) control: Counts,
}

fn mean(sum: f64, n: u32) -> f64 {
    if n > 0 {
        sum / f64::from(n)
    } else {
        0.0
    }
}

/// The pairs' summary: means over the civs and how many gain.
fn pairs_of(civs: &[CivPack]) -> Pairs {
    let n = civs.len() as u32;
    let sum = |f: fn(&CivPack) -> f64| civs.iter().map(f).sum::<f64>();
    Pairs {
        n,
        ring: mean(sum(|c| c.ring), n),
        ring_control: mean(sum(|c| c.ring_control), n),
        ring_gaining: civs.iter().filter(|c| c.gain_ring > 0.0).count() as u32,
        claimed: mean(sum(|c| c.claimed), n),
        claimed_control: mean(sum(|c| c.claimed_control), n),
        claimed_gaining: civs.iter().filter(|c| c.gain_claimed > 0.0).count() as u32,
    }
}

/// What one run did, as the control is read beside it. `w` is the run's world (for the fallen civs and the
/// camps they lost) and `pick` the turn the watch began at.
fn counts_of(s: &Scores, w: &World, pick: u32) -> Counts {
    let earliest_fall = w.civs.values().filter_map(|c| c.fallen.and_then(|f| f.0.checked_sub(pick))).min();
    let herds = &s.herds.total;
    Counts {
        claim_taken: s.motion.claim_taken,
        land_changed: s.motion.land_changed,
        fight_taken: s.fight.taken,
        capitals_fallen: s.end.capitals_fallen,
        conquests: s.end.over.as_ref().is_some_and(|o| o.why == "conquest") as u32,
        earliest_fall,
        army_far: s.supply.total.army_far,
        army_far_hungry: s.supply.total.army_far_hungry,
        camps_lost: w.civs.values().map(|c| c.army.lost).sum(),
        starving: herds.herders_starving + herds.others_starving,
        clan_turns: herds.herders_turns + herds.others_turns,
        horse_turns: s.pack.total.horse_turns,
        horse_away: s.pack.total.horse_away,
        horse_claims: s.pack.total.claim_taken,
        clans_won: s.pack.total.clans_won,
    }
}

/// One map's run read against its no-pack control. `pick` is the watch's pick; the worlds are the run's and
/// the control's.
pub(crate) fn map_packs(run: &Scores, control: &Scores, w: &World, control_w: &World, pick: u32) -> MapPacks {
    let civs: Vec<CivPack> = run
        .pack
        .civs
        .iter()
        .filter(|(_, p)| p.animals_mean > ANIMALS)
        .map(|(&id, p)| {
            let c = control.pack.civs.get(&id).cloned().unwrap_or_default();
            CivPack {
                id,
                animals: p.animals_mean,
                ring: p.ring_mean,
                ring_control: c.ring_mean,
                claimed: p.claimed_ring_mean,
                claimed_control: c.claimed_ring_mean,
                gain_ring: p.ring_mean - c.ring_mean,
                gain_claimed: p.claimed_ring_mean - c.claimed_ring_mean,
            }
        })
        .collect();
    MapPacks {
        pairs: pairs_of(&civs),
        civs,
        run: counts_of(run, w, pick),
        control: counts_of(control, control_w, pick),
    }
}

/// The pack control over the judged maps: the paired civs pooled, the counts summed.
pub(crate) fn total_packs(maps: &[MapJudged]) -> TotalPacks {
    let civs: Vec<CivPack> = maps.iter().flat_map(|m| m.packs_vs_control.civs.clone()).collect();
    let mut run = Counts::default();
    let mut control = Counts::default();
    for m in maps {
        run.add(&m.packs_vs_control.run);
        control.add(&m.packs_vs_control.control);
    }
    TotalPacks { pairs: pairs_of(&civs), civs, run, control }
}

fn pair_line(c: &CivPack, name: &str) -> String {
    format!(
        "{name} animals {:.2}: ring {:.1} vs {:.1}, claimed {:.1} vs {:.1}",
        c.animals, c.ring, c.ring_control, c.claimed, c.claimed_control
    )
}

fn pairs_line(label: &str, p: &Pairs) -> String {
    format!(
        "{label} {} civs with animals: ring {:.1} vs {:.1} ({} gain), claimed ring {:.1} vs {:.1} ({} gain)",
        p.n, p.ring, p.ring_control, p.ring_gaining, p.claimed, p.claimed_control, p.claimed_gaining
    )
}

fn counts_line(label: &str, r: &Counts, c: &Counts) -> String {
    let fall = |f: Option<u32>| f.map_or("none".to_string(), |t| format!("+{t}"));
    format!(
        "{label}: claimed tiles taken {} vs {}, land changed {} vs {}, fight taken {} vs {}, capitals fallen {} vs {}, \
         conquests before the limit {} vs {}, earliest fall {} vs {}, army-far hungry {:.3} ({} of {}) vs {:.3} ({} of {}), \
         camps lost {} vs {}, starving {} of {} vs {} of {}; horsemen away {} of {}, claimed tiles taken {}, clans won {}",
        r.claim_taken,
        c.claim_taken,
        r.land_changed,
        c.land_changed,
        r.fight_taken,
        c.fight_taken,
        r.capitals_fallen,
        c.capitals_fallen,
        r.conquests,
        c.conquests,
        fall(r.earliest_fall),
        fall(c.earliest_fall),
        r.far_hungry_share(),
        r.army_far_hungry,
        r.army_far,
        c.far_hungry_share(),
        c.army_far_hungry,
        c.army_far,
        r.camps_lost,
        c.camps_lost,
        r.starving,
        r.clan_turns,
        c.starving,
        c.clan_turns,
        r.horse_away,
        r.horse_turns,
        r.horse_claims,
        r.clans_won,
    )
}

/// The `packs` block of the text: a line per map and civ, then the totals, each number beside its control.
pub(crate) fn print_packs(r: &Report) {
    println!("packs (against the no-pack control):");
    for m in &r.maps {
        let p = &m.packs_vs_control;
        let civs: Vec<String> = p
            .civs
            .iter()
            .map(|c| {
                let name = m.names.get(&c.id).cloned().unwrap_or_else(|| format!("civ {}", c.id));
                pair_line(c, &name)
            })
            .collect();
        println!(
            "  {:<6} seed {:>3}  {}",
            m.size,
            m.seed,
            if civs.is_empty() { "no civ keeps animals".to_string() } else { civs.join("; ") }
        );
        println!("         {}", pairs_line("pairs", &p.pairs));
        println!("         {}", counts_line("counts", &p.run, &p.control));
    }
    let t = &r.total.packs_vs_control;
    println!("  total: {}", pairs_line("pairs", &t.pairs));
    println!("  total: {}", counts_line("counts", &t.run, &t.control));
}
