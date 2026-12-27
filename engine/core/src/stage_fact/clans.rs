//! Clan and Standing facts read the completed world.

use super::{Fact, Reader};
use crate::{market::total, stage::TileRef, stats, World};

impl Reader<'_> {
    pub(super) fn clan<'w>(&self, at: &TileRef, w: &'w World) -> Result<Option<&'w crate::clans::Clan>, String> {
        let t = self.tile(at)?;
        Ok(w.clans.values().find(|k| k.home == t))
    }

    pub(super) fn clan_fact(&self, f: &Fact, w: &World) -> Result<bool, String> {
        Ok(match f {
            Fact::ClanCiv { at, civ } => {
                let civ = self.opt_civ(*civ)?;
                self.clan(at, w)?.is_some_and(|k| k.civ == civ)
            }
            Fact::ClanPeople { at, cmp } => match self.clan(at, w)? {
                Some(k) => cmp.holds(k.people)?,
                None => false,
            },
            Fact::ClanHarvested { at } => self.clan(at, w)?.is_some_and(|k| total(&k.harvest) > 1e-9),
            Fact::Resident { id, at, civ, freed_by, fed } => {
                let home = self.tile(at)?;
                let owner = self.opt_civ(*civ)?;
                let freed = self.opt_civ(*freed_by)?;
                w.clans.get(id).is_some_and(|k| {
                    k.home == home
                        && k.people > 0.0
                        && k.civ == owner
                        && k.freed.map(|f| f.by) == freed
                        && (!fed || !k.starving)
                })
            }
            Fact::Standing { civ, cmp } => cmp.holds(stats::standing(w)[&self.civ(*civ)?] * 100.0)?,
            _ => unreachable!("not a clan fact"),
        })
    }

    pub(super) fn clan_words(&self, f: &Fact, w: &World) -> String {
        let at = |t: &TileRef| self.tile_words(t, w);
        match f {
            Fact::ClanCiv { at: t, civ: Some(k) } => format!("the clan at {} is {}'s", at(t), self.civ_name(*k, w)),
            Fact::ClanCiv { at: t, civ: None } => format!("the clan at {} is unaligned", at(t)),
            Fact::ClanPeople { at: t, cmp } => format!("the clan at {} has {} people", at(t), cmp.words()),
            Fact::Not(inner) => match &**inner {
                Fact::ClanHarvested { at: t } => format!("the clan at {} harvests nothing", at(t)),
                _ => unreachable!("not a clan fact"),
            },
            Fact::ClanHarvested { at: t } => format!("the clan at {} harvested", at(t)),
            Fact::Resident { id, at: t, civ, freed_by, fed } => {
                let owner = civ.map_or("unaligned".to_string(), |c| format!("{}'s", self.civ_name(c, w)));
                let released =
                    freed_by.map_or("".to_string(), |c| format!(", freed by {}'s army this turn", self.civ_name(c, w)));
                let living = if *fed { "fed" } else { "living" };
                format!("{living} clan #{id} at {} is {owner}{released}", at(t))
            }
            Fact::Standing { civ, cmp } => format!("{}'s Standing (%) is {}", self.civ_name(*civ, w), cmp.words()),
            _ => unreachable!("not a clan fact"),
        }
    }
}
