//! Clan motion: per civ over the judged turns, the clans it won by army, the clans its armies
//! freed, its clans a rival freed, and the clans that joined it by gift and by trade. Read from the
//! events; the judge never changes the world.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::events::{By, EventKind};
use crate::world::World;

/// One civ's clan motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClanMotion {
    /// Unaligned clans its armies won.
    pub won_by_army: u32,
    /// Rivals' clans its armies freed.
    pub freed: u32,
    /// Its clans a rival's army freed.
    pub freed_from: u32,
    pub by_gift: u32,
    pub by_trade: u32,
}

impl ClanMotion {
    /// The sum of two civs' (or two games') motion.
    pub fn plus(self, o: ClanMotion) -> ClanMotion {
        ClanMotion {
            won_by_army: self.won_by_army + o.won_by_army,
            freed: self.freed + o.freed,
            freed_from: self.freed_from + o.freed_from,
            by_gift: self.by_gift + o.by_gift,
            by_trade: self.by_trade + o.by_trade,
        }
    }

    /// The motion in words.
    pub fn text(&self) -> String {
        format!(
            "won {} freed {} lost {} gift {} trade {}",
            self.won_by_army, self.freed, self.freed_from, self.by_gift, self.by_trade
        )
    }
}

/// Each civ's clan motion over the events from turn `pick` on.
pub fn clan_motion(w: &World, pick: u32) -> BTreeMap<u32, ClanMotion> {
    let mut m: BTreeMap<u32, ClanMotion> = w.civs.keys().map(|&k| (k, ClanMotion::default())).collect();
    for e in w.events.iter().filter(|e| e.turn >= pick) {
        match (e.kind, e.civ) {
            (EventKind::ClanJoined, Some(civ)) => {
                let c = m.entry(civ).or_default();
                match e.by {
                    Some(By::Army) => c.won_by_army += 1,
                    Some(By::Gift) => c.by_gift += 1,
                    Some(By::Trade) => c.by_trade += 1,
                    None => {}
                }
            }
            (EventKind::ClanFreed, Some(civ)) => {
                m.entry(civ).or_default().freed += 1;
                if let Some(from) = e.other {
                    m.entry(from).or_default().freed_from += 1;
                }
            }
            _ => {}
        }
    }
    m
}
