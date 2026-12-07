# Evidence from spec-review

Control: `9632c05784c50f91ef2d8dd47c36d153c2302edd`. The review changed only this spec folder.

## Which tests catch a missing CLI flag?

The manifest from cargo-mutants 27.1.0 has 8,276 distinct identities outside `core/src/data/**` (SHA-256 of the newline-terminated list: `7afc6706f1d5524d840405de295855c4b58c94b4aa34d9d7e6b000469d8b110c`). Round-robin shard 0/83 contains 100, including 15 CLI mutants, none in `cli/src/inspect.rs`. All 14 previous observations belong to that shard.

On the control, delete the `"--diff"` match arm in `cli/src/inspect.rs:57`. Run the whole workspace with nextest 0.9.152 and fail-fast disabled. **532 passed, one failed, seven skipped.** Only `sansfiat::inspect a_unit_by_id_at_a_turn_and_its_changes_since` failed. Every core inspect test passed. This mutant is row 7103 of the full list, selectable as shard 7102/8276. The outcome and witness are in `mutants/main.jsonl`. The pilot now has 11 caught and four missed. The extra row is deliberately outside the 100-member shard.

A cheap boundary check is already available. On the unmutated CLI, `inspect --seed 2 --size small --turn 1 '#1' --diff 3` returned a clan diff from 1 to 3 with 21 changed paths in 0.02 s. The mutated binary rejected the same command with “unknown flag --diff”. Assert the interval and compare changed values against the two readings; the path count and timing are observations.

Two details matter to future runs:

- A bare workspace-wide `-F 'cli/src/inspect.rs:57:13:'` selected 56 mutants here. Even a regex matching no name listed 55 struct-field deletions. Limiting both file and regex selected just the intended mutant. Selecting the singleton by shard also listed exactly that identity. The revised runner uses shards and checks their manifest.
- Only `cli/tests/save.rs` holds fixed digests. `digest_game.rs` calculates the expected value from the same engine and tests the CLI output. Re-reading the logs reproduced all 15 outcomes and killer lists. All 483 distinct recorded failing test names matched the control's nextest inventory. A name match alone cannot tell whether that test still asserts the same thing after a cull.

The median build plus test duration of the original 14 is 184.95 seconds. Applied to 8,276 candidates this is roughly **425 runner-hours** for the full control matrix, before any branch reruns. This is an extrapolation; mutant runtimes vary. Seven 90-minute sessions cannot deliver that matrix. The prior spec also records why it could not push a parallel workflow. Batching complete measurements is viable given runner capacity. Any lower-cost sample changes what the floor proves.

## Does main keep stores non-negative?

`check-stores.rs` runs the first three turns and samples every led turn until the end, leading the first civ with a 12-turn limit. On a clone it observes all 20 steps in order. It counts a clan's basket from harvest through trade and its store otherwise, plus capital and settlement stores, packs and stall food. Food uses `market::total`; the minimum includes all goods. The canonical world advances through logged actions. Reproduce in a disposable control worktree by copying the probe into `engine/core/examples/check-stores.rs` and running `cargo run --locked -p engine --example check-stores` from `engine/`.

| Retro map | Pick | Step observations | Lowest stored amount | Largest absolute food difference across trade |
|---|---:|---:|---:|---:|
| small 2 | 281 | 300 | −1.25e−17 | 1.82e−12 |
| small 3 | 179 | 120 | −1.24e−17 | 4.55e−13 |
| small 6 | 250 | 140 | −2.54e−17 | 7.96e−13 |
| small 9 | 249 | 160 | −1.38e−17 | 4.55e−13 |
| medium 8 | 280 | 300 | −1.00e−16 | 3.64e−12 |
| medium 9 | 294 | 300 | −1.35e−17 | 1.36e−12 |
| large 8 | 309 | 300 | −2.60e−17 | 8.19e−12 |

A single call reproduces the defect. Put 100 grain and 0.0035 salt in an otherwise empty basket and call `actors::spoil`. Salt becomes `-7.771561172376096e-19`. In `spoil_keeping`, the proportion of available salt used to keep food can round above one. On a disposable worktree, bounding that fraction by one made the reproduction return zero. The minimum across the same seven probes also became zero. The first civ pick changed on six maps (small 2 went from turn 281 to 287). The small seed 1 turn 290 digest pin failed, giving `b046fd237136cc99` in place of `28c60c7dd5b42d4d`. This experiment is not a proposed change to the test control. It shows why a production repair has to precede the comparison or be explicitly authorized and measured separately.

## Timings to compare

Actions run 47802729330 is the push of the exact control SHA. The engine job lasted 11 m 59 s; the check.sh step lasted 11 m 43 s. The parallel Relay job lasted 20 s. The cargo test build and run entries from the earlier spec are in timing-main.md. Keep runner wall time distinct from the sum of per-test durations.
