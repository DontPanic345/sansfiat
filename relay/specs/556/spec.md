# #556 Codex beside Claude

**Question:** throughput. Steps a week across both vendors' weekly lines, against M5's (about 70
on Claude alone), with the cross-reviews' send-backs counted (`control.md`). The piece builds
`docs/proposals/m6-relay.md` §6.2 to §6.7 as written, the ladder's opus low row included.

**Shape: Clay and Kiln**, as the piece suggests. The hard part is the vendor shape: one interface
that both CLIs fit, behind which nothing in the crew knows which vendor ran a step. Once it
exists and Claude runs through it unchanged, Codex's adapter, the balance with the board, and
the words are each settled work on top of it.

| Step | Part | Holds |
|---|---|---|
| build-1 | clay | `relay/vendors/` (the shape, `claude.mjs`, the registry), `session.mjs` as a vendor-neutral runner, `meta.vendor`, the crew's own stop at 85% for a vendor with no hook and the prompt's window line for it, `crewCode` reading `relay/vendors/`, `node relay/relay.mjs install` |
| build-2 | kiln | `relay/vendors/codex.mjs` and `prices.json`: command, stream and rollout, usage probe, sign-in, refresh and write-back, the narrowed session token, `CODEX_AUTH_JSON` in the workflow |
| build-3 | kiln | the balance (`relay/balance.mjs`): pacing per vendor, which vendor runs a step, cross-reviews, `**Vendor:**`, `**Review:**`, `/relay vendor`; and the board and run log for two vendors |
| build-4 | kiln | the words: `AGENTS.md`, `relay/README.md`, `prompts/session.md`, `spec.md`, `retro.md`, `whole.md` |

## What proves it

No engine file changes and no score the judge reads moves, so there is no sweep, no play and no
retro map: `git diff origin/main --stat -- engine` names only `engine/AGENTS.md`,
`engine/CLAUDE.md` and `engine/check.sh`'s file name. The control is M5 (`control.md`).

The throughput can't be read in this piece: no session holds a Codex sign-in, and the crew that
runs this piece is main's. What the piece must leave is a crew that records everything the
reading needs, and the review checks that it does:

1. **Every step's block names its vendor and what it ran**: `vendor`, `ran` (`{model, effort}`
   in the vendor's own names), cost at list price on the same footing, and the weekly points of
   its own vendor's window. A review's block also has `merge`, `judged` (the vendor whose work it
   judged) and, when it fell back, `sameVendor: true`. `control.md` says how the M6 retro turns
   those into steps a week and send-backs.
2. **Claude runs as before.** The tests on main pass with only their imports changed, and a
   Claude stream fixture (a real `claude -p` stream, trimmed) gives the same model, cost,
   context, compactions, limit and last message through `vendors/claude.mjs` as through main's
   `session.mjs` functions.
3. **The runner runs any vendor.** A test runs `runSession` end to end on a fake vendor whose
   command is `node` printing frames, and sees the record, the cap, the redaction, and the
   crew's own stop at 85% for a vendor with no hook.
