# #638 notes

For the builds:

- `relay/specs/638/base.md` holds what the spec ran on the base: clan motion per retro map (all by
  the claim) and what the founding claim brings at the pick.
- Civ ids are not 0..2: small 2's are 453 (Red), 454 (Blue), 455 (Gold). `play --civ K` is 1-based.
- A whole small game, 200 turns past the pick, is about 2 s (`sansfiat run`); `sweep --judge --json`
  about 4 minutes (#546's notes).
- `leaning::land` is called from five places: `lean`, `Order::Claim`'s apply, `claim::step`,
  `settle.rs` and founding (`civs.rs`). Only founding's stays (spec D-3).
- Stage clans on bare flats starve: give a clan to win food on its tiles (`relay/specs/546/notes.md`).
- `inspect.rs` gives a clan an extra `civ` that is the tile's civ, not the clan's: build-1 renames it.

## Build-1 on relay/651

The `win` step runs after `claim`. `ClanFreed` has the freer in `civ`, the former civ
in `other`, and the home in `tile`. The former civ receives the alert. Inspect exposes the
clan's own `civ` and `freed` and the tile's civ as `land`. Build-2 owns the Reach
replacement and the full clan panel and text reasons. The interim Reach claim candidate
describes the tiles added. Build-3 owns motion counts and the judge's Reach comparison.
The old land coincidence counters in the judge are separate from Standing.

| Line | Build-1 support |
|---|---|
| AC1 | Met. Red arrives at the unaligned home and joins it on turn 1. |
| AC2 | Met. Red frees Blue's clan on turn 3, leaves it unaligned with Red recorded on turn 4, and wins it on return on turn 5. |
| AC3 | Met. Red leaves that home on turn 6 and the clan is still Red's on turn 8. |
| AC4 | Met for the rule. The claimed home remains Red's land and its clan stays unaligned through turn 8. The claim order and tile-taking tests check enlistment, levy and alignment. |
| AC5 | Met. Both armies stand on the same home through turn 2, with the clan unaligned. The scout's clan stays unaligned through turn 3. Blue retreats on turn 3 and Red wins the contested home's clan that turn. |
| AC6 | Met. The Standing test checks the numerator and denominator and the effect of raising one warrior. Small 2 at the pick reads Red 21.5%, Blue 21.2%, Gold 8.4%, matching the base. |
| AC7 | Met. Both fixtures are listed and every hold passes in the native engine and on the Tests screen in Chrome. |
| D1 | Both stages cover arrival, a gap, a scout and the fight. The engine visits every clan in id order and indexes armies by home alone. |
| D2 | The first stage holds alignment after a march away. Runtime alignment writes are in winning, leaning and capital fall. |
| D3 | The fixture tests the order and the core test isolates the land-taking step from the subsequent win step. The pick keeps the founding join. |
| D4 | A freed clan drops its prior leanings and gifts, then rejoins by gifts and clears its freer. |
| D5 | The only field in `stats::Parts` is `clans`. Its share includes units, and raising preserves it. |

The save version is 35. The pins are `5a956ec82cef55f9`, `eafda69c415ae350`,
`932b92ad3e490ec0`, `4081ab0650efb2c2`, and `9e7084eb9318651b` for the
led world without the log, in `cli/tests/save.rs` order.

### Test changes

- `core/tests/claim.rs` stages alignment directly for the levy test and computes Standing
  from aligned clans and units, with the claimed unaligned clan in the denominator only.
- `core/tests/leaning.rs` checks that leaning and an immediate claim do not align a clan
  by land. The order check also verifies that the clan pays no levy and supplies no recruits.
  The tile capture test keeps the clan Red's through the claim step. The defection test
  stages Red alignment directly. The new gift case checks the reset, the former civ's
  alert and the gift rejoin.
- `core/tests/exchange.rs` sets the two levy fixtures' alignment directly so the salt,
  obsidian and store-cap assertions each exercise an aligned clan.
- `core/tests/outlook.rs` and `cli/tests/play.rs` keep the claim path, order and land
  checks, with the order leaving alignment and Standing unchanged.
- `core/stage/siege-and-fall.json` expects Red to win the fallen capital's clan on the
  fall turn. The outlying Blue clan still goes unaligned and the siege bounds stay in place.
- `core/tests/save.rs` and `cli/tests/save.rs` follow version 35 and the new digests.
- `cli/tests/judge.rs` checks that the removed Standing and solo land fields are absent.
  The schema test stays ignored as a sweep report.
- `www/check.mjs` checks the aligned Standing share, the expanded stage list, version 35 and the valid event kinds including `clanFreed`.
  `www/play/civ.mjs` checks the updated tooltip. `www/play/tests.mjs` plays both new
  stages through the Tests screen.

The full `engine/check.sh` invocation passed formatting and Clippy and stopped at a
remaining version 34 assertion in the native save envelope test. After the pin
correction, formatting, the complete Rust suite, the wasm build, all five native/wasm
digest comparisons, the Node data and map checks, the atlas check and every Chrome
script passed. A wasm inspect probe on turn 3 read `state.civ: null`, `state.freed: 8`
and `land: null` on Clan 13, with the feed naming Blue and Red as the former civ and freer.
The source search finds no `By::Land`, `leaning::land` or Standing land fields.

## Build-2 on relay/651

The next Reach player reads `outlook::reach(w, civ).army_clan` and uses its `order`.
It is a Move from a non-guard army when one can reach an unoccupied-by-rivals home,
or a Raise for the nearest clan otherwise. Small 2 as Red gives
`raise a warrior to win clan 2 at (-13, 0)` in the CLI and page. Clan 2 comes first
by the settled key, checked independently from the page's map coordinates. Clan 429
at (-3, -5) is the home used for the claim check.

| Line | Build-2 reading |
|---|---|
| Goal, views | Met. `won.mjs` gives Move to… through the page. The first clan reads Yours, won by your army, and the Blue clan reads Freed by you for one turn, then Yours. The CLI prints the instructions for a clan freed by Red and a clan freed from Red. |
| AC1, page | Met. The first clan's inspect civ becomes Red on arrival and the feed names Red's army standing on its home. |
| AC2, page | Met. Inspect gives null civ and Red as freer after one turn on the Blue home, then Red civ and null freer after another turn. |
| AC4, words and Reach | Met. The page paints over clan 429's home and ends the turn. Its inspect civ stays null and the feed has no join. Small 2's CLI print and legal orders give the raise for clan 2. The old claim-to-clan wording is gone. |
| AC5, page | Met. The staged scout wins nobody and both armies are still on the contested home when its clan reads null civ. |
| D1, page | Met. The two clans sharing Blue's home finish the same turn Red and unaligned, respectively. A clan on a painted zone tile beyond the army's home remains unaligned. |
| D4, page | Met. Blue frees a Red clan at Red’s market and Red receives an alert. Raising Red’s gift produces a join by Red’s gifts on the next turn. Blue’s army, still on the home, then frees it again. The native gift rejoin test also passes. |
| D7 | Met. The freed line appears in the panel, the feed describes the freeing, and inspect reads the civ and freer. The CLI test checks both directions of freeing. |
| D8, freed cloth | Met. The map's clan colour probe reads the freed clan as nearest the pale cloth. |

The page stages can turn AI planning off through `StageSpec.ai`. On the contested
fixture this keeps Blue on the shared home, as the native test does. The regular
small 2 claim check uses the seed's usual AI.

The single foreground `engine/check.sh` run passed formatting, Clippy, and the core
suite, then caught the CLI's existing 90-line bound. The text view now names the
nearest clan per rival and the two-view small 2 transcript is 85 lines. The rerun
passed formatting, Clippy, the CLI and web Rust suites, the wasm build, all five
cross-build digest comparisons, the Node data and map checks, and the atlas check.
`all.mjs` discovered `won.mjs` and passed all scripts except `art.mjs`, which found
the new feed kind missing its sound entry. After mapping it to the existing clan-loss
cue, both `art.mjs` and `won.mjs` passed directly.

## Build-4 · Clan planner

[canvas.md](canvas.md) has the watched games, the led controls, the page reading
and the timing against `origin/relay/638-base`. Every surviving civ wins clans
by army. The recovery table counts army joins by the former owner before any
intervening join, with a five-turn subset. It does not count contests or decide
whether a march is feasible. Small 6 Red falls at +76 when led by Auto, and the
medium maps have two freeings between them. The Reach line and its script still
use the same order. The native digest pins move at save version 35.

## Build 5 reading — ClanFreed cause

`ClanFreed` describes the army in its text and carries the freer and former owner IDs.
Its structured JSON has no `by` field. D2's support expects `by: army` for this event.
Reproduce on `relay/651` with
`sansfiat run --size small --seed 2 --turns 341 --events-json`: inspect the
`clanFreed` for clan 529 on turn 319. `core/src/won.rs` builds that event without a
`by` value. The readings count these freeings by event kind. The engine stays outside
this step's edits.
