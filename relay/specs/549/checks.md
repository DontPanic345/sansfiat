# #549 checks

Main's readings are in `bench.md` and `digests-main.txt`, taken by the spec at `a0ce1fd`.
`digests.sh` runs from `engine/` after `cargo build --release`.

## Goal

The player meets the same game, and a turn on a large map comes faster. Underneath, the engine gets the seams M6's goods stand on, with no rule changed: a clan's days are a table of named jobs that `actors::split` divides; a settlement's store is an `Actor`, read by one lookup from a tile to its store; `move` skips the source reap when a territory has no source; `Actor::carry` reads the actor. The atlas detail moves out of `engine/CLAUDE.md`. The control is main.

- **Step:** build-1 (jobs, the turn), build-2 (the store), build-3 (carry, the atlas detail, the evidence).
- **Page:** `node www/play/game.mjs --seed 61288` on the branch (after `./build-web.sh`). It leads the first civ on small 61288, plays 30 turns with the page's buttons, reloads, Continues and saves. It prints `page: turn 261 digest 70935a9bbbdc045f`, main's line (`bench.md`), and `sansfiat digest --game` agrees. `www/play/fields.mjs`, `settle.mjs` and `army.mjs` pass, unchanged: a farmer's Fields row, a settlement's store against its cap, an army raised from the store with a pack. For the turn: `relay/specs/549/page-turn.sh` watches large 8 on the page from the pick and times `end 20` three times, on the branch and on main's build in a worktree, into `page-turn.txt` (build-3). A page turn there is about 0.2 s, mostly drawing, so the engine's saving shows as about 5% (`bench.md`, spec-review): the page shows the turn no slower, and the bench carries "faster".
- **Support:** the 21 digests of `digests.sh` equal `digests-main.txt`. The bench is under 0.45 of F (AC3). Each seam's grep is in AC4, D1 to D5. `engine/check.sh` passes.
- **Met:** the page game's last line is main's, the three page scripts pass, the digests diff empty, the bench is at most 0.45, and the page's large-8 turn is no slower than main's beyond the runs' spread. **Not met:** any digest differs, the page game ends on another turn or digest, or the bench is over 0.45.

## AC1

On the seven retro maps, a game gives the same digest as main, after the one `SAVE_VERSION` bump.

- **Step:** every build. build-2 makes the bump.
- **Page:** the page game (Goal) is the page's digest. On the retro maps the page plays what the engine plays: `game.digest()` is `stats::digest` in wasm, and `game.mjs` checks it against the CLI's.
- **Support:** `relay/specs/549/digests.sh > digests-branch.txt; diff digests-main.txt digests-branch.txt`, empty. That is the seven maps at turn 400, watched, `--lead` and `--state`. Small 2, small 6 and large 8 hold settlements then, so a settlement's store is in the JSON hashed. `SAVE_VERSION` is 38 in `world.rs`. The pins in `cli/tests/save.rs` keep their digests and say `VERSION: u32 = 38`. `git log -p main.. -- engine/core/src/world.rs` shows one bump.
- **Met:** 21 identical lines, version 38, the save tests pass. **Not met:** any line differs, or the version is still 37 or moved twice.

## AC2

A game played on the page on small 61288 reaches the same digest as main at the same turn.

- **Step:** build-3 runs it. Every build keeps it.
- **Page:** `cd engine && ./build-web.sh && node www/play/game.mjs --seed 61288 --out ../relay/specs/549/game`. The script plays the game through the page's controls. Its notes give `page: turn 261 digest …` and `cli digest: 261 …`.
- **Support:** main's run in the spec: `page: turn 261 digest 70935a9bbbdc045f`, the CLI the same, no `game:` failure line (`bench.md`).
- **Met:** `page: turn 261 digest 70935a9bbbdc045f` and the CLI line `261 70935a9bbbdc045f`, with no failure. **Not met:** another turn or digest, or the page and CLI disagree.

## AC3

Large 8 runs at no more than 0.45 of the turn before #156. Main is at 0.53, and the guard alone gives 0.47 (`relay/retro/m5/architecture/guard.diff`, `guard.txt`).

- **Step:** build-1 makes it. build-3 measures it five times.
- **Page:** none of its own. The page's turns are the engine's, and the page game (Goal) runs on the branch's build.
- **Support:** build F (`929b84a`) and the branch in release, then `sansfiat bench --size large 8 --after 50` five times each, alternating, in one session: `bench-branch.md`. The ratio is the branch's median over F's. On this runner the spec measured main 0.556, the guard 0.490, and guard plus sowers index 0.412 (`bench.md`), so main's 0.53 in this line is the M5 retro's runner.
- **Met:** the median ratio is at most 0.45. **Not met:** over 0.45.

## AC4

A new job is a row in the jobs table, not a wider tuple, and the 29 capital-or-settlement branches are gone.

