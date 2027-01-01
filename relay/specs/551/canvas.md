# #551 canvas: what a horseman is worth

What build-4 kept: a civ with a herd and a foot army raises up to four riders, one at a time, as its levy feeds them. They
wait at their store, where their horses eat. Two may ride to win clans no civ has. Three may ride for a rival's land, then its
clans. Capitals are left to the foot army. A party goes no farther than its full pack feeds it out and back (two turns bare,
three with animals), and turns home while its pack still covers the ride. A store that can't feed its horses sends a rider home.
A horseman stays at attack 1.25, defence 0.75, march 2, food 1.5. The rule is `units/ai_riders.rs`, its numbers `RIDERS`.

## The bounds (setting `l`, which is what is committed)

| Bound | Main | Build-4 | |
|---|---|---|---|
| Civs with pack animals gaining ring tiles, claimed ring tiles, retro | | 17 of 17, 17 of 17 | met |
| The same, twelve held out | | 33 of 33, 31 of 33 | met |
| Claimed tiles taken, or games ended early: retro | 178, 0 | 437, 0 | met on tiles; the aim of both is not reached |
| The same, held out | 83, 0 | 1,126, 0 | met on tiles |
| Claimed tiles over the 19 maps | 261 | 1,563 | met |
| `jfar%` and `far`, retro | 30.7%, 1,332 | 21.1%, 2,428 | met |
| The same, held out | 35.1%, 1,882 | 18.4%, 4,673 | met |
| Earliest capital fall, retro; held out | +7; +4 | +19; +4 | met |
| Led, four warriors on the capital, 21 civs | 1, at +12 | 3, first at +31 | met |
| Led, two warriors, 21 civs | 2 | 2, first at +7 (main +8) | met |
| Horsemen win clans or take tiles, retro | | 286 tiles, 244 clans; clans on all seven maps | met |
| Camps starved out, retro; held out | 12; 4 | 9; 9 | |

Led on the twelve held-out maps (36 civs, no bound; `SMALL=12` in `led.rs`): four warriors, main 3, build-4 4; two warriors, main 3, build-4 7.
So a player who keeps two warriors and does nothing is worse off than on main there. That is the number to watch.

17 of the 21 retro civs use both. Small 2's 453 raises riders and keeps no pack animals; large 8's 1599 and 1600 and medium 8's 746 use neither.

## Settings tried, in order

| Set | What it is | Why it was left |
|---|---|---|
| `a` | party of 3 gathers at its post, 4 turns' reach, unguarded capitals only, turns back on its pack | passed the table; on the page two riders shuttled from post to capital for 30 turns |
| `nohome` | `a` without turning back | capitals fall from +9, hungry share up (18 to 23% held out) |
| `set2`, `set4`, `max6`, `foot2`, `held` | `a` with 2 or 4 to set out, up to 6 riders, a foot army of 2 first, guarded capitals too | tiles taken under main's (`set2`, `set4`), or no better |
| `flat`, `sharp` | strengths 1 and 1; 1.5 and 0.5 | `flat` wins fewer clans; `sharp` takes 124 retro tiles against main's 178 |
| `b` | `a`, waiting at the store | 88 retro tiles: riders only won clans |
| `f` | `b`, land before clans | on the page a party went out and back three times to fill its pack, as its target moved |
| `h` | `f`, no refill under way, pairs may raid | 4 of 21 led civs fall with four warriors, first at +8; a party rode at land its pack couldn't reach ten times running |
| `i2`, `i3` | reach set by the pack; pairs raid, or only threes | `i2`: 5 of 21 led civs fall. `i3` passes, but Red's two riders stood 45 turns waiting for a third |
| `j` | `i3`, pairs win clans no civ has | 4 of 21 led civs fall with four warriors, one over |
| **`l`** | `j`, capitals left to the foot army | kept |

Under `j`, no led garrison of four fell to riders in a fight: two starved on their own store and a rival walked in, two were beaten by foot armies.

