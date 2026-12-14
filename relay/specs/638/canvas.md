# #638 build-4 (canvas): the AI wins and defends clans

The planner (`core/src/units/ai.rs`, the clan part in `core/src/units/ai_clans.rs`, its numbers in
`PLAN`, `core/src/data/units.rs`) plays by the rule that an army standing alone on a clan's home
wins it. This file is what I chose, why, and the readings map by map.

## What the AI does now

A civ keeps **its first army** (`units::camp`, the lowest id) and up to `PLAN.parties` (3)
**parties** besides it.

- **The first army holds the capital.** A new need, second after feeding it: while a rival army is
  within `PLAN.watch` (8) steps of the capital, and no other army of the civ stands on it, it stands
  on the capital. When that rival army is the only one in range and it outweighs it by `PLAN.edge`,
  it marches on it. Otherwise it does what it did before: holds the land, takes a capital it
  outweighs, raids, and stands at its post.
- **Targets.** Every turn, `ai_clans::targets` reads each clan home on land within
  `PLAN.clan_reach` (14) steps of one of the civ's stores where an army of its would gain something.
  Each home gets an aim from the clan there worth the most:
  - **Win:** an unaligned clan with no rival army on its home. Weight 1.
  - **Back:** a clan a rival freed, won before that rival's second turn. Weight `PLAN.back` (2).
  - **Hold:** a clan the civ freed itself; one more turn makes it its own. Weight `PLAN.back`.
  - **Free:** a rival's clan within `PLAN.free_reach` (7) steps of a store, with none of that
    rival's armies within `PLAN.answer` (5) steps, so the rival can't come back within the two
    turns. Weight `PLAN.free` (1), and one turn more on the walk.
  - **Defend:** its own clan with a rival army on its home or marching to it. Weight
    `PLAN.defend` (2).

  A home's worth is the people of its clans times their weights. Unaligned clans under a rival
  army that didn't free them are left: that rival wins them this turn.
- **Assignment.** `ai_clans::assign` scores each pairing of party and home as worth ÷ (1 + steps
  to it + `PLAN.far` (0.5) × its steps from the nearest store), times `PLAN.keep` (1.5) for the
  home the party is already marching to. It takes pairs best first, one party to a home. A party
  goes only where:
  - it can walk within `PLAN.walk` (5) turns, about a pack (a bounded cost flood, cached for the
    turn in `Paths`);
  - its strength is `PLAN.edge` times the rival armies' there, or `PLAN.contest` (1) times on a
    Defend or Back home. A shared home aligns nobody, so matching the rival is enough to stop it.
- **Raising.** Once the first army has `PLAN.guard` (3) people, or its cap if that is smaller, a
  new party of one warrior is raised at the store nearest the best open target. It needs:
  - a home worth `PLAN.worth` (3) that no party goes to;
  - one warrior strong enough for it, within a walk of that store;
  - the levy and the store to feed one more (`feeds_one_more`).

  One raise a turn. Raising is Standing-neutral; a party of one lives off the land.
- **A party's turn** (`ai_clans::send`): fed first (`feed`, the old step 1 of `direct`), except
  that a hungry party nearer its clan than its store presses on. Then it goes to its home, or stands
  on it. A party with no target goes home to its store and disbands, so it eats from the levy no
  more.
- **Notes.** Every party note names the clan, its home, its people and why: "goes to clan 462's
  home at (3, -3) to free it from Blue: 11 people, no army of Blue near"; "stands on clan 519's home
  at (-6, 6): it freed it, one more turn makes its 3 people its own"; "goes to clan 291's home at
  (-11, 9) to stand against Gold's army: 4 people of its own". Feeding notes name the store and the
  clan it is bound for: "its pack is low: it halts to live off the land on its way to clan 222's
  home at (5, -10)"; "hungry: it marches home to its capital, then on to clan …".
- **The claim** is unchanged. `claim_plan` still widens towards clans' homes. That no longer wins
  them, but the land still feeds the lines and the levy, so I left what it aims at alone.

The planner draws no random numbers and gives no order the player lacks (Raise, Move, Disband,
Forage, Pillage, Zone, Claim, Gift).

