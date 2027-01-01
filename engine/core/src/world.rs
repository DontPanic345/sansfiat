//! The world, its turn, and the actions that change it.
//!
//! A turn runs the steps in `TURN` in order. A mechanic adds its state as a field on `World`,
//! its steps to `TURN`, and its actions to `Action`. Every change to the world goes through
//! `act`, which checks an action, applies it and logs it, so `replay(config, log)` rebuilds the
//! same world exactly: the log is the save file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::civs::{self, Civ};
use crate::claim;
use crate::clans::{self, Clan};
use crate::data::{Config, CIV, FEAST, NOTES};
use crate::events::{Event, EventKind};
use crate::land;
use crate::leaning;
use crate::map::{self, Tile};
use crate::markets::{self, Market};
use crate::orders::Order;
use crate::over::{self, Over};
use crate::pregame::{self, End};
use crate::rng;
use crate::stats;
use crate::units::{self, Unit};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub config: Config,
    pub turn: u32,
    /// The only source of randomness: `rng::rand(&mut world.rng)`.
    pub rng: u32,
    pub tiles: Vec<Tile>,
    pub clans: BTreeMap<u32, Clan>,
    /// For each tile, the clans that sowed it last turn, by id, ascending, as the last harvest left them
    /// (`fields::index_sowers`, called by `clans::harvest`, the only writer of `Clan.sown`). Derived, never
    /// saved: `fields::room` reads the field days of the clans that sowed a tile from here, not from every clan.
    #[serde(skip)]
    pub sowers: Vec<Vec<u32>>,
    /// Each clan's food traded per person this turn, as `trade` writes it (`judge_towns` reads it, no rule):
    /// derived, not saved, and a clan at no market that cleared has none.
    #[serde(skip)]
    pub traded: BTreeMap<u32, f64>,
    /// The food each clan paid in levy this turn, as `civs::levy` writes it (the views read it, no rule).
    #[serde(skip)]
    pub levied: BTreeMap<u32, f64>,
    pub markets: BTreeMap<u32, Market>,
    /// People moved between clans at festivals, over the whole run.
    pub moved: f64,
    /// People in all clans at the end of each of the last `PREGAME.level_turns` pre-game turns,
    /// oldest first: whether the pre-game's people have levelled off.
    #[serde(default)]
    pub people_seen: Vec<f64>,
    /// The next id for a clan, a market or a civ, from 1.
    pub next_id: u32,
    /// Set once, when the pre-game ends.
    pub end: Option<End>,
    /// Pregame, then Choose once founding has made the civs, then Main once the player has picked.
    pub phase: Phase,
    /// The civ the player leads; `None` before the pick and when watching.
    pub player: Option<u32>,
    pub civs: BTreeMap<u32, Civ>,
    pub units: BTreeMap<u32, Unit>,
    /// The settlements, by id (`settle.rs`).
    #[serde(default)]
    pub settlements: BTreeMap<u32, crate::settle::Settlement>,
    /// The levy each settlement's store took this turn, by settlement: derived, as `levied` is.
    #[serde(skip)]
    pub settle_levied: BTreeMap<u32, f64>,
    /// What each store gained and lost by cause, last turn and this (`ledger.rs`): derived, not saved.
    #[serde(skip)]
    pub ledger: crate::ledger::Ledger,
    /// What each camp's last turn put in its pack (`units::Came`): derived, not saved.
    #[serde(skip)]
    pub came: BTreeMap<u32, crate::units::Came>,
    /// Every action applied, in order.
    pub log: Vec<Action>,
    /// What happened, in order: derived from the turns, so not saved; a replay rebuilds it.
    #[serde(skip)]
    pub events: Vec<Event>,
    /// Every clan that has been among the centres before the end, so each is announced once.
    #[serde(skip)]
    pub centres_seen: Vec<u32>,
    /// Why each subject (a clan, market, civ or unit, by id) was acted on, oldest first: derived
    /// from the turns, so not saved; a replay rebuilds it. See `note`.
    #[serde(skip)]
    pub notes: BTreeMap<u32, Vec<Note>>,
    /// The alert candidates of the last turn, as (kind, subject): a trouble that goes on from one
    /// turn to the next is an alert once (`flag_alerts`).
    #[serde(skip)]
    pub candidates: Vec<(EventKind, u32)>,
    /// The last turn the led civ's capital was threatened, and whether it stood empty then (`threat::warn`):
    /// derived, not saved.
    #[serde(skip)]
    pub threatened: Option<(u32, bool)>,
    /// The tiles contested last turn (`units::fight`), so a fight that goes on is a `Skirmish` once.
    #[serde(default)]
    pub contested: Vec<usize>,
    /// Accepted orders and actions per civ, by kind (`Order::kind`, `setKeep`, `setGift`), since the
    /// world began: the AI's and the player's alike. Derived, so not saved; a replay rebuilds it.
    #[serde(skip)]
    pub orders: BTreeMap<u32, BTreeMap<String, u32>>,
    /// The turn of the pick (`ChooseCiv`), leading or watching; `None` before it. Derived, so not
    /// saved; a replay rebuilds it.
    #[serde(skip)]
    pub picked: Option<u32>,
    /// Every civ's Standing at the pick (index 0), then after each turn since, so index `k` is after
    /// `k` turns: derived, not saved; a replay rebuilds it (`stats::standing`, pushed by `ChooseCiv` and
    /// by the `over` step).
    #[serde(skip)]
    pub standing: Vec<BTreeMap<u32, f64>>,
}

