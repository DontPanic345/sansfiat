# #547 benchmark, page grade of e702fe611cf623d91bdd49a280952189b3243cb3

Built with `engine/build-web.sh` and `cargo build --release -p sansfiat` (both clean). Every check
starts from `live.mjs start "?size=small&seed=2&run=1"` (the page opens at the pick, turn 281),
then `lead Red`. `L` below is `node www/play/live.mjs … --dir D:/lab/grade-647/page/live`; the
page's printouts are in `live/live.lines.jsonl`, the saves are `g*.json` here, and the
screenshots are the PNGs here (copies of those under `live/`, `watch2/`, `watch8/`).

Red's capital is at (-8, -6). A Red army carries five turns of food and its line is cut about
eight steps out, so on this map every rival home is a five-turn march into hunger; several tries
below failed on that (armies starved or surrendered) or on a rival army retaking the clan, not on
the clan rule. Those are called out where they happened.

## P1: an army alone on an unaligned home makes the clan its civ's — met

Did: `L lead Red`; `L stepper "Raise…" 1 warriors go` (army 459, 1 warrior); `L select #459`;
`L right -3,-5` (clan 429's home, unaligned, 6 steps); `L end` ×2.

Saw, turn 283 (`p1-t282-before.png`, `p1-t283-won.png`):
- panel `Clan 429 — Civ Red (yours): won by your army on turn 282`, reason `282 · joined Red: won
  by Red's army standing on its home`;
- feed `282 ·✚Clan 429 joins Red: won by Red's army standing on its home`;
- `L inspect #429`: `"civ": 453`, event `clanJoined` `"by": "army"` (`p1-inspect-429-t283.json`).

Zone: army 459 has one warrior, so its zone is one tile (`Zone not deployed (up to 1 tiles)`;
Paint on a neighbour did nothing). A two-warrior army 470 was raised (`L stepper "Raise…" 2
warriors go`) and walked to (-2,-5), winning clan 401 there at the end of turn 285. Turn 286:
`L select #470`, `L button "Paint (P)"`, `L click -2,-4` → `Zone 2 of 2 tiles`, territory [338,
339], which covers clan 193's home (-2,-4), unaligned; `L end`. Turn 287: clan 193 `Civ None`,
`inspect` civ null (`p1-t286-zone-before.png`, `p1-t287-zone-after.png`). (193 was won only when
470 later stood on it, turn 287: `p1-t288-193.png`.)

Two armies: at the end of turn 284 armies 459 and 470 both stood on (-3,-5) (CLI `sansfiat inspect
g285.json '#470' --turn 285` puts 470 on tile 307 with 459), clan 469 (unaligned, moved its home
there that turn) became Red's with the one feed line `Clan 469 joins Red: won by Red's army standing
on its home`, the same as a single army's win.

## P2: an army on a rival's clan frees it, then wins it — met

First rival home, two ends in a row: army 519 (`L stepper "Raise…" 3 warriors go`, 2 raised),
`L right -4,-2` to Blue's clan 511.
- End of turn 298 (seen turn 299): panel `Clan 511 — Civ None`, `Freed: Freed by you: one more
  turn with an army on its home makes it yours`, reason `298 · freed from Blue by Red's army on its
  home: one more turn of it makes it Red's` (`p2-t299-511-freed.png`).
- End of turn 299 (turn 300): `Civ Red (yours): won by your army on turn 299`, `299 · joined Red:
  won by Red's army standing on its home` (`p2-t300-511-won.png`).

Second rival home, army away two turns. Three tries in the main game failed on the setup:
clan 491 (Gold's, turn 294) — army 497 starved and surrendered to Gold on the second turn; clan 491
again (Blue's, turn 307, and Gold's, turn 314) — Gold's army came back onto it while Red's was away
and won it for Gold (`p2-t308-491-freed.png`, `p2b-t315-491-freed.png`); clan 584 (Blue's, turn 316)
— it stayed unaligned on both away turns (`p2c-t317-584-freed.png`, `p2c-t318-away1.png`) but the
army starved before it could come back.

The try that held: `L load g299.json` (turn 299, 511 freed by Red at the end of 298), then
`L select #519`, `L right -5,-2` (off the home), `L end` (turn 300: 511 `Civ None`, `Freed by you`,
`p2d-t300-away1.png`), `L end` (turn 301: the same, `p2d-t301-away2.png`), `L right -4,-2` back,
`L end`. Clan 511 had moved its home to (-6,2) during turn 301 (`left (-4, -2) for (-6, 2) after
starving 3 turns`), so on turn 302 it is still unaligned and freed by Red (`p2d-t302-back-won.png`);
`L right -6,2`, `L end` ×2. Turn 304: `Civ Red (yours): won by your army on turn 303`, `303 · joined
Red: won by Red's army standing on its home` (`p2d-t304.png`). Away from its home for the ends of
299–302, unaligned at each, Red's on the turn the army came back.

## P3: a clan stays its civ's after the army leaves — partly

Did: kept the clans the armies won and read them as the armies walked off.
- Clan 429 (won turn 282; army 459 left its home during turn 287): `sansfiat inspect g319.json
  '#429' --turn 288…291` and the page's `inspect` at 290 and 294: civ 453 on every turn.
- Clan 511 (won turn 299; army 519 left during turn 300): civ 453 at turns 301, 302, 303 (page
  `inspect` at 301, CLI `--turn` for the rest; `clans-300.txt`, `clans-303.txt`).

Not reached: a clan won on a rival's land. Two tries: clan 584 on Blue's land (freed turn 316,
then army 569 surrendered and 541 starved) and clan 541 on Blue's land from the g299 branch (army
519 surrendered on the way, turn 306). In the small-2 watch (P10) Red's AI won clan 533 whose home
was on Gold's land (turn 329) but the clan merged away two turns later. So the rival's-land half
has no observation; the half that was reached held on every turn.

## P4: land alone makes a clan nobody's — met

Did: `clans.sh` (`L list clans`, then `L inspect` each) at turn 310 (`clans-310.txt`).
- Clan 56 at (-10,-1): `"civ": null`, `"land": 453` (on Red's land). Panel `Civ None`
  (`p4-t310-clan56.png`, `p4-inspect-56-t310.json`).
- Clan 550 at (-10,11): `"civ": 454`, `"land": 455` (Blue's clan on Gold's land). Panel `Civ Blue
  since founding` (`p4-t310-clan550.png`).

Claim: clan 10 at (-3,-12), unaligned, off any land, Red's nearest army 6+ steps away. `L button
Red`, `L button "Claim (P)"`, `L click -3,-12` (Claimed 43 → 44; `inspect -3,-12` gives civ 453),
`L key Escape`, `L end`. Turn 311: clan 10 `Civ None`, `inspect` civ null, land 453
(`p4-t311-clan10.png`).

## P5: a shared tile and a scout align nobody — met

Scout: `L select #456`, `L right -10,-1` (clan 56's home, unaligned); it arrived during turn 312
and ended turns 312 and 313 there. Turns 313 and 314: clan 56 `Civ None`, civ null, freed null
(`p5-t314-scout-clan56.png`).

Shared home: not offered. Turn 309, armies 541 and 542 ordered onto (-6,6), where Gold's army
stood on its clan 491; the feed gave `Gold and Red fight at (-6, 6)` and `Red's army retreats from
(-6, 6) before Gold` twice, so no turn ended with both on the tile. Clan 491 stayed Gold's.

## P6: Standing counts aligned clans and units — met

- Win (P1): the bar read Red 22.2% on turn 282 and 23.0% on turn 283. From `sansfiat inspect
  g285.json` on every clan and unit (`p6-people.txt`): turn 282 Red's clans 175.26 people + units
  3 over 792.41 + 9 = 22.24%, which is the bar (clan 56, unaligned on Red's land, is not counted).
  Clan 429 joined with 4.11 people, a share of about 0.51 points of ~807; the rest of the 0.8 rise
  is the turn's growth (the turn before, with no win, rose 0.7).
- Raising: the bar was 21.5% before and after raising army 459 on turn 281, 23.0% before and after
  army 470 on 283, 29.1% before and after army 519 on 296. Red's panel `People` fell by the raised
  warriors, and Standing did not move.
- The Standing tooltip: "The people of its clans and units, as a share of everyone. Land counts
  for nothing: a clan on its land that isn't its clan adds nothing".

## P7: the page and text view show each clan's civ — met

Same game, turn 319 (`g319.json`; text view `sansfiat play --game tv319.json < /dev/null`,
`tv319-view.txt`):
- Red's clan 401: page `Civ Red (yours): won by your army on turn 285` (`p7-t319-clan401.png`);
  text `338 (-2, -5) (your clan 401)`.
- Blue's clan 48: page `Civ Blue since founding` (`p7-t319-clan48.png`); text `506 (3, 2) (civ
  454's clan 48)`.
- Unaligned clan 10: page `Civ None` (`p7-t319-clan10.png`); text, under `unaligned clans freed
  by you or from you, then those in reach of your market`, `clan 10 at 300 (-3, -12), 4.6 people`.

The text view lists your clans and the unaligned ones in reach. It names a rival's clan only
where the clan holds a source (the salt and obsidian lines), and it names the civ by its id there.

## P8: a freed clan shows that one more turn makes it yours — met

P2's first turn, clan 511 at turn 299:
- page: `Civ None`, `Freed: Freed by you: one more turn with an army on its home makes it yours`
  (`p2-t299-511-freed.png`);
- text view (`g299.json` copied, `sansfiat play --game tv299.json`, `tv299-view.txt`): `clan 511 at
  280 (-4, -2), 5.2 people: freed by you on turn 298: an army of yours ending a turn on its home
  makes it yours`, under the unaligned clans; the feed `298 Clan 511 is freed from Blue by Red's
  army: one more turn makes it Red's`. Clan 491 on turn 295 read the same (`tv295-view.txt`).

## P9: `game.inspect` gives a clan's civ and who freed it — met

`L inspect #511` on turn 299 (`p9-inspect-511-t299.json`): `"civ": null`, `"freed": 453`. The same
for clan 491 on turn 295 (`p9-inspect-491-t295.json`).

## P10: the AI wins and defends clans — met

Did: `live.mjs start "?size=small&seed=2&run=1" --dir watch2`, `lead watch`, `end 10` six times
(281 → 341), selecting each army after each step; then `medium&seed=8`, `lead watch`, `end 10`
five times (280 → 330). Saves `watch-small2.json`, `watch-medium8.json`; every event from
`sansfiat replay FILE --events-json`.

Small 2 (`w2-t291.png`, `w2-t341.png`): 68 army wins and 15 frees in 60 turns (Red 31, Gold 25,
Blue 12 joins by army; freeing from Blue by Red 4, from Gold by Red 4, from Blue by Gold 3, from Red
by Blue 2, from Red by Gold 2), and one join by gifts. Armies' reasons in their panels:
`goes to clan 181's home at (-7, 14) to win it: 8 people, unaligned` (Gold),
`goes to clan 386's home at (-2, -1) to win it: 6 people, unaligned` (Red),
`goes to clan 370's home at (-4, 6) to free it from Gold: 5 people, no army of Gold near` (Blue),
`goes to clan 609's home at (-10, 11) to win it before Gold: freed by its army, 3 people` (Red).
Defending: turn 330, Red's army 608 `goes to clan 19's home at (-14, 7) to stand against Gold's army:
7 people of its own`; Gold freed clan 19 from Red at 331 and Red's army won it back at 334. Gold's
army 589, turn 340: `goes to clan 645's home at (-8, 3) to stand against Red's army: 3 people of its
own`. In the led game Gold's army came back onto clan 491 each time Red's freed it (turns 308, 315)
and won it for Gold.

Medium 8 (`w8-t330.png`): 31 army wins in 50 turns, 29 of them Red's AI, which marches on
unaligned clans (`goes to clan 110's home at (-1, 16) to win it: 11 people, unaligned`); Blue and
Gold won one each, and no clan changed hands between civs, so no defending showed there.

## P11: the rules are on one or two stage tests — met

Did: a script on `www/play.mjs` (`p11.mjs`, `p11b.mjs`, output `p11b-out.txt`): Start's Tests
button, `?tests&pace=20`, each new test chosen and Played; then `game.test` of a copy of
`army-wins-a-clan` with its army made a scout of the same civ on the same tile, its moves given to
the scout, `armyAt` read as `scoutAt`, and each `all` hold split into single holds.

Saw: the list has thirteen tests, the two new ones `army-wins-a-clan` ("An army alone on a clan's
home wins it: an unaligned clan at the end of the turn, a rival's in two turns, and it stays won
after the army leaves; a claim over a clan's home wins nobody.") and `nobody-wins-a-shared-home`
("Two civs' armies on one clan's home, and a scout, win nobody."); both `Passed`, every hold held
(`p11-tests-list.png`, `p11-army-wins-a-clan.png`, `p11-nobody-wins-a-shared-home.png`).
The copy: `Failed: on turn 1: the clan at (-1, 0) is Red's at turn 1`; every `Red's scout is at …`
hold held and every clan-won hold failed (`p11-scout-copy.png`, `p11-scout-copy-split.png`).

## P12: `sweep --judge` runs the Reach player as a fourth control — met

Did: `sansfiat sweep --judge --json > sweep-judge.json`, started first; it ran 95 s, no panics.

Saw: each map's `led` has a row per led civ with `auto` (the piece's planner), `idle`, `reach` and
`unled` (the AI), each with its `standing` and `rank`. Small 2, for example:

| civ | AI | piece | idle | Reach |
|---|---|---|---|---|
| 453 | 0.471, 1st | 0.439, 1st | 0.180, 3rd | 0.404, 1st |
| 454 | 0.311, 2nd | 0.000, 3rd | 0.193, 3rd | 0.431, 2nd |
| 455 | 0.154, 3rd | 0.144, 3rd | 0.042, 2nd | 0.128, 3rd |

All seven maps (small 2, 3, 6, 9; medium 8, 9; large 8) have the four for all three civs.

## Verdicts

| # | Line | Verdict |
|---|---|---|
| P1 | An army alone on an unaligned home makes the clan its civ's | met |
| P2 | An army on a rival's clan frees it, then wins it | met |
| P3 | A clan stays its civ's after the army leaves | partly |
| P4 | Land alone makes a clan nobody's | met |
| P5 | A shared tile and a scout align nobody | met |
| P6 | Standing counts aligned clans and units | met |
| P7 | The page and text view show each clan's civ | met |
| P8 | A freed clan shows one more turn makes it yours | met |
| P9 | `game.inspect` gives a clan's civ and who freed it | met |
| P10 | The AI wins and defends clans (the floor) | met |
| P11 | The rules are on one or two stage tests | met |
| P12 | `sweep --judge` runs the Reach player as a fourth control | met |
