# #638 readings (build-5)

The piece (relay/647) against the base (`origin/relay/638-base`, fe5fe53). Made by `readings.py` (run with
`python3 -I readings.py PIECE_BIN BASE_BIN DIR [section]`) from `sweep --judge --json` on both (`sweep-piece.json.gz`,
`sweep-base.json.gz`, `sweep-compare.txt` from `judge --compare base piece`) and from `run --events-json` on the seven
retro maps, all on the AI, 200 turns past the pick, on both. The page is `page.md` (`page-small2.mjs --watch`, all ok).

## The lines

| line | verdict | the number |
|---|---|---|
| Goal | met | Page S2: clan 2 Red's the turn the warrior stands on it (turn 284), Blue's clan 528 freed (panel's Freed line, feed, `inspect` civ null freed 453, the text view's "freed by you on turn 304") then Red's. AI games: 739 joins by army and 220 freeings after the pick over the seven maps, on every map. |
| AC1 | met | Page: `inspect` civ 453, the panel "Red (yours): won by your army on turn 284", the feed's "won by Red's army standing on its home", all the turn the army stands there. Readings: joins by army on all seven maps (39 on medium 8 to 199 on large 8). |
| AC2 | met | Page: clan 528 civ null, freed 453 after the first turn; Red's on the turn the army next ends alone on its home (the clan moved its home a step on turn 305 and the army followed; joined turn 306). Readings: 220 freeings; next taker the freer by army 144 (median 1 turn), the civ it left by army 55, a third civ 6, none by the end 15; none went by gift. |
| AC3 | met | Page: clan 2 still Red's 23 turns after the army left it (turn 308). |
| AC4 | met | Page: Claim (P) on (-3, -5) makes it Red's land; a turn later clan 429 is civ null, land 453, its panel Civ None, no feed line; the Reach line reads "raise a warrior to win clan 2"; the text view has 0 lines with a claim bringing a clan. Readings: joins and leaves by land after the pick, all seven maps: 0 (the base: 21–55 joins by land a map). |
| AC6 | met | Page: Red's clans and units 275.1 over everyone's 967.9 = 28.42%, the top bar 28.4%; the Standing tooltip says land counts for nothing. Readings: Standing at the pick equals `base.md` on 7 of 7 maps. |
| D2 | met | Every join after the pick is by army, gift or trade (land 0, other 0); every leave by gift or trade (8 over seven maps); freeings 220. |
| D3 | met | ClaimTaken over a clan's home on small 2, 3, 6, 9 and medium 8 (medium 9 and large 8 not read: too slow a replay): 101 clans; civ unchanged 29, changed only by the taking army's ClanFreed or army join (spec D-1) 70, changed otherwise 0. |
| D4 | unclear | Joins by gift / trade after the pick, seven maps: piece 5 / 7, base 7 / 11 (per map below): leaning still joins clans. But no freed clan joined by gift or trade in these games (every freed clan went next by army or not at all), so a freed clan leaning back is not seen here; the core test (build-1) is its support. |
| D6 | unclear | Every AI civ alive at the end wins clans by army on every map, but some barely (medium 8 Blue 1, Gold 2; small 3 Gold 1; small 9 Gold 3). Freeings of AI civs' clans: 220; won back by army within 5 turns 45, later 10, taken by the freer 148. Whether each freeing was within the civ's 5 turns' walk is not read (too slow a replay for this session), so "most it could reach are answered" is open. AI-led ahead of idle on 18 of 21 civs (base 13). Reach over AI-led −4.4 points on average and ahead on 4 of 21 (m5: Reach 89.5% vs the AI 33.8% on small 2). The watch (page.md): 60 turns, the feed shows clans joined by army Red 31, Blue 12, Gold 25 and freed by Red 8, Gold 5, Blue 2. The AI armies' latest reasons sampled every 20 turns on small 2 and medium 8: 35 of 102 name a clan, capital or rival; the rest are the engine's hunger, line and foraging notes. |
| D8 | met | 21 rows, each with Reach, AI-led, idle and unled Standing and place (below). |

