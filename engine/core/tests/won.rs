//! The `win` step: a clan is won by the army alone on its home, freed by a rival's, and a freed
//! clan leans and joins as any unaligned clan does.

mod common;

use common::*;
use engine::data::*;
use engine::events::By;
use engine::leaning::lean;
use engine::won::win;
use engine::EventKind;

#[test]
fn an_army_alone_on_a_clan_home_wins_it_and_a_rivals_clan_in_two_turns() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let (a, b) = (at_big(-3, 0), at_big(-2, 0));
    let free = put(&mut w, &[a], 6.0);
    let theirs = put(&mut w, &[b], 6.0);
    w.clans.get_mut(&theirs).unwrap().civ = Some(blue);
    let army = put_camp(&mut w, red, a);
    w.events.clear();
    win(&mut w);
    assert_eq!(w.clans[&free].civ, Some(red), "an unaligned clan is won the turn the army ends on it");
    let joined: Vec<_> = w.events.iter().filter(|e| e.kind == EventKind::ClanJoined).collect();
    assert_eq!((joined[0].clan, joined[0].by), (Some(free), Some(By::Army)));
    assert_eq!(w.clans[&theirs].civ, Some(blue), "the army is not on the rival's clan");
    camp_mut(&mut w, army).actor.home = b;
    win(&mut w);
    let c = &w.clans[&theirs];
    assert_eq!((c.civ, c.freed), (None, Some(red)), "a rival's clan is freed first");
    assert!(c.leaning.is_empty() && c.gifts.is_empty() && c.drawn == 0);
    assert_eq!(kinds(&w, EventKind::ClanFreed), 1);
    let text = w.events.iter().find(|e| e.kind == EventKind::ClanFreed).unwrap().text(&w);
    let (r, bl) = (w.civs[&red].name.clone(), w.civs[&blue].name.clone());
    assert_eq!(text, format!("Clan {theirs} is freed from {bl} by {r}'s army: one more turn makes it {r}'s"));
    win(&mut w);
    assert_eq!((w.clans[&theirs].civ, w.clans[&theirs].freed), (Some(red), None), "and won the next");
    camp_mut(&mut w, army).actor.home = at_big(-4, 0);
    win(&mut w);
    assert_eq!(w.clans[&free].civ, Some(red), "a won clan stays won after the army leaves");
}

#[test]
fn two_civs_armies_on_a_home_and_a_scout_win_nobody() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let a = at_big(-3, 0);
    let k = put(&mut w, &[a], 6.0);
    put_camp(&mut w, red, a);
    put_camp(&mut w, blue, a);
    win(&mut w);
    assert_eq!(w.clans[&k].civ, None, "a contested home aligns nobody");
    let s = at_big(-2, 1);
    let lone = put(&mut w, &[s], 6.0);
    let scout = led_scout(&w);
    camp_mut(&mut w, scout).actor.home = s;
    win(&mut w);
    assert_eq!(w.clans[&lone].civ, None, "a scout aligns nobody");
    assert_eq!(kinds(&w, EventKind::ClanJoined), 0);
}

#[test]
fn a_freed_clan_joins_by_gifts_like_any_unaligned_clan() {
    let (mut w, ids, _) = led();
    let (red, blue) = (ids[0], ids[1]);
    let k = put(&mut w, &[at_big(-3, 0)], 6.0);
    w.clans.get_mut(&k).unwrap().civ = Some(blue);
    let army = put_camp(&mut w, red, at_big(-3, 0));
    win(&mut w);
    assert_eq!(w.clans[&k].freed, Some(red));
    camp_mut(&mut w, army).actor.home = at_big(-4, 0);
    // Blue's gifts lean it back to Blue: at the join line it joins, and its freedom is cleared.
    w.clans.get_mut(&k).unwrap().leaning.insert(blue, LEANING.join / (1.0 - LEANING.fade) * 1.001);
    w.events.clear();
    lean(&mut w);
    assert_eq!(w.clans[&k].civ, Some(blue));
    assert_eq!(w.clans[&k].freed, None);
}
