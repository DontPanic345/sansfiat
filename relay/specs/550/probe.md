# #550 probe: the herd's rule, settled on the retro maps

A sketch of the piece on main at `4b32547` (`probe.diff`, not for merging: its numbers come from a
setting string). Its harness, `core/examples/herds.rs`, runs each map's pre-game once, then every
setting from that pick to +200, four games at a time: the seven retro maps under five settings take about a minute.

```
git worktree add --detach /tmp/probe 4b32547 && cd /tmp/probe && git apply <repo>/relay/specs/550/probe.diff
cd engine && cargo build --release -p engine --example herds
C=CIV=1,FED=1,DROP=1,TEND=24,GRAZE=18,MINT=3
target/release/examples/herds off:OFF=1 m3:$C > m.txt            # the retro maps
SMALL=16 target/release/examples/herds off:OFF=1 m3:$C > l.txt   # sixteen more small maps, seeds 20-35
python3 <repo>/relay/specs/550/probe-read.py m.txt -v
```

`m3` with those values **is the settled rule**. `off` equals main: every civ's Standing at +200 is
`sweep --judge --json`'s on main, difference 0.

**Gain** is a civ's mean Standing over +101 to +200 less the same with herds off. A **grass civ** gives
under a tenth of its days to fields at +200 with herds off (12 of 21 on the retro maps today, 36 of 48 on
the small ones). One game is one draw, so each row gives the standard error over civs.

| Setting | Retro: grass gain (s.e.), up | Small: grass gain (s.e.), up | Tiles a person, herders / farmers | Reach, herders / farmers (retro) | Starving, retro |
|---|---|---|---|---|---|
| Every clan in the world herds, graze 12 | – | +0.006 (0.004), 24 of 44 | 0.55 / 0.29 (small) | – | – |
| Only a civ's clans, graze 12, tend 8 | – | +0.019 (0.005), 34 of 44 | 0.55 / 0.29 (small) | – | – |
| `g18`: civ's clans, graze 18, tend 24 | +0.022 (0.008), 8 of 12 | +0.036 (0.005), 32 of 36 | 0.42 / 0.22 | 0.69 / 0.55 | 1.25 |
| **`m3`: `g18`, and a herd needs three grass tiles** | **+0.016 (0.006), 9 of 12** | **+0.021 (0.006), 26 of 36** | **0.71 / 0.23** | **1.27 / 0.60** | **1.05** |
| `whole`: `g18`, a herder sends a daughter off, not halving its land | +0.022 (0.011), 9 of 12 | +0.027 (0.006), 29 of 36 | 0.47 / 0.23 | 0.81 / 0.63 | 1.58 |
| `m3whole`: both | +0.006 (0.008), 8 of 12 | +0.023 (0.005), 24 of 36 | 0.76 / 0.23 | 1.37 / 0.58 | 1.36 |

The first two rows ran on twenty small maps. Reach is the steps from home to a clan's furthest tile, mean over clans at +200.

## What it settles

- **Days follow the herd.** #342's herds never fed anyone, or starved their clans, because a clan paid
  a full share of days to a herd that was still small. Here the share is the most days a clan
  gives: it spends `share × herd ÷ K` and the rest go back to its other jobs. A new herd costs little.
- **The clan eats what grows past half of K**, where a herd breeds fastest. Herds rest at half of what
  their land and days carry (1,206 animals on 2,562 of room over the retro maps at +200).
- **The notch weighs the steady herd**: a herd at K ÷ 2, its yield `breed × K ÷ 4`, and the days it takes.
- **Only a civ's clans take up herds.** Standing is a share of the world's people. When unaligned
  clans herd too, everyone grows and the grass civs' share hardly moves.
- **A herd needs three grass tiles.** Without that, 41% of herder clan-turns are on one tile and
  herders reach 2 steps less often than farmers (8% of clan-turns against 14%). With it 30% do, against 10%.
- A cheaper land margin, lighter herding walks and counting the herd's yield past the clan's target
  each moved reach by nothing. A fourth tile, tried with `whole` and graze 24, widened land and halved the gain. All dropped.
- Without the lean (a hungry clan eating into its herd), starving on the small maps goes from about 1.0 to 1.78 times.
- **Fields still pay**: farming civs gain +0.022 at +200 against no fields, with herds on (main +0.029).

## The settled rule, civ by civ (`m3`, Standing at +200)

| Map | Pick | Civ | Herds on | Herds off | Animals, share of food from the pick |
|---|---|---|---|---|---|
| small2 | 281 | 453 (grass) | 0.337 | 0.305 | 0.01 |
| small2 | 281 | 454 (grass) | 0.239 | 0.284 | 0.01 |
| small2 | 281 | 455 (grass) | 0.082 | 0.059 | 0.14 |
| small3 | 179 | 174 (grass) | 0.174 | 0.181 | 0.05 |
| small3 | 179 | 175 (grass) | 0.126 | 0.089 | 0.14 |
| small3 | 179 | 176 (grass) | 0.000 | 0.000 | 0.03 |
| small6 | 250 | 410 | 0.173 | 0.164 | 0.05 |
| small6 | 250 | 411 (grass) | 0.101 | 0.100 | 0.10 |
| small6 | 250 | 412 | 0.167 | 0.183 | 0.03 |
| small9 | 249 | 347 (grass) | 0.004 | 0.078 | 0.11 |
| small9 | 249 | 348 | 0.120 | 0.075 | 0.05 |
| small9 | 249 | 349 | 0.213 | 0.150 | 0.04 |
| medium8 | 280 | 744 | 0.106 | 0.117 | 0.00 |
| medium8 | 280 | 745 (grass) | 0.038 | 0.038 | 0.07 |
| medium8 | 280 | 746 | 0.070 | 0.069 | 0.00 |
| medium9 | 294 | 590 (grass) | 0.087 | 0.057 | 0.19 |
| medium9 | 294 | 591 | 0.098 | 0.116 | 0.04 |
| medium9 | 294 | 592 (grass) | 0.058 | 0.039 | 0.20 |
| large8 | 309 | 1599 | 0.034 | 0.051 | 0.01 |
| large8 | 309 | 1600 | 0.069 | 0.150 | 0.00 |
| large8 | 309 | 1601 (grass) | 0.038 | 0.000 | 0.04 |

Medium 9 herds most: civs 590 and 592 get a fifth of their food from herds and farm next to nothing.
Clan 566 there, home tile 568, holds 2.4 animals ten turns after the pick, 9.9 at +20 and 13.9 from +30,
on 3 then 4 tiles. Small 9's civ 347 falls from 0.078 to 0.004: one draw, and it recovers under `g18` (0.146).
