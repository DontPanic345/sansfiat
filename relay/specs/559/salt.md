# Salt keeping on main and the scratch repair

Main is 9632c05784c50f91ef2d8dd47c36d153c2302edd. The experimental tree bounds the used share in actors::spoil_keeping and sets SAVE_VERSION to 38. The build lands the production change and records its own salt-only SHA here. The exact expression tested was:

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

| Small seed | Last turn | Mode | Main v37 | Repair v38 |
|---:|---:|---|---|---|
| 1 | 290 | watching | 28c60c7dd5b42d4d | b046fd237136cc99 |
| 2 | 279 | watching | b42e7c11b5f724e3 | 76649daa80ab301e |
| 3 | 308 | watching | 4947f13b0b19bfd9 | 3f8ee92fd041ade6 |
| 2 | 300 | led | c9089f40b1b98d3f | 13b0e5ddb28cb546 |
| 2 | 300 | led, state | 595881b3f11b9f7c | 23edcc4bc26cce5c |

On both sources cargo-mutants 27.1.0 lists 8,276 identities outside core/src/data/**. Their ordered newline-terminated text has SHA-256 7afc6706f1d5524d840405de295855c4b58c94b4aa34d9d7e6b000469d8b110c. Applying the bound to the entire conditional preserves the columns of both division operators; applying it inside the positive arm shifts four mutant names. Build-2 verifies the actual target inventory against mutants/manifest-main.txt.gz.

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

## The existing page checks on the repair

In a disposable checkout of the control, the salt bound, version 38 and the five recorded CLI pins are the only changes to the rules and fingerprints. With the page's version assertion at 38, `node www/check.mjs` passes. On repaired small 2, `node www/play/game.mjs --no-cli` leads Red at turn 287, raises and moves a camp, continues at turn 302, and saves at 317. Replaying its saved file with the native `sansfiat digest --game FILE` gives the same turn 317 digest as wasm, `38316125e9c06e86`.

The unchanged required `node www/play/win.mjs` exits 1. It expects the pick at 281. The warrior still raises and the Move order to tile 155 succeeds. At +4 clan 189 has no civ. At +6 the script finds no defending army on the target, and clan 29's panel reads Red where it expects Gold. This script checks an uncontested win on the march and a defended rival home at the destination. Changing the pick turn alone cannot recover those checks. `www/play/all.mjs` includes win.mjs in the engine CI job.

On a scratch v38 build with the measured salt bound and the round-trip JSON reader, two fresh small-2 games exercise both promises. The page leads Red at turn 287, capital tile 506. Both raises and marches below went through the page controls in Chrome.

| Warriors raised | Move destination | Turn | Observed effect |
|---:|---:|---:|---|
| 1 | 291 | 289 | The new army stands at 350. Clan 134 joins Red there. The native event names the army as the cause. |
| 3 | 219 | 293 | Red and Blue camps both stand on clan 92's home at 219. The clan belongs to Blue, inspect reports freshRelease false, and the selected clan's Civ field reads Blue. |

Restart from the pick between the two orders. This gives the existing win.mjs assertions a real encounter for each promise if the owner assigns the fixture refresh to this piece or to P.

The full unedited www/play/all.mjs on that scratch build ran 33 scripts in Chrome. Thirty-two passed, including game.mjs with its native replay. Only win.mjs failed. The old pick and capital, the win at +4, the defending camp and the clan panel no longer match. The two replacement encounters above ran separately from that suite.
