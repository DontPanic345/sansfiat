//! What happened in a turn: the events, their wording, and how one is made. A rule makes an event
//! with `Event::new(kind, tile)` and its subject's setters, and records it with `World::emit`.

use serde::{Deserialize, Serialize};

use crate::over::Why;
use crate::world::{Phase, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EventKind {
    ClanDivided,
    ClanStarving,
    ClanMoved,
    ClanFarming,
    ClanHerding,
    ClanSettled,
    ClanGathers,
    ClanMerged,
    MarketFormed,
    MarketFaded,
    TownFormed,
    HearthTamed,
    CentreFormed,
    PregameEnded,
    CivFounded,
    CampRaised,
    WarriorsRaised,
    WarriorsDisbanded,
    CampResupplied,
    CampCutOff,
    CampHungry,
    WarriorsStarved,
    CampForaged,
    CampPillaged,
    ScoutRouteFound,
    ScoutNoRoute,
    ScoutTrailBuilt,
    ScoutPassFound,
    ScoutBlocked,
    ScoutHungry,
    ScoutStarved,
    ScoutKilled,
    ScoutRaised,
    ClanJoined,
    Deployed,
    Held,
    LineCut,
    PeopleLeft,
    ClanLeft,
    ClanFreed,
    ClaimTaken,
    Skirmish,
    Retreated,
    ArchersRaised,
    HorsemenRaised,
    PackAnimals,
    ArmySurrendered,
    CapitalFell,
    GameOver,
    SettlementFounded,
    SettlementTaken,
    CapitalThreatened,
    FeastHeld,
    RouteCut,
}

/// What brought a clan to a civ (`ClanJoined`, `ClanLeft`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum By {
    /// Its home is on the civ's land.
    Land,
    /// Most of its leaning came from the civ's gifts.
    Gift,
    /// Most of its leaning came from trade at the civ's market.
    Trade,
    /// An army of the civ stood alone on its home (`leaning::army`).
    Army,
}

impl By {
    /// The reason as the feed and a clan's notes word it, for the civ named `civ`.
    pub fn words(self, civ: &str) -> String {
        match self {
            By::Land => format!("its home is on {civ}'s land"),
            By::Gift => format!("won by {civ}'s gifts"),
            By::Trade => format!("won by trade at {civ}'s market"),
            By::Army => format!("won by {civ}'s army on its home"),
        }
    }
}

/// Something that happened in a turn. `tile` is where; `other` is the daughter of a division, a
/// zone's size (`Deployed`, `Held`), the civ whose army cut a line (`LineCut`), the civ a clan left
/// for (`ClanLeft`, whose `civ` is the one it left), a settling clan's mother (`SettlementFounded`) or the civ whose unit took a tile (`ClaimTaken`,
/// whose `civ` is the one that lost it) or fought it (`Skirmish`, `Retreated`); `unit` is for units, and `amount` is the tiles lost.
/// An `ArmySurrendered` is the army's civ (`civ`), the rival it joins (`other`), the army (`unit`), the
/// clan it joined (`clan`) and the people (`amount`); a `CapitalFell` is the fallen civ and its taker;
/// a `GameOver` is the winner (`civ`) and, for a fall, the civ that took the led civ's capital (`other`).
/// A `CapitalThreatened` is the led civ, the rival (`other`), its nearest army (`unit`), that army's turns from the
/// capital (`cost`) and the people of the rival's armies as near (`amount`).
/// A `RouteCut` is the tile that blocks the route, the clan, its second market, its civ (`civ`) and whose ground it is (`other`).
/// A `FeastHeld` is the civ that gives (`civ`), the market, and the clans there (`amount`).
/// A `WarriorsStarved`'s `amount` is the people the army has left.
/// `alert` marks the events the led civ must hear of as they start (`flag_alerts`); the page and
/// the CLI read it from the JSON as they read the rest.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub turn: u32,
    pub kind: EventKind,
    pub tile: usize,
    pub clan: Option<u32>,
    pub market: Option<u32>,
    pub other: Option<u32>,
    pub civ: Option<u32>,
    pub unit: Option<u32>,
    /// A route's cost, for the scout's route events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    /// A number of people, for `PeopleLeft`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amount: Option<f64>,
    /// What brought the clan, for `ClanJoined` and `ClanLeft`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<By>,
    #[serde(default)]
    pub alert: bool,
}

