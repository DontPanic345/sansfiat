//! The view's rows about stores and strength: each civ's gift and ledger, each settlement's ledger, an
//! army's strength and pay, a scout's route in turns, and what a raise would add.

use engine::data::{BEER, BREW, FEAST};
use engine::markets::{self, Market};
use engine::units::{self, Unit};
use engine::{beer, exchange, gifts, ledger, settle, Action, Clan, Order, World};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A civ's `gift_places` (`[{market, tile, clans, given}]`, each market it gives at), `gift_near` (null when
/// its gift reaches a clan, else `{market, tile, from, steps, clans}`, `gifts::gift_near`) and `ledger`: what
/// its capital's store gained and lost last turn by cause, each a basket (`{levy, market, gift, armies,
/// scouts, pay, raises, animals, spoiled, over}`).
pub(crate) fn civ_row(w: &World, c: &engine::Civ, row: &mut Value) {
    row["gift_places"] = json!(gifts::gift_places(w, c.id));
    let empty = gifts::gift_reach(w, c.id) == 0;
    let near = empty.then(|| gifts::gift_near(w, c.id)).flatten();
    row["gift_near"] = json!(near);
    row["gift_words"] = json!(empty.then(|| gifts::near_words(w, c.id, near)));
    row["ledger"] = json!(ledger::of(w, c.id, c.capital));
    row["beer"] = c.beer.into();
    row["feasts"] = feasts(w, c.id);
}

/// The beer `civ`'s store on `tile` gave to its feast last turn.
fn given(w: &World, civ: u32, tile: usize) -> f64 {
    (-ledger::of(w, civ, tile).feast[BEER]).max(0.0)
}

/// A civ's `feasts`, one per market it gives at: `[{market, tile, given (beer last turn), clans (who go
/// there, all of whom drink), feast (0 to 1), days (what it adds to the market's worth beside it)}]`.
fn feasts(w: &World, civ: u32) -> Value {
    let at = markets::by_market(w);
    gifts::gift_places(w, civ)
        .iter()
        .map(|p| {
            json!({
                "market": p.market,
                "tile": p.tile,
                "given": given(w, civ, p.tile),
                "clans": at.get(&p.market).map_or(0, Vec::len),
                "feast": w.markets.get(&p.market).map_or(0.0, |m| m.feast),
                "days": w.markets.get(&p.market).map_or(0.0, |m| beer::draw(m, 0.0)),
            })
        })
        .collect::<Vec<_>>()
        .into()
}

/// Each festival with the clans that go to it, its `feast` (0 to 1), `feast_days` (what it adds to the
/// festival's worth beside it, below 0 when the beer runs short), `feast_by` (the civ that gives there,
/// else null) and `feast_given` (the beer that civ's store gave last turn).
pub(crate) fn markets(w: &World) -> BTreeMap<u32, Value> {
    let by_market = markets::by_market(w);
    let row = |m: &Market| {
        let mut row = json!(m);
        row["clans"] = by_market.get(&m.id).cloned().unwrap_or_default().into();
        let host = beer::host(w, m.id);
        row["feast"] = m.feast.into();
        row["feast_days"] = beer::draw(m, 0.0).into();
        row["feast_by"] = host.map(|h| h.0).into();
        row["feast_given"] = host.map_or(0.0, |(civ, tile)| given(w, civ, tile)).into();
        row
    };
    w.markets.values().map(|m| (m.id, row(m))).collect()
}

/// A clan's `brew` last turn, `{days, beer, grain}`, or null when it made none.
pub(crate) fn brew(k: &Clan) -> Value {
    if k.brewed <= 0.0 {
        return Value::Null;
    }
    json!({ "days": k.brew, "beer": k.brewed, "grain": k.brewed * BREW.grain })
}

/// The numbers the beer rows' tooltips quote.
pub(crate) fn beer_rules() -> Value {
    let spoil = |g: usize| engine::data::GOOD[g].spoil;
    json!({
        "cap": FEAST.cap,
        "each": FEAST.each,
        "worth": FEAST.worth,
        "far": FEAST.far,
        "least": FEAST.least,
        "felt": FEAST.felt,
        "spoil": spoil(BEER),
        "food_spoil": spoil(engine::data::GRAIN),
        "brew_days": BREW.days,
        "brew_grain": BREW.grain,
    })
}

