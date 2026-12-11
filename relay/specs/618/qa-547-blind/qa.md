# #547 QA: A clan is won by the warrior who stands on it

QA met the branch cold. Chrome is not installed here, so the page was played through its engine (the wasm
`Sim` under Node, as `engine/www/check.mjs` does): **the screen went unchecked**. Control: main's binary as
the piece began (`/home/user/blind/control/sansfiat`) on the same maps and seeds. Every file named below is
under `relay/specs/547/qa/`.

## 1. Verdicts

| Line | Verdict | Evidence |
|---|---|---|
| Goal | met | `rules-table.md`: on six retro maps every sole army on an unaligned home won it (34 of 34), every sole army on a rival's clan freed it (13 of 13, the one one-turn win is a clan whose capital fell that same turn end), shared homes and scouts won nothing, land changed under 390 clan-turns with no join, Standing recomputed to 1e-16; main has 39/33/21 land joins on small 2/6, medium 8, the branch 0. Both stages pass core's verdict (`stages.mjs`). |
| D1 | met | `rules-table.md` (3190 own-army clan-turns, 0 changed) and `rules-b-*.json`; a zone over an unaligned home (army 611 zoned on clan 567's home at 347, feature copy, turns 386-388) won nothing; release then win in a row (clan 588, feature game +68/+69) and with time between (clan 490, small 2 watched, freed 289, won 291). |
| D2 | met | `rules-table.md`: own clans never changed with an own army; the only no-army losses were a fallen civ (small 3, turn 187) and one leave by gifts (small 2 clan 496, turn 314, clans.md Decided 3). |
| D3 | met | `rules-table.md`, land-changed rows: 390 home tiles changed civ with the clan's civ unchanged; the 16 that coincided were armies on the home, a capital's fall or a gift join. Main joins 39/33/21 clans by land; the branch 0 (`replay --events-json` on both). |
| D4 | partly | Gift and trade joins happen (2, 1, 5, 8, 0, 4 per map), but no clan an army made unaligned ever joined by gifts or trade: of 12 releases on small 2, 6 were later won by an army and 6 never joined anyone again in 200 turns. The line's last sentence is not seen. |
| D5 | met | `rules-table.md` last rows: Standing = aligned clans' and units' people over all, error <= 1.1e-16 on every civ every turn; raising 2 warriors left Red at 21.5% (feature game, turn 281). |
| D6 | unmet | The AI's armies sit at their capitals 150+ turns (small 6 Red 12.9 and Blue 11.7 warriors, newest reason turn 286, still there at 450; `stuck.sh`), take 1-11 clans a map in 200-250 turns, and on medium 8 Blue and Gold have no army from +8 to +250. Its defence walks Blue's only army off its capital to meet a stronger army (feature game, capital falls at +8). Main: 1 stuck army on 6 maps, branch 4. build-4 put off "a scripted threat on a second map". |
| D7 | partly | Text view: every clan by civ, and "freed this turn: clan 588 ... one more turn here makes it yours" (feature +69). Page engine: view row, `inspect` (`civ`, `freed`, `freshRelease`) and digests equal the CLI's every turn (`page-release.mjs`). The panel's screen was not seen (no Chrome); its wording is only checked by copying `panels.js`'s rule. |
| D8 | met | `judge-piece.json`: every civ's led row carries auto, idle, reach and watched with Standing and rank; my watched small 2 Red 33.32% and medium 8 Red 11.48% (`rules-b-s2/m8.json`) match its watched column. Not rerun: the floor sweep takes about 13 minutes. |
| D9 | partly | `control.md` gives main's Reach 89.02/49.97/51.93% and `evidence.md` main/rule/final totals with doubt; build-4 put off the per-civ rows and the three Red maps ("no time to tabulate"). From the JSONs: Reach 89.02/49.97/51.93 -> 28.30/17.73/9.12, planner 34.18/0.00 (fell)/15.54 -> 32.33/16.93/11.18. The PR is not written yet. |

## 2. The checklist (set before looking)

Maps: small 2 (the plan's map, Red) and small 6 / medium 8 as the second. Control: main's binary
(`/home/user/blind/control/sansfiat`, main as the piece began) on the same map and seed.

| Line | Claim | Number I accept | Observable (holds / fails) | Proving step | Put off |
|---|---|---|---|---|---|
| Goal | G1 army ending turn on an unaligned clan's home makes it its civ's | every such case on a real map: clan.civ = army civ at that turn end (100%) | holds: clan civ flips the turn the army sits there / fails: stays None or waits | qa/rules.py over watched small 2 + small 6, every turn | — |
| Goal | G2 army on rival's clan: unaligned turn 1, own turn 2 | 100% of observed cases follow 2-step | holds: ClanFreed then join next turn / fails: direct flip or never | qa/rules.py | — |
| Goal | G3 aligned clan stays after army leaves | 0 changes not explained by rival army / lean-join / civ fall | holds: no other civ change / fails: a clan drops civ with no army | qa/rules.py | — |
| Goal | G4 claiming land alone no longer aligns | 0 clans joined because home claimed (vs main >0) | holds: no `land` joins on branch; main shows land joins | qa/rules.py, main control | — |
| Goal | G5 two civs' armies on a tile, and a scout, align nobody | 0 cases of change with 2 civs on home or scout only | holds: no flip / fails: flip | qa/rules.py + stage nobody-wins-a-shared-home | — |
| Goal | G6 Standing = aligned clans + units, not land | recomputed standing = reported within 0.001 on every civ, every 10 turns | holds: match / fails: mismatch | qa/standing.py over inspect civs/clans/units | — |
| Goal | G7 shown on 1-2 stage tests | the 2 stage tests exist and pass under core's verdict | `stage` run output | cargo test stage / CLI | — |
| D1 | as Goal G1/G2, plus own clan stays, only army's own tile counts (not zone), scout none | 100% | a clan in an army's zone but not on its tile never flips | qa/rules.py | — |
| D2 | aligned clan changes only by rival army, lean-join, civ fall | 0 unexplained changes | civ change events classified by cause | qa/rules.py | — |
| D3 | home on a civ's land no longer makes/keeps it that civ's; doesn't change civ with tile | 0 land-joins; clans on taken tiles keep civ | ClaimTaken tiles: clans keep civ | qa/rules.py | — |
| D4 | unaligned clan leans and joins by gifts/trade, anywhere; incl. freshly freed | gift/trade joins >0 on real maps; freed clans can join by market | events by=gift/trade; a freed clan later joining by gift/trade | qa/rules.py | — |
| D5 | standing = aligned clan people + unit people over all clan+unit people; raising army neutral | recompute within 0.001; raise changes standing by <0.001 | inspect before/after a raise on the same turn | qa/standing.py, play | — |
| D6 | AI plays by the rule and takes/defends clans cleverly | AI army wins >=1 clan and defends >=1 on two maps; not dumber than rule-only on Standing; no stuck armies | army notes "marches to win"/"defend", army-win events per civ | qa/ai.py | build-4: "Not done: a scripted threat on a second map" |
| D7 | page + text view show each clan's civ; fresh release shows "one more turn makes it yours"; inspect gives civ and freeing civ | text, page panel, inspect agree on every clan sampled | text roster vs inspect vs wasm view | play + qa/page.mjs | build-4: "Not done: judge on a saved page game" |
| D8 | sweep --judge runs Reach as 4th control; rows give Standing+place for AI/idle/Reach/watched | rows present in judge-piece.json for 21 civs | JSON keys | read judge-piece.json (not rerun: >5 min) | — |
| D9 | PR gives doubt and Standing beside main's; Reach control on main matches 89.5/51.7/51.9 | control.md numbers present; evidence gives doubt + standing for main and piece | files | read control.md/evidence.md; rerun one Reach run | build-4: "This step had no time to tabulate" per-civ rows and three Red maps |

What the proving steps showed (tables in `rules-table.md`, raw rows in `rules-b-*.json`; main's side from
`sweep-after-200-main.txt`, `replay --events-json` and `stuck.sh` on main's saves):

| Claim | Branch | Main (control) |
|---|---|---|
| G1 sole army wins unaligned | 34 of 34 on 6 maps; 30 in the feature game | joins come by land (39/33/21 on small 2/6, medium 8) |
| G2 rival's clan two turn ends | 13 freed, 0 won in one (one capital-fall edge, small 3 turn 187) | no releases exist |
| G3 stays after army leaves | own clans changed with no army only by a civ's fall or one gift leave | - |
| G4 land alone aligns nobody | 0 land joins | 39/33/21 land joins |
| G5 shared home, scout | 2 shared-home clan-turns, no change; no scout-only change; stage held | - |
| G6/D5 Standing | recomputed to 1.1e-16 | land counted (main's rule) |
| G7 stages | both held (`stages.mjs`) | - |
| D4 freed clan joins by market | 0 of 13 (12 small 2, 1 small 9) | - |
| D6 AI takes and defends | army wins 11/3/1/3/4/2 per map; clans joined at +200, 21 civs: 67; unaligned clans at the end 1439/1851; armies stuck 150+ turns: 4 | clans joined 298; unaligned 1325/1833; stuck: 1 |
| D7 views agree | text, wasm view, inspect agree each turn | - |
| D8 rows | 21 rows with auto/idle/reach/watched | - |
| D9 numbers | control.md and evidence.md; per-civ table put off | - |

`sweep --judge` was not rerun (about 13 minutes with the planner, notes.md); D8 and D9 read its JSON.

## 3. The two games

| Game | Led | Standing at +100 | AI control | Idle control |
|---|---|---|---|---|
| feature, small 2, Red (the plan's) | `feature-small-2.json` | 44.5% #1 | 30.8% #1 | 30.3% #1 |
| general, small 6, Blue (547 mod 3 + 1) | `general-small-6.json` | 15.4% #2 | 10.6% #3 | 1.4% #3, fell +63 |

Judges: `judge-feature.txt`, `judge-general.txt`. No helper tool was available, so QA played both games
itself through `play`, the later turns with `drive.py`/`drive2.py`: each call reads the view, marches each idle
army onto an unaligned or rival home (the view's offer, else the clan roster), sends hungry armies home,
raises when the store allows and writes a note per decision.

Feature game: reached and used every part of the piece. 30 clans won by armies (judge: clans changed 79
against the control's 10), two rival clans freed and won (588, 537, both two turn ends in a row), the
"one more turn" roster line, a defended home (Gold's army stood on clan 29 at +65 and Red's two armies
retreated and surrendered), and the zone and scout edges on a copy. Where the view stopped the player:
- only one army a turn gets a march; three armies sat at the capital for 19+ turns with nothing offered;
- an army line does not say a rival army stands on its own tile (found with `inspect`);
- packs empty in 3-4 turns off the land; two armies starved away and two surrendered;
- an order to a home two hexes away walked nine steps west first (army 459, turn 290).

Findings by kind (judge's five): **missed line**: Gold's capital stood empty all game and a 6-warrior march
would have ended it (done on a copy: Red wins by conquest at +106). **no choice**: the gift "reaches no
clan at your market" all 100 turns in both games. **idle**: armies parked at the capital for want of an
offer (feature +40, general +30). **reason**: none found. **no result**: none found.

Blue (the AI) lost its capital at +8 in the feature game: its only army left the capital at 287 to defend a
clan home at (-2, 4) against Gold's stronger army, and Gold walked onto the capital (bug 3).

## 4. The page

Played through the wasm `Sim` (the page's engine) under Node; the screen went unchecked.
- `page.mjs` loads each led save into the page's engine: turn and digest equal `sansfiat digest --game`
  (feature 381 322d0ddae16614eb, general 351 20124cd03e7abd7b, conquest copy 388 7af7bb6804648f55).
- `page-release.mjs` takes the feature game at turn 349 (army 587 bound for Gold's clan 588) and ends turns
  as End turn does: at 350 the view row reads civ null, freed {by Red, from Gold, 349}, inspect
  freshRelease true, and the panel rule gives "one more turn here makes it yours"; at 351 the clan is Red's
  and the cue is gone. The CLI on the same lines prints the same digests (b861765b5295f29c,
  8de5fa490f2501b7, 98322c7a2627ecd4) and the same inspect.
- `stages.mjs` plays both stage tests through the page's stage door: both held, core's verdict.
- No disagreement between page engine and CLI. No screenshots (no Chrome).

## 5. Bugs, the most serious first

1. **The AI's big armies stop playing: they wait at the capital for a pack the store never fills.** Small 6
   (watched): Red's army 417 (12.9 warriors, pack 36-46 of about 64) and Blue's 418 (11.7, pack 16-21) stand
   on their capitals from turn 286 to 500 with no new reason after "fills its pack at its capital before it
   sets out", their stores at 0, unaligned clans 5-6 hexes away. Also small 3 civ 175 (296 to 449) and
   medium 9 civ 590 (334 to 499). Main: 1 such army on the same 6 maps (small 3 civ 175). Breaks D6.
   Repro: `sansfiat run --seed 6 --size small --turns 500 --save /tmp/w.json --no-events; relay/specs/547/qa/stuck.sh engine/target/release/sansfiat /tmp/w.json 450`.
2. **The AI hardly wins clans, so most of the world stays unaligned.** Army wins in a whole watched game:
   11, 3, 1, 3, 4, 2 (small 2/3/6/9, medium 8/9). Medium 8: Blue and Gold have no army from +8 to +250 (their
   stores never reach a raise). Clans joined by +200 across the 21 civs: 67 (main 298); unaligned clans at the
   end 1439 of 1851 (main 1325 of 1833); aligned Standing at the end 21-66%. A led player with 2-warrior
   parties wins 30 clans in 100 turns on small 2 (44.5% against the AI's 30.8%). Breaks D6.
   Repro: `sansfiat sweep --after 200 --maps retro` on the branch and on main (`sweep-after-200-*.txt`).
3. **The AI's defence walks its only army off its capital to meet a stronger army, and loses the civ.**
   Feature game: at 287 Blue's army 467 (3.0) leaves its capital (3, 2) "to defend its clans' home at (-2, 4)"
   where Gold's army (4.0) stands beside it; Gold marches the other way onto the capital and it falls at 289
   (+8). Breaks D6 (which to defend). Repro: `sansfiat inspect relay/specs/547/qa/feature-small-2.json '#467' --turn 289`
   (the save's lines replay to the same digest). Main has no defence step; its capitals also fall empty.
4. **An AI capital stands empty while rival armies walk up to it: the game is won for six warriors.** Feature
   game copy at +100: three 2-warrior armies march 18 steps onto Gold's capital (-13, 12) and Red wins by
   conquest at +106; Gold's only army sat 8 steps away. Main shows empty capitals falling too (small 6 Blue at
   +3, Gold at +34). Repro: copy `feature-small-2.json`, play `{"type":"move","unit":611,"to":69}` (and 615,
   625), `end 6`.
5. **No clan an army freed ever joins by gifts or trade (D4).** Small 2 watched: 12 releases; 6 were won by
   an army later, 6 stay unaligned to +200 with their `freed` record; none joined at a market on any map.
   Repro: `node relay/specs/547/qa/rules.mjs 2 16 200`, rows `sole-rival:freed` and what follows them.
6. **The view offers a march to only one army.** With four armies at the capital the legal orders list one
   `move` (the lowest id, often the capital's guard); the rest get none, and three armies sat idle 19+ turns
   in the feature game. Repro: feature game at +40 (`play` view at turn 321). Main has no march line.
7. **After the game is over the view still lists orders, and each is refused "the game is over".** Conquest
   copy at turn 388 lists `{"type":"move","unit":611,"to":155}  march army 611 to clan 29`. Main lists
   `signpost` the same way after its end. Repro: the conquest copy, `view`, then the listed move.
8. **A raise of 3 raises 2 and says nothing.** `{"type":"raise","n":3}` is accepted and the new army has 2
   warriors (only clans at the capital's market give; the list offers only `n: 1`). Main the same.
   Repro: `play --seed 2 --size small --civ 1`, then that line.
