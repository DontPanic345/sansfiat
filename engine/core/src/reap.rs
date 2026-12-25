//! What a clan's labour on its tiles yields, and what land is worth to it. `reap` divides a clan's
//! gathering and field days over the tiles it works and caps the takes at what the tiles hold;
//! `worth`, `value` and `site_value` score a territory by the food that labour would bring it, less
//! the walks to it. The move and harvest steps in `clans.rs` call these, and so do the farmer's home step.

use crate::actors::{self, Route, Walks};
use crate::clans::{nutrition, Clan};
use crate::data::*;
use crate::fields;
use crate::herds;
use crate::jobs::{self, Job};
use crate::market::{sum, total, Basket};
use crate::world::World;

/// The walks from `home` to each tile of `territory` (sorted), and each one's yearly cost at
/// `CLAN.inside`.
pub fn walks(w: &World, home: usize, territory: &[usize]) -> (Walks, Vec<f64>) {
    let walks = Walks::new(w, home, territory);
    let yearly = walks.yearly(CLAN.inside);
    (walks, yearly)
}

/// Which herd a clan's herding reckons with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Head {
    /// The steady herd, at `HERD.keep` of what its land carries: what planning weighs, so a new herd is
    /// worth what it will yield and not this turn's increase.
    #[default]
    Steady,
    /// The breeding stock the clan has: what the harvest breeds and reaps.
    Stock(f64),
}

/// How a clan's days are split over its fields and its herd (the rest gathers), and the herd reckoned with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Split {
    /// The share to fields (`Clan.fields`).
    pub fields: f64,
    /// The most the herd takes (`Clan.herds`); it takes less while smaller than its land carries.
    pub herds: f64,
    pub head: Head,
    /// The share to trading (`Clan.trade`).
    pub trade: f64,
}

impl Split {
    /// `clan`'s shares, weighing the steady herd.
    pub fn planned(clan: &Clan) -> Split {
        Split { fields: clan.fields, herds: clan.herds, head: Head::Steady, trade: clan.trade }
    }

    /// `clan`'s shares with the herd it has.
    pub fn actual(clan: &Clan) -> Split {
        Split { head: Head::Stock(clan.stock()), ..Split::planned(clan) }
    }
}

/// What a clan's labour reaps from its tiles in a turn: gathered food per tile, the field grain per tile
/// and the field days per tile (`reap`).
pub struct Reaped {
    /// What its source job gathered, by good. `reap` caps it at what the clan holds (`SOURCE.hold`);
    /// `reap_within` gives what the days would.
    pub dug: Basket,
    /// Where `dug` was dug: (tile, good, amount), after `reap`'s cap.
    pub dug_at: Vec<(usize, usize, f64)>,
    /// Gathered food per tile, taken from its stock: what `harvest` takes and what `wear` sees.
    pub takes: Vec<Basket>,
    /// Field grain per tile, drawn from no stock.
    pub grain: Vec<f64>,
    /// Field days per tile, never above the room the tile leaves the clan (`fields::room`).
    pub days: Vec<f64>,
    /// Animals taken from the herd into the harvest.
    pub herd: f64,
    /// What the herd bred (or lost, above what its land carries) before the take.
    pub change: f64,
    /// The animals the herd's land carries, at the share's full days.
    pub carry: f64,
    /// The days worked at brewing (`Job::Brew`).
    pub brewing: f64,
    /// The days each job takes, by `Job` (`jobs::Jobs.days`).
    pub worked: [f64; jobs::JOBS],
}

impl Reaped {
    /// Nothing reaped from `n` tiles.
    pub fn empty(n: usize) -> Reaped {
        Reaped {
            dug: [0.0; N],
            dug_at: Vec::new(),
            takes: vec![[0.0; N]; n],
            grain: vec![0.0; n],
            days: vec![0.0; n],
            herd: 0.0,
            change: 0.0,
            carry: 0.0,
            brewing: 0.0,
            worked: [0.0; jobs::JOBS],
        }
    }

    /// The whole harvest: gathered food, field grain and the herd's take.
    pub fn food(&self) -> Basket {
        let mut food = sum(&self.takes);
        food[GRAIN] += self.grain.iter().sum::<f64>();
        food[ANIMALS] += self.herd;
        food
    }
}

