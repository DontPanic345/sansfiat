//! The clan and Standing facts of a stage test: every resident of a home read by civ and count, the
//! civ whose army freed one this turn, and a civ's Standing. They read the end-turn world through
//! `allegiance::freed_by` and `stats::standing`, never a copy.

use super::{Fact, Reader};
use crate::{allegiance, stats, World};

impl Reader<'_> {
    /// The clans with people living on the tile, by id.
    fn residents(&self, at: &crate::stage::TileRef, w: &World) -> Result<Vec<u32>, String> {
        let t = self.tile(at)?;
        Ok(w.clans.values().filter(|k| k.home == t && k.people > 1e-9).map(|k| k.id).collect())
    }

    /// Reads a clan or Standing fact; `None` for any other.
    pub(super) fn eval_clans(&self, f: &Fact, w: &World) -> Result<Option<bool>, String> {
        Ok(Some(match f {
            Fact::Residents { at, civ, n } => {
                let civ = self.opt_civ(*civ)?;
                self.residents(at, w)?.iter().filter(|id| w.clans[id].civ == civ).count() == *n
            }
            Fact::FreedBy { at, civ } => {
                let civ = self.opt_civ(*civ)?;
                let ids = self.residents(at, w)?;
                match civ {
                    Some(_) => ids.iter().any(|&id| allegiance::freed_by(w, id) == civ && w.clans[&id].civ.is_none()),
                    None => ids.iter().all(|&id| allegiance::freed_by(w, id).is_none()),
                }
            }
            Fact::Standing { civ, cmp } => {
                cmp.holds(stats::standing(w).get(&self.civ(*civ)?).copied().unwrap_or(0.0))?
            }
            _ => return Ok(None),
        }))
    }

    /// The words of a clan or Standing fact.
    pub(super) fn words_clans(&self, f: &Fact, w: &World) -> Option<String> {
        let at = |t: &crate::stage::TileRef| self.tile_words(t, w);
        let who = |c: &Option<usize>| match c {
            Some(k) => format!("{}'s", self.civ_name(*k, w)),
            None => "unaligned".to_string(),
        };
        Some(match f {
            Fact::Residents { at: t, civ, n } => format!("{n} clans with people at {} are {}", at(t), who(civ)),
            Fact::FreedBy { at: t, civ: Some(k) } => {
                format!("a clan at {} was freed by {}'s army this turn", at(t), self.civ_name(*k, w))
            }
            Fact::FreedBy { at: t, civ: None } => format!("no clan at {} carries a freed marker this turn", at(t)),
            Fact::Standing { civ, cmp } => format!("{}'s Standing is {}", self.civ_name(*civ, w), cmp.words()),
            _ => return None,
        })
    }
}
