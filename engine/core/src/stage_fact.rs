//! A stage test's facts: what a hold says about the world, how it is read, and its words. A fact
//! reads the world through the engine's own queries (`units::cut_off`, `units::store_of`,
//! `claim::tile_civ`, `w.contested`, `Civ.besieged`), never a copy of them.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::data::Fighter;
use crate::market::total;
use crate::stage::TileRef;
use crate::stage_clans::ClanFact;
use crate::units::{self, Doing, Unit};
use crate::{claim, settle, EventKind, World};

mod standing;

/// A comparison with a number: every bound given must hold (`{"gt": 2, "lt": 8}` is a band). `eq`
/// holds within 1e-6. A comparison needs at least one bound.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Cmp {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lt: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gt: Option<f64>,
}

impl Cmp {
    /// Whether `x` meets every bound; `Err` when there is none.
    pub fn holds(&self, x: f64) -> Result<bool, String> {
        if self.eq.is_none() && self.lt.is_none() && self.gt.is_none() {
            return Err("a comparison needs eq, lt or gt".into());
        }
        Ok(self.eq.is_none_or(|e| (x - e).abs() <= 1e-6)
            && self.lt.is_none_or(|l| x < l)
            && self.gt.is_none_or(|g| x > g))
    }

    /// The bounds as words: "more than 2 and less than 8", "exactly 0".
    pub fn words(&self) -> String {
        let mut out = Vec::new();
        if let Some(e) = self.eq {
            out.push(format!("exactly {}", num(e)));
        }
        if let Some(g) = self.gt {
            out.push(format!("more than {}", num(g)));
        }
        if let Some(l) = self.lt {
            out.push(format!("less than {}", num(l)));
        }
        out.join(" and ")
    }
}

/// A number as words: whole numbers without a point, others to two places.
fn num(x: f64) -> String {
    if (x - x.round()).abs() < 1e-9 {
        format!("{}", x.round())
    } else {
        format!("{x:.2}")
    }
}

