//! The generator: a small seeded random source, the worlds it plays on (real maps from their config, and
//! staged ones where rivals stand close enough to fight, fall and trade), and the actions it draws.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};

use engine::data::*;
use engine::exchange::Stall;
use engine::hex::Hex;
use engine::land::{neighbours, steps};
use engine::map::index;
use engine::stage::{found_civs, open_market, Stage, RETRO};
use engine::units::{self, UnitKind};
use engine::{Action, Config, Order, Phase, World};

/// A legal gift whose decimal text reads back one bit off without `float_roundtrip`.
pub const GIFT: f64 = 29.609109433276842;

/// SplitMix64.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit() < p
    }
    pub fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.below(of.len())]
    }
}

/// A played world, and what was tried on it since the pick. A panic anywhere while it lives, the engine's or an
/// assertion's, prints how to get there.
pub struct Play {
    pub name: String,
    pub w: World,
    pub rng: Rng,
    /// Every action tried since the pick, refused ones too; the last may be the one that panicked.
    pub tried: Vec<Action>,
    pub picked_at: u32,
    /// The world just before the civs were founded: a turn before the pick on a real map.
    pub before: World,
    /// The world founding made.
    pub founded: World,
}

impl Drop for Play {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!(
                "case: {}\npick at turn {}, now turn {}\nactions tried since the pick, the last one last:",
                self.name, self.picked_at, self.w.turn
            );
            for a in &self.tried {
                eprintln!("  {a:?}");
            }
        }
    }
}

impl Play {
    fn new(name: String, w: World, rng: Rng, before: World, founded: World) -> Play {
        Play { name, picked_at: w.turn, w, rng, tried: Vec::new(), before, founded }
    }

    pub fn act(&mut self, a: &Action) -> Result<(), String> {
        self.tried.push(a.clone());
        self.w.act(a.clone())
    }

    /// Leads the first civ.
    pub fn lead(&mut self) {
        let civ = self.w.civs.keys().next().copied();
        self.act(&Action::ChooseCiv { civ }).expect("the first civ can be led");
    }
}

/// `PROPERTY_CASES`: how many cases to draw for each retro map; unset is the default run.
pub fn wide() -> Option<usize> {
    std::env::var("PROPERTY_CASES").ok().map(|n| n.parse().expect("PROPERTY_CASES is a number"))
}

/// The real maps to play: one of each size, or `PROPERTY_CASES` on each retro map (`PROPERTY_MAP`, such as
/// `small-2`, keeps one of them).
fn maps() -> Vec<(&'static str, u32, u64)> {
    let Some(n) = wide() else { return vec![("small", 2, 1), ("medium", 17, 2), ("large", 23, 3)] };
    let only = std::env::var("PROPERTY_MAP").ok();
    let all = RETRO.iter().flat_map(|(size, seeds)| seeds.iter().map(move |&s| (*size, s)));
    all.filter(|(size, s)| only.as_ref().is_none_or(|o| *o == format!("{size}-{s}")))
        .flat_map(|(size, s)| (0..n as u64).map(move |k| (size, s, 1000 + k)))
        .collect()
}

/// A map's world at its pick, and the turn before.
type Pick = (World, World);
type Cell = Arc<OnceLock<Pick>>;

/// The pick of a map, played there from its config by `act` once a process. The pre-game ends by
/// `PREGAME.max_turns`, so the walk is bounded.
fn pick(size: &str, seed: u32) -> Pick {
    static CACHE: Mutex<BTreeMap<(i32, u32), Cell>> = Mutex::new(BTreeMap::new());
    let radius = size_radius(size).expect("a size");
    let cell = CACHE.lock().unwrap_or_else(|e| e.into_inner()).entry((radius, seed)).or_default().clone();
    cell.get_or_init(|| {
        let config = Config { seed, radius, limit: Some(TURNS), ..Config::default() };
        let w = World::new(config);
        let mut play = Play::new(format!("{size} {seed}, the pre-game"), w.clone(), Rng(0), w.clone(), w);
        while play.w.phase == Phase::Pregame {
            assert!(play.w.turn <= PREGAME.max_turns, "the pre-game ends");
            // A clone a turn is what lets the founding turn be watched without playing there twice.
            play.before = play.w.clone();
            play.w.act(Action::EndTurn).unwrap();
        }
        (play.before.clone(), play.w.clone())
    })
    .clone()
}

/// The turn limit of a generated game: short, so each reaches its end.
pub const TURNS: u32 = 6;

