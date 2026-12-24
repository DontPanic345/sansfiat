//! Beer and the feast. A settled clan with fields brews beer from the grain it can spare (`plan` its days
//! before the harvest, `brew` the beer after it). A civ gives beer at its markets from the store there
//! (`feast`), everyone there drinks, and the clans that aren't its own lean to it. A market's feast
//! (`Market.feast`, 0 to 1) draws clans to it, and one that runs short drives them off (`draw`); it draws
//! homes near it (`home_pull`). With `Config.beer` off nobody brews and no civ gives beer.

use crate::civs;
use crate::clans::{nutrition, Clan};
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::land::steps;
use crate::leaning;
use crate::ledger;
use crate::lots::Lots;
use crate::markets::Market;
use crate::settle;
use crate::world::World;

/// Whether `c` brews: settled, with fields, and not starving.
fn brews(c: &Clan) -> bool {
    c.settled && c.fields > 0.0 && !c.starving
}

/// Each clan's brewing days this turn (`Clan.brew`), reckoned before the harvest from last turn's store
/// and harvest: days for the beer the grain past what it eats in full makes, at most what it has room for.
pub(crate) fn plan(w: &mut World) {
    let on = w.config.beer;
    for c in w.clans.values_mut() {
        c.brewed = 0.0;
        c.brew = 0.0;
        if on && brews(c) {
            let spare = c.store[GRAIN] + c.harvest[GRAIN] - CLAN.diet_share * c.people;
            let room = BREW.hold * c.people - c.store[BEER];
            c.brew = (spare / BREW.grain).min(room).max(0.0) * BREW.days;
        }
    }
}

/// Grain into beer, in `c`'s basket, after `days` of brewing: never grain it eats in full, and never so
/// much that the basket no longer feeds it. The grain comes off its harvest too, which growth reads.
pub(crate) fn brew(c: &mut Clan, days: f64) {
    let people = c.people;
    let fed = (nutrition(&c.basket, people) - people) / CLAN.excess_value;
    let glut = c.basket[GRAIN] - CLAN.diet_share * people;
    let made = (days / BREW.days).min(fed.min(glut) / BREW.grain);
    if made <= 0.0 {
        return;
    }
    c.brewed = made;
    c.basket[BEER] += made;
    c.basket[GRAIN] -= made * BREW.grain;
    c.harvest[GRAIN] = (c.harvest[GRAIN] - made * BREW.grain).max(0.0);
}

/// The lots of the beer `c` brewed this turn, arriving in its store: brewed at its home. Called while its
/// store still holds what it held before the harvest.
pub(crate) fn lots(c: &mut Clan) {
    if c.brewed > 0.0 {
        let (held, home) = (c.store[BEER], c.home);
        c.actor.lots.mix(BEER, held, c.brewed, &Lots::dug(BEER, home));
    }
}

/// The civ that gives at market `mid`, and its store's tile.
pub fn host(w: &World, mid: u32) -> Option<(u32, usize)> {
    civs::alive(w)
        .find(|c| c.market == mid)
        .map(|c| (c.id, c.capital))
        .or_else(|| settle::of_market(w, mid).map(|s| (s.civ, s.tile)).filter(|&(c, _)| !w.civs[&c].is_out()))
}

/// The feast at market `mid` among the clans `ids`, as it clears: the civ's store there gives up to
/// `Civ.beer`, everyone there drinks by their people, the clans that aren't the civ's lean to it, and the
/// market's feast moves toward how full the cups were. What clans are used to there follows it up at once and
/// down slowly.
pub(crate) fn feast(w: &mut World, mid: u32, ids: &[u32]) {
    let m = w.markets.get_mut(&mid).expect("a market that clears");
    m.usual = m.feast.max(m.usual * FEAST.habit);
    m.feast *= FEAST.memory;
    if !w.phase.playing() || !w.config.beer {
        return;
    }
    let Some((civ, tile)) = host(w, mid) else { return };
    let people: f64 = ids.iter().map(|i| w.clans[i].people).sum();
    let held = settle::store(w, civ, tile).map_or(0.0, |s| s.store[BEER]);
    let given = held.min(w.civs[&civ].beer);
    if people <= 0.0 || given < FEAST.least {
        return;
    }
    ledger::with(w, civ, tile, ledger::Cause::Feast, |a| a.store[BEER] -= given);
    let turn = w.turn;
    let m = w.markets.get_mut(&mid).expect("a market that clears");
    m.feast += (1.0 - FEAST.memory) * (given / (FEAST.each * people)).min(1.0);
    let news = m.feasted.is_none_or(|t| turn - t > FEAST.quiet);
    m.feasted = Some(turn);
    let at = m.tile;
    for id in ids {
        let c = w.clans.get_mut(id).expect("a clan at the market");
        if c.civ == Some(civ) {
            continue;
        }
        let lean = leaning::gift_leaning(FEAST.worth * given * c.people / people, c.people, false);
        *c.leaning.entry(civ).or_insert(0.0) += lean;
        *c.gifts.entry(civ).or_insert(0.0) += lean;
    }
    if news {
        w.emit(Event::new(EventKind::FeastHeld, at).civ(civ).market(mid).amount(ids.len() as f64));
    }
    let clans = if ids.len() == 1 { "1 clan".to_string() } else { format!("{} clans", ids.len()) };
    let place = w.at(at);
    w.note(civ, format!("gave {given:.1} beer at its feast at {place} to {clans}"));
}

/// A feast as the feed words it: "Gold holds a feast at (q, r): 9 clans drink its beer".
pub(crate) fn words(civ: &str, at: &str, clans: f64) -> String {
    let drink = if clans == 1.0 { "clan drinks" } else { "clans drink" };
    format!("{civ} holds a feast at {at}: {clans:.0} {drink} its beer")
}

/// What `m`'s feast adds to its worth as a festival, in days, to a clan whose route there and back costs
/// `cost`: less the longer the walk, nothing from `FEAST.far`. A feast short of what clans are used to there
/// (`Market.usual`) is worth less by what is missing, and takes from the festival's worth when most of it is.
pub fn draw(m: &Market, cost: f64) -> f64 {
    let missing = (m.usual - m.feast).max(0.0);
    FEAST.draw * (m.feast - FEAST.miss * missing) * (1.0 - cost / FEAST.far).max(0.0)
}

/// Whether clans speak of `m`'s feast: it adds `FEAST.felt` or more to the worth of going there.
pub fn held(m: &Market) -> bool {
    draw(m, 0.0) >= FEAST.felt
}

/// Whether clans miss the beer at `m`: running short, it takes `FEAST.felt` or more off the worth of going there.
pub fn missed(m: &Market) -> bool {
    draw(m, 0.0) <= -FEAST.felt
}

/// What `c`'s festival's feast is worth to a home on `home`, in food a person: most at the market's door
/// and less with each step away.
pub(crate) fn home_pull(w: &World, c: &Clan, home: usize) -> f64 {
    let m = c.market.and_then(|m| w.markets.get(&m));
    m.map_or(0.0, |m| FEAST.home * m.feast / (1.0 + f64::from(steps(w, home, m.tile))))
}