/// What clan `id` with `people` and `store` (its larder), paying `routes`, would reap from each tile of
/// `tiles` this turn with `yearly` walks and its days split at `split` (`jobs::jobs`): their gathering
/// labour divided over the tiles that `gathers` marks, each tile's take taking its foods in proportion to
/// stock at `harvest_labour` a unit (less by its tools, `actors::tool_edge`), up to `take_rate` of the stock; and each field tile's days
/// (`fields::sow`, capped at the room `fields::room` leaves `id`) taking their grain; and the herd breeding
/// and giving up what stands past its keep (`herds.rs`). Then gathering, field grain and the herd's take
/// together come to at most `surplus_target × people` less the store, by one factor on every
/// tile. Fields count only once `fields::open`.
#[allow(clippy::too_many_arguments)]
pub fn reap(
    w: &World,
    id: u32,
    people: f64,
    store: &Basket,
    routes: &[Route],
    tiles: &[usize],
    yearly: &[f64],
    split: Split,
    gathers: &[bool],
) -> Reaped {
    let budget = (CLAN.surplus_target * people - total(store)).max(0.0);
    let edge = actors::tool_edge(store, people);
    let mut reaped = reap_within(w, id, people, routes, tiles, yearly, split, gathers, budget, edge);
    // A clan gathers a source's good only up to what it holds of it (`SOURCE.hold`).
    for (g, have) in store.iter().enumerate() {
        let held = reaped.dug[g].min((SOURCE.hold * people - have).max(0.0));
        let scale = if reaped.dug[g] > 0.0 { held / reaped.dug[g] } else { 0.0 };
        for d in reaped.dug_at.iter_mut().filter(|d| d.1 == g) {
            d.2 *= scale;
        }
        reaped.dug[g] = held;
    }
    reaped
}

/// `reap` within `budget`: gathering, field grain and the herd's take together come to at most `budget`,
/// by one factor on every tile; what the factor leaves of the take stays in the herd. Gathering labour counts `edge` times over (its tools).
#[allow(clippy::too_many_arguments)]
fn reap_within(
    w: &World,
    id: u32,
    people: f64,
    routes: &[Route],
    tiles: &[usize],
    yearly: &[f64],
    split: Split,
    gathers: &[bool],
    budget: f64,
    edge: f64,
) -> Reaped {
    let split = Split { fields: if fields::open(w) { split.fields } else { 0.0 }, ..split };
    let mut j = jobs::of_clan(w, id, people, routes, tiles, yearly, split, gathers);
    let (mut carry, mut change, mut herd) = (0.0, 0.0, 0.0);
    if split.herds > 0.0 {
        let row = j.get(Job::Herd);
        let on: Vec<usize> = row.tiles.iter().map(|&k| tiles[k]).collect();
        carry = herds::carries(w, &on, &row.work);
        let head = match split.head {
            Head::Steady => HERD.keep * carry,
            Head::Stock(h) => h,
        };
        change = herds::breed(head, carry);
        herd = herds::take(head, change, carry);
        // The herd takes the days its animals need: the rest go back to the other jobs.
        let used = if carry > 0.0 { split.herds * (head / carry).min(1.0) } else { split.herds };
        j = jobs::of_clan(w, id, people, routes, tiles, yearly, Split { herds: used, ..split }, gathers);
    }
    let work = j.get(Job::Gather).per_tile(tiles.len());
    let field = &j.get(Job::Fields);
    let mut takes: Vec<Basket> = Vec::with_capacity(tiles.len());
    let mut total = 0.0;
    for (&t, &labour) in tiles.iter().zip(&work) {
        let stock = &w.tiles[t].stock;
        let held: f64 = stock.iter().sum();
        if held <= 0.0 || labour <= 0.0 || w.tiles[t].fallow > 0 {
            takes.push([0.0; N]);
            continue;
        }
        let amount = (labour * edge / CLAN.harvest_labour).min(CLAN.take_rate * held);
        total += amount;
        takes.push(stock.map(|s| amount * s / held));
    }
    let field_tiles: Vec<usize> = field.tiles.iter().map(|&k| tiles[k]).collect();
    let days_on = fields::sow(w, id, &field_tiles, &field.work);
    let mut days = vec![0.0; tiles.len()];
    let mut grain = vec![0.0; tiles.len()];
    for ((&k, &t), &d) in field.tiles.iter().zip(&field_tiles).zip(&days_on) {
        days[k] = d;
        grain[k] = d * fields::yield_a_day(w, t);
    }
    total += grain.iter().sum::<f64>() + herd;
    if total > budget {
        let scale = budget / total;
        herd *= scale;
        for t in &mut takes {
            *t = t.map(|x| x * scale);
        }
        for g in grain.iter_mut().chain(days.iter_mut()) {
            *g *= scale;
        }
    }
    let brewing = j.get(Job::Brew).work.iter().sum();
    let worked = j.days;
    Reaped { dug: j.dug, dug_at: j.from, takes, grain, days, herd, change, carry, brewing, worked }
}

