# #547 QA: A clan is won by the warrior who stands on it

TREE is today's `main` (the piece merged and the work since). Control: the binary built before the
piece (`/home/user/blind/control/sansfiat`, branch `before-547`). Chrome is not installed here: the
page was driven as the wasm `Sim` under Node, and **the screen went unchecked**.

## 1. The verdicts

| id | verdict | evidence |
|---|---|---|
| Goal | met | Both stage tests held by core's verdict (`qa/stages.txt`); on 5 retro maps every lone army on an unaligned home won it, every lone army on a rival's home freed it, 0 land joins, 0 unexplained changes, Standing = the formula (`qa/tables.md`, turns pick..+200, beside `before-547`). |
| D1 | met | `qa/tables.md`: unaligned homes under one civ's army won 31/31, rival homes freed 8/9 (the 9th: its civ fell that turn and the army won it outright), own clans kept 1932/1932, the one shared home changed nobody; small 2 clan 490 freed by Gold at 289 and won by Gold at 290 (two turn ends). Scout and zone: no case arose in AI play; the stage `nobody-wins-a-shared-home` holds, and `win` reads only `u.home`. Control: 1/24 and 1/31 (land ruled). |
| D2 | met | `qa/tables.md`: every clan civ change on 5 maps has a cause (army, gift/trade join, a lean to a rival, its civ falling); 0 with no event. |
| D3 | met | Land joins after the pick 0 on all 5 maps against 21, 30, 22, 53, 27 on `before-547` (`qa/tables.md`). |
| D4 | partly | Gift and trade joins go on (small 6: trade 4, gift 1; medium 9: gift 4). A freed clan leaning again was seen once (small 6, still free at +200); no freed clan joined by gift or trade on any map: of small 2's 7 freed clans, 6 merged into other clans within 1-3 turns (`qa/tables.md`, replay of watch small 2). |
| D5 | met | Standing equals (aligned clan + unit people)/(all clan + unit people) within 2.2e-16 every turn on 5 maps (`qa/tables.md`); raising a warrior left Red at 21.5% (feature game, turn 281). |
| D6 | unmet | The AI wins 2-10 clans by army in 200 turns per map (medium 8: 4, medium 9: 2), where a player sending one-warrior armies won 31 and 46 in 100 turns. Its defence walks a capital's only army off the capital to a clan home while a rival army can reach it: Blue falls at +8 on small 2 with Red idle (control: Blue stands), Red's 10-man army leaves its capital twice and falls to one warrior (general game, turn 275). See bugs 1 and 3. |
| D7 | partly | Text view: the roster names every clan's civ and the release cue shows on the turn and is gone the next (feature game turns 313/314). `game.inspect` gives `civ` and `freed` and agrees with the CLI (`qa/page.mjs`). The page's clan panel shows the cue only in the Civ tooltip; its visible value is "None (unaligned)", and the next turn the tooltip says no army has won it though its record says freed. The screen went unchecked here (no Chrome). |
| D8 | met | `judge-piece.json` and `judge-review.json`: 21 rows, each with standing and rank for auto, idle, reach and watched; read, not rerun. |
| D9 | met | `judge.md` gives Standing and doubt beside main's; `judge-main.json` has main's Reach rows (small 2 0.8902, small 6 0.4997, medium 8 0.5193). Read, not rerun. |


## 2. The checklist

Numbers are set before looking. "Real map" = a retro map (small 2, 3, 6, 9; medium 8, 9; large 8).

### Goal
> A civ wins a clan by sending a warrior to it, and the stage shows it: the rules below are shown on 1-2 stage tests. An army that ends its turn on an unaligned clan's home makes the clan its civ's. An army on a rival's clan makes it unaligned on the first turn and its own on the second. An aligned clan stays its civ's after the army leaves. Claiming land alone no longer makes a clan anyone's. A tile two civs' armies stand on, and a scout, align nobody. Standing counts aligned clans and units, not land.

| # | Claim | Number | Observable (holds / fails) | Proving step |
|---|---|---|---|---|
| G1 | 1-2 stage tests show the rules | 2 stage tests, both held by core's verdict | stage list prints held / failed or missing | `cargo test` stage list; Sim `stage` under Node |
| G2..G7 | as D1, D2, D3, D5 below | — | — | tables below |

