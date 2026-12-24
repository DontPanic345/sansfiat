//! The text view's legal orders (`view.rs`): each order and action the led civ may give now, as its
//! JSON. A raise also says the food its packs take and what its store holds, and one that can't be
//! made says why.

use engine::data::{Fighter, CIV, FEAST, SETTLE};
use engine::market::total;
use engine::units::{self, UnitKind};
use engine::{settle, Action, Order, World};

use crate::view::{tile, tiles};
use crate::view_land::{claim_orders, home_orders};

/// The `fighter` field of a raise of `f`, left out for warriors.
fn fighter_field(f: Fighter) -> String {
    if f == Fighter::Warriors {
        String::new()
    } else {
        format!(",\"fighter\":\"{}\"", f.rules().name)
    }
}

/// The raises that can't be made, each reason (with its store's food) once, with every raise it stops.
type Refused = Vec<(String, Vec<String>)>;

/// One raise of one person, from the store on `store`: its JSON (`fields` beside its type), what it
/// raises, the food the pack takes and the store holds. One that can't be made goes to `refused` under
/// the engine's reason, and the line is empty.
fn raise_line(
    w: &World,
    me: u32,
    order: Order,
    fields: &str,
    what: &str,
    store: Option<usize>,
    refused: &mut Refused,
) -> String {
    // What one person's pack takes: a horseman's is bigger.
    let eats = match &order {
        Order::Raise { fighter, .. } => fighter.rules().eats,
        _ => 1.0,
    };
    let food = store.and_then(|t| settle::store(w, me, t)).map_or(String::new(), |s| {
        format!(" (its pack takes {:.1} food, the store holds {:.1})", units::pack_cap(eats), total(&s.store))
    });
    match w.validate(&Action::Order { civ: me, order }) {
        Ok(()) => format!("  {{\"type\":\"raise\",{fields}}}  {what}{food}\n"),
        Err(why) => {
            let why = format!("{why}{food}");
            match refused.iter_mut().find(|r| r.0 == why) {
                Some(r) => r.1.push(what.to_string()),
                None => refused.push((why, vec![what.to_string()])),
            }
            String::new()
        }
    }
}