Retro maps:

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
off              37.22   31.48     178       7    1090     130     291       3       0       8      23    0.34   90.90   18.61    1332   30.71   30.71   31.68      12    3.82       0    4.28       0   56.84    1.91   26.96
a                86.25   47.37     192       7    1627     241     397       6       1      13      12    0.40  117.90    9.73    1983   15.28   15.28   12.28       4    3.56    3.13    5.19    1.91   72.34    0.31   15.07
b                86.11   48.78      88       3    1572     351     530       6       2      11      19    0.46  108.19    9.01    1917   13.41   13.41   17.46       5    4.30    3.04    5.34    1.79   73.22    0.20   13.58
f                79.52   50.18     255      12    1743     329     558       4       1       6      32    0.38  115.26   10.99    1875   18.08   18.08   20.35      10    4.07    3.71    6.04    1.59   59.55    0.28   13.75
h                76.05   48.93     302      25    2141     267     462       5       1       7      26    0.36  130.29   12.75    2103   19.73   19.73   19.58       7    4.23    3.76    6.53    1.55   65.22    0.38   16.51
i2               87.73   55.27     632      44    2523     346     594       4       0       8      27    0.37  150.05   13.32    2622   19.53   19.53   20.81       9    4.09    3.41    5.53    1.79   69.90    0.38   17.41
i3               75.61   46.80     406      16    2074     315     574       6       2       8      23    0.34  122.95   14.39    2357   21.81   21.81   23.33       6    4.23    2.88    5.41    1.65   65.58    0.55   17.38
j                85.08   49.83     436      18    2053     347     590       6       1       9      29    0.40  125.76   12.74    2308   18.89   18.89   20.51       8    4.05    3.13    5.27    1.87   71.08    0.33   16.33
l                88.20   57.75     437      20    2048     402     605       2       0      10      34    0.44  142.95   14.95    2428   21.09   21.09   21.26       9    4.17    4.25    6.82    1.79   73.28    0.34   16.46
off            falls [7, 115, 174]
a              falls [15, 18, 19, 20, 22, 63]
b              falls [7, 9, 19, 20, 58, 58]
f              falls [7, 20, 58, 62]
h              falls [17, 49, 60, 146, 161]
i2             falls [17, 80, 104, 179]
i3             falls [7, 19, 20, 88, 148, 151]
j              falls [19, 20, 28, 32, 67, 176]
l              falls [19, 84]
off            horsemen: 0 army-turns, 0 off the post, 0 claimed tiles taken, 0 clans won
a              horsemen: 2423 army-turns, 1931 off the post, 102 claimed tiles taken, 161 clans won
b              horsemen: 2263 army-turns, 1056 off the post, 21 claimed tiles taken, 199 clans won
f              horsemen: 2219 army-turns, 880 off the post, 122 claimed tiles taken, 123 clans won
h              horsemen: 2258 army-turns, 1205 off the post, 212 claimed tiles taken, 102 clans won
i2             horsemen: 2695 army-turns, 1534 off the post, 430 claimed tiles taken, 185 clans won
i3             horsemen: 2285 army-turns, 1139 off the post, 220 claimed tiles taken, 148 clans won
j              horsemen: 2491 army-turns, 1431 off the post, 273 claimed tiles taken, 228 clans won
l              horsemen: 2558 army-turns, 1451 off the post, 286 claimed tiles taken, 244 clans won
```

Twelve held out:

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
off              37.92   31.75      83       4    1356     112     254       3       0      18      46    0.40   88.40   16.17    1882   35.12   35.12   35.71       4    4.32       0    3.76       0   78.54    3.74   32.86
a                94.36   58.14     852      22    3718     433     636       5       1      15      65    0.51  144.24    9.92    3894   17.95   17.95   18.46      11    4.34    4.49    5.41    2.06   85.96    0.73   12.46
b                93.68   56.33     817      23    3915     429     648       8       1      22      47    0.50  136.14    8.37    3682   16.51   16.51   17.51       7    4.34    4.33    5.47    2.06   93.91    0.76   12.29
f                92.23   55.66     851      28    3522     303     455       6       1      14      56    0.44  130.38    8.75    3903   15.65   15.65   16.64       5    4.25    4.16    5.46    1.98   88.88    0.84   12.61
h                92.67   54.89    1247      42    4362     445     729       7       0      38      68    0.47  148.28   11.16    4377   17.34   17.34   17.13      13    4.43    4.12    5.34    1.98   85.25    0.66   13.12
i2               95.03   56.04    1172      56    4296     525     907       8       0      18      41    0.48     147   11.76    4905   17.76   17.76   17.51       7    4.38    4.11    5.32    1.99   92.01    1.07   16.68
i3               91.57   55.31    1125      33    4203     396     615       7       1      17      49    0.45     134    9.25    3784   16.15   16.15   19.48       8    4.04    4.09    5.39    2.10   85.58    0.68   12.78
j                93.59   56.04    1163      47    4397     545     827       8       0      20      53    0.54  143.62   12.08    4586   18.27   18.27   17.88       9    4.51    4.33    5.45    2.03  104.29    0.93   13.69
l                94.60   57.69    1126      57    4286     553     842       6       0      23      46    0.53  142.76   12.06    4673   18.40   18.40   18.60       9    4.43    4.44    5.51    1.98   97.52    0.93   14.35
off            falls [4, 17, 108]
a              falls [4, 37, 39, 56, 127]
b              falls [4, 26, 37, 60, 148, 176, 193, 197]
f              falls [4, 26, 37, 43, 62, 83]
h              falls [4, 8, 28, 38, 50, 110, 145]
i2             falls [4, 18, 38, 41, 46, 140, 142, 192]
i3             falls [4, 26, 38, 93, 122, 134, 179]
j              falls [4, 50, 52, 74, 79, 121, 123, 128]
l              falls [4, 52, 79, 82, 118, 145]
off            horsemen: 0 army-turns, 0 off the post, 0 claimed tiles taken, 0 clans won
a              horsemen: 5177 army-turns, 3715 off the post, 544 claimed tiles taken, 254 clans won
b              horsemen: 5314 army-turns, 2062 off the post, 432 claimed tiles taken, 266 clans won
f              horsemen: 5043 army-turns, 1992 off the post, 359 claimed tiles taken, 132 clans won
h              horsemen: 5295 army-turns, 2790 off the post, 913 claimed tiles taken, 254 clans won
i2             horsemen: 5022 army-turns, 2832 off the post, 813 claimed tiles taken, 305 clans won
i3             horsemen: 5259 army-turns, 2114 off the post, 679 claimed tiles taken, 219 clans won
j              horsemen: 5139 army-turns, 2763 off the post, 743 claimed tiles taken, 368 clans won
l              horsemen: 5126 army-turns, 2781 off the post, 803 claimed tiles taken, 373 clans won
```

