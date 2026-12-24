# engine

The Sans Fiat engine in Rust: a world that runs turn by turn and changes only through logged
actions, with a CLI and a wasm page as its two front ends. Build what `docs/design/` says.

```
./check.sh                                   # every check CI runs, in order
cargo run -p sansfiat -- map | run | sweep | play | story | judge | replay | bench | digest   # USAGE in cli/src/main.rs
cargo run -p sansfiat -- sweep --judge [--json] [--floor] [--solo]   # the retro maps beside their controls (no fields, no herds), and the led games: a report
cargo run -p sansfiat -- play --game g.json [--seed N --size NAME [--civ K]]   # a line at a time; g.lines.jsonl records it
cargo run -p sansfiat -- judge g.json [--json]   # a played game beside the same map on the AI
cargo run -p sansfiat -- judge --compare a.json b.json [--all]   # two sweep reports: each change against its noise floor
cargo run -p sansfiat -- inspect g.json '#ID'|Q,R [--turn N] [--diff M]   # one thing as JSON
cargo run -p sansfiat -- bench --size large 8 --after 50   # ms a turn past the pick
node www/play.mjs "?size=small&seed=2&run=1" --shot pick.png   # the page in headless Chrome
node www/play/live.mjs start | inspect T | ui | press S   # a page held across calls
node www/play/all.mjs                        # every touch-point script; check.sh runs it
node www/play/pan.mjs                        # a pan matches a redraw; other changes redraw
node www/play/units.mjs | places.mjs        # the unit and place lineups
node www/assets/draw-atlas.mjs [--check]     # the atlas from placeholders.js, sources.js (--check: no Chrome)
node www/shots.mjs --out DIR                 # the map's fixed views (--only NAME,…); --diff A B compares two folders
node www/shots.mjs --cull DIR                # views with an `on`, culling on and off: identical, or exit 1
node www/shots.mjs --time NAME,…|verify      # five static redraws: terrainMs, the median, the frame median
node www/shots.mjs --units|--clans|--places DIR  # those views: exit 1 unless each probe is right
node www/shots-probe.mjs --hits|--pop|--overlays|--layers|--pan|--shift  # the map probes; --hits, --pop exit 1
```

`cargo test` runs optimised: pre-games are too slow otherwise.

## Layout

