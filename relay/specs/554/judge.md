# #554 judge

## The merge verdict: not shown in the four scores; the piece's own question is answered yes

`sansfiat judge --compare` of main (`relay/specs/553/judge.json.gz`: main is that build, 263a1d2) and `judge.json.gz`, this branch at 55a43b8.
Neither run carries floors. These are the ones #553 used (#550's, one null run), so a floor of 0 is weak.

| Score | Main | Branch | Change | Floor |
|---|---|---|---|---|
| Standing: civs' share of people at +200 | 0.537 | 0.478 | −0.059 | 0.009 |
| Standing: leader's share at +200 | 0.300 | 0.269 | −0.031 | 0.001 |
| Doubt: lead changes | 11 | 10 | −1 | 0 |
| Doubt: swings | 38 | 28 | −10 | 0 |
| Doubt: spread at +200 | 0.223 | 0.234 | +0.011 | 0.010 |
| Decisions: AI orders in 100 turns | 154.4 | 140.4 | −14.0 | 10.6 |
| Motion: clans changing hands | 845 | 762 | −83 | 3 |
| Motion: people changing hands | 5040 | 4587 | −453 | 93 |
| Motion: land changing hands | 2628 | 2479 | −149 | 162 |
| Health: panics, digest mismatches | 0, 0 | 0, 0 | 0 | 0 |
| Armies: camps lost | 8 | 6 | −2 | 2 |
| Led civ's Standing over the idle one | 0.122 | 0.107 | −0.015 | 0.009 |

**The drop in Standing is these seven games, not the rule.** Three of the seven maps carry it (small 3 alone is −0.35). On 48 small maps nobody had run (seeds
124 to 171, 200 turns, trade on against off) the civs' share of people moves +0.007 (s.e. 0.017) and the leader's +0.003 (0.016). One null run
understates how far a game drifts: the branch one commit earlier read 0.454, 20 lead changes and 916 clans changing hands on the same maps.

The claim that cuts a route fires once on the seven maps, so the player's lever is proved on the page and on stages, not by the AI's play.

## AC3, against the control with trade off

| Map | Salt, steps at +200, on / off | Obsidian, on / off | Crossing trades over the watch | Crossing at +200 (on, off) | Starving | Civs' share, branch / main | Cuts |
|---|---|---|---|---|---|---|---|
| small 2 | 2.74 / 2.14 | 2.58 / 2.55 | 2.15% / 0.52% | 2/165, 0/181 | 5.7% / 5.5% | 0.734 / 0.766 | 1 |
| small 3 | 3.45 / 2.83 | 3.42 / 3.05 | 3.02% / 0.49% | 4/91, 0/102 | 4.0% / 4.3% | 0.296 / 0.648 | 0 |
| small 6 | 2.87 / 3.24 | 3.37 / 3.23 | 2.22% / 0.92% | 2/134, 0/133 | 5.6% / 6.4% | 0.578 / 0.686 | 0 |
| small 9 | 3.65 / 3.03 | 2.73 / 3.45 | 3.11% / 0.46% | 3/137, 0/141 | 5.1% / 4.5% | 0.681 / 0.556 | 0 |
| medium 8 | 3.43 / 2.60 | 3.80 / 3.15 | 3.49% / 0.17% | 11/309, 0/291 | 5.2% / 3.7% | 0.300 / 0.403 | 0 |
| medium 9 | 4.41 / 2.88 | 3.58 / 2.64 | 3.35% / 0.27% | 9/216, 0/192 | 4.7% / 4.6% | 0.458 / 0.468 | 0 |
| large 8 | 5.40 / 4.33 | 3.95 / 4.28 | 3.48% / 0.46% | 25/694, 1/668 | 5.0% / 3.6% | 0.297 / 0.233 | 0 |
| **Mean, or pooled** | **3.71 / 3.01** | **3.35 / 3.19** | **10,927 of 342,255 = 3.19% / 1,439 of 335,053 = 0.43%** | **56/1,746, 1/1,708** | **5.04% / 4.15%** | | **1** |

Four of these maps were used in tuning, so the same readings on 48 maps that nobody had run, small 124 to 171 (`review/fresh-distance.txt`):

| | Trade on | Trade off | Change (s.e.) | Higher on |
|---|---|---|---|---|
| Salt, steps | 3.62 | 3.26 | +0.36 (0.09) | 34 of 48 |
| Obsidian, steps | 3.24 | 2.92 | +0.32 (0.11) | 34 of 48 |
| Crossing trades | 2.79% | 0.50% | +2.29 (0.13) | 48 of 48 |
| Starving clan-turns | 5.84% | 5.42% | +0.42 (0.16) | 31 of 48 |
| People | 742 | 740 | +2 (5) | 27 of 48 |

The issue's older counts, on / off: civ stores with salt or obsidian 1 and 11 / 1 and 11, armies carrying obsidian 5 / 6, army-turns fed at a foreign
market 34 / 56. They are few and swing between builds (72 one commit earlier).

## Routes on the seven maps

5,164 begun, 9,252 turns in 5,065 closed spells (1.8 each, longest 74). 3,754 ended as no longer paying, 189 with a changed festival, 4 to a rival
host, 1 cut. 9,851 route-turns: 8,834 gained food, 430 offered nothing. 1,372 food over 17,309 days, 0.079 a day. No full-time trader.

## Turn cost

Large 8, `--after 50`, three alternating runs: main 30.8, 30.9, 31.1 ms a turn; branch 36.9, 36.4, 36.9 (**+19%**; one commit earlier 35.0, +14%). The
spec's target of 5% is missed. The two worlds differ, so part of it is what the turn holds and not the trade step.

With `--no-trade` the digests at turn 400 equal main's on small 6, medium 9 and large 8.
