//! The judge's clan motion, with each count beside the same count in the control.

use std::collections::BTreeMap;

use engine::judge::ClanMotion;

pub(crate) fn beside(game: &ClanMotion, control: &ClanMotion) -> String {
    format!(
        "won by army {}/{}, freed {}/{}, freed by rival {}/{}, joined by gift {}/{}, joined by trade {}/{}",
        game.won_by_army,
        control.won_by_army,
        game.freed,
        control.freed,
        game.freed_by_rival,
        control.freed_by_rival,
        game.joined_by_gift,
        control.joined_by_gift,
        game.joined_by_trade,
        control.joined_by_trade
    )
}

pub(crate) fn by_civ(game: &BTreeMap<u32, ClanMotion>, control: &BTreeMap<u32, ClanMotion>) -> String {
    let zero = ClanMotion::default();
    game.iter()
        .map(|(id, g)| format!("civ {id}: {}", beside(g, control.get(id).unwrap_or(&zero))))
        .collect::<Vec<_>>()
        .join("; ")
}
