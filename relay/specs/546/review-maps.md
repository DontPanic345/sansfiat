# The pictures on the engine

Spec-review runs on 46b4a51. These are fixture inputs and observations for the builds.
Each run starts with the real StageSpec and Run, gives its orders through the usual doors and
ends whole turns. In the scratch checkout the AI step returns immediately for these runs.
The proposed pack, worn trails and pre-existing settlement are set once at setup. No clan
or army is topped up between turns. Only the pass keeps a capital store. The control for a
fault is the same setup and orders with that change absent. Later pictures also run with
the earlier rule changes applied. No engine patch from this experiment is on the branch.

## Reading the layouts

Coordinates are axial. Each map has radius 7. “Flat” means plains with sea on the outer
ring. For narrow maps every tile outside the named land is sea. Ordinary land is bare
plains. Lead the first civ (Red). Put each capital store at 60 grain and set founding
people to 12 unless stated. A rich tile has each of the five foods at the named amount
through StageSpec.food. StageSpec.armies starts with a full pack unless an amount is given.
T is the number of turns **completed**. An order at T1 acts before T2. The measured
turns let a builder run a picture immediately. The claims below the pictures govern
which observations become holds.

### Two scouts

- **Pass.** Land is −4 ≤ q ≤ 4, −1 ≤ r ≤ 1. The three q=0 tiles are mountains with the
  normal mountain trail cost (4). Only (0,1) spans 1, the other two span 2. Red capital
  (−3,0) rich 40, store kept full, army of 20 at (−1,0). At T0 route its scout from the
  capital to (2,0). The army's move there is refused with “no route there” before the bridge
  (`check_move` requires a path and Run stops on refusal). Read initial inaccessibility
  with a fact. The scout searches from the near bank, finds the off-axis pass T4 and
  bridges it T5. At T5 clear the scout's route, switch the army's forage and supply off
  and order it to (2,0). Both scout and its return path stay on the near side. The army
  crosses on T7, finishes on the far side, and remains fed through the last turn, T8.

  | Pass traffic after the turn | T5 | T6 | T7 | T8 |
  |---|---:|---:|---:|---:|
  | Base march | 110 | 99 | 89.1, trail lost | 80.19, closed |
  | Count each warrior on each step it takes | 110 | 99 | 109.1, open | 98.19, open |

  Without clearing the route, `scout::keep_route` can keep the pass open all by itself.
  Turning supply off excludes traffic from the line. The trail survives on T8 after the
  army has left because the march adds traffic. This forces the fix to `camp_march`
  under scouting §3.1 and Decided 2–3.
- **Fresh zone.** Land is −3 ≤ q ≤ 0, −3 ≤ r ≤ 3, plus (1,0) and (2,0). Capitals
  (−3,0), (−2,2), (0,−3). Red has 15 warriors at (0,0). Blue's scout at (0,1) and Gold's
  at (2,0) have packs of 25. At T0 paint (1,0), the pocket's mouth. At T1 add (2,0)
  and (0,1) to that zone and give Gold a move to (−1,1). Both scouts' *starting tiles*
  are newly held on T2. Base traps both. With the rule, Blue walks to (−1,1) that turn.
  Gold is trapped on T2 and T3. At T3 unpaint with an empty zone. Gold reaches its
  destination on T4. Hold Blue alive and clear with its starting tile still held, and
  Gold alive, held, then moving after the release.

### Armies and combat

- **Ring and breakout.** Flat. Capitals (−3,0) and (4,0), both rich 40. Two armies of
  eight, Red at (0,0), Blue at (1,0). Give all six neighbours of (0,0) ordinary worn
  plains trails, each starting with 250 accumulated people-walks. They age normally.
  Red's tile has no food. At T1 Blue paints the six neighbours, leaving the centre clear.
  Blue actually holds 3/6 on T2, 5/6 on T3 and **6/6 on T4**. Red's line is open before
  the sixth tile closes and cut immediately after. Its pack goes from 32 on T3 to 20.8,
  10.72, 1.648, then zero. First hunger T7, one whole surrender T9, no contested tile
  on any turn. With a second Blue clan of 8 at (3,−2), rich 40 and trading at Blue's
  market, the eight go to that nearer clan. It has 46.883459 people after the transfer
  (38.883459 before the eight join), and Red is gone. End there. A hold above 42 at
  surrender distinguishes receiving the eight from ordinary clan growth. Match the
  event's civ, other, recipient and amount as well.

  For breakout, the same ring with only the capitals' clans suffices. After T4 order
  Red to (−1,0), the far guard on its way home. On T5 the only fight is there, Red
  holds the tile, Blue loses it, Red's line is open and it resupplies. End there or one
  turn later. On bare plains the far guard's walk eats its share, as in probes §1.
  On a worn trail a plains step costs three quarters of the bare step. This is a literal
  six-sided ring, with unchanged guard, movement and hunger numbers.
- **Skirmish.** Flat, capitals (−3,0) and (5,0), armies of 12 at (0,0) and (3,0).
  At T0 paint (1,0), (2,0), (0,1) for Red and (2,0), (1,0), (3,−1) for Blue.
  T1 is deployment, with no fight. On *each* of T2–T5 the contested set is exactly
  {(1,0),(2,0)}. Both live, each falling from 12 to 8.4414. Only the first contested
  turn emits Skirmish. End at T5.
- **Zone across a march.** The corridor runs from (−5,−1) to (4,−1). Its cross arm
  is q=0, −2 ≤ r ≤ 2. Add (4,0),(4,1). Capitals at (−5,−1),(4,1), armies of 12 at
  (−3,−1),(0,0). At T0 Blue paints the cross arm. All five tiles are held on T2.
  Order Red to (3,−1) at T2. It stops on (0,−1) and fights there T3. Red holds it
  and Blue has lost it at that turn's end. Red reaches (3,−1) T4. Blue can reoccupy
  the hole behind it. No extra stop on empty tiles.