/// The real maps, at the pick.
pub fn real() -> impl Iterator<Item = Play> {
    maps().into_iter().map(|(size, seed, case)| {
        let (before, w) = pick(size, seed);
        Play::new(format!("{size} {seed}, orders seed {case}"), w.clone(), Rng(case), before, w)
    })
}

/// `n` staged games (or `PROPERTY_CASES` when that is more), each at its pick.
pub fn staged(n: usize) -> impl Iterator<Item = Play> {
    (0..n.max(wide().unwrap_or(0)) as u64).map(|case| {
        let mut rng = Rng(0x5EED + case);
        let (before, founded, w) = stage(&mut rng);
        Play::new(format!("staged, seed {case}, radius {}", w.config.radius), w, rng, before, founded)
    })
}

/// A staged world at its pick: two or three civs a few steps apart on broken ground, clans about them, stocked
/// stores, and an army for most civs, some of them face to face, some with a stall at a festival. Returns the world
/// before its founding, as founding left it, and at the pick.
fn stage(rng: &mut Rng) -> (World, World, World) {
    let radius = 7 + rng.below(3) as i32;
    let mut s = Stage::flat(radius);
    let land: Vec<usize> = (0..s.world().tiles.len()).filter(|&i| s.world().tiles[i].terrain != SEA).collect();
    let mut seats: Vec<usize> = Vec::new();
    for _ in 0..200 {
        let t = rng.pick(&land);
        if seats.len() < 2 + rng.below(2) && seats.iter().all(|&c| steps(s.world(), c, t) >= 4) {
            seats.push(t);
        }
    }
    for &i in &land {
        let terrain = if seats.contains(&i) {
            PLAINS
        } else {
            rng.pick(&[PLAINS, PLAINS, PLAINS, COAST, FOREST, FOREST, HILLS, MARSH, MOUNTAIN])
        };
        let hidden = rng.chance(0.5).then_some(DAY);
        s.paint(i, terrain, hidden, Some(1));
        for g in 0..FOOD_N {
            if rng.chance(0.4) {
                s.food(i, g, 6.0 * rng.unit());
            }
        }
        let t = &mut s.world_mut().tiles[i];
        t.fertility = rng.unit();
        if rng.chance(0.2) {
            (t.river, t.wild_grain, t.tame) = (MAP.big_river, 2.0, TENDING.tame_turns);
        }
        if rng.chance(0.1) {
            t.source = Some(rng.pick(&[SALT, OBSIDIAN]));
        }
    }
    let markets: Vec<u32> = seats.iter().map(|&t| open_market(s.world_mut(), t)).collect();
    for &t in &seats {
        s.clan(t, 5.0 + 6.0 * rng.unit());
    }
    for _ in 0..4 + rng.below(8) {
        let t = rng.pick(&land);
        let w = s.world();
        if w.tiles[t].claim.is_none() && w.tiles[t].terrain != MOUNTAIN {
            let id = s.clan(t, 1.2 + 7.0 * rng.unit());
            let k = s.world_mut().clans.get_mut(&id).unwrap();
            k.store = std::array::from_fn(|g| if rng.chance(0.4) { 4.0 * rng.unit() } else { g as f64 * 0.1 });
            k.hungry = rng.below(4) as u32;
        }
    }
    let w = s.world_mut();
    w.config.limit = Some(TURNS);
    w.config.fight = rng.chance(0.9);
    w.config.exchange = rng.chance(0.85);
    w.config.gifts = rng.chance(0.9);
    w.config.towns = rng.chance(0.7);
    let before = w.clone();
    found_civs(w, &markets);
    let founded = w.clone();

    // Past the founding the stage sets out what a long game would have: stores, armies, a stall.
    let civs: Vec<(u32, usize)> = w.civs.values().map(|c| (c.id, c.capital)).collect();
    for &(id, _) in &civs {
        let c = w.civs.get_mut(&id).unwrap();
        // Some hold more than their cap, as a store may between a levy and its upkeep.
        c.store[GRAIN] = 1.2 * CIV.store_cap * rng.unit();
        c.store[GAME] = 10.0 * rng.unit();
        c.store[SALT] = rng.pick(&[0.0, 0.0035, 0.4, 9.0]);
        c.store[OBSIDIAN] = 3.0 * rng.unit();
    }
    let front = rng.pick(&land);
    for (k, &(id, capital)) in civs.iter().enumerate() {
        if rng.chance(0.15) {
            continue;
        }
        let next = civs[(k + 1) % civs.len()].1;
        let near: Vec<usize> = neighbours(s.world(), capital).filter(|t| land.contains(t)).collect();
        let at = rng.pick(&[capital, front, front, next, near[0]]);
        if s.world().tiles[at].terrain == MOUNTAIN {
            continue;
        }
        let unit = s.army(id, at, (1 + rng.below(6)) as f64);
        let market = rng.pick(&markets);
        let u = s.world_mut().units.get_mut(&unit).unwrap();
        // Half the packs are near empty, so armies go hungry, are cut off and buy.
        let part = rng.pick(&[1.0, 0.3, 0.0, 0.0]);
        u.actor.store = u.actor.store.map(|v| v * part);
        u.actor.store[SALT] = rng.pick(&[0.0, 0.0, 1.5, 4.0]);
        u.hungry = rng.below(3) as u32;
        if rng.chance(0.3) {
            u.stall = Some(Stall { market, food: std::array::from_fn(|g| if g < FOOD_N { rng.unit() } else { 0.0 }) });
        }
    }
    (before, founded, s.into_world())
}

