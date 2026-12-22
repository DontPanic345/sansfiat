# #551 probe

A sketch of the whole piece on `a116fd3` (`probe.diff`): every civ on the AI, from the pick to +200. Its `off` row
is main: the same harness built on main without the sketch gives the same row in every column. `packs.rs` and
`read.py` are the harness for the finished engine.

**Columns.** `ring`, `held`: the tiles in a civ's ring and those of them it claims, a mean over its samples every 10
turns (0 once it falls), at its best-supplied army's reach. `claim`: claimed tiles armies took. `taken`: tiles won by
fighting. `land`, `clans`, `wins`: land and clans changing hands, clans won by armies. `caps`, `ended`: capitals fallen,
games ended by conquest before the limit. `hung%`: hungry army-turns of all. `far`, `far%`: army-turns outside
the capital's ring *as bare warriors have it*, and the hungry share of them (`supply.total.army_far*` in the judge). `out%`:
the same outside the army's own ring. `lost`: camps starved out. `beast`, `army`, `horse`: a civ's mean pack animals, people under
arms and horsemen.

## Each part alone (seven retro maps)

`clan`: herds carry on the festival walk only. `army`: armies take pack animals only. `horse`: horsemen only.

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
off              37.22   31.48     178       7    1090     130     291       3       0       8      23    0.34   90.90   18.61    1332   30.71   30.71   31.68      12    3.82       0    4.28       0   56.84    1.91   26.96
army             79.70   43.28     161       3    1081     129     316       3       0       7      15    0.35   84.79   18.93    1329   28.59   28.59   33.43       8    3.91    3.24    4.56       0   60.05    1.16   23.72
clan             30.03   26.70      42       8     647      85     218       3       0       6      22    0.33   79.29   18.37    1261   32.83   32.83   33.31       7    3.86       0    3.58       0   57.43    2.59   30.04
both             85.31   43.33      62       5     896      92     266       4       0       8      21    0.32   78.33   14.83    1163   26.05   26.05   38.71       5    3.76    3.10    4.39       0   57.70    1.41   24.33
horse            33.49   29.91     104      10    1306     204     355       3       0      10      29    0.37  131.86   11.36    1898   22.66   22.66   22.57      23    3.79       0    5.66    1.40   64.69    0.92   16.18
all              86.72   46.66     312       5    1849     257     477       7       2       9      22    0.39  116.26   12.60    1997   20.23   20.23   27.40      19    3.83    3.05    4.77    1.44   62.43    0.48   14.92

off            falls []
army           falls []
clan           falls []
both           falls []
horse          falls []
all            falls []

army           ring, civs with pack animals: 41.3 -> 105.7, 15 of 16 more
army           held, civs with pack animals: 35.9 -> 55.1, 14 of 16 more
both           ring, civs with pack animals: 41.5 -> 113.3, 15 of 16 more
both           held, civs with pack animals: 35.8 -> 55.2, 14 of 16 more
all            ring, civs with pack animals: 41.1 -> 135.1, 14 of 14 more
all            held, civs with pack animals: 35.4 -> 70.4, 14 of 14 more
```

## The numbers, one moved at a time

`base` is 2 loads an animal, 1 animal a person, half a pack deeper, march 2, food 1.5, 4 riders, strength 1 and 1.

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
base             83.97   45.40     295       6    1774     234     480       7       2      12      21    0.35  115.76   12.64    1930   19.38   19.38   24.69      24    3.68    3.05    4.75    1.42   61.13    0.50   14.44
deep0            82.93   46.70     210       8    1779     210     452       7       2      13      27    0.34  128.81   13.73    2122   23.70   23.70   28.73      30    3.79    3.34    5.00    1.64   62.84    0.79   17.59
each.5           57.31   39.87     153       6    1563     240     437       6       1      13      17    0.36  125.19   11.21    1961   21.01   21.01   28.03      23    3.81    1.59    4.85    1.43   65.26    0.70   16.52
loads1           54.09   39.69     240      21    1925     293     528       6       1      18      27    0.38  124.57   14.49    2085   22.88   22.88   26.18      25    3.74    3.72    5.73    1.33   65.54    0.32   16.25

base           falls []
deep0          falls []
each.5         falls []
loads1         falls []

set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
heat2            81.92   44.56     189       6    1380     251     465       6       1      12      15    0.39     112   12.42    1851   20.26   20.26   24.42      30    3.70    2.71    4.38    1.24   58.60    0.51   14.55
march1           89.78   57.27     170       4    1482     170     297       2       0       7      18    0.37  121.74   13.04    1501   27.12   27.12   35.89      26    3.80    4.02    6.12    1.52   58.23    0.39   13.38
hmax8            82.97   46.06     298       7    2173     301     553       8       3      10      20    0.36  123.26   15.53    1982   25.23   25.23   28.85      25    4.18    3.38    5.64    2.31   64.85    0.47   13.38
deep1            70.05   39.37     131      14    1766     296     574       9       3      11      25    0.37  114.74   15.74    2173   24.76   24.76      30      14    3.98    2.92    4.63    1.40   65.27    0.46   15.15

heat2          falls []
march1         falls []
hmax8          falls []
deep1          falls []
```

