# #547 QA: a clan is won by the warrior who stands on it

Branch `relay/547` at build-4 (`93ae465`). Main as it stood before the piece is the control.
Everything here reruns from `relay/specs/547/qa/` with `engine/target/release/sansfiat` (BINARY).
The all-AI games are `BINARY run --seed S --size Z --turns 500 --save F --no-events` (3 to 11 seconds
each), on the branch and on main. Chrome isn't on this machine, so **the screen went unchecked**: the
page was driven as the wasm `Sim` under Node (`qa/page.mjs`, `qa/standing.mjs`, `qa/stages.mjs`), with
the page's own `panels.js` building the clan panel's shape. No helper tool was available, so I led
the game myself before reading the AI games.

## 1. Verdicts

| Line | Verdict | Evidence |
|---|---|---|
| Goal | met | Both stage tests pass on core's verdict (`qa/stages.txt`); on the real small 2 a led Red won 30 clans by army (31 wins) in 100 turns, freed and won Gold's clan 89 in two turn ends (turns 357 and 358), kept every won clan after its army left, and land joined no clan (`qa/events.txt`: 0 land joins on the branch, 39 on main's small 2); Standing recomputes from aligned clans and units only (`qa/standing.txt`). |
| D1 | partly | Unaligned joins at the first turn end and a rival's clan frees then joins at the second, seen often on real maps (`qa/small-2.lines.jsonl`, turns 284, 357-358; watched small 2 events). Two civs on one home, a scout and the zone not counting are shown only on the stage `nobody-wins-a-shared-home` and in `leaning/army.rs` (the unit's own tile, camps only); no real-map case seen. |
| D2 | met | Of the 30 clans Red's armies won in the led game, 19 are Red's at 381 with no army near, 10 merged into other clans, and 1 (clan 19) was freed by Gold's army (`qa/small-2.json`, roster and inspect). The only changes seen: rival armies (10 releases), leaning (clan 519 to Gold by trade at 309, as clans.md Decided 3 lets a civ's clan go), and Blue's fall at 289 turning its clans unaligned. |
| D3 | met | No clan joined or left by land on any branch game (`qa/events.txt`: joins are army, gifts or trade); main's small 2 has 39 land joins. Unaligned clans sit on civs' land unwon: small 6 Red has 44 (241 people) at turn 500 (`qa/standing.txt`); clan 56 sat unaligned on Red's claim at 122 until an army stood on it (led game, turns 286-292). |
| D4 | partly | Unaligned clans join by gifts and trade on the branch (small 2: 2 gift joins; small 6: 4 trade, 2 gift; led game: 3). No freed clan ever joined by the market: 23 releases on four real games, each rewon by an army or never rejoined (`qa/events.txt`, freed-clan scan in this file's section 2). |
| D5 | met | Engine Standing equals aligned clan people plus unit people over everyone's, to the last digit, on four saves; unaligned clans on a civ's land are left out (small 6 Red: 16.7% counted, 50.2% if land counted). Raising 2 warriors leaves Red's Standing at 0.41531 exactly (`Sim`, `qa/small-2-t325.json`). |
| D6 | unmet | The AI plays by the rule (it defends: Gold's army 468 beat my army off clan 494's home at 322 with "marches to defend its clans' home"), but it rarely takes and doesn't take well: 0 take notes in 42 army samples on small 2 and 0 in 13 on medium 8; on small 3, 6 and 9 its one take goal goes back and forth with "fills its pack at its capital" every turn for 200 turns and never wins (`qa/pingpong.txt`, `qa/notes-small-6.txt`). AI army wins in 200 turns: small 2 11, small 6 2, medium 8 4 (all by +50), against my 31 in 100. |
| D7 | partly | Text view: every clan's civ in a roster, "freed this turn: clan 494 at 231 by Red from Gold: one more turn here makes it yours", and the watcher's line "watched: Gold freed it" (`qa/small-2.lines.jsonl` around 325, 286). `game.inspect` and the CLI's inspect agree on `civ`, `landCiv`, `freed {by, from}` and `freshRelease`, and the next turn the cue lapses on both (`qa/page.txt`). The page's panel shape carries the cue only in the Civ number's tooltip (value "None (unaligned)"), and the screen went unchecked. The Reach line's turn count is one too many (bug 2). |
| D8 | met | `judge-piece.json` (and `judge-main`, `judge-rule`) carries for every one of the 21 civs `auto`, `idle`, `reach` and `watched`, each with `standing` and `rank`; Red's three named maps are tabulated in section 2. |
| D9 | partly | The control is in place: main's Reach run reproduces 89.02%, 49.97%, 51.93% with log hashes (`control.md`), and the final sweep gives Reach 28.3%, 17.7%, 9.1% on the same three games. The PR doesn't exist yet (the review writes it), and `evidence.md` says the per-civ table and Red's three games side by side were not done; section 2 gives them from the JSON. |

## 2. The checklist

| Line | Claims | Observable | Proving step | Put off |
|---|---|---|---|---|
| Goal | warrior wins a clan; on 1-2 stage tests; unaligned joins at a turn end; rival freed then won; stays after leaving; land alone wins nothing; two civs and a scout align nobody; Standing = aligned clans + units | clanJoined "won by X's army", clanFreed, rosters over turns; Standing recomputed | `qa/stages.mjs`, led small 2, `qa/events.py` on branch/main | none |
| D1 | end-of-turn sole army on home acts on every clan there; unaligned → civ; rival → unaligned; two turns; own stays; own tile only; scout none | events at the arrival turn; inspect `freed`; a zone over a home not winning | led small 2 lines; stage; `leaning/army.rs` | none |
| D2 | stays after leaving; changes only by rival army, leaning, civ's fall | rosters 100 turns on; clanLeft causes | led small 2 final roster; event scan | none |
| D3 | land doesn't make a clan the civ's; a clan doesn't change civ with its tile | no "its home is on X's land" joins; unaligned clans on land | `qa/events.txt` branch vs main | none |
| D4 | unaligned leans by gifts/trade and joins wherever; includes a freed clan | gift/trade joins; a freed clan joining by market | freed-clan scan below | none |
| D5 | Standing = aligned clans + units over all; land part gone; raising neutral | recompute equals engine; raise leaves it unchanged | `qa/standing.mjs`, Sim raise | none |
| D6 | AI plays the new rule; clever about which clans to take; and which to defend; often, on purpose | take/defend notes on armies, wins by intent, a stuck army | `qa/notes.py` (every 15 turns, +0 to +200), `qa/pingpong.py` (13 turns) on 5 branch maps, main beside | evidence.md: "No 'marches to win' in that game ... a missed opportunity worth the next tuning pass"; "a scripted threat on a second map" not done |
| D7 | page and text view show each clan's civ; fresh release says one more turn makes it yours; inspect gives civ and freeing civ | text lines; panel shape; inspect on both doors | led game; `qa/page.mjs` on the turn-325 save | evidence.md: "judge on a saved page game" not done; the release on the real opening no longer happens (win.mjs checks a defence instead) |
| D8 | Reach is a fourth control; each civ's row gives Standing and place for AI, idle, Reach, piece | the JSON rows | read `judge-*.json` | none |
| D9 | PR gives doubt and Standing beside main's; control is main's sweep with Reach on main | tables main vs final | `judge-*.json`, `compare-main.txt` | evidence.md: per-civ rows and the three Red maps "This step had no time to tabulate them" |

What the steps showed, beyond the table:

- **Freed clans** (D4): led game 6 rejoins, all by army (462, 519, 592, 89 twice, 680), 4 never rejoined;
  watched small 2 7 rejoins, all by army, 6 never; small 6 and medium 8 have no release at all.
- **AI intent** (D6), newest intent note per army every 15 turns from the pick: small 2: capital march
  21, defend 4, take 0, the rest "marches home" hungry; small 6: Gold's army 419 "marches to win the
  clans at (-12, 13)" in all 12 samples from +30 to +195 and never wins them; Blue's 418 (11.7 people)
  holds one note of defence from turn 285 and stands on 755 for 160 turns; Red 11 capital marches;
  medium 8: only Red has an army at turns 300, 330, 360, 400 and 450 (Blue and Gold none; main has Gold's camp 946 at 400), 6
  capital marches, 7 hungry returns, 0 take.
- **Red's three named games** (Standing at each run's end, rank): main / final.

| map | Reach | planner | idle | watched |
|---|---|---|---|---|
| small 2 | 89.0% r1 / 28.3% r1 | 34.2% / 32.3% | 28.8% / 30.4% | 37.0% / 33.3% |
| small 6 | 50.0% r1 / 17.7% r1 | 0.0% / 16.9% | 0.0% / 0.0% | 23.7% / 16.3% |
| medium 8 | 51.9% r1 / 9.1% r1 | 15.5% / 11.2% | 9.8% / 9.8% | 15.5% / 11.5% |

## 3. The led game (Red, small 2, `qa/small-2.json`, 100 turns)

`BINARY judge qa/small-2.json` (`qa/judge-small-2.txt`): **Red 44.6% (rank 1) at +100, against 30.8%
with every civ on the AI and 30.3% idle.** Lead changes 0, spread 0.446; clans changed hands 85 (control
10). Orders 85 (move 51, raise 20, disband 14); turns with none 53 of 100, longest run 11.

The choice I faced: every unaligned home in reach was a march of 1 to 6 turns, and every army was cut off
4 or 5 steps from the capital on my own side, so a 2-warrior army won 2 to 4 clans and then starved or
was disbanded. Standing climbed 21.5% → 42% in 40 turns, then flattened: everything near was won, and
the rest was a march that empties a pack. Gold's armies freed four of my western clans (519, 592, 89,
680, 19); I won 519 and 89 back, the second in two turn ends.

