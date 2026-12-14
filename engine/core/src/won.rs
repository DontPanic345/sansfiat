//! Whose a clan is, by armies. At the end of a turn (the `win` step, after the units and the claim
//! have moved, fought and taken), a civ's army alone on a clan's home wins it. An unaligned clan
//! there joins the civ (`ClanJoined`, by `By::Army`); a rival's goes unaligned, marked freed by the
//! civ (`ClanFreed`), and one more turn of the army there makes it the civ's. A clan of the army's
//! own civ stays as it is. Only the tile the army stands on counts, by its `home`, not its zone; a
//! tile with armies of two civs wins nothing, and a scout never wins a clan. A clan stays its civ's
//! when the army leaves.

use std::collections::BTreeMap;

use crate::events::{By, Event, EventKind};
use crate::leaning::come;
use crate::units::EPS;
use crate::world::World;

/// The `win` step. Nothing before `Phase::Main`, and nothing for a civ that is out.
pub fn step(w: &mut World) {
    if !w.phase.playing() {
        return;
    }
    // The civs whose armies stand on each tile; an army with no people stands nowhere.
    let mut standing: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
    for u in w.units.values().filter(|u| u.camp().is_some() && u.actor.people > EPS) {
        let civs = standing.entry(u.home).or_default();
        if !civs.contains(&u.civ) {
            civs.push(u.civ);
        }
    }
    let ids: Vec<u32> = w.clans.keys().copied().collect();
    for id in ids {
        let home = w.clans[&id].home;
        let Some(&[civ]) = standing.get(&home).map(Vec::as_slice) else { continue };
        if w.civs[&civ].is_out() {
            continue;
        }
        match w.clans[&id].civ {
            None => come(w, id, civ, By::Army),
            Some(own) if own == civ => {}
            Some(from) => free(w, id, from, civ),
        }
    }
}

/// Clan `id`, civ `from`'s, goes unaligned, freed by civ `by`: its leanings and gifts are cleared, so
/// `from` cannot lean it back before the army's second turn. Emits `ClanFreed` and notes the clan and
/// both civs.
fn free(w: &mut World, id: u32, from: u32, by: u32) {
    let c = w.clans.get_mut(&id).unwrap();
    let home = c.home;
    c.civ = None;
    c.leaning.clear();
    c.gifts.clear();
    c.drawn = 0;
    c.freed = Some(by);
    w.emit(Event::new(EventKind::ClanFreed, home).civ(by).other(from).clan(id));
    let (old, new) = (w.civs[&from].name.clone(), w.civs[&by].name.clone());
    let at = w.at(home);
    w.note(id, format!("freed from {old} by {new}'s army at {at}: one more turn makes it {new}'s"));
    w.note(from, format!("clan {id} was freed from it by {new}'s army at {at}"));
    w.note(by, format!("its army freed {old}'s clan {id} at {at}: one more turn makes it its own"));
}

/// How clan `id` came to its civ, read from its last `ClanJoined` for that civ: the turn and the
/// reason. `None` when it has no join since the pick: it was its civ's at founding.
pub fn joined(w: &World, id: u32) -> Option<(u32, By)> {
    let civ = w.clans.get(&id)?.civ?;
    w.events
        .iter()
        .rev()
        .find(|e| e.kind == EventKind::ClanJoined && e.clan == Some(id) && e.civ == Some(civ))
        .and_then(|e| e.by.map(|b| (e.turn, b)))
}

/// The turn civ's army freed clan `id`, from its last `ClanFreed`.
pub fn freed_on(w: &World, id: u32) -> Option<u32> {
    w.events.iter().rev().find(|e| e.kind == EventKind::ClanFreed && e.clan == Some(id)).map(|e| e.turn)
}

/// A clan's civ and why, in words for the led civ `me`: "yours: won by your army on turn 290",
/// "Blue's: won by gifts on turn 12", "yours since founding", "unaligned".
pub fn whose(w: &World, id: u32, me: u32) -> String {
    let Some(k) = w.clans.get(&id) else { return String::new() };
    let Some(civ) = k.civ else { return "unaligned".to_string() };
    let who = if civ == me { "yours".to_string() } else { format!("{}'s", w.civs[&civ].name) };
    let own = if civ == me { "your".to_string() } else { format!("{}'s", w.civs[&civ].name) };
    match joined(w, id) {
        Some((turn, By::Army)) => format!("{who}: won by {own} army on turn {turn}"),
        Some((turn, By::Gift)) => format!("{who}: won by gifts on turn {turn}"),
        Some((turn, By::Trade)) => format!("{who}: won by trade on turn {turn}"),
        None => format!("{who} since founding"),
    }
}