- **The losing march, a Rust regression for the same rule.** One-tile-wide plains
  corridor r=0, −6 ≤ q ≤ 6. Capitals (−5,0),(5,0), armies of 12 at (−2,0),(0,0).
  At T1 order Red beyond Blue to (2,0). On T2 Red stands at (0,0) with 9.12 people
  and an empty held list. Blue has 9.6 and holds (0,0). On T3 base puts Red at (2,0)
  with no fight, though Blue still holds (0,0). The previous probe reached the zone
  and **won** the tile, so it could not reveal this. With the continued march stopped
  on its lost tile, they fight there on T3 and Red retreats T4. Use the resolved
  holding at the start of the march. A rule that stalls whenever two camps stand on
  a tile would also stall a winner. Keep the edge victory above as the positive case.
- **Entrenchment.** Same corridor, armies and capitals. Wait four turns, then send
  Red onto (0,0). At T5 Red has 8.4 people and Blue 9.6. On T6 Red retreats one
  step to (−1,0) with 5.52, Blue holds (0,0) with 7.92. End after T7. Removing
  the fled tile from Red's retained zone leaves no fight on T7, and both keep those
  people. The earlier probe §4 shows the loss with the old retreat.
- **Siege.** A coastal capital at (1,0) with just two walkable approaches, (0,0) and
  (0,1). Land is r=0, −5 ≤ q ≤ 1, plus (0,1), (3,−2), (3,−1). Red's capital
  (−5,0); its army of 8 at (0,1) starts with 30 food, both switches off. Blue has
  its capital, a second clan of 8 at (3,−2) initially assigned to its capital market,
  a capital store of 40 and no army. Both Blue homes are rich 100. At T1 paint (0,0).
  At T3 send Red onto the capital. T4 is the fall.

  | Completed turn | Blue besieged at end | Capital levy | Harvest of capital clan | Harvest of outlying Blue clan (base / fixed) |
  |---|---|---:|---:|---:|
  | 1 | no | 4 | 16 | 16 / 16 |
  | 2, ring closes **after** harvest and trade | yes | 4.9997 | 14.008 | 18.4 / 18.4 |
  | 3, a full turn under siege | yes | 0 | 0 | 21.1564 / 0 |
  | 4, capital falls after harvest | cleared at fall | 0 | 0 | 24.3144 / 0 |

  On T2 Blue's store drops from 33.427 to 32.148 despite the positive levy. Read
  receipts directly. Test the economic turns that **began** under siege. Removing the
  home-tile qualification in the harvest step restores war Decided 8. Both clans
  survive to become unaligned. The fallen store empties, and Red's pack goes from
  0.19 on T3 to 18.8244 after eating on T4. With both switches off this increase
  comes from the captured store.

### Land, settlement and supply

- **Claim.** Land is −4 ≤ q ≤ 4, −2 ≤ r ≤ 2. Capitals (−3,0),(3,0). Red's six
  at (−1,−1). At T0 Blue claims (2,0),(1,0),(0,0),(0,1),(−1,2); Red claims
  (−2,0),(−1,0). At T1 verify the neck and both tiles of the spur belong to Blue.
  Order Red to (0,0). T2 ClaimTaken: the neck touches Red's claim and joins it,
  the spur is unaligned, (1,0),(2,0) and the capital stay Blue. No fight.
- **Settlement.** Land is r=0, −5 ≤ q ≤ 2. Red capital at (−5,0), founding
  people 8, rich 40. One Red clan of 24 at (0,0), its territory just its home,
  with the capital as market. Put the signpost at (1,0), rich 150. On this map
  the daughter settles there on T1. Show the signpost in the initial frame.
  Use normal founding, with the store starting empty. The store after upkeep is
  0, 4.9464, 10.1369, 15.6545, 21.5868 and 27 on T1–T6. On T6 the levy is
  8.4132, exactly the remaining room to 30. With no other transfers, the previous
  food plus this turn's actual levy is the level reached at collection. Upkeep
  spoils a tenth before the verdict sees the world. Assert that the levy really
  fills it at collection, and that the store stays within cap. A store below cap on
  every turn with a token positive increase does not prove the last half of the claim.
- **Other store.** Land is r=0, −4 ≤ q ≤ 4, plus (1,1),(1,2),(2,2),(3,2).
  Capitals (−3,0),(3,2); Red's pre-existing settlement at (2,0) has a resident
  clan of 4, food 30, rich 40. Equal armies of five at (0,0),(1,1). At T1
  Red's open line ends at (2,0). Paint (1,0) for Blue. On T2 the line ends at
  (−3,0) and is open, still so on T3. The near store still holds 23.706 food on
  T2, well over a turn for five. The zone stays clear of both store tiles and the
  army. No fight. The live line has to change on the Tests map, too.

## A scout on a retro map

Small 2 reaches the pick at 281. Lead civ 454. Switch off the planner for this
ordered witness. With normal orders raise eight warriors for 454 (two are
available), move its army #459 to tile 257 and civ 455's scout #458 to tile 230.
End three turns. On turn 284 the army stands at (−5,4) and the scout at (−6,5).
Order #459's zone to include 230 and end the turn. Both builds hold [230,257].
On base the scout is trapped at (−6,5); with the fresh rule it stands clear at
(−7,6) at 285. These are the pick's own people, stores and terrain, with no stage
placements. The all-AI digest comparison is a separate run in review-health.md.
