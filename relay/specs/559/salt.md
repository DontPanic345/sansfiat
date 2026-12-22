# Salt keeping on main and the scratch repair

## The two commits to time and compare

| Name | Commit |
|---|---|
| **salt-only** | `b9f431d25f8504754f7c4ed620162330521a6f8a` |
| **repaired, old suite** | `ea47f20e5ec2684b029a89b633de619bb6fc39c2` |

Salt-only holds the bound, version 39 and the five pins below, which its CLI prints. Repaired, old suite adds the JSON reader (`float_roundtrip`), the gift's value and digest tests, native and wasm, and `win.mjs` on the repaired opening. The properties come after both.

Salt-only also changes `cli/tests/play.rs`. At the repaired pick small 2 has nine unaligned clans in reach where main has four, so `the_view_at_the_pick_lists_the_claim_and_its_new_legal_orders` printed 102 lines against its bound of 90. That output holds two views. The test now holds each view to 90, the bound its sibling `the_view_at_the_pick_is_under_80_lines` puts on one.

Measured on main at 9632c05 (save version 37), and again on 2026-12-22 on the control, main at 517050f (save version 38). The refactor between them moves no digest: the seven-map table, the repaired pins and both probes came out the same, so every number below holds for the control. The repair is therefore **version 39**, and where a section says 38 for the repair, read 39. Build-1 lands the change and records its salt-only and repaired SHAs here. The exact expression tested was:

```rust
let used = if free > 0.0 { kept / KEEPING.keeps / free } else { 0.0 }.min(1.0);
```

With 100 grain and 0.0035 salt, main leaves −7.771561172376096e−19 salt. The scratch tree leaves zero. The bound acts before applying the keeping rate to any good. Spoilage still reserves the requested salt and uses at most the free share. The checked-in check-stores.rs specifies the 12-turn led-game probe. Run it as an example in a disposable worktree. Remove the example before inventorying or timing the production sources.

| Retro map | Main pick | Repaired pick | Main minimum | Repaired minimum | Repaired step observations | Largest absolute food difference across trade, repaired |
|---|---:|---:|---:|---:|---:|---:|
| small 2 | 281 | 287 | −1.25e−17 | 0 | 300 | 1.14e−12 |
| small 3 | 179 | 205 | −1.24e−17 | 0 | 300 | 5.68e−13 |
| small 6 | 250 | 243 | −2.54e−17 | 0 | 140 | 5.68e−13 |
| small 9 | 249 | 239 | −1.38e−17 | 0 | 300 | 7.96e−13 |
| medium 8 | 280 | 277 | −1.00e−16 | 0 | 300 | 2.96e−12 |
| medium 9 | 294 | 308 | −1.35e−17 | 0 | 300 | 1.14e−12 |
| large 8 | 309 | 309 | −2.60e−17 | 0 | 180 | 1.18e−11 |

## Save fingerprints

Both CLIs use the same seed, size and turn arguments as cli/tests/save.rs. The state row passes --state; the led rows also pass --lead. The build reproduces the values from its production source. Version 37 and its pins still govern the main run.

| Small seed | Last turn | Mode | Main (v37, v38) | Repair (v39) |
|---:|---:|---|---|---|
| 1 | 290 | watching | 28c60c7dd5b42d4d | b046fd237136cc99 |
| 2 | 279 | watching | b42e7c11b5f724e3 | 76649daa80ab301e |
| 3 | 308 | watching | 4947f13b0b19bfd9 | 3f8ee92fd041ade6 |
| 2 | 300 | led | c9089f40b1b98d3f | 13b0e5ddb28cb546 |
| 2 | 300 | led, state | 595881b3f11b9f7c | 23edcc4bc26cce5c |