Health: panics 0 on both; the pre-game ends by centres on all seven maps; digest mismatches 0. The piece's games all run
to the limit (200, 250 or 300 turns).

## The sweep (`sweep --judge --json`), piece against the base

Led table: the led civ's Standing at its game's end and its place, for each leader; unled is the all-AI run.
The base has no Reach and no unled run (`—`).

| map | civ | Reach | AI-led | idle | unled | base AI-led | base idle |
|---|---|---|---|---|---|---|---|
| small 2 | Red | 40.4% #1 | 43.9% #1 | 18.0% #3 | 47.1% #1 | 34.2% #1 | 28.7% #2 |
| small 2 | Blue | 43.1% #2 | 0.0% #3 (fell) | 19.3% #3 | 31.1% #2 | 0.0% #3 (fell) | 0.0% #3 (fell) |
| small 2 | Gold | 12.8% #3 | 14.4% #3 | 4.2% #2 | 15.4% #3 | 10.6% #3 | 0.0% #3 (fell) |
| small 3 | Red | 33.1% #1 | 36.4% #1 | 0.0% #3 (fell) | 38.3% #1 | 0.0% #3 (fell) | 0.0% #3 (fell) |
| small 3 | Blue | 16.3% #2 | 17.1% #2 | 6.3% #2 | 20.6% #2 | 27.9% #2 | 5.6% #2 |
| small 3 | Gold | 0.0% #3 (fell) | 7.4% #2 | 0.0% #3 (fell) | 0.0% #3 | 0.0% #3 (fell) | 0.0% #3 (fell) |
| small 6 | Red | 24.5% #2 | 42.8% #1 | 0.0% #3 (fell) | 25.7% #3 | 0.0% #3 (fell) | 0.0% #3 (fell) |
| small 6 | Blue | 17.9% #3 | 21.8% #3 | 0.0% #3 (fell) | 31.1% #2 | 0.0% #3 (fell) | 0.0% #3 (fell) |
| small 6 | Gold | 19.0% #3 | 27.7% #2 | 8.9% #3 | 33.0% #1 | 0.0% #2 (fell) | 8.9% #2 |
| small 9 | Red | 11.2% #3 | 58.4% #1 | 0.0% #3 (fell) | 64.4% #1 | 0.0% #3 (fell) | 0.0% #3 (fell) |
| small 9 | Blue | 20.4% #1 | 19.6% #2 | 9.1% #3 | 19.3% #2 | 16.3% #3 | 10.3% #2 |
| small 9 | Gold | 16.1% #3 | 41.4% #1 | 0.0% #3 (fell) | 0.0% #3 | 35.0% #1 | 16.4% #2 |
| medium 8 | Red | 23.5% #1 | 26.6% #1 | 9.8% #1 | 23.2% #1 | 15.5% #1 | 9.8% #1 |
| medium 8 | Blue | 6.9% #3 | 3.5% #3 | 3.2% #3 | 3.6% #3 | 3.5% #3 | 3.2% #3 |
| medium 8 | Gold | 7.4% #2 | 7.7% #2 | 7.1% #2 | 7.4% #2 | 7.5% #2 | 6.9% #2 |
| medium 9 | Red | 6.5% #3 | 15.7% #3 | 5.1% #3 | 15.8% #3 | 8.6% #3 | 5.5% #3 |
| medium 9 | Blue | 18.7% #2 | 24.5% #2 | 12.3% #3 | 21.4% #2 | 14.2% #2 | 12.0% #2 |
| medium 9 | Gold | 22.1% #1 | 25.1% #1 | 3.3% #3 | 26.6% #1 | 19.2% #1 | 4.8% #3 |
| large 8 | Red | 4.6% #2 | 10.1% #2 | 4.2% #2 | 9.5% #2 | 8.3% #1 | 4.2% #2 |
| large 8 | Blue | 6.8% #3 | 0.0% #3 (fell) | 0.0% #3 (fell) | 22.3% #1 | 8.3% #1 | 0.0% #3 (fell) |
| large 8 | Gold | 0.0% #3 (fell) | 0.0% #3 (fell) | 0.0% #3 (fell) | 0.0% #3 | 0.0% #3 (fell) | 0.0% #3 (fell) |