## What I tried and why these numbers

The readings below were single games, compared by tuning a temporary environment override that is
gone now:

- **Parties at all.** Before this step the AI kept one army. On small 2 it made 37 army changes
  and on medium 8 it made 7. With parties the AI civs win 20 to 100 clans a map.
- **The capital watch** (none, then 5, then 8). Without it, the AI-led Red's first army chased a
  Blue army off its capital on small 6. A one-warrior Blue party walked in, and the capital fell at
  +10. With 5 steps it still fell at +77. At 8, no AI-led civ's capital fell on any map.
- **The walk** (none, then 5 turns). Without it, Gold on medium 9 sent party after party for 160
  turns to a 43-person clan 14 steps away, and each starved on the way. Medium 8 Red raised 55
  parties and starved 65 warriors. With the 5-turn walk it raised 7 and won more (59 against 32).
- **`free_reach` 7 against 14** halved the churn on small 2 (338 changes down to 189) and small 6
  (249 down to 136). Freeing stayed where rivals live close together, on the small maps.
- **`contest` 1 against 1.5.** At 1.5 a party of one never answered a rival's one. 0.6 was no
  better than 1.
- **`keep` 1.5.** Without it, on the page I watched Red's party 561 turn from clan 579 to clan 462
  mid-march. With it, the total of clans won changed little (753 against 774 over the seven maps),
  and the AI-led Standing was the same or better on the three key maps.

## Readings

All on the build-4 commit's binary (`cargo build --release -p sansfiat`).

### All on the AI, 200 turns past the pick

`sansfiat run --seed N --size S --turns PICK+200 --events-json`, read by `canvas-read.py`. In the
table:

- **won**: clans joined by army. **Of them won back**: clans won back after a rival freed them.
- **freed**: rivals' clans this civ freed.
- **lost to a freeing**: this civ's clans a rival freed. Of those, **answered** were won back and
  **taken by the freer** went to the rival.
- **starved warriors** and **parties raised** are counts of events.
- The changes after each map are the army joins plus the freeings.

The base's claim motion was 19 to 57 changes a game (`base.md`). Before this step, today's AI made
4 to 37 army changes on these maps (small 2 37, small 3 12, small 6 4, small 9 14, medium 8 7,
medium 9 4, large 8 23).

| map | civ | won | of them won back | freed | lost to a freeing | answered | taken by the freer | starved warriors | parties raised |
|---|---|---|---|---|---|---|---|---|---|
| small2 (229 changes) | Red | 68 | 9 | 36 | 31 | 9 | 21 | 30 | 35 |
| small2 (229 changes) | Blue | 21 | 0 | 10 | 29 | 0 | 22 | 14 | 7 |
| small2 (229 changes) | Gold | 58 | 6 | 36 | 22 | 6 | 12 | 18 | 32 |
| small3 (90 changes) | Red | 38 | 6 | 13 | 15 | 6 | 8 | 10 | 16 |
| small3 (90 changes) | Blue | 23 | 6 | 14 | 13 | 6 | 6 | 1 | 6 |
| small3 (90 changes) | Gold (capital fell) | 1 | 0 | 1 | 0 | 0 | 0 | 0 | 1 |
| small6 (124 changes) | Red | 26 | 3 | 6 | 11 | 3 | 7 | 6 | 8 |
| small6 (124 changes) | Blue | 37 | 0 | 16 | 4 | 0 | 4 | 5 | 11 |
| small6 (124 changes) | Gold | 32 | 0 | 7 | 14 | 0 | 12 | 39 | 14 |
| small9 (131 changes) | Red | 82 | 8 | 13 | 10 | 8 | 2 | 26 | 24 |
| small9 (131 changes) | Blue | 23 | 0 | 0 | 0 | 0 | 0 | 55 | 6 |
| small9 (131 changes) | Gold (capital fell) | 3 | 1 | 10 | 13 | 1 | 11 | 1 | 3 |
| medium8 (39 changes) | Red | 36 | 0 | 0 | 0 | 0 | 0 | 21 | 8 |
| medium8 (39 changes) | Blue | 1 | 0 | 0 | 0 | 0 | 0 | 1 | 1 |
| medium8 (39 changes) | Gold | 2 | 0 | 0 | 0 | 0 | 0 | 2 | 4 |
| medium9 (94 changes) | Red | 25 | 0 | 0 | 0 | 0 | 0 | 25 | 8 |
| medium9 (94 changes) | Blue | 31 | 1 | 3 | 3 | 1 | 2 | 22 | 18 |
| medium9 (94 changes) | Gold | 32 | 1 | 3 | 3 | 1 | 2 | 25 | 11 |
| large8 (248 changes) | Red | 40 | 0 | 0 | 0 | 0 | 0 | 32 | 12 |
| large8 (248 changes) | Blue | 119 | 13 | 28 | 22 | 13 | 8 | 17 | 23 |
| large8 (248 changes) | Gold (capital fell) | 39 | 1 | 22 | 28 | 1 | 26 | 5 | 8 |