impl Event {
    /// The one wording of an event, for the CLI and the page.
    pub fn text(&self, w: &World) -> String {
        let h = w.tiles[self.tile].hex();
        let at = format!("({}, {})", h.q, h.r);
        let clan = self.clan.unwrap_or(0);
        let market = self.market.unwrap_or(0);
        match self.kind {
            EventKind::ClanDivided => {
                format!("Clan {clan} divides; clan {} makes its home at {at}", self.other.unwrap_or(0))
            }
            EventKind::ClanStarving => format!("Clan {clan} is starving"),
            EventKind::ClanMerged => format!("Clan {clan} merges into clan {}", self.other.unwrap_or(0)),
            EventKind::ClanMoved => format!("Clan {clan} moves on to {at}"),
            EventKind::ClanFarming => format!("Clan {clan} takes up fields at {at}"),
            EventKind::ClanHerding => format!("Clan {clan} takes up herding at {at}"),
            EventKind::ClanSettled => format!(
                "Clan {clan} settles at {at}: a fifth or more of its days on fields for {} turns",
                self.amount.unwrap_or(0.0) as u32
            ),
            EventKind::ClanGathers => format!(
                "Clan {clan} goes back to gathering at {at}: under a tenth of its days on fields for {} turns",
                self.amount.unwrap_or(0.0) as u32
            ),
            EventKind::MarketFormed => format!("A market forms at {at}"),
            EventKind::MarketFaded => format!("Market {market} fades"),
            EventKind::TownFormed => {
                format!("A town forms at {at}: {} clans live by the festival", self.amount.unwrap_or(0.0) as u32)
            }
            EventKind::SettlementFounded => {
                let mother = self.other.map_or(String::new(), |p| format!(", daughter of clan {p},"));
                format!("Clan {clan}{mother} founds {}'s settlement at {at}", self.civ_name(w))
            }
            EventKind::SettlementTaken => {
                let by = self.other.and_then(|id| w.civs.get(&id)).map_or("A rival", |c| c.name.as_str());
                format!("{by}'s army takes {}'s settlement at {at}, with its store", self.civ_name(w))
            }
            EventKind::HearthTamed => format!("A hearth is tamed at {at}"),
            EventKind::CentreFormed => match self.clan {
                Some(c) => format!("Clan {c} becomes a centre"),
                None => format!("Market {market} becomes a centre"),
            },
            EventKind::CivFounded => {
                let name = self.civ.and_then(|id| w.civs.get(&id)).map_or("A civ", |c| c.name.as_str());
                format!("{name} is founded at {at}, on market {market}")
            }
            EventKind::CampRaised => format!("{} raises an army at {at}", self.civ_name(w)),
            EventKind::WarriorsRaised => format!("{} raises more warriors for its army", self.civ_name(w)),
            EventKind::WarriorsStarved if self.last_starved() => {
                format!("{}'s last warriors at {at} starve: army {} is gone", self.civ_name(w), self.unit.unwrap_or(0))
            }
            EventKind::WarriorsDisbanded | EventKind::WarriorsStarved => {
                let why = if self.kind == EventKind::WarriorsStarved { " from hunger" } else { "" };
                let person = match self.clan {
                    Some(c) => format!("they rejoin clan {c}"),
                    None => "they are lost".to_string(),
                };
                format!("{}'s warriors disband{why} at {at}; {person}", self.civ_name(w))
            }
            EventKind::CampResupplied => format!("{}'s army at {at} is resupplied", self.civ_name(w)),
            EventKind::CampCutOff => format!("{}'s army at {at} is cut off from its capital", self.civ_name(w)),
            EventKind::CampHungry => format!("{}'s army at {at} goes hungry", self.civ_name(w)),
            EventKind::CampForaged => format!("{}'s army forages at {at}", self.civ_name(w)),
            EventKind::CampPillaged => format!("{}'s army pillages at {at}", self.civ_name(w)),
            EventKind::ScoutRouteFound => {
                format!("{}'s scout has its route, cost {:.1}", self.civ_name(w), self.cost.unwrap_or(0.0))
            }
            EventKind::ScoutNoRoute => format!("{}'s scout: no route can exist", self.civ_name(w)),
            EventKind::ScoutTrailBuilt => format!("{}'s scout builds a trail at {at}", self.civ_name(w)),
            EventKind::ScoutPassFound => format!("{}'s scout finds a pass at {at}", self.civ_name(w)),
            EventKind::ScoutBlocked => format!("{}'s scout is blocked at {at}", self.civ_name(w)),
            EventKind::ScoutHungry => format!("{}'s scout at {at} goes hungry", self.civ_name(w)),
            EventKind::ScoutRaised => format!("{} raises a scout at {at}", self.civ_name(w)),
            EventKind::ScoutStarved => format!("{}'s scout at {at} loses a person to hunger", self.civ_name(w)),
            EventKind::ScoutKilled => {
                let by = self.other.and_then(|c| w.civs.get(&c)).map_or("a rival", |c| c.name.as_str());
                format!("{}'s scout at {at} is killed by {by}'s army", self.civ_name(w))
            }
            EventKind::ClanJoined => {
                let civ = self.civ_name(w);
                format!("Clan {clan} joins {civ}{}", self.by.map_or(String::new(), |b| format!(": {}", b.words(civ))))
            }
            EventKind::PeopleLeft => {
                format!("{:.1} people leave {}'s clans for others", self.amount.unwrap_or(0.0), self.civ_name(w))
            }
            EventKind::Deployed => {
                format!("{}'s army at {at} deploys over {} tiles", self.civ_name(w), self.other.unwrap_or(0))
            }
            EventKind::Held => {
                format!("{}'s army at {at} holds its zone of {} tiles", self.civ_name(w), self.other.unwrap_or(0))
            }
            EventKind::LineCut => {
                let by = self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str());
                format!("{}'s army's line is cut by {by}'s army", self.civ_name(w))
            }
            EventKind::ClanFreed => format!(
                "Clan {clan} is freed from {} by {}'s army at {at}",
                self.civ_name(w),
                self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str())
            ),
            EventKind::ClanLeft => {
                let to = self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str());
                let why = self.by.map_or(String::new(), |b| format!(": {}", b.words(to)));
                format!("Clan {clan} leaves {} for {to}{why}", self.civ_name(w))
            }
            EventKind::ClaimTaken => format!(
                "{}'s land at {at} is taken by {}'s army: {:.0} tile(s) lost",
                self.civ_name(w),
                self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str()),
                self.amount.unwrap_or(0.0)
            ),
            EventKind::Skirmish => format!(
                "{} and {} fight at {at}",
                self.civ_name(w),
                self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str())
            ),
            EventKind::Retreated => format!(
                "{}'s army retreats from {} before {}",
                self.civ_name(w),
                at,
                self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str())
            ),
            EventKind::ArchersRaised => format!("{} raises archers for its army at {at}", self.civ_name(w)),
            EventKind::HorsemenRaised => format!("{} raises horsemen for its army at {at}", self.civ_name(w)),
            EventKind::PackAnimals => format!("{}'s army at {at} takes pack animals", self.civ_name(w)),
            EventKind::ArmySurrendered => format!(
                "{}'s army at {at} surrenders to {}: {:.1} people join its clans",
                self.civ_name(w),
                self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str()),
                self.amount.unwrap_or(0.0)
            ),
            EventKind::CapitalFell => format!(
                "{}'s capital at {at} falls to {}: no army of {} stands on it",
                self.civ_name(w),
                self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str()),
                self.civ_name(w)
            ),
            EventKind::CapitalThreatened => self.threat_words(w, &at),
            EventKind::RouteCut => {
                let by = self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str());
                format!("Clan {clan}'s trading route is cut at {at} by {by}'s land")
            }
            EventKind::FeastHeld => crate::beer::words(self.civ_name(w), &at, self.amount.unwrap_or(0.0)),
            EventKind::GameOver => game_over(w),
            EventKind::PregameEnded => match &w.end {
                Some(e) => {
                    let n = e.centres.len();
                    let centres = format!("{n} centre{}", if n == 1 { "" } else { "s" });
                    if e.topped_up.is_empty() {
                        format!("The pre-game ends: {centres}")
                    } else {
                        format!("The pre-game ends: {centres}, {} topped up", e.topped_up.len())
                    }
                }
                None => "The pre-game ends".to_string(),
            },
        }
    }
}