Totals (base → piece):

| total | base | piece |
|---|---|---|
| doubt.lead_changes | 9 | 17 |
| doubt.maps_with_lead_change | 5 | 4 |
| doubt.swings | 14 | 27 |
| doubt.spread_200 | 0.217 | 0.278 |
| end.capitals_fallen | 5 | 3 |
| end.early | 1 | 0 |
| end.turns_mean | 205.000 | 228.571 |
| standing.top_200 | 0.257 | 0.364 |
| standing.aligned_200 | 0.405 | 0.650 |
| led.standing | 0.100 | 0.211 |
| led.idle_standing | 0.055 | 0.053 |
| led.over_idle | 0.044 | 0.159 |
| led.ahead_of_idle | 13 | 18 |
| led.fell | 8 | 3 |
| led.won | 6 | 7 |
| led.reach_standing | — | 0.167 |
| led.unled_standing | — | 0.217 |
| led.reach_over_auto | — | -0.044 |
| led.reach_ahead_of_auto | — | 4 |
| led.reach_fell | — | 2 |
| led.reach_won | — | 5 |
| health.panics | 0 | 0 |
| health.digest_mismatches | 0 | 0 |
| health.pregame_by_centres | 7 | 7 |

Panics: base 0, piece 0.

Health per map (pre-game ended by centres, digest mismatches):

| map | pick | pregame_by_centres | digest_mismatches | end |
|---|---|---|---|---|
| small 2 | 281 | 1 | 0 | limit at 200, capitals fallen 0 |
| small 3 | 179 | 1 | 0 | limit at 200, capitals fallen 1 |
| small 6 | 250 | 1 | 0 | limit at 200, capitals fallen 0 |
| small 9 | 249 | 1 | 0 | limit at 200, capitals fallen 1 |
| medium 8 | 280 | 1 | 0 | limit at 250, capitals fallen 0 |
| medium 9 | 294 | 1 | 0 | limit at 250, capitals fallen 0 |
| large 8 | 309 | 1 | 0 | limit at 300, capitals fallen 1 |

Clan motion per map, the led civs summed per leader (won / freed / lost / gift / trade), with `base.md`'s joins by land:

| map | Reach | AI-led | idle | unled (all three civs, all-AI) | base: joined by land / gift / trade |
|---|---|---|---|---|---|
| small 2 | 144 / 108 / 68 / 0 / 0 | 111 / 53 / 42 / 0 / 0 | 0 / 0 / 63 / 4 / 2 | 147 / 84 / 84 / 1 / 0 | 30 / 1 / 1 |
| small 3 | 46 / 38 / 22 / 5 / 0 | 63 / 12 / 30 / 3 / 0 | 0 / 0 / 1 / 1 / 1 | 62 / 28 / 28 / 1 / 0 | 54 / 0 / 0 |
| small 6 | 115 / 94 / 64 / 5 / 5 | 88 / 20 / 23 / 1 / 3 | 0 / 0 / 1 / 0 / 2 | 96 / 29 / 29 / 0 / 3 | 28 / 0 / 6 |
| small 9 | 77 / 47 / 44 / 1 / 3 | 124 / 21 / 21 / 8 / 2 | 0 / 0 / 9 / 2 / 3 | 108 / 23 / 23 / 2 / 0 | 45 / 5 / 0 |
| medium 8 | 48 / 3 / 0 / 0 / 0 | 57 / 0 / 0 / 0 / 0 | 0 / 0 / 0 / 0 / 2 | 40 / 0 / 0 / 0 / 0 | 19 / 0 / 0 |
| medium 9 | 62 / 11 / 5 / 1 / 0 | 88 / 0 / 1 / 1 / 1 | 0 / 0 / 0 / 6 / 0 | 88 / 6 / 6 / 0 / 1 | 35 / 1 / 0 |
| large 8 | 23 / 6 / 21 / 13 / 4 | 49 / 13 / 23 / 0 / 2 | 0 / 0 / 20 / 0 / 1 | 202 / 50 / 50 / 1 / 3 | 41 / 0 / 2 |


