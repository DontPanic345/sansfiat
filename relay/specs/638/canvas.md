# #638 build-4 planner readings

Armies give priority to food, the capital and clan defence. A threatened home is worth answering
when an army can get there before the clan joins and is strong enough to contest it. The previous
owner of a freed clan comes from the freeing event. When the home opens, the planner can send an
army back even if the clan is unaligned. Defence ranks reachable homes by people first.

For expansion, the planner prices people against the walk and the extra turn at an aligned home.
It favours homes near a store and gives extra weight to a race it can win. It checks the actual
paths of the five leading prospects and rejects a hostile home when a rival is in position to
answer. A civ with the levy and provisions for more mouths can field three separate armies.
Each gets its own clan destination. The first can still grow into a larger army if there is
fighting near home. The claim extends towards aligned clans, where taking and keeping land can
serve supply. The planner still pursues nearby capitals it outweighs and can raid when it has
no clan mission.

Planner reasons sit above the same turn's marching, combat and supply messages in the army
panel. The army's state and turn events remain visible with the reason. The CLI adds
`story auto` and `story idle` as playable saves for individual controls.

## All on the AI

One `sansfiat run --seed N --size S --turns PICK+200 --events-json` per map. Counts start at the
pick. The three figures per civ are **army wins / clans freed / clans lost to freeing**.
The motion columns count army wins and freeings here, and land joins and leaves in the
`origin/relay/638-base` reading in [base.md](base.md).

| Map | Pick | Red | Blue | Gold | Army motion | Base land motion |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Small 2 | 281 | 22 / 2 / 7 | 16 / 1 / 3 | 21 / 8 / 1 | 70 | 38 |
| Small 3 | 179 | 23 / 8 / 1 | 18 / 1 / 8 | 0 / 0 / 0 (fell at +8) | 50 | 57 |
| Small 6 | 250 | 14 / 1 / 1 | 16 / 1 / 1 | 33 / 0 / 0 | 65 | 32 |
| Small 9 | 249 | 34 / 12 / 8 | 12 / 0 / 0 | 46 / 8 / 12 (fell at +127) | 112 | 46 |
| Medium 8 | 280 | 25 / 0 / 0 | 7 / 0 / 0 | 1 / 0 / 0 | 33 | 19 |
| Medium 9 | 294 | 22 / 0 / 0 | 17 / 0 / 1 | 22 / 1 / 0 | 62 | 35 |
| Large 8 | 309 | 36 / 0 / 0 | 61 / 20 / 17 | 28 / 17 / 20 | 162 | 43 |

Every surviving civ wins by army. The motion is roughly twice the base on several maps and
nearly four times the base on large 8. The all-civ freeing and defence target falls short.
On medium 8, even with river crossing charges ignored, the cheapest march from a capital to
an aligned rival home at the pick costs at least 36 days. An army has 3.5 days per turn and
a full pack holds five turns of food. Near-home wins are safer with the six-turn planning
horizon. On large 8 Red's closest rival home at the pick costs 82 days of walking even
before river crossings. Blue and Gold begin much nearer each other and trade losses while
Red goes for unaligned clans. Small 6 and small 9 also each have a civ that expands without
freeing a rival. The changes show where this planner reaches the frontier under the current
rules.

## Five-turn answers

At each freeing, check whether an army of the previous owner has a path of at most five turns
to the home, using the march rule and crediting already banked labour for a continuing march.
Over the following five turns, count an answer if an army of the old owner contests the home
with a rival army or wins the clan back. The table gives answers among reachable losses per
civ. One loss lands too late for the full observation window.

| Map | Red | Blue | Gold | Late losses outside the window |
| --- | ---: | ---: | ---: | ---: |
| Small 2 | 0 / 6 | 1 / 3 | 0 / 1 | 0 |
| Small 3 | 0 / 1 | 2 / 8 | 0 / 0 | 0 |
| Small 6 | 0 / 1 | 1 / 1 | 0 / 0 | 0 |
| Small 9 | 0 / 8 | 0 / 0 | 2 / 12 | 0 |
| Medium 8 | 0 / 0 | 0 / 0 | 0 / 0 | 0 |
| Medium 9 | 0 / 0 | 0 / 1 | 0 / 0 | 0 |
| Large 8 | 0 / 0 | 5 / 16 | 3 / 20 | 1 |

The old owner answers 14 of 78 reachable losses within five turns. A path of five turns can
still arrive after the rival finishes the win on its second turn. Strength, a contested
route, and an army's ability to stay fed also constrain which fights the planner takes.
The built planner test proves the timely case and the return to a freed home once it opens.

