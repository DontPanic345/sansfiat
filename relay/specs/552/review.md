# #552 review

**Merge: every owner line is met.** The one short line was AC4, for want of a game on small 2 as Red, the seat of M5's check and of #338's second
game. The review played it on the page: 230.5 orders per hundred turns against 16.4 and 101.0, five repeated levers against two and three.
Red took Gold's capital at turn 308 and Blue's at 362, and won at 363 with 61.8% (`play/small-2.*`, `play/decisions.md`). QA's other three lines
(Goal, D1, AC2) were short of the reachable market, fixed in ff53eb4.

This review ran on the same vendor as the work it judges, because the other was over its line for six hours or couldn't sign in.

## What the small 2 game showed

- **A fault, fixed.** Forage and Pillage stayed live on ground an army had just stripped, and brought nothing with no word why (t337, t351). They are
  greyed with the turns the ground still rests, and the Food in row says it. `words.mjs` counts those turns out; both moments of the real game
  now read right (`play/small-2-pillage-rests.png`). The order itself stays legal, so old saves replay.
- **The signpost pays here.** The post of turn 309 drew a daughter at 339. The settlement then fed, raised riders and gave pack animals, which is
  what let an army reach Blue's capital.
- **The gift reached nobody in 82 turns,** and the row said where it could each turn. Won clans keep trading at their own festivals.
- **Five armies surrendered,** 14 people. The panel had warned of each a turn or more before.
- **The scout is dear.** Three scouts took 94 food from the store; one looked eleven turns and revealed one tile of seven.

## QA's two cases

On medium 8, turn 321, the old hint sends Red towards (12, −5) across impassable ground. Walking cost from each store now chooses the market, and the step count includes the detour. The Gift row gives (−8, 20), 22 steps from the capital, one clan. A store on an island with no reachable foreign visitors can say so. Chrome accepts the march and the scout's reason reads “going to (−8, 20), 22 steps away”. Of the 24 candidate markets, 18 have paths. The two cheapest cost 25.7 and 36.3 days. On a fresh small 17, QA's independent path sampler finds no unreachable hint in 82 readings over 150 turns. The walk changes the hint only. The gift still comes from each store and reaches visitors at that store's own market.

On the same save, a route from tile 1184 to 212 hung the text view until its 30-second timeout. The order now returns a known route of 52.7 days (12 turns) and a possible route of 36.7 days (8 turns). Both front ends price the route the scout plans, including the trails still to be laid. The actual march still follows walkable ground.

To repeat the text case, copy `qa/medium8-t321.json` to a scratch game and send the order below to `sansfiat play --game` on that copy. To repeat the Chrome case, run `node relay/specs/552/review/page.mjs` after building the page. It opens the QA save through Load, reads Red's Gift row and gives the scout a move order to that market.

```json
{"type":"order","civ":744,"order":{"type":"route","unit":747,"from":1184,"to":212}}
```

## What the builds changed during play

- The capital warning is a new alert rule. Within two turns' march, a rival's nearby attack must exceed the defence on the capital. A warning repeats after five clear turns or when the last guard leaves. Review found the warning added the strengths of rival civs together and could suppress the new alert when the guard left. Each rival now qualifies on its own and the warning survives alert filtering. The unit and page tests cover a three-sided threat and the second alert.
- The founding rule gives each store's visitors a share of one civ-wide gift by population. Starving people count five times. Each store supplies its own units first, and the capital also keeps its reserve. What an earlier store cannot give passes to later markets. These are game rules. The added founding ledger line records the choice that a settlement's store and visitors matter.
- A clan won on the led civ's land alerts even when that army takes the tile on the same turn. People leaving for another clan appear in the feed. These choices preserve the design's distinction between trouble the player can act on and news. The page ledger records whose land the conquest came from.
- Pay is the successor to Fill. A store can pay in obsidian as well as salt, so making salt alone a requirement would change the goods rule. The grey row explains what stopped pay. A built route reports its present days and turns. Keep's count, the lit signpost tiles, the fixed panel height and the extra Reach choices expose existing orders. Gift's increase and decrease now grey at their limits. On the medium 8 save, scrolling to Scout 747 left its link under the fixed action row. The panel body now scrolls in the space above its controls, and the regression script presses the scout link before giving the move.
- In the before and after laptop shots the civ's orders move into a stable bottom row. The play logs show the remaining strategic limitation. On medium 9 the gift reached no clan in a hundred turns. The player's army could still win clans, though an acquired clan trading elsewhere brought no levy to this store. Neither played civ founded a settlement. QA obtained one on small 61288 as Red and raised there at turn 251. Pillage's refusal on claimed ground is the agreed scope boundary.

The two saves, logs, notes and screenshots are in `play/`. The twelve canvas repairs and their scripts are in `canvas.md`. The judge comparison is in `judge.md`.