### AI-led, idle and Reach, civ 1 (Red)

- **AI-led**: `sansfiat story auto --seed N --size S --civ 1 --save F`, then `sansfiat judge F`. Red
  is led by `script::Auto`; "all on the AI" and "idle" are the judge's two controls.
- **Reach**: `sansfiat story reach … --save F`, then `judge F`.
- Standing is taken at the game's end: +200 on small maps, +250 on medium, +300 on large.

On the base (the m5 retro) the Reach player led the AI-led civ by a lot: 89.5% against 33.8% on
small 2, 51.7% against 26.7% on small 6, and 51.9% against 16.3% on medium 8.

| map | AI-led | all on the AI | idle | Reach | Reach − AI-led |
|---|---|---|---|---|---|
| small2 | 43.9% | 47.1% | 18.0% | 40.4% | -3.5 |
| small3 | 36.4% | 38.3% | 0.0% | 33.1% | -3.3 |
| small6 | 42.8% | 25.7% | 0.0% | 24.5% | -18.3 |
| small9 | 58.4% | 64.4% | 0.0% | 11.2% | -47.2 |
| medium8 | 26.6% | 23.2% | 9.8% | 23.5% | -3.1 |
| medium9 | 15.7% | 15.8% | 5.1% | 6.5% | -9.2 |
| large8 | 10.1% | 9.5% | 4.2% | 4.6% | -5.5 |


### Each line of the brief

- **Every surviving civ wins clans by army.** Met, with one exception: Blue on medium 8 wins 1 and
  Gold 2. Their levies never fill a pack (`feeds_one_more`), so they raise one army each, as on
  the base.