### D1
> At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or with time between them. A clan of the army's own civ stays as it is. Only the army's own tile counts, not the rest of its zone. A scout aligns nobody.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D1a | lone army on an unaligned home wins every clan there at that turn end | 100% of such (army, home, turn) cases on 2 maps; 0 on control except by gifts/trade | clan.civ before/after, ClanJoined by army | `qa/win_audit.py` over watched small 2, medium 8 and the led games |
| D1b | lone army on a rival's home frees (unaligned) at the 1st end, wins at the 2nd | every ClanFreed followed by By::Army join when the army stays | ClanFreed then ClanJoined | same |
| D1c | two civs' armies on one home: nobody | 0 changes on contested homes | clan.civ unchanged where 2 civs stand | same, plus stage |
| D1d | zone alone does nothing; scout aligns nobody | 0 joins/frees with no army on the home tile | events at tiles with no army | same |
| D1e | own clan stays | 0 events for own clans under own army | — | same |

### D2
> A clan stays aligned after the army leaves. It changes only when a rival's army stands on it, when it leans and joins as below, or when its civ falls.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D2a | army leaves, clan stays | 0 civ changes on a clan with no rival army, lean-join or fall | per-clan civ timeline over 200 turns, every change classified | `qa/win_audit.py` (all changes classified) |
| D2b | no other cause changes a clan's civ | 0 unexplained changes | change with no event / no army / no lean | same |

### D3
> A clan whose home is on a civ's land is no longer that civ's because of it, and no longer changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D3a | claiming a tile with an unaligned clan home joins nobody | 0 joins by land after the pick, 2 maps; control >0 | ClanJoined by land | event counts, piece vs control |
| D3b | a tile changing hands carries no clan | 0 clan civ changes at ClaimTaken tiles | — | same |

### D4
> Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an army just made unaligned.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D4a | unaligned clans still join by gift/trade | >0 gift/trade joins on 2 maps, comparable to control | ClanJoined by gift/trade | event counts |
| D4b | a freed clan leans and joins by gift/trade | at least one freed clan joins by gift/trade on a real map, or its leaning grows after release | freed clan's leaning over turns | `inspect` timelines of freed clans |