## AC1, AC2: clans won by army and freed, all on the AI, 200 turns past the pick

Per civ: joined by army, freed by it, freed from it (lost). Then every freed clan: who took it next, how, how many turns later.

| map | civ | won by army | freed | lost |
|---|---|---|---|---|
| small 2 | Red | 68 | 36 | 33 |
| small 2 | Blue | 21 | 11 | 29 |
| small 2 | Gold | 58 | 37 | 22 |
| small 3 | Red | 38 | 13 | 15 |
| small 3 | Blue | 23 | 14 | 13 |
| small 3 | Gold | 1 | 1 | 0 |
| small 6 | Red | 26 | 6 | 11 |
| small 6 | Blue | 37 | 16 | 4 |
| small 6 | Gold | 33 | 7 | 14 |
| small 9 | Red | 82 | 13 | 10 |
| small 9 | Blue | 23 | 0 | 0 |
| small 9 | Gold | 3 | 10 | 13 |
| medium 8 | Red | 36 | 0 | 0 |
| medium 8 | Blue | 1 | 0 | 0 |
| medium 8 | Gold | 2 | 0 | 0 |
| medium 9 | Red | 25 | 0 | 0 |
| medium 9 | Blue | 31 | 3 | 3 |
| medium 9 | Gold | 32 | 3 | 3 |
| large 8 | Red | 40 | 0 | 0 |
| large 8 | Blue | 120 | 28 | 22 |
| large 8 | Gold | 39 | 22 | 28 |

Who took each freed clan next (count; median and max turns after the freeing):

| map | freed | the freer by army | the civ it left by army | a third civ by army | by gift or trade | none by the end |
|---|---|---|---|---|---|---|
| small 2 | 84 | 55 (1, 6) | 15 (3, 8) | 5 (2, 14) | 0 | 9 |
| small 3 | 28 | 14 (1, 12) | 12 (1, 11) | 0 | 0 | 2 |
| small 6 | 29 | 24 (1, 5) | 3 (2, 2) | 1 (2, 2) | 0 | 1 |
| small 9 | 23 | 13 (1, 17) | 9 (7, 13) | 0 | 0 | 1 |
| medium 8 | 0 | 0 | 0 | 0 | 0 | 0 |
| medium 9 | 6 | 4 (1, 4) | 2 (5, 7) | 0 | 0 | 0 |
| large 8 | 50 | 34 (1, 2) | 14 (1, 8) | 0 | 0 | 2 |

All seven: {'the freer by army': 144, 'none by the end': 15, 'the civ it left by army': 55, 'a third civ by army': 6}. A freer that wins it on the very next turn shows as 1.


## AC4, D2, D4: every clan join, leave and freeing after the pick, by `by`

| map | piece: joined army / gift / trade / land / other | left (by) | freed | base: joined land / gift / trade, left land |
|---|---|---|---|---|
| small 2 | 147 / 1 / 0 / 0 / 0 | gift 1, trade 1 | 84 | 30 / 1 / 1, 8 |
| small 3 | 62 / 1 / 0 / 0 / 0 | gift 1 | 28 | 55 / 0 / 0, 3 |
| small 6 | 96 / 0 / 3 / 0 / 0 | 0 | 29 | 29 / 0 / 8, 4 |
| small 9 | 108 / 2 / 0 / 0 / 0 | gift 1, trade 1 | 23 | 47 / 5 / 0, 1 |
| medium 8 | 39 / 0 / 0 / 0 / 0 | 0 | 0 | 21 / 0 / 0, 0 |
| medium 9 | 88 / 0 / 1 / 0 / 0 | 0 | 6 | 37 / 1 / 0, 0 |
| large 8 | 199 / 1 / 3 / 0 / 0 | gift 4, trade 1 | 50 | 42 / 0 / 2, 2 |

Joins and leaves by land on the piece, all seven maps: 0.

Leaves not by gift or trade: 0


## AC6, D5: Standing at the pick (`play --civ 1` on the piece, its standing lines) against `base.md`

