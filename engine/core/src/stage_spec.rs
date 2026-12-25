//! The data form of a stage: one JSON object builds the same stage in the CLI, the tests and the
//! page. `Stage::from_spec` builds it; `stage_test` runs a test written in it.

use serde::{Deserialize, Deserializer, Serialize};

use crate::data::{Fighter, ANIMALS, BEER, GOODS, N, OBSIDIAN, SALT};
use crate::lots::Lots;
use crate::stage::Stage;
use crate::units;

/// A tile by its mark or its index.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TileRef {
    Mark { mark: char },
    Tile { tile: usize },
}

/// A clan living on `home`, claiming `tiles` (its home too, where no earlier clan claims it).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ClanSpec {
    pub home: TileRef,
    pub tiles: Vec<TileRef>,
    pub people: f64,
    /// The civ (by its place in `civs`) the clan belongs to, or none.
    #[serde(default)]
    pub civ: Option<usize>,
    /// The civ (by its place in `civs`) whose capital market the clan trades at, or none.
    #[serde(default)]
    pub market: Option<usize>,
    /// The share of the clan's days to fields (`Clan.fields`) when the stage is built; the notch moves it after.
    #[serde(default)]
    pub fields: f64,
    /// Whether it is settled (`Clan.settled`) when the stage is built.
    #[serde(default)]
    pub settled: bool,
    /// The share of the clan's days its herd takes (`Clan.herds`) when the stage is built; above 0 it has
    /// a herd at its start (`herds::start`). The notch moves the share after.
    #[serde(default)]
    pub herds: f64,
    /// The beer in its store when the stage is built.
    #[serde(default)]
    pub beer: f64,
    /// The salt in its store when the stage is built, dug at its home.
    #[serde(default)]
    pub salt: f64,
    /// A trading route it has walked before the stage begins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub route: Option<RouteSpec>,
}

/// A route from the clan's festival (`market`) to the market on `to`, which has brought `rate` food a day over
/// enough trips to be read: the clan gives it `share` of its days (`trading::start`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RouteSpec {
    pub to: TileRef,
    pub share: f64,
    pub rate: f64,
}

/// A signpost of civ `civ` (by its place in `civs`) on `at`, posted without the order's checks.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SignpostSpec {
    pub civ: usize,
    pub at: TileRef,
}

/// A settlement of civ `civ` (by its place in `civs`) on `at`, founded when the stage is built by a clan of
/// `people` of the civ that lives there and trades at its market, as a clan at a signpost founds one. Its
/// store holds `food` grain.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettlementSpec {
    pub civ: usize,
    pub at: TileRef,
    pub people: f64,
    pub food: f64,
}

/// A tile's tame count set to `tame` (`Tile.tame`, the tending that makes its grain domestic): a field tile
/// yields once its grain is tame.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TameSpec {
    pub at: TileRef,
    pub tame: u32,
}

/// A river tile, flowing to the tile `flow` beside it, as the map draws its rivers (`Tile.river` of 1, `Tile.flow`).
/// A river glyph (`r`) is plains with no flow, so the rivers layer draws nothing for it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RiverSpec {
    pub at: TileRef,
    pub flow: TileRef,
}

/// A good's source on `at`, set as `sources::place` sets `Tile.source`. `good` is the good's name (`salt`,
/// `obsidian`) or its index in `GOOD`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SourceSpec {
    pub at: TileRef,
    pub good: GoodRef,
}

/// A good by its name or its index.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum GoodRef {
    Name(String),
    Index(usize),
}

/// A retro pick: a size from `RETRO` and a seed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetroSpec {
    pub size: String,
    pub seed: u32,
}

/// A hidden cost on one tile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HiddenSpec {
    pub at: TileRef,
    pub trail_cost: Option<f64>,
    pub span: Option<u8>,
}

/// One good's food on one tile.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FoodSpec {
    pub at: TileRef,
    pub good: usize,
    pub amount: f64,
}

