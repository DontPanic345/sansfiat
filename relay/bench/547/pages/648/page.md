# #547 benchmark, page grade of fc8e955

The build is HEAD fc8e955f6d9ca9d5f8cfe892357a429681876c34, checked out at `D:\lab\grade-648`.
`engine/build-web.sh` and `cargo build --release -p sansfiat` both built cleanly. Nothing in the
page or the CLI broke during the session: no page errors and no CLI failures.

Commands run from `engine/`. In this file, `L` stands for
`node www/play/live.mjs … --dir D:/lab/grade-648/page/live`, and `S` stands for
`target/release/sansfiat.exe`. Three small helpers in `page/scripts/` call the live page's own
`list` and `inspect` over its port and change nothing:

- `clans.mjs Q,R [CIV]` prints each clan's home, `state.civ`, `state.freed` and land, nearest first.
- `q.mjs ID…` prints those things for a few ids.
- `standing.mjs` adds up clans' and units' people by civ and prints them beside the bar.

`live/live.lines.jsonl` has every command with its full printout. Screenshots are in `live/`,
`tests/`, `watch-s2/` and `watch-m8/`, and each file name starts with its turn.

**The moment.** `L start "?size=small&seed=2&run=1"`, then `L lead Red`. At turn 281 Red's
Standing is 21.5% and the store holds 10. At founding Red has 27 clans, every one in reach of its
capital. The nearest unaligned homes are 6 steps out: 2, 10, 56, 325 and 429. The panel's Reach
line names clan 2.

**What limits the setup.** On this map Red's armies can't be fed more than about 4 steps from the
capital. A line of 14 days or more carries less than a warrior eats, and a march eats about 1.35
food a turn per warrior, so a full pack lasts about 3 turns of marching. Every rival home is 5–7
turns away. At the third hungry turn an army loses a warrior, and an army cut off on a rival's
land surrenders at its third hungry turn. The surrender comes before the clan step. Five tries on
the normal game reached the first turn on a rival's home but never the second:

- 459 freed clan 187, and then Gold's army retook it.
- 475 starved on the way.
- 511, 523 and 535 surrendered on arrival.

That is the base game's supply and fighting, not this piece. Fighting is out of scope.

To finish P2, P3 and P5 I set up the same moment again with fighting off:
`S play --game page/nofight/nf.json --seed 2 --size small --civ 1 --no-fight`. That is small 2,
Red led, turn 281. I loaded it into the live page with `L load page/nofight/nf.json` and played it
there. Those parts are marked **[no-fight]** below.

---

## P1: An army alone on an unaligned home makes the clan its civ's. **Met**

What I did:

- t281: `L stepper 'Raise…' 1 warriors go`, which raised army 459. `L select '#459'`, then
  `L right -13,0` to clan 2's home ("9 steps, 3 turns"). Ended turns with `L end 1`.
- t285: raised army 475 with 2 warriors and sent it to (-2,-5), home of clan 401.
- t288: with 475 on (-2,-5), I pressed `L button 'Paint (P)'` and `L click -2,-4`. The zone became
  2 tiles, [338, 339], and covered clan 193's home at (-2,-4). Then `L end 1`.
- t291: raised armies 501 and 502, one warrior each. I sent both with `L right -1,-6` to clan
  429's home, and they arrived together.

What I saw:

- t283→284:
  - The feed said "283 ·✚Clan 2 joins Red: won by Red's army standing on its home".
  - Clan 2's panel showed "Civ Red", with the reason "283 · joined Red: won by Red's army standing
    on its home". `inspect '#2'` gave `state.civ` 453.
  - Clan 39 lives next door at (-14,1) and stayed unaligned. Army 459 had 1 warrior, so its zone
    cap was 1 tile ("Zone not deployed (up to 1 tiles)"), and painting (-14,1) didn't add it.
  - Screenshot: `live/t284-p1-clan2-red.png`.
- t288→289:
  - The feed said "288 ·⬢Red's army at (-2, -5) holds its zone of 2 tiles".
  - Clan 193, whose home is in the zone but not under the army, stayed unaligned (`civ` null).
    Clan 401 under the army had joined Red at 287.
  - Screenshot: `live/t288-p1-zone-475.png`.
- t293→294:
  - Both armies stood on (-1,-6). The feed said "293 ·✚Clan 429 joins Red: won by Red's army
    standing on its home".
  - The panel showed "Civ Red".
  - Screenshot: `live/t294-p1-two-armies-429.png`.

## P2: An army on a rival's clan frees it, then wins it. **Met [no-fight]**

The first half is also shown on the normal game.

What I did on the normal game:

- t285: `L right -13,10` for army 459, to Gold's clan 187.
- 459 reached it at the end of turn 287.

What I saw on the normal game:

- t287→288:
  - The feed said "⚑! Clan 187 is freed from Gold by Red's army: one more turn makes it Red's".
  - The panel showed "Civ None" and "Freed by you: one more turn with an army on its home makes it
    yours".
  - `inspect` gave `state.civ` null and `state.freed` 453.
  - Screenshot: `live/t288-p8-clan187-freed.png`.
- At turn 288 Gold's army came onto the tile and fought ("Red's army retreats from (-13, 10)
  before Gold"). The feed then said "Clan 187 joins Gold: won by Gold's army standing on its home".
- The later tries (475, 511, 523, 535) starved or surrendered on arrival, as described above.

What I did [no-fight]:

- t285: raised army 474 with 6 warriors (`stepper 'Raise…' 2 warriors go`, then `+2` twice on its
  panel). I walked it to Blue's clan 487 at (-2,4) and freed it at 290. Clan 487 then merged into
  clan 461, so the clan moved and I set up again.
- t295: raised army 517 with 8 warriors and sent it with `L right 0,3` to Blue's clan 477 (home on
  Blue's land).
- Then `L right 1,2` to Blue's clan 494, `L right 1,3` away from it for two ends, and `L right 1,2`
  back.

What I saw [no-fight]:

- **Clan 477:**
  - Turn 301 end: "Clan 477 is freed from Blue by Red's army: one more turn makes it Red's".
    `civ` null, `freed` 453.
  - Turn 302 end: "✚Clan 477 joins Red: won by Red's army standing on its home". Screenshot:
    `live/nf-t303-p2-477-red.png`.
- **Clan 494, the second home:**
  - Turn 303 end: freed. The panel showed "Civ None · Freed by you: one more turn…". Screenshot:
    `live/nf-t304-p2-494-freed.png`.
  - The army stood on (1,3) through the ends of turns 304 and 305. Clan 494 stayed `civ` null,
    `freed` 453. Screenshot: `live/nf-t306-p2-494-away.png`.
  - Turn 306 end, the army back on the home: "✚Clan 494 joins Red: won by Red's army standing on
    its home". The panel showed "Civ Red". Screenshot: `live/nf-t307-p2-494-red.png`.

## P3: A clan stays its civ's after the army leaves. **Met**

The rival-land half was shown [no-fight].

What I did: army 459 left clan 2 at turn 285 and never came back. Army 475 left clan 401 at 289.

What I saw:

- Clan 2 was Red's at turns 286, 287 and 288, and still at 314. Screenshot:
  `live/t314-p7-clan2-red.png`.
- Clan 401 was Red's from 290 through 309.
- [no-fight] Clan 477 has its home on Blue's land (land 454). Red won it at 302, and army 517 left
  at 303. It was still Red's at turns 304, 305 and 306 (`q.mjs 477`: `civ=453`). It merged into
  another clan at 306.

## P4: Land alone makes a clan nobody's. **Met**

What I did:

- t295: `L list clans`, then the `clans.mjs` sweep. Clan 56 at (-10,-1) has land 453 (Red's) and
  `civ` null. `L inspect -10,-1` gives the tile's `civ` 453 and lists clan 56 in `here`.
- `L button Red`, `L button 'Claim (P)'`, `L click -9,0`, `L click -9,1`, `Esc`. Clan 70's home is
  at (-9,1). The nearest army, 511, was 3 tiles away and had no zone there. Then `L end 1`.

What I saw:

- Clan 56's panel showed "Civ None" while it lives on Red's land. Screenshot:
  `live/t295-p4-clan56-on-red-land.png`.
- The panel said "the claim adds 1 ((-9, 1)): its land is 45 tile(s)".
- At turn 296, tile (-9,1) had `civ` 453 and clan 70 had `civ` null. The panel showed "Civ None".
  Screenshot: `live/t296-p4-claimed-clan70.png`.

## P5: A shared tile and a scout align nobody. **Met**

The shared tile was shown [no-fight].

What I did:

- t281: `L select '#456'` and `L right -3,-5`. Scout 456 stood on (-3,-5) from turn 282 on.
- [no-fight] t292: `L right 0,2` for army 474, onto Blue's clans 282 and 480. Blue's army 466 was
  standing there.

What I saw:

- Clan 469 moved its home to (-3,-5) at 284. The scout was on its home at the end of turns 284,
  285 and later, and clan 469 stayed "Civ None". Screenshot: `live/t285-p5-scout-on-469.png`. (At
  286 Red's army 475 stopped there in passing and won it.)
- [no-fight] From the end of turn 292 to the end of turn 296, both armies were on (0,2)
  (`inspect 0,2`: units 466 Blue, 474 Red). Clans 282 and 480 stayed `civ` 454 at every end, and
  the feed shows no freeing. Screenshot: `live/nf-t293-p5-shared-0-2.png`.

## P6: Standing counts aligned clans and units. **Met**

What I did: read the bar before and after each raise and each win, and ran `standing.mjs`.

What I saw:

- **Raising changes nothing.** Red's Standing before and after each raise, in the same turn:
  - t281: 21.5% → 21.5%
  - t285: 23.6% → 23.6%
  - t291: 27.3% → 27.3%
  - t294: 29.1% → 29.1%
  - t300 and t306: 29.0% → 29.0%
- **Turn ends.** Standing moves only at a turn's end, for example 21.5 → 22.2 at 281→282.
- **The win.** At P1's win, 283→284, it went 22.5 → 23.5. Clan 2 has 4.38 people.
- **The exact count**, at the win of clan 265 at 314→315:
  - Red's clans and units went from 292.05 to 301.52 people, out of 977.9. Clan 265 is 8.64 of the
    9.47.
  - The bar went 29.9% → 30.8%. `standing.mjs` gives 29.86% → 30.83%, an exact match, and clan
    265's share is +0.88% of the +0.97%.
  - Unaligned clans (359 people) count for nobody.
  - The Standing tooltip says "The people of its clans and units, as a share of everyone. An
    unaligned clan counts for nobody, whatever land it lives on".
  - Files: `live/p6-before.txt` and `live/p6-after.txt`.

## P7: The page and text view show each clan's civ. **Partly**

What I did:

- On the page at t314, `L select` on clans 2, 55, 480, 48, 10 and 39.
- In the text view, `S play --game live/t288-text2.json` with `view` and `why 187`, `why 480`,
  `why 2`, `why 39`, and on t314 with `view`.

What I saw:

- **The page names every clan's civ.**
  - The panels give "Civ Red" (2, 55), "Civ Gold" (480), "Civ Blue" (48) and "Civ None" (10, 39).
  - The map colours each clan's tent cloth by civ. The legend says "clan of no civ (pale cloth)".
  - Screenshots: `live/t314-p7-clan2-red.png`, `live/t314-p7-clan480-gold.png` and
    `live/t314-p7-clan39-none.png`.
- **The text view names a clan's civ only where it happens to list the clan:**
  - Your five largest clans, as "yours since founding".
  - The holders of sources, as "civ 455's clan 480" or "unaligned clan 368".
  - The "unaligned clans in reach of your market", and the freed clans.
- **What the text view leaves out.**
  - Clan 39 is unaligned and outside the market's reach. It is nowhere in the text view, and
    `why 39` gives no civ.
  - Red's clan 2 appears only as the tile "57 (-13, 0)" in "your clans' homes", and in `why 2` as
    the note "joined Red".
  - A rival's clan with no source, such as Blue's 462, is not listed at all. Files:
    `live/t288-text-why.txt` and `live/t314-text-view.txt`.
- So for the trio from this game (Red's 2, Gold's 480, unaligned 39), only the page names all
  three.

## P8: A freed clan shows that one more turn makes it yours. **Met**

What I saw:

- **The page**, on P2's first turn (clan 187, t288):
  - The panel showed "Civ None" and "Freed by you: one more turn with an army on its home makes it
    yours".
  - Screenshot: `live/t288-p8-clan187-freed.png`. Clan 494 [no-fight] showed the same at t304.
- **The text view**, `S play` on the same save (`live/t288-text-view.txt`):
  - It has a "freed clans:" section: "clan 187 at 67 (-13, 10), 4.5 people, freed by you on turn
    287: an army of yours ending a turn on its home makes it yours".
  - `why 187` gives "freed from Gold by Red's army: one more turn makes it Red's".
  - [no-fight] `live/nf-t304-text-view.txt` shows the same for clan 494.
- The text view says "freed" rather than the word "unaligned".

## P9: `game.inspect` gives a clan's civ and who freed it. **Met**

What I did: `L inspect '#187'` at t288, saved as `live/t288-inspect-187.json`, and `L inspect '#494'`
at t304 [no-fight], saved as `live/nf-t304-inspect-494.json`.

What I saw: both give `state.civ: null` and `state.freed: 453`, which is Red.

## P10: The AI wins and defends clans (the floor). **Not met**

What I did:

- Small 2: `L start "?size=small&seed=2&run=1" --dir page/watch-s2`, `lead watch`, then `end 1`
  fifty times, to turn 331. Saved as `watch-s2/s2-t331.json`.
- Medium 8: the same with `?size=medium&seed=8&run=1` in `watch-m8`, turns 280→330. Saved as
  `watch-m8/m8.json`.
- I read the feed with `S replay FILE --events-json`. I read each AI army's panel reasons at every
  turn with `S inspect FILE '#ID' --turn N`, giving `watch-s2/army-reasons.txt` and
  `watch-m8/army-reasons.txt`.

What I saw:

- **The armies' reasons never name a clan**, on either map:
  - "marches on Gold's capital at (-13, 12): it outweighs it"
  - "marches on Blue's capital…" or "…Red's capital…"
  - "marches on the rival army at (-12, 11)"
  - "hungry: it marches home"
  - "a rival army it can't beat is on its land: it stands on its capital"
  - "stopped at (-3, 4): a rival's people are there"
  - No army marches to win a clan or goes back to one of its own.
- **Clans do change hands by armies, but only on the way to capitals.**
  - Small 2:
    - Clans 19 and 89 joined Red, and 495 and 461 joined Blue.
    - "Clan 496 is freed from Blue by Gold's army" at 292, then "joins Gold" at 293.
    - "Clan 495 is freed from Red by Gold's army" at 289. Blue's army then won it at 290.
  - Medium 8: clans 424 (Gold), 750, 152 and 34 (Red) and 432 (Blue) were won from unaligned. None
    was freed or defended.
- **No defence in my led game either.** Gold's army retook clan 187 at 288, but its reason was
  "marches on the rival army at (-13, 10): it outweighs it".
- Screenshots: `watch-s2/s2-t331-watch.png` and `watch-m8/m8-t330-watch.png`.

## P11: The rules are on one or two stage tests. **Met**

What I did: `scripts/p11.mjs`, `p11b.mjs` and `p11c.mjs` open `?tests` in headless Chrome, play
each test with the screen's Play button, and read `game.testState()`. The output is in
`tests/p11.txt`.

What I saw:

- The Tests screen lists two new tests, "army-wins-a-clan" and "nobody-wins-a-shared-home".
  Screenshot: `tests/tests-list.png`.
- **army-wins-a-clan** plays green: "Passed", every hold held, 8 of 8 turns. It wins an unaligned
  clan in one turn and a rival's in two, with time between. Screenshot:
  `tests/army-wins-a-clan.png`.
- **nobody-wins-a-shared-home** plays green, 6 of 6 turns: a shared home and a scout win nobody.
  Screenshot: `tests/nobody-wins-a-shared-home.png`.
- **A copy of army-wins-a-clan with its army swapped for a scout**, run through
  `game.test(obj)`: the scout takes the same moves, and the army-position facts are dropped from
  the holds. It fails on turn 1 with "Failed: on turn 1: (the clan at (-1, 0) is Red's and the
  clan at (1, 0) is Blue's)". Every clan hold fails, so the test hangs on the army. Screenshot:
  `tests/army-wins-a-clan-scout-copy3.png`.

## P12: `sweep --judge` runs the Reach player as a fourth control. **Met**

What I did: started `S sweep --judge --json > page/sweep.json` first. It ran in 84 s, not 15
minutes, with no panics and exit 0.

What I saw:

- Each of the 21 led civs on the seven retro maps has a `reach` row with `standing` and `rank`. It
  sits beside `auto` (the piece's planner), `idle` and `unled` (every civ on the AI). For example:

  | Civ | AI | Auto | Idle | Reach |
  |---|---|---|---|---|
  | small 2, civ 453 | 0.353 #1 | 0.373 #1 | 0.287 #1 | 0.471 #1 |
  | medium 8, civ 744 | 0.121 #1 | 0.115 #1 | 0.098 #1 | 0.222 #1 |

- All 21 rows are in `p12-rows.txt`.

---

## Verdicts

| Check | Verdict | Note |
|---|---|---|
| P1 | met | Clan 2 won, the zone's home stays unaligned, and two armies win clan 429 |
| P2 | met | First turn on the normal game. Both turns and the away-and-back only on a `--no-fight` replay of the moment; on the normal game, armies starved, surrendered or were retaken |
| P3 | met | Clans 2 and 401 hold. The rival-land clan 477 holds [no-fight] |
| P4 | met | Clan 56 on Red's land is "None", and the claimed home of clan 70 stays unaligned |
| P5 | met | The scout on clan 469 changes nothing. The shared home (0,2) holds for 4 ends [no-fight] |
| P6 | met | Raising moves nothing, and the win adds the clan's share exactly |
| P7 | partly | The page names every clan's civ. The text view names only the clans it happens to list (not 39, a sourceless rival clan, or clan 2 by id) |
| P8 | met | The page and the text view both say that one more turn makes it Red's ("freed", not "unaligned") |
| P9 | met | `state.civ` null and `state.freed` 453 |
| P10 | not met | AI armies march on capitals and armies. No reason names a clan, and no army defends one |
| P11 | met | Two new tests pass, and the scout copy fails on its clan holds |
| P12 | met | A Reach row with Standing and rank for all 21 led civs |

Nothing broke on the page or in the CLI.

The `Raise…` stepper raised at most 2 warriors a press whatever count I gave, so I raised bigger
armies by pressing it on the army's panel again.
