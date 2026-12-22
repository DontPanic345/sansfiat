# Evidence from spec-review

This is the record of what was run. The first sections ran on main at 9632c05, the first control. The last
section re-pins the control to main at 517050f and says what carried over.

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

A single call reproduces the defect. Put 100 grain and 0.0035 salt in an otherwise empty basket and call `actors::spoil`. Salt becomes `-7.771561172376096e-19`. In `spoil_keeping`, the proportion of available salt used to keep food can round above one. On a disposable worktree, bounding that fraction by one made the reproduction return zero. The minimum across the same seven probes also became zero. The first civ pick changed on six maps (small 2 went from turn 281 to 287). The small seed 1 turn 290 digest pin failed, giving `b046fd237136cc99` in place of `28c60c7dd5b42d4d`. The owner includes the repair in #559. The original main stays the floor control. salt.md records the independently measured salt-only revision for attribution.

## Timings to compare

Actions run 47802729330 is the push of the exact control SHA. The engine job lasted 11 m 59 s; the check.sh step lasted 11 m 43 s. The parallel Relay job lasted 20 s. The cargo test build and run entries from the earlier spec are in timing-main.md. Keep runner wall time distinct from the sum of per-test durations.

## Full-run capacity after the owner's reply

The crew's plan function creates every steps.json entry as a direct sub-issue before the first build. Even the 97 build slots available beside spec, spec-review and review could supply at most 145.5 hours at the 90-minute cap, before setup, the cull or branch verification. The main pilot alone projects 425 hours. The full floor needs separate machine jobs. [GitHub's direct-child limit](https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-sub-issues)

The scheduled partition has 512 round-robin shards per revision, the first 84 with 17 mutants and the other 428 with 16. The first five waves contain 272 rows each, the sixth 260, and the remaining 26 waves 256 each. Their sum is 8,276. The 15 pilot identities map to 15 distinct shards. The crew's checkSteps accepts all 69 builds and the review, and both sets of wave briefs cover each manifest position once. The gzip file mutants/manifest-main.txt.gz expands to the newline-terminated inventory hashed above. A disposable repair using the bound at the end of the used-share expression and SAVE_VERSION 38 gives the identical inventory.

Each wave needs 16 independent hosted jobs to achieve the estimated wall time. The job can finish on a later attempt if a queue or timeout makes it slower. Relay's session token can push ordinary files and read Actions artifacts. Its permissions in relay/token.mjs omit workflow writes and grant Actions read. The registered workflows expose no mutation worker. worker.yml passes actionlint 1.7.12. Its actual plan command accepted a 16-shard request and rejected eight malformed requests. cargo-mutants listed the expected entries for shards 0, 83, 84 and 511 of 512. A maintainer can install it once on measure/559; the later builds can then submit immutable requests without adding to CI. The template and the partition have been checked locally. A live job and end-to-end receipt are the build-2 gate.

## Full-suite receipts

The pilot recorder accepted a disposable MissedMutant record whose entire nextest summary was `1 test run: 1 passed, 0 skipped`. Main runs 533 tests and skips seven. This exercises a filtered run with a valid summary, independently of the earlier checks for missing logs and killer names. Build-2 compares the executed and skipped test IDs with its baseline inventory before certifying a row. A targeted rerun carries its own test selection. Each of the 15 pilot rows needs equivalent evidence or a full-suite rerun of that identity.

The worker template installs Rust 1.100.1 and checks that a request has a ticket. Its jq predicate accepted a 16-shard wave and a singleton and rejected a missing, empty or non-string ticket, duplicate indices and an out-of-range index. The remote has no `measure/559` branch at this review. Build-2 still needs the one-time worker installation or equivalent runner pool for its end-to-end smoke.

## Fractional actions survive the wire format

On main, check-replay.rs leads the first civ on small seed 2 and gives it a legal fractional gift at the pick. The world logs 29.609109433276842. Loading its own serialized save reads 29.60910943327684. The original digest is 7434ce9fa843944d and replay gives 1f0be79ba942f99d. The assertion exits 101. The world copies the action into its log and save, while native and wasm load through serde_json::from_str.

In a disposable main checkout, copy check-replay.rs to engine/core/examples/. From engine/ run:

```sh
cargo run --locked -p engine --example check-replay
cargo run --locked -p engine --example check-replay --features serde_json/float_roundtrip
```

The second command preserves the parsed gift and passes the digest assertion. A second probe constructs the originally accepted f64 directly. On the salt repair, with version 38 and float_roundtrip enabled in the shared workspace dependency, that gift round-trips to digest 4ff6569a84a11d8a in native Rust and through wasm Sim.act, save and load. The control uses the original reader for every mutation. Use an old-suite commit with the same production reader as the candidate for attributing test changes.

## On today's main, 2026-12-22

The control moved to main at 517050f, save version 38. `check-stores.rs` and `check-replay.rs` ran again on it and on the repair:

- The seven-map table is the same to the last digit. Main leaves a negative store on every map, the repair on none.
- The repaired CLI prints the five digests in `salt.md`. The page encounters there hold too, since they follow from the
  same trajectories.
- Main's accepted gift still replays to 1f0be79ba942f99d in place of 7434ce9fa843944d. With `float_roundtrip` it replays exactly.
- cargo-mutants lists 8,275 mutants, the same ones in the same order on both.

The worker ran for real: `smoke.md`.

Two cheaper builds were tried for the 73 s rebuild that every mutant pays. Turning incremental off
changes nothing (74 s). `opt-level = 1` rebuilds in 39 s and passes every test, but the tests take 131 s in place of 108 s: 170 s a
mutant against 182 s. That 7% isn't worth measuring a build CI doesn't run, so the profile stays.

What changed in the plan: 70 steps became 28, since the crew's cap is now five hours and a wave step only waits. The cull went
from Haiku medium to Sonnet medium: the matrix can't say which tests pin the code. The clay's long runs moved to
build-2. The owner's lines have their checks in `checks.md`, which the crew's review now needs.