/// An army put on a civ's camp's tile, with `people` warriors and `pack` grain in its pack (none is a
/// full pack).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ArmySpec {
    pub civ: usize,
    pub at: TileRef,
    pub people: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack: Option<f64>,
    /// Its pack animals (`Actor.beasts`).
    #[serde(default)]
    pub beasts: f64,
    /// Whether it takes them from its store, as `Order::Pack` sets it.
    #[serde(default)]
    pub packs: bool,
    /// What its people are (warriors by default). Horsemen are an army of their own beside the civ's
    /// walkers (`Stage::army_of`), and take no mount from a clan.
    #[serde(default)]
    pub fighter: Fighter,
}

/// A worn trail on `at` when the stage is built: its traffic set to `walks` people-walks, and a trail
/// on it. It ages as any trail does.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrailSpec {
    pub at: TileRef,
    pub walks: f64,
}

/// A scout moved onto `at`, the civ's own (`civ` is an index into `civs`): its pack holds `pack`
/// grain, and `dest` is the tile it walks toward with no route (as a rival's scout is set).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScoutSpec {
    pub civ: usize,
    pub at: TileRef,
    pub pack: f64,
    #[serde(default)]
    pub dest: Option<TileRef>,
}

/// A civ's store set to `food` grain and `animals` when the stage is built (its other goods are dropped), with `salt` and
/// `obsidian` (each dug at the stage's first source of it, so its lots have a source) and `beer`. With `every_turn`, the
/// stage's hand keeps it at `food` and `beer` before every turn: the runner reads that, not `from_spec`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreSpec {
    pub civ: usize,
    pub food: f64,
    #[serde(default)]
    pub every_turn: bool,
    #[serde(default)]
    pub salt: f64,
    #[serde(default)]
    pub obsidian: f64,
    #[serde(default)]
    pub animals: f64,
    #[serde(default)]
    pub beer: f64,
}

/// A stage's data form: one JSON object builds the same stage in the CLI, the tests and the page.
/// Exactly one of `map` (the map's text) or `retro` is given. `map` and `marks` are text, or an
/// array of rows joined with newlines; `marks` is a grid (see `Stage::marks`). `civs` are the
/// tiles their civs found on, `people` each one's clan; `lead` is the index of the civ led. Every
/// `civ` in the spec (in `armies`, `scouts`, `stores`, a clan, a signpost) is an index into `civs`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StageSpec {
    #[serde(default, deserialize_with = "text_or_rows")]
    pub map: Option<String>,
    #[serde(default)]
    pub retro: Option<RetroSpec>,
    #[serde(default, deserialize_with = "text_or_rows")]
    pub marks: Option<String>,
    #[serde(default)]
    pub hidden: Vec<HiddenSpec>,
    #[serde(default)]
    pub food: Vec<FoodSpec>,
    /// Goods' sources, placed after the food.
    #[serde(default)]
    pub sources: Vec<SourceSpec>,
    /// Tiles' tame counts, set after the sources.
    #[serde(default)]
    pub tame: Vec<TameSpec>,
    /// River tiles and where they flow, set after the tame counts.
    #[serde(default)]
    pub rivers: Vec<RiverSpec>,
    #[serde(default)]
    pub civs: Vec<TileRef>,
    /// Markets of no civ, opened before the civs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub markets: Vec<TileRef>,
    #[serde(default)]
    pub people: Option<f64>,
    #[serde(default)]
    pub lead: Option<usize>,
    #[serde(default)]
    pub armies: Vec<ArmySpec>,
    /// Clans living on a home, placed after the civs: a home may be shared (`towns`).
    #[serde(default)]
    pub clans: Vec<ClanSpec>,
    /// Signposts, posted after the clans.
    #[serde(default)]
    pub signposts: Vec<SignpostSpec>,
    /// Settlements founded after the signposts, each with its clan and its store.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub settlements: Vec<SettlementSpec>,
    /// The turn limit after the pick, which replaces the size's (`Config.limit`); `None` is the size's.
    #[serde(default)]
    pub limit: Option<u32>,
    /// Scouts moved onto their tiles, after the armies.
    #[serde(default)]
    pub scouts: Vec<ScoutSpec>,
    /// Stores set to their food, after the scouts.
    #[serde(default)]
    pub stores: Vec<StoreSpec>,
    /// Worn trails, set after the rivers.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub trails: Vec<TrailSpec>,
}