/// An amount of food, many of them no amount at all.
fn amount(rng: &mut Rng) -> f64 {
    let fraction = CIV.store_cap * rng.unit();
    rng.pick(&[
        fraction,
        fraction,
        fraction,
        GIFT,
        0.0,
        CIV.store_cap,
        CIV.store_cap + 0.001,
        -0.5,
        -1e-300,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ])
}

/// A tile: usually `near` one, sometimes any tile, one off the map or one no map has.
fn tile(w: &World, rng: &mut Rng, near: usize) -> usize {
    let n = w.tiles.len();
    let around: Vec<usize> = w.tiles[near]
        .hex()
        .within(4)
        .into_iter()
        .filter_map(|h: Hex| index(w.config.radius, h))
        .filter(|&t| TERRAIN[w.tiles[t].terrain].land)
        .collect();
    match rng.below(10) {
        0 => rng.below(n),
        1 => rng.pick(&[n, n + 7, usize::MAX]),
        2 => near,
        _ if around.is_empty() => near,
        _ => rng.pick(&around),
    }
}

/// A unit's id: usually the led civ's of `kind`, sometimes its other kind, a rival's, or nobody's.
fn unit(w: &World, rng: &mut Rng, civ: u32, kind: UnitKind) -> u32 {
    let of = |f: &dyn Fn(&units::Unit) -> bool| w.units.values().filter(|u| f(u)).map(|u| u.id).collect::<Vec<_>>();
    let ids = match rng.below(10) {
        0 => of(&|u| u.civ != civ),
        1 => of(&|u| u.civ == civ && u.kind() != kind),
        2 => vec![rng.pick(&[0, 999_999, u32::MAX])],
        _ => of(&|u| u.civ == civ && u.kind() == kind),
    };
    if ids.is_empty() {
        999_999
    } else {
        rng.pick(&ids)
    }
}

/// `most` tiles walked out from `from` over neighbours, so they are joined to it.
fn joined(w: &World, rng: &mut Rng, from: &[usize], most: usize) -> Vec<usize> {
    let mut out = from.to_vec();
    for _ in 0..most {
        let at = rng.pick(&out);
        let next: Vec<usize> = neighbours(w, at).filter(|&t| TERRAIN[w.tiles[t].terrain].land).collect();
        if !next.is_empty() {
            out.push(rng.pick(&next));
        }
    }
    out
}

/// The families of actions `draw` gives, in its order; `endTurn` is the driver's.
pub const FAMILIES: [&str; 16] = [
    "raise",
    "disband",
    "move",
    "zone",
    "switches",
    "resupply",
    "forage",
    "pillage",
    "route",
    "clearRoute",
    "claim",
    "signpost",
    "unpost",
    "setKeep",
    "setGift",
    "chooseCiv",
];

/// The family of `a`.
pub fn family(a: &Action) -> &'static str {
    match a {
        Action::EndTurn => "endTurn",
        Action::ChooseCiv { .. } => "chooseCiv",
        Action::SetKeep { .. } => "setKeep",
        Action::SetGift { .. } => "setGift",
        Action::Order { order, .. } => order.kind(),
    }
}

