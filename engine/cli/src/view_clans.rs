//! The clans in the text view as armies win them: whose each clan in reach of the led civ's armies is,
//! which clans an army of its stands on, and which of its own a rival's army stands on. An army that
//! ends its turn alone on a clan's home makes an unaligned clan its civ's and frees a rival's
//! (`leaning::stand`).

use engine::units::{self, UnitKind};
use engine::World;

use crate::view::tile;

/// How many clans in reach the view names.
const NAMED: usize = 6;

/// The civs whose armies stand on `t`.
fn armies_on(w: &World, t: usize) -> Vec<u32> {
    let mut civs: Vec<u32> = w
        .units
        .values()
        .filter(|u| u.kind() == UnitKind::Camp && u.people > 0.0 && u.home == t)
        .map(|u| u.civ)
        .collect();
    civs.sort_unstable();
    civs.dedup();
    civs
}

/// Whose clan `id` is, in the view's words for the led civ `me`, and what ending the turn does to it.
pub(crate) fn whose(w: &World, me: u32, id: u32) -> String {
    let k = &w.clans[&id];
    let name = |c: u32| w.civs.get(&c).map_or_else(|| format!("civ {c}"), |c| c.name.clone());
    let on = armies_on(w, k.home);
    let alone = |c: u32| on == [c];
    let mut out = match k.civ {
        Some(c) if c == me => "yours".to_string(),
        Some(c) => format!("{}'s", name(c)),
        None => match k.freed {
            Some(f) if f.by == me => format!("unaligned: your army freed it from {} on turn {}", name(f.from), f.turn),
            Some(f) => format!("unaligned: {}'s army freed it from {} on turn {}", name(f.by), name(f.from), f.turn),
            None => "unaligned".to_string(),
        },
    };
    let next = match (k.civ, alone(me), on.iter().find(|&&c| c != me && alone(c))) {
        (None, true, _) => "; your army stands on it: one more turn makes it yours".to_string(),
        (Some(c), true, _) if c != me => "; your army stands on it: ending the turn frees it".to_string(),
        (Some(c), _, Some(&o)) if c == me => {
            format!(
                "; {}'s army stands on it: ending the turn frees it unless an army of yours stands there too",
                name(o)
            )
        }
        _ if on.len() > 1 => "; two civs' armies stand on it: nobody wins it".to_string(),
        _ => String::new(),
    };
    out += &next;
    out
}

/// The clans the led civ's armies can reach (`units::clan_reach`), the ones they stand on first, then by
/// the walk from its nearest store; then its own clans a rival army stands on.
pub(crate) fn clan_lines(w: &World, me: u32) -> String {
    let reach = units::clan_reach(w, me);
    let mine_on = |t: usize| armies_on(w, t).contains(&me);
    let mut near: Vec<(bool, f64, u32)> = w
        .clans
        .values()
        .filter(|k| k.civ != Some(me))
        .filter_map(|k| {
            let here = mine_on(k.home);
            let share = if here { 0.0 } else { *reach.get(&k.home)? };
            Some((!here, share, k.id))
        })
        .collect();
    near.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut out = "clans your armies can reach (an army of yours that ends its turn alone on a clan's home makes an \
                   unaligned clan yours and frees a rival's, which a second turn makes yours; land makes no clan yours):\n"
        .to_string();
    if near.is_empty() {
        out += "  none\n";
    }
    for &(_, share, id) in near.iter().take(NAMED) {
        let k = &w.clans[&id];
        out += &format!(
            "  clan {id} at {}, {:.1} people, {:.1} days' walk from your nearest store: {}\n",
            tile(w, k.home),
            k.people,
            share,
            whose(w, me, id)
        );
    }
    if near.len() > NAMED {
        out += &format!("  and {} more\n", near.len() - NAMED);
    }
    for k in w.clans.values().filter(|k| k.civ == Some(me)) {
        if armies_on(w, k.home).iter().any(|&c| c != me) {
            out += &format!("  your clan {} at {}: {}\n", k.id, tile(w, k.home), whose(w, me, k.id));
        }
    }
    out
}