### D5
> Standing is the people of a civ's aligned clans and of its units, over the people of every clan and unit. Unaligned clans on a civ's land no longer count (the `land` part of `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses Standing (vision #101).

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D5a | Standing = (aligned clan people + unit people) / (all clan + unit people) | recomputed equals reported within 1e-6 every 10 turns, 2 maps | inspect civs vs clans/units | `qa/standing.py` |
| D5b | raising an army leaves Standing unchanged | change < 1e-6 at the raise | view before/after a raise | led game |

### D6
> The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D6a | AI armies win clans by standing on homes | >0 "marches to win" reasons and army joins on 2 maps | reasons, events | watched games |
| D6b | AI defends its homes | >0 "defend" reasons that end with the home held | reasons, clan civ | watched games |
| D6c | the choices are clever | planner Standing above idle on most civs; no army stuck on one reason 50 turns; no obvious free clan left beside an idle army | sweeps, reasons | judge.md files, watched games |

### D7
> The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the civ that made it unaligned.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D7a | text view names each clan's civ | every clan home in reach has its civ in the view | `play` view | led games |
| D7b | the cue after a release | "one more turn" shown for the freeing civ on the turn of the release, gone a turn later | view text / panel | led game, Sim |
| D7c | inspect gives civ and freed | `civ` = clan.civ and `freed.by` on CLI and page | inspect JSON | CLI vs Sim |

### D8
> `sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing and place beside the AI's, idle's and the piece's.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D8a | Reach run per civ | 21 Reach rows | judge JSON rows | `judge-piece.json` read, sweep code |
| D8b | each row gives Standing and place for Reach, AI, idle, watched | 4 pairs per row | row fields | same |

### D9
> The sweep is evidence for the merge verdict, not the goal. The PR gives doubt and Standing beside main's: on main the two-rule Reach player (`relay/retro/m5/game/reach.py`) ends at 89.5% on small 2, 51.7% on small 6 and 51.9% on medium 8, where the AI on the same civ ends at 33.8%, 26.7% and 16.3%; its games have 0 lead changes, and on medium 8 no rival takes a tile in 250 turns. The control is main's sweep, with the Reach player run on main.

| # | Claim | Number | Observable | Proving step |
|---|---|---|---|---|
| D9a | doubt and Standing given beside main's | both present for the 3 named games, main and piece | judge-main vs judge-piece | the files |
| D9b | control is main's sweep with Reach | judge-main.json has reach rows from main's rules | file | the files |

Put off by steps: evidence.md "This step had no time to tabulate them [per-civ rows and three Red maps], nor medium 8's rival combat takes"; "Not done: judge on a saved page game, and a scripted threat on a second map" (D6, D9).

### What each proving step showed

- Stage tests (`node qa/stages.mjs engine/www/pkg`): `army-wins-a-clan` passed (3 holds held: neutral win at turn 1 with the claimed neutral home still unaligned and Standing 0.51-0.52; release at turn 2; win at the end, 0.61-0.64); `nobody-wins-a-shared-home` passed (2 holds).
- AI games (`node qa/audit.mjs PKG SIZE SEED 200`, piece and control, small 2, 3, 6, medium 8, 9): `qa/tables.md`.
- Idle-led games, every civ, 100 turns (`qa/idle_falls.sh`): `qa/idle-falls-piece.txt`, `qa/idle-falls-control.txt`.
- Page engine under Node (`node qa/page.mjs engine/www/pkg SAVE CLAN`), on the feature game cut at turns 313 and 314 (clan 187, freed by Red from Gold at 312).
- Saves replayed: `digest --game` on both led games matches the page's `Sim.load` digest (382 3a0dd78b641b39ed, 350 2a5569278cb3ce43); `run` on small 11, small 17, medium 3, large 5 to turn 700: no panic, digests match a fresh `digest --turns 700`.

## 3. The two games

Played by this session (no helper tool here), through `sansfiat play` only, with a notes-first helper (`qa/loop.sh`, `qa/auto.py`: march each idle army to the best clan home in reach, raise when the store allows, end 2).

| game | civ | +100 Standing | AI control | idle control |
|---|---|---|---|---|
| feature, small 2 (`qa/feature-small-2.json`) | Red | 45.1% rank 1 | 31.5% rank 1 | 29.1% rank 1 |
| general, small 6 (`qa/general-small-6.json`) | Blue (civ 2) | 43.8% rank 1 | 10.3% rank 3 | 1.4%, fell at +63 |

Feature game, what the player reached: one-warrior armies won 31 clans by army; 6 Gold clans freed; the release cue "one more turn here makes it yours" seen at turns 313 and 366, and the Reach line's "stands on clan 187: end turn there to win it". Where the view stopped the player: the Reach line names one army only; a one-warrior army is "cut off" four steps out on its own land with no word of what a line needs, so armies starve after 2-3 wins; a freed clan was lost when the army left before the second turn end (the cue does not say the army must stay).

Findings by kind (both games):
- **no result**: `{"type":"forage","unit":433}` (general, turn 262) changed nothing in the army's line or pack; `setGift 6` reached no clan in 100 turns (every unaligned clan trades at another market).
- **no choice**: the gift: every turn "reaches no clan at your market" in both games.
- **idle**: none past a march; most `end 2` calls had every army marching.
- **missed line**: no capital attack on Gold in either game (too far for a line to feed).
- Levers never tried: claim, guard, zone (outside the hunt), pillage, archers.

Both games beat the AI floor by 14 and 33 points with one simple rule (send a warrior to the nearest home), and in both a rival AI capital fell early (Blue at +8, Red at +25), the first to Gold, the second to the player's single warrior.

## 4. The page

Chrome is not installed here: the page's wasm `Sim` was driven under Node and the page's own `panels.js` `describe()` was run on its view; **the screen went unchecked**. Played: the feature game's save cut at the release turn (313) and the turn after (314), the Red civ panel's Reach line, `game.inspect('#187')`, Standing, and the stage tests through the Tests door (`Sim.stage_test`). Agreed with the engine: inspect `civ` null and `freed {by 453, from 455, turn 312}`, `freshRelease` true then false; Standing 40.6% in both; digests equal. Disagreed: the cue is a tooltip, not the panel's text; the next turn's tooltip contradicts the clan's record (bug 5). The builders' screenshot `release-panel.png` shows the same: Civ "None (unaligned)", no cue on the panel.

## 5. The bugs, most serious first

1. **An AI civ walks its capital's only army off to defend a clan home and loses its capital** (piece: `units/ai_clans.rs` defend; D6). Repro: `sansfiat play --game /tmp/x.json --seed 2 --size small --civ 1`, then `printf 'end 12\n' | sansfiat play --game /tmp/x.json`: Blue's capital (28 clans, 21%) falls at turn 289 to Gold's 3.4-man army; Blue's army 468 notes at 287 "marches to defend its clans' home at (-2, 4)", then is stopped one step from home. `before-547`: Blue stands. Also `qa/general-small-6.json`: Red's 10.2-man army 418 leaves its capital at 273 ("marches to defend its clans' home at (3, -5)") and again at 275, and the capital falls to a one-warrior army.
2. **A player who only ends turns loses the game at +4** (main shows it too). Repro: `sansfiat play --game /tmp/s6.json --seed 6 --size small --civ 1`, then `end 1` four times: at 254 "the game is over: Blue won ... once your capital fell to Blue, turn +4". The pick's capital line says "no rival army stands". Same on small 9 civ 1 (+5) (`qa/idle-falls-*.txt`).
3. **The AI barely wins clans; medium maps stand still** (D6). `qa/tables.md`: army wins in 200 turns 4 (medium 8) and 2 (medium 9), all clan changes 4 and 6 against 21 and 31 on `before-547`; on medium 8 only one army exists at turn 400, the other two civs raised one warrior each, lost it to hunger and never raised again (`inspect watch-medium-8.json '#745' --turn 400`).
4. **An AI army loops for 340 turns marching on a capital 49 steps away and starving home** (main too). Repro: `sansfiat run --seed 3 --size medium --turns 700 --save /tmp/m3.json --no-events`; `sansfiat inspect /tmp/m3.json '#649' --turn N` at 360, 560, 600, 699: "marches on Red's capital at (9, -18): it outweighs it ... 49 steps away", then "went hungry", "fills its pack at its capital", over and over.
5. **The page hides the release cue in a tooltip, and the next turn contradicts the clan's record** (D7). Repro: `node relay/specs/547/qa/page.mjs engine/www/pkg F313 187` (F313 = the feature game's log cut at 313 end turns): Civ value "None (unaligned)", the cue only in `tip`; on F314 the tip reads "Unaligned: no army of a civ has won it on its home, and no market has joined it" while `freed` is {by Red, from Gold}.
6. **The text view says a freed clan is "lost to" the freer** (`cli/src/view.rs` 75-79): "freed this turn: clan 187 ... by Gold from Red: lost to Gold" (feature game, turn 354) while the clan is unaligned; a release between two rivals reads "watched: Gold freed it" for a leading player.
7. **The clan panel's "whose" is wrong for most clans**: a clan aligned at founding reads "joined the civ by an army or at its market"; the "Won by X's army from Y" branch never fires because a join clears `freed`; a designated clan passed on by `own_clan` reads "founded with it" (`www/panels.js` 373-387).
8. **A freed clan rarely lives to be won or to lean**: 6 of small 2's 7 freed clans merge into another clan within 1-3 turns (replay of `run --seed 2 --size small`, events clanFreed then clanMerged), so D4's freed-clan lean is seldom reached.
9. Minor: a one-warrior army four steps out on its own land is "cut off from its capital" (carries 0.9 of 1.0 food) (feature game turn 281); "is resupplied" and "surrenders" in the same turn for one army (feature game turn 300); `{"type":"raise","n":1000}` passes and raises 2 (main too); the text view still lists a fallen civ's capital under places.
