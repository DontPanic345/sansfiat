# #559 Tests that prove behaviour

What do `cargo test` and CI cost, in minutes, when properties stand in for groups of examples and every mutant
`main` catches outside `core/src/data/` is still caught? The control is main at `517050fc568b6cb6154479eb88afd60f7f29fb04`.

`checks.md` holds the owner's lines, each with its check. `campaign.md` is the mutation run. `salt.md` and `spec-review.md` are
what has been run.

## Shape: Clay and Kiln

The properties are the clay: independent generators and accounting, which nothing here has a pattern for. The kilns
measure main, cull by what it shows, measure the branch, and time both.

| Build | Delivers | Evidence |
|---|---|---|
| 1 | The salt repair, exact gifts, `win.mjs`, then five properties | `salt.md`, `properties.md` |
| 2 | The worker made fit for long runs; the wide properties and the judge on the repair | `worker.md` |
| 3–13 | Main's 32 waves | `mutants/main/`, `matrix-main.md` |
| 14 | The cull, and the frozen suite | `culled.md`, `branch-target.md` |
| 15–25 | The branch's 32 waves | `mutants/branch/`, `matrix-branch.md` |
| 26 | No lost catch; what the properties add | `floor.md` |
| 27 | The minutes | `timing-branch.md`, `answer.md` |

A pass is about 40 hours of waiting at 16 jobs, so the campaign takes days whatever the step count. A session may last five
hours, so each wave step holds three waves.

## Settled

- **Salt.** Main leaves a store a hair below zero on all seven retro maps. One bound on the used share of salt mends it
  at the source. It moves the pick on six of the seven maps, so it takes save version 39.
- **Gifts.** `serde_json`'s `float_roundtrip`, in native and wasm: a legal gift otherwise reloads one bit off and the save
  replays to another game. The owner put this and the `win.mjs` refresh in this piece.
- **The control is today's main.** It was pinned at 9632c05; main has since changed 29 engine source files and nine test files. Nothing
  but a 15-mutant pilot was measured there, so the pin moved before the campaign. No digest moved between the two.
- **How the mutants run.** The piece says once per test file. One run of every test on each mutant, without fail-fast, gives
  the same table for a sixtieth of the rebuilds.
- **Every mutant, both sides.** The owner asked for the full run. A sample would have lost the `--diff` flag, which only the
  first file to go catches.
- **The digest pins** count in the floor. They are set aside when reading what a file alone catches, since they
  catch nearly any change and explain none.

## Unsettled

- What a property can truly stand in for: build-1, written in `properties.md`.
- Which tests go: build-14, by the matrix and by reading. Whether the minutes fall: build-27. Neither is presumed.

## The review

There is no play step: the piece adds nothing a player presses. The review:

1. Gives the Goal and D1 to D6 a verdict each, from `checks.md`. Its evidence says **survivor**, never "missed", which the
   crew reads as put off.
2. Presses the page: `node www/play/win.mjs` and `node www/play/game.mjs`, and a fractional gift saved and loaded.
3. Runs the wide properties once on seeds no build used, and plants one break of its own.
4. Checks both sets of receipts against the manifests, and that `floor.md`'s main-only list is empty.
5. Reads three removed tests, the CLI's among them, and names what holds each promise now.
6. Merges `main`. The floor belongs to the two frozen commits, so no wave runs again for a merge. If main's save version
   has reached 39, take the next and regenerate the pins. Tests main has added since the control stay.
7. Compares its own green CI run with `answer.md`, and puts the minutes, the floor, what the properties add and the salt
   repair in the PR.

An identity without an outcome, or one lost catch, can't merge.