Strength (attack, defence):

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
a1.25d.75        75.42   44.08     262      17    1749     307     604       8       3      14      12    0.37     113   13.28    2072   22.54   22.54   28.52      32    3.83    2.72    4.72    1.32   64.38    0.61   16.43
a1.5d1           80.60   46.76     309      20    1907     282     565       7       2      20      18    0.35  122.05   13.01    1957   20.34   20.34   25.72      16    3.91    3.12    5.06    1.37   64.90    0.60   15.97
a.8d.8           83.59   45.38     334       6    1746     216     421       6       2      12      33    0.35  113.60   13.79    2056   21.40   21.40   25.74      22    4.02    2.95    4.72    1.43   59.10    0.44   15.09

a1.25d.75      falls []
a1.5d1         falls []
a.8d.8         falls []
```

## Held out: twelve small maps nothing was tuned on (seeds 20 to 31)

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
off              37.92   31.75      83       4    1356     112     254       3       0      18      46    0.40   88.40   16.17    1882   35.12   35.12   35.71       4    4.32       0    3.76       0   78.54    3.74   32.86
heat2            88.41   49.58     503      23    2931     471     727      11       2      22      50    0.54  126.74   10.59    3632   20.07   20.07   25.31      87    4.32    3.76    4.96    1.51  100.07    1.19   14.41
base             87.39   50.56     596      19    3423     390     667      11       2      23      58    0.45  128.10   11.34    3402   19.81   19.81   24.61      41    4.34    3.93    5.30    1.76   92.43    1.19   13.96
each.5           66.61   46.96     536      19    3048     368     586       8       1      23      54    0.48  136.26    9.25    2905   20.76   20.76   24.63      37    4.49    2.14    5.24    1.80   82.34    1.08   13.57

off            falls []
heat2          falls []
base           falls []
each.5         falls []

heat2          ring, civs with pack animals: 39.6 -> 110.1, 34 of 34 more
heat2          held, civs with pack animals: 33.2 -> 59.1, 32 of 34 more
base           ring, civs with pack animals: 40.8 -> 116.8, 31 of 31 more
base           held, civs with pack animals: 34.0 -> 63.2, 31 of 31 more
each.5         ring, civs with pack animals: 39.7 -> 79.5, 33 of 33 more
each.5         held, civs with pack animals: 33.1 -> 54.6, 32 of 33 more

set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
a1.5d1           80.59   45.79     680      34    3396     456     734      12       3      21      38    0.50  124.19   11.71    3832   19.26   19.26   25.49      44    4.37    3.62    5.01    1.70   87.08    1.13   15.87
a1.25d.75        85.89   49.51     717      35    3643     529     868      12       1      33      56    0.50  130.38   13.55    3907   21.96   21.96   28.30      43    4.54    3.75    5.17    1.69   88.67    1.26   16.72

a1.5d1         falls []
a1.25d.75      falls []
```

