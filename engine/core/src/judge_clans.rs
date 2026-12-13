//! The `clans` group: how clans moved between civs over the judged turns, per civ, read from the
//! events: clans won by its armies (`ClanJoined` by `Army`), clans its armies freed and its clans a
//! rival's army freed (`ClanFreed`), and joins by gift and by trade.

use serde::Serialize;

use crate::events::{By, EventKind};
use crate::world::World;

/// One civ's clan motion.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct ClanCiv {
    pub id: u32,
    /// Clans that joined it by an army standing on their home.
    pub won: u32,
    /// Rivals' clans its armies freed.
    pub freed: u32,
    /// Its clans a rival's army freed.
    pub lost: u32,
    /// Clans that joined it by its gifts, and by trade at its market.
    pub gift: u32,
    pub trade: u32,
}

impl ClanCiv {
    /// `won W freed F lost L gift G trade T`, the one wording of the text.
    pub fn text(&self) -> String {
        format!("won {} freed {} lost {} gift {} trade {}", self.won, self.freed, self.lost, self.gift, self.trade)
    }
}

/// The clans group of one game: each civ in id order.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct ClanScores {
    pub civs: Vec<ClanCiv>,
}

impl ClanScores {
    /// The civ's counts, zero when it has none.
    pub fn of(&self, civ: u32) -> ClanCiv {
        self.civs.iter().find(|c| c.id == civ).cloned().unwrap_or(ClanCiv { id: civ, ..ClanCiv::default() })
    }
}

/// The watch's clan counts: the first event not yet read.
#[derive(Clone, Debug)]
pub struct Clans {
    mark: usize,
    scores: ClanScores,
}

impl Clans {
    pub fn pick(w: &World) -> Clans {
        let civs = w.civs.keys().map(|&id| ClanCiv { id, ..ClanCiv::default() }).collect();
        Clans { mark: w.events.len(), scores: ClanScores { civs } }
    }

    /// Reads the turn that has just ended.
    pub fn turn(&mut self, w: &World) {
        for e in &w.events[self.mark..] {
            match (e.kind, e.civ) {
                (EventKind::ClanJoined, Some(civ)) => {
                    let c = self.civ(civ);
                    match e.by {
                        Some(By::Army) => c.won += 1,
                        Some(By::Gift) => c.gift += 1,
                        Some(By::Trade) => c.trade += 1,
                        None => {}
                    }
                }
                (EventKind::ClanFreed, Some(civ)) => {
                    self.civ(civ).freed += 1;
                    if let Some(from) = e.other {
                        self.civ(from).lost += 1;
                    }
                }
                _ => {}
            }
        }
        self.mark = w.events.len();
    }

    fn civ(&mut self, id: u32) -> &mut ClanCiv {
        let at = match self.scores.civs.iter().position(|c| c.id == id) {
            Some(i) => i,
            None => {
                self.scores.civs.push(ClanCiv { id, ..ClanCiv::default() });
                self.scores.civs.sort_by_key(|c| c.id);
                self.scores.civs.iter().position(|c| c.id == id).expect("just pushed")
            }
        };
        &mut self.scores.civs[at]
    }

    pub fn scores(&self) -> ClanScores {
        self.scores.clone()
    }
}
