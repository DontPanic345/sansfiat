# #549 build-2: one store, readings

Run from `engine/` after `cargo build --release` and `./build-web.sh`, on the build-2 branch.

## Digests (AC1, D2)

`bash ../relay/specs/549/digests.sh > /tmp/digests-branch.txt; diff ../relay/specs/549/digests-main.txt /tmp/digests-branch.txt`
prints nothing: all 21 lines equal main's byte for byte.

## The two settlements' JSON (D2, the flat form)

`sansfiat inspect --seed 6 --size small --turn 400 '#466'` and `'#481'`, piped to `sha256sum`:

- `#466` `009f21c560e2c29b04e1d1a2c0b312312d2feeabc4fca88fd444cb7bebb56832`, main's
- `#481` `c07a26ba5f31c88ed76e7f5aa0bdbf3882dfcf3d4ff1f520fb294c9a4713d2e1`, main's

Both equal main's hashes exactly.

## The page on small 6 (D2)

`node www/play/live.mjs start '?size=small&seed=6&run=1'`, `lead watch`, `end 150` (turn 250 to 400),
`select '#466'`, `stop`. The panel reads:

- `panel: Red's settlement at (5, 4) — Founded turn 266: 0 clans, 0 people live here`
- `Store 26.8 of 30`
- `Levy 2.98 this turn`

The same as main's panel (`bench.md`).

`live.mjs inspect '#466'` gives the `state` the CLI gives: the two are equal value for value
(keys `civ, founded, id, lost, lots, market, store, tile`). The raw bytes differ only where the page
writes a whole float without its decimal point (`5` for `5.0`), which is how JavaScript writes numbers.

`node www/play/settle.mjs` and `node www/play/army.mjs` both exit 0.

## The greps (AC4)

- `grep -rnE "fn (store_market|store_lots|store_name|settlement_lots)\b" engine`: nothing.
- `grep -rn "match settlement" engine/core/src/civs.rs`: nothing.
- `grep -rnE "capital == (tile|t|store)\b" engine/core/src engine/web/src engine/cli/src`: nine lines, none of them a store choice:

```
core/src/claim.rs:69        o.capital == t           (is a tile another civ's capital: its claim)
core/src/claim.rs:134       o.capital == t           (the same, for a rival's land)
core/src/claim.rs:174       w.civs[&owner].capital == tile   (whether a claim's owner holds its capital)
core/src/judge_towns.rs:141 c.capital == tile        (which civ has its capital on a tile)
core/src/outlook.rs:239     w.civs[&rival].capital == tile   (an army's target is a rival capital)
core/src/settle.rs:138      w.civs.get(&civ)?.capital == tile  (the lookup itself, `locate`)
core/src/stage_test.rs:155  c.capital == tile        (a stage's civ on a tile)
core/src/units/camp.rs:488  c.capital == t           (a camp's tiles hold no capital)
core/src/units/ai.rs:608    c.capital == t           (a tile no civ capitals)
```

So the literal AC4 grep is not met: it matches the claim, army and fight checks above, which ask
whether a tile is a capital and do not choose a store. Every store choice goes through `settle::seat`,
`settle::store` or `settle::store_mut`.

## Call sites

Lines matching the brief's pattern (`settle::(store|store_mut|store_market|store_name)\(|store_lots\(`,
`git grep` over `engine`): 36 at `0103723`, 32 now. The calls that remain are `settle::store` and `store_mut`;
`store_name` became `seat(..).map_or_else(String::new, |s| s.name(w))` and `store_lots` became `store(..).map(|s| s.lots)`,
which the pattern does not match.

## Save

`SAVE_VERSION` 37 to 38, once, in `core/src/world.rs`. Pins: `cli/tests/save.rs` `VERSION = 38`,
`core/tests/save.rs` (`"version":38`, two refusal strings reading 38), `www/check.mjs:489` (`save.version, 38`).
The four digests in `cli/tests/save.rs` and the state digest are unchanged.

## Tests

`cargo test -p engine --test stores --test settle --test lots --test save --test exchange --test markets --test civs`
passes; `cargo test -p sansfiat --test save` passes. `cargo clippy --workspace --all-targets -- -D warnings` exits 0.
