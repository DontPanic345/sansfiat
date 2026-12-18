//! Clan motion attributed to the civs named in the event log.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::events::{By, Event, EventKind};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClanMotion {
    pub won_by_army: u32,
    pub freed: u32,
    pub lost_to_army: u32,
    pub joined_by_gift: u32,
    pub joined_by_trade: u32,
}

impl ClanMotion {
    pub fn add(&mut self, other: Self) {
        self.won_by_army += other.won_by_army;
        self.freed += other.freed;
        self.lost_to_army += other.lost_to_army;
        self.joined_by_gift += other.joined_by_gift;
        self.joined_by_trade += other.joined_by_trade;
    }
}

pub(crate) fn count(civs: &mut BTreeMap<u32, ClanMotion>, e: &Event) {
    match (e.kind, e.civ, e.by) {
        (EventKind::ClanJoined, Some(civ), Some(by)) => {
            let motion = civs.entry(civ).or_default();
            match by {
                By::Army => motion.won_by_army += 1,
                By::Gift => motion.joined_by_gift += 1,
                By::Trade => motion.joined_by_trade += 1,
            }
        }
        (EventKind::ClanFreed, Some(civ), _) => {
            civs.entry(civ).or_default().freed += 1;
            if let Some(former) = e.other {
                civs.entry(former).or_default().lost_to_army += 1;
            }
        }
        _ => {}
    }
}