/// Whether `territory` would harvest the clan's whole target this turn (`reap` scaled down to
/// it, or nothing left to harvest for): a clan short of it wants more land.
pub fn at_target(w: &World, clan: &Clan, territory: &[usize]) -> bool {
    let larder = clan.larder();
    let budget = (CLAN.surplus_target * clan.people - total(&larder)).max(0.0);
    let (_, yearly) = walks(w, clan.home, territory);
    let gathers = reckoned(w, clan.id, territory);
    let split = Split::actual(clan);
    let food = reap(w, clan.id, clan.people, &larder, &clan.routes, territory, &yearly, split, &gathers).food();
    total(&food) >= budget - 1e-9
}

/// Which of `tiles` clan `id` reckons it will claim: those held by nobody or by it. Planning counts a
/// tile it would add as its own; the harvest counts only the claims it holds (`homes::gathers`).
fn reckoned(w: &World, id: u32, tiles: &[usize]) -> Vec<bool> {
    tiles.iter().map(|&t| w.tiles[t].claim.is_none_or(|held| held == id)).collect()
}

/// How well `territory` (sorted) from `home` would feed clan `id` with `people` and `store`, paying
/// `routes`, this turn from the current stock: the nutrition per person of the store and the harvest.
#[allow(clippy::too_many_arguments)]
pub(crate) fn worth(
    w: &World,
    id: u32,
    people: f64,
    store: &Basket,
    routes: &[Route],
    home: usize,
    territory: &[usize],
    split: Split,
) -> f64 {
    let (_, yearly) = walks(w, home, territory);
    let gathers = reckoned(w, id, territory);
    let reaped = reap(w, id, people, store, routes, territory, &yearly, split, &gathers);
    let food = reaped.food();
    // What its sources would give, whatever it holds, reckoned in food (`SOURCE.worth`).
    let could = if w.config.goods && territory.iter().any(|&t| w.tiles[t].source.is_some()) {
        let dig = Split { trade: split.trade, ..Split::default() };
        jobs::of_clan(w, id, people, routes, territory, &yearly, dig, &gathers).dug.iter().sum::<f64>()
    } else {
        0.0
    };
    (nutrition(&std::array::from_fn(|f| store[f] + food[f]), people) + SOURCE.worth * could) / people
}

/// `worth` with nothing held back for the store's cap: what the labour on `territory` from `home`
/// could reap, so labour a shorter walk frees counts though the clan is at its target. A farmer's
/// home step weighs this (`homes::step`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn could_reap(
    w: &World,
    id: u32,
    people: f64,
    store: &Basket,
    routes: &[Route],
    home: usize,
    territory: &[usize],
    split: Split,
) -> f64 {
    let (_, yearly) = walks(w, home, territory);
    let gathers = reckoned(w, id, territory);
    let edge = actors::tool_edge(store, people);
    let reaped = reap_within(w, id, people, routes, territory, &yearly, split, &gathers, f64::INFINITY, edge);
    let food = reaped.food();
    (nutrition(&std::array::from_fn(|f| store[f] + food[f]), people) + SOURCE.worth * reaped.dug.iter().sum::<f64>())
        / people
}

/// How well `territory` would feed the clan this turn, its days split at `split`. Walking counts
/// against food, so a tile is worth adding only if its food pays for the walk to it and the labour it
/// takes from the others.
pub fn value_at(w: &World, clan: &Clan, territory: &[usize], split: Split) -> f64 {
    worth(w, clan.id, clan.people, &clan.larder(), &clan.routes, clan.home, territory, split)
}

/// How well `territory` would feed the clan this turn at its own split, weighing its steady herd.
pub fn value(w: &World, clan: &Clan, territory: &[usize]) -> f64 {
    value_at(w, clan, territory, Split::planned(clan))
}

/// The value of territory `[site]` for clan `id` with `people` people and `store`, with no route and no
/// fields or herd: a site it would claim.
pub fn site_value(w: &World, id: u32, site: usize, people: f64, store: &Basket) -> f64 {
    worth(w, id, people, store, &[], site, &[site], Split::default())
}
