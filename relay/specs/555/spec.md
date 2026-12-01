# #555 Relay in modules

**Question:** none. This is a refactor (`docs/proposals/m6-relay.md`, §3, S). `relay.mjs`, 2,027 lines, splits into
modules along the seams its `// ----` banners already mark. No score moves, because no rule in the game moves and
nothing Relay does changes.

## What proves it

There is no game score to read and no retro map to play: the piece touches nothing under `engine/` or `docs/design/`.
The control is `relay/relay.mjs` on `main` at the branch's base.

- **The tests.** `node --test relay/*.test.mjs` passes 55 of 55 on main (`relay.test.mjs`) plus the token and usage
  tests. On the branch the same tests pass, and the only lines that differ in `relay.test.mjs` are its `import`
  lines (`git diff main -- relay/relay.test.mjs` shows only import lines).
- **Every line moved, none rewritten.** `node relay/specs/555/moved.mjs main` compares main's `relay.mjs` with the
  crew's modules now (every `relay/*.mjs` but tests, `token.mjs`, `usage.mjs` and `usage-hook.mjs`). It drops imports,
  `export ` prefixes, blank lines and indentation, then counts each line. It prints what is missing and what was added,
  and exits 0 when both hold only comments. On main itself it prints 0 and 0. Each build leaves its output in
  `relay/specs/555/moved-<step>.txt`. This is what "byte for byte" means for a move.
- **The entry still runs.** `node relay/relay.mjs` with no command prints its usage line and exits 2, as on main, and
  `node -e 'import("./relay/relay.mjs")'` loads every module without a cycle error. The workflows call
  `node relay/relay.mjs run|status|event|report`, so these names don't change.

No player meets anything here, so no play step and no script press.

## The shape: Henry Ford

The shape is the one the piece suggests. Everything is settled: the seams are named in the file, the tests prove the
move, and `moved.mjs` proves that no line changed. There are two `ford` steps, cut where the file's own halves meet at
line 839 (`// ---- Side effects ----`). Each is about 1,000 lines moved, and a move counts its lines twice.

## The modules

All are flat files in `relay/`, so `ci.yml`'s `node --test relay/*.test.mjs` and the workflows stay as they are. Lines
are main's at `9a10612`. A module imports only modules above it in this table, and none imports `relay.mjs`, so
the graph has no cycles.

| Module | What | From main's lines |
|---|---|---|
| `config.mjs` | Paths (`HERE`, `REPO`, `RUNS`, `RESULT`), `OWNER`, `BOT`, `GH_REPO`, `BOARD`, `LOG_TITLE`, `logTitle`, the limits and timeouts, `STARTED`, `SECRETS`, `MODELS`, `EFFORTS`, `PARTS`, `JUDGES`, `SESSION_STOP`, `WHOLE_STOP`, `RETRO_WAIT_MS` | 29–65 |
| `pacing.mjs` | `ramp`, `usageReport`, `pace`, `waitingOn`; `dollars`, `cents`, `usagePoints`, `usageLine`; and `usage()` (1740–1746), which `runStep` and `run` both read | 69–107, 588–597, 667–669, 1740–1746 |
| `pieces.mjs` | Piece fields and steps: meta, `pieceField` and the choices, `afterOf`, `checksGreen`, `designPaths`, the retro steps, `stepRank`/`stepKind`, `capOf`/`stopOf`, branches, twins and pick, `specSteps`, `planSteps`, milestone and retro helpers, `checkSteps`, `checkDone`, `waitsFor`, `retroBody`, `holdReason`, `waitOver`, `pieceAction`, `nextWork`; `statusLine`, `withStatus`, `stepBody`; `parseProposal`, `withNumbers`; `readResult`, `freeStop`, `applyResult`; `parseCommand`, `applyModel`, `stepsTable` | 108–393, 598–622, 713–738, 739–828 |
| `ideas.mjs` | Ideas and findings: `sortFindings`, `ideaList`, `findingText`, the ideas issue's text, `withIdeas`, `tickIdeas`, `openIdeas`, `allIdeas`, `settledIdeas`, `fixesBody` | 623–700 |
| `prompt.mjs` | The session's prompt: `atLevel`, `soFar`, `PROMPTS_FOR`, `promptsFor`, `retroFor`, `promptPath`, `sessionPrompt` | 394–551 |
| `github.mjs` | `withTable`, `redact` and `GITHUB_TOKEN`; `log`, `sh`, `git`, `secrets`, `token`, `request`, `github`, `graphql`, comments, labels, `askOwner`, `stopWaiting`, `allPages`, `toStep`, `isMerged`, `toPiece`, `loadPieces`, `loadPiece`, `saveMeta`, `closeStep`, `setStepStatus` | 701–712, 829–952 |
| `board.mjs` | The board | 953–1037 |
| `git.mjs` | `push`, `checkoutPiece`, `checkoutStep`, `tidyUp`, `readRepo` | 1038–1127 |
| `session.mjs` | The session runner: `cliVersion`, `initProblem`, `sessionStats`, `hitLimit`, `TOKEN_FILE` … `runSession`, `barredTools` | 552–587, 1128–1252, and `barredTools` wherever it sits |
| `transitions.mjs` | Piece transitions: `lastSpec`, `stepPrompt`, `findPr`, `createStep`, `startPiece`, `plan`, `blockStep`, `autoMerge`, `mergePr`, the PR, `afterStep`, `afterPick`, fixes and ideas issues, `fileFindings`, retro and proposal, `settleIdeas`, `endWait`, `runStep` | 1253–1736 |
| `commands.mjs` | The crew's commands: `dispatchRun`, `logIssue`, `dispatchWait`, `crewCode`, `runSteps`, `run`, `status`, `report` | 1747–1871 |
| `events.mjs` | The owner's comments: `findStep`, `unblock`, `COMMANDS`, `HELP`, `closePiece`, `event` | 1872–2008 |
| `relay.mjs` | The file's head comment and the `process.argv` dispatch, importing `run`, `status`, `report`, `event`, `log`, `comment`, `redact` and `secrets` | 1–17, 2010–2027 |

