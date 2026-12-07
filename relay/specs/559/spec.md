# #559 Tests that prove behaviour

What do the checks cost in runner minutes when properties take the place of example tests? Measure the change in build time, test time and CI, conditional on retaining every mutant main catches outside `core/src/data/`. Control: main at `9632c05`. The changed product is the test suite. Health includes replay on the seven retro maps. There is no new game rule, score to tune or button to press.

## Two findings the build needs resolved

1. **The mutation floor is a set of identities.** Main has 8,276 candidates. The previous spec's 100-member shard covers none of `cli/src/inspect.rs`. See `spec-review.md` for the direct test of deleting its `--diff` handler. Three sessions running a fraction of one shard cannot certify the floor or list main's survivors. Use a complete batch matrix as an input to the cull. The 14 shard rows and the out-of-shard CLI witness are usable observations on this control. The owner can instead authorize a named fixed sample and accept the smaller claim. A time limit never changes the denominator.
2. **Main fails strict non-negativity.** Salt can become negative during spoilage. All seven retro maps show a negative store in the probe. The issue limits edits to tests and evidence. The salt fix belongs upstream, with its own digest implications. Keep the strict assertion and the failing seed. Agree on a common repaired main for both sides before starting the builds, or obtain an explicit change to the property or scope. Recheck the inventory, baseline timings, survivor list and witness records if the control moves.

## Clay and Kiln

One clay shapes five independently falsifiable properties. The first kiln reads the tests and their mutation witnesses together, then checks the cumulative removals. The second measures the final tree. A batch of identical mutant runs consumes machine time and needs no cold design sessions. Every kiln keeps the properties' shape. If it has to make a small test correction it records the decision and renews affected evidence.

| Deliverable | Step | Evidence under this folder |
|---|---|---|
| Generators, conservation accounting and five properties | build-1 | `properties.md` with counterexamples, seven retro map rows, default and wide times, examples each property subsumes |
| Which tests and files go, and the branch witnesses | build-2 | `culled.md`, `matrix-main.md`, `mutants/main.jsonl`, `mutants/branch.jsonl`, `floor.md` |
| Where the properties add coverage and how long the checks take | build-3 | `mutants/properties.jsonl`, `timing-branch.md`, `answer.md` |
| CI and the answer in the PR | review | CI job and check timings at the final tested revision, linked from the PR |

### Measurement and decisions

- Design says cargo-mutants runs once per file. A complete nextest run with `--no-fail-fast` on each mutant observes the same file-by-mutant outcomes while paying for the rebuild once. Keep the test identities, including failures from unit binaries and the stage. Run all workspace tests on mutations in any package. Check that unmutated tests pass first.
- Main's floor includes **all** caught mutants, including kills by the fixed digest pins. For culling, also compute unique catches with only `sansfiat::save` set aside. `digest_game.rs` tests that CLI output agrees with core at runtime. Report changes in behavioral witnesses beside the full floor and explain any catch left to a pin. List missed identities and timeouts/unviables separately. Interrupted, missing or unparsed evidence is outstanding. No numerical margin and no substitution of a new kill for a lost one.
- Run cargo-mutants 27.1.0 and nextest 0.9.152, or revalidate the inventory and report formats. From the control's engine directory the manifest is `cargo mutants --list --workspace --exclude 'core/src/data/**'`. Split it across independent clean detached worktrees with `mutants.sh LABEL i/N ENGINE`. Use a distinct output label per worker. The script checks the selected names against completed outcomes. One known target can be replayed as zero-based shard `index/manifest-length`. Use the full manifest order on the target revision. A clean baseline is required before using the script's baseline skip. Keep logs through reconciliation. Combine validated disjoint records by identity, checking against the manifest and resolving partial runs or duplicate/conflicting outcomes. On the agreed control, regenerate the plain matrix with `python3 mutants.py matrix main`.
- A test file can remain when it holds a documented promise the matrix cannot observe. Individually redundant files may cover each other. Check cumulative drops, keep T's stages and runners, and read JS against Relay's actual contracts. Retuning a data value should leave a relationship test valid. A test that derives its expected transfer from the configured rate can be proving a rule. No cull is a valid result.
- Begin with the slow `cli/tests/inspect.rs` file. Remove the duplicate world setup and domain assertions. Preserve any unique command-line promises through a fast test at the CLI boundary. A core test cannot detect a missing CLI flag.
- No new property dependency. Use seeded cases, logged actions, a reproducible failure trace and independent expected outcomes. Keep the default file under 30 seconds of runner wall time after compilation. The wider proof on the seven retro maps is a one-off report. Production fixes and save-version changes need their own piece. The page and workflows are outside this piece.

## Review

Read the answer and its evidence. Verify the baseline SHA, inventory, outcome partition and identities on both sides of the floor. Recompute cumulative coverage and examine three removals (or all if fewer), including any replacement for CLI inspect. Spot-check an affected mutant on a clean branch worktree by its exact identity, using a fresh label, and a main survivor if the properties claim it. When no tests changed for a mutant, verify a named unchanged witness including its fixtures and helpers. Run the wide properties on all seven retro maps once and check that invalid actions, accepted orders, replay and nontrivial transfers actually occur. Verify that the engine and fixed pins match the agreed control.

Read the final PR CI engine job, its cargo build and test run, and the Relay job, beside the same jobs on main. Write the measured minutes, the tests and lines added and removed, the two floor counts, new property catches and a link to the list of survivors into the PR. An unmeasured change in minutes or an incomplete floor cannot be reported as a passing result. No new play step.

The open ideas on raises, far clans and army hunger change game rules. This piece takes none.
