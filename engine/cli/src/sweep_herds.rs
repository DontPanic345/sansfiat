//! `sweep --judge`'s herds against the no-herds control (`Config.herds` off): per civ, the Standing a civ on
//! grass gains (its mean over +101 to +200, and its +200, less the control's), the herds it keeps, the
//! animals' share of its food, and the herders' and farmers' land and reach; per map and over the maps, the
//! starving clan-turns against the control's, and the festival-turns where animals traded. Every number is
//! in the JSON; the text prints each beside its control, with no verdict.

use engine::judge::Scores;
use engine::judge_herds::Group;
use serde::Serialize;

use crate::sweep_judge::{MapJudged, Report};

/// A civ is on grass when it farms under this share of its days at +200 in the no-herds control.
const GRASS: f64 = 0.1;

/// One civ on one map: its farming share in the control, whether it is on grass, its herds and animals'
/// share of food in the run, and its Standing gain over the run's +101 to +200 and at +200, each less the
/// control's.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct CivHerds {
    pub(crate) id: u32,
    pub(crate) control_share: f64,
    pub(crate) grass: bool,
    pub(crate) herding_200: u32,
    pub(crate) animals_200: f64,
    pub(crate) animal_share: f64,
    pub(crate) gain: f64,
    pub(crate) gain_200: f64,
}

/// A set of civs' gains: how many, their mean, the standard error (the population standard deviation over
/// the civs ÷ √n, as `probe-read.py` takes it), and how many gain.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct Gains {
    pub(crate) n: u32,
    pub(crate) mean: f64,
    pub(crate) se: f64,
    pub(crate) gaining: u32,
}

fn gains(v: &[f64]) -> Gains {
    let n = v.len();
    if n == 0 {
        return Gains::default();
    }
    let mean = v.iter().sum::<f64>() / n as f64;
    let sd = (v.iter().map(|g| (g - mean) * (g - mean)).sum::<f64>() / n as f64).sqrt();
    Gains { n: n as u32, mean, se: sd / (n as f64).sqrt(), gaining: v.iter().filter(|&&g| g > 0.0).count() as u32 }
}

/// One map's herds against its no-herds control: its civs, the grass civs' and the rest's gains (window and
/// +200), and the run's herds at +200 and food over the map, with the starving clan-turns beside the control's.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct MapHerds {
    pub(crate) civs: Vec<CivHerds>,
    pub(crate) grass: Gains,
    pub(crate) rest: Gains,
    pub(crate) grass_200: Gains,
    pub(crate) rest_200: Gains,
    pub(crate) herding_200: u32,
    pub(crate) herders: Group,
    pub(crate) farmers: Group,
    pub(crate) gatherers: Group,
    pub(crate) animal_share: f64,
    pub(crate) festival_animal_turns: u32,
    pub(crate) herders_starving: u32,
    pub(crate) herders_turns: u32,
    pub(crate) others_starving: u32,
    pub(crate) others_turns: u32,
    pub(crate) control_starving: u32,
    pub(crate) control_turns: u32,
}

/// Over the maps: the gains pooled over every civ of every map, the run's groups pooled before their
/// division, the starving clan-turns against the control's, and the map where starving is worst beside it.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct TotalHerds {
    pub(crate) civs: u32,
    pub(crate) grass_civs: u32,
    pub(crate) grass: Gains,
    pub(crate) grass_200: Gains,
    pub(crate) rest: Gains,
    pub(crate) rest_200: Gains,
    pub(crate) herding_200: u32,
    pub(crate) herders: Group,
    pub(crate) farmers: Group,
    pub(crate) gatherers: Group,
    pub(crate) animal_share: f64,
    pub(crate) festival_animal_turns: u32,
    pub(crate) herders_starving: u32,
    pub(crate) herders_turns: u32,
    pub(crate) others_starving: u32,
    pub(crate) others_turns: u32,
    pub(crate) control_starving: u32,
    pub(crate) control_turns: u32,
    /// Starving clan-turns per clan-turn, the run over the control; and the worst map's ratio, with its
    /// size and seed (`None` when no map's control starves).
    pub(crate) starving_ratio: f64,
    pub(crate) worst_map: Option<WorstMap>,
}

