//! The jobs a clan's days go to. After its walks, a clan's labour is split over its jobs, each a row of
//! `Jobs`: gathering (the foods of the tiles it gathers), the field job (grain, `fields.rs`), the dig
//! job (the salt and obsidian of the tiles with a source, `sources.rs`) and the herd job (`herds.rs`). A row is a job's share of the
//! days, its tiles and its days on each tile. What a job makes is made where its row is read: gathering
//! in `reap::reap_within`, grain in `fields::sow`, and the dug goods here, from `GOOD[g].dig`. A new job is
//! a `Job` variant, a row built here from its tiles and share, and what it makes.

use crate::actors::{self, Route};
use crate::data::*;
use crate::fields;
use crate::herds;
use crate::market::Basket;
use crate::reap::Split;
use crate::world::World;

/// A job a clan's days go to. Each is a row of `Jobs`, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Gather,
    Fields,
    Dig,
    Herd,
}

/// One job: its share of the days after the routes, its tiles (indices into the territory), and what its
/// days come to on each of those tiles (`actors::split`).
pub struct Row {
    pub job: Job,
    pub share: f64,
    pub tiles: Vec<usize>,
    pub work: Vec<f64>,
}

impl Row {
    /// The row's work laid over `n` tiles: zero on every tile the job does not work.
    pub fn per_tile(&self, n: usize) -> Vec<f64> {
        let mut out = vec![0.0; n];
        for (&k, &g) in self.tiles.iter().zip(&self.work) {
            out[k] = g;
        }
        out
    }
}

/// A clan's days over its territory: a row a job, in `Job` order; what the dig row dug, by good; and where
/// it was dug, as (tile, good, amount) for each source tile.
pub struct Jobs {
    pub rows: Vec<Row>,
    pub dug: Basket,
    pub from: Vec<(usize, usize, f64)>,
}

impl Jobs {
    pub fn get(&self, job: Job) -> &Row {
        &self.rows[job as usize]
    }
}

/// `jobs` for clan `id`: `dig` is off while it starves (a starving clan leaves its sources: every day goes on
/// food), and its children's days (`Clan.nursing`) come off its labour.
#[allow(clippy::too_many_arguments)]
pub fn of_clan(
    w: &World,
    id: u32,
    people: f64,
    routes: &[Route],
    tiles: &[usize],
    yearly: &[f64],
    split: Split,
    gathers: &[bool],
) -> Jobs {
    let c = w.clans.get(&id);
    let dig = !c.is_some_and(|c| c.starving);
    let nursing = c.map_or(0.0, |c| c.nursing);
    jobs(w, people, routes, tiles, yearly, split, gathers, dig, nursing)
}

/// The jobs of a clan's labour over `tiles` (its territory, with `yearly` walks): gathering at
/// `1 − fields − herds` over the tiles `gathers` marks, the herd job at `split.herds` over those of them with
/// grazing (its walks weighed at `HERD.walk`), the field job at `fields` over the tiles with ground that yields, and the
/// dig job at `SOURCE.share` over the tiles with a source it gathers, taken from the other two by their
/// shares. A field tile is a tile with ground that yields: days are not sown on grain still wild. With no
/// field tile, `fields` gives nothing and all labour gathers; with no source tile, or with `dig` off, there is
/// no dig job. `nursing` days (its children's, `Clan.nursing`) come off its labour first, as its routes' do.
#[allow(clippy::too_many_arguments)]
pub fn jobs(
    w: &World,
    people: f64,
    routes: &[Route],
    tiles: &[usize],
    yearly: &[f64],
    split: Split,
    gathers: &[bool],
    dig: bool,
    nursing: f64,
) -> Jobs {
    let fk: Vec<usize> = (0..tiles.len())
        .filter(|&k| fields::ground(w, tiles[k]) > 0.0 && fields::yield_a_day(w, tiles[k]) > 0.0)
        .collect();
    let f = if fk.is_empty() { 0.0 } else { split.fields };
    let gk: Vec<usize> = (0..tiles.len()).filter(|&k| gathers[k]).collect();
    let sk: Vec<usize> =
        (0..tiles.len()).filter(|&k| dig && gathers[k] && w.tiles[tiles[k]].source.is_some()).collect();
    let d = if sk.is_empty() { 0.0 } else { SOURCE.share };
    let hk: Vec<usize> =
        (0..tiles.len()).filter(|&k| split.herds > 0.0 && gathers[k] && herds::graze(w, tiles[k]) > 0.0).collect();
    let h = if hk.is_empty() { 0.0 } else { split.herds.min(1.0 - f) };
    // Each job, its base share and its tiles. The dig job takes its share `d` out of every other's base.
    let defs = [(Job::Gather, 1.0 - f - h, gk), (Job::Fields, f, fk), (Job::Dig, d, sk), (Job::Herd, h, hk)];
    let shares = defs.each_ref().map(|&(job, base, _)| if job == Job::Dig { base } else { base - d * base });
    let walks: Vec<Vec<f64>> = defs
        .iter()
        .map(|(job, _, k)| {
            let weight = if *job == Job::Herd { HERD.walk } else { 1.0 };
            k.iter().map(|&k| yearly[k] * weight).collect()
        })
        .collect();
    let parts = actors::split(people, (people * CLAN.work - nursing).max(0.0), routes, &shares, &walks);
    let rows: Vec<Row> = defs
        .into_iter()
        .zip(shares)
        .zip(parts)
        .map(|(((job, _, tiles), share), work)| Row { job, share, tiles, work })
        .collect();
    let mut dug: Basket = [0.0; N];
    let mut from = Vec::new();
    let dig_row = &rows[Job::Dig as usize];
    for (&k, &days) in dig_row.tiles.iter().zip(&dig_row.work) {
        if let Some(g) = w.tiles[tiles[k]].source {
            let got = days * GOOD[g].dig;
            dug[g] += got;
            from.push((tiles[k], g, got));
        }
    }
    Jobs { rows, dug, from }
}
