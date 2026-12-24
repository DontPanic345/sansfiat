# #553 build-2: the feast on the page

Small 9 led by Gold (civ 349, capital 235, market 346). The pick is turn 249, so `+N` is turn 249 + N. Played with
`live.mjs`; the no-beer-gift game is the same one with `Beer −1` pressed to 0 at the pick.

## AC1: met

| Seen | Reading |
|---|---|
| Brewed | Gift 0, +2 (turn 251): clan 318's panel: **Brews 3.9 beer from 3.9 grain · 2.6 days** |
| In the store | Gold's Beer row 2.76; its food reads 12.27, beer not in it |
| Spoils faster | Tooltip: "Used last turn: spoiled 1.18", of 3.94 held: 30%. Food: Spent "spoiled 1.4", of 13.67: 10%. Three times |
| A clan at no civ's market | Watched game, +12 (turn 261): clan 276 (unaligned, festival 61): Brews 5.0 beer from 5.0 grain · 3.4 days; **Beer 3.53**; Store 0.06 food, tooltip "grain 0.06, obsidian 0.04; and beer 3.53, which isn't food" |
| A hungry clan keeps its beer | No starving clan holds beer in Gold's game (425 starves at +19 to +22 with none), so: watched, `game.inspect` over every clan each turn. Clan 477, +40 to +42 (turns 289 to 291), no food, fed 0.72, 0.59, 0.22: beer 0.806 → 0.564 → 0.395 → 0.277, each ×0.700. Clans 503, 517, 533, 540, 507 the same later |

## AC2: met

Default gift. The feed reads "250 · Gold holds a feast at (-6, 10): 1 clan drinks its beer" (+2).

| Turn | Festival 346's Feast row | Clans going (beer) | Clans going (gift 0) |
|---|---|---|---|
| +1 | none | 318 | 318 |
| +2 | 3.9 beer · cups 20% full · +4.0 days | 318 | 318 |
| +3 | 0.6 · 32% · +6.4 | 318 | 318 |
| +4 | 4.0 · 46% · +9.1 | 318 | 318 |
| +5 | 2.3 · 45% · +9.0 | 9 | 318 |
| +6 | 3.8 · 44% · +8.9 | 16 | 318 |
| +9 | 4.0 · 41% · +8.1 | 17 | 318 |
| +12 | 4.0 · 38% · +7.5 | 17 | 318 |

By +12, 16 more than the control, and the feed there never names a Gold feast. Clan 80 (came at +5): "Walks to the
feast at festival 346"; "253 · went to the feast at (-6, 10): worth 21.3 to it". At +9 Gold's Feast row reads "4.0 beer a
turn, last turn gave 4.0 at the capital · 17 clans drank".

## D3: met

Clans 382 and 383 (unaligned) walk to the feast from +9. Gold's leaning at +9, then the turn after:

| From the +9 save | 382 | 383 |
|---|---|---|
| As played (food gift 2 and beer 4) | 18% → 35% | 18% → 34% |
| Food gift 0, beer 4 | 18% → 24% | 18% → 23% |
| Food gift 0, beer 0 | 18% → 18% | 18% → 17% |

At +12, as played, 57% and 56%.

## Screenshots (`page/`, laptop and phone)

- `*-map+1.png`: no jar, since the first feast is held in the turn after. `*-map+9.png`: jars on Gold's capital and
  Blue's, readable with the whole map fitted.
- `*-festival+1.png`, `*-festival+9.png`: festival 346 selected, with the "festival routes" view on.
- `*-gold.png` (Feast row, both Beer buttons) and `*-clan318.png` (Brews row), at +9.
