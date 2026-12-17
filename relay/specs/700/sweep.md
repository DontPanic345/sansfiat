# #700 the sweep (build-1)

`sansfiat sweep --judge` and `--judge --json`, once each, at relay/700's `b7239d9` (538 s), and the
same on `origin/relay/700-base` built in a worktree (344 s). Full text: `sweep/head.txt`,
`sweep/base.txt`. `judge --compare base.json head.json` (A = base, B = #700): `sweep/compare.txt`.

## D8: the led games with the Reach player as a fourth control (met)

As printed (#700). Each civ is the planner's Standing and place, then the AI's, idle's and the
Reach player's:

```
led games (each civ led by the planner, beside the same civ on the AI, led idle and led by the Reach player; Standing at the end and place):
  small  seed   2  Red 0.354 #1 moves 6 limit +200 (AI 0.354 #1, idle 0.164 #2 moves 1 limit +200, reach 0.247 #2 moves 5 limit +200); Blue 0.260 #2 moves 4 limit +200 (AI 0.257 #2, idle 0.189 #2 moves 0 limit +200, reach 0.302 #2 moves 2 limit +200); Gold 0.101 #3 moves 0 limit +200 (AI 0.058 #3, idle 0.052 #3 moves 0 limit +200, reach 0.091 #3 moves 0 limit +200)
  small  seed   3  Red 0.268 #1 moves 2 limit +200 (AI 0.287 #1, idle 0.000 #3 moves 1 fell +3, reach 0.193 #2 moves 7 limit +200); Blue 0.212 #2 moves 2 limit +200 (AI 0.117 #2, idle 0.082 #2 moves 0 limit +200, reach 0.128 #2 moves 2 limit +200); Gold 0.000 #3 moves 0 fell +4 (AI 0.000 #3, idle 0.000 #3 moves 0 fell +3, reach 0.000 #3 moves 0 fell +21)
  small  seed   6  Red 0.312 #1 moves 7 limit +200 (AI 0.178 #2, idle 0.000 #3 moves 1 fell +4, reach 0.000 #3 moves 5 fell +199); Blue 0.125 #3 moves 6 limit +200 (AI 0.128 #3, idle 0.000 #3 moves 2 fell +4, reach 0.144 #3 moves 2 limit +200); Gold 0.230 #1 moves 6 limit +200 (AI 0.203 #1, idle 0.000 #3 moves 0 fell +178, reach 0.146 #2 moves 3 limit +200)
  small  seed   9  Red 0.253 #1 moves 1 limit +200 (AI 0.136 #3, idle 0.000 #3 moves 1 fell +5, reach 0.134 #3 moves 7 limit +200); Blue 0.117 #3 moves 4 limit +200 (AI 0.139 #2, idle 0.099 #3 moves 0 limit +200, reach 0.109 #3 moves 0 limit +200); Gold 0.386 #1 moves 6 limit +200 (AI 0.247 #1, idle 0.127 #3 moves 6 limit +200, reach 0.228 #1 moves 2 limit +200)
  medium seed   8  Red 0.135 #1 moves 0 limit +250 (AI 0.149 #1, idle 0.095 #1 moves 0 limit +250, reach 0.113 #1 moves 0 limit +250); Blue 0.027 #3 moves 1 limit +250 (AI 0.027 #3, idle 0.023 #3 moves 1 limit +250, reach 0.049 #3 moves 1 limit +250); Gold 0.020 #3 moves 0 limit +250 (AI 0.036 #2, idle 0.011 #3 moves 0 limit +250, reach 0.078 #2 moves 1 limit +250)
  medium seed   9  Red 0.092 #3 moves 1 limit +250 (AI 0.035 #3, idle 0.024 #3 moves 1 limit +250, reach 0.059 #3 moves 1 limit +250); Blue 0.164 #2 moves 1 limit +250 (AI 0.169 #2, idle 0.078 #2 moves 1 limit +250, reach 0.141 #2 moves 1 limit +250); Gold 0.183 #1 moves 0 limit +250 (AI 0.202 #1, idle 0.042 #2 moves 3 limit +250, reach 0.038 #3 moves 1 limit +250)
  large  seed   8  Red 0.072 #2 moves 1 limit +300 (AI 0.065 #2, idle 0.033 #2 moves 1 limit +300, reach 0.039 #2 moves 1 limit +300); Blue 0.127 #1 moves 0 limit +300 (AI 0.159 #1, idle 0.064 #2 moves 1 limit +300, reach 0.092 #1 moves 2 limit +300); Gold 0.142 #1 moves 1 limit +300 (AI 0.000 #3, idle 0.000 #3 moves 1 fell +5, reach 0.000 #3 moves 1 fell +51)
  doubt: the led civ's place changed in 15 of 21 games (49 changes; idle 13 games, 21); lead changes 41 (idle 17)
  ends: before the limit 1 of 21 (1 by the led civ's fall); idle 7 (7 by its fall); won 10 (idle 1)
  leading: Standing at the end 0.1706 against idle 0.0515, gain +0.1191; ahead of its idle self in 20 of 21
  controls: the AI's Standing at the end 0.1403, the planner above it in 12 of 21; the Reach player's 0.1110, won 3, fell 3, its place changed in 17 games, lead changes 45; the planner above it in 16 of 21
```

- The `controls:` line is there. The AI with no civ led ends at 0.1403 and the Reach player at
  0.1110. The planner beats the AI in 12 of 21 games and the Reach player in 16.
- Counted from the rows at three decimals, the Reach player is above idle in 17 of 21 games and
  above the AI in 7.
- One odd row: small 6 Red on reach is `0.000 #3 … fell +199`. The Reach player's Red holds its
  capital for 198 turns past the pick and loses it one turn before the limit.
- The planner's `leading:` gain is up: 0.1706 against idle 0.0515 (+0.1191, ahead in 20 of 21).
  The base reads 0.0996 against 0.0554 (+0.0442, 13 of 21). Led civs that fell before the limit:
  1 of 21 (base 8).

The base's led rows (no Reach control; its claims brought clans):

```
led games (each civ led by the planner, beside the same civ led and idle):
  small  seed   2  Red 0.342 #1 moves 2 limit +200 (idle 0.287 #2 moves 1 limit +200); Blue 0.000 #3 moves 4 fell +155 (idle 0.000 #3 moves 2 fell +6); Gold 0.106 #3 moves 0 limit +200 (idle 0.000 #3 moves 0 fell +51)
  small  seed   3  Red 0.000 #3 moves 1 fell +20 (idle 0.000 #3 moves 1 fell +3); Blue 0.279 #2 moves 2 limit +200 (idle 0.056 #2 moves 2 limit +200); Gold 0.000 #3 moves 0 fell +4 (idle 0.000 #3 moves 0 fell +3)
  small  seed   6  Red 0.000 #3 moves 2 fell +10 (idle 0.000 #3 moves 1 fell +4); Blue 0.000 #3 moves 0 fell +24 (idle 0.000 #3 moves 0 fell +4); Gold 0.000 #2 moves 8 fell +76 (idle 0.089 #2 moves 0 limit +200)
  small  seed   9  Red 0.000 #3 moves 1 fell +51 (idle 0.000 #3 moves 1 fell +5); Blue 0.163 #3 moves 6 limit +200 (idle 0.103 #2 moves 1 limit +200); Gold 0.350 #1 moves 2 limit +200 (idle 0.164 #2 moves 3 limit +200)
  medium seed   8  Red 0.155 #1 moves 0 limit +250 (idle 0.098 #1 moves 0 limit +250); Blue 0.035 #3 moves 0 limit +250 (idle 0.032 #3 moves 0 limit +250); Gold 0.075 #2 moves 0 limit +250 (idle 0.069 #2 moves 0 limit +250)
  medium seed   9  Red 0.086 #3 moves 2 limit +250 (idle 0.055 #3 moves 2 limit +250); Blue 0.142 #2 moves 3 limit +250 (idle 0.120 #2 moves 5 limit +250); Gold 0.192 #1 moves 3 limit +250 (idle 0.048 #3 moves 1 limit +250)
  large  seed   8  Red 0.083 #1 moves 2 limit +300 (idle 0.042 #2 moves 1 limit +300); Blue 0.083 #1 moves 3 limit +300 (idle 0.000 #3 moves 2 fell +121); Gold 0.000 #3 moves 1 fell +4 (idle 0.000 #3 moves 1 fell +4)
  doubt: the led civ's place changed in 15 of 21 games (42 changes; idle 14 games, 24); lead changes 44 (idle 18)
  ends: before the limit 8 of 21 (8 by the led civ's fall); idle 9 (9 by its fall); won 6 (idle 1)
  leading: Standing at the end 0.0996 against idle 0.0554, gain +0.0442; ahead of its idle self in 13 of 21
```

## Totals, beside the base

| line | base (`relay/700-base`) | #700 |
|---|---|---|
| `total standing` | top at +200 0.257, aligned at +200 0.405, on land at +200 0.000 | top at +200 0.228, aligned at +200 0.421 |
| `total doubt` | lead changes 9 on 5 maps, spread +100 0.210 +200 0.217, swings 14; no claims: lead changes 5 on 2 maps | lead changes 15 on 4 maps, spread +100 0.160 +200 0.173, swings 11; no claims: lead changes 12 on 4 maps |
| `total motion` | clans changed 346, people 1975.5, land tiles 703; clans left 18, joined 282, 223 on a civ's land after 0.0 turns there; claimed tiles taken 56 | clans changed 304, people 1938.0, land tiles 1131; clans left 0, joined 271, 177 on a civ's land after 24.0 turns there; claimed tiles taken 171 |
| `total armies` | camps kept 16 of 21, warriors starved 124, camps lost 27, people vs control 0.986 | camps kept 6 of 21, warriors starved 128, camps lost 67, people vs control 0.991 |
| `total fight` | (control, fighting off): people fallen 21.91 (0.00), tiles taken 8 (0), armies surrendered 0 (0) | (control, fighting off): people fallen 29.84 (0.00), tiles taken 17 (0), armies surrendered 0 (0) |
| `total end` | games ended before the limit 1 of 7 (no fight 0 of 7), turns to the end 205.0 (228.6), capitals fallen 5 (0) | games ended before the limit 0 of 7 (no fight 0 of 7), turns to the end 228.6 (228.6), capitals fallen 2 (0) |
| `total health` | pre-games by centres 7 of 7, panics 0, digest mismatches 0 | pre-games by centres 7 of 7, panics 0, digest mismatches 0 |
| `total settling` | civs +100 147/507 clans (962/3118 people), +200 134/508 clans (934/3240 people), settles 191 back 34, born a person a turn settled 0.0074 gathering 0.0075; unaligned +100 171/1311 clans (1377/7409 people), +200 175/1325 clans (1430/7543 people), settles 198 back 26, born a person a turn settled 0.0081 gathering 0.0034; towns at +200 16, capital towns 3 of 16; changes 0.096 per 100 clan-turns, clans changed 438 (twice or more 11) | civs +100 157/485 clans (1171/3311 people), +200 163/506 clans (1287/3608 people), settles 216 back 37, born a person a turn settled 0.0086 gathering 0.0078; unaligned +100 162/1338 clans (1123/7226 people), +200 159/1323 clans (1153/7273 people), settles 190 back 13, born a person a turn settled 0.0080 gathering 0.0032; towns at +200 17, capital towns 2 of 19; changes 0.098 per 100 clan-turns, clans changed 442 (twice or more 13) |

How to read them:

- **Standing.** top 0.257 → 0.228, aligned 0.405 → 0.421. The base's `on land` part is gone
  (D5).
- **Doubt.** Lead changes go from 9 on 5 maps to 15 on 4 maps. Spread +200 goes from 0.217 to
  0.173, and swings from 14 to 11.
- **People in civs' clans at +200.** 3240 → 3608, from the `settling` line. It matches `ai.md`.
- **End.** On the base, 1 of 7 games ended before the limit and 5 capitals fell. On #700, none
  ended early and 2 capitals fell.
- **Health.** Both read pre-games by centres 7 of 7, panics 0 and digest mismatches 0.
- **Armies.** Camps kept 16 → 6 and camps lost 27 → 67. Warriors starved 124 → 128. The planner's
  bands march off the ring to clan homes (`army-turns outside` 1276 → 1832), and AI orders per 100
  turns double (66.6 → 140.3, moves 41 → 105).
- **Motion.** Clans changed 346 → 304, and none left a civ (base 18). Land tiles changed
  703 → 1131, and claimed tiles taken 56 → 171.
