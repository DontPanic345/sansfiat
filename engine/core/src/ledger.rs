//! The ledger: for each store of each civ, what each cause put in or took out this turn, good by good.
//! Every change to a store goes through `with` (or `record`), so before + the entry = after. It is
//! derived: never saved and in no digest. Orders given in a turn count in that turn: the running
//! entries close at the end of `end_turn`, and the views read the last closed ones (`of`).

use std::collections::BTreeMap;

use serde::Serialize;

use crate::actors::Actor;
use crate::data::N;
use crate::market::Basket;
use crate::settle;
use crate::world::World;

/// What one store gained (+) and lost (−) by cause in a turn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Entry {
    pub levy: Basket,
    /// Net of the clearing: what was posted and what came back.
    pub market: Basket,
    pub gift: Basket,
    /// Beer drunk at the feast (`beer.rs`).
    pub feast: Basket,
    pub armies: Basket,
    pub scouts: Basket,
    pub pay: Basket,
    /// Packs of those raised and the obsidian of their blades.
    pub raises: Basket,
    /// Pack animals taken or sent back.
    pub animals: Basket,
    /// Spoiling, with the salt used up keeping food.
    pub spoiled: Basket,
    /// Lost to the cap.
    pub over: Basket,
}

/// Why a store changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cause {
    Levy,
    Market,
    Gift,
    Feast,
    Armies,
    Scouts,
    Pay,
    Raises,
    Animals,
    Spoiled,
    Over,
}

impl Entry {
    /// The causes by their names, in the order the views give them.
    pub fn rows(&self) -> [(&'static str, &Basket); 11] {
        [
            ("levy", &self.levy),
            ("market", &self.market),
            ("gift", &self.gift),
            ("feast", &self.feast),
            ("armies", &self.armies),
            ("scouts", &self.scouts),
            ("pay", &self.pay),
            ("raises", &self.raises),
            ("animals", &self.animals),
            ("spoiled", &self.spoiled),
            ("over", &self.over),
        ]
    }

    /// The store's change, good by good.
    pub fn sum(&self) -> Basket {
        let mut out = [0.0; N];
        for (_, b) in self.rows() {
            crate::market::add(&mut out, b);
        }
        out
    }

    fn slot(&mut self, cause: Cause) -> &mut Basket {
        match cause {
            Cause::Levy => &mut self.levy,
            Cause::Market => &mut self.market,
            Cause::Gift => &mut self.gift,
            Cause::Feast => &mut self.feast,
            Cause::Armies => &mut self.armies,
            Cause::Scouts => &mut self.scouts,
            Cause::Pay => &mut self.pay,
            Cause::Raises => &mut self.raises,
            Cause::Animals => &mut self.animals,
            Cause::Spoiled => &mut self.spoiled,
            Cause::Over => &mut self.over,
        }
    }
}

/// The running entries of the turn and the last closed ones, by civ and store tile.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ledger {
    running: BTreeMap<(u32, usize), Entry>,
    closed: BTreeMap<(u32, usize), Entry>,
}

/// Adds `change` to what `cause` did to `civ`'s store on `tile` this turn.
pub fn record(w: &mut World, civ: u32, tile: usize, cause: Cause, change: &Basket) {
    if change.iter().all(|&v| v == 0.0) {
        return;
    }
    crate::market::add(w.ledger.running.entry((civ, tile)).or_default().slot(cause), change);
}

/// Changes `civ`'s store on `tile` by `f` and records the difference under `cause`; `None` with no
/// store there.
pub fn with<R>(w: &mut World, civ: u32, tile: usize, cause: Cause, f: impl FnOnce(&mut Actor) -> R) -> Option<R> {
    let actor = settle::store_mut(w, civ, tile)?;
    let before = actor.store;
    let out = f(actor);
    let change: Basket = std::array::from_fn(|g| actor.store[g] - before[g]);
    record(w, civ, tile, cause, &change);
    Some(out)
}

/// A store founded, taken or fallen starts afresh.
pub(crate) fn forget(w: &mut World, civ: u32, tile: usize) {
    w.ledger.running.remove(&(civ, tile));
    w.ledger.closed.remove(&(civ, tile));
}

/// The end of the turn: the running entries become the ones the views read.
pub(crate) fn close(w: &mut World) {
    w.ledger.closed = std::mem::take(&mut w.ledger.running);
}

/// What `civ`'s store on `tile` gained and lost last turn.
pub fn of(w: &World, civ: u32, tile: usize) -> Entry {
    w.ledger.closed.get(&(civ, tile)).copied().unwrap_or_default()
}