/// Each settlement's panel with its `ledger`.
pub(crate) fn settlements(w: &World) -> Vec<Value> {
    settle::panels(w)
        .into_iter()
        .map(|p| {
            let entry = ledger::of(w, p.civ, p.tile);
            let mut row = json!(p);
            row["ledger"] = json!(entry);
            row
        })
        .collect()
}

/// The walk from army `u` to the nearest store of its civ: `{tile, turns}` at its march.
fn near_store(w: &World, u: &Unit) -> Option<Value> {
    settle::roots(w, u.civ)
        .into_iter()
        .filter_map(|tile| {
            let turns = if tile == u.tile() {
                0
            } else {
                units::turns(w, &units::path_between(w, u.tile(), tile)?.0, u.tile(), 0.0, u.march())
            };
            Some((turns, tile))
        })
        .min()
        .map(|(turns, tile)| json!({ "tile": tile, "turns": turns }))
}

/// An army's `eats` (a turn), `came` (what its last turn put in its pack), `near_store`, `no_beasts`
/// (why it leads no pack animals though told to), `rests` (the turn ends its tile lies stripped after this one), `attack` and `defence` (its whole strength, obsidian and hunger in, entrenchment out) and `pays`
/// (`{market, wares}`, or `{none: reason}`).
pub(crate) fn army_row(w: &World, u: &Unit, row: &mut Value) {
    if u.camp().is_none() {
        return;
    }
    row["eats"] = u.eats().into();
    row["came"] = json!(w.came.get(&u.id));
    row["near_store"] = json!(near_store(w, u));
    row["no_beasts"] = json!(engine::pack::why_none(w, u.id));
    row["rests"] = w.tiles[u.tile()].fallow.saturating_sub(1).into();
    let (attack, defence) = units::fight::total_might(u);
    row["attack"] = attack.into();
    row["defence"] = defence.into();
    row["pays"] = match exchange::pay_why(w, u.id) {
        Ok(p) => json!({ "market": p.market, "wares": p.wares }),
        Err(why) => json!({ "none": why }),
    };
}

/// A way of a scout's route: its path, cost and turns at a walker's march. The turns are its cost in
/// days' labour, since a route crosses passes no trail lies on yet, which no walk (`units::turns`) can.
pub(crate) fn way(w: &World, civ: u32, p: &Option<(Vec<usize>, f64)>) -> Option<Value> {
    p.as_ref().map(|(path, cost)| {
        // The trails the scout has still to lay on it, and those that lie on it.
        let to_lay = path.iter().filter(|&&t| units::to_trail(w, civ, t)).count();
        let laid = path.iter().filter(|&&t| w.tiles[t].trail).count();
        json!({ "path": path, "cost": cost, "turns": units::route_turns(*cost), "to_lay": to_lay, "laid": laid })
    })
}

/// `units::raise_adds` for a raise order's action as `act` takes it: `{people, armed, attack, defence,
/// obsidian_attack, obsidian_defence}`, or `{error}` where the raise can't be made.
pub(crate) fn raise_adds(w: &World, action: &str) -> Value {
    let order = match serde_json::from_str::<Action>(action) {
        Ok(Action::Order { civ, order: Order::Raise { n, fighter, into, at, .. } }) => {
            units::raise_adds(w, civ, n, fighter, into, at)
        }
        Ok(_) => Err("not a raise order".to_string()),
        Err(e) => Err(e.to_string()),
    };
    match order {
        Ok(adds) => json!(adds),
        Err(error) => json!({ "error": error }),
    }
}

/// What a signpost of the led civ on `tile` would give: `{worth}`, what the tile would feed a daughter
/// (`settle::worth`), or `{error}`, the engine's refusal.
pub(crate) fn signpost(w: &World, tile: usize) -> Value {
    let Some(civ) = w.player else { return json!({ "error": "no civ is led" }) };
    let action = Action::Order { civ, order: Order::Signpost { tile } };
    match w.validate(&action) {
        Ok(()) => json!({ "worth": settle::worth(w, tile) }),
        Err(error) => json!({ "error": error }),
    }
}
