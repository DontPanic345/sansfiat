//! The herd job. A civ's clan on grass may keep a herd: the animals in its store are its breeding stock
//! (`Clan::stock`) while it has a herding share (`Clan.herds`). The stock breeds toward what the clan's
//! herding days and its grazing tiles carry (`carries`, `breed`); the harvest takes what stands past
//! `HERD.keep` of that (`take`), a hungry clan eats a little into the rest (`lean`), and a herder holds
//! wider land (`radius`). Each turn the share moves a notch toward whichever feeds the clan better
//! (`notch`), and a clan farms or herds, not both.
//!
//! Nothing here acts before `open`: before the pick, and with `Config.herds` off, no clan takes up a herd.

use crate::clans::Clan;
use crate::data::*;
use crate::events::{Event, EventKind};
use crate::reap::{self, Split};
use crate::world::World;

/// Whether clans may take up herds: the config has herds and civs are founded (past the pick).
pub fn open(w: &World) -> bool {
    w.config.herds && !w.civs.is_empty()
}

/// The animals tile `i` carries: its terrain's grazing by its fertility.
pub fn graze(w: &World, i: usize) -> f64 {
    let t = &w.tiles[i];
    HERD.graze[t.terrain] * t.fertility
}

/// The animals `tiles` carry with `days` of herding on each: on each tile the less of what it grazes and
/// what its days can keep.
pub fn carries(w: &World, tiles: &[usize], days: &[f64]) -> f64 {
    tiles.iter().zip(days).map(|(&t, &d)| graze(w, t).min(d * HERD.tend)).sum()
}

/// What a herd of `head` gains in a turn on land carrying `carry`: the logistic step. Above `carry` it
/// falls toward it and never past it. With nothing to carry it neither grows nor falls: the whole stock
/// is there to take.
pub fn breed(head: f64, carry: f64) -> f64 {
    if carry <= 0.0 {
        return 0.0;
    }
    let step = HERD.breed * head * (1.0 - head / carry);
    if head > carry {
        step.max(carry - head)
    } else {
        step
    }
}

/// What the harvest may take of a herd of `head` that bred `change`: what stands past `HERD.keep` of
/// `carry`.
pub fn take(head: f64, change: f64, carry: f64) -> f64 {
    (head + change - HERD.keep * carry).max(0.0)
}

/// What a clan `short` of food after its meal eats of its herd of `head`: at most `HERD.lean` of it.
pub fn lean(head: f64, short: f64) -> f64 {
    short.max(0.0).min(HERD.lean * head)
}

/// Whether the clan is a herder: at least `HERD.herder` of its days are its herd's to take.
pub fn herder(c: &Clan) -> bool {
    c.herds >= HERD.herder - 1e-9
}

/// The most steps from its home the clan's territory reaches: wider for a herder.
pub fn radius(c: &Clan) -> i32 {
    if herder(c) {
        HERD.radius
    } else {
        CLAN.territory_radius
    }
}

/// Starts clan `id`'s herd at `HERD.start` animals a person, counting those it already holds. The game on
/// the tiles it claims pays what it can, each tile in proportion to its stock; the rest comes from the
/// wild beyond its land.
pub fn start(w: &mut World, id: u32) {
    let c = &w.clans[&id];
    let want = (HERD.start * c.people - c.store[ANIMALS]).max(0.0);
    let mine: Vec<usize> = c.territory.iter().copied().filter(|&t| w.tiles[t].claim == Some(id)).collect();
    let game: f64 = mine.iter().map(|&t| w.tiles[t].stock[GAME]).sum();
    let paid = want.min(game);
    if paid > 0.0 {
        for &t in &mine {
            let stock = w.tiles[t].stock[GAME];
            w.tiles[t].stock[GAME] = (stock - paid * stock / game).max(0.0);
        }
    }
    w.clans.get_mut(&id).expect("the clan").store[ANIMALS] += want;
}

/// The `move` step's herding split for clan `id`, after its fields': its share moves a notch toward
/// whichever of its share ± `HERD.notch` feeds it better with the steady herd (`Head::Steady`), if that
/// beats the current share by more than `HERD.margin`. It rises only for a civ's clan that isn't starving
/// and claims `HERD.range` grazing tiles; a clan with fields takes none up. A herder that starves or claims
/// fewer drops a notch, and one with no animals left gives its whole share up. A share that rises from 0 starts a herd and emits `ClanHerding`; one that falls to
/// 0 leaves a note, and its animals are food.
pub fn notch(w: &mut World, id: u32) {
    if !open(w) {
        return;
    }
    let c = w.clans[&id].clone();
    if c.fields > 0.0 {
        return;
    }
    let range = c.territory.iter().filter(|&&t| w.tiles[t].claim == Some(id) && graze(w, t) > 0.0).count();
    let cramped = range < HERD.range;
    if cramped && c.herds <= 0.0 {
        return;
    }
    // Whole notches, so a share that falls back reaches 0 exactly.
    let per = (1.0 / HERD.notch).round();
    let notched = |s: f64| (s * per).round() / per;
    // A clan whose herd is gone herds nothing: it gives its share up, and may farm or start a herd again.
    let gone = c.herds > 0.0 && c.stock() <= 0.0;
    let next = if gone {
        0.0
    } else if c.herds > 0.0 && (c.starving || cramped) {
        notched(c.herds - HERD.notch).max(0.0)
    } else {
        let value = |herds: f64| {
            let split = Split { fields: 0.0, herds, ..Split::planned(&c) };
            reap::value_at(w, &c, &c.territory, split)
        };
        let mut best = (c.herds, value(c.herds) + HERD.margin);
        for s in [notched(c.herds + HERD.notch), notched(c.herds - HERD.notch)] {
            let rises = s > c.herds;
            if !(0.0..=1.0).contains(&s) || (rises && (c.starving || c.civ.is_none())) {
                continue;
            }
            let v = value(s);
            if v > best.1 {
                best = (s, v);
            }
        }
        best.0
    };
    if next == c.herds {
        return;
    }
    w.clans.get_mut(&id).expect("the clan").herds = next;
    if c.herds <= 0.0 {
        start(w, id);
        w.emit(Event::new(EventKind::ClanHerding, c.home).clan(id));
    } else if next <= 0.0 {
        let why = if gone {
            "no animals are left".to_string()
        } else if c.starving {
            "it was starving".to_string()
        } else if cramped {
            format!("it claims fewer than {} grazing tiles", HERD.range)
        } else {
            "it fed it less than gathering".to_string()
        };
        w.note(id, format!("gave up its herd: {why}"));
    }
}