/// An action for `w`, its parts drawn from what the led civ has more often than not, whatever the phase.
pub fn draw(w: &World, rng: &mut Rng) -> Action {
    let led = w.player.or(w.civs.keys().next().copied()).unwrap_or(1);
    let civ = if rng.chance(0.06) { rng.pick(&[led + 1, 0, u32::MAX]) } else { led };
    let capital = w.civs.get(&led).map_or(0, |c| c.capital);
    let camp = unit(w, rng, led, UnitKind::Camp);
    let home = w.units.get(&camp).map_or(capital, |u| u.home);
    let any = if rng.chance(0.7) { camp } else { unit(w, rng, led, UnitKind::Scout) };
    let scout = unit(w, rng, led, UnitKind::Scout);
    let fighter = rng.pick(&Fighter::ALL);
    let order = match FAMILIES[rng.below(FAMILIES.len())] {
        "raise" => Order::Raise {
            n: rng.pick(&[1, 1, 1, 2, 3, 0, u32::MAX]),
            kind: rng.pick(&[UnitKind::Camp, UnitKind::Camp, UnitKind::Scout]),
            fighter: rng.pick(&[Fighter::Warriors, fighter]),
            into: rng.chance(0.3).then_some(camp),
            at: rng.chance(0.3).then(|| {
                let t = tile(w, rng, capital);
                rng.pick(&[capital, t])
            }),
        },
        "disband" => Order::Disband {
            unit: any,
            n: rng.pick(&[Some(1), Some(1), Some(0), Some(u32::MAX), None]),
            fighter: rng.chance(0.3).then_some(fighter),
        },
        "move" => {
            let at = w.units.get(&any).map_or(capital, |u| u.home);
            Order::Move { unit: any, to: tile(w, rng, at) }
        }
        "zone" => {
            let most = rng.below(5);
            let mut tiles = joined(w, rng, &[home], most);
            if rng.chance(0.3) {
                tiles.push(tile(w, rng, home));
            }
            Order::Zone { unit: camp, tiles }
        }
        "switches" => Order::Switches { unit: any, forage: rng.chance(0.5), supply: rng.chance(0.5) },
        "resupply" => Order::Resupply { unit: any },
        "forage" => Order::Forage { unit: any },
        "pillage" => Order::Pillage { unit: any },
        "route" => Order::Route { unit: scout, from: tile(w, rng, capital), to: tile(w, rng, capital) },
        "clearRoute" => Order::ClearRoute { unit: scout },
        "claim" => {
            let held = w.civs.get(&led).map_or(vec![capital], |c| c.claim.clone());
            let held = if held.is_empty() { vec![capital] } else { held };
            let most = rng.below(3);
            let mut tiles = joined(w, rng, &held, most);
            if rng.chance(0.2) {
                tiles.push(tile(w, rng, capital));
            }
            Order::Claim { tiles }
        }
        "signpost" => {
            // Out where a signpost may stand, or anywhere.
            let far: Vec<usize> = (0..w.tiles.len()).filter(|&t| steps(w, t, capital) == SETTLE.spacing).collect();
            let near = tile(w, rng, capital);
            Order::Signpost { tile: if far.is_empty() || rng.chance(0.2) { near } else { rng.pick(&far) } }
        }
        "unpost" => {
            let posts: Vec<usize> =
                w.civs.get(&led).map_or(Vec::new(), |c| c.signposts.iter().map(|s| s.tile).collect());
            let near = tile(w, rng, capital);
            Order::Unpost { tile: if posts.is_empty() || rng.chance(0.2) { near } else { rng.pick(&posts) } }
        }
        "setKeep" => return Action::SetKeep { food: rng.chance(0.8).then(|| amount(rng)) },
        "setGift" => return Action::SetGift { food: amount(rng) },
        _ => return Action::ChooseCiv { civ: rng.pick(&[None, Some(led), Some(999_999)]) },
    };
    Action::Order { civ, order }
}

/// What a run met: a count under each name, so a run that stopped meeting a case shows it.
#[derive(Default)]
pub struct Seen(pub BTreeMap<String, u32>);

impl Seen {
    pub fn add(&mut self, what: impl Into<String>) {
        *self.0.entry(what.into()).or_default() += 1;
    }
    /// Counts `a`, tried in `phase`.
    pub fn action(&mut self, phase: Phase, a: &Action, took: bool) {
        self.add(format!("{} {}", family(a), if took { "accepted" } else { "refused" }));
        let phase = match phase {
            Phase::Pregame => "pregame",
            Phase::Choose => "choose",
            Phase::Main => "main",
            Phase::Over(_) => "over",
        };
        self.add(format!("in {phase}, {}", if took { "accepted" } else { "refused" }));
    }
    /// Prints the counts and fails for each of `names` not met.
    pub fn report(&self, run: &str, names: &[String]) {
        println!("{run}:");
        for (what, n) in &self.0 {
            println!("  {n:>6}  {what}");
        }
        let missing: Vec<&String> = names.iter().filter(|n| !self.0.contains_key(*n)).collect();
        // One map asked for by itself needn't meet every case.
        assert!(missing.is_empty() || std::env::var("PROPERTY_MAP").is_ok(), "{run}: never met {missing:?}");
    }
}
