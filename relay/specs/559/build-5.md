# #559 build-5: the cull by reading (kiln)

You read every test in `engine/core/tests/`, `engine/cli/tests/` and `relay/relay.test.mjs`, and
remove the ones that don't prove what a rule promises. Keep the clay's shape:
`core/tests/properties.rs` is build-1's and stays as it is. Where a property doesn't hold a
promise you thought it did, keep the example test. Don't grow the property; record that in
`culled.md`.

## The rule (decided by the piece)

A test goes when it:

1. **pins how the code does it**: a private shape, an internal order, an intermediate value, a
   struct's field set, an exact list a refactor would reorder, with no promise from
   `docs/design/` behind it;
2. **pins a tuned number from `core/src/data/`**: an assert that a constant is what it is, or an
   expected value computed from one, where the promise is a relation (more than, at least, a
   share) that a retune keeps. Rewrite such an assert to the relation when the test also holds
   a promise; remove it when the number is all it holds;
3. **repeats another test**: the same promise on the same kind of world;
4. **is one example of a property** in `properties.md`'s stand-in list, and checks nothing the
   property doesn't (that list's last column).

A test stays when it proves a promise the design makes, a player meets, or `engine/AGENTS.md`'s
Invariants name, and no other kept test or property holds it. Some cases are easy to mistake:

- The save pins in `cli/tests/save.rs` stay (spec decision 4).
- `core/stage/` and the tests that play it stay (spec decision 6).
- A test that plays the retro maps for a promise only a real map shows stays. But read
  `timing-main.md`'s slowest list: a slow test whose promise a fast one holds goes.

## Do

1. **`cli/tests/inspect.rs` first** (Decided: it repeats the core tests). Check that
   `core/tests/inspect.rs` holds what it does. Move into core any promise only the CLI file
   holds, then remove it.
2. Then each file in `core/tests/` and `cli/tests/`, slowest first (`timing-main.md`). Then
   `relay/relay.test.mjs`, by the same rule: a test that pins a prompt's wording or a constant
   goes, and one that proves what Relay does stays (spec decision 7).
3. Drop helpers in `core/tests/common/` that nothing uses any more.
4. Write `relay/specs/559/culled.md`, a row per test removed or cut down: file, test, which of
   rules 1–4, and what holds its promise now (a kept test, a property, a stage test, or "none:
   no promise"). Add a short section listing the files you read and kept whole.

You don't run mutants: build-6 checks the floor on everything you removed. A test whose fate
you can't decide stays, with a line in `culled.md` saying why.

## Done

- `culled.md` lists every removal. `cargo test` and `node --test relay/*.test.mjs` pass.
- `engine/check.sh` passes once, before you finish.
- Your summary gives the tests and lines removed (`git diff --stat` on the test folders) and
  `cargo nextest run --workspace` wall on the branch. Run it once, after a build, and give
  main's 117 s beside it (`timing-main.md`).
