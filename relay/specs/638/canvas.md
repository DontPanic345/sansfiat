# #638 build-4 · The AI wins and defends clans

The planner gives separate clan homes to its armies. It scores homes by the clan's people, the route's march time, the extra turn to free a rival clan, and distance from the army's store. It uses a short list for exact route checks and keeps a party on a home through the second turn when it has just freed the clan. A rival already on its way changes the value of a march. The planner checks strength at the home, screens nearby rival reinforcements for a two-turn occupation, and gives reachable threatened or recently freed home sites priority.

The first army covers threats to the claim and can take an exposed capital. When parties are out and it has no such target, it guards the capital. The levy and reserve checks govern every raise. While there are targets near the capital, it can send up to three separate parties once the first army reaches party size. Away from rival capitals and incursions, the main army stays at party size. The claim still widens toward clan homes, supporting the supply line and the alignment of clans already won. The claim never joins a clan. Clan planning uses ordinary orders and draws no random numbers.

The planner remembers the former owner from the latest recent freeing event. A former owner can prioritize recovery while the clan remains unaligned. No state fields or save schema change, so version 35 stands and the digest pins move.

## Watched games

Each game runs with all civs on the AI through pick +200 using `sansfiat run --seed N --size S --turns PICK+200 --events-json`. W counts army joins, F counts freeings by that civ, and R counts army joins that restore the clan to its former civ following a freeing. R is part of W. L counts freeings suffered. The claim motion column comes from [base.md](base.md) on `origin/relay/638-base` and adds the land joins and leaves.

A dagger marks a civ eliminated by +200. Each civ cell gives its ID and W / F / R / L / R≤5,
where R≤5 is the subset of recoveries within five turns of the freeing, with no intervening join.
Interceptions that prevent a freeing do not appear in those columns.

| Map | Pick | Red | Blue | Gold | Army motion / base claim motion |
|---|---:|---|---|---|---:|
| small 2 | 281 | 453 · 20 / 8 / 0 / 6 / 0 | 454 † · 16 / 5 / 7 / 21 / 7 | 455 · 47 / 25 / 2 / 11 / 2 | 121 / 38 |
| small 3 | 179 | 174 † · 24 / 2 / 10 / 12 / 10 | 175 · 23 / 9 / 1 / 5 / 1 | 176 · 13 / 11 / 2 / 5 / 2 | 82 / 57 |
| small 6 | 250 | 410 · 56 / 32 / 14 / 38 / 13 | 411 · 46 / 30 / 15 / 26 / 14 | 412 · 17 / 8 / 2 / 6 / 1 | 189 / 32 |
| small 9 | 249 | 347 · 44 / 27 / 5 / 11 / 5 | 348 · 15 / 0 / 0 / 0 / 0 | 349 † · 29 / 11 / 15 / 27 / 13 | 126 / 46 |
| medium 8 | 280 | 744 · 17 / 0 / 0 / 0 / 0 | 745 · 7 / 0 / 0 / 0 / 0 | 746 · 1 / 0 / 0 / 0 / 0 | 25 / 19 |
| medium 9 | 294 | 590 · 13 / 0 / 0 / 0 / 0 | 591 · 11 / 1 / 0 / 1 / 0 | 592 · 20 / 1 / 0 / 1 / 0 | 46 / 35 |
| large 8 | 309 | 1599 · 30 / 0 / 0 / 0 / 0 | 1600 · 67 / 17 / 3 / 3 / 2 | 1601 † · 7 / 3 / 7 / 17 / 7 | 124 / 43 |

Every surviving civ wins at least one clan by army. The universal freeing and recovery
target is unmet. Medium 8 has no freeings, medium 9 has two and neither clan is
recovered by its former civ, and small 9 Blue neither frees nor loses a clan. On the
small maps army motion ranges from 82 to 189 changes, compared with 32 to 57 claim
changes on the base. Large 8 records 124 versus 43. The medium maps
are close to base at 25 versus 19 and 46 versus 35. Repeated action at the same home contributes to that turnover.

Medium 8 Red accounts for 40 of 41 sampled armies. Blue appears once and Gold
never appears in those samples. Red raises 55 camps and records 52 starvation
events. On medium 9, Gold targets clan 263 after Blue frees it at turn 444. Army
1036 has the recovery order at +160 but is hungry and marching home by +180.
Blue wins the clan on turn 470. The recovery order alone does not get an army
to the home with enough food.

## Army reasons every 20 turns

Sampled the last note of every live army from +20 through +200 in a deterministic
watched run for each map. The exceptions column counts notes containing none of
`clan`, `rival army`, `capital` or `post`. Other turn steps can add later notes
about arrival, foraging, supply cuts or hunger, and the planner itself sometimes
says only that an army marches home. The latest-note target is unmet. The examples
below match the march destinations in the sampled state.