## Red led on the three m5 maps

`story reach` and `story auto` save each game separately. `judge FILE` gives the final Standing
beside idle and all-AI controls. The medium game ends at +250. At +200, Reach is at 23.8% and
AI-led Red is at 16.3%. The base columns use the m5 retro figures in the brief.

| Map | End | Reach | AI-led | Idle | All AI | Reach lead | Base Reach / AI and lead |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| Small 2 | +200 | 42.4% | 42.6% | 25.1% | 43.4% | −0.2 pp | 89.5% / 33.8%, 55.7 pp |
| Small 6 | +200 | 46.1% | 32.9% | 0.0% | 25.8% | 13.2 pp | 51.7% / 26.7%, 25.0 pp |
| Medium 8 | +250 | 24.0% | 16.5% | 10.7% | 18.1% | 7.5 pp | 51.9% / 16.3%, 35.6 pp |

AI-led Red finishes above idle and the Reach gap shrinks in all three games. Red is first in
all six led games. The idle Red capital falls on small 6.

## Reasons

Read the latest note of every camp at +20, +40 and every twenty turns through +200.
The columns classify that line by the plan it describes.

| Map | Camps sampled | Clan mission | Rival army | Capital | Post |
| --- | ---: | ---: | ---: | ---: | ---: |
| Small 2 | 86 | 25 | 5 | 9 | 47 |
| Small 3 | 48 | 12 | 3 | 6 | 27 |
| Small 6 | 69 | 10 | 0 | 16 | 43 |
| Small 9 | 73 | 16 | 2 | 11 | 44 |
| Medium 8 | 38 | 25 | 0 | 0 | 13 |
| Medium 9 | 88 | 39 | 0 | 1 | 48 |
| Large 8 | 78 | 17 | 5 | 14 | 42 |

In small 2 at +20, Red army 466 is at (-1, -6), headed to clan 122 at (0, -5).
At +180, Red army 707 is headed to clan 761 at (1, -1) to intercept rival army 600.
In small 9 at +60, army 356 is headed for Red's freed clan 330 at (-7, 11).
In medium 8 at +40, Red army 755 names clan 495 at (4, 5) and heads west from (11, 6).
The target in 143 of 144 clan mission notes is the camp's home or current destination.
The exception is large 8 at +60. Gold's plan for clan 391 is still visible after the army
loses its march order when Blue forces a retreat at (20, -7).

## Watched on the page

`www/play/live.mjs start "?size=small&seed=2&run=1"`, then `lead watch` and six `end 10` calls.
The [pick](canvas/pick.png), [+20](canvas/plus20.png) and [+60](canvas/plus60.png) show red
clan cloth spreading along the northwest coast and towards the centre, Blue reaching out
east and south, and Gold filling the southwest. At turn 301 the feed reports clan 386 at
(-2, -1) joining Red by army. Inspect at +60 confirms Red still owns it. Gold also wins
clan 533 at turn 300. By +60, Red, Blue and Gold have won 21, 12 and 19 clans respectively.
Gold frees five by then. Red and Blue first free rival clans later in the run.

Selecting Gold army 591 at +60 shows “frees and wins clan 435 at (-6, -4): there's time
to hold its home” above the food line and the march. It has just won clan 628 by holding
its freed home. `won.mjs` also passes the player march, pale freed state, one-turn follow-up,
zone, contested home, scout and loss-alert checks.


## Owner lines

| Line | Verdict | Reading |
| --- | --- | --- |
| D6 | Not met | Every surviving civ wins clans by army and the three comparisons beat idle and narrow the Reach gap. Only 14 of 78 reachable losses receive an answer within five turns. The watched game has one freeing civ by +60. |
| Goal (AI) | Met | Every map has army wins. The planner tests give distinct marches, intercept a threat to a clan and send an army back to a freed home. The watched page shows the same army-win rule and explains the AI's orders. |

## Runtime and checks

`sansfiat bench --size large 8 --after 50`, alternating the build-3 and final build-4 release
binaries after the tests finish:

| Build | Run 1 (ms/turn) | Run 2 (ms/turn) | Mean (ms/turn) |
| --- | ---: | ---: | ---: |
| Before | 29.601 | 29.583 | 29.592 |
| After | 30.890 | 30.834 | 30.862 |

The 50 post-pick turns cost 4.3% more overall. The benchmark measures the whole turn,
including the extra armies and their effects on the rest of the game.

`timeout 600 engine/check.sh` passes, with all 33 browser scripts and five native/Wasm digest
traces. The save format stays at 35 and four digest pins move.