#[derive(Clone, Debug, Serialize)]
pub(crate) struct WorstMap {
    pub(crate) size: String,
    pub(crate) seed: u32,
    pub(crate) ratio: f64,
}

/// A civ's Standing at +200 from a run's scores.
fn standing_200(s: &Scores, civ: u32) -> f64 {
    s.standing.civs.iter().find(|c| c.id == civ).and_then(|c| c.at_200).unwrap_or(0.0)
}

fn rate(starving: u32, turns: u32) -> f64 {
    if turns == 0 {
        0.0
    } else {
        f64::from(starving) / f64::from(turns)
    }
}

/// One map's run read against its no-herds control.
pub(crate) fn map_herds(run: &Scores, control: &Scores) -> MapHerds {
    let civs: Vec<CivHerds> = run
        .herds
        .civs
        .iter()
        .map(|(&id, h)| {
            let control_share = control.fields.civs.get(&id).map_or(0.0, |f| f.farming_share_200);
            CivHerds {
                id,
                control_share,
                grass: control_share < GRASS,
                herding_200: h.herding_200,
                animals_200: h.animals_200,
                animal_share: h.animal_share(),
                gain: run.herds.standing_window.get(&id).copied().unwrap_or(0.0)
                    - control.herds.standing_window.get(&id).copied().unwrap_or(0.0),
                gain_200: standing_200(run, id) - standing_200(control, id),
            }
        })
        .collect();
    let of = |grass: bool, f: fn(&CivHerds) -> f64| -> Vec<f64> {
        civs.iter().filter(|c| c.grass == grass).map(f).collect()
    };
    let t = &run.herds.total;
    let c = &control.herds.total;
    MapHerds {
        grass: gains(&of(true, |c| c.gain)),
        rest: gains(&of(false, |c| c.gain)),
        grass_200: gains(&of(true, |c| c.gain_200)),
        rest_200: gains(&of(false, |c| c.gain_200)),
        herding_200: t.herding_200,
        herders: t.herders.clone(),
        farmers: t.farmers.clone(),
        gatherers: t.gatherers.clone(),
        animal_share: t.animal_share(),
        festival_animal_turns: run.herds.festival_animal_turns,
        herders_starving: t.herders_starving,
        herders_turns: t.herders_turns,
        others_starving: t.others_starving,
        others_turns: t.others_turns,
        control_starving: c.herders_starving + c.others_starving,
        control_turns: c.herders_turns + c.others_turns,
        civs,
    }
}

/// The herds over the judged maps, each civ's gains and the run's groups pooled before division.
pub(crate) fn total_herds(maps: &[MapJudged]) -> TotalHerds {
    let civs: Vec<&CivHerds> = maps.iter().flat_map(|m| &m.herds_vs_control.civs).collect();
    let pick = |grass: bool, f: fn(&CivHerds) -> f64| -> Vec<f64> {
        civs.iter().filter(|c| c.grass == grass).map(|c| f(c)).collect()
    };
    let mut herders = Group::default();
    let mut farmers = Group::default();
    let mut gatherers = Group::default();
    let mut pooled = engine::judge_herds::HerdCiv::default();
    let mut herding_200 = 0;
    let (mut control_starving, mut control_turns) = (0, 0);
    let mut worst: Option<WorstMap> = None;
    for m in maps {
        let h = &m.herds_vs_control;
        herders.add(&h.herders);
        farmers.add(&h.farmers);
        gatherers.add(&h.gatherers);
        pooled.add(&m.scores.herds.total);
        herding_200 += h.herding_200;
        control_starving += h.control_starving;
        control_turns += h.control_turns;
        let (run, control) = (
            rate(h.herders_starving + h.others_starving, h.herders_turns + h.others_turns),
            rate(h.control_starving, h.control_turns),
        );
        if control > 0.0 {
            let ratio = run / control;
            if worst.as_ref().is_none_or(|w| ratio > w.ratio) {
                worst = Some(WorstMap { size: m.size.clone(), seed: m.seed, ratio });
            }
        }
    }
    let starving: u32 =
        maps.iter().map(|m| m.herds_vs_control.herders_starving + m.herds_vs_control.others_starving).sum();
    let turns: u32 = maps.iter().map(|m| m.herds_vs_control.herders_turns + m.herds_vs_control.others_turns).sum();
    TotalHerds {
        civs: civs.len() as u32,
        grass_civs: pick(true, |c| c.gain).len() as u32,
        grass: gains(&pick(true, |c| c.gain)),
        grass_200: gains(&pick(true, |c| c.gain_200)),
        rest: gains(&pick(false, |c| c.gain)),
        rest_200: gains(&pick(false, |c| c.gain_200)),
        herding_200,
        herders,
        farmers,
        gatherers,
        animal_share: pooled.animal_share(),
        festival_animal_turns: maps.iter().map(|m| m.herds_vs_control.festival_animal_turns).sum(),
        herders_starving: maps.iter().map(|m| m.herds_vs_control.herders_starving).sum(),
        herders_turns: maps.iter().map(|m| m.herds_vs_control.herders_turns).sum(),
        others_starving: maps.iter().map(|m| m.herds_vs_control.others_starving).sum(),
        others_turns: maps.iter().map(|m| m.herds_vs_control.others_turns).sum(),
        control_starving,
        control_turns,
        starving_ratio: rate(starving, turns) / rate(control_starving, control_turns).max(f64::MIN_POSITIVE),
        worst_map: worst,
    }
}