| Map | Samples | Exceptions | Example latest reason |
|---|---:|---:|---|
| small 2 | 70 | 34 | +120, army 467 · intercepts a rival at clan 462 at (3, -3) |
| small 3 | 30 | 14 | +20, army 182 · marches to free an exposed rival clan 188 at (-5, -1) |
| small 6 | 90 | 40 | +140, army 417 · intercepts a rival at clan 110 at (4, -7) |
| small 9 | 81 | 30 | +180, army 665 · intercepts a rival at clan 68 at (3, -1) |
| medium 8 | 41 | 13 | +20, army 800 · marches to win clan 495 at (4, 5) |
| medium 9 | 98 | 36 | +160, army 1036 · wins back its freed clan 263 at (-16, 9) |
| large 8 | 60 | 20 | +20, army 1720 · marches to win clan 108 at (-4, 25) |

## Small 2 in Chrome

Both build-4 sessions opened `www/play/live.mjs start '?size=small&seed=2&run=1'`, pressed **Watch all three** at the pick, and ended six batches of ten turns. The [pick](canvas-small2-pick.png) and [+60](canvas-small2-plus60.png) show the pale sites gaining Red cloth across the western ridges and the northern corridor, Blue cloth around the eastern basin, and Gold cloth on both sides of the southern strait. The feed identifies Blue's army winning clan 330 on turn 290 and Red's winning clan 56 on turn 310. Gold's army frees clan 529 from Red at (-10, 0) on 319 and wins it on 320. In the replay, Red's selected army 585 at turn 341 says “marches to free an exposed rival clan 282 at (0, 2)” in its reasons. Its pack held only 0.21 food and its line carried 0.53 a turn, showing how tenuous the longer walks can be. The staged `node www/play/won.mjs` page proof also passes on this build.

The event log for those same 60 turns records army wins for Red, Blue and Gold (16, 4 and 14)
and freeings for Blue and Gold (1 and 6). Red's planned march at +60 precedes its first
freeing. The page's 60-turn reading therefore shows army wins for all three and freeings
for two.

## Red led three ways

Run `sansfiat story reach --size S --seed N --civ 1 --turns 0 --save FILE` and
`sansfiat judge FILE`. For AI-led, choose the same civ at the pick, call
`script::Auto::orders` before each `EndTurn` and read Standing at `Phase::Over`.
The idle reading comes from the judge. The margins are percentage points.

| Map | Reach | AI-led | Idle | Reach lead | Base Reach lead | Both targets |
|---|---:|---:|---:|---:|---:|---|
| small 2 | 41.7% | 39.1% | 27.8% | 2.6 | 55.7 | Met |
| small 6 | 42.2% | 0.0% | 0.0% | 42.2 | 25.0 | Not met |
| medium 8 | 22.2% | 15.1% | 10.7% | 7.1 | 35.6 | Met |

Red's capital falls at +76 on small 6 when led by Auto. The Reach script keeps
its capital and wins at +200. The watched Red survives that map and reaches 34.2%.
The watched result and the AI-led result come from different order timings:
the player script issues its orders before `EndTurn`, and the watched planner
runs in the turn's AI step.

## Turn cost

Release binaries, `sansfiat bench --size large 8 --after 50`, pinned to the same
core. The follow-up pair was 36.388 ms/turn on `origin/relay/638-base` and
37.398 ms/turn on the canvas (+2.8%, about 1 ms/turn). Earlier reads during
parallel builds varied from 74.306 to 123.863 ms/turn on the base and 80.776 to
83.215 ms/turn on the canvas. The comparison times the entire turn and includes
the work of the additional armies.

## Owner lines

- **D6 · Not met.** The planner uses the army rule, and the staged tests exercise
  distinct clan targets, the occupation hold and a return to a freed clan. Watched
  armies win on every map, but the universal freeing and recovery target,
  the latest-note target and both small 6 led comparisons miss.
- **Goal (AI) · Met.** Every surviving civ wins by standing an army on the clan
  home, and former owners recover clans by the same rule. Chrome shows the clan
  colours and feed changing with the army wins and the two-turn takeover.

The order-log test uses small seed 4. Against the clan planner, seed 2 no longer
produces a legal Zone order in the scripted game. Seed 4 exercises every existing
order assertion. The determinism test and the cross-build led comparison still
use seed 2.

The army page fixture holds a two-warrior rival at E with its planner off.
The skirmish feed can list the holder first, so the script checks both civ
fields and still requires the marching army on the fight tile, the feed click
and the army's fighting panel and reasons.

## Verification

The single foreground `engine/check.sh` run stopped at the seed-2 order-log
fixture. The replacement fixture passes both script tests. Formatting, Clippy
and the remaining native tests pass. The Wasm build and all five native/Wasm
digest comparisons pass, as do the Node data, map and atlas checks. The Chrome
suite passed 32 of 33 scripts and identified the army fixture above. The updated
army script passes separately, with the skirmish at turn 2.
