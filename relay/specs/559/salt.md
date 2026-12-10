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
