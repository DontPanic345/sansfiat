# #556 build-1 (clay): the vendor shape, and Claude behind it

Read `relay/specs/556/spec.md` (its Decisions are yours to keep), `docs/proposals/m6-relay.md`
§6.1 to §6.3, `relay/specs/556/codex-probe.md`, and `relay/session.mjs`, `relay/transitions.mjs`
(`runStep`), `relay/commands.mjs`, `relay/steps.mjs` (`freeStop`, `applyResult`),
`relay/base.mjs`, `relay/usage.mjs` and `relay/usage-hook.mjs`.

You shape the core the next three steps build on. After you, nothing in the crew outside
`relay/vendors/` knows how a vendor's CLI is started, what its stream looks like, how its usage
is read or which env it needs. Claude runs exactly as it does on main. Codex's adapter is
build-2's; design the shape so it fits Codex as §6.1 and §6.2 describe it, without writing it.

## What you build

**`relay/vendors/claude.mjs`**, one object with the shape below, holding what `session.mjs` does
today for Claude: the `claude -p` command line and its flags (model, effort, auto mode,
stream-json, `barredTools`, the hook settings and a twin's attribution), the env it needs
(`CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS`, `RELAY_USAGE_FILE`), `initProblem`, `sessionStats`,
`hitLimit`, the `rate_limit_event` it writes to the usage file, `cliVersion`, its usage reading
(over `usage.mjs`, which stays where it is with `usage-hook.mjs`), its install
(`npm install -g @anthropic-ai/claude-code@latest`), its secrets (`CLAUDE_CODE_OAUTH_TOKEN`) and
its models: §6.5's Claude column, the rung to itself.

**The shape** (name it, write it in a head comment of `relay/vendors/index.mjs`, and give each
method a line). At least:

- `name`, `hook` (whether the session hears its windows from a hook; Claude true, Codex false),
  `secrets` (env names, and a function giving any further strings to redact),
  `models(rung)` → `{ model, effort, board }` in the vendor's own names,
- `install()`, `version()`,
- `command(step, ran)` → `{ cmd, args, env }`: the env adds what the vendor needs; the runner
  removes the crew's secrets and every other vendor's,
- `reader(step, ran)` → an object fed each stdout line (and polled, for a vendor whose facts
  come from a file such as Codex's rollout), that gives at the end one **record**: `model`,
  `refused` (a reason the session can't do the step, or null), `said` (the last message),
  `cost` (list $), `context` (%), `compactions`, `usage` (the windows as `parseUsage` gives them,
  or null), `limited`. The reader also gives the latest `usage` while the session runs, since
  the runner's own 85% stop reads it between lines (and on its poll, for a vendor whose windows
  arrive in a file and not on stdout),
- `usage()` → the windows, `{ session, weekly, weeklyResetsAt, sessionResetsAt }`,
- `before()` and `after()` around a session or probe (Claude: nothing; Codex: write and read back
  `auth.json`), and `signedIn` as the last attempt left it.

Add what Codex will need where the shape would otherwise not hold it; keep it small.

**`relay/vendors/index.mjs`**: the registry (`VENDORS`, `vendorOf(name)`), and the head comment
above. Only `claude` is registered; build-2 adds `codex` with one line.

**`relay/session.mjs`** becomes the vendor-neutral runner: `runSession(piece, step, prompt,
vendor)` spawns `vendor.command`, writes the redacted transcript and prompt to `runs/` as now,
feeds the reader, renews the token file, enforces the cap, and resolves with `{ code, record,
timedOut, stopped, stats }` in the shape `runStep` needs. When `vendor.hook` is false and the
record's 5-hour window reaches `MARKS[1]`, the runner stops the session itself and sets `stopped:
"window"`. `setUpIdentity`, the token file and the `gh` wrapper stay here. Nothing in it names a
vendor.

**The crew around it:**

- A step's block gains `vendor` (and `ran`, the `{model, effort}` it ran) at the start of each
  attempt. Until build-3 adds the balance, `runStep` takes the vendor from a `vendorFor(piece,
  step)` that returns `claude`; put that stub where build-3 will grow it (`relay/balance.mjs`).
- `runStep`'s start and end log lines name the vendor and its CLI version from the adapter.
- `freeStop` treats `stopped: "window"` as `"window"`.
- `pace.mjs`'s `usage()` takes a vendor (default `claude`) and reads `vendor.usage()`.
- `base.mjs`'s `SECRETS` keeps the crew's own (`RELAY_APP_KEY`, `DISPATCH_TOKEN`,
  `RELAY_BOARD_TOKEN`), and `secrets()` adds every registered vendor's.
- `commands.mjs`'s `crewCode` reads `git ls-tree -r <ref> relay/` and keeps `relay/*.mjs` and
  `relay/vendors/*` (prices included), not tests (#555's `notes.md`).
- `node relay/relay.mjs install` runs every vendor's `install()`; `.github/workflows/relay.yml`'s
  "Install Claude Code" step becomes "Install the CLIs" and runs it (Node is set up before it).
  Change nothing else in the workflow: build-2 adds Codex's secret.
- **The prompt's window line** (`prompt.mjs`, line 69) is built from the step's vendor: for
  `hook: true`, as now; for `hook: false`, "… as you start. No hook repeats them: the crew
  stops the session itself as the 5-hour window passes 85%, so commit and push as you go."
  `runStep` passes the vendor to the prompt; a test covers both lines.
- `relay.mjs`'s head comment and the workflow's say "one session per step, on Claude Code or
  Codex" only once build-2 lands; leave them naming Claude for now.

## Tests

In `relay/relay.test.mjs`, or a new `relay/vendors.test.mjs` for the vendor tests (the first is
over 600 lines; put new tests in the new file). Each runs in under a second.

- The tests on main still pass; where a function moved, only the import changes.
- **Claude's record from a real stream.** Make `relay/vendors/fixtures/claude.jsonl` from a real
  `claude -p` stream-json, trimmed to its init frame, a few assistant frames, a
  `rate_limit_event`, a `compact_boundary` and its result frame (run `claude -p "reply ok"
  --model haiku --output-format stream-json --verbose` once, or trim a transcript in
  `relay/runs/`). Redact anything token-shaped. Fed through `claude.reader`, it gives the same
  model, cost, context, compactions, limit and last message as main's `sessionStats`,
  `hitLimit` and the loop in main's `runSession` do on the same lines: compute those values once
  with main's functions before you move them, and write them in the test as literals.
- **The runner on a fake vendor.** A vendor whose `command` is `node -e` printing a few frames
  (and one that sleeps past a short cap) runs through `runSession`: the record arrives, the
  transcript is redacted of a secret the fake names, the cap stops it, and with `hook: false` a
  frame reporting 86% of the 5-hour window stops it with `stopped: "window"`.
- `freeStop` with `stopped: "window"`; `crewCode` keeps a `relay/vendors/` file and drops a test
  and a spec (run it on a temporary git repo, or factor its filter into a pure function and test
  that).

## Done

- `node --test relay/*.test.mjs` passes; `node relay/relay.mjs` prints its usage and exits 2;
  `node relay/relay.mjs install` is in the usage line.
- `grep -n "claude\|anthropic" relay/*.mjs` (tests aside) finds only `relay/usage.mjs`,
  `relay/usage-hook.mjs`, `relay/balance.mjs`'s stub, comments and the two head comments.
- No module over 600 lines.
- `relay/specs/556/build-1.md`'s shape is written in `relay/vendors/index.mjs`'s head comment,
  and `relay/specs/556/notes.md` says in a few lines what build-2 must fill in and where the shape
  bent for Codex.

Commit and push. No engine file changes, so don't run `engine/check.sh`.

## What the kilns rely on

Build-2 relies on the shape holding a vendor whose facts come partly from a file it tails
(`reader` polled), whose sign-in is written before and read back after each session and probe
(`before`/`after`), with no hook (`hook: false` and the runner's own 85% stop) and with secrets
inside a file. Build-3 relies on `vendorOf`, `vendor.models(rung)`, `usage(vendor)`, the block's
`vendor` and `ran`, and the `vendorFor` stub. Build-4 relies on the shape's head comment to
describe it in the README, and on the window line being done.
