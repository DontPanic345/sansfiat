# #550 build-4: page readings

Medium 9 (`?size=medium&seed=9&run=1`), watched, the pick at turn 294, on the finished page. Screenshots are at the
laptop's default zoom (fit), in this folder.

## Clan 566 of civ 592 (AC1, D6)

| Turn | Herd row | `inspect` store animals | Harvest animals | Beasts on | Shot |
|---|---|---|---|---|---|
| +10 | 2.4 animals · land carries 13.5 | 2.384 | 0 | 528 | m9-clan566-plus10.png |
| +20 | 6.8 animals · land carries 13.5 | 6.750 | 0.81 | 567, 528 | m9-clan566-plus20.png |
| +30 | 6.8 animals · land carries 13.5 | 6.750 | 0.81 | 567, 528 | m9-clan566-plus30.png |

The count differs between +10 and +20 and then rests at half of what its land carries. View → Herds: m9-clan566-plus20.png
(on), m9-layer-off.png, m9-layer-restored.png (byte for byte the first); stock 6.75 before and after. The selection ring
covers part of its three tiles at this zoom.

The probe's 9.9 → 13.9 (capacity 26.5 → 27.9) is not what the finished engine does with this clan. From the pick to +10
it matches spec-review.md exactly (game 0.082 → 0 and 1.822 animals at +1; 1.783, 1.686, 1.984, 2.384 at +7 to +10).

## Other follows

| Line | Reading |
|---|---|
| Goal, +100 | Civ 590's Living: gathering 22 · farming 0 · herding 64 · in the army 6 (m9-civ590-plus100.png). Clan 66: Herd 8.9 of 17.7, harvest 1.062. Market 589 holds 1.575 animals in `ware`, same turn. |
| Goal, judge.md | Animals are 0.189 of civ 590's food and 0.187 of 592's; 8518 festival-turns traded animals over the 7 maps. |
| AC2, +100 | Herder 63 (home 1510) reaches 3 steps (tile 1541); farmer 144 (home 55, unaligned) 2 (tile 57). m9-herder63-plus100.png, m9-farmer144-plus100.png. |
| D1 | Clan 119 moves 1212 → 1174 between +4 and +5 with 3.947 then 5.012 animals (m9-clan119-plus5.png); herds 0.2, fields 0. |
| D2 | Clan 566 at +7 to +10: share 0.1 or 0.2, take 0; take 0.81 at +30. |
| D3 | Clan 566's claims 528, 567, 568 hold 0.082 game at the pick and 0 at +1, with 1.822 animals. |
| AC4, +200 | Standing with herds: Red (590) 7.7%, Gold (592) 5.0%; judge.md's no-herds readings are 0.057 and 0.039. |

## Stage (`www/play/herds.mjs`)

A civ's clan of four on an island: the clanHerding line at turn 1 selects it; the Herd row reads 2.6, 4.3, 3.5, 5.8,
9.4, 14.7 animals at turns +1 to +11, each equal to `inspect`'s stock; View → Herds off and on with the stock unchanged;
the Living parts add up. On a map with a market in reach, a lone stage clan walks to the capital's festival and starves,
so the stage is an island.
