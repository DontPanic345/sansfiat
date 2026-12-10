# #559 Tests that prove behaviour

How many runner minutes do cargo test and CI take when a property stands in for a group of examples? The condition is that the branch still catches **every mutant caught on main outside core/src/data/**. Main remains `9632c05784c50f91ef2d8dd47c36d153c2302edd`. A separate salt-only revision isolates the cost of changed game trajectories from the cost of the edited tests.

## Clay and Kiln

The clay shapes the independent generators and accounting for five properties. It also lands the owner's salt correction, which the strict store property needs. The kilns build the full sharded measurement, use its witnesses to cull, and measure the result. Each kiln keeps the properties' shape and records the smallest effective correction when one fails.

| Build | Deliverable | Evidence under relay/specs/559/ |
|---|---|---|
| 1 | Repair salt at its source, then shape the five properties | salt.md, properties.md, separate salt-only SHA |
| 2 | Implement and exercise the sharded runner, collector and retry | worker.md, full manifests, validated smoke receipt |
| 3–34 | Measure all main mutants and the failing tests in each binary | mutants/main/, matrix-main.md and the main survivor list |
| 35 | Cull, beginning with CLI inspect, and freeze the candidate suite | culled.md, branch-target.md |
| 36–67 | Measure all branch mutants and all witnesses on the frozen revision | mutants/branch/, matrix-branch.md, floor differences |
| 68 | Close any floor gaps and distinguish new property catches | floor.md and targeted receipts |
| 69 | Time the verified suites | timing-branch.md, per-test data and answer.md |
| Review | Verify the measurements and give the answer on the PR | final-head CI links and job times |

## What the runs settle

- **Salt.** The owner authorizes the rule repair in this piece. All seven retro maps have a negative store on main. Cap the proportion of free salt used to keep food in actors::spoil_keeping. The measured fix preserves the reserve, eliminates the counterexample and retains the ordered list of mutation identities. The old and new save protocols and digest pins belong to their respective revisions. Keep the strict property, bump SAVE_VERSION and update the page's save-version check. The page's play scripts remain outside the cull. salt.md and spec-review.md give the scratch proof.
- **Properties.** Draw seeds, sizes and plausible legal and illegal order sequences. Prove no panic, replay of a serialized save to the same digest, food and people changing only through named sources and sinks, finite non-negative store components, and refusal of actions that would break the rules. Check accepted effects independently and rejected actions against the complete pre-action state. No new crate. The default properties take under 30 seconds wall after compilation; the wide, one-off report runs all seven retro maps. Build-1 settles the oracles, reach and examples each can replace. A planted break must fail each property.
- **Mutation method.** Design says cargo-mutants runs once per test file. Running every active nextest test with fail-fast disabled on each mutant gives the file-by-mutant matrix with one rebuild per mutant. Use cargo-mutants 27.1.0 and nextest 0.9.152. Include the fixed digest pins in the floor and also tabulate unique behavioral witnesses with only sansfiat::save set aside. digest_game derives its expected result at runtime. Keep actual failures from unit binaries, stage tests and the CLI. Classify main misses, timeouts and unviables separately. Preserve each identity and outcome. A count, a surviving test name or the original pilot cannot certify the floor.
- **Capacity.** The owner requests the complete sharded run in this piece. campaign.md defines all 512 shards on each revision, 32 concurrent-worker waves per pass, the submission and retry contract, and the worker installation. Build-1 can proceed before worker installation. Build-2 supplies and tests the machinery; live worker access gates the first wave. Every wave has a numbered brief and a completeness gate. The pilot supplies up to 15 control observations after build-2 verifies their suite and provenance. The last wave on each side reconciles to the full inventory.
- **Cull.** Begin with the duplicated CLI inspect test. A real --diff deletion escaped every core test. Keep that parser promise at the CLI boundary. Keep stage-owned tests and the save pins. For cumulative drops read what each file uniquely catches and which documented promises the mutant model cannot reach. An assertion derived from a configured rate can prove a transfer relationship. Remove a tuned literal, or an implementation check, while preserving the relationship it stands for. Judge JS tests against Relay's contracts. No cull is an answer.
- **Cost.** Time paired cargo test build and run and nextest wall time on the same idle runner. Save every test's duration and skip status. Report main, the salt-only engine with the old suite and the final branch. Compare the final PR's engine job, cargo build/run within check.sh and parallel Relay job with main CI run 47802729330. Keep machine mutation hours separate from ordinary CI. Build-69 owns the timings; no speedup is presumed.

## Review

Read salt.md, properties.md, culled.md, both complete matrices, floor.md, timing-branch.md and answer.md. Check the unmodified main SHA, the salt-only diff, save break, seven-map judge scores and same-version native/wasm replay. On the finished branch run the wide properties once over all seven retro maps. Check accepted and refused orders, nontrivial food and people transfers and replay after a real log prefix.

Reconcile all shards against both ordered manifests. Verify every main catch has a final branch killer, every missed identity is listed and timeouts and unviables have separate evidence. Recompute cumulative drops with the digest pins set aside. Read three removed tests (all when fewer), including the CLI replacement. Replay the missing --diff arm on the final CLI and one claimed property gain on a main survivor if present. Inspect any later correction and revalidate doubtful witnesses.

Compare main and final PR CI on the same jobs. Report measured build, run and CI minutes, tests and lines added and removed, the floor, new property witnesses and the salt effect in the PR. State runner and cache differences. Incomplete identity evidence or a surviving main catch cannot pass review. No play session or new player control.

The open ideas on raises, far clans and army hunger change other rules. This piece takes none.
