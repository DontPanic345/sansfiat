//! `sweep --judge`'s beer against the no-beer control (`Config.beer` off): per map and over the maps, the
//! clans at a civ's markets at +200 and their mean over the turns, the capitals that read as towns, the
//! civ stores holding salt or obsidian at +200, the beer brewed and given a turn, the turns a feast was held
//! and the first after the pick, and the clans joined, the clans and land changing hands, the starving
//! clan-turns, the people, the capitals fallen and the conquests before the limit. Every number is in the
//! JSON; the text prints each beside its control, with no verdict.

use engine::judge::Scores;
use engine::{stats, World};
use serde::Serialize;

use crate::sweep_judge::MapJudged;

/// One run's beer and what it did, summed over its civs and turns: the counts the control is read beside.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct BeerCounts {
    pub(crate) clans_200: u32,
    pub(crate) clans_mean: f64,
    pub(crate) capital_towns_200: u32,
    pub(crate) capital_towns_mean: f64,
    pub(crate) capitals_200: u32,
    pub(crate) wares_200: u32,
    pub(crate) brewed_mean: f64,
    pub(crate) given_mean: f64,
    pub(crate) feast_turns: u32,
    /// The first feast, in turns after the pick (`None` with none), the earliest over the maps.
    pub(crate) first_feast: Option<u32>,
    pub(crate) civs_feasting: u32,
    pub(crate) clans_joined: u32,
    pub(crate) clans_changed: u32,
    pub(crate) land_changed: u32,
    pub(crate) starving: u32,
    pub(crate) clan_turns: u32,
    /// The people at the run's end (as `sweep_judge`'s armies read them).
    pub(crate) people: f64,
    pub(crate) capitals_fallen: u32,
    pub(crate) conquests: u32,
}

impl BeerCounts {
    /// Adds `o`'s counts to these; the first feast is the earliest of the two.
    fn add(&mut self, o: &BeerCounts) {
        self.clans_200 += o.clans_200;
        self.clans_mean += o.clans_mean;
        self.capital_towns_200 += o.capital_towns_200;
        self.capital_towns_mean += o.capital_towns_mean;
        self.capitals_200 += o.capitals_200;
        self.wares_200 += o.wares_200;
        self.brewed_mean += o.brewed_mean;
        self.given_mean += o.given_mean;
        self.feast_turns += o.feast_turns;
        self.first_feast = match (self.first_feast, o.first_feast) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        };
        self.civs_feasting += o.civs_feasting;
        self.clans_joined += o.clans_joined;
        self.clans_changed += o.clans_changed;
        self.land_changed += o.land_changed;
        self.starving += o.starving;
        self.clan_turns += o.clan_turns;
        self.people += o.people;
        self.capitals_fallen += o.capitals_fallen;
        self.conquests += o.conquests;
    }
}

/// One map's beer against its control.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct MapBeer {
    pub(crate) run: BeerCounts,
    pub(crate) control: BeerCounts,
}

/// Over the maps: the counts summed, the first feast the earliest.
#[derive(Clone, Debug, Default, Serialize)]
pub(crate) struct TotalBeer {
    pub(crate) run: BeerCounts,
    pub(crate) control: BeerCounts,
}

/// What one run's beer did, as the control is read beside it. `w` is the run's world (for the people).
fn counts_of(s: &Scores, w: &World) -> BeerCounts {
    let b = &s.beer;
    let t = &b.total;
    let herds = &s.herds.total;
    BeerCounts {
        clans_200: t.clans_200,
        clans_mean: t.clans_mean,
        capital_towns_200: t.capital_town_200,
        capital_towns_mean: t.capital_town_mean,
        capitals_200: b.capitals_200,
        wares_200: t.wares_200,
        brewed_mean: t.brewed_mean,
        given_mean: t.given_mean,
        feast_turns: t.feast_turns,
        first_feast: b.first_feast,
        civs_feasting: b.civs_feasting,
        clans_joined: s.motion.clans_joined,
        clans_changed: s.motion.clans_changed,
        land_changed: s.motion.land_changed,
        starving: herds.herders_starving + herds.others_starving,
        clan_turns: herds.herders_turns + herds.others_turns,
        people: stats::summary(w).people,
        capitals_fallen: s.end.capitals_fallen,
        conquests: s.end.over.as_ref().is_some_and(|o| o.why == "conquest") as u32,
    }
}

/// One map's run read against its no-beer control. `w` and `control_w` are the worlds the two were scored in.
pub(crate) fn map_beer(run: &Scores, control: &Scores, w: &World, control_w: &World) -> MapBeer {
    MapBeer { run: counts_of(run, w), control: counts_of(control, control_w) }
}

/// The beer control over the judged maps: the counts summed.
pub(crate) fn total_beer(maps: &[MapJudged]) -> TotalBeer {
    let mut total = TotalBeer::default();
    for m in maps {
        total.run.add(&m.beer_vs_control.run);
        total.control.add(&m.beer_vs_control.control);
    }
    total
}

fn turns(first: Option<u32>) -> String {
    first.map_or("none".to_string(), |t| format!("+{t}"))
}

fn counts_line(label: &str, r: &BeerCounts, c: &BeerCounts) -> String {
    format!(
        "{label}: clans at civ markets +200 {} vs {} (mean {:.1} vs {:.1}), capital towns +200 {} vs {} (mean {:.2} vs {:.2}) \
         of capitals {} vs {}, civ stores with salt or obsidian {} vs {}; beer brewed {:.2} vs {:.2} and given {:.2} vs {:.2} a turn; \
         feast turns {} vs {} (first {} vs {}, civs feasting {} vs {}); clans joined {} vs {}, clans changed {} vs {}, land changed {} vs {}, \
         starving {} of {} vs {} of {}, people {:.0} vs {:.0}, capitals fallen {} vs {}, conquests before the limit {} vs {}",
        r.clans_200,
        c.clans_200,
        r.clans_mean,
        c.clans_mean,
        r.capital_towns_200,
        c.capital_towns_200,
        r.capital_towns_mean,
        c.capital_towns_mean,
        r.capitals_200,
        c.capitals_200,
        r.wares_200,
        c.wares_200,
        r.brewed_mean,
        c.brewed_mean,
        r.given_mean,
        c.given_mean,
        r.feast_turns,
        c.feast_turns,
        turns(r.first_feast),
        turns(c.first_feast),
        r.civs_feasting,
        c.civs_feasting,
        r.clans_joined,
        c.clans_joined,
        r.clans_changed,
        c.clans_changed,
        r.land_changed,
        c.land_changed,
        r.starving,
        r.clan_turns,
        c.starving,
        c.clan_turns,
        r.people,
        c.people,
        r.capitals_fallen,
        c.capitals_fallen,
        r.conquests,
        c.conquests,
    )
}

/// The `beer` block of the text: a line per map, then the totals, each number beside its control.
pub(crate) fn print_beer(maps: &[MapJudged], total: &TotalBeer) {
    println!("beer (against the no-beer control):");
    for m in maps {
        let b = &m.beer_vs_control;
        println!("  {:<6} seed {:>3}  {}", m.size, m.seed, counts_line("beer", &b.run, &b.control));
    }
    println!("  total: {}", counts_line("beer", &total.run, &total.control));
}
