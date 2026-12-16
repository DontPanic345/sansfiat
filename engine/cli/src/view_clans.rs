//! The clans in the text view: whose each one is, and what one more end does to a freed one. A clan's
//! civ is `Clan.civ` wherever its home is; land does not decide it. `Clan.freed` (read through
//! `allegiance::freed_by`) names the civ whose army freed it on the turn that has just ended. "Yours" is
//! only the led civ. Every number is read off the world.

use engine::allegiance;
use engine::{Clan, World};

/// The civ's name, or `civ N` when it is gone.
fn name(w: &World, civ: u32) -> String {
    w.civs.get(&civ).map_or_else(|| format!("civ {civ}"), |c| c.name.clone())
}

/// What the army that freed the clan this turn does next, for the clan's prose: whose army freed it, and
/// that staying alone on its home one more end wins it. Empty for a clan nobody freed this turn.
pub(crate) fn freed_note(w: &World, me: u32, k: &Clan) -> String {
    let Some(by) = allegiance::freed_by(w, k.id) else { return String::new() };
    if by == me {
        "freed by your army: it is yours if your army stays alone on its home one more end".to_string()
    } else {
        let n = name(w, by);
        format!("freed by {n}'s army: it is {n}'s if that army stays alone on its home one more end")
    }
}

/// The roster: every living clan by owner, each as `id@(q,r) people`, a freed one first and with who freed it. The
/// largest named in `clans:` above are in it too, so any clan id can be found and asked of `inspect`.
pub(crate) fn roster(w: &World, me: u32) -> String {
    let mut out = String::from("clans by owner (id@home people; every clan, inspect any with '#ID'):\n");
    let entry = |k: &Clan| {
        let h = w.tiles[k.home].hex();
        let freed = allegiance::freed_by(w, k.id).map_or(String::new(), |by| {
            let who = if by == me { "your".to_string() } else { format!("{}'s", name(w, by)) };
            format!(" freed by {who} army")
        });
        format!("{}@({},{}) {:.1}{freed}", k.id, h.q, h.r, k.people)
    };
    let mut owners: Vec<Option<u32>> = w.civs.keys().map(|&c| Some(c)).collect();
    owners.push(None);
    for who in owners {
        let mut ks: Vec<&Clan> = w.clans.values().filter(|k| k.civ == who).collect();
        // The clans freed this turn first, then the biggest.
        let freed = |k: &Clan| allegiance::freed_by(w, k.id).is_some();
        ks.sort_by(|a, b| freed(b).cmp(&freed(a)).then(b.people.total_cmp(&a.people)).then(a.id.cmp(&b.id)));
        let label = match who {
            Some(c) if c == me => format!("civ {c} {} (you)", name(w, c)),
            Some(c) => format!("civ {c} {}", name(w, c)),
            None => "unaligned".to_string(),
        };
        let people: f64 = ks.iter().map(|k| k.people).sum();
        let list =
            if ks.is_empty() { "none".to_string() } else { ks.iter().map(|k| entry(k)).collect::<Vec<_>>().join(", ") };
        out += &format!("  {label}: {} clans, {people:.1} people: {list}\n", ks.len());
    }
    out
}
