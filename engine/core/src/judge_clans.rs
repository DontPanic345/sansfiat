//! Clan motion, read from the events: per civ, the clans its armies won, the clans its armies freed,
//! its clans a rival's army freed, and the clans that joined it by gift and by trade.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::events::{By, Event, EventKind};

/// One civ's clan motion over the judged turns.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CivClans {
    /// Unaligned clans its armies won (`ClanJoined` by `By::Army`).
    pub won: u32,
    /// Rivals' clans its armies freed (`ClanFreed`, its `civ`).
    pub freed: u32,
    /// Its clans a rival's army freed (`ClanFreed`, its `other`).
    pub lost: u32,
    /// Clans that joined it by its gifts and by trade at its market.
    pub gift: u32,
    pub trade: u32,
}

/// The civs' clan motion.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClanMotion {
    pub civs: BTreeMap<u32, CivClans>,
}

impl ClanMotion {
    /// Counts one event.
    pub fn event(&mut self, e: &Event) {
        match (e.kind, e.civ, e.by) {
            (EventKind::ClanJoined, Some(c), Some(By::Army)) => self.civs.entry(c).or_default().won += 1,
            (EventKind::ClanJoined, Some(c), Some(By::Gift)) => self.civs.entry(c).or_default().gift += 1,
            (EventKind::ClanJoined, Some(c), Some(By::Trade)) => self.civs.entry(c).or_default().trade += 1,
            (EventKind::ClanFreed, c, _) => {
                if let Some(c) = c {
                    self.civs.entry(c).or_default().freed += 1;
                }
                if let Some(o) = e.other {
                    self.civs.entry(o).or_default().lost += 1;
                }
            }
            _ => {}
        }
    }

    /// The motion summed over every civ.
    pub fn total(&self) -> CivClans {
        self.civs.values().fold(CivClans::default(), |a, c| CivClans {
            won: a.won + c.won,
            freed: a.freed + c.freed,
            lost: a.lost + c.lost,
            gift: a.gift + c.gift,
            trade: a.trade + c.trade,
        })
    }
}

impl CivClans {
    /// The motion in words, for the sweep and the game judge.
    pub fn text(&self) -> String {
        format!("won {} freed {} lost {} gift {} trade {}", self.won, self.freed, self.lost, self.gift, self.trade)
    }
}
