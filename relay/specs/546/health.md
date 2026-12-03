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