/// A reason: a line about a subject, written where a rule acted on it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub turn: u32,
    pub text: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Pregame,
    Choose,
    Main,
    /// The game has ended (`over.rs`): the world runs on, the player's orders are refused.
    Over(Over),
}

impl Phase {
    /// Whether the world is played: in `Main`, or after the end, when the world runs on.
    pub fn playing(&self) -> bool {
        matches!(self, Phase::Main | Phase::Over(_))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Action {
    EndTurn,
    /// Lead a civ, or `None` to watch all three on the AI. Only at the pick.
    ChooseCiv {
        civ: Option<u32>,
    },
    /// An order to the civ's units, which the player leads: checked against the world and applied
    /// by `World::order`, then logged.
    Order {
        civ: u32,
        order: Order,
    },
    /// Set the food the civ keeps in its store, or `None` for the default (its camp's pack).
    SetKeep {
        food: Option<f64>,
    },
    /// Set the most food the civ gives a turn to the unaligned clans at its market.
    SetGift {
        food: f64,
    },
    /// Set the most beer each of the civ's stores gives a turn at its market.
    SetFeast {
        beer: f64,
    },
}

fn feast_range() -> String {
    format!("give between 0 and {} beer a turn", FEAST.cap)
}

pub struct Step {
    pub name: &'static str,
    pub run: fn(&mut World),
}

/// One turn, in order.
pub const TURN: &[Step] = &[
    Step { name: "regrow", run: land::regrow },
    Step { name: "move", run: clans::adjust },
    Step { name: "go", run: markets::go },
    Step { name: "harvest", run: clans::harvest },
    Step { name: "trade", run: markets::trade },
    Step { name: "eat", run: clans::eat },
    Step { name: "settle", run: crate::settle::step },
    Step { name: "people", run: markets::people },
    Step { name: "lean", run: leaning::lean },
    Step { name: "wear", run: land::wear },
    Step { name: "civs", run: civs::upkeep },
    Step { name: "ai", run: units::ai },
    Step { name: "units", run: units::step },
    Step { name: "claim", run: claim::step },
    Step { name: "win", run: leaning::army::win },
    Step { name: "hold", run: land::tend },
    Step { name: "settling", run: crate::settling::step },
    Step { name: "markets", run: markets::form_and_fade },
    Step { name: "end", run: pregame::check_end },
    Step { name: "over", run: over::step },
];

/// The save format's version. Any change that moves a world's digest bumps it with the constants
/// of `the_save_version_pins_the_rules`, so a save from before the change is refused, not replayed
/// into a different world.
pub const SAVE_VERSION: u32 = 51;

/// What a save holds: enough to replay the world. A save without `version` reads as 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Save {
    #[serde(default)]
    pub version: u32,
    pub config: Config,
    pub log: Vec<Action>,
}

impl World {
    pub fn new(config: Config) -> World {
        let mut rng = config.seed;
        let mut tiles = map::generate(config.radius, &mut rng);
        if config.goods {
            crate::sources::place(&mut tiles, config.seed);
        }
        let mut w = World {
            config,
            turn: 0,
            rng,
            tiles,
            clans: BTreeMap::new(),
            sowers: Vec::new(),
            traded: BTreeMap::new(),
            levied: BTreeMap::new(),
            markets: BTreeMap::new(),
            moved: 0.0,
            people_seen: Vec::new(),
            next_id: 1,
            end: None,
            phase: Phase::Pregame,
            player: None,
            civs: BTreeMap::new(),
            units: BTreeMap::new(),
            settlements: BTreeMap::new(),
            settle_levied: BTreeMap::new(),
            ledger: Default::default(),
            came: BTreeMap::new(),
            log: Vec::new(),
            events: Vec::new(),
            centres_seen: Vec::new(),
            notes: BTreeMap::new(),
            candidates: Vec::new(),
            threatened: None,
            contested: Vec::new(),
            orders: BTreeMap::new(),
            picked: None,
            standing: Vec::new(),
        };
        clans::seed(&mut w);
        w
    }