One civ's fate swings between settings, and tiles taken with it: read the two map sets together.

## Watched: medium 9, Blue's party (#608), no civ led

The pick is turn 294. Read each turn through `live.mjs`, every reason from the unit's own notes. Screenshot at 334: `canvas/medium9-blue-riders.png`.

| Turn | What it does |
|---|---|
| 296 | raised with one rider at the capital (-22, 15) |
| 298–304 | "1 of the 3 riders of a party: they wait at their store", or stands on the capital as a rival passes |
| 305 | a second rider; the pair rides to win the clans at (-22, 19) |
| 306–319 | home to fill, then out again: (-16, 15), (-19, 17), (-22, 20), (-18, 19). Twice it comes home for the capital instead |
| 321 | a third rider: rides for (-16, 9) |
| 322–323 | a fourth joins: rides on for Gold's land at (-9, 6), 13 tiles off, and reaches (-11, 6) |
| 324 | "its pack feeds 1 more turns and home is 3 away: it turns back" |
| 325 | goes hungry on the way |
| 326 | home; the store fills its pack |
| 328–334 | out for (-10, 6), turns aside to win the clans at (-21, 4), home, and out for (-10, 6) again |

Its end isn't in the 40 turns watched: four riders at 334. Red's three (#615) are called home from the clans at (16, -15) five
times between 299 and 319 because a rival army nears their capital, then win them at 320. Each turn says why, but it is
the least settled party of the three. Gold's lone rider waits 17 turns for a second.

## Watched: small 9, Red's party (#364)

The pick is turn 249.

| Turn | What it does |
|---|---|
| 251–252 | two riders raised |
| 253–255 | one ride wins the clans at (14, 0), (12, -1) and (13, -7) |
| 256–257 | hungry; turns back and fills |
| 258–260 | a third rider: rides on Gold's land at (-2, 10), beats the guard there (loses 0.4, kills 0.75) |
| 261–262 | "its pack feeds 2 more turns and home is 2 away: it turns back" |
| 265–270 | takes (-4, 8), rides on, turns back at 268 and goes hungry one turn from home |
| 271–277 | stands on a clan's home, loses to 5.2 of Gold's strength, takes (-4, 11), turns back |
| 279 | "the store can't feed its horses: a rider goes home" |
| 280–289 | one and a half riders left, defending their clans; no longer a raid |

That is the arc the piece asks for: sooner than expected, then home or starving.

## Cost

A turn on large 8 (`bench --after 50`): 30.6 ms before build-4, 33.3 ms after.
