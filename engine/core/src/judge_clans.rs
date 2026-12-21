//! Clan motion after the pick, counted from the events as the watch sees them.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::events::{By, Event, EventKind};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClanMotion {
    pub won_by_army: u32,
    pub freed: u32,
    pub freed_by_rival: u32,
    pub joined_by_gift: u32,
    pub joined_by_trade: u32,
}

impl ClanMotion {
    pub fn add(&mut self, other: &Self) {
        self.won_by_army += other.won_by_army;
        self.freed += other.freed;
        self.freed_by_rival += other.freed_by_rival;
        self.joined_by_gift += other.joined_by_gift;
        self.joined_by_trade += other.joined_by_trade;
    }
}

pub(crate) fn record(civs: &mut BTreeMap<u32, ClanMotion>, e: &Event) {
    let to = match e.kind {
        EventKind::ClanFreed => {
            if let Some(freer) = e.civ.and_then(|id| civs.get_mut(&id)) {
                freer.freed += 1;
            }
            if let Some(former) = e.other.and_then(|id| civs.get_mut(&id)) {
                former.freed_by_rival += 1;
            }
            return;
        }
        EventKind::ClanJoined => e.civ,
        EventKind::ClanLeft => e.other,
        _ => return,
    };
    let Some(joined) = to.and_then(|id| civs.get_mut(&id)) else { return };
    match e.by {
        Some(By::Army) if e.kind == EventKind::ClanJoined => joined.won_by_army += 1,
        Some(By::Gift) => joined.joined_by_gift += 1,
        Some(By::Trade) => joined.joined_by_trade += 1,
        _ => {}
    }
}
