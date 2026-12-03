# #546 spec probes

Run on `main` (46b4a51) by the spec, on the flat map of `scout-trapped.json` (radius 12, plains,
Red's capital `A`, Blue's `B`), through `Run::new` and then the `TURN` steps without `ai` (a scratch
test, not committed; its source is at the foot). Each probe sets two equal armies by hand and gives
orders through `World::order`. Numbers are what `main` does; none was changed.

## 1. A ring round an army (for `ring-starves-an-army`)

Red's army (8) on a tile five steps east of its capital, Blue's (12, then 20, then 60) on one of the
six neighbours, its zone the whole ring of six.

- **One army never holds a whole ring of six round a tile it doesn't stand on.** Blue holds five of
  six, the same at 12, 20 and 60 warriors: the far tile is three steps round the ring, and its guard
  share after the walk (`UNIT.inside`) falls under `UNIT.guard`. Shares are per person, so size
  doesn't help. Red's line runs out through the sixth tile and is never cut by the ring.
- **With the other three ways shut by sea**, Blue's zone of three (its tile and the two beside it)
  closes the ring on turn 1: Red's line is cut from turn 1 (`units::line` none, `cut_off` true,
  `cut_by_rival` Blue).
- **The stage's clans starve on bare plains.** Blue's capital clan of 14 halves each turn and is
  gone by turn 4, so `surrender` finds no Blue clan and Red starves warrior by warrior instead
  (`WarriorsStarved`, no `ArmySurrendered`). With the clan fed (its store topped up each turn in the
  probe), Red (pack 10, auto-forage off) is hungry from turn 3 and **surrenders whole on turn 5**,
  its 8 joining Blue's clan (12 → 20). No fight on any turn.
- A staged civ's store holds no food unless `stores` sets it, so a line that is open still feeds
  nothing; with auto-forage on, a plains tile's food feeds the army. The test puts Red on ground that
  yields nothing, or turns its forage off with an order, and keeps the stores it needs.

So the ring is every land way out of Red's tile, and the map closes the rest with sea or unbridged
mountains (spec, decision 3). The capitals' clans need food on the stage.

## 2. A march into a zone (for `zone-blocks-a-march`)

Blue (12) spread over five tiles in a line across the way at q+4 (guard shares 0.64, 1.92, 3.20,
1.92, 0.64), Red (12) one stack ordered to a tile at q+8.

- **Through the zone's edge** (dest r−2): Red's march stops on the edge tile on the turn it reaches
  it, a fight there (Red 12 → 11.7, Blue 12 → 11.1), Blue's guard there is beaten off, and Red marches
  on through the hole the next turn to its destination. Blue re-holds the tile behind it. This is
  `war.md` Decided 7 already: no fix.
- **Through the middle** (dest r0): it stops on Blue's own tile, fights (Red 10.6, Blue 9.6), Blue
  retreats, and Red marches on.
- **Round it** (dest r−3, r−4): the cheapest path walks round the five tiles with no fight. On open
  plains a zone of five isn't across the way: the test's map must close the flanks (sea or
  mountains) so the only way runs through the zone.

## 3. Two zones meet (for `zones-meet-and-skirmish`)

Red at (0,0) zone (0,0) (1,0) (2,0) (0,1); Blue at (3,0) zone (3,0) (2,0) (1,0) (3,−1).

- Each holds one of the shared tiles; both lose about 0.9 a turn for seven turns, equally, and
  neither retreats or breaks.