## When a horse party sets out (attack 1.25, defence 0.75)

`set0`: at once. `set3`, `set4`: from its post only with 3 or 4 riders. With `set0` a lone rider walks onto an
undefended capital: small 6's civ 410 fell at +3 and small 3 ended at +15.

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
off              37.22   31.48     178       7    1090     130     291       3       0       8      23    0.34   90.90   18.61    1332   30.71   30.71   31.68      12    3.82       0    4.28       0   56.84    1.91   26.96
set0             75.42   44.08     262      17    1749     307     604       8       3      14      12    0.37     113   13.28    2072   22.54   22.54   28.52      32    3.83    2.72    4.72    1.32   64.38    0.61   16.43
set3             73.01   43.67     267      23    1764     288     510       6       2       6      34    0.39  121.26   17.26    2074   27.19   27.19   33.33      26    4.19    3.23    5.49    1.39   66.28    0.57   16.68
set4             69.85   44.00     139      17    1504     156     336       5       1       7      19    0.33  120.14   12.10    1704   24.00   24.00   33.54      15    4.07    2.94    5.10    1.72   57.75    0.40   16.01

off            falls [7, 115, 174]
set0           falls [3, 13, 14, 38, 62, 108, 125, 179]
set3           falls [18, 18, 20, 38, 46, 151]
set4           falls [11, 22, 39, 58, 76]

set0           ring, civs with pack animals: 41.1 -> 122.0, 14 of 14 more
set0           held, civs with pack animals: 35.4 -> 66.9, 13 of 14 more
set3           ring, civs with pack animals: 41.5 -> 111.7, 15 of 16 more
set3           held, civs with pack animals: 35.4 -> 60.7, 14 of 16 more
set4           ring, civs with pack animals: 41.2 -> 105.6, 16 of 16 more
set4           held, civs with pack animals: 35.5 -> 61.3, 15 of 16 more
```

Held out:

```
set               ring    held   claim   taken    land    wins   clans    caps   ended   leads   swing   align   ordrs   hung%     far    far%   jfar%    out%    lost  starv%   beast    army   horse    herd   stoAn   store
off              37.92   31.75      83       4    1356     112     254       3       0      18      46    0.40   88.40   16.17    1882   35.12   35.12   35.71       4    4.32       0    3.76       0   78.54    3.74   32.86
set3             90.00   53.86     645      24    3536     358     602       9       1      12      61    0.46  134.69   11.05    3439   21.95   21.95   29.70      32    4.60    4.31    5.36    1.88   83.34    0.97   12.98
set4             95.66   59.49     779      33    3597     296     482       4       0      14      66    0.45  140.51   11.32    3506   22.22   22.22   30.10      23    4.53    4.46    5.66    2.01   83.79    0.80   11.94
set0             85.89   49.51     717      35    3643     529     868      12       1      33      56    0.50  130.38   13.55    3907   21.96   21.96   28.30      43    4.54    3.75    5.17    1.69   88.67    1.26   16.72

off            falls [4, 17, 108]
set3           falls [4, 17, 27, 28, 37, 46, 92, 109, 123]
set4           falls [4, 37, 71, 83]
set0           falls [4, 6, 6, 7, 11, 23, 24, 29, 107, 114, 136, 185]