fn group_line(name: &str, g: &Group) -> String {
    format!("{name} {} clans, {:.2} tiles a person, reach {:.2}", g.clans, g.tiles_per_person(), g.mean_reach())
}

/// The `herds` block of the text: a line per map, then the totals, each number beside its control.
pub(crate) fn print_herds(r: &Report) {
    println!("herds (against the no-herds control):");
    for m in &r.maps {
        let h = &m.herds_vs_control;
        let civs: Vec<String> = h
            .civs
            .iter()
            .map(|c| {
                let name = m.names.get(&c.id).cloned().unwrap_or_else(|| format!("civ {}", c.id));
                let tag = if c.grass { " grass" } else { "" };
                format!(
                    "{name}{tag} {:+.3} ({:+.3} at +200), animals {:.2} of food",
                    c.gain, c.gain_200, c.animal_share
                )
            })
            .collect();
        println!("  {:<6} seed {:>3}  {}", m.size, m.seed, civs.join("; "));
        println!(
            "         {}; {}; {}; festival-turns with animals traded {}",
            group_line("herders", &h.herders),
            group_line("farmers", &h.farmers),
            group_line("gatherers", &h.gatherers),
            h.festival_animal_turns,
        );
    }
    let t = &r.total.herds_vs_control;
    println!(
        "  standing, grass civs {} of {}: gain {:+.4} (s.e. {:.4}, {} of {} gaining); at +200 {:+.4} (s.e. {:.4}, {} gaining)",
        t.grass_civs, t.civs, t.grass.mean, t.grass.se, t.grass.gaining, t.grass.n, t.grass_200.mean, t.grass_200.se, t.grass_200.gaining,
    );
    println!(
        "  standing, the rest {} civs: gain {:+.4} (s.e. {:.4}, {} gaining); at +200 {:+.4}",
        t.rest.n, t.rest.mean, t.rest.se, t.rest.gaining, t.rest_200.mean,
    );
    println!(
        "  reach and tiles a person: herders {:.2} steps, {:.2} tiles; farmers {:.2} steps, {:.2} tiles; gatherers {:.2} steps, {:.2} tiles",
        t.herders.mean_reach(),
        t.herders.tiles_per_person(),
        t.farmers.mean_reach(),
        t.farmers.tiles_per_person(),
        t.gatherers.mean_reach(),
        t.gatherers.tiles_per_person(),
    );
    println!(
        "  animals: share of food {:.3}, herding clans at +200 {}, festival-turns with animals traded {}",
        t.animal_share, t.herding_200, t.festival_animal_turns
    );
    println!(
        "  starving: herders {} of {} clan-turns, others {} of {}; control {} of {}: ratio {:.2}{}",
        t.herders_starving,
        t.herders_turns,
        t.others_starving,
        t.others_turns,
        t.control_starving,
        t.control_turns,
        t.starving_ratio,
        t.worst_map
            .as_ref()
            .map_or(String::new(), |w| format!(", worst map {} seed {} at {:.2}", w.size, w.seed, w.ratio)),
    );
}
