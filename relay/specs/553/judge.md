# #553 judge

## The merge verdict: better, with less doubt

`sansfiat judge --compare` of main's own `sweep --judge --json` (the review ran it on main's head) and `judge.json.gz`. Main equals the
branch's no-beer control on every map and every metric, but for the row beer adds to `trade.goods`. Neither run carries floors: these are #550's, one null
run, so a floor of 0 is weak.

| Score | Main | Branch | Change | Floor |
|---|---|---|---|---|
| Standing: civs' share of people at +200 | 0.4604 | 0.5370 | +0.0766 | 0.0094 |
| Standing: leader's share at +200 | 0.2711 | 0.3001 | +0.0290 | 0.0006 |
| Doubt: lead changes | 24 | 11 | −13 | 0 |
| Doubt: swings | 33 | 38 | +5 | 0 |
| Doubt: spread at +200 | 0.2337 | 0.2230 | −0.0107 | 0.0098 |
| Decisions: AI orders in 100 turns | 130.8 | 154.4 | +23.6 | 10.6 |
| Motion: clans changing hands | 694 | 845 | +151 | 3 |
| Motion: people changing hands | 4697 | 5040 | +343 | 93 |
| Motion: land changing hands | 2118 | 2628 | +510 | 162 |
| Health: panics, digest mismatches | 0, 0 | 0, 0 | 0 | 0 |
| Armies: camps lost | 9 | 8 | −1 | 2 |
| Led civ's Standing over the idle one | 0.137 | 0.122 | −0.015 | 0.0094 |

