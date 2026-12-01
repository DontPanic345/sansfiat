# #555 Relay in modules

**Question:** none. `relay/relay.mjs` (2,027 lines) splits into twelve modules along the seams it already marks, and
`relay.mjs` keeps only the entry point. Nothing Relay does changes. It is the first piece of `docs/proposals/m6-relay.md`'s
section 6: the vendors (6.2) go in after it, at the session module.

**Shape: Henry Ford, one `ford` step.** Everything is settled here, by running: the spec step split the file on a copy of
the tree, and every check below passed on the result (`trial.md`). What is left is to run the same split on the branch,
tidy the README and two comments, and run the checks again. One step, because the move is one generator run: cutting it
by area would only make a second session reread the file.

## What proves it

No score moves, so there is no sweep and no play: no engine file changes (`git diff origin/main --stat -- engine` is
empty), and the judge's numbers are main's. The control is main's own `relay/relay.mjs` and `relay/relay.test.mjs`. The
proof is four things, each run by build-1 and again by the review:

1. **Moved byte for byte.** `node relay/specs/555/moved.mjs OLD relay/relay.mjs relay/{base,pace,steps,prompt,ideas,github,board,git,session,transitions,commands,events}.mjs`,
   where `OLD` is `git show origin/main:relay/relay.mjs`, exits 0 and prints `197 statements, 13 files: moved byte for
   byte`. It checks that each of the old file's 197 top-level statements is in exactly one new file unchanged (gaining or
   losing `export ` aside), that nothing else is in the new files but imports and comments, that each file declares or
   imports every old top-level name it uses (the old file's imports, such as `fs` and `appToken`, included), and that the modules import each other with no cycle. ESM only finds a
   missing import when the line runs, and most of the crew's side effects run in no test, so check 3 is what stands in
   for running them. It caught a real one in the trial (below).
2. **The tests pass, changed only in their imports.** `node --test relay/*.test.mjs` passes 60 of 60, as on main.
   `relay/relay.test.mjs` from `const resets` to its end is identical to main's: `diff <(git show
   origin/main:relay/relay.test.mjs | sed -n '/^const resets/,$p') <(sed -n '/^const resets/,$p' relay/relay.test.mjs)`
   prints nothing.
3. **Every module loads, and the entry point runs.** `node relay/relay.mjs` prints its usage line and exits 2, which
   loads all twelve modules. `run`, `status`, `event` and `report` need the App's key, which no session holds, so the
   first crew run after the merge is their run; check 1 is why that is safe.
4. **No module over 600 lines.** The largest are `steps.mjs` (459) and `transitions.mjs` (455). `relay.test.mjs` grows from
   719 to about 735 with its imports and stays one file over 600: the piece says the tests change only their imports.

## The modules

Flat in `relay/`, beside `token.mjs`, `usage.mjs` and `usage-hook.mjs`. `layout.json` names each module's statements;
`heads.json` gives each its head comment. Statements keep their old order and their comments within each module.

| Module | Lines | Holds | Imports (crew modules) |
|---|---|---|---|
| `relay.mjs` | 44 | the head comment and the entry point, `node relay/relay.mjs <run\|status\|event\|report>` | base, github, commands, events |
| `base.mjs` | 51 | paths, the owner and the bot, `SECRETS` and `redact`, `log`, `sh`, `readRepo`, `sleep` | none |
| `pace.mjs` | 71 | pacing and usage: `pace`, `ramp`, `waitingOn`, `usageReport`, `usageLine`, `usagePoints`, `dollars`, `cents`, the stops, and `usage()`, the reading | base |
| `steps.mjs` | 459 | piece fields and steps: the meta block, the piece's fields, step order and kinds, caps, twins and picks, `checkSteps`, `pieceAction`, `nextWork`, a step's body and status, `readResult`, `applyResult`, `stepsTable`, `withTable`, `atLevel` | base, pace |
| `prompt.mjs` | 193 | the session's prompt: `sessionPrompt`, `PROMPTS_FOR`, `promptPath`, `stepPrompt`, `lastSpec` | base, pace, steps, ideas, git |
| `ideas.mjs` | 110 | ideas and findings: `sortFindings`, the ideas issue's lines, `fixesBody`, `settledIdeas`, `parseProposal`, `withNumbers` | steps |
| `github.mjs` | 115 | GitHub: `request`, `github`, `graphql`, labels and assignees, loading pieces and steps, `saveMeta`, `closeStep`, `logTitle` | base, steps |
| `board.mjs` | 90 | the board: `loadBoard`, `setBoard`, `setStatus` | base, github |
| `git.mjs` | 92 | git: `git`, `push`, `checkoutPiece`, `checkoutStep`, `tidyUp` | base, steps |
| `session.mjs` | 177 | the session runner: `runSession`, `sessionSettings`, the token file and identity, `cliVersion`, `initProblem`, `sessionStats`, `hitLimit`, `barredTools` | base, steps, github, git |
| `transitions.mjs` | 455 | piece transitions: `startPiece`, `plan`, `afterStep`, `afterPick`, the PR (`findPr`, `openPr`, `markReady`, `autoMerge`, `mergePr`), findings and the retro, `blockStep`, `endWait`, `runStep` | base, pace, steps, prompt, ideas, github, board, git, session |
| `commands.mjs` | 148 | the crew's commands: `run`, `status`, `report`, `runSteps`, the deadline, `dispatchRun`, `dispatchWait`, `logIssue`, `crewCode` | base, pace, steps, github, board, git, session, transitions |
| `events.mjs` | 161 | the owner's comments: `event`, `COMMANDS`, `HELP`, `unblock`, `closePiece`, `parseCommand`, `applyModel` | base, steps, github, board, transitions, commands |

The test imports each name from the module that holds it, one import per module, in `layout.json`'s order.

## Settled here, by running

On a copy of `relay/` at `9a10612` (main's relay.mjs), in `/tmp/trial` (`trial.md`):

- `split.mjs` wrote the thirteen files and the test's imports; `moved.mjs` passed (197 statements, 13 files), the tests
  passed 60 of 60 with their bodies identical to main's, and `node relay.mjs` printed its usage and exited 2.
- **Two moves the goal's seams didn't name.** `atLevel` sat among the prompt code, but `stepBody` uses it: in
  `prompt.mjs` it made `steps → prompt → steps`, so it is in `steps.mjs`. `usage()` sat among the commands, but `runStep`
  calls it: in `commands.mjs` it would make `transitions ↔ commands`, so it is in `pace.mjs`, the goal's "pacing and
  usage".
- **Check 3 found a real missing import.** The first trial left `WHOLE_STOP` unimported in `steps.mjs`: `stopOf` uses it
  as `… ? WHOLE_STOP : SESSION_STOP`, which the first name check read as an object key. The test for a whole step's stop
  failed with a ReferenceError. Both scripts now count a name followed by `:` as a key only after `{` or `,`, and catch
  it.
- **Three names a local shadows.** `split.mjs` doesn't import a name in a statement that binds its own of the same name,
  and prints each: `applyResult`'s `status`, `setStatus`'s `status` and `sessionStats`'s `usage`. Each is a local or a
  parameter there and nothing else (read in the trial), so none needs the import.
- The session seam holds: outside `session.mjs` (and `usage.mjs`, `token.mjs`), only `relay.mjs`'s head comment,
  `SECRETS` and `runStep`'s start log line name Claude. They are the vendors piece's (`notes.md`).

## Spec-review

- `moved.mjs`'s name check read only the names the old file declared, not the ones it imported: with `fs`'s import
  deleted from `session.mjs` it still passed. It now checks the imported names too; on the split's output it passes, and
  with that import deleted it fails on `session.mjs uses fs`.
- The 600-line check is on the modules; `relay.test.mjs` is over it and stays one file (above).
- Only two top-level `let`s (`cli`, `board`) exist, and each is assigned only in its own module (`session.mjs`,
  `board.mjs`), so no module writes an imported binding. `HERE` reads `import.meta.url` in `base.mjs`, beside `relay.mjs`,
  so the paths hold. Main's `relay/` is unchanged since the spec.

## Decisions

- **The modules sit flat in `relay/`, not in a folder of their own.** `crewCode` hands a run over to a fresh one when the
  crew's code on main changes, and it reads `git ls-tree <ref> relay/` without `-r`, so a module in a subfolder would
  change unseen. The vendors piece's `relay/vendors/` meets the same: `notes.md`.
- **Twelve modules: the goal's ten seams, `base.mjs` under them, and `prompt.mjs` beside the session.** `base.mjs` holds
  what every seam needs (paths, the log, the shell, the secrets); without it each would import from another seam it
  doesn't belong to. The prompt is built the same whatever runs the session, so it isn't in the session runner: the
  vendors go in at `session.mjs` without touching it.
- **`barredTools` moves to `session.mjs`**, from among the PR code where the file has it: it is a flag of the CLI's
  command line. The PR's own calls (`findPr`, `openPr`, `markReady`, `autoMerge`, `mergePr`) stay in `transitions.mjs`,
  where the file has them; the test imports `mergePr` from there.
- **`atLevel` lives in `steps.mjs` and `usage()` in `pace.mjs`**, to keep the imports a tree (above).
- **The tests stay in one file**, `relay.test.mjs`, with an import per module. The piece scopes that file, and the
  tests change only their imports.
- **The move is made by a generator, `split.mjs`, not by hand**, so no line is retyped, and proved by `moved.mjs`. Both
  live in this folder and run once; they aren't Relay's code and `crewCode` doesn't read them.

## Unsettled

Nothing. Build-1 runs what the trial ran, on the branch.

## The review

The review reads the goal cold and checks that the modules are cohesive along the file's seams, that `relay.mjs` holds
only the entry point, and that a vendor could go in at `session.mjs` alone (outside it, only the three lines above name
Claude). It runs the four proofs above itself: `moved.mjs` against main's relay.mjs, the tests and the test-body diff,
`node relay/relay.mjs`, and the line counts. It checks no file outside the piece's scope changed (`git diff origin/main
--stat`: `relay/*.mjs`, `relay/relay.test.mjs`, `relay/README.md`, `relay/specs/555/`). There is no play step, and no
retro map to play: nothing the player meets moves.
