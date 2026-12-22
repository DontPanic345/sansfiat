# Build 2 — Harden the mutation worker, and run the wide properties

Everything is under `relay/specs/559/`. `campaign.md` holds the contract. The worker runs: spec-review pushed a
16-job wave through `measure/559` and `smoke.md` holds what it returned. `worker.sh` runs one shard, `mutants.sh`
calls cargo-mutants, `mutants.py` records and tabulates. Add what a 4-hour unattended run needs:

1. **A soft deadline and a checkpoint.** `worker.sh` stops starting mutants at 125 minutes, inside the job's 150, and
   uploads what finished. A mutant is recorded as it ends.
2. **`campaign.py run SUITE FIRST LAST`**, the one command a wave step repeats. Each call does what is next and
   returns within nine minutes, printing one line and exiting 0 when shards FIRST to LAST are reconciled, 75 when there
   is more to wait for, and anything else for a fault that needs a person. It submits a wave of at most 16 shards only when no wave of its own is
   running, finds the run by the request's commit, waits, downloads, checks, and writes the records. It submits only the
   identities still outstanding, as singletons (`of` = the manifest's length) when a shard is partly done. Its
   state is the request history and the committed records, so a fresh session carries on from either.
3. **The checks on a row.** Refuse the wrong source, tools, manifest or toolchain, a foreign or conflicting
   identity, and a caught or missed row whose nextest summary doesn't cover the baseline's whole inventory
   (`tests.txt`, `baseline.log`): a filtered run can name every failure and still leave out most of the suite. The
   same row twice counts once.
4. **The evidence.** One `mutants/SUITE/wave-NN.jsonl.gz` and one `wave-NN.receipt.json` (run links, SHAs, manifest hash,
   identities expected, done and outstanding) a wave. A mutant that breaks everything names 482 tests in 34 KB, so
   plain JSON for a pass is tens of MB: keep it gzipped, and keep raw logs in the artifacts only.

Test the collector on made-up records first: a filtered run, a missing row, a conflicting row, the wrong source. Then
import the smoke wave's rows, which are on the control with the full suite, and run one live request for a pending
shard cut short by a deadline of a few minutes, resumed to completion. Run both matrix views on what came back. Write the
commands, run links and times in `worker.md`.

The tools commit named in a request must be pushed first. Never change `worker.yml`: the session's token can't
install it. The control is main at `517050fc568b6cb6154479eb88afd60f7f29fb04`.

**Two long runs for the clay.** Run the properties wide (`PROPERTY_CASES`, `properties.md`) on all seven retro maps
and `sansfiat sweep --judge` on the control and on the finished build-1. Put the first in `properties.md` and the second
in `salt.md`, main beside the repair. A property that fails is a real break: make the smallest fix, keep the clay's shape, and record it.