- **The question** (clans at a civ's markets, capital towns): clans 285 to 413, up on six of seven maps, down on small 9 (42 to 38). Towns 3 to 6, up on
  small 6, small 9 and medium 9, level on the others.
- **Mechanism.** 16 of 21 civs feast. Without the feast, beer gains nothing (`probe.md`), and a host that stops loses clans (`canvas.md`).
- **Earlier pieces.** Pack animals still widen the ring for 19 of 20 civs measured (17 of 17 on main). Settlements founded go from 6 to 24, and
  settlements standing at +200 from 6 to 21. The planner's led civ wins 7 of 21 games, 11 on main; it is ahead of idle in 16 on both.
- **Does it pay the host?** (`review/host.rs`, small 304 to 331, one civ at a time pours 4 or 0 from the pick, 100 turns.) Pouring: 971 clans at its market
  against 867, 1933 of its own against 1725, its share of people 1471 points summed against 1353, and 10 civs out against 13.

# build-4's readings

Built on b5def2c's sketch and build-3's tuning, with no number changed here. Run from `engine/`:

- `target/release/sansfiat sweep --judge --json` (213 s, 0 panics), kept as `judge.json.gz` beside this file.
- `beer.rs off on` (the seven retro maps), `SMALL=12` (small 20 to 31) and `FROM=40 SMALL=24` (small 40 to 63): the
  harness in `relay/specs/553/beer.rs`, with the same control (`Config.beer` off). Output below.
- `led.rs off on` (the harness in `relay/specs/551/led.rs`, with `Config.beer` in place of `Config.pack`).

Readings are in each run's own units: the sweep's totals are sums over maps unless a row says mean.

## AC3 (checks.md), each bound as it reads

| Bound | Reading (beside control) | Holds |
|---|---|---|
| Seven retro: capital towns at +200 | 6 against 3 | yes |
| Seven retro: clans at a civ's markets at +200 | 413 against 285 | yes |
| Seven retro: both means over the turns | capital towns 6.8 against 2.0; clans 348 against 236 | yes |
| Twelve (small 20 to 31): capital towns at +200 | 5 against 3 | yes |
| Twelve: clans at a civ's markets at +200 | 592 against 450 | yes |
| Twelve: both means over the turns | capital towns 4.8 against 3.1; clans 514 against 413 | yes |
| 19 together: both counts at +200 | capital towns 11 against 6; clans 1005 against 735 | yes |
| 19 together: both means over the turns | capital towns 11.6 against 5.1; clans 862 against 649 | yes |
| 24 (small 40 to 63): capital towns at +200 | 10 against 9 | yes, by one |
| 24: clans at a civ's markets at +200 | 1040 against 835 | yes |
| 24: both means over the turns | capital towns 10.7 against 7.5; clans 957 against 775 | yes |
| Starving within half a point, retro seven | 4.77 against 4.36 (+0.41) | yes, little room |
| Starving within half a point, twelve | 4.59 against 4.64 (−0.05) | yes |
| Starving within half a point, 24 | 5.26 against 4.77 (+0.49) | yes, by 0.01 |
| Led civs that fall, of 21, two warriors | 5 against 3 | at the bound |
| Led civs that fall, of 21, four warriors | 4 against 3 | yes |

The "2 civ stores hold salt or obsidian" on main in AC3 is not reproduced as one number. On the seven retro maps
the control reads 9 civ stores (capitals and settlements) holding either at +200, and the run 12. Per map, the run is
higher on small 2, small 3, medium 8 and small 9 and equal or lower elsewhere (table below).

## The Goal: civs that held a feast

16 of the 21 civs on the seven retro maps held a feast, the others none. Turns each held one (of 200):
453 181, 454 178, 455 3, 174 169, 410 198, 411 134, 412 189, 348 197, 349 197, 744 186, 745 126, 746 2, 591 187,
1599 198, 1600 193, 1601 187. The turns any civ held one total 1331 (of 1400 map-turns). The first feast came at
+1 on five maps, +2 on two, and +21 on small 3. Every run has a feast in the first turns after the pick.

## The per-map table, beside the control

Run first, control after the slash. Means are over the 200 turns. "Wares" is civ stores holding salt or obsidian at +200.

| Map | Capital towns +200 | Mean | Clans at civ markets +200 | Mean | Wares | Feast turns | First | Civs feasting | Brewed a turn | Given a turn |
|---|---|---|---|---|---|---|---|---|---|---|
| small 2 | 0 / 0 | 0.9 / 0.2 | 93 / 57 | 76 / 46 | 3 / 3 | 190 | +2 | 3 of 3 | 25.6 | 10.4 |
| small 3 | 0 / 0 | 0.0 / 0.0 | 25 / 23 | 23 / 20 | 1 / 0 | 169 | +21 | 1 of 2 | 4.3 | 1.3 |
| small 6 | 1 / 0 | 1.0 / 0.1 | 77 / 31 | 70 / 34 | 2 / 2 | 200 | +1 | 3 of 3 | 30.3 | 11.5 |
| small 9 | 2 / 1 | 1.9 / 0.7 | 38 / 42 | 38 / 38 | 1 / 0 | 199 | +2 | 2 of 2 | 22.3 | 7.7 |
| medium 8 | 1 / 1 | 0.6 / 0.1 | 42 / 40 | 34 / 29 | 3 / 2 | 186 | +1 | 3 of 3 | 27.8 | 7.9 |
| medium 9 | 1 / 0 | 0.1 / 0.0 | 38 / 36 | 36 / 34 | 1 / 1 | 187 | +1 | 1 of 2 | 21.0 | 3.6 |
| large 8 | 1 / 1 | 2.3 / 0.8 | 100 / 56 | 71 / 34 | 1 / 1 | 200 | +1 | 3 of 3 | 61.6 | 12.7 |
| **Seven** | **6 / 3** | **6.8 / 2.0** | **413 / 285** | **348 / 236** | **12 / 9** | 1331 | +1 | 16 of 21 | 192.8 | 55.1 |

Small 9 gains a capital town (2 against 1) but has fewer clans at +200 (38 against 42), its mean level at 38. Medium 9
gains a town and two clans. Small 2, small 6 and large 8 carry most of the gain.

## The twelve and the 24 (beer.rs)

| Setting | Capital towns +200 | Mean | Clans +200 | Mean | Starve % | People | Joined | Land | Clans |
|---|---|---|---|---|---|---|---|---|---|
| Twelve, off | 3 | 3.1 | 450 | 413 | 4.64 | 9073 | 608 | 915 | 1729 |
| Twelve, on | 5 | 4.8 | 592 | 514 | 4.59 | 9109 | 756 | 1027 | 1715 |
| 24, off | 9 | 7.5 | 835 | 775 | 4.77 | 18623 | 1165 | 1771 | 3330 |
| 24, on | 10 | 10.7 | 1040 | 957 | 5.26 | 18228 | 1466 | 2205 | 3317 |

(Joined, Land and Clans are the harness's columns: clans joined, land tiles changed civ, clans that changed civ.)

## Beside probe.md

| Set | probe.md "no beer (main)" | This control | probe.md "the start" | This run |
|---|---|---|---|---|
| Seven, capital towns +200 | 3 | 3 | 5 | 6 |
| Seven, clans at civ markets +200 | 285 | 285 | 365 | 413 |
| Seven, starving % | 4.36 | 4.36 | 4.43 | 4.77 |
| Twelve, capital towns +200 | 3 | 3 | 7 | 5 |
| Twelve, clans at civ markets +200 | 450 | 450 | 524 | 592 |
| 24, clans at civ markets +200 | 835 | 835 | 1055 | 1040 |

The controls match probe.md exactly. The run sits above the sketch on the seven maps, which is build-3's tuning (what
a feast is worth), and two under it on the twelve's capital towns. The 24's clans
are 15 under the sketch and 205 over the control.

## The general scores, beside the control's (judge sweep, seven retro maps)

| Score | Run | Control |
|---|---|---|
| Standing at +200, top (mean over maps) | 0.300 | 0.271 |
| Standing at +200, aligned (mean over maps) | 0.537 | 0.460 |
| Lead changes (maps with one) | 11 (4) | 24 (5) |
| Spread at +200 (mean over maps) | 0.223 | 0.234 |
| Spread min / max (mean over maps) | 0.041 / 0.244 | 0.039 / 0.250 |
| Swings | 38 | 33 |
| Orders per 100 (mean over maps) | 154.4 | 130.8 |
| Clans changed civ | 845 | 694 |
| People in clans that changed civ | 5040 | 4698 |
| Land tiles changed civ | 2628 | 2118 |
| Clans joined | 592 | 463 |
| Clans left | 40 | 4 |
| Claimed tiles taken | 536 | 385 |
| Starving (pooled clan-turns) | 4.15% (19949 of 480760) | 3.92% (18911 of 482802) |
| Starving (mean over maps) | 4.77 | 4.36 |
| Capitals fallen | 3 | 4 |
| Conquests before the limit | 1 | 0 |
| Civs alive at +200 | 18 | 17 |
| People at the end | 10950 | 10839 |
| Panics | 0 | — |
| Digest mismatches (the two army runs) | 0 | — |

Led civs (`led.rs`, two and four warriors on the capital, 21 games): two warriors, 5 fell against the control's 3;
four warriors, 4 against 3. The sweep's own led games (the planner, all civs) have no beer control in the JSON: 4 of 21
fell early, and 11 of 21 fell when idle, on the run.

## What moved against the piece

- **Lead changes fell, from 24 to 11.** Fewer changes is a steadier lead, which can read as less contest.
- **Clans left, 40 against 4** (`ClanLeft` events). Not traced here.
- **Starving rose by +0.41 on the seven and +0.49 on the 24**, both inside the half point and the 24's by 0.01.
  Pooled over clan-turns it is +0.23. The bound holds, with no room left for another tune.
- **Capital towns at +200 on the 24 rose by one** (10 against 9). The mean over the turns carries the gain there.
- **Small 9 has fewer clans at +200** (38 against 42), though its mean over the turns is level (see the table).
- **Orders per 100 rose by 18%.** Not traced here; no bound reads it.
- **Led civs fall at the bound with two warriors** (5 against 3). Four warriors is 4 against 3.

Nothing here is tuned. Maps 40 to 63 were read once, as the brief asked, and the readings above are as they came.