| map | piece | base.md | same |
|---|---|---|---|
| small 2 | Red 21.5, Blue 21.2, Gold 8.4 | Red 21.5, Blue 21.2, Gold 8.4 | yes |
| small 3 | Red 13.7, Blue 6.4, Gold 5.4 | Red 13.7, Blue 6.4, Gold 5.4 | yes |
| small 6 | Red 11.5, Gold 10.0, Blue 9.6 | Red 11.5, Gold 10.0, Blue 9.6 | yes |
| small 9 | Gold 13.6, Red 9.9, Blue 6.3 | Gold 13.6, Red 9.9, Blue 6.3 | yes |
| medium 8 | Red 5.9, Gold 4.2, Blue 3.8 | Red 5.9, Gold 4.2, Blue 3.8 | yes |
| medium 9 | Red 7.6, Gold 5.1, Blue 5.1 | Red 7.6, Gold 5.1, Blue 5.1 | yes |
| large 8 | Blue 4.3, Gold 2.6, Red 2.6 | Blue 4.3, Gold 2.6, Red 2.6 | yes |

7 of 7 maps give the base's Standing at the pick.


## D3: every `ClaimTaken` whose tile is a clan's home, and that clan's civ the turn after

The event names one tile of the land taken. For each such tile that is a clan's home (inspect the tile the turn after),
the clan's civ before the take (`inspect --turn T`) and the turn after (`--turn T+2`), and any join or freeing of it between.

| map | ClaimTaken | over a clan's home | clans there | civ unchanged | changed by army (event) | changed otherwise |
|---|---|---|---|---|---|---|
| small 2 | 55 | 34 | 34 | 12 | 22 | 0 |
| small 3 | 32 | 18 | 26 | 8 | 18 | 0 |
| small 6 | 35 | 14 | 16 | 2 | 14 | 0 |
| small 9 | 30 | 17 | 25 | 7 | 16 | 0 |
| medium 8 | 0 | 0 | 0 | 0 | 0 | 0 |



## D6: each freeing of an AI civ's clan, and what came of it

From the events: the civ it left won it back by army within 5 turns, or later; the freer took it; or neither.
Whether the civ had an army within 5 turns' walk is not read: a unit-position replay per freeing was too slow for one session.

| map | civ | freed from it | won back within 5 turns | won back later | taken by the freer | other / none |
|---|---|---|---|---|---|---|
| small 2 | Red | 33 | 7 | 2 | 21 | 3 |
| small 2 | Blue | 29 | 0 | 0 | 22 | 7 |
| small 2 | Gold | 22 | 6 | 0 | 12 | 4 |
| small 3 | Red | 15 | 5 | 1 | 8 | 1 |
| small 3 | Blue | 13 | 6 | 0 | 6 | 1 |
| small 3 | Gold | 0 | 0 | 0 | 0 | 0 |
| small 6 | Red | 11 | 3 | 0 | 8 | 0 |
| small 6 | Blue | 4 | 0 | 0 | 4 | 0 |
| small 6 | Gold | 14 | 0 | 0 | 12 | 2 |
| small 9 | Red | 10 | 3 | 5 | 2 | 0 |
| small 9 | Blue | 0 | 0 | 0 | 0 | 0 |
| small 9 | Gold | 13 | 1 | 0 | 11 | 1 |
| medium 8 | Red | 0 | 0 | 0 | 0 | 0 |
| medium 8 | Blue | 0 | 0 | 0 | 0 | 0 |
| medium 8 | Gold | 0 | 0 | 0 | 0 | 0 |
| medium 9 | Red | 0 | 0 | 0 | 0 | 0 |
| medium 9 | Blue | 3 | 1 | 0 | 2 | 0 |
| medium 9 | Gold | 3 | 0 | 1 | 2 | 0 |
| large 8 | Red | 0 | 0 | 0 | 0 | 0 |
| large 8 | Blue | 22 | 12 | 1 | 8 | 1 |
| large 8 | Gold | 28 | 1 | 0 | 26 | 1 |


## D6: each AI civ's armies' latest reason, every 20 turns from the pick (small 2, medium 8)

### small 2