    /// Checks `action` against the world; `Err` says why it can't happen.
    pub fn validate(&self, action: &Action) -> Result<(), String> {
        let player_acts = matches!(
            action,
            Action::Order { .. } | Action::SetKeep { .. } | Action::SetGift { .. } | Action::SetFeast { .. }
        );
        if matches!(self.phase, Phase::Over(_)) && player_acts {
            return Err("the game is over".to_string());
        }
        match action {
            Action::EndTurn if self.phase == Phase::Choose => Err("choose a civ to lead, or watch".to_string()),
            Action::EndTurn => Ok(()),
            Action::ChooseCiv { .. } if self.phase != Phase::Choose => Err("there is no civ to choose now".to_string()),
            Action::ChooseCiv { civ: Some(id) } if !self.civs.contains_key(id) => Err(format!("{id} is not a civ")),
            Action::ChooseCiv { .. } => Ok(()),
            Action::Order { civ, order } => {
                if units::leader(self)? != *civ {
                    return Err("that civ is not yours".to_string());
                }
                self.check_order(*civ, order)
            }
            Action::SetKeep { food: Some(f) } if !f.is_finite() || *f < 0.0 => {
                Err("keep a number of food, 0 or more".to_string())
            }
            Action::SetKeep { .. } => units::leader(self).map(|_| ()),
            Action::SetGift { food } if !food.is_finite() || *food < 0.0 || *food > CIV.store_cap => {
                Err(format!("give between 0 and {} food a turn", CIV.store_cap))
            }
            Action::SetGift { .. } => units::leader(self).map(|_| ()),
            Action::SetFeast { .. } if !self.config.beer => Err("this game has no beer".to_string()),
            Action::SetFeast { beer } if !(0.0..=FEAST.cap).contains(beer) => Err(feast_range()),
            Action::SetFeast { .. } => units::leader(self).map(|_| ()),
        }
    }

    /// Validates, applies and logs `action`. On `Err` the world is unchanged.
    pub fn act(&mut self, action: Action) -> Result<(), String> {
        self.validate(&action)?;
        match &action {
            Action::EndTurn => self.end_turn(),
            Action::ChooseCiv { civ } => {
                self.player = *civ;
                self.phase = Phase::Main;
                self.picked = Some(self.turn);
                self.standing.push(stats::standing(self));
            }
            Action::Order { civ, order } => {
                self.order(*civ, order.clone()).expect("validated: the order checks");
            }
            Action::SetKeep { food } => {
                let civ = self.player.expect("validated: the player leads a civ");
                self.count(civ, "setKeep");
                let text = match food {
                    Some(f) => format!("the player set it to keep {f:.1} food in its store"),
                    None => "the player set it to keep its camp's full pack".to_string(),
                };
                self.civs.get_mut(&civ).unwrap().keep = *food;
                self.note(civ, text);
            }
            Action::SetGift { food } => {
                let civ = self.player.expect("validated: the player leads a civ");
                self.set_gift(civ, *food).expect("validated: the gift is in range");
            }
            Action::SetFeast { beer } => {
                let civ = self.player.expect("validated: the player leads a civ");
                self.set_feast(civ, *beer).expect("validated: the beer is in range");
            }
        }
        self.log.push(action);
        Ok(())
    }

