use super::{Fact, Reader};
use crate::{market::total, stats, World};

impl Reader<'_> {
    pub(super) fn clan_eval(&self, f: &Fact, w: &World) -> Result<bool, String> {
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
            Fact::Residents { at, civ, freed_by, cmp } => {
                let (home, owner, freed) = (self.tile(at)?, self.opt_civ(*civ)?, self.opt_civ(*freed_by)?);
                cmp.holds(
                    w.clans
                        .values()
                        .filter(|k| {
                            k.home == home
                                && k.people > 0.0
                                && k.civ == owner
                                && freed.is_none_or(|by| k.freed.is_some_and(|f| f.by == by && f.turn == w.turn))
                        })
                        .count() as f64,
                )?
            }
            Fact::Standing { civ, cmp } => {
                cmp.holds(stats::standing(w).get(&self.civ(*civ)?).copied().unwrap_or_default())?
            }
            _ => unreachable!(),
        })
    }
    pub(super) fn clan_words(&self, f: &Fact, w: &World) -> String {
        let at = |t| self.tile_words(t, w);
        match f {
            Fact::ClanCiv { at: t, civ: Some(k) } => format!("the clan at {} is {}'s", at(t), self.civ_name(*k, w)),
            Fact::ClanCiv { at: t, civ: None } => format!("the clan at {} is unaligned", at(t)),
            Fact::ClanPeople { at: t, cmp } => format!("the clan at {} has {} people", at(t), cmp.words()),
            Fact::ClanHarvested { at: t } => format!("the clan at {} harvested", at(t)),
            Fact::Residents { at: t, civ, freed_by, cmp } => {
                let owner = civ.map_or_else(|| "unaligned".to_string(), |c| self.civ_name(c, w));
                let freed = freed_by
                    .map_or_else(String::new, |c| format!(" freed this turn by {}'s army", self.civ_name(c, w)));
                format!("{} living {owner} residents at {}{freed}", cmp.words(), at(t))
            }
            Fact::Standing { civ, cmp } => format!("{}'s Standing is {}", self.civ_name(*civ, w), cmp.words()),
            _ => unreachable!(),
        }
    }
}