The line ranges are a guide; the banner each block sits under is what counts. Where a helper sits in a range above
the one module that reads it, it moves with its block unless that would make a cycle. In that case it goes to the
lowest module that every reader can import, and the build says so in its summary.

## Decided here

- **The modules are flat files in `relay/`, not a `relay/crew/` directory.** The piece scopes `relay/*.mjs`, and CI's
  test glob and the workflows' paths stay unchanged.
- **The prompt is its own module (`prompt.mjs`), apart from the session runner.** The piece puts the runner on its own
  so that X's vendors go in at one seam. The prompt is what every vendor gets, so it stays out of the runner.
- **Two more modules than the goal names: `config.mjs` and `prompt.mjs`.** The constants have to sit below every
  module that reads them so the graph stays acyclic, and the prompt is the largest pure block (160 lines) that fits no
  named seam.
- **`usage()` moves to `pacing.mjs`.** It sits under Commands on main, but `runStep` (transitions) reads it too.
  Keeping it under Commands would make transitions import commands, and commands imports transitions.
- **The tests import from the modules, not from re-exports in `relay.mjs`.** The piece's decision says `relay.mjs`
  keeps the entry and nothing else. `relay.test.mjs` imports each name from the module that holds it.
- **Imports are acyclic.** ES modules allow cycles between function bodies, but a cycle through a top-level `const`
  fails at load, and the order in the table above is cheap to keep.

## Unsettled

Nothing. A helper's exact home, where the table's range and its reader disagree, is the build's call under the rule
above.

## Steps

- **build-1** (`ford`): the pure half. It creates `config.mjs`, `pacing.mjs` (without `usage()`), `pieces.mjs`,
  `ideas.mjs` and `prompt.mjs`, and `github.mjs` with only `withTable`, `redact` and `GITHUB_TOKEN`. `relay.mjs`
  imports them back. The tests import those names from the new modules.
- **build-2** (`ford`): the side effects. It finishes `github.mjs`, creates `board.mjs`, `git.mjs`, `session.mjs`,
  `transitions.mjs`, `commands.mjs` and `events.mjs`, moves `usage()` into `pacing.mjs`, and leaves `relay.mjs` as the
  entry alone. It also updates the test imports and README's Files.
- **review**: runs the three proofs above and reads the module boundaries cold. Are they the cohesive seams the goal
  asks for, and does `session.mjs` alone spawn the CLI?

No open ideas came with this piece, so none were taken.
