# #555 build-2 (ford): the side effects, and relay.mjs as the entry

Read `relay/specs/555/spec.md` first, especially "The modules" table and "Decided here", and build-1's summary. This
is a move, not a rewrite. No line of code changes except imports and `export` keywords.

## What you do

Build-1 moved the pure half into `config.mjs`, `pacing.mjs`, `pieces.mjs`, `ideas.mjs`, `prompt.mjs`, and the first
parts of `session.mjs` and `github.mjs`. What's left in `relay.mjs` is main's lines 839–2027 under their banners. Move
each block, comments and all, in order:

- `// ---- Side effects ----` (main 839–952) → append to `github.mjs`.
- `// ---- The board ----` → `board.mjs`. `let board` stays module-local.
- `// ---- Git ----` → `git.mjs`.
- `// ---- The session ----` (`TOKEN_FILE` … `runSession`, and `barredTools` from where it sits) → append to
  `session.mjs`. Only this module spawns `claude`, so a second vendor goes in here.
- `// ---- Piece transitions ----` (`lastSpec` … `runStep`, `mergePr` included) → `transitions.mjs`.
- `usage()` (main 1740–1746) → `pacing.mjs`. Both `runStep` and `run` read it.
- The rest of `// ---- Commands ----` (`dispatchRun` … `report`) → `commands.mjs`.
- `// ---- Events ----` up to the `process.argv` check → `events.mjs`.

`relay.mjs` keeps its head comment (lines 1–17), its imports and the `if (process.argv[1] === …)` dispatch, and
nothing else. Each module imports only from modules above it in the spec's table (config, pacing, pieces, ideas,
prompt, github, board, git, session, transitions, commands, events), so there are no cycles. If a helper is read by a
module above its own, it moves down to the lowest module both can import; say which in your summary.

Use a script that cuts the ranges; don't retype code.

Then:

- `relay.test.mjs`: only its import lines change. `mergePr` comes from `transitions.mjs` and `barredTools` from
  `session.mjs`, and nothing imports from `relay.mjs`.
- `relay/README.md`, `## Files`: the first row names the crew's modules, `relay.mjs` (the entry) and the rest. Add a
  short table or list after it, one line per module, saying what each holds, in the spec's words.
- `relay/usage-hook.mjs` line 4 says `(relay.mjs, runSession)`: make it `(session.mjs, runSession)`. The comment
  should still say what is.

## Done

- `node --test relay/*.test.mjs` passes every test.
- `git diff main -- relay/relay.test.mjs` changes only import lines.
- `node relay/specs/555/moved.mjs main > relay/specs/555/moved-build-2.txt` exits 0, and the file is committed.
- `node relay/relay.mjs` with no command prints the usage line and exits 2.
- `node -e 'import("./relay/relay.mjs")'` loads with no error.
- `grep -l "spawn\|claude" relay/*.mjs` shows `session.mjs` as the only crew module that spawns the CLI.
- `relay.mjs` is under 40 lines.