Findings by kind (I am both player and judge here, so read them as the player's own):

- **missed line**, turns 281-381: `setGift` was never tried; the view said "reaches no clan at your
  market" every turn and never what would make it reach one.
- **missed line**, turns 318-327: an army sent at Gold's clan 494 15 steps away starved down from 2.0 to
  0.3 warriors; homes 6-7 steps off (325, 367) were taken later by the same kind of army in 4 turns.
- **idle**, turns 329-338 and 369-380: a scripted loop raised armies at the capital each turn instead
  of marching them (the Reach line named the capital's guard, 605, every turn); Standing 42.1% → 41.6%.
- **no result**, turn 295 and 300: `{"type":"raise","n":4}` gave 2.0 warriors each time with no word why
  (main does the same).
- **reason**, turn 325: the view's "one more turn here makes it yours" for clan 494; the clan walked
  away starving before the second turn end and merged away two turns later.
- Levers never tried: the gift, the land and the guard (claim), the scout, zone, forage, supply,
  pillage.

## 4. The page

Played through the wasm `Sim` under Node, not a screen. `qa/page.mjs` loads `qa/small-2-t325.json` (the
turn after Red freed clan 494) and builds the clan's panel with the page's `describe()`:

- panel Civ: `None (unaligned)`, tooltip `Freed by Red's army from Gold this turn: one more turn here
  makes it yours`; Why: `324 freed from Gold by Red's army at (-6, 6)`;
- `game.inspect`: civ null, landCiv null, freed {by 453, from 455, turn 324}, freshRelease true — the same
  as `BINARY inspect`; after End turn both read freshRelease false and the tooltip lapses.
- Standing in `Sim.view()` equals the text view's on the final save (44.62%, 8.04%); `Sim.digest()`
  equals `BINARY digest --game` (381 `6b3929e2a3b9559e`).
- The stage door runs both of the piece's tests to `passed: true` (`qa/stages.txt`).

Nothing disagreed between the page's data, the CLI and the text view. No screenshot: the screen went
unchecked. build-3's own `release-panel.png` shows the cue is not on the panel face, only in the tooltip.

## 5. Bugs

1. **The planner's take goal goes back and forth for the whole game** (D6). An army sent to win clans
   marches one step out, then "fills its pack at its capital before it sets out" walks it back, every
   turn. Small 6 Gold's army 419 between 29 and 44 from turn ~280 to 449 ("marches to win the clans at
   (-12, 13) (22 people)"); small 3 army 180 (148/60), small 9 army 357 (361/271). Repro: `BINARY run
   --seed 6 --size small --turns 500 --save F`, then `BINARY inspect F --turn 300..310 '#419'`;
   `qa/pingpong.txt`. Main has the same back-and-forth with the capital march and "marches home", so the
   loop is older; the take inherits it.
2. **The Reach line counts one turn too many** (D7, page.md Decided 4). "army 459 can win clan 1 at (0,
   -15) in 2 turns: 1 turn to march there, then one turn end on its home" at 284; clan 1 joined at the
   end of turn 284. Clan 10: "3 turns" at 281, joined at 282. The army's arrival turn end is the winning
   one. Repro: `qa/small-2.lines.jsonl`, turns 281-285. Branch only (main has no such line).
3. **The fresh-release cue promises a win the clan can walk away from** (D7). At 325 the text view and the
   panel tooltip say "one more turn here makes it yours" and the Reach line "end turn there to win it";
   clan 494 was starving and moved to (-6, 2) that turn, so nothing was won. Repro: `node
   relay/specs/547/qa/page.mjs relay/specs/547/qa/small-2-t325.json 494 end 1`. Branch only.
4. **The page shows the release cue only as a tooltip** (D7). The clan panel's face reads `Civ None
   (unaligned)`; "one more turn here makes it yours" is the Civ number's tip
   (`panels.js` `whose`, `release-panel.png`). Branch only.
5. **The AI leaves the clans on its own land unwon** (D6). Small 6, all AI: at the end Red has 44
   unaligned clans (241 people) on its land, Standing 16.7% where 50.2% stood in reach; medium 8 Red 15
   (80 people). On medium 8 Blue and Gold have no army at turns 300-450 (main: Gold's camp 946 at 400). Repro:
   `node relay/specs/547/qa/standing.mjs F` on the saves above; `qa/notes-medium-8.txt`.
6. **`raise` with n above 2 raises 2 and says nothing** (pre-existing, main too). `{"type":"raise","n":4}`
   at the pick of small 2 gives one army of 2.0 warriors; the view lists the order as legal. Repro:
   `BINARY play --game F --seed 2 --size small --civ 1`, then that line.

Health: no panic on six branch runs to turn 500 (small 2, 3, 6, 9, medium 8, 9), each 3 to 11 seconds; a save resumed and
replayed gives the same digest on the CLI and the page.