    /// Sets the most food `civ` gives a turn at its festival, between 0 and the store's cap: the
    /// player's `SetGift` and the planner's gift alike. Nothing is logged here.
    pub fn set_gift(&mut self, civ: u32, food: f64) -> Result<(), String> {
        if !food.is_finite() || !(0.0..=CIV.store_cap).contains(&food) {
            return Err(format!("give between 0 and {} food a turn", CIV.store_cap));
        }
        let c = self.civs.get_mut(&civ).filter(|c| !c.is_out()).ok_or("that civ can't give")?;
        c.gift = food;
        self.count(civ, "setGift");
        self.note(civ, format!("set its gift to {food:.1} food a turn"));
        Ok(())
    }

    /// Sets the most beer each of `civ`'s stores gives a turn at its market, between 0 and `FEAST.cap`:
    /// `SetFeast`'s. Nothing is logged here.
    pub fn set_feast(&mut self, civ: u32, beer: f64) -> Result<(), String> {
        if !(0.0..=FEAST.cap).contains(&beer) {
            return Err(feast_range());
        }
        let c = self.civs.get_mut(&civ).filter(|c| !c.is_out()).ok_or("that civ can't give")?;
        c.beer = beer;
        self.count(civ, "setFeast");
        self.note(civ, format!("set its feast to {beer:.1} beer a turn"));
        Ok(())
    }

    /// Counts one accepted order or action of `kind` for `civ` (`orders`).
    pub fn count(&mut self, civ: u32, kind: &str) {
        *self.orders.entry(civ).or_default().entry(kind.to_string()).or_insert(0) += 1;
    }

    /// A tile as the notes name it: its hex, `(q, r)`.
    pub fn at(&self, tile: usize) -> String {
        let h = self.tiles[tile].hex();
        format!("({}, {})", h.q, h.r)
    }

    /// Records why a rule acted on subject `id` (a clan, market, civ or unit) this turn. A text the
    /// subject noted last turn or this turn only moves that note on to now (and so to the newest
    /// place); past `NOTES.kept` the oldest goes. Writes nothing a digest reads.
    pub fn note(&mut self, id: u32, text: String) {
        let turn = self.turn;
        let list = self.notes.entry(id).or_default();
        if let Some(i) = list.iter().rposition(|n| n.text == text && n.turn + 1 >= turn) {
            let mut n = list.remove(i);
            n.turn = turn;
            list.push(n);
            return;
        }
        list.push(Note { turn, text });
        if list.len() > NOTES.kept {
            list.remove(0);
        }
    }

    fn end_turn(&mut self) {
        let from = self.events.len();
        for step in TURN {
            (step.run)(self);
        }
        self.sweep_notes();
        crate::threat::warn(self);
        self.flag_alerts(from);
        crate::ledger::close(self);
        self.turn += 1;
    }

    /// Drops the notes of subjects that are gone (a clan merged or died, a market faded, a camp or
    /// scout disbanded).
    fn sweep_notes(&mut self) {
        let (clans, markets, civs, units) = (&self.clans, &self.markets, &self.civs, &self.units);
        let settlements = &self.settlements;
        self.notes.retain(|id, _| {
            clans.contains_key(id)
                || markets.contains_key(id)
                || civs.contains_key(id)
                || units.contains_key(id)
                || settlements.contains_key(id)
        });
    }

    /// Whether `e` would be an alert as it starts (the table of `alert_key`).
    pub fn alerts_on(&self, e: &Event) -> bool {
        self.alert_key(e).is_some()
    }

