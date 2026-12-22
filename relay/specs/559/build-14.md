# Build 14 — Cull against main's whole matrix

You decide which tests go. Read `properties.md` (what each property covers), `matrix-main.md` and the main records. The
cull covers `engine/core/tests`, `engine/cli/tests` and `relay/relay.test.mjs`. The stage, its runners (`stage*.rs`) and the digest
pins in `cli/tests/save.rs` stay.

1. **`cli/tests/inspect.rs` goes first.** It repeats the core tests, but it alone catches a deleted `--diff` arm in
   `cli/src/inspect.rs`. Put a fast check of the CLI's own promises (its flags, sources and errors) in another file of
   `cli/tests/`: `inspect --seed 2 --size small --turn 1 '#1' --diff 3` answers in 0.02 s. Compare the diff with its two readings.
   Show it fails with the arm deleted.
2. **Then the rest, slowest first.** Three reasons to go: the file catches nothing the others don't, the test pins how the
   code does it, or it repeats a number from `data/`. Work the lost set out again after each drop (`mutants.py matrix main
   --drop …`), since two files that cover each other can't both go. Set `sansfiat::save` aside when you read
   uniqueness: it catches nearly anything and explains nothing.
3. **A promise the mutants can't reach stays.** Name the test, property or stage that still holds each removed promise. A
   property replaces an example only where its generator reaches the case and its check would fail. If you can't name
   one, keep the test and say why. A relation that still holds when the data is retuned is a promise; the literal isn't.
4. **`relay.test.mjs`** has no mutants: judge it by reading, against what the crew promises.

Edit `units.rs` and `relay.test.mjs` by taking away only. A new check goes in the smaller file it belongs to, or
`core/tests/unit_orders.rs`. No cull is an answer.

Write `culled.md`: a row a test removed (its promise, what holds it now), the kept cases in doubt, and lines and tests
before and after. Run `node --test relay/*.test.mjs` and `engine/check.sh` once. Then freeze the suite: write its SHA, its mutant
inventory's hash and its test list in `branch-target.md`. The branch waves measure that commit.

Your lines of `checks.md`:

> The tests left prove what a rule promises, and property tests stand in for groups of example tests. A test that pins how the code does it, or a tuned number from `data/`, goes.

> A test T moved to the stage is the stage's, not culled here.

> `cli/tests/inspect.rs` goes first: it repeats the core tests.

> No cull is an answer: the properties may be what the piece gains.