| turn | army | civ | people | at | latest note |
|---|---|---|---|---|---|
| 301 | 466 | Red | 3 | (-7, -6) | t299: went hungry: its pack covered 68% of its need |
| 301 | 467 | Blue | 3 | (3, 2) | t298: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 301 | 468 | Gold | 3 | (-6, 4) | t300: went hungry: its pack covered 96% of its need |
| 301 | 493 | Gold | 1 | (-7, 14) | t300: arrived at (-7, 14) |
| 301 | 508 | Red | 1 | (-1, -5) | t300: forages at (-1, -5) |
| 301 | 514 | Red | 1 | (-1, -5) | t300: marching to (-2, -1), 7 steps away |
| 301 | 517 | Red | 1 | (-4, -1) | t300: its line brings food from its capital, 30.7 days: the least labour of the stores that hold a turn of its food |
| 301 | 526 | Blue | 1 | (-3, 1) | t298: its line is cut: it can't carry a turn's food for its warriors |
| 301 | 535 | Blue | 1 | (8, 2) | t300: its line brings food from its capital, 26.7 days: no store holds a turn of its food: the least labour |
| 321 | 466 | Red | 3 | (-12, 3) | t320: forages at (-12, 3) |
| 321 | 467 | Blue | 4 | (-4, 4) | t320: its line is cut: it can't carry a turn's food for its warriors |
| 321 | 468 | Gold | 3 | (-13, 11) | t320: marching to (-13, 12), 3 steps away |
| 321 | 493 | Gold | 0 | (-8, 7) | t320: went hungry: its pack covered 53% of its need |
| 321 | 561 | Red | 1 | (6, -15) | t320: went hungry: its pack covered 60% of its need |
| 321 | 567 | Red | 1 | (2, -12) | t319: went hungry: its pack covered 84% of its need |
| 321 | 568 | Gold | 1 | (-6, 9) | t319: its line is cut: it can't carry a turn's food for its warriors |
| 341 | 466 | Red | 4 | (-5, 3) | t340: its line brings food from its settlement at (-6, -2), 15.3 days: the least labour of the stores that hold a turn of its food (other stores: its capital 33.3 days, its settlement at (-1, -9) 58.0 days) |
| 341 | 467 | Blue | 4 | (-2, 3) | t340: its line is cut: it can't carry a turn's food for its warriors |
| 341 | 468 | Gold | 4 | (-13, 9) | t340: marching to (-7, 6), 10 steps away |
| 341 | 589 | Gold | 1 | (-10, 11) | t340: marching to (-8, 3), 13 steps away |
| 341 | 598 | Blue | 1 | (7, 2) | t339: its line is cut: it can't carry a turn's food for its warriors |
| 341 | 599 | Gold | 1 | (4, 9) | t340: its line brings food from its settlement at (-8, 12), 30.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 46.0 days) |
| 341 | 608 | Red | 0 | (-14, 6) | t340: stopped at (-14, 6): a rival's people are there |
| 341 | 637 | Red | 1 | (-7, 6) | t340: forages at (-7, 6) |
| 341 | 640 | Gold | 1 | (-1, 10) | t340: its line brings food from its settlement at (-8, 12), 22.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 38.0 days) |
| 341 | 647 | Red | 1 | (-5, 1) | t340: marching to (-10, 11), 15 steps away |
| 361 | 466 | Red | 3 | (-5, 1) | t360: marching to (3, 2), 15 steps away |
| 361 | 467 | Blue | 3 | (-2, 6) | t360: its line is cut: it can't carry a turn's food for its warriors |
| 361 | 468 | Gold | 3 | (-9, 8) | t360: marching to (3, 2), 16 steps away |
| 361 | 599 | Gold | 1 | (-3, 9) | t360: its line brings food from its capital, 36.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 40.0 days) |
| 361 | 664 | Red | 1 | (-9, -1) | t360: marching to (-14, 7), 12 steps away |
| 361 | 675 | Gold | 1 | (-11, 7) | t360: marching to (-10, 6), 4 steps away |
| 381 | 466 | Red | 4 | (-3, 4) | t379: its line is cut: it can't carry a turn's food for its warriors |
| 381 | 467 | Blue | 2 | (3, 2) | t380: holds its capital: a rival army at (-5, 3) is 8 steps from it |
| 381 | 468 | Gold | 3 | (-9, 8) | t380: went hungry: its pack covered 56% of its need |
| 381 | 675 | Gold | 1 | (-5, 7) | t380: its line brings food from its capital, 27.3 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 31.3 days) |
| 381 | 695 | Gold | 1 | (-10, 11) | t380: marching to (-9, 8), 7 steps away |
| 381 | 706 | Red | 0 | (-8, 7) | t380: forages at (-8, 7) |
| 381 | 728 | Gold | 1 | (-11, 9) | t380: stands on clan 729's home at (-11, 9): it freed it, one more turn makes its 4 people its own |
| 381 | 732 | Red | 1 | (-9, -1) | t380: marching to (-11, 6), 18 steps away |
| 401 | 466 | Red | 3 | (-5, 0) | t400: lost 1 warrior(s) to hunger; they rejoin clan 55 |
| 401 | 467 | Blue | 4 | (3, 2) | t400: holds its capital: a rival army at (-4, 4) is 7 steps from it |
| 401 | 468 | Gold | 4 | (-13, 4) | t400: marching to (-8, -6), 15 steps away |
| 401 | 743 | Red | 1 | (-4, 4) | t400: forages at (-4, 4) |
| 401 | 757 | Red | 1 | (-5, -2) | t400: went hungry: its pack covered 84% of its need |
| 421 | 466 | Red | 4 | (-5, 3) | t420: its line is cut: it can't carry a turn's food for its warriors |
| 421 | 467 | Blue | 4 | (-1, 3) | t420: marching to (-4, 4), 7 steps away |
| 421 | 468 | Gold | 3 | (-12, 7) | t420: its line brings food from its settlement at (-12, 7), 0.0 days: no store holds a turn of its food: the least labour (other stores: its capital 13.3 days, its settlement at (-8, 12) 20.0 days) |
| 421 | 743 | Red | 1 | (-12, 3) | t420: its line brings food from its settlement at (-6, -2), 17.3 days: the least labour of the stores that hold a turn of its food (other stores: its capital 30.0 days, its settlement at (-1, -9) 54.0 days) |
| 421 | 766 | Gold | 1 | (-14, 6) | t420: went hungry: its pack covered 95% of its need |
| 421 | 768 | Red | 0 | (-4, 4) | t420: forages at (-4, 4) |
| 421 | 789 | Gold | 1 | (-6, 10) | t420: its line brings food from its capital, 33.3 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 37.3 days, its settlement at (-12, 7) 32.7 days, under a turn of its food) |
| 441 | 466 | Red | 4 | (-4, 3) | t440: its settlement at (-6, -2) paid it 6.48 obsidian to buy food at the festival at (-9, 8) |
| 441 | 467 | Blue | 4 | (3, 2) | t440: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 441 | 468 | Gold | 3 | (-5, 6) | t440: its line brings food from its capital, 20.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 24.0 days, its settlement at (-12, 7) 20.0 days) |
| 441 | 801 | Gold | 1 | (-14, 8) | t440: its line brings food from its settlement at (-12, 7), 10.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 14.7 days, its settlement at (-8, 12) 22.7 days) |
| 441 | 814 | Red | 0 | (-4, 4) | t440: marching to (5, -8), 16 steps away |
| 441 | 827 | Gold | 1 | (-14, 9) | t440: marching to (-12, 3), 9 steps away |
| 461 | 466 | Red | 4 | (-5, 2) | t460: went hungry: its pack covered 19% of its need |
| 461 | 467 | Blue | 4 | (-1, 3) | t460: marching to (-4, 4), 7 steps away |
| 461 | 468 | Gold | 4 | (-7, 6) | t460: marching to (-13, 12), 9 steps away |
| 461 | 814 | Red | 0 | (6, -10) | t460: forages at (6, -10) |
| 461 | 844 | Gold | 1 | (-8, 8) | t460: forages at (-8, 8) |
| 461 | 847 | Red | 1 | (-12, 3) | t460: went hungry: its pack covered 84% of its need |
| 461 | 848 | Gold | 1 | (-7, 6) | t460: its line brings food from its capital, 15.3 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 19.3 days, its settlement at (-12, 7) 15.3 days, its settlement at (-6, 5) 2.0 days, under a turn of its food) |
| 461 | 849 | Red | 1 | (-6, 5) | t460: its line is cut: it can't carry a turn's food for its warriors |
| 481 | 466 | Red | 5 | (-6, 4) | t480: lost 1 warrior(s) to hunger; they rejoin clan 55 |
| 481 | 468 | Gold | 4 | (-13, 12) | t480: holds its capital: a rival army at (-6, 5) is 7 steps from it |
| 481 | 814 | Red | 0 | (8, -12) | t480: forages at (8, -12) |
| 481 | 847 | Red | 1 | (-6, 2) | t480: went hungry: its pack covered 19% of its need |
| 481 | 866 | Gold | 1 | (-13, 4) | t480: went hungry: its pack covered 20% of its need |
| 481 | 869 | Blue | 1 | (-3, 4) | t480: marching to (3, 2), 9 steps away |
| 481 | 871 | Gold | 0 | (-6, 6) | t480: its line is cut: it can't carry a turn's food for its warriors |
| 481 | 872 | Gold | 0 | (-6, 6) | t480: its line is cut: it can't carry a turn's food for its warriors |