    /// The alert key of an event this turn: its kind and subject, when it is trouble the led civ must
    /// hear of: its own losses, hunger, cut lines, fights and a threat to its capital, and a clan on its land that a rival wins.
    /// What the led civ gains, and what rivals do to each other, is no alert. `None` when watching.
    fn alert_key(&self, e: &Event) -> Option<(EventKind, u32)> {
        let me = self.player?;
        let mine = match e.kind {
            EventKind::CampHungry
            | EventKind::WarriorsStarved
            | EventKind::CampCutOff
            | EventKind::LineCut
            | EventKind::RouteCut
            | EventKind::ScoutHungry
            | EventKind::ScoutStarved
            | EventKind::ClanFreed
            | EventKind::Retreated
            | EventKind::ScoutKilled
            | EventKind::ClanLeft
            | EventKind::ClaimTaken
            | EventKind::SettlementTaken
            | EventKind::ArmySurrendered
            | EventKind::CapitalThreatened
            | EventKind::CapitalFell => e.civ == Some(me),
            EventKind::Skirmish => e.civ == Some(me) || e.other == Some(me),
            EventKind::ClanJoined => e.civ.is_some_and(|c| c != me) && self.on_my_land(me, e),
            _ => false,
        };
        if !mine {
            return None;
        }
        Some((e.kind, e.unit.or(e.clan).or(e.civ)?))
    }

    /// Whether `e`'s tile is `me`'s land, or was until a rival's army took it this turn: the army that
    /// wins a clan from my land takes the tile it stands on in the same turn.
    fn on_my_land(&self, me: u32, e: &Event) -> bool {
        claim::tile_civ(self, e.tile) == Some(me)
            || self
                .events
                .iter()
                .rev()
                .take_while(|x| x.turn == e.turn)
                .any(|x| x.kind == EventKind::ClaimTaken && x.civ == Some(me) && x.tile == e.tile)
    }

    /// Marks the alerts among the events from index `from`: a candidate (`alert_key`) is an alert
    /// unless the same kind about the same subject was a candidate last turn, so a trouble that
    /// starts is one alert and not one a turn. A starving army's last warriors are an alert whatever
    /// came before. Keeps this turn's candidates for the next.
    fn flag_alerts(&mut self, from: usize) {
        let before = std::mem::take(&mut self.candidates);
        let mut now = Vec::new();
        for i in from..self.events.len() {
            let Some(key) = self.alert_key(&self.events[i]) else { continue };
            self.events[i].alert =
                !before.contains(&key) || self.events[i].last_starved() || key.0 == EventKind::CapitalThreatened;
            now.push(key);
        }
        self.candidates = now;
    }

    /// Takes `draws` rolls of the world's rng: the sweep's null perturbation, taken after the pick so
    /// a run differs from its base by these draws alone. A save does not replay them.
    pub fn roll(&mut self, draws: u32) {
        for _ in 0..draws {
            rng::rand(&mut self.rng);
        }
    }

    /// Ends `turns` turns. At the pick it first watches (`ChooseCiv { civ: None }`, logged), so a
    /// run goes on through the main game with every civ on the AI.
    pub fn run(&mut self, turns: u32) {
        for _ in 0..turns {
            if self.phase == Phase::Choose {
                self.act(Action::ChooseCiv { civ: None }).expect("watching is always allowed at the pick");
            }
            self.act(Action::EndTurn).expect("ending a turn is always allowed");
        }
    }

    pub fn save(&self) -> Save {
        Save { version: SAVE_VERSION, config: self.config, log: self.log.clone() }
    }

    /// Rebuilds the world a save describes; `Err` names why it can't (another version, or the first
    /// action that no longer applies).
    pub fn replay(save: &Save) -> Result<World, String> {
        World::replay_to(save, None)
    }

    /// As `replay`, stopped at the end of turn `upto` (with that turn's orders given, before the
    /// turn ends); `None`, or a turn the save never ends, replays it all.
    pub fn replay_to(save: &Save, upto: Option<u32>) -> Result<World, String> {
        if save.version != SAVE_VERSION {
            return Err(if save.version == 0 {
                format!("this save is from an older build (no version); this build reads version {SAVE_VERSION}")
            } else {
                format!("this save is version {}; this build reads version {SAVE_VERSION}", save.version)
            });
        }
        let mut w = World::new(save.config);
        for (i, a) in save.log.iter().enumerate() {
            if matches!(a, Action::EndTurn) && upto.is_some_and(|t| w.turn >= t) {
                break;
            }
            w.act(a.clone()).map_err(|e| format!("action {i} ({a:?}): {e}"))?;
        }
        Ok(w)
    }
}