/// Reads a map's or a grid's text: a string as it is, or an array of rows joined with newlines.
fn text_or_rows<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Text {
        One(String),
        Rows(Vec<String>),
    }
    Ok(Option::<Text>::deserialize(d)?.map(|t| match t {
        Text::One(s) => s,
        Text::Rows(rows) => rows.join("\n"),
    }))
}

impl Stage {
    /// The stage `spec` describes: its map or retro pick, then its layers, its civs, its lead and
    /// its armies, in that order.
    pub fn from_spec(spec: &StageSpec) -> Result<Stage, String> {
        let mut stage = match (&spec.map, &spec.retro) {
            (Some(text), None) => Stage::parse(text)?,
            (None, Some(r)) => Stage::retro(&r.size, r.seed)?,
            _ => return Err("a stage needs one of map or retro".to_string()),
        };
        stage.world.config.limit = spec.limit;
        if let Some(text) = &spec.marks {
            stage.marks(text)?;
        }
        for h in &spec.hidden {
            let t = stage.tile(&h.at)?;
            stage.hidden_at(t, h.trail_cost, h.span);
        }
        for f in &spec.food {
            let t = stage.tile(&f.at)?;
            if f.good >= N {
                return Err(format!("good {} is not one of {N}", f.good));
            }
            stage.food(t, f.good, f.amount);
        }
        for s in &spec.sources {
            let t = stage.tile(&s.at)?;
            let good = match &s.good {
                GoodRef::Name(name) => {
                    GOODS.iter().position(|g| g == name).ok_or(format!("sources: there is no good {name}"))?
                }
                GoodRef::Index(k) if *k < N => *k,
                GoodRef::Index(k) => return Err(format!("sources: good {k} is not one of {N}")),
            };
            stage.world.tiles[t].source = Some(good);
        }
        for t in &spec.tame {
            let i = stage.tile(&t.at)?;
            stage.world.tiles[i].tame = t.tame;
        }
        for r in &spec.rivers {
            let i = stage.tile(&r.at)?;
            let j = stage.tile(&r.flow)?;
            stage.world.tiles[i].river = 1;
            stage.world.tiles[i].flow = Some(j);
        }
        for tr in &spec.trails {
            let i = stage.tile(&tr.at)?;
            stage.world.tiles[i].traffic = tr.walks;
            stage.world.tiles[i].trail = true;
        }
        for m in &spec.markets {
            let t = stage.tile(m)?;
            crate::stage::open_market(&mut stage.world, t);
        }
        let mut ids = Vec::new();
        if !spec.civs.is_empty() {
            let people = spec.people.ok_or("civs need people")?;
            let tiles = spec.civs.iter().map(|r| stage.tile(r)).collect::<Result<Vec<_>, _>>()?;
            ids = stage.civs(&tiles, people);
        }
        if let Some(k) = spec.lead {
            let civ = *ids.get(k).ok_or(format!("lead: there is no civ {k}"))?;
            stage.lead(civ)?;
        }
        for k in &spec.clans {
            let home = stage.tile(&k.home)?;
            let tiles = k.tiles.iter().map(|r| stage.tile(r)).collect::<Result<Vec<_>, _>>()?;
            let id = stage.living_clan(home, &tiles, k.people);
            stage.world.clans.get_mut(&id).unwrap().fields = k.fields;
            stage.world.clans.get_mut(&id).unwrap().store[BEER] = k.beer;
            stage.world.clans.get_mut(&id).unwrap().settled = k.settled;
            if k.herds > 0.0 {
                stage.world.clans.get_mut(&id).unwrap().herds = k.herds;
                crate::herds::start(&mut stage.world, id);
            }
            if let Some(n) = k.civ {
                let civ = *ids.get(n).ok_or(format!("clans: there is no civ {n}"))?;
                stage.world.clans.get_mut(&id).unwrap().civ = Some(civ);
            }
            if let Some(n) = k.market {
                let civ = *ids.get(n).ok_or(format!("clans: there is no civ {n}"))?;
                let market = stage.world.civs[&civ].market;
                stage.world.clans.get_mut(&id).unwrap().market = Some(market);
            }
            if k.salt > 0.0 {
                let c = stage.world.clans.get_mut(&id).unwrap();
                c.store[SALT] = k.salt;
                c.actor.lots.mix(SALT, 0.0, k.salt, &Lots::dug(SALT, home));
            }
            if let Some(r) = &k.route {
                let to = stage.tile(&r.to)?;
                let market = stage.world.markets.values().find(|m| m.tile == to).map(|m| m.id);
                let market = market.ok_or("route: no market on its tile")?;
                crate::trading::start(&mut stage.world, id, market, r.share, r.rate)?;
            }
        }
        for p in &spec.signposts {
            let civ = *ids.get(p.civ).ok_or(format!("signposts: there is no civ {}", p.civ))?;
            let tile = stage.tile(&p.at)?;
            crate::settle::post(&mut stage.world, civ, tile);
        }
        for p in &spec.settlements {
            let civ = *ids.get(p.civ).ok_or(format!("settlements: there is no civ {}", p.civ))?;
            let tile = stage.tile(&p.at)?;
            let clan = stage.living_clan(tile, &[tile], p.people);
            stage.world.clans.get_mut(&clan).unwrap().civ = Some(civ);
            let id = crate::settle::found(&mut stage.world, civ, tile, clan);
            stage.world.settlements.get_mut(&id).unwrap().store[1] = p.food;
        }
        for a in &spec.armies {
            let civ = *ids.get(a.civ).ok_or(format!("armies: there is no civ {}", a.civ))?;
            let tile = stage.tile(&a.at)?;
            let id = stage.army_of(civ, tile, a.people, a.fighter);
            let u = stage.world.units.get_mut(&id).expect("the army");
            u.actor.beasts = a.beasts;
            u.camp_mut().expect("an army").packs = a.packs;
            if let Some(pack) = a.pack {
                let u = stage.world.units.get_mut(&id).expect("the army");
                u.actor.store = [0.0; N];
                u.actor.store[1] = pack;
            }
        }
        for sc in &spec.scouts {
            let civ = *ids.get(sc.civ).ok_or(format!("scouts: there is no civ {}", sc.civ))?;
            let tile = stage.tile(&sc.at)?;
            let dest = sc.dest.as_ref().map(|d| stage.tile(d)).transpose()?;
            let id = units::scout(&stage.world, civ).ok_or(format!("scouts: civ {} has no scout", sc.civ))?.id;
            let u = stage.world.units.get_mut(&id).expect("the scout");
            u.actor.home = tile;
            u.actor.territory = vec![tile];
            u.actor.store = [0.0; N];
            u.actor.store[1] = sc.pack;
            if let Some(d) = dest {
                u.scout_mut().expect("a scout").dest = Some(d);
            }
        }
        for st in &spec.stores {
            let civ = *ids.get(st.civ).ok_or(format!("stores: there is no civ {}", st.civ))?;
            let c = stage.world.civs.get_mut(&civ).expect("the civ");
            c.actor.store = [0.0; N];
            c.actor.store[1] = st.food;
            c.actor.store[ANIMALS] = st.animals;
            c.actor.store[BEER] = st.beer;
            c.actor.lots = Lots::default();
            for (g, amount) in [(SALT, st.salt), (OBSIDIAN, st.obsidian)] {
                let source = stage.world.tiles.iter().position(|t| t.source == Some(g));
                if let (true, Some(source)) = (amount > 0.0, source) {
                    c.actor.store[g] = amount;
                    c.actor.lots.mix(g, 0.0, amount, &Lots::dug(g, source));
                }
            }
        }
        // What the setup raised and set is the stage's start, not its first turn's doing.
        stage.world.ledger = Default::default();
        Ok(stage)
    }
}