- **It frees rivals' clans.** Met where a rival's clans lie within `PLAN.free_reach` (7) steps of
  its stores, on small 2, 3, 6 and 9 and on large 8's Blue and Gold. Not met by:
  - Red, Blue and Gold on medium 8, and Red on medium 9 and large 8: every rival clan is past 7
    steps of their stores. At `free_reach` 14 Red frees 5 on medium 9 but still none on medium 8
    or large 8, and churn doubles on small maps. I chose the shorter reach and call this a
    finding.
  - Blue on small 9: its rivals' clans are past 7 steps or have an army of theirs within
    `PLAN.answer` (I didn't read which).
- **It answers its own freed clans.** Met where its clans were freed: every civ with a lost clan
  wins some back, except Blue on small 2 and on small 6 and Gold on small 6 (0 of 29, 4 and 14).
  Answering is hard under this rule. The freer wins the clan the next turn unless an army reaches
  its home within that one turn. So most answers are the first army or a party already near,
  matching the rival on the home (`contest` 1).
- **Clan motion of the order of the base's.** Not met on small 2 (229) and large 8 (248); small 6
  and small 9 are about 2.5 times the base (124 and 131). Medium 8 (39) and medium 9 (94) are in
  range or near it. Parties of one make winning cheap and freeing cheaper. The Reach player itself
  makes 146 changes on small 2 (`reach.md`). Lowering it further costs the AI its Standing.
  `free_reach` 7 is the compromise.
- **AI-led above its idle self on small 2, small 6 and medium 8.** Met on all seven maps.
- **The Reach player's margin over the AI-led civ is smaller than on the base.** Met on all seven
  maps: the AI-led civ now ends ahead of the Reach player. On small 6 the Reach player's capital
  falls; it keeps 4 warriors on it and the AI's parties of one walk round them.
- **Sampled reasons.** Every army's latest note, every 20 turns on small 2 (all on the AI) and
  every 40 on medium 9, 99 in all: 86 name a clan (with its home and people), a capital, a rival
  army or the post. The other 13 are not the planner's: the engine's own notes ("stopped at …: a
  rival's people are there", "took obsidian blades"), or feeding notes on a first army or on a
  party with no target ("its pack is low: it halts to live off the land"). The named clans are
  the near, big ones: Gold's parties go to clans 181 and 368 beside its capital; Red goes to 379
  and 511 east of its own. One is far: on medium 9 Gold walks 10 steps to clan 303 (42 people).
  The sample:

```
  t300 Red #466 (-7,-3) 3p: [299] its pack is low and the land here is bare: it marches home to its capital
  t300 Blue #467 (3,2) 3p: [297] fills its pack at its capital before it sets out
  t300 Gold #468 (-6,4) 3p: [299] marches on Red's capital at (-8, -6): it outweighs it
  t300 Gold #493 (-8,13) 1p: [297] goes to clan 430's home at (-8, 13) to win it: 7 people, unaligned
  t300 Red #508 (-1,-5) 1p: [299] goes to clan 385's home at (0, -3) to win it: 5 people, unaligned
  t300 Red #514 (0,-6) 1p: [298] goes to clan 88's home at (0, -6) to win it: 8 people, unaligned
  t300 Red #517 (-4,-2) 1p: [299] its pack is low: it halts to live off the land on its way to clan 511's home at (-4, -1)
  t300 Blue #526 (-4,3) 1p: [298] goes to clan 379's home at (0, -1) to win it: 8 people, unaligned
  t300 Blue #535 (7,2) 1p: [298] goes to clan 284's home at (8, 2) to win it: 6 people, unaligned
  t320 Red #466 (-12,3) 3p: [319] hungry: it marches home to its settlement at (-6, -2)
  t320 Blue #467 (-1,3) 4p: [319] marches on Gold's capital at (-13, 12): it outweighs it
  t320 Gold #468 (-14,10) 3p: [319] marches on the rival army at (-14, 6) near its capital: it outweighs it
  t320 Gold #493 (-10,11) 0p: [319] goes to clan 172's home at (-6, 9) to win it: 3 people, unaligned
  t320 Red #561 (4,-14) 1p: [319] its pack is low: it halts to live off the land on its way to clan 103's home at (6, -11)
  t320 Red #563 (5,-14) 1p: [319] its pack is low: it halts to live off the land on its way to clan 348's home at (4, -10)
  t320 Red #567 (-1,-13) 1p: [319] goes to clan 262's home at (2, -11) to win it: 3 people, unaligned
  t320 Gold #568 (-6,6) 1p: [318] goes to clan 368's home at (-6, 10) to win it: 3 people, unaligned
  t340 Red #466 (-5,3) 4p: [339] its pack is low and the land here is bare: it marches home to its settlement at (-6, -2)
  t340 Blue #467 (2,2) 4p: [339] fills its pack at its capital before it sets out
  t340 Gold #468 (-14,6) 4p: [339] marches on the rival army at (-14, 6) near its capital: it outweighs it
  t340 Gold #589 (-8,12) 1p: [339] hungry: it marches home to its settlement at (-8, 12), then on to clan 206's home at (4, 9)
  t340 Blue #598 (3,4) 1p: [339] goes to clan 226's home at (12, -2) to win it: 7 people, unaligned
  t340 Gold #599 (4,10) 1p: [339] goes to clan 144's home at (4, 10) to win it: 5 people, unaligned
  t340 Red #608 (-12,3) 0p: [339] no clan worth its walk: it goes home to disband
  t340 Red #637 (-7,6) 1p: [338] goes to clan 609's home at (-10, 11) to win it before Gold: freed by its army, 3 people
  t340 Gold #640 (-2,12) 1p: [338] goes to clan 625's home at (-1, 10) to free it from Blue: 3 people, no army of Blue near
  t360 Red #466 (-6,-2) 2p: [359] 1.0 of its 1 new warriors took obsidian blades from the store
  t360 Blue #467 (0,5) 3p: [359] marches on the rival army at (-3, 9) near its capital: it outweighs it
  t360 Gold #468 (-13,12) 3p: [358] fills its pack at its capital before it sets out
  t360 Gold #599 (-4,7) 1p: [359] goes to clan 492's home at (-7, 6) to free it from Red: 4 people, no army of Red near
  t360 Red #664 (-6,-2) 1p: [357] its pack is low and the land here is bare: it marches home to its settlement at (-6, -2)
  t360 Gold #675 (-14,9) 1p: [359] goes to clan 19's home at (-14, 7) to free it from Red: 6 people, no army of Red near
  t380 Red #466 (-5,3) 4p: [378] marches on Blue's capital at (3, 2): it outweighs it
  t380 Blue #467 (3,2) 2p: [378] fills its pack at its capital before it sets out
  t380 Gold #468 (-6,5) 3p: [378] marches on the rival army at (-6, 5) near its capital: it outweighs it
  t380 Gold #675 (-5,7) 1p: [379] goes to clan 649's home at (-3, 8) to free it from Red: 6 people, no army of Red near
  t380 Gold #695 (-8,12) 1p: [378] its pack is low and the land here is bare: it marches home to its settlement at (-8, 12), then on to clan 649's home at (-3, 8)
  t380 Red #706 (-9,8) 1p: [379] stopped at (-9, 8): a rival's people are there
  t380 Gold #728 (-11,9) 1p: [379] goes to clan 729's home at (-11, 9) to free it from Blue: 4 people, no army of Blue near
  t400 Red #466 (-5,3) 4p: [399] its pack is low: it halts to live off the land
  t400 Blue #467 (3,2) 4p: [399] holds its capital: a rival army at (-1, 3) is 4 steps from it
  t400 Gold #468 (-14,7) 4p: [399] marches on the rival army at (-14, 7) near its capital: it outweighs it
  t400 Red #743 (-4,4) 1p: [399] its pack is low and the land here is bare: it marches home to its settlement at (-6, -2), then on to clan 348's home at (4, -10)
  t400 Red #757 (-8,-2) 1p: [399] no clan worth its walk: it goes home to disband
  t420 Red #466 (-5,1) 4p: [419] marches on Blue's capital at (3, 2): it outweighs it
  t420 Blue #467 (3,2) 4p: [418] holds its capital: a rival army at (-4, 4) is 7 steps from it
  t420 Gold #468 (-10,9) 3p: [419] hungry: it marches home to its settlement at (-12, 7)
  t420 Red #743 (-9,-1) 1p: [419] goes to clan 773's home at (-12, 3) to free it from Gold: 4 people, no army of Gold near
  t420 Gold #766 (-13,9) 1p: [419] its pack is low: it halts to live off the land on its way to clan 747's home at (-9, 3)
  t420 Red #768 (-4,4) 0p: [419] stopped at (-4, 4): a rival's people are there
  t420 Gold #787 (-7,6) 1p: [419] hungry: it marches home to its settlement at (-12, 7)
  t420 Gold #789 (-6,9) 1p: [416] goes to clan 771's home at (-6, 10) to free it from Blue: 5 people, no army of Blue near
  t440 Red #466 (-4,3) 4p: [439] its pack is low and the land here is bare: it marches home to its settlement at (-6, -2)
  t440 Blue #467 (2,2) 3p: [438] its pack is low and the land here is bare: it marches home to its capital
  t440 Gold #468 (-5,6) 3p: [439] stopped at (-5, 6): a rival's people are there
  t440 Gold #801 (-14,8) 1p: [439] its pack is low and the land here is bare: it marches home to its settlement at (-12, 7)
  t440 Gold #812 (-5,6) 1p: [439] stopped at (-5, 6): a rival's people are there
  t440 Red #814 (-6,6) 0p: [439] its settlement at (-6, -2) paid it 0.37 obsidian to buy food at the festival at (-9, 8)
  t440 Red #818 (-6,-2) 1p: [439] no clan worth its walk: it goes home to disband
  t460 Red #466 (-5,0) 4p: [459] a rival army it can't beat is on its land: it stands on its capital
  t460 Blue #467 (3,2) 3p: [459] holds its capital: a rival army at (-4, 4) is 7 steps from it
  t460 Gold #468 (-4,4) 4p: [459] its pack is low: it halts to live off the land
  t460 Red #814 (6,-10) 0p: [459] goes to clan 322's home at (11, -12) to win it: 7 people, unaligned
  t460 Gold #844 (-10,9) 1p: [458] goes to clan 771's home at (-4, 9) to free it from Red: 2 people, no army of Red near
  t460 Red #847 (-9,-1) 1p: [459] no clan worth its walk: it goes home to disband
  t460 Gold #848 (-6,6) 1p: [459] goes to clan 824's home at (-6, 10) to free it from Red: 4 people, no army of Red near
  t460 Red #849 (-6,3) 1p: [459] goes to clan 811's home at (-6, 9) to stand against Gold's army: 3 people of its own
  t480 Red #466 (-6,5) 7p: [479] hungry: it marches home to its settlement at (-6, -2)
  t480 Gold #468 (-13,12) 4p: [479] holds its capital: a rival army at (-10, 9) is 3 steps from it
  t480 Red #814 (8,-12) 0p: [479] its pack is low and the land here is bare: it marches home to its settlement at (-1, -9)
  t480 Red #847 (-5,-2) 1p: [479] goes to clan 135's home at (-8, -6) to stand against Blue's army: 51 people of its own
  t480 Gold #866 (-11,0) 1p: [479] stands on clan 841's home at (-11, 0): it freed it, one more turn makes its 3 people its own
  t480 Blue #869 (-5,3) 1p: [479] its pack is low: it halts to live off the land
  t480 Gold #871 (-10,9) 0p: [479] stopped at (-10, 9): a rival's people are there
  t480 Gold #872 (-10,9) 0p: [479] stopped at (-10, 9): a rival's people are there
  t313 Red #601 (8,-3) 3p: [312] its pack is low: it halts to live off the land
  t313 Blue #602 (-22,15) 2p: [309] hungry: it marches home to its capital
  t313 Blue #621 (-11,19) 1p: [312] goes to clan 305's home at (-9, 15) to win it: 3 people, unaligned
  t313 Blue #675 (-14,18) 1p: [312] its pack is low: it halts to live off the land on its way to clan 693's home at (-12, 17)
  t313 Blue #684 (-21,4) 1p: [311] goes to clan 144's home at (-21, 4) to win it: 6 people, unaligned
  t313 Red #707 (11,-11) 1p: [312] goes to clan 112's home at (11, -11) to win it: 5 people, unaligned
  t313 Gold #716 (-11,6) 2p: [311] marches on Blue's capital at (-22, 15): it outweighs it
  t353 Red #601 (8,-3) 4p: [352] its pack is low: it halts to live off the land
  t353 Blue #602 (-20,10) 4p: [352] fills its pack at its capital before it sets out
  t353 Gold #716 (-10,6) 1p: [350] hungry: it marches home to its capital
  t353 Red #845 (18,-11) 1p: [352] its pack is low and the land here is bare: it marches home to its capital, then on to clan 879's home at (4, 1)
  t353 Gold #851 (-10,5) 1p: [352] goes to clan 291's home at (-11, 9) to free it from Blue: 6 people, no army of Blue near
  t353 Blue #889 (-10,20) 1p: [352] goes to clan 813's home at (-7, 22) to win it: 4 people, unaligned
  t353 Blue #897 (-22,12) 1p: [352] goes to clan 260's home at (-14, 7) to win it before Gold: freed by its army, 4 people
  t393 Red #601 (13,-6) 4p: [391] marches on Gold's capital at (-6, 5): it outweighs it
  t393 Blue #602 (-22,12) 4p: [392] marches on Gold's capital at (-6, 5): it outweighs it
  t393 Gold #716 (-7,4) 4p: [392] marches on Red's capital at (18, -11): it outweighs it
  t393 Blue #975 (-16,21) 1p: [392] its pack is low: it halts to live off the land
  t433 Red #601 (18,-11) 4p: [430] hungry: it marches home to its capital
  t433 Blue #602 (-22,12) 4p: [432] marches on Gold's capital at (-6, 5): it outweighs it
  t433 Gold #716 (-10,5) 4p: [432] marches on Red's capital at (18, -11): it outweighs it
  t473 Red #601 (12,-5) 4p: [472] hungry: it marches home to its capital
  t473 Blue #602 (-22,12) 4p: [472] marches on Gold's capital at (-6, 5): it outweighs it
  t473 Gold #716 (-10,5) 4p: [472] marches on Red's capital at (18, -11): it outweighs it
```

### The page

`www/play/live.mjs start "?size=small&seed=2&run=1"`, `lead watch`, then `end 10` four times and
`end 1`. The shots are `canvas-page-281.png` (the pick) and `canvas-page-321.png`.

- The feed's join lines: clan 492 joins Gold at turn 289; clans 181 (Gold), 511 (Red) and 284
  (Blue) at 300; clan 172 (Gold) at 320. At 320, "⚑ Clan 577 is freed from Red by Blue's army:
  one more turn makes it Blue's".
- By 321 Red's clans (red cloth) have spread east from its claim into the centre of the map, and
  three stand inside Blue's border. Parties of one (the "1.0" stacks) walk the north. A Blue army
  of 3.9 stands by the pale, freed clan 577 at (-4, 4). At 322, clan 577 is still freed (`inspect`:
  civ null, freed 454).
- Selecting Red's party 561 at 321 (on an earlier build-4 binary) showed its reasons in the
  panel: "goes to clan 462's home at (3, -3) to free it from Blue: 11 people, no army of Blue
  near". Below it was "its pack is low: it halts to live off the land on its way to clan 579's
  home at (-3, 9)". That switch mid-march is why `PLAN.keep` exists.

### Cost

`sansfiat bench --size large 8 --after 50`:

- The base (build-3 binary): 36.4 to 36.6 ms a turn.
- Build-4: 41.7 ms a turn.

Timing the planner by part (a temporary probe, since removed) over the 50 turns, before the last
change, gave targets 12 ms, muster 33, the first army 121 and parties 37. The base planner's
whole step was about 120 ms. So the planner adds about 1 to 1.5 ms a turn, and the rest is the
game running more armies.

One cost came from the planner. A first army weighed standing across the line of every rival army
abroad, and with parties everywhere that took the first army's share to 493 ms. Now only rival
armies of `PLAN.raid` (3) people or more count: cutting a one-warrior party's line gains nothing,
since it lives off the land.

## Changes to the easels' work

- `sansfiat story auto` (`cli/src/story.rs`, USAGE) is added: the AI-led civ through
  `script::Auto`, judged by `judge FILE`.
- Nothing in the Reach line, `script::Reach` or the views changed.
- `www/play/army.mjs` (a touch-point script) leaned on the old AI.
  - It staged B's army of three at E and counted on meeting it there. The new first army goes home
    to hold B's capital, since A's capital is 8 steps off, so the led army never met it.
  - The script now stages with `ai: false`, as `won.mjs` does. B's army is two people, as strong
    as the led army of a warrior and an archer, so the two stand and fight.
  - Its feed check also accepts a skirmish that names the led civ as `other`: the feed names the
    tile's holder first. It accepts one on the tile the army marched to as well.
- `cli/tests/save.rs` pins moved: seeds 1/290, 3/308, led 2/300 and the led state. Seed 2/279
  sits before the pick and is unchanged. The save's shape is unchanged, so `SAVE_VERSION` stays
  35.
- Planner tests (`core/tests/planner.rs`):
  - Three are new: a party raised for an unaligned clan and sent to win it; a party standing
    against a rival warrior on its own clan's home; a rival's clan freed only while that rival's
    army is too far to answer.
  - Three are re-cut. The claim test removes all of Red's armies (the plan now raises a party
    too). The across-the-line test gives Red a garrison on its capital, so its first army is free
    to go. The beside-the-capital test is unchanged and passes under the new watch rule.
