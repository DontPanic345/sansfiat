//! Clan alignment changes, credited to the civs named by the events.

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

pub(crate) fn record(civs: &mut BTreeMap<u32, ClanMotion>, e: &Event) {
    let joined = match e.kind {
        EventKind::ClanJoined => e.civ,
        EventKind::ClanLeft => e.other,
        EventKind::ClanFreed => {
            if let Some(civ) = e.civ {
                civs.entry(civ).or_default().freed += 1;
            }
            if let Some(from) = e.other {
                civs.entry(from).or_default().lost_to_army += 1;
            }
            return;
        }
        _ => return,
    };
    if let (Some(civ), Some(by)) = (joined, e.by) {
        let count = civs.entry(civ).or_default();
        match by {
            By::Army => count.won_by_army += 1,
            By::Gift => count.joined_by_gift += 1,
            By::Trade => count.joined_by_trade += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn motion_credits_the_joining_freer_and_former_civs() {
        let mut civs = BTreeMap::new();
        let events = [
            Event::new(EventKind::ClanJoined, 0).civ(1).by(By::Army),
            Event::new(EventKind::ClanJoined, 0).civ(1).by(By::Gift),
            Event::new(EventKind::ClanLeft, 0).civ(1).other(2).by(By::Trade),
            Event::new(EventKind::ClanFreed, 0).civ(1).other(2),
            Event::new(EventKind::ClanLeft, 0).civ(2),
        ];
        for event in &events {
            record(&mut civs, event);
        }
        assert_eq!(civs[&1], ClanMotion { won_by_army: 1, joined_by_gift: 1, freed: 1, ..ClanMotion::default() });
        assert_eq!(civs[&2], ClanMotion { joined_by_trade: 1, lost_to_army: 1, ..ClanMotion::default() });
    }
}