/// The wording of the end of the game, read from the world's phase (`Over`), which the event is of.
fn game_over(w: &World) -> String {
    let Phase::Over(o) = w.phase else { return "The game is over".to_string() };
    let name = |id: u32| w.civs.get(&id).map_or("A civ", |c| c.name.as_str());
    match o.why {
        Why::Conquest => format!("{} won: the last capital standing", name(o.winner)),
        Why::Limit => format!("{} won: the highest Standing at the turn limit", name(o.winner)),
        Why::Fell { by } => {
            let led = w.player.map_or("A civ", name);
            format!("{led}'s capital fell to {}; {} leads", name(by), name(o.winner))
        }
    }
}

impl Event {
    /// Whether this is the starving of an army's last warriors, which leaves no army.
    pub fn last_starved(&self) -> bool {
        self.kind == EventKind::WarriorsStarved && self.amount == Some(0.0)
    }

    /// A `CapitalThreatened` in words: who, how strong, how near, and what holds the capital.
    fn threat_words(&self, w: &World, at: &str) -> String {
        let by = self.other.and_then(|id| w.civs.get(&id)).map_or("a rival", |c| c.name.as_str());
        let turns = self.cost.unwrap_or(0.0) as u32;
        format!(
            "{by} can bring {:.1} people onto {}'s capital, enough to overcome its guard: its army at {at} is {turns} turn{} off",
            self.amount.unwrap_or(0.0),
            self.civ_name(w),
            if turns == 1 { "" } else { "s" }
        )
    }