set3           ring, civs with pack animals: 41.8 -> 112.7, 33 of 33 more
set3           held, civs with pack animals: 34.8 -> 63.9, 32 of 33 more
set4           ring, civs with pack animals: 41.0 -> 105.2, 34 of 34 more
set4           held, civs with pack animals: 34.1 -> 64.8, 33 of 34 more
set0           ring, civs with pack animals: 42.6 -> 114.8, 29 of 30 more
set0           held, civs with pack animals: 35.7 -> 63.9, 29 of 30 more
```

## Medium 9 from the pick (turn 294), `set4`

| Turn | Civ 590 (Red) |
|---|---|
| +0 | no clan keeps a herd: no horsemen |
| +1 | a clan has two animals or more: horsemen can be raised |
| +5 | two foot, two riders |
| +12 | the foot army has 2 pack animals; its ring is 110 tiles, bare 41 |
| +60 | 112 tiles, bare 42 |

At +12, civ 591 has 1.1 animals and 50 tiles against 27; civ 592 has 4 and 123 against 43.

## What it shows

- Every setting tried passes each of the piece's measures on the retro maps or by its "or", so the rule holds, not one number.
- Clan carrying alone gains nothing by itself; it is what the design says and costs nothing.
- Horsemen make the motion; pack animals make the ring. Together they take the hungry share down.
- One civ's fate swings between settings. Read totals and pairs, never one civ.
- Stores run lower with horsemen (27 food to 16), and camps starved out rise from 12 to between 15 and 32.

## Spec-review's readings

Run again on `probe.diff`, attack 1.25 and defence 0.75. `both`: pack animals and clan carrying, no horsemen. `horse`: horsemen
only, set out at four. `keep3`, `keep4`: everything, set out at three or four, with the store keeping a pack for every army
(`civs::keep` summed over the civ's armies). `both` here is the sketch's code as committed and differs from the row at the top.

Seven retro maps:

```
set       held   claim   caps  ended   hung%    far   jfar%   lost   store   falls
off      31.48     178      3      0   18.61   1332   30.71     12   26.96   7, 115, 174
both     45.64     117      3      0   16.09   1204   27.41      8   23.28   7, 83, 88
horse    31.30     203      2      0   10.77   1516   26.91      6   15.12   9, 129
set4     44.00     139      5      1   12.10   1704   24.00     15   16.01   11, 22, 39, 58, 76
keep4    51.34     173      3      1   11.46   1698   22.85     13   12.01   21, 22, 129
keep3    48.95     239      5      1   12.44   1917   21.96     14   15.16   18, 20, 24, 39, 69
```

Twelve held out:

```
off      31.75      83      3      0   16.17   1882   35.12      4   32.86   4, 17, 108
both     47.22     553      6      1   19.39   3209   26.86      2   30.10   4, 24, 76, 142, 163, 173
horse    32.61     622      5      1   11.37   2762   27.84     26   15.68   4, 101, 105, 112, 153
set4     59.49     779      4      0   11.32   3506   22.22     23   11.94   4, 37, 71, 83
keep4    55.56     585      6      1    8.35   2826   21.90     18   10.86   4, 22, 36, 37, 37, 53
keep3    53.94     648     10      2   10.28   3384   22.64     23   12.02   4, 22, 37, 44, 56, 76, 108, 112, 116, 190
```

Horsemen, retro and held out: `keep3` took 151 and 442 claimed tiles, won 125 and 176 clans; `keep4` 59 and 333, 45 and 96.
Civs with pack animals gaining ring tiles under `keep3`: 15 of 15 and 33 of 33; claimed ring tiles: 15 of 15 and 31 of 33.

**Led by an idle player** (`led.rs`): each of the 21 civs raises 2 or 4 warriors onto its capital and does nothing more for 60 turns. The
turns after the pick at which capitals fall:

| Setting | 2 warriors | 4 warriors |
|---|---|---|
| main | 8, 51 | 12 |
| pack animals only | 8, 8, 14 | 12, 14 |
| `keep3` | 8, 10, 17, 19, 22 | 14, 17, 35 |
| `keep4` | 5, 8, 9, 12, 14 | 14 |

**Led on the page's maps.** Medium 9's Red (590) with two warriors: no herd at the pick, 11 herding clans and a mount from +1, animals from +4, ring
41 to 150 from +9. Small 9's 349: five herding clans, none with two animals, so no mount from +1 to +16; it falls at +17 (it doesn't on main).