/// A fact the world holds or not. `civ` is an index into the stage's `civs`; "civ k's army" is
/// `units::camp`, its first by id, and its scout `units::scout`. A fact on a unit, clan or store that
/// is gone is false.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Fact {
    Not(Box<Fact>),
    /// Every fact holds.
    All(Vec<Fact>),
    /// Some fact holds.
    Any(Vec<Fact>),
    /// The civ's scout stands on the tile.
    ScoutAt {
        civ: usize,
        at: TileRef,
    },
    ScoutAlive {
        civ: usize,
    },
    /// Its hungry turns in a row are above none.
    ScoutHungry {
        civ: usize,
    },
    ScoutHoming {
        civ: usize,
    },
    /// Its scout's `Doing` is this variant, in lower camel case (`back`, `trapped`, `toStore`, …).
    ScoutDoing {
        civ: usize,
        doing: String,
    },
    /// Its scout's line in the view (`units::doing_text`) starts with this text.
    ScoutDoingText {
        civ: usize,
        starts: String,
    },
    ScoutBuilt {
        civ: usize,
    },
    /// The tile the scout stands on is shut to the civ's units by a rival (`units::shut`).
    ScoutShut {
        civ: usize,
    },
    /// The tile is shut to the civ's units by a rival.
    Shut {
        civ: usize,
        at: TileRef,
    },
    Trail(TileRef),
    /// The civ's army stands on the tile: its first, or its first with `fighter` in it.
    ArmyAt {
        civ: usize,
        at: TileRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fighter: Option<Fighter>,
    },
    ArmyAlive {
        civ: usize,
    },
    /// Its hungry turns in a row are above none.
    ArmyHungry {
        civ: usize,
    },
    /// It has a destination it hasn't reached.
    ArmyMarching {
        civ: usize,
    },
    ArmyPeople {
        civ: usize,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The food in its pack, `fighter` as `ArmyAt`'s.
    ArmyPack {
        civ: usize,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fighter: Option<Fighter>,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// Its pack animals.
    ArmyBeasts {
        civ: usize,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The tile's share in its own ring (`units::ring_of`) is under one.
    ArmyInRing {
        civ: usize,
        at: TileRef,
    },
    /// The civ's army has more people than civ `than`'s.
    MorePeople {
        civ: usize,
        than: usize,
    },
    /// It has a path to the tile, as a move order asks (`units::path_between`).
    ArmyCanReach {
        civ: usize,
        at: TileRef,
    },
    /// Its line is cut (`units::cut_off`).
    LineCut {
        civ: usize,
    },
    /// Its line ends at the store on the tile (`units::store_of`).
    LineEndsAt {
        civ: usize,
        at: TileRef,
    },
    /// An army of the civ holds or stands on the tile; with `civ` null, no army does.
    HeldBy {
        at: TileRef,
        civ: Option<usize>,
    },
    /// The tile is the civ's land (`claim::tile_civ`); with `civ` null, nobody's.
    LandOf {
        at: TileRef,
        civ: Option<usize>,
    },
    /// The tile is contested this turn (`w.contested`); with no tile, some tile is.
    Fought {
        #[serde(default)]
        at: Option<TileRef>,
    },
    SettlementAt {
        civ: usize,
        at: TileRef,
    },
    SignpostAt {
        civ: usize,
        at: TileRef,
    },
    /// The food in the civ's store on the tile, capital or settlement.
    StoreFood {
        civ: usize,
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The store holds more food than before the turn; false on turn 0.
    StoreRose {
        civ: usize,
        at: TileRef,
    },
    /// Its food is at most its cap (a capital's store has none).
    StoreWithinCap {
        civ: usize,
        at: TileRef,
    },
    /// The levy the store took this turn (`Civ.levied`, `w.settle_levied`).
    LevyPaid {
        civ: usize,
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The civ's capital hasn't fallen.
    CapitalStands {
        civ: usize,
    },
    Besieged {
        civ: usize,
    },
    /// The clan whose home is the tile is the civ's; with `civ` null, it is unaligned.
    ClanCiv {
        at: TileRef,
        civ: Option<usize>,
    },
    /// The civ's Standing (`stats::standing`) meets the comparison.
    Standing {
        civ: usize,
        #[serde(flatten)]
        cmp: Cmp,
    },
    ClanPeople {
        at: TileRef,
        #[serde(flatten)]
        cmp: Cmp,
    },
    /// The clan whose home is the tile harvested anything this turn.
    ClanHarvested {
        at: TileRef,
    },
    /// A clan and its herd (`stage_clans.rs`).
    Clan(ClanFact),
    /// The count of events of the kind, so far or this turn, that match each filter given: the
    /// event's civ and other civ, its tile, the clan whose home is `clan` now, and its amount.
    Events {
        kind: EventKind,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        civ: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        other: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        at: Option<TileRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        clan: Option<TileRef>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        amount: Option<Cmp>,
        #[serde(default, rename = "thisTurn")]
        this_turn: bool,
        #[serde(flatten)]
        cmp: Cmp,
    },
}

/// The `Doing` variants by their lower camel names, as a fact writes them.
const DOINGS: &[&str] = &["idle", "searching", "toStore", "filling", "tooFar", "back", "trapped"];

fn doing_name(d: Doing) -> &'static str {
    match d {
        Doing::Idle => "idle",
        Doing::Searching => "searching",
        Doing::ToStore(..) => "toStore",
        Doing::Filling(_) => "filling",
        Doing::TooFar(_) => "tooFar",
        Doing::Back(_) => "back",
        Doing::Trapped(_) => "trapped",
    }
}

/// What a fact is read against beside the world: the civ ids the test's indices stand for, its
/// marks, and each store's food before the turn (by civ id and tile), for `storeRose`.
pub struct Reader<'a> {
    pub civs: &'a [u32],
    pub marks: &'a BTreeMap<char, usize>,
    pub turn: u32,
    pub before: &'a BTreeMap<(u32, usize), f64>,
    /// Each clan's breeding stock before the turn (`stage_clans::stocks`).
    pub stocks: &'a BTreeMap<u32, f64>,
}

/// Every store's food, by civ id and tile: what `storeRose` compares with after the turn.
pub fn store_food(w: &World) -> BTreeMap<(u32, usize), f64> {
    let mut out = BTreeMap::new();
    for c in w.civs.values() {
        for t in settle::roots(w, c.id) {
            if let Some(s) = settle::store(w, c.id, t) {
                out.insert((c.id, t), total(&s.store));
            }
        }
    }
    out
}

impl Reader<'_> {
    pub fn civ(&self, k: usize) -> Result<u32, String> {
        self.civs.get(k).copied().ok_or(format!("there is no civ {k}"))
    }

    pub fn civ_name(&self, k: usize, w: &World) -> String {
        match self.civs.get(k).and_then(|id| w.civs.get(id)) {
            Some(c) => c.name.clone(),
            None => format!("civ {k}"),
        }
    }

    pub fn tile(&self, r: &TileRef) -> Result<usize, String> {
        match *r {
            TileRef::Mark { mark } => self.marks.get(&mark).copied().ok_or(format!("no tile is marked {mark:?}")),
            TileRef::Tile { tile } => Ok(tile),
        }
    }

    /// A tile as words: its `(q, r)`.
    pub fn tile_words(&self, r: &TileRef, w: &World) -> String {
        match self.tile(r).ok().and_then(|i| w.tiles.get(i)) {
            Some(t) => format!("({}, {})", t.q, t.r),
            None => "a tile that is not on the map".into(),
        }
    }

    fn scout<'w>(&self, k: usize, w: &'w World) -> Result<Option<&'w Unit>, String> {
        Ok(units::scout(w, self.civ(k)?))
    }

    fn army<'w>(&self, k: usize, w: &'w World) -> Result<Option<&'w Unit>, String> {
        Ok(units::camp(w, self.civ(k)?))
    }

    /// `army`, or the civ's first with `fighter` in it.
    fn army_of<'w>(&self, k: usize, fighter: Option<Fighter>, w: &'w World) -> Result<Option<&'w Unit>, String> {
        let Some(f) = fighter else { return self.army(k, w) };
        let civ = self.civ(k)?;
        Ok(w.units.values().find(|u| u.civ == civ && u.camp().is_some_and(|c| c.stack[f.index()] > 0.0)))
    }

    fn clan<'w>(&self, at: &TileRef, w: &'w World) -> Result<Option<&'w crate::clans::Clan>, String> {
        let t = self.tile(at)?;
        Ok(w.clans.values().find(|k| k.home == t))
    }

    fn opt_civ(&self, k: Option<usize>) -> Result<Option<u32>, String> {
        k.map(|k| self.civ(k)).transpose()
    }

    /// Reads `f` in `w`. `Err` is a fact that names no civ or mark, or is malformed.
    pub fn eval(&self, f: &Fact, w: &World) -> Result<bool, String> {
        Ok(match f {
            Fact::Not(inner) => !self.eval(inner, w)?,
            Fact::All(fs) => {
                let mut ok = true;
                for f in fs {
                    ok &= self.eval(f, w)?;
                }
                ok
            }
            Fact::Any(fs) => {
                let mut ok = false;
                for f in fs {
                    ok |= self.eval(f, w)?;
                }
                ok
            }
            Fact::ScoutAt { civ, at } => {
                let t = self.tile(at)?;
                self.scout(*civ, w)?.is_some_and(|u| u.tile() == t)
            }
            Fact::ScoutAlive { civ } => self.scout(*civ, w)?.is_some(),
            Fact::ScoutHungry { civ } => self.scout(*civ, w)?.is_some_and(|u| u.hungry > 0),
            Fact::ScoutHoming { civ } => self.scout(*civ, w)?.and_then(|u| u.scout()).is_some_and(|s| s.homing),
            Fact::ScoutDoing { civ, doing } => {
                if !DOINGS.contains(&doing.as_str()) {
                    return Err(format!("no doing {doing:?}"));
                }
                self.scout(*civ, w)?.and_then(|u| u.scout()).is_some_and(|s| doing_name(s.doing) == doing.as_str())
            }
            Fact::ScoutDoingText { civ, starts } => {
                self.scout(*civ, w)?.is_some_and(|u| units::doing_text(w, u).starts_with(starts.as_str()))
            }
            Fact::ScoutBuilt { civ } => self.scout(*civ, w)?.and_then(|u| u.scout()).is_some_and(|s| s.built),
            Fact::ScoutShut { civ } => {
                let id = self.civ(*civ)?;
                self.scout(*civ, w)?.is_some_and(|u| units::shut(w, id).contains_key(&u.tile()))
            }
            Fact::Shut { civ, at } => {
                let t = self.tile(at)?;
                units::shut(w, self.civ(*civ)?).contains_key(&t)
            }
            Fact::Trail(at) => {
                let t = self.tile(at)?;
                w.tiles.get(t).ok_or(format!("{t} is not a tile"))?.trail
            }
            Fact::ArmyAt { civ, at, fighter } => {
                let t = self.tile(at)?;
                self.army_of(*civ, *fighter, w)?.is_some_and(|u| u.home == t)
            }
            Fact::ArmyAlive { civ } => self.army(*civ, w)?.is_some(),
            Fact::ArmyHungry { civ } => self.army(*civ, w)?.is_some_and(|u| u.hungry > 0),
            Fact::ArmyMarching { civ } => {
                self.army(*civ, w)?.is_some_and(|u| u.camp().and_then(|c| c.dest).is_some_and(|d| d != u.home))
            }
            Fact::ArmyPeople { civ, cmp } => match self.army(*civ, w)? {
                Some(u) => cmp.holds(u.people)?,
                None => false,
            },
            Fact::ArmyPack { civ, cmp, fighter } => match self.army_of(*civ, *fighter, w)? {
                Some(u) => cmp.holds(total(&u.store))?,
                None => false,
            },
            Fact::ArmyBeasts { civ, cmp } => match self.army(*civ, w)? {
                Some(u) => cmp.holds(u.beasts)?,
                None => false,
            },
            Fact::ArmyInRing { civ, at } => {
                let t = self.tile(at)?;
                self.army(*civ, w)?.is_some_and(|u| units::ring_of(w, u.id).get(&t).is_some_and(|&s| s < 1.0))
            }
            Fact::MorePeople { civ, than } => match (self.army(*civ, w)?, self.army(*than, w)?) {
                (Some(a), Some(b)) => a.people > b.people,
                (Some(_), None) => true,
                _ => false,
            },
            Fact::ArmyCanReach { civ, at } => {
                let t = self.tile(at)?;
                self.army(*civ, w)?.is_some_and(|u| units::path_between(w, u.home, t).is_some())
            }
            Fact::LineCut { civ } => self.army(*civ, w)?.is_some_and(|u| units::cut_off(w, u.id)),
            Fact::LineEndsAt { civ, at } => {
                let t = self.tile(at)?;
                self.army(*civ, w)?.is_some_and(|u| units::store_of(w, u.id) == Some(t))
            }
            Fact::HeldBy { at, civ } => {
                let t = self.tile(at)?;
                let civ = self.opt_civ(*civ)?;
                let mut armies = w
                    .units
                    .values()
                    .filter(|u| u.camp().is_some() && u.people > 1e-9 && (u.home == t || u.held().contains(&t)));
                match civ {
                    Some(c) => armies.any(|u| u.civ == c),
                    None => armies.next().is_none(),
                }
            }
            Fact::LandOf { at, civ } => claim::tile_civ(w, self.tile(at)?) == self.opt_civ(*civ)?,
            Fact::Fought { at } => match at {
                Some(at) => w.contested.contains(&self.tile(at)?),
                None => !w.contested.is_empty(),
            },
            Fact::SettlementAt { civ, at } => {
                let c = self.civ(*civ)?;
                settle::at(w, self.tile(at)?).is_some_and(|s| s.civ == c)
            }
            Fact::SignpostAt { civ, at } => {
                let t = self.tile(at)?;
                w.civs.get(&self.civ(*civ)?).is_some_and(|c| c.signposts.iter().any(|s| s.tile == t))
            }
            Fact::StoreFood { civ, at, cmp } => match settle::store(w, self.civ(*civ)?, self.tile(at)?) {
                Some(s) => cmp.holds(total(&s.store))?,
                None => false,
            },
            Fact::StoreRose { civ, at } => {
                let (c, t) = (self.civ(*civ)?, self.tile(at)?);
                match (settle::store(w, c, t), self.before.get(&(c, t))) {
                    (Some(s), Some(&b)) => self.turn > 0 && total(&s.store) > b + 1e-9,
                    _ => false,
                }
            }
            Fact::StoreWithinCap { civ, at } => {
                let (c, t) = (self.civ(*civ)?, self.tile(at)?);
                match settle::at(w, t).filter(|s| s.civ == c) {
                    Some(s) => total(&s.store) <= crate::data::SETTLE.store_cap + 1e-6,
                    None => settle::store(w, c, t).is_some(),
                }
            }
            Fact::LevyPaid { civ, at, cmp } => {
                let (c, t) = (self.civ(*civ)?, self.tile(at)?);
                let paid = settle::seat(w, c, t).map(|s| match s.settlement {
                    None => w.civs[&c].levied,
                    Some(id) => w.settle_levied.get(&id).copied().unwrap_or(0.0),
                });
                match paid {
                    Some(p) => cmp.holds(p)?,
                    None => false,
                }
            }
            Fact::CapitalStands { civ } => w.civs.get(&self.civ(*civ)?).is_some_and(|c| !c.is_out()),
            Fact::Besieged { civ } => w.civs.get(&self.civ(*civ)?).is_some_and(|c| c.besieged),
            Fact::ClanCiv { at, civ } => {
                let civ = self.opt_civ(*civ)?;
                self.clan(at, w)?.is_some_and(|k| k.civ == civ)
            }
            Fact::ClanPeople { at, cmp } => match self.clan(at, w)? {
                Some(k) => cmp.holds(k.people)?,
                None => false,
            },
            Fact::Standing { civ, cmp } => cmp.holds(standing::share(w, self.civ(*civ)?))?,
            Fact::ClanHarvested { at } => self.clan(at, w)?.is_some_and(|k| total(&k.harvest) > 1e-9),
            Fact::Clan(f) => f.eval(self, w)?,
            Fact::Events { kind, civ, other, at, clan, amount, this_turn, cmp } => {
                let civ = self.opt_civ(*civ)?;
                let other = self.opt_civ(*other)?;
                let at = at.as_ref().map(|a| self.tile(a)).transpose()?;
                let clan = match clan {
                    Some(c) => Some(self.clan(c, w)?.map(|k| k.id)),
                    None => None,
                };
                let mut n = 0;
                for e in w.events.iter().filter(|e| e.kind == *kind) {
                    // The turn just completed: `Run::step` has ended it and advanced `w.turn`.
                    let ok = (!this_turn || e.turn + 1 == w.turn)
                        && civ.is_none_or(|c| e.civ == Some(c))
                        && other.is_none_or(|c| e.other == Some(c))
                        && at.is_none_or(|t| e.tile == t)
                        && clan.is_none_or(|k| k.is_some() && e.clan == k);
                    let ok = ok
                        && match amount {
                            Some(a) => e.amount.map(|x| a.holds(x)).transpose()?.unwrap_or(false),
                            None => true,
                        };
                    n += usize::from(ok);
                }
                cmp.holds(n as f64)?
            }
        })
    }

    /// A fact as words: "Red's scout is hungry", "(3, 0) is nobody's land".
    pub fn words(&self, f: &Fact, w: &World) -> String {
        let scout = |civ: &usize| format!("{}'s scout", self.civ_name(*civ, w));
        let army = |civ: &usize| format!("{}'s army", self.civ_name(*civ, w));
        let force = |civ: &usize, fighter: &Option<Fighter>| match fighter {
            Some(f) => format!("{}'s army of {}", self.civ_name(*civ, w), f.rules().name),
            None => army(civ),
        };
        let at = |t: &TileRef| self.tile_words(t, w);
        let whose = |civ: &Option<usize>| match civ {
            Some(k) => format!("{}'s", self.civ_name(*k, w)),
            None => "nobody's".to_string(),
        };
        let list = |fs: &[Fact], join: &str| fs.iter().map(|f| self.words(f, w)).collect::<Vec<_>>().join(join);
        match f {
            Fact::Not(inner) => match &**inner {
                Fact::ScoutHungry { civ } => format!("{} is not hungry", scout(civ)),
                Fact::ScoutShut { civ } => format!("{} is not on a shut tile", scout(civ)),
                Fact::ScoutAt { civ, at: t } => format!("{} is not at {}", scout(civ), at(t)),
                Fact::ScoutAlive { civ } => format!("{} is gone", scout(civ)),
                Fact::ArmyAlive { civ } => format!("{} is gone", army(civ)),
                Fact::ArmyHungry { civ } => format!("{} is not hungry", army(civ)),
                Fact::ArmyAt { civ, at: t, fighter } => format!("{} is not at {}", force(civ, fighter), at(t)),
                Fact::ArmyCanReach { civ, at: t } => format!("{} can't reach {}", army(civ), at(t)),
                Fact::LineCut { civ } => format!("{}'s line is open", army(civ)),
                Fact::ArmyInRing { civ, at: t } => format!("{} is past {}'s ring", at(t), army(civ)),
                Fact::Fought { at: None } => "no tile is fought over".to_string(),
                Fact::Fought { at: Some(t) } => format!("{} is not fought over", at(t)),
                Fact::Besieged { civ } => format!("{} is not besieged", self.civ_name(*civ, w)),
                Fact::ClanHarvested { at: t } => format!("the clan at {} harvests nothing", at(t)),
                Fact::SignpostAt { civ, at: t } => {
                    format!("{} has no signpost at {}", self.civ_name(*civ, w), at(t))
                }
                other => format!("not ({})", self.words(other, w)),
            },
            Fact::All(fs) => format!("({})", list(fs, " and ")),
            Fact::Any(fs) => format!("({})", list(fs, " or ")),
            Fact::ScoutAt { civ, at: t } => format!("{} is at {}", scout(civ), at(t)),
            Fact::ScoutAlive { civ } => format!("{} is alive", scout(civ)),
            Fact::ScoutHungry { civ } => format!("{} is hungry", scout(civ)),
            Fact::ScoutHoming { civ } => format!("{} is walking home to its store", scout(civ)),
            Fact::ScoutDoing { civ, doing } => format!("{} is {doing}", scout(civ)),
            Fact::ScoutDoingText { civ, starts } => format!("{} says it is {starts}", scout(civ)),
            Fact::ScoutBuilt { civ } => format!("{} has built its trails", scout(civ)),
            Fact::ScoutShut { civ } => format!("{} is on a tile a rival holds", scout(civ)),
            Fact::Shut { civ, at: t } => format!("{} is held against {}", at(t), self.civ_name(*civ, w)),
            Fact::Trail(t) => format!("{} has a trail", at(t)),
            Fact::ArmyAt { civ, at: t, fighter } => format!("{} is at {}", force(civ, fighter), at(t)),
            Fact::ArmyAlive { civ } => format!("{} is alive", army(civ)),
            Fact::ArmyHungry { civ } => format!("{} is hungry", army(civ)),
            Fact::ArmyMarching { civ } => format!("{} is marching", army(civ)),
            Fact::ArmyPeople { civ, cmp } => format!("{} has {} people", army(civ), cmp.words()),
            Fact::ArmyPack { civ, cmp, fighter } => {
                format!("{}'s pack holds {} food", force(civ, fighter), cmp.words())
            }
            Fact::ArmyBeasts { civ, cmp } => format!("{} has {} pack animals", army(civ), cmp.words()),
            Fact::ArmyInRing { civ, at: t } => format!("{} is in {}'s ring", at(t), army(civ)),
            Fact::MorePeople { civ, than } => format!("{} has more people than {}", army(civ), army(than)),
            Fact::ArmyCanReach { civ, at: t } => format!("{} can reach {}", army(civ), at(t)),
            Fact::LineCut { civ } => format!("{}'s line is cut", army(civ)),
            Fact::LineEndsAt { civ, at: t } => format!("{}'s line ends at {}", army(civ), at(t)),
            Fact::HeldBy { at: t, civ: Some(k) } => format!("{} holds {}", army(k), at(t)),
            Fact::HeldBy { at: t, civ: None } => format!("no army holds {}", at(t)),
            Fact::LandOf { at: t, civ } => format!("{} is {} land", at(t), whose(civ)),
            Fact::Fought { at: None } => "a tile is fought over".to_string(),
            Fact::Fought { at: Some(t) } => format!("{} is fought over", at(t)),
            Fact::SettlementAt { civ, at: t } => format!("{} has a settlement at {}", self.civ_name(*civ, w), at(t)),
            Fact::SignpostAt { civ, at: t } => format!("{} has a signpost at {}", self.civ_name(*civ, w), at(t)),
            Fact::StoreFood { civ, at: t, cmp } => {
                format!("{}'s store at {} holds {} food", self.civ_name(*civ, w), at(t), cmp.words())
            }
            Fact::StoreRose { civ, at: t } => {
                format!("{}'s store at {} holds more food than a turn before", self.civ_name(*civ, w), at(t))
            }
            Fact::StoreWithinCap { civ, at: t } => {
                format!("{}'s store at {} is within its cap", self.civ_name(*civ, w), at(t))
            }
            Fact::LevyPaid { civ, at: t, cmp } => {
                format!("the levy into {}'s store at {} is {}", self.civ_name(*civ, w), at(t), cmp.words())
            }
            Fact::CapitalStands { civ } => format!("{}'s capital stands", self.civ_name(*civ, w)),
            Fact::Besieged { civ } => format!("{} is besieged", self.civ_name(*civ, w)),
            Fact::ClanCiv { at: t, civ: Some(k) } => format!("the clan at {} is {}'s", at(t), self.civ_name(*k, w)),
            Fact::ClanCiv { at: t, civ: None } => format!("the clan at {} is unaligned", at(t)),
            Fact::ClanPeople { at: t, cmp } => format!("the clan at {} has {} people", at(t), cmp.words()),
            Fact::Standing { civ, cmp } => standing::words(&self.civ_name(*civ, w), cmp),
            Fact::ClanHarvested { at: t } => format!("the clan at {} harvested", at(t)),
            Fact::Clan(f) => f.words(self, w),
            Fact::Events { kind, civ, other, at: t, clan, amount, this_turn, cmp } => {
                let name = serde_json::to_value(kind).ok().and_then(|v| v.as_str().map(String::from));
                let mut s = format!("{} {} events", cmp.words(), name.unwrap_or_default());
                if let Some(k) = civ {
                    s += &format!(" of {}", self.civ_name(*k, w));
                }
                if let Some(k) = other {
                    s += &format!(" with {}", self.civ_name(*k, w));
                }
                if let Some(t) = t {
                    s += &format!(" at {}", at(t));
                }
                if let Some(t) = clan {
                    s += &format!(" for the clan at {}", at(t));
                }
                if let Some(a) = amount {
                    s += &format!(" of {}", a.words());
                }
                if *this_turn {
                    s += " this turn";
                }
                format!("there are {s}")
            }
        }
    }
}