| Folder | What it holds |
| --- | --- |
| `core/src/` | The world and its systems, in turn order: `world.rs` first (`World`, the `TURN` steps, `act`, `run`, `save`, `SAVE_VERSION`), then `land.rs`, `clans.rs` (move, harvest, eat; `reap.rs`, what its labour reaps and its land is worth; `homes.rs`, `fields.rs`, `herds.rs` (a clan's herd, its breeding stock), `dividing.rs` beneath; `jobs.rs`, a clan's days as a table of jobs), `markets.rs` and `market.rs` (festivals and barter), `exchange.rs` (an army's line to a market, its pay and stall, `Config.exchange` the control) and `lots.rs`, `settle.rs`, `settling.rs` (a clan's settled state: a reading), `leaning.rs` and `leaning/army.rs`, `gifts.rs`, `beer.rs` (beer and the feast; the `SetFeast` action, `Config.beer` the control), `ledger.rs` (each store's flows), `threat.rs`, `civs.rs`, `units/`, `claim.rs`, and `pregame.rs`, `over.rs`. `actors.rs`: what all actors do (`spoil`, `eat`, `walk_cost`, `carry`); `pack.rs` (pack animals: what they carry, `Order::Pack`, `Config.pack` the control, with which nobody rides either); `map.rs` makes the ground; `orders.rs` takes orders; `stats.rs` makes the digests; `judge*.rs` and `inspect.rs` only read a game; `stage*.rs` and `maptext.rs` build a staged world. |
| `core/src/data/` | Every rule's number and `Config`, a file a system (`goods.rs`, `map.rs`, `clans.rs`, `civs.rs`, `units.rs`, `game.rs`), each in days (`DAY`), food, turns, people or a share; tune here first. `mod.rs` re-exports them all. |
| `core/src/units/` | Armies and scouts: `ai.rs` (the planner, which the `ai` step runs; `ai_land.rs`, `ai_clans.rs` and `ai_riders.rs` its claim, clans and horsemen), `camp.rs` (an army's turn and zone), `line.rs` (paths, cuts, `ring`), `forage.rs` (what a unit eats), `muster.rs` (raising and sending home), `mounts.rs` (horsemen: who can mount one, and the mounts that go home), `search.rs` (the route search), `paths.rs` (the turn's cached paths and reach), `scout.rs`, `fight.rs`. |
| `core/stage/` | Stage tests as data, one JSON file each (a `StageSpec`, its orders and holds, which read facts on armies, lines, tiles, stores, capitals, clans and events, in `core/src/stage_fact.rs` and, for a clan and its herd, `stage_clans.rs`), listed in `core/src/stage_test.rs`'s `LIST`; `Run` plays one a turn at a time. |
| `core/tests/` | Tests, a file a system, shared helpers in `common/`. |
| `cli/src/` | The `sansfiat` binary, one module per command: `main.rs` (USAGE), `sweep*.rs` (the sweep and its judges; `sweep_trade.rs` the exchange-off control), `view_orders.rs` (the view's legal orders, `Order::Pack` among them), `view_goods.rs` (a store's lots as chains, a pack's wares, feasts and brewing), `game_judge.rs` (a played file's judge), `view.rs` (the text view), `view_clans.rs` (its clan lines), `view_land.rs` (its land: the claim and its orders, the signposts and settlements), `story.rs` (stories of war). |
| `web/src/` | The wasm `Sim` the page drives: `lib.rs` (`layout`, `view`, `act`, the orders; `Sim.stage` builds one, `Sim.stage_test` a test), `stores.rs` (store, army, festival and feast rows), `rules.rs`, `stage_test.rs`. |
| `www/` | The page: `main.js` (the router), `app.js`, `model.js` (the view model), `panel.js` and `panels.js` (a selection's shape and buttons; `panels-clan.js` a clan's, `panels-army.js` an army's, `panels-store.js` stores), `save.js`, `check.mjs` (data checks under Node), `check-map.mjs` (the map's pieces), `inspect.js` (`game.inspect`, `where`, `ui`; `data-role` marks parts), `play.mjs` (headless Chrome), `shots.mjs` (the map's views). `assets/` is the atlas (`assets/README.md`: its files, and each cell's size and anchor). |
| `www/map/` | `view.js` (`MapView`), `pan.js` (a pan's shifted layer), `input.js` (its pointer input), and `layers/`, a file per layer. `woods.js` makes the wood pieces (a tree or reed per lattice slot; pure), which `layers/woods.js` draws. `ridges.js` makes the mountain pieces (a peak per tile, a ridge per shared edge; pure), which `layers/ridges.js` draws. `edges.js` makes the shore and fringe pieces (a bank per shore edge and vertex, a fringe per land edge; pure), which `layers/edges.js` draws. |
| `www/screens/` | One file a screen: `pick.js`, `play.js`, `orders.js`, `paint.js`, `tip.js`, `start.js`, `end.js`, `tests.js` (the Tests screen). |
| `www/play/` | One script per touch point of `docs/design/page.md`, each exiting non-zero when its touch point is missing; each stages its world through `../play-stage.mjs`; `all.mjs` runs them. |

## Adding a mechanic

1. Its state is a field on `World`, built in `World::new`; its per-turn work is `Step`s in `TURN`.
2. What the player or an AI does to a unit is an `Order`; anything else the player does is an
   `Action`, checked in `validate` and applied in `act`. `World::run` takes the pick itself; a
   front end that calls `act(EndTurn)` must send `ChooseCiv` when `phase` is `choose`.
3. A module of its own in `core/src/`, tests in `core/tests/`. Shared actor behaviour goes in
   `actors.rs`; a unit kind is a `UnitKind` and a `UnitState` variant.

## Invariants

- Reasons and alerts are derived (`#[serde(skip)]`): a rule writes one `w.note` where it acts.
- A change that moves `stats::digest` bumps `SAVE_VERSION` and its pins in `cli/tests/save.rs`.
- The world changes only through `act` and the planner's orders; a save replays to an identical world.
- The end is a phase: only the `over` step sets `Phase::Over`, and the world runs on in it (`playing()`);
  `validate` refuses the player's orders there.
- A rule a player sees is proved by a test in `core/stage/`, a button's by `www/play/buttons.mjs`.
- All randomness goes through `rng::rand`; `exp`, `ln`, `powf` go through `libm`, so native and wasm
  give the same digest every turn (`./cross-build.sh`).
- `clear` conserves every good exactly.
- `wasm-bindgen` is pinned to the installed `wasm-bindgen-cli`.
- Under 8 KB: `check.sh` holds it.
