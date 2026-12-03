# #546 health

Each change against the one before, on the seven retro maps (`health-trace.py`, from this
directory). Control: `judge-main.json` (main at 46b4a51: 7/7 pre-games by centres, no panic, no
digest mismatch) and `trace-main.json.gz`.

## 1. Config.ai and the fresh zone (build-1)

`python health-trace.py "$cli" judge-main.json trace-main.json.gz trace-fresh.json.gz`, with a release
CLI of relay/546 after build-1:

| Map | Old last turn and digest | New last turn and digest | First different turn and digests |
|---|---|---|---|
| small-2 | 481 4a281d778dadfb82 | 481 4a281d778dadfb82 | same throughout |
| small-3 | 379 9340e4d49adfef20 | 379 9340e4d49adfef20 | same throughout |
| small-6 | 450 f641d33032c2e25f | 450 f641d33032c2e25f | same throughout |
| small-9 | 449 0726b4cbb4446f5c | 449 0726b4cbb4446f5c | same throughout |
| medium-8 | 530 7354b001c0598bdb | 530 7354b001c0598bdb | same throughout |
| medium-9 | 544 161d5b6427005d0e | 544 161d5b6427005d0e | same throughout |
| large-8 | 609 dfa64d2c5ab1086d | 609 dfa64d2c5ab1086d | same throughout |

Every map is the same throughout, so the world is main's: no `SAVE_VERSION` bump, no sweep, and
`judge-main.json` stands as the control for build-2. Health and the armies are main's
(`judge-main.json`). `Config.ai` is written only when off and left out of the digest.

### The witness: small 2, ordered (`witness.rs`)

Small 2 at its pick (281), led by civ 454, the planner off (`Config.ai`): raise 8 for 454 (army
#459), move it to tile 257 and civ 455's scout #458 to tile 230, end three turns; on turn 284 the army
stands at (−5, 4) and the scout at (−6, 5). Zone #459 over [230, 257] and end the turn. Main's
engine ran it with only the `Config.ai` switch added.

| Build | Turn 285: #459 holds | Scout #458 | Its note |
|---|---|---|---|
| main (+ `Config.ai`) | [230, 257] | (−6, 5), trapped in Blue's zone | trapped at (-6, 5): it can't leave Blue's zone until the zone lifts or the army leaves |
| relay/546 | [230, 257] | (−7, 6), idle | slipped out of Blue's zone at (-6, 5) to (-7, 6): painted over it this turn |

## 2. The retreat drops its fled tile; a lost march doesn't walk on (build-2)

Two fixes in one sweep (`war.md` §3.3 and §3.5 for the retreat, Decided 7 for the march). `SAVE_VERSION`
33 (the four `cli/tests/save.rs` digests don't move: they watch seeds the fixes don't reach).
`sweep --judge --json` is `judge-war.json.gz`; `judge --compare judge-main.json` on it:

| Health | Control (main) | Now |
|---|---|---|
| pre-games ended by centres | 7/7 | 7/7 |
| panics | 0 | 0 |
| digest mismatches | 0 | 0 |

| Armies | Control | Now |
|---|---|---|
| camps kept / of | 14 / 21 | 15 / 21 |
| camps lost | 25 | 23 |
| people vs control | 0.9831 | 0.9903 |

`python health-trace.py "$cli" judge-war.json.gz trace-fresh.json.gz trace-war.json.gz` (trace in `trace-war.json.gz`):

| Map | Old last turn and digest | New last turn and digest | First different turn and digests | What differs there |
|---|---|---|---|---|
| small-2 | 481 4a281d778dadfb82 | 481 eecf14c5aaaafef5 | 296 (0f98b66c92877f80 → ae9582ebaf95687a) | Blue's army #467 retreats from (2,2) before Gold on turn 296: the retreat fix drops (2,2) from its zone, and the lost-march stop parts here too (review-health.md: both part on 296) |
| small-3 | 379 9340e4d49adfef20 | 379 9340e4d49adfef20 | 186 (7a6bacd1edc8dc62 → 08d45baf34dd3508) | a retreat at (−8,0) on turn 185; the final digest comes back to main's |
| small-6 | 450 f641d33032c2e25f | 450 f641d33032c2e25f | 280 (2a2f90d1ecb50aee → 51bc099a52f2b352) | a retreat at (−8,9) on turn 279; the final digest comes back to main's |
| small-9 | 449 0726b4cbb4446f5c | 449 16a39a2acf7ebea9 | 290 (efa703c059d4950e → ee6614187df62383) | Gold's army retreats from (4,5) on turn 289 (the march stop's own part, on 319 in review-health.md, is behind it) |
| medium-8 | 530 7354b001c0598bdb | 530 7354b001c0598bdb | same throughout | |
| medium-9 | 544 161d5b6427005d0e | 544 161d5b6427005d0e | same throughout | |
| large-8 | 609 dfa64d2c5ab1086d | 609 dfa64d2c5ab1086d | 314 (ce1beef2d81882b1 → 4e363ea3a97a615a) | army #1619's retreat from (15,−6) on turn 313; the final digest comes back to main's |

The turns are those review-health.md measured (retreat: small 2, 3, 6, 9 and large 8; the march stop
on small 2 and 9). Health is unchanged and the armies do slightly better.