### medium 8

| turn | army | civ | people | at | latest note |
|---|---|---|---|---|---|
| 300 | 755 | Red | 3 | (8, 13) | t299: its line brings food from its capital, 19.3 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (2, 12) 28.0 days) |
| 300 | 794 | Gold | 2 | (-16, 16) | t298: forages at (-16, 16) |
| 300 | 815 | Red | 1 | (10, 5) | t299: forages at (10, 5) |
| 300 | 818 | Red | 1 | (13, 5) | t299: arrived at (13, 5) |
| 300 | 821 | Red | 1 | (11, 7) | t299: arrived at (11, 7) |
| 320 | 755 | Red | 4 | (5, 15) | t318: its line is cut: it can't carry a turn's food for its warriors |
| 320 | 815 | Red | 1 | (5, 15) | t318: its line is cut: it can't carry a turn's food for its warriors |
| 320 | 821 | Red | 1 | (8, 10) | t319: marching to (-1, 16), 16 steps away |
| 320 | 836 | Red | 1 | (8, 8) | t319: its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (2, 12) 12.7 days) |
| 320 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 340 | 755 | Red | 4 | (9, 12) | t339: its line is cut: it can't carry a turn's food for its warriors |
| 340 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 360 | 755 | Red | 4 | (8, 8) | t359: its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (2, 12) 12.7 days) |
| 360 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 380 | 755 | Red | 3 | (9, 11) | t379: lost 1 warrior(s) to hunger; they rejoin clan 252 |
| 380 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 400 | 755 | Red | 4 | (8, 13) | t399: went hungry: its pack covered 32% of its need |
| 400 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 420 | 755 | Red | 4 | (4, 15) | t419: marching to (8, 8), 14 steps away |
| 420 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 440 | 755 | Red | 4 | (5, 15) | t438: its line is cut: it can't carry a turn's food for its warriors |
| 440 | 845 | Gold | 1 | (-16, 16) | t312: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 460 | 755 | Red | 4 | (8, 10) | t459: marching to (-16, 16), 38 steps away |
| 460 | 845 | Gold | 1 | (-16, 16) | t459: its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour |
| 460 | 971 | Red | 1 | (8, 10) | t459: marching to (4, 5), 15 steps away |
| 480 | 755 | Red | 4 | (8, 9) | t479: raised 1 more warriors: 4 in its army |
| 480 | 976 | Gold | 1 | (-10, 16) | t479: went hungry: its pack covered 19% of its need |
| 480 | 984 | Red | 1 | (8, 8) | t479: stands on clan 252's home at (8, 8) to stand against Gold's army: 44 people of its own |