4. **Codex parses.** Fixtures written from §6.1 and `codex-probe.md` give the model, effort,
   cost ($0.0095 for §6.1's probe), context, windows, a limit end and a sign-in failure.
5. **The balance routes.** Tests for each rule in §6.3 and §6.4 and the decisions below.
6. **The live check is the owner's**, §6.9 step 5: a small piece pinned to Codex. The review
   says so in the PR, with what to look for in the run log and the board row.

The review runs the tests (`node --test relay/*.test.mjs`), `node relay/relay.mjs` (usage, exit
2), reads the diff cold against §6.2 to §6.7, and checks that outside `relay/vendors/` no crew
module names a vendor's CLI, its env or its stream (`grep -n "claude\|codex" relay/*.mjs` finds
only the registry, the M6 role rule in `balance.mjs`, comments, and `usage.mjs` with `usage-hook.mjs`, which are Claude's usage reading and hook and stay where they are).

## Settled here

- **Codex's command line, model ids and field names** are confirmed on codex-cli 0.172.0
  (`codex-probe.md`): every flag in §6.2 exists, the models are `gpt-6.2-sol` and
  `gpt-6.2-astra`, and every field §6.1 names is in the binary.
- **Sealing the secret needs no library**: `gh secret set CODEX_AUTH_JSON --env relay` seals
  with the environment's key itself (`codex-probe.md`).
- **The control** is computed (`control.md`).
- **`crewCode`** must list `relay/vendors/` (#555's `notes.md`): it reads `git ls-tree -r` and
  keeps `relay/*.mjs` and `relay/vendors/*` but not tests, `specs/`, `retro/` or `runs/`.

## Decisions

- **The step's `model` and `effort` stay the ladder's rung, in Claude's names.** The designer
  picks the rung and the owner's `/relay model` changes it, as now. The vendor maps the rung to
  its own model (§6.5's table, in each adapter's `models`), and the block records what ran as
  `ran`. The board's Model shows what ran: haiku, sonnet, opus, sol or astra.
- **The vendor is chosen when the step starts, not when it is made**, since only then are the
  windows known. A pin (`**Vendor:**` or `/relay vendor`) is kept in the block as `vendor` and
  `pinned: true`; a chosen vendor is written to the block at the start of each attempt.
- **A step waiting on its vendor's window doesn't hold the crew when the other vendor has room
  and another piece has a step it can run.** The crew walks the pieces oldest first, as now, and
  runs the first step a vendor with room may take; a later piece goes ahead of one waiting on a
  window as it already does of one waiting on the owner. `After` lines still hold. The crew stops
  only when no ready step has a vendor under its lines, which is §6.3's "both vendors over their
  lines" where every step balances. This is what turns the second window into steps.
- **The walk changes a Claude-only crew in one case**, on purpose: an older piece's whole step
  waiting for the 50% stop no longer holds a younger piece's build that fits under 75%. Every
  other Claude-only stop is as today. The review counts that case as the walk working, not a
  regression.
- **`**Vendor:**` pins every step of the piece but its spec-review and review**, which still go
  to the other vendor unless the piece also says `**Review:** same`. So §6.9 step 5's Codex
  piece gets a Claude review of Codex's work: the cross-review is the quality check.
- **Design says the reviews go to the other vendor from the one that "ran most of the points".**
  Each vendor's points are its own window and don't add across vendors, so the crew weighs the
  judged steps by List $, the footing §6.6 makes common. Spec-review judges the spec steps
  (spec, twin, pick); the review judges every step before it.
- **A review waits up to six hours from when it first could have run.** The crew stamps the
  block's `crossSince` the first time a review is ready and its vendor is over a line; after six
  hours it runs on the vendor that has room, sets `sameVendor: true`, and its prompt tells it to
  say so in the PR. The `wait` run sleeps to the first of the windows lifting and the six hours.
- **When Codex can't sign in, that run routes everything to Claude**, pins and cross-reviews
  included (a review then runs on the same vendor, `sameVendor: true`), and the run log says
  "Codex sign-in: make a new one for `CODEX_AUTH_JSON`". The next run tries again. A run with no
  `CODEX_AUTH_JSON` at all is the same, logged once, so main runs as today until the owner's
  §6.9 steps are done.
- **The two tokens.** Design says the session's token is contents, issues and pull requests
  write and actions read. The review's `gh pr checks` reads check runs and commit statuses, so
  the session token also has `checks: read` and `statuses: read` (metadata comes with any
  token). It is minted with those permissions for every session on either vendor; the crew's
  own calls keep the App's full token, which alone can write the secret.
- **What each vendor's session doesn't see.** Each adapter names its own secrets: the runner
  drops every other vendor's from the session's env, and the redaction covers all of them,
  including each token string inside `auth.json` (`access_token`, `refresh_token`, `id_token`).
- **Codex's rollout is kept beside the transcript**, redacted, as `<name>.rollout.jsonl` in
  `runs/`, since it holds the model's turns that the `--json` stream summarises.
- **A Codex session the crew stops at 85% costs no attempt**, as a Claude session that stops
  itself at the hook's 85% doesn't (`freeStop`'s `"window"`): the runner marks it `stopped:
  "window"`, and the next attempt is told why and the branch's last commit.
- **The CLIs install through the vendors.** `node relay/relay.mjs install` runs each adapter's
  install, and `relay.yml`'s install step calls it. The workflow gains `CODEX_AUTH_JSON` in the
  crew job's env. `.github/workflows/relay.yml` isn't in the piece's scope list, but the secret
  can reach the crew no other way; it changes those two places and its head comment.
- **Codex's usage is read by a probe**, a one-word `gpt-6.2-sol` low session read from its
  rollout's last `rate_limits` (about a cent, §6.1). It runs at each step boundary beside
  Claude's, and once at the start of a run. It counts in Codex's windows like any session.
- **The M6 role rule lives in one constant** in `balance.mjs`: spec, spec-twin, spec-pick, play
  and every retro step run on Claude; builds and whole steps balance; spec-review and review
  cross. The M6 retro changes the constant.
- **`engine/check.sh`'s 8 KB budget moves to `engine/AGENTS.md`**, the file that holds the
  text; `engine/CLAUDE.md` becomes the one line `@AGENTS.md`. The references to
  `engine/CLAUDE.md` in `CLAUDE.md`/`AGENTS.md`, `docs/architecture.md`, `prompts/spec.md` and
  `prompts/retro.md` point at `engine/AGENTS.md`.
- **Both vendors' windows reach the session the same way at the start**; only a Claude session
  is told a hook repeats them, and a Codex session is told the crew stops it at 85%. The line is
  built per vendor in `prompt.mjs` (build-1, beside the runner's own stop), and `session.md` and `whole.md` say "the top of this prompt
  says how you hear them again", so no prompt names a vendor the session may not be.

## Unsettled

Nothing a build can settle by running. The live behaviour of Codex (the real stream against the
fixtures, the token refresh, the write-back) is proved by the owner's §6.9 step 5, after the
merge; build-2 makes every Codex failure route to Claude with a log line, so a wrong guess costs
a log line, not a run. The ladder's Codex column and the balance's shares are the M6 retro's to
correct.

## The review

It reads §6.2 to §6.7 and the decisions cold, runs the tests and the entry point, reads that
every vendor fact lives in `relay/vendors/`, that `steps.json`, `checkSteps` and `/relay model`
still speak rungs, and that a Claude-only main (no `CODEX_AUTH_JSON`) behaves as before: every
step on Claude, one log line. It checks the files changed are those the piece scopes, plus
`.github/workflows/relay.yml`, `engine/AGENTS.md`, `engine/CLAUDE.md`, `engine/check.sh` and
`docs/architecture.md`'s one reference. Its PR description answers the question honestly: the
throughput is read by the M6 retro (`control.md`), and the PR lists the owner's §6.9 steps.
