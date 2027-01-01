# #551 build-1 (easel): animals carry

Give an army pack animals: it carries more, its line reaches further, its ring widens. Horsemen are build-2's, the page
build-3's, the AI's use build-4's.

**Port from `relay/specs/551/probe.diff`**, a working sketch on this commit's engine. Its `pk::g("name", default)`
reads become constants, its flags `Config.pack`. Take its `beasts`, `carry`, `stretch`, `load` and clan walk; leave
its horsemen and `riders`. What it was measured at is in `probe.md`.

## What to build

1. **`core/src/data/pack.rs`**, `PACK`: `loads` 2, `each` 1, `deep` 0.5, `wear` 0.1, with a `note`: tried one at a time on the seven
   retro maps and twelve others (`relay/specs/551/probe.md`).
2. **`core/src/pack.rs`**, the new module that holds the rule:
   - `carries(by: Carrier, animals, people) -> Carry`: `b = min(animals ÷ people, each)`; load `× (1 + loads × b)`, pack `× (1 + deep × b)`.
   - `keeping(animals)`: `animals ÷ HERD.tend` days a turn.
   - `saves(w, unit)`: the days a turn of the unit's food costs on its line bare, less the days with its animals; 0 where it stands on its store or has no line.
   - `load(w, unit)`: an army's turn with its animals, called in `camp_turn` before its line is read.
3. **`Actor.beasts: f64`**, serde default, left out of the JSON at 0. `Actor::carry` reads it. `Clan::carry(by)` passes its `stock()`
   instead, and `markets.rs` calls that. A name clash with the field `Clan.carry` is fine in Rust; rename neither.
4. **`Order::Pack { unit, on }`**, wire `{"type":"pack","unit":12,"on":true}`, kind `pack`, armies only. `CampState.packs: bool`, off by default and left out of the JSON when off.
   Each turn `load` first takes off `wear`. On, with the line open: takes from the store the line ends at (a store, never a stall) up
   to `each × people − beasts` animals. Off, with the line open: puts them all in that store as food. Line cut: nothing moves. A note says when it first takes and when it sends back.
5. **Keeping** comes off the labour left after the march and guarding, before forage and the line.
6. **Going home.** Disbanded people take their share of the animals to the clan that takes them, `give_up` and `surrender` all of
   them, into `store[ANIMALS]`. People lost in fights leave them behind with the army, and `each` caps what they carry.
7. **`Unit::eats()`**: the food a unit eats a turn, `people × UNIT.food` today. Replace every `people * UNIT.food` that
   means a unit's need (`camp.rs`, `line.rs`, `ai.rs`, `exchange.rs`, `judge_trade.rs`, `cap_of`, `scout.rs`, `web`, `view.rs`): build-2 changes it for horsemen.
8. **`Unit::stretch()`**: `(eats ÷ (people × UNIT.food)) × (bare load ÷ its load)`. `units::ring_of(w, unit)` is `ring` with each share times
   it. `ai::raid` reads it. `ring` and `ring_capital` stay as they are.
9. **The planner**: one line in `plan_with`: an AI army whose `packs` is off gets `Order::Pack` on, where `Config.pack` is. Its `packed` test
   (`ai::direct`) stays on a bare pack, so a deeper pack doesn't hold an army home. build-4 tunes the rest.
10. **`Config.pack`**, serde default on, written only when off, after `ai`, and left out of the digests as `exchange` is (it is now the last field, so `stats::world_json` strips it first). Off: `carries`
    returns the base, `check_order` refuses `Pack`, `load` does nothing.
11. **The judge**: `army_inside`/`army_outside` in `judge_ring.rs` read the army's own ring; `army_far` stays on the capital's bare ring. Leave the control to build-5.
12. **The text view**: move `legal` out of `cli/src/view.rs` (600 lines) into `cli/src/view_orders.rs`, then add the army's animals with the days they save
    and keep, the `pack` order, and to every raise line the food its packs take and what the store holds.
    A raise that can't be made gets a line with the engine's reason. (This is an open idea the piece takes: a raise was refused for food with no cue.)

`SAVE_VERSION` bumps with its pins. Add the files and the order to `engine/AGENTS.md`.

Corrected while building: `Clan::carry` reads no `Config`, so `markets.rs` takes the bare load itself where `Config.pack`
is off; the stage facts name their army by `civ`; a `stores` entry takes `animals`.

## Stage tests

`ArmySpec` gets `beasts` (default 0) and `packs`. Facts: `armyBeasts` with a `Cmp`, and `armyInRing { army, at }`, whether tile `at` is under 1 in the army's ring.

- **`animals-widen-a-line`**: an army with animals in its capital's store. A marked tile is past its ring; `Pack` on; after the turn it is in
  the ring; `Pack` off; it is past it again.

## Proof

- `core/tests/pack.rs`: one rule read by the line, the pack and the festival walk; fewer walkers for a herding clan's same
  load; `saves`; keeping off the labour; animals conserved through load, send back, disband, surrender and a fall; wear; nothing eats, levies or trades `beasts`.
- **The control is main**: with `Config.pack` off, all seven retro maps keep main's digests except for the save
  version. Run `relay/specs/549/digests.sh`'s command with the flag off (add `--no-pack` to `sansfiat digest`, as `--no-exchange` is) against a build of this commit's parent, the maps at once. Record both in `stages.md`.
- `engine/check.sh` passes. Record stage IDs and observations in `relay/specs/551/stages.md`.

**Yours from `checks.md`** (the page side is build-3's):

- Goal: Animals carry. A civ puts pack animals on a line, so the line costs less and carries further and the ring widens. A civ with herds can raise horsemen, who march further in a turn. The AI uses both.
- AC1: On the page, a line with pack animals draws a wider ring than the same line without them.
- D1: A pack animal changes `carry` through the actor, and with it the festival walk, the pack and the line.
- D3: An animal is priced in days: what it carries, and the days it saves a walk.

Commit as `#551 build-1: animals carry`.