- **`Skirmish` is emitted only the first turn a tile is contested** (`fight.rs`, "the first turn the
  tile is contested"); after that the fight goes on every turn with no event. `w.contested` is the
  turn's contested tiles. A hold on "a fight every turn" reads `w.contested`, not the events.
- From turn 8 Blue loses more: its pack runs out (its line home is long on this map). A test of this
  picture ends before either side's pack does, or keeps both lines short.

## 4. An attack on a still army (for `entrenched-camp-holds`)

Blue (12) still on (3,0) from turn 0; Red (12) ordered onto it on turn 5.

- Turn 5: Red reaches the tile and fights: Red 12 → 8.4, Blue 12 → 9.6. Turn 6: Red retreats to
  (2,0). The defender holds and loses fewer: the claim holds.
- **Then Red bleeds out on the tile it fled.** From turn 6 (3,0) stays contested every turn and Red
  loses about a third of its people a turn (5.5, 3.5, 2.2, 1.4, 0.8) with no march and no event.
  `fight::retreat` keeps the army's zone when it is still connected, and the zone it keeps is
  `zone_of(to, territory)`, which still holds the tile it fled (`from`): the next `hold` divides its
  guard onto that tile again, and the guard fights there every turn. This breaks `war.md` §3.3,
  "a side losing badly falls back to its nearest held tile rather than die where it stands", and
  §3.5, "an army on a tile nobody enters isn't fighting anyone". The fix (build-2): a retreat drops
  the tile it fled from its zone.

## 5. A siege (for `siege-and-fall`)

Blue has no army; three of its capital's six neighbours are sea; Red (12) on one of the other three,
its zone the three. On turn 6 Red is ordered onto the capital.

- Besieged from turn 1 (`Civ.besieged`); Blue's store only falls (60 → 54 → 48.6 → 43.7 → 37.4: it
  spoils and no levy comes); the capital's clan harvests 0. Red's standing tile is Blue's land, so
  `ClaimTaken` on turn 1.
- Turn 6: Red stands on the capital, `CapitalFell`, Blue is out, its clan's civ none, Red's pack
  0 → 23.6 from Blue's store.
- The clan's harvest was 0 before the siege too in the probe: the stage's capital tile had no food. A
  test that holds "its clans harvest nothing" while besieged gives the capital ground that yields, so
  the clan harvests before the siege and not during it.
- As for the ring, one army can't hold all six ways into a capital: the map closes some with sea.

## The probe's source

```rust
use engine::stage_test::{Run, StageTest};
use engine::units;
use engine::{EventKind, Order, World, TURN};

// A turn with no AI.
fn turn(w: &mut World) { for s in TURN { if s.name != "ai" { (s.run)(w); } } w.turn += 1; }

// The stage from $PROBE (two civs and an army each, from `armies`), both armies at `n`, stores at 300.
fn setup(n: f64) -> (World, u32, u32, u32, u32, i32, i32) {
    let text = std::fs::read_to_string(std::env::var("PROBE").unwrap()).unwrap();
    let test: StageTest = serde_json::from_str(&text).unwrap();
    let (mut w, _run) = Run::new(&test).unwrap();
    let civs: Vec<u32> = w.civs.keys().copied().collect();
    let (red, blue) = (civs[0], civs[1]);
    let rid = units::camp(&w, red).unwrap().id;
    let bid = units::camp(&w, blue).unwrap().id;
    let rt = w.units[&rid].home;
    let (q0, r0) = (w.tiles[rt].q, w.tiles[rt].r);
    for c in w.civs.values_mut() { c.actor.store[1] = 300.0; }
    for &id in &[rid, bid] { let u = w.units.get_mut(&id).unwrap(); u.actor.people = n;
        u.actor.store = engine::market::spread(units::pack_cap(n)); u.camp_mut().unwrap().stack = [n, 0.0]; }
    (w, red, blue, rid, bid, q0, r0)
}
// Moves army `id` onto tile `t`, undeployed.
fn put(w: &mut World, id: u32, t: usize) { let u = w.units.get_mut(&id).unwrap(); u.actor.home = t;
    u.actor.territory = vec![t]; let c = u.camp_mut().unwrap(); c.held = vec![t]; c.dest = Some(t); }
fn at(w: &World, q: i32, r: i32) -> usize { w.tiles.iter().position(|t| t.q == q && t.r == r).unwrap() }
// Sea on three of a tile's neighbours: `let sea = w.tiles[0].terrain; w.tiles[ns[k]].terrain = sea;`
```

Each probe then gives its orders (`Order::Zone`, `Order::Move`, `Order::Switches`) and prints, each
turn: both armies' tiles, people, held tiles, `still`, hunger and pack; `w.contested`; `cut_off`,
`line`, `cut_by_rival`; and the counts of `Skirmish`, `Retreated`, `ArmySurrendered`, `CapitalFell`
and `ClaimTaken`.
