//! The `clans` group: how clans change hands over the judged turns, per civ, read from the events:
//! clans won by the civ's armies, clans its armies freed from a rival, its own clans a rival's army
//! freed, and the clans that joined it by gift and by trade.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::events::{By, Event, EventKind};

/// One civ's clan motion.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClanMotion {
    /// Unaligned clans its armies won (`ClanJoined` by army).
    pub won: u32,
    /// A rival's clans its armies freed (`ClanFreed`, it the freer).
    pub freed: u32,
    /// Its clans a rival's army freed (`ClanFreed`, it the one freed from).
    pub freed_from: u32,
    /// Clans that joined it by gift and by trade.
    pub gift: u32,
    pub trade: u32,
}

impl ClanMotion {
    /// This and `other`, summed.
    pub fn plus(self, other: ClanMotion) -> ClanMotion {
        ClanMotion {
            won: self.won + other.won,
            freed: self.freed + other.freed,
            freed_from: self.freed_from + other.freed_from,
            gift: self.gift + other.gift,
            trade: self.trade + other.trade,
        }
    }

    /// As one line of text.
    pub fn text(&self) -> String {
        format!(
            "won {} freed {} lost {} gift {} trade {}",
            self.won, self.freed, self.freed_from, self.gift, self.trade
        )
    }
}

/// The clans group of one game: each civ's motion, and all civs' together.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ClanScores {
    pub civs: BTreeMap<u32, ClanMotion>,
    pub total: ClanMotion,
}

/// The watch's count, a civ at a time.
#[derive(Clone, Debug, Default)]
pub struct Clans {
    civs: BTreeMap<u32, ClanMotion>,
}

impl Clans {
    /// Reads one event of a judged turn.
    pub fn event(&mut self, e: &Event) {
        match (e.kind, e.civ, e.by) {
            (EventKind::ClanJoined, Some(civ), Some(by)) => {
                let m = self.civs.entry(civ).or_default();
                match by {
                    By::Army => m.won += 1,
                    By::Gift => m.gift += 1,
                    By::Trade => m.trade += 1,
                }
            }
            (EventKind::ClanFreed, Some(civ), _) => {
                self.civs.entry(civ).or_default().freed += 1;
                if let Some(from) = e.other {
                    self.civs.entry(from).or_default().freed_from += 1;
                }
            }
            _ => {}
        }
    }

    /// The motion of every clan event in `events`.
    pub fn of(events: &[Event]) -> ClanScores {
        let mut c = Clans::default();
        events.iter().for_each(|e| c.event(e));
        c.scores()
    }

    pub fn scores(&self) -> ClanScores {
        let total = self.civs.values().fold(ClanMotion::default(), |a, &m| a.plus(m));
        ClanScores { civs: self.civs.clone(), total }
    }
}