On the control and on the repair cargo-mutants 27.1.0 lists the same 8,275 identities outside core/src/data/** (SHA-256 5f3d99d39b7159036116c7c99d7e44b89c69a2bf105a8152cf69367f076ce269, colour codes off). Applying the bound to the entire conditional keeps the columns of both division operators; applying it inside the positive arm shifts four mutant names.

## Where replay first changes

The two native CLIs each printed turns 0 through 325 for every watched map with `digest --size SIZE --seed SEED --turns 325`. The first differing turn precedes the pick on all seven. A two-turn save from main exited 2 when replayed by the repair and named versions 37 and 38. The repair replayed its own two-turn save successfully.

| Map | First different turn | Main digest | Repair digest |
|---|---:|---|---|
| small 2 | 32 | e8abd7c7c8ea6beb | c12ea742f2f023dc |
| small 3 | 26 | c508893d95051c9c | 4601a98a12ff3c66 |
| small 6 | 27 | f15adf2a85bb67be | 8664b5faf3db1e69 |
| small 9 | 37 | 2ae9c256358fb0ce | ef707878a215f4b7 |
| medium 8 | 26 | 2f65e415e3731b46 | d0fe39e7035aadfa |
| medium 9 | 21 | 17edf141bd817912 | 5d9a506b9f4d805e |
| large 8 | 30 | e15718a130874872 | a1884bdb5f4bc235 |

## The page checks before the refresh

This is what the old scripts did on a scratch repair. `win.mjs` in the repaired commit plays the two encounters at the end of this section and passes.

In a disposable checkout of the control, the salt bound, version 38 and the five recorded CLI pins are the only changes to the rules and fingerprints. With the page's version assertion at 38, `node www/check.mjs` passes. On repaired small 2, `node www/play/game.mjs --no-cli` leads Red at turn 287, raises and moves a camp, continues at turn 302, and saves at 317. Replaying its saved file with the native `sansfiat digest --game FILE` gives the same turn 317 digest as wasm, `38316125e9c06e86`.

The unchanged required `node www/play/win.mjs` exits 1. It expects the pick at 281. The warrior still raises and the Move order to tile 155 succeeds. At +4 clan 189 has no civ. At +6 the script finds no defending army on the target, and clan 29's panel reads Red where it expects Gold. This script checks an uncontested win on the march and a defended rival home at the destination. Changing the pick turn alone cannot recover those checks. `www/play/all.mjs` includes win.mjs in the engine CI job.

On a scratch v38 build with the measured salt bound and the round-trip JSON reader, two fresh small-2 games exercise both promises. The page leads Red at turn 287, capital tile 506. Both raises and marches below went through the page controls in Chrome.

| Warriors raised | Move destination | Turn | Observed effect |
|---:|---:|---:|---|
| 1 | 291 | 289 | The new army stands at 350. Clan 134 joins Red there. The native event names the army as the cause. |
| 3 asked, 2 raised | 219 | 293 | Red and Blue camps both stand on clan 92's home at 219. The clan belongs to Blue, inspect reports freshRelease false, and the selected clan's Civ field reads Blue. |

Restart from the pick between the two orders. This gives the existing win.mjs assertions a real encounter for each promise; the owner has given the refresh to this piece.

The full unedited www/play/all.mjs on that scratch build ran 33 scripts in Chrome. Thirty-two passed, including game.mjs with its native replay. Only win.mjs failed. The old pick and capital, the win at +4, the defending camp and the clan panel no longer match. The two replacement encounters above ran separately from that suite.

## The sweep, main beside the repair (build-2)

`sansfiat sweep --judge` on the two commits, each in release, the same seven retro maps with every civ on the AI:

- **Control**, main at `517050fc568b6cb6154479eb88afd60f7f29fb04` (save version 38), in a detached worktree. Run 06:40:41 to 06:46:51 UTC; the report's own timing 328.0 s.
- **Repair**, the finished build-1, `37fbac7` (engine tree of `7e9559a`, the salt bound, version 39, and the repaired gift). Run 06:35:12 to 06:40:24 UTC; 269.1 s.

Both: pre-games by centres 7 of 7, panics 0, digest mismatches 0. Each map's army run is played twice and its two digests agree.

Each cell is main → repair. The sweep is supporting evidence, not proof (`docs/process.md`); the repair moves every map's pick, so every
score moves with it.

| Map | Seed | Pick | Top | Aligned | Lead changes | Spread +200 | Swings | People vs control | Camps kept | Starved | Lost | Digests differ |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| small | 2 | 281 → 287 | 0.305 → 0.297 | 0.648 → 0.574 | 2 → 0 | 0.246 → 0.256 | 3 → 1 | 0.95 → 0.90 | 3/3 → 3/3 | 26 → 32 | 0 → 0 | 0 → 0 |
| small | 3 | 179 → 205 | 0.181 → 0.090 | 0.270 → 0.239 | 0 → 1 | 0.181 → 0.025 | 0 → 2 | 0.94 → 0.95 | 3/3 → 2/3 | 2 → 18 | 0 → 1 | 0 → 0 |
| small | 6 | 250 → 243 | 0.183 → 0.229 | 0.447 → 0.450 | 5 → 0 | 0.083 → 0.163 | 4 → 2 | 0.99 → 0.93 | 3/3 → 3/3 | 9 → 8 | 0 → 0 | 0 → 0 |
| small | 9 | 249 → 239 | 0.150 → 0.274 | 0.302 → 0.423 | 0 → 0 | 0.075 → 0.234 | 6 → 3 | 0.95 → 1.00 | 3/3 → 2/3 | 3 → 62 | 0 → 3 | 0 → 0 |
| medium | 8 | 280 → 277 | 0.117 → 0.145 | 0.224 → 0.276 | 0 → 0 | 0.080 → 0.081 | 0 → 1 | 0.97 → 0.97 | 2/3 → 3/3 | 43 → 53 | 1 → 0 | 0 → 0 |
| medium | 9 | 294 → 308 | 0.116 → 0.198 | 0.212 → 0.427 | 1 → 0 | 0.077 → 0.109 | 0 → 3 | 1.00 → 0.94 | 3/3 → 3/3 | 1 → 1 | 0 → 0 | 0 → 0 |
| large | 8 | 309 → 309 | 0.150 → 0.082 | 0.201 → 0.175 | 0 → 1 | 0.150 → 0.047 | 0 → 4 | 0.99 → 0.98 | 3/3 → 2/3 | 24 → 48 | 0 → 1 | 0 → 0 |

The report's ending lines, control → repair, over the 21 games (seven maps, three runs each):

- **Doubt**, the led civ's place changed in 13 → 8 of 21 games; lead changes 13 → 9 (idle 14 → 13).
- **Ends**, before the limit 3 → 2 of 21; won 9 → 7 (idle 4 → 4).
- **Leading**, standing at the end 0.1087 → 0.1159 against idle 0.0659 → 0.0844; gain +0.0428 → +0.0315; ahead of its idle self in 14 → 15 of 21.
- **Reach**, place changed in 14 → 9 of 21; before the limit 3 → 1, fell 3 → 1, won 4 → 5; standing 0.0905 → 0.0986.
- **Watched at Reach's end**, standing 0.1097 → 0.1194, first in 7 of 21 both.

The repair changes the salt used on every map, so the stores and the picks move with it. The largest move in the table is
`Starved` on small 9 (3 → 62) and large 8 (24 → 48); the review should read it against the repair's rule rather than take it as
noise. Every map still has its digests agreeing and no panic.
