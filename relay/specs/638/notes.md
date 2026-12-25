# #638 notes

For the builds:

- `relay/specs/638/base.md` holds what the spec ran on the base: clan motion per retro map (all by
  the claim) and what the founding claim brings at the pick.
- Civ ids are not 0..2: small 2's are 453 (Red), 454 (Blue), 455 (Gold). `play --civ K` is 1-based.
- A whole small game, 200 turns past the pick, is about 2 s (`sansfiat run`); `sweep --judge --json`
  about 4 minutes (#546's notes).
- `leaning::founding_claim` runs from `civs.rs` at founding (spec D-3).
- Stage clans on bare flats starve: give a clan to win food on its tiles (`relay/specs/546/notes.md`).

## Build-1 readings

Chrome ran `www/play/tests.mjs` and `www/play/civ.mjs` first. Both stages held on the Tests screen.
The civ script claimed an unaligned clan's home (7 → 8 tiles), saw its `land` become Red with
`civ: null, freed: null` in `game.inspect`, and read the same Standing before and after. Its
Standing tooltip names aligned clans and units.

The small 2 page at the pick, turn 281, gave these shares. Each share matched the sum of the
civ's clan and unit populations divided by the page's total population, within 1e-12.

| Civ | Standing | Benchmark base (`base.md`) |
|---|---:|---:|
| Red (453) | 21.5% | 21.5% |
| Blue (454) | 21.2% | 21.2% |
| Gold (455) | 8.4% | 8.4% |

| Line | Build-1 verdict and reading |
|---|---|
| AC1 | Met. `army-wins-a-clan` has Red's army arrive at U and win its unaligned clan on turn 1. |
| AC2 | Met. V is freed by Red on turn 2, stays freed while Red steps away on turn 3, then joins Red and clears `freed` on turn 4. The core units test also wins a freed clan on consecutive win steps. |
| AC3 | Met. Both U and V stay Red's through turn 7, with the army off both homes on turns 5–7. |
| AC4 | Met. C is claimed yet remains unaligned for all seven turns. Chrome sees the same separation on the civ panel's claim case. The source scan finds zero `By::Land` or `leaning::land` references. |
| AC5 | Met. Both armies stand at X on turns 1–2 and the clan stays unaligned. The scout's clan stays unaligned for all three turns. Blue retreats on turn 3 and Red wins X that turn. |
| AC6 | Met. The core Standing test compares aligned clans plus units over everyone, with an unaligned clan on Red's land, and raising leaves the share unchanged. The small 2 page values above match the base. |
| AC7 | Met. The Tests screen lists both stages and every hold passes. |
| D1 | Met. The stages resolve arrival and retreat in the same turn. The core units test frees and wins two clans sharing a home in id order, leaves a third in the zone alone, and records no new event for the already aligned clan. |
| D2 | Met. The stage holds after departure, and the clan allegiance writes are in founding, division, stage setup, leaning, falling and winning. |
| D3 | Met. The claim-step test sees Blue take the tile while the clan stays Red's and emits no clan event. The D3 check now uses a cut-off tile for the full-turn case, because an army on the taken home acts separately in `win`. |
| D4 | Met. The freed-clan test starts from cleared leanings, gifts and drawn state. Without gifts the clan stays unaligned. Red's gifts bring it back at `LEANING.join`, clearing `freed` and emitting a gift join. |
| D5 | Met. The same Standing arithmetic and raise check as AC6. The source scan finds zero Standing-land readers. |

The readings above cover the build-1 rule and its support. The `won.mjs` views and S2 campaign
proofs in `checks.md` belong to builds 2 and 5.

### Tests adjusted for the rule

- `core/tests/save.rs` uses `SAVE_VERSION` when checking field order and version refusal text.
  The first `check.sh` attempt stopped at its three assertions that still expected 34.
- `cli/tests/save.rs` pins version 35 and all five new digests, listed below.
- `core/stage/siege-and-fall.json` expects Red to win the former capital clan on the turn Blue
  falls, since the taking army stays on its home.
- `core/tests/claim.rs` pins Standing through a raise and checks the population sum on claimed
  land. Its levy test starts with an aligned clan and puts the unaligned control on the same civ's
  land, where it still pays nothing.
- `core/tests/leaning.rs` checks that neither leaning's land pass nor a claim order enrolls a clan.
  The claim-order test keeps levy and muster assertions, now for an unaligned clan. The taken-home
  test isolates the claim step. The leaning-away test starts with an already aligned clan so it
  still tests both the on-land protection and the off-land leave bound.
- Both levy fixtures in `core/tests/exchange.rs` start with an aligned clan. The salt, obsidian and
  store-limit assertions are unchanged.
- `core/tests/outlook.rs` still checks the shortest accepted claim path and now checks that it
  covers the tile while leaving the clan unaligned. The corresponding `cli/tests/play.rs` test
  checks the exact added tiles, no join event and unchanged Standing.
- `core/tests/units.rs` adds shared-home, zone and repeat-win assertions. `core/tests/alerts.rs`
  checks the freed clan's event alerts the civ it left.
- `cli/tests/judge.rs` keeps the Standing and territorial metrics checks and asserts the removed
  Standing-land fields are absent. The sweep-backed test stays ignored as a report.
- `www/check.mjs` recognizes `clanFreed`, verifies the Standing field shape, pins save version 35
  and expects both stages in order. `www/play/tests.mjs` also plays both stages through their holds.
  `www/play/civ.mjs` checks the Standing tooltip and claims the clan's actual home while checking
  that land, allegiance and Standing stay distinct.

### Handoff

- `game.inspect('#ID')` gives a clan's `civ` and `freed` at the top level and in `state`, with
  its home tile's civ in `land`. `game.view().clans` serializes the clan's `freed` field as well.
- `ClanFreed` has the freer in `civ` and the civ it left in `other`. Count army wins from
  `ClanJoined` with `by: army`. The Reach claim part still reports which homes the claim covers.
  Build-2 replaces it with the army part.
- Save version 35 pins the watched small seeds 1–3 at turns 290, 279 and 308 to
  `5a956ec82cef55f9`, `eafda69c415ae350` and `932b92ad3e490ec0`. Small 2 led at turn 300 is
  `4081ab0650efb2c2`, or `9e7084eb9318651b` for state alone.

## Build-2 readings

The page proof is `engine/www/play/won.mjs`, discovered by `all.mjs`. Its first stage puts
Red two tiles from clan 12 and three from Blue's clan 13. The event turns below label the turn
being resolved. The page counter advances when that turn ends.

| Line | Build-2 verdict and reading |
|---|---|
| Goal (views) | Met. Red uses Move to… from its army panel. Clan 12 joins Red on arrival (event turn 0) and stays Red's after the army leaves. Clan 13 is freed on event turn 1 and joins Red on event turn 2. The clan panel and feed name the cause of each join. |
| AC1 (staged page) | Met. On arrival at clan 12, inspect gives `civ: 8`, the panel says “Yours: won by your army on turn 0”, and the feed says “Clan 12 joins Red: won by Red's army standing on its home”. |
| AC2 (staged page) | Met. Clan 13 gives `civ: null, freed: 8` for one turn, then `civ: 8, freed: null`. The clan's cloth probe reads `nearest: none` with tinted pixels while it is freed. |
| AC4 (words and Reach) | Met. Small 2 at the pick says “raise a warrior to win clan 2 at (-13, 0)” and gives `{"type":"raise","n":1}`. The fallback compares six steps plus zero for both clan 2 (tile 57) and clan 429 (tile 307). The old benchmark ranks claims and adds one tile for clan 429. The CLI integration test presses that claim separately and reads only a land change with the same Standing. The civ page check sees the same distinction, and the wording scan finds no claim that promises a clan. |
| AC5 (staged page) | Met. Both armies still stand on clan 13's home at the end of the turn in the shared-home stage and its `civ` is null. The Red scout stands on clan 12's home in that stage and its `civ` is also null. |
| D1 (staged page) | Met. In the stacked stage the unaligned clan on V joins Red and the Blue clan on V is freed. Clan 14 under Red's painted and held zone stays unaligned. |
| D7 | Met. The panel says “Freed by you: one more turn with an army on its home makes it yours” for clan 13 and the feed names both civs. Inspect gives Red as the freer. In the reverse stage the feed raises an alert for Red and the panel names Blue. The CLI unit test reads the freed-by-you and freed-from-you lines for both cases. |

The core outlook test checks the capital guard's tie-break, the raise fallback, an accepted
move, equal win times, a rival army blocking the home and an unreachable home. Both views
read the destination civ of a direct leaning transfer from `ClanLeft.other`, so the spec's
join-reason lookup includes that event as well as `ClanJoined`. Build-3 can read and give
`outlook::reach(w, civ).army_clan.order` when the part is present, and use
`outlook::capital_guard` for the same capital-army selection. The S2 campaign, including
D4's gift check, remains in build-5.

The foreground `engine/check.sh` run passed Rust, the five native/Wasm digest comparisons,
the Node and atlas checks, and 32 of 33 Chrome scripts, including `won.mjs`. `art.mjs` found
that the new feed kind had no sound mapping. The manifest now gives `clanFreed` the existing
clan-departure sound. `art.mjs` and `won.mjs` both pass after that manifest edit.

## Build-4 handoff

The planner uses separate clan parties, prioritises relief and posts a capital guard when a
rival seat is close. The new rules still resolve allegiance in the existing win step. Build-4
runs the seven individual all-AI games and the three Red led comparisons, and watches Small 2
to +60 in Chrome. It leaves the sweep to build-5. canvas.md contains both verdicts, each map's
motion, Standing and turn-cost readings, and links to five Chrome shots and the full native
reason and loss samples. The all-AI Small 2 page window has no Red freeing. Its first freeing
comes later, as the canvas records. D6 misses the relief rate, the all-civ freeing target,
the strict latest-note sample and the turn-cost target. Goal (AI) meets the stated page and
army-win checks.

The save shape stays at 35. The watched digest pins for small seeds 1–3 at turns 290, 279 and
308 are 85f008acd3c208af, eafda69c415ae350 and 281f5e0426c64d27. The led small seed 2 pin at
turn 300 is fb8922b6be3e60b2, with 1f4bd3cce2349a13 for state alone.

The one foreground engine/check.sh run passes Rust, all five native/Wasm digest comparisons,
the Node and atlas checks, and 32 of 33 Chrome scripts. In the old won.mjs fixture, Blue's army
18 reaches V on the second turn and contests it with Red's army 17. The clan correctly stays
unaligned. The browser fixture now puts Blue's capital on an island in the two cases where its
army is meant to stand elsewhere. The cases that explicitly place Blue at the disputed home
still do so. The focused won.mjs rerun passes all six cases with the original assertions.

## Build-5 — readings on benchmark #653

[readings.md](readings.md) gives the support readings and the 21 led rows with the
benchmark base. Both complete archives from the first build-5 session open and compare
with `sansfiat judge --compare`. The engine is unchanged from build-4.
`node relay/specs/638/page-small2.mjs` passes (after building the page and release CLI).
`python3 -I relay/specs/638/readings.py` passes. The inspector uses the engine's path and
inspect calls in an independent native replay, and checks a reason against the CLI on each
sampled map. The D4 staged page lives in the evidence script to leave engine code and
fixtures untouched.

The previous live route targeted Blue clan 233, ran into Blue's field armies, and lost
most of its warrior before a Stop-button assumption failed. The passing route takes the
same raised warrior home for food, then to Blue clan 284, stopping to forage as needed.
It is a precarious march: the warrior is down to about 0.115 people at the end (the two
Red units total 2.115 people). The page script gives the exact moves, and the two shots
show the arrival and freeing. Selection of a stopped army is checked through inspect
before pressing Stop. No engine patch is needed for this reading.

D6 still misses the defense threshold. Repro with
`sansfiat run --size small --seed 2 --turns 481 --events-json`: Red loses clans 501
(turn 291) and 485 (294) to Gold and clan 461 (428) to Blue. Each has several Red
armies within five turns' walk, yet Red answers none within five turns. The per-loss
readings find 21/58 answers by standing on the freed tile or joining the former civ,
20/58 if the test follows a moving home; canvas's narrower contest-or-rejoin reading
is 19/58. Medium 8 has no freeings in 200 turns, and Red frees no clan in the Small 2
60-turn watch. Every AI civ wins clans by army. The led planner is ahead of idle on
16/21 civs, compared with 13/21 on the base. The three m5 Reach margins shrink.
This is the known D6 shortfall, with more detail for review.

The one foreground `timeout 600 engine/check.sh` completes fmt, clippy, all Rust
tests within their per-file bounds, the web build, five native/Wasm digest comparisons,
Node checks and the atlas. The cold runner reaches the ten-minute timeout in the final
Chrome batch before it prints its table (exit 124). Running that remaining command,
`node engine/www/play/all.mjs`, separately passes all 33 scripts, including won.mjs,
in about 194 seconds. All constituent checks pass. The engine is unchanged in build-5.
