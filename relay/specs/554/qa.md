# #554 QA

Branch `relay/554` at 9831762, control `main` at 263a1d2 (built in `/tmp/main`), and the branch with trade off.

## Verdicts

| Line | Verdict | Evidence |
|---|---|---|
| Goal | met | `qa/watch.txt`: on 7 maps × 300 turns, ~89-99% of route-turns offer wares, nearly all of those gain goods, rows balance to 1e-13, 7 cuts on small 2/6/9. No full-time trader on any map; the stage shows one. |
| D1 | met | `qa/watch.txt`: 0 duplicate rows, every trader with a load has rows at both markets (no misses where both cleared); `markets/clearing.rs` is the one clearing. |
| D2 | partly | Shares do move with returns, but a route whose trips carry nothing can grow: medium 9 clan 100, turns 327-340, 20% → 45% of days with realised 0 (bug 1). |
| D3 | met | Real cuts on small 2 (+59), 6 (+200..261), 9 (+36, +51); page small 9 turn 284 matches the CLI; `core/tests/trading.rs` 13 pass (cut with and without the claim, the line's stoppers). |
| D4 | met | `qa/watch.txt`: 0 traders whose second market is their festival or whose pair starts elsewhere; no second ordinary attendance (`a_visit_is_no_attendance…`). Ledger line is the review's. |
| AC1 | met | `qa/flow.mjs`, small 9 turn 284: clan 417's route from tile 539 to 324, marks move between clock 1000 and 1400 (`qa/flow-*.png`). Flow off: build-3's replay, not rerun. |
| AC2 | met | Page: clan 417 cut at (2, 7) by Red, `qa/open-284.png`, `qa/cut-285.png` (a real AI claim, not a led one); stages `stage_list` pass; rows balance. |
| AC3 | met | `qa/sweep-routes.json`: salt 3.86 vs 3.01 steps (farther on 7 of 7), obsidian 3.52 vs 3.19 (farther on 4, two of them barely; level on 1; nearer on 2), crossing 3.48% vs 0.43% (+200: 2.46% vs 0.06%). Holds on 30 untuned seeds (`qa/wide-*.txt`). |

## Checklist (set before the runs)

### Goal
> A clan's days split into named jobs, and trading is one of them: a route between two markets that carries the clan's spare wares out and what it values more back, and produces nothing. A clan that trades with all its people is a trader. A rival's land across its route cuts it, as it cuts a line.

| Claim | Number accepted | Holds / fails looks like | Proving step | Put off |
|---|---|---|---|---|
| Days split into named jobs, trade one | `worked` names Trade; job days sum within the clan's labour on every clan-turn sampled | sum ≤ people × work / sum exceeds it | `qa/watch.py` over `inspect`, small 2 and medium 9 | - |
| Route carries spare wares out, something valued more back | ≥90% of turns with an offer bring something back; offer never leaves less than the household keeps | back > 0 of another good / empty or same goods only | same | - |
| Produces nothing | every clearing balances good by good (error < 1e-6) on every sampled clearing | sum of rows' net = 0 / not | same, `cleared` rows | - |
| A clan with all its people trading is a trader | at least one full-time clan on a real map, or the stage shows it | `trader: true` / never | watch both maps; stage | build-5: "No full-time trader on a real map" |
| Rival land across the route cuts it | a cut on a real map with tile and civ | `route_end.why = cut` / route goes on over rival land | watch; led claim | - |

### D1
> The clearing builds every row one way: one row per owner, with what it brought, what it kept and its worth. A clan is listed in every market its routes reach, so a trader sits in two (`relay/retro/m5/architecture.md` §4.3). The clearing moves to its own file.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| One row per owner with brought, kept, worth | 0 duplicate (market, owner) rows | unique / duplicated | `qa/watch.py` | - |
| A trader sits in two markets | every trading clan with days > 0 has a row at home and at the far market | 2 rows / 1 or 3 | same | - |
| Clearing in its own file | `markets/clearing.rs` holds it; no second clearing elsewhere | one `clear(` caller path | read code | - |

### D2
> Trading is a row in the jobs table. Its share follows what the route returns a day, like any job.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| A row in the jobs table | `jobs.rs` row `Trade` | - | read code | - |
| Share follows the return a day | on real maps, share rises more often after high returns than low; losing routes are dropped or shrunk within 3 turns | correlation / share moves against return, or losing routes kept | `qa/watch.py` | build-4: realised food negative (before glaze) |

### D3
> A route is cut as a line is, by a rival's land across it.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| Cut by a rival's land across it | claim across the only way ends the route that turn; with a way round within reach it does not | cut / walks over rival land | led claim on small 2; scan of real games for a path crossing rival land | - |
| As a line | rival-held ground and rival market treated as a line treats them | same rule | read `near` against `line::may_cross` | - |

### D4
> A clan's second festival is a trading route. This ends `goods.md`'s #356 clause that clans don't walk to a second festival. The review rewrites that line.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| The second festival is a trading route | 0 clans attend two ordinary festivals; every second market is reached by `trading` | one `market`, one `trading.market` ≠ it | `qa/watch.py` | the ledger line is the review's |

### AC1
> On the page, the flow layer draws a trading clan's route between two markets, and goods move along it.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| Route drawn between the two markets | ends are the two market tiles | path ends on both / elsewhere, or missing | page via `live.mjs` / replay.mjs, shots | - |
| Goods move along it | two clock samples differ | marks move / static | two shots | - |

### AC2
> On the page and in a stage test, a rival's land across a route cuts it, and trading makes no goods.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| Page: a claim cuts a route | cut at the turn of the claim, control open | feed item and cross / goes on | page, led Gold | - |
| Stage: cut | stage passes, and fails without the rival's claim | - | `cargo test` stage, mutate | - |
| Page: no goods made | rows balance on the page's clearing | - | page inspect | build-1: "stage and page not met yet" |
| Stage: no goods made | stage holds no harvest and conservation | - | read stage JSON and run | - |

### AC3
> In the sweep, against the control with trade off, goods are found further from their source at +200, and a larger share of trades cross from one market to another (motion). On main, 2 civ stores hold salt or obsidian, 7 armies carry obsidian, and 21 army-turns in 1,400 are fed at a foreign market.

| Claim | Number | Holds / fails | Proving step | Put off |
|---|---|---|---|---|
| Salt further from source at +200 | equal-map mean above control, on ≥4 of 7 maps | - | `sweep --judge --json` on the tuned engine | build-5: "Not read" |
| Obsidian further | same | - | same | build-4: flat; build-5: "obsidian was flat" |
| Larger share of crossing trades | pooled share above control over watch and at +200 | - | same | - |

## What the proving steps showed

- `qa/watch.rs` → `qa/watch.txt`: per map, trade on against off, 300 turns. Starving clan-turns on/off: small 2 5.71/4.86, small 3 3.27/4.06, small 6 5.38/6.02, small 9 5.78/4.27, medium 8 4.68/3.63, medium 9 4.49/4.33, large 8 4.43/3.63. Max share 0.35-0.50.
- `qa/wide.rs` → `qa/wide-small.txt` (seeds 100-123), `qa/wide-medium.txt` (100-105), 200 turns: salt farther on 25 of 30, obsidian on 19 of 30, crossing higher on 30 of 30, starving higher on 24 of 30 (+0.7 points).
- `sweep --judge` on the tuned engine: routes begun 5,328, closed spells 5,247 totalling 9,921 turns (1.9 each), ended unprofitable 3,905; no panics. Clans joined 487 against 592, a count the wide runs don't bear out.
- `qa/prices.rs` → `qa/prices.txt`: traders paying days and offering nothing, and market prices past 100x.
- Parity: `--no-trade` digests equal main's at turn 400 on small 6, medium 9, large 8.
- `run` to 800 turns on small 201, medium 202, large 203: no panic.

## The two games

**Feature, small 2, Gold** (`qa/feature-small-2.json`, `qa/feature-judge.txt`): Standing at +100 20.7% (rank 3); every civ on the AI 11.1%; idle 8.5%. The player saw its clans take up and drop routes but never claimed or held ground, so never reached the cut; no order touches trade. Standing came from walking single warriors onto clan homes.

Judge findings:
- no choice: trade gives the player no order; the only lever is the claim.
- reason: nothing found beyond what the notes say they could not tell (which clans hold a route).
- no result: not established for the gifts at turns 298, 362, 373.
- idle: 71 of 100 turns without an order, mostly marches (longest run 7).
- missed line: no claim across a rival route in 100 turns, the piece's one lever.
- refusals: turns 312 (raise, empty store), 357, 368.
- never tried: claim, scout, zone, pillage, forage and supply switches.

**General, medium 9, Gold** (`qa/general-medium-9.json`, `qa/general-judge.txt`): 25.5% (rank 1); AI 8.5%; idle 4.7%. A script chose most orders after turn 310, so its notes are weak evidence.

Judge findings:
- no choice: nothing found.
- reason: turns 310-394, notes are templated.
- no result: nothing established.
- idle: nothing found (longest run 3).
- missed line: the gift once (turn 307), never the claim or guard.
- One-warrior armies won dozens of clans and no AI army answered (10 armies surrendered in the game). This repeats the open idea on lone parties and is not reported again.
- never tried: claim, guard, scout, zone, pillage.

## The page

Small 9 watched: `lead watch`, `end 35`, select clan 417, `end 1`. The panel, the route and the cut agreed with `sansfiat inspect` on the saved game (every field equal). Screenshots `qa/open-284.png`, `qa/cut-285.png`, `qa/flow-1000.png`, `qa/flow-1400.png`. No page errors. The Tests page's staged cut and full share were not replayed by hand; the stages ran natively.

## Bugs, most serious first

1. **A route that carries nothing keeps and grows its share** (D2). medium 9, clan 100: `run --size medium --seed 9 --turns 600 --save f`; `inspect f '#100' --turn 327..340`. An empty trip sets `paid` to the days and `full` to 0.02, so `learned` reads `rate × days`, which grows with the share. Branch only.
2. **A visiting trader can wreck a market's prices.** Same save, `inspect f '#350' --turn 296` then `297`: obsidian 3.0 → 26,668, salt 0.004 → 1e-12, after clans 387 and 400 offered about 4e-10 obsidian. `qa/prices.txt`: obsidian past 100x in 496 market-turns against 5 with trade off (medium 9), 1,026 against 11 (large 8). The salt floor alone happens on main too. Starting every re-clearing from the market's own prices only halves it (tried and reverted), so the trimmed trace load itself has to go.
3. **Traders walk with nothing** (Goal). medium 9: 239 of 2,126 route-turns pay days and offer nothing; about half because the household keeps every ware the route was chosen for, the rest because `clear_within` trims a load to nothing when the return is too heavy. `qa/prices.txt`.
4. **Trading raises starvation**: see the table above; an `ask`.
5. **Trading is a brief errand**: 1.9 turns a route, no full-time trader; an `ask`.

Seen, not reported: a dropped route's reason reads "no longer adds to what the land feeds" when its wares have simply run out; `it expects 0.0 food` is a rounding of a few hundredths; army packs above capacity after losses (the feature player's report, unchecked against main).