/// The legal orders and actions, each as its JSON with what it needs filled in: a tile order with a
/// placeholder tile and the tiles it would accept, and only where `validate` passes it now.
pub(crate) fn legal(w: &World, me: u32) -> String {
    let ok = |o: Order| w.validate(&Action::Order { civ: me, order: o }).is_ok();
    let mut out = String::from("legal orders:\n");
    let capital = w.civs[&me].capital;
    let mut refused = Refused::new();
    let raise = |kind, fighter, into, at| Order::Raise { n: 1, kind, fighter, into, at };
    for f in Fighter::ALL {
        let name = f.rules().name;
        let fighter = fighter_field(f);
        let what = format!("{name}, into a new army at your capital");
        let order = raise(UnitKind::Camp, f, None, None);
        out += &raise_line(w, me, order, &format!("\"n\":1{fighter}"), &what, Some(capital), &mut refused);
    }
    for s in settle::of(w, me) {
        let at = s.tile;
        let place = format!("your settlement at {}", tile(w, at));
        let order = raise(UnitKind::Camp, Fighter::Warriors, None, Some(at));
        let what = format!("warriors, into a new army at {place}");
        out += &raise_line(w, me, order, &format!("\"n\":1,\"at\":{at}"), &what, Some(at), &mut refused);
        let order = raise(UnitKind::Camp, Fighter::Horsemen, None, Some(at));
        let what = format!("horsemen, into a new army at {place}");
        let fields = format!("\"n\":1{},\"at\":{at}", fighter_field(Fighter::Horsemen));
        out += &raise_line(w, me, order, &fields, &what, Some(at), &mut refused);
        let order = raise(UnitKind::Scout, Fighter::Warriors, None, Some(at));
        let what = format!("a scout, from {place}");
        out += &raise_line(
            w,
            me,
            order,
            &format!("\"n\":1,\"kind\":\"scout\",\"at\":{at}"),
            &what,
            Some(at),
            &mut refused,
        );
    }
    for u in w.units.values().filter(|u| u.civ == me && u.kind() == UnitKind::Camp) {
        let id = u.id;
        for f in Fighter::ALL {
            let order = raise(UnitKind::Camp, f, Some(id), None);
            let fields = format!("\"n\":1{},\"into\":{id}", fighter_field(f));
            let what = format!("{} into army {id}", f.rules().name);
            out += &raise_line(w, me, order, &fields, &what, units::store_of(w, id), &mut refused);
        }
    }
    if !refused.is_empty() {
        // One line, so the view stays short: each reason after the raises it stops.
        let all: Vec<String> = refused.iter().map(|(why, whats)| format!("{}: {why}", whats.join("; "))).collect();
        out += &format!("  can't raise {}\n", all.join(" | "));
    }
    let claimed = w.civs[&me].claim.clone();
    if ok(Order::Claim { tiles: claimed }) {
        out += &claim_orders(w, me);
    }
    out += &home_orders(w, me);
    if settle::open(w) {
        let posts = &w.civs[&me].signposts;
        if posts.len() < SETTLE.signposts {
            let sites: Vec<usize> = units::signpost_sites(w, me).into_iter().take(6).map(|(_, t)| t).collect();
            let good = if sites.is_empty() { "none free nearby".to_string() } else { tiles(w, &sites) };
            out += &format!(
                "  {{\"type\":\"signpost\",\"tile\":<tile>}}  a place for your clans to live: land nobody lives on, {} \
                 steps or more from every capital and settlement (you keep {} at a time, {} now); good sites: {good}\n",
                SETTLE.spacing,
                SETTLE.signposts,
                posts.len()
            );
        }
        for s in posts {
            out += &format!("  {{\"type\":\"unpost\",\"tile\":{}}}  removes your signpost\n", s.tile);
        }
    }
    for u in w.units.values().filter(|u| u.civ == me) {
        let id = u.id;
        let near: Vec<usize> = engine::land::neighbours(w, u.tile()).collect();
        match u.kind() {
            UnitKind::Camp => {
                let packs = u.camp().is_some_and(|c| c.packs);
                if ok(Order::Pack { unit: id, on: !packs }) {
                    let what = if packs { "sends its pack animals back" } else { "takes pack animals from its store" };
                    out += &format!("  {{\"type\":\"pack\",\"unit\":{id},\"on\":{}}}  {what}\n", !packs);
                }
                if ok(Order::Disband { unit: id, n: None, fighter: None }) {
                    out += &format!("  {{\"type\":\"disband\",\"unit\":{id}}}\n");
                }
                // By kind only where it has two: of one kind, it is the disband above.
                let kinds: Vec<Fighter> = Fighter::ALL
                    .into_iter()
                    .filter(|&f| ok(Order::Disband { unit: id, n: None, fighter: Some(f) }))
                    .collect();
                if kinds.len() > 1 {
                    for f in kinds {
                        out += &format!(
                            "  {{\"type\":\"disband\",\"unit\":{id},\"fighter\":\"{}\"}}  its {}\n",
                            f.rules().name,
                            f.rules().name
                        );
                    }
                }
                let mut to: Vec<usize> = near.clone();
                to.push(units::post(w, me));
                let places: Vec<usize> = to.into_iter().filter(|&t| ok(Order::Move { unit: id, to: t })).collect();
                if !places.is_empty() {
                    out += &format!("  {{\"type\":\"move\",\"unit\":{id},\"to\":<tile>}}  to: {}\n", tiles(w, &places));
                }
                let zone: Vec<usize> =
                    near.iter().copied().filter(|&t| ok(Order::Zone { unit: id, tiles: vec![t] })).collect();
                if !zone.is_empty() {
                    out += &format!(
                        "  {{\"type\":\"zone\",\"unit\":{id},\"tiles\":[<tile>]}}  tiles: {}\n",
                        tiles(w, &zone)
                    );
                }
                if ok(Order::Zone { unit: id, tiles: Vec::new() }) {
                    out += &format!("  {{\"type\":\"zone\",\"unit\":{id},\"tiles\":[]}}  undeploys\n");
                }
                out += &format!(
                    "  {{\"type\":\"switches\",\"unit\":{id},\"forage\":<true or false>,\"supply\":<true or false>}}\n"
                );
                for (kind, o) in [
                    ("resupply", Order::Resupply { unit: id }),
                    ("forage", Order::Forage { unit: id }),
                    ("pillage", Order::Pillage { unit: id }),
                ] {
                    if ok(o) {
                        out += &format!("  {{\"type\":\"{kind}\",\"unit\":{id}}}\n");
                    }
                }
            }
            UnitKind::Scout => {
                let from = u.tile();
                let places: Vec<usize> =
                    near.iter().copied().filter(|&t| ok(Order::Route { unit: id, from, to: t })).collect();
                if !places.is_empty() {
                    out += &format!(
                        "  {{\"type\":\"route\",\"unit\":{id},\"from\":{from},\"to\":<tile>}}  to: any tile it may route to, such as {}\n",
                        tiles(w, &places)
                    );
                }
                if u.scout().is_some_and(|s| s.route.is_some()) {
                    out += &format!("  {{\"type\":\"clearRoute\",\"unit\":{id}}}\n");
                }
            }
        }
    }
    let keep = Action::SetKeep { food: Some(0.0) };
    if w.validate(&keep).is_ok() {
        out += "  {\"type\":\"setKeep\",\"food\":<0 or more, or null for the camp's full pack>}\n";
    }
    if w.validate(&Action::SetGift { food: 0.0 }).is_ok() {
        out += &format!(
            "  {{\"type\":\"setGift\",\"food\":<0 to {:.0}>}}  or  {{\"type\":\"setFeast\",\"beer\":<0 to {:.0}>}}\n",
            CIV.store_cap, FEAST.cap
        );
    }
    out += "  end [N]: end N turns (1 by default)\n";
    out
}
