# #555 build-1 (ford): the pure half

Read `relay/specs/555/spec.md` first, especially "The modules" table and "Decided here". This is a move, not a rewrite.
No line of code changes except imports and `export` keywords. Build-2 moves the side effects after you.

## What you do

Main's `relay/relay.mjs` splits at line 839 (`// ---- Side effects ----`). You move the pure half (lines 29–838) out
of it into new files in `relay/`:

- `config.mjs`: lines 29–65, the paths and constants. `HERE` stays `path.dirname(fileURLToPath(import.meta.url))`,
  which is still `relay/` because the file stays in `relay/`.
- `pacing.mjs`: 69–107, 588–597 (`dollars`, `cents`, `usagePoints`) and 667–669 (`usageLine`).
- `pieces.mjs`: 108–393, 598–622, 713–828.
- `ideas.mjs`: 623–700.
- `prompt.mjs`: 394–551.
- `session.mjs`: 552–587 (`cli`, `cliVersion`, `initProblem`, `sessionStats`, `hitLimit`). Build-2 adds the runner.
- `github.mjs`: 701–712 (`withTable`) and 829–838 (`GITHUB_TOKEN`, `redact`). Build-2 adds the rest.

Move each block with its comments above it, in its order. A name that isn't exported now and that another module
reads gets `export`. Each module imports what it reads, from `node:*`, `./usage.mjs`, `./usage-hook.mjs` or a module
above it in the spec's table. None imports `relay.mjs`. `relay.mjs` imports back every name its remaining code reads.

A good way to do it is a short Node script that cuts main's line ranges into the files, then a pass for the imports.
Don't retype the code. Delete the script when you're done, or keep it under `relay/specs/555/`.

`relay.test.mjs` changes only its import lines: each name it reads comes from the module that now holds it. Names
still in `relay.mjs` (`mergePr`, `barredTools`) stay imported from `./relay.mjs` until build-2.

## Done

- `node --test relay/*.test.mjs` passes every test (55 in `relay.test.mjs` on main).
- `git diff main -- relay/relay.test.mjs` changes only import lines.
- `node relay/specs/555/moved.mjs main > relay/specs/555/moved-build-1.txt` exits 0, and the file is committed.
- `node relay/relay.mjs` with no command prints the usage line and exits 2.
- `relay.mjs` holds only main's lines 1–28, 839–2027 and its imports.

You decide nothing here. If a block can't move without a cycle, put the shared piece in the lowest module both can
import and say so in your summary.
