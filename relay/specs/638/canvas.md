# #653 build-4 — AI clan campaigns

## How the planner chooses

A camp weighs the people at each home against the march, the extra turn to take a rival's clan,
and distance from a store. It scores a march already under way more highly, prices actual walks
for a bounded shortlist, and avoids another friendly camp's target. It checks whether a rival
already en route will contest the home and whether the current owner can bring enough strength
there before the second turn. One- and two-person parties can split the work and continue on
their packs when a rival cuts their lines. A larger army needs a line for the same expedition.

A threat to a clan's home can draw an army that will get there by the winning turn. The army
favours more people among the threats it can answer. A recent freeing gets first call on a
relief army if the home can be contested or won back, even if the attacker has already won it.
A separate capital guard stands against nearby rivals while the parties are away. The claim
widens towards aligned homes and active marches to connect supply and protect the clans
already aligned. The ordinary end-of-turn rule resolves every win and freeing.

The shortest-path cache lasts one planning turn. Reachability labels share a land component
between armies, and the shortlist limits the full routes priced per army. The planner uses the
same Raise, Move and feeding orders as a player. It draws no random numbers. The panel keeps
the planner's intention above the field reports for that turn.

## Small 2 in Chrome

I chose Watch at the pick with live.mjs and advanced to turn 341 (+60), including five
batches of ten turns. Blue's army 467 at turn 282 said “marches to win clan 315: 7.8 people,
2 turns away”. It had one warrior, nearly four turns in its pack and a line that carried 0.95
food per turn. I saw the pale clan circle turn blue and the clan panel credit Blue's army
on event turn 282. [At the pick](canvas-shots/315-at-pick.png) · [The army's
plan](canvas-shots/467-to-315.png) · [Blue's clan](canvas-shots/315-blue.png)

Clan 494 split from Blue's clan 300 on event turn 286. Gold's army already stood at the
daughter's home. The feed announced the freeing that turn, and the pale clan panel said one
more turn would make it Gold's. The same army stayed and the panel and circle changed to
Gold on event turn 287. Later in the run, Blue twice freed Gold's clan 502 and Gold won it
back the following turn both times. The armies did less roaming by +60. Red and Gold had
mostly gone to their posts and Blue was still sending an army towards Gold's land. In those
60 turns, the event audit counts army wins for Red, Blue and Gold (6, 8 and 9) and freeings
by Blue and Gold (2 and 3). Red's first freeing comes after the page window, on event turn
373.
[Freed](canvas-shots/494-freed.png) · [Won by Gold](canvas-shots/494-gold.png)

## All-AI games

I ran each map to the pick plus 200 turns with sansfiat run and events JSON, then matched
the wins and freeings against a native turn-by-turn reading. Army motion counts ClanJoined
by Army and ClanFreed. Base motion is the sum of joined and left by land in base.md from
origin/relay/638-base. The base uses its first join as an approximate cutoff.

| Map | Pick | Base motion | Army motion |
|---|---:|---:|---:|
| Small 2 | 281 | 38 | 40 |
| Small 3 | 179 | 57 | 39 |
| Small 6 | 250 | 32 | 93 |
| Small 9 | 249 | 46 | 104 |
| Medium 8 | 280 | 19 | 32 |
| Medium 9 | 294 | 35 | 52 |
| Large 8 | 309 | 43 | 102 |

At each freeing I checked for an army of the former civ within five turns by the cheapest
land path from its then-current tile. That bound includes a possible march past an enemy
and a defender too weak to hold the home. An answer means contesting the home or winning
the clan back by army in the next five turns. The last column is Standing at +200 or the
turn its capital fell. Every survivor wins clans. There are 19 answers among 58 losses with
a defender within the walk bound. [Loss and answer TSV](canvas-answers.tsv)

| Map | Civ | Won | Freed | Lost | Reachable losses | Answered in reach | Standing or fall |
|---|---|---:|---:|---:|---:|---:|---|
| Small 2 | Red 453 | 11 | 3 | 3 | 3 | 0 | 35.7% |
| | Blue 454 | 10 | 4 | 3 | 3 | 1 | 33.3% |
| | Gold 455 | 9 | 3 | 4 | 4 | 2 | 7.7% |
| Small 3 | Red 174 | 15 | 5 | 2 | 2 | 0 | 26.4% |
| | Blue 175 | 14 | 2 | 5 | 4 | 0 | 22.6% |
| | Gold 176 | 3 | 0 | 0 | 0 | 0 | 8.3% |
| Small 6 | Red 410 | 42 | 11 | 9 | 9 | 3 | 38.2% |
| | Blue 411 | 12 | 4 | 0 | 0 | 0 | 18.4% |
| | Gold 412 | 19 | 5 | 11 | 11 | 3 | 21.6% |
| Small 9 | Red 347 | 35 | 12 | 6 | 6 | 5 | 27.8% |
| | Blue 348 | 10 | 0 | 0 | 0 | 0 | 15.3% |
| | Gold 349 | 41 | 6 | 12 | 12 | 4 | Fell +92 |
| Medium 8 | Red 744 | 24 | 0 | 0 | 0 | 0 | 18.1% |
| | Blue 745 | 7 | 0 | 0 | 0 | 0 | 8.7% |
| | Gold 746 | 1 | 0 | 0 | 0 | 0 | 7.1% |
| Medium 9 | Red 590 | 13 | 0 | 0 | 0 | 0 | 10.6% |
| | Blue 591 | 16 | 1 | 1 | 1 | 0 | 19.6% |
| | Gold 592 | 21 | 1 | 1 | 1 | 0 | 22.8% |
| Large 8 | Red 1599 | 27 | 0 | 0 | 0 | 0 | 8.7% |
| | Blue 1600 | 60 | 1 | 1 | 1 | 1 | 18.6% |
| | Gold 1601 | 13 | 1 | 1 | 1 | 0 | Fell +11 |

Small 6 and small 9 see repeat wars over the same homes, which pushes motion above base.
Large 8 has substantial unaligned expansion by Blue, but two freeings in the whole map.
Red's shortest walk from a store to a rival-aligned home at +200 costs at least 21 turns
of labour. On medium 8, the capitals share a land component, but at +200 even the nearest
rival-aligned home costs at least seven turns from any of Gold's stores, eight from Blue's
and nine from Red's. A full pack lasts five turns of eating. Parties have to stop, forage
and find a way home. Merely widening the target radius leaves fronts that the existing
food orders cannot reliably reach. Medium 9's Blue and Gold can reach each other's nearest
homes in four turns of labour at +200, and each frees one. Red's shorter potential march
is seven turns. The walk bound alone also overstates relief options on the small maps,
where a nearby weaker army may retreat before the win step.

## Led games as Red

I ran story reach and judge for each of the three m5 cases. For the other two columns I
used the same pick and ending conditions as led_run, using script::Auto through act,
or ending turns without orders. Each score comes from that game's own ending.

| Map | Reach | AI-led | Idle | Reach minus AI-led | Base Reach minus AI-led |
|---|---:|---:|---:|---:|---:|
| Small 2, +200 | 45.0% | 38.2% | 19.8% | +6.8 pp | +55.7 pp |
| Small 6, +200 | 39.4% | 28.5% | 0.0%, fell +48 | +10.9 pp | +25.0 pp |
| Medium 8, +250 | 22.3% | 18.0% | 10.7% | +4.3 pp | +35.6 pp |

The AI-led civ beats its idle self and the Reach margin shrinks on all three. In an earlier
test without a standing guard Red fell at +78 on small 6. The guard version lasts to the
limit and wins as AI-led Red despite trailing Reach in Standing.

## Reasons at twenty-turn intervals

I sampled every live AI camp at +20, +40 and on through +200. The full sample records each
army, tile, destination and latest note. [Reasons TSV](canvas-reasons.tsv)

“Named” requires the latest
note to identify a clan by number, a rival army, a capital or a post. The remainder include
supply or forage, taking a rival tile, and a deployment order that supersedes the post note.
In particular the strict latest-note target is unmet. The selected army in Chrome shows
that a clan objective survives the line-cut report when the mission continues.

| Map | Named / sampled | Example |
|---|---:|---|
| Small 2 | 110 / 147 | At +20 Gold 468 marches towards its capital to defend clan 196. |
| Small 3 | 102 / 107 | At +60 Red 196 reaches clan 79's home at (-10, 11) after budgeting one turn for 5.5 people. |
| Small 6 | 132 / 148 | At +20 Red 437 arrives at clan 316's home at (-3, 2) for 4.8 people. |
| Small 9 | 96 / 114 | At +60 Red 371 reaches (-6, 11) to take back clan 80 while Gold 479 heads to defend clan 175 at (0, 1). |
| Medium 8 | 46 / 67 | At +80 Red 811 is on the way to clan 495, 7.5 people four turns away. The +20 attempt on Gold's clan 109 does not turn into a freeing. |
| Medium 9 | 104 / 121 | At +40 Gold 603 heads for clan 119. At +20 Red 601 is still committed to clan 147, a 33-turn walk by the cheapest route. The latter is too long for its pack and illustrates a remaining planning weakness. |
| Large 8 | 63 / 92 | At +20 Blue 1619 reaches clan 266's home at (22, -10) for 20.7 people. At +180 Blue 2301 is on its way to defend clan 1815. |

## Turn cost

I ran sansfiat bench --size large 8 --after 50 with the release builds from
origin/relay/638-base, build-3 (b065f73), and this planner. The first readings were
29.151 ms per turn on the base and 29.902 ms before the planner edit. For the final
comparison I alternated the three builds on the same CPU and used the median of
three readings per build, with compiler jobs finished.

| Build | Runs in ms/turn | Median |
|---|---|---:|
| Base | 29.343, 31.113, 30.455 | 30.455 |
| Build-3 | 32.447, 40.872, 31.424 | 32.447 |
| Build-4 | 57.050, 53.318, 53.529 | 53.529 |

The cost target is unmet. The new median is 76% above the benchmark base and 65% above
build-3. This times whole turns, including the marching, fighting and supply of the additional
armies and their planner work.

## Checks

The one foreground engine/check.sh run passed Rust, the five native/Wasm digest comparisons,
the Node and atlas checks, and 32 of 33 Chrome scripts. Its won.mjs failure came from the
planner sending army 18 to V to contest Red army 17 on the winning turn. Both camps stood
there and the clan correctly stayed unaligned. The fixture now isolates Blue's capital in
the cases where its army is meant to stand elsewhere. All six won.mjs cases pass on rerun,
including the staged cases that put Blue at the disputed home. The timing and outcome
assertions are intact. Save version 35 still describes the same save shape.

## Verdicts

- **D6 — not met.** Armies use the rule, every surviving civ wins on all seven maps and
  the three led comparisons meet the target. The reachable-loss answer rate is 19/58,
  and several survivors never free a clan. The farthest maps and the strict note samples
  miss the targets above.
- **Goal (AI) — met.** An AI warrior wins the unaligned home on arrival. Clan 494 changes
  from Blue to pale to Gold on successive turns and shows the same panel and feed words as
  a led army's win. An AI army also returns to a freed clan and wins it back by standing
  on its home, as Gold does at clan 502. Every retro map has army wins.