    /// The name of the event's civ; civs never go away.
    fn civ_name<'a>(&self, w: &'a World) -> &'a str {
        self.civ.and_then(|id| w.civs.get(&id)).map_or("A civ", |c| c.name.as_str())
    }

    /// The event as JSON, with its wording in `text`.
    pub fn json(&self, w: &World) -> serde_json::Value {
        let mut v = serde_json::to_value(self).unwrap();
        v["text"] = self.text(w).into();
        v
    }
}

impl Event {
    /// An event of `kind` at `tile`, with no subject. The setters name what it is about; `emit`
    /// stamps the turn.
    pub fn new(kind: EventKind, tile: usize) -> Event {
        Event {
            turn: 0,
            kind,
            tile,
            clan: None,
            market: None,
            other: None,
            civ: None,
            unit: None,
            cost: None,
            amount: None,
            by: None,
            alert: false,
        }
    }

    pub fn clan(mut self, id: impl Into<Option<u32>>) -> Event {
        self.clan = id.into();
        self
    }

    pub fn market(mut self, id: impl Into<Option<u32>>) -> Event {
        self.market = id.into();
        self
    }

    pub fn civ(mut self, id: impl Into<Option<u32>>) -> Event {
        self.civ = id.into();
        self
    }

    pub fn unit(mut self, id: impl Into<Option<u32>>) -> Event {
        self.unit = id.into();
        self
    }

    /// The daughter of a division, a zone's size, or the civ whose army cut a line.
    pub fn other(mut self, n: impl Into<Option<u32>>) -> Event {
        self.other = n.into();
        self
    }

    /// A route's cost.
    pub fn cost(mut self, c: impl Into<Option<f64>>) -> Event {
        self.cost = c.into();
        self
    }

    /// A number of people.
    pub fn amount(mut self, a: impl Into<Option<f64>>) -> Event {
        self.amount = a.into();
        self
    }
}

impl Event {
    /// What brought a clan to a civ.
    pub fn by(mut self, b: impl Into<Option<By>>) -> Event {
        self.by = b.into();
        self
    }
}

impl World {
    /// Records `e` at the current turn.
    pub fn emit(&mut self, mut e: Event) {
        e.turn = self.turn;
        self.events.push(e);
    }
}