- **Step:** build-1 (jobs), build-2 (the branches).
- **Page:** `www/play/fields.mjs` and `www/play/settle.mjs` pass: the field job's days are read by name and still sow, and a settlement's store, read through the lookup, shows against its cap.
- **Support:** `grep -rn "type Jobs\b\|parts.pop()" engine/core/src` finds nothing. `jobs::jobs` returns `Jobs` with a row per `Job`, and its callers read `get(Job::…)`. A test in `jobs.rs` builds a territory with a field tile and a source and reads each row by name, with the shares summing to 1. `grep -rnE "store_market|store_lots|store_name" engine` finds no function by those names. `grep -rnE "capital == (tile|t|store)\b" engine/core/src engine/web/src engine/cli/src` finds the lookup alone (main also has `muster.rs:90` and `web/src/lib.rs:233`, which choose a store's wording by capital, and `cli/src/view_goods.rs:67`, which finds a settlement's lots by hand: each reads the lookup instead). `civs::levy` has no `match settlement` over stores, and the upkeep has one function over a store. The count before: 35 calls of `settle::store`, `store_mut`, `store_market`, `store_name` and `exchange::store_lots` in 10 files, plus the levy's three matches and the two upkeep loops.
- **Met:** the greps find only the lookup, and the test passes. **Not met:** a tuple or `pop` order survives, or a caller still chooses capital or settlement for a store.

## D1

Jobs are a table of named jobs (gather, fields, dig), each a share, its tiles and its product. A new job is a row, not a wider tuple. H's `jobs.rs` (PR #418) is the start. The `SALT` branch goes into the table's data.

- **Step:** build-1.
- **Page:** `www/play/fields.mjs` passes: the clan's Fields row over a tile with ground, and the civ's Living row with farming above 0, both read from the field job's row.
- **Support:** `engine/core/src/jobs.rs` exists, with `Job { Gather, Fields, Dig }` and `Row { job, share, tiles, work }`. `grep -rn "SALT" engine/core/src/jobs.rs engine/core/src/fields.rs` finds nothing. `GOOD` has a `dig` column (salt 0.75, obsidian 0.25), and `SOURCE.a_day` and `salt_a_day` are gone. The digests are main's: salt and obsidian are dug on the retro maps, so a wrong rate moves them.
- **Met:** all of the above. **Not met:** the rate is still chosen by a branch, or the jobs are a tuple.

## D2

A settlement holds an `Actor` with no people, as the civ's store does. The levy, the line, the pay and the clearing read a store through one lookup from a tile. The 29 capital-or-settlement branches go. `SAVE_VERSION` bumps once.

- **Step:** build-2.
- **Page:** on small 6, the retro map, watched on the page to turn 400 (`live.mjs start '?size=small&seed=6&run=1'`, `lead watch`, `end 150`): `select '#466'` shows "Red's settlement at (5, 4)" with `Store 26.8 of 30` and `Levy 2.98 this turn`, main's panel (`bench.md`), and `inspect '#466'` gives the `state` the CLI gives. `www/play/settle.mjs` passes: the settlement is founded, its panel gives the store against its cap. `www/play/army.mjs` passes: Raise… draws warriors and a pack from the store. `game.inspect('#<settlement id>')` gives the settlement's `state` (its store and lots) as main does: settle.mjs's settlement on the page, and in the CLI `sansfiat inspect --seed 6 --size small --turn 400 '#466'` and `'#481'` (small 6's two settlements then) print the same JSON on the branch as on main, `state` with its store and lots.
- **Support:** `Settlement` has `actor: Actor` (people 0) and `Deref` to it. `settle::store(w, civ, tile) -> Option<&Actor>` and its `_mut` are the one lookup. `civs::levy`, `line.rs`, `exchange.rs` (the pay) and `markets.rs`' capital row read through it. The AC4 greps. `SAVE_VERSION` is 38. The digests on small 2, small 6 and large 8, which hold settlements, equal main's.
- **Met:** all of the above, the panel lines main's. **Not met:** a reader still picks `civs[..].store` or `settlements[..].store` by tile, the panel's store or levy differs, or a digest moves.

## D3

The `move` guard from `guard.diff`, then a cheaper valuation in `clans::worth` if the turn is still over 0.45.

- **Step:** build-1.
- **Page:** none of its own. The page game (Goal) is played on the guarded build and ends on main's digest.
- **Support:** `worth` skips its source valuation when no tile of the territory has a source. The guard alone measured 0.490 on this runner, so the cheaper valuation is needed: the sowers index under `fields::room` (spec decision 3), 0.412 with both. build-1 benches main, F and the branch twice each into `bench-build-1.md`. build-3 benches five times each (AC3).
- **Met:** the guard and the index are in, the digests hold, the bench is at most 0.45. **Not met:** either is missing, or the bench is over 0.45.

## D4

`Actor::carry` reads the actor, so a pack animal can change what one actor carries.

- **Step:** build-3.
- **Page:** `www/play/army.mjs` passes: an army raised with a pack, marched, its line drawn.
- **Support:** `Actor::carry(&self, by: Carrier) -> Carry` is a method. `grep -rn "Actor::carry(" engine` finds no call without a receiver. A caller with no actor uses `Carrier::base`, at the three places spec §4 names. The digests are main's.
- **Met:** all of the above. **Not met:** `carry` is still an associated function, or a caller with an actor at hand reads the base.

## D5

`engine/CLAUDE.md` keeps the map. The atlas cell sizes go beside the atlas.

- **Step:** build-3.
- **Page:** `node www/assets/draw-atlas.mjs --check` passes, unchanged.
- **Support:** `engine/AGENTS.md` (which `engine/CLAUDE.md` includes) has no cell size or anchor (`grep -n "anchor\|×" engine/AGENTS.md` finds none in the `www/` row), and is at least 600 bytes shorter than 8,179. `engine/www/assets/README.md` holds each cell's size and anchor and `cut.mjs`' ops and keys, word for word as they were. The `www/` row points to it.
- **Met:** all of the above. **Not met:** the sizes are still in the map, or are lost.
