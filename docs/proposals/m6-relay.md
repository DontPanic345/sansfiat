# M6: Relay and process

What changes in how pieces get built, from the M5 retro ([m5-retro.md](m5-retro.md), Process)
and its angles (`relay/retro/m5/relay.md` §6, `ladder.md` §9, `players.md` §5). No notes from
you came in. Sections 1 to 3 are built in this PR and land on main when it merges, before any
M6 piece opens. Section 4 is left for you to decide. Section 6 is #503's plan for Codex beside
Claude, taken; M6's pieces S and X build it.

## 1. Built in this PR: the crew

- **Merge falls back when squash is refused.** The crew merges by squash, and on a 405 that
  names squash it merges with a merge commit (`mergePr`). L's merge waited 49 hours on that
  setting. A 405 for any other reason, such as a conflict, still stops the merge.
- **The play step sees the ticked ideas too.** Its prompt lists every line on the ideas issue,
  open and ticked. A ticked line that still happens is said against its own title, not filed as
  a new idea. The gift that reaches no one came back four times in M5 because the play step saw
  only the open lines.
- **A Haiku session has no Monitor tool** (`barredTools`, `--disallowedTools Monitor`). Two Haiku
  builds re-armed it 89 and 124 times, 28% of Haiku's spend, even though `build.md` said not to.
- **A piece with no milestone is held.** The eight art pieces were opened with no milestone, so
  `m5` was tagged at the fixes piece's merge, before #445 and #446 had closed. #542 holds such a
  piece instead, and #541 has the retro wait for its milestone's pieces.
- **Twin and pick, back, for the spec.** A piece's `Twin:` line runs its spec on a second model
  and effort from the same commit, on its own branch, and a pick on Opus medium judges both blind
  before spec-review: whether each is good enough on its own, and whether the stronger one's
  extras are significant (`prompts/pick.md`). It landed on main ahead of this PR, so S's spec can
  use it. T, S, D and G twin their Opus low specs on Opus medium.

Each change has a test in `relay.test.mjs`.

## 2. Built in this PR: the prompts

From `ladder.md` §9 and `relay.md` §6, as written there:

- `spec.md`'s `steps.json` example scores a canvas at 9 on Opus low, and its review on Opus
  medium.
- `whole.md`: a whole step scores its builds on the ladder, with the mismatch rule. G's build-1
  was a glaze at 6 on Sonnet high, written by a whole that didn't score it.
- `build.md`: `check.sh` runs in the foreground with a ten-minute timeout: one call, no Monitor,
  no sleep loop.
- `spec.md`'s size line counts the page scripts a build retunes, and counts a move's lines
  twice. Files ran 1.30x the estimate.
- `README.md` and the crew: the fixes piece's spec runs Opus low and its spec-review Opus medium.
- `README.md` and `planner.md`: a whole session runs Opus medium, and they give the reason. On
  Fable a whole piece took 1.6x the 5-hour points of a stepped one for the same list dollars.
- `review.md`: a verdict that leaves the merge to you is `"merge": false`, with the choice in
  the PR. Prose isn't a verdict. The crew already holds a review without the field; K's reviews
  wrote it as prose and cost a session.
- `play.md` and `spec.md`: the spec names the retro map where the piece's rule bites, and the
  play step plays it. With none named, it plays medium 8, then small 6, then small 2. All nine
  of M5's play steps played small 2.

## 3. Built in M6 by a piece

- **The judge plays the Reach player** (W). Every piece's judge then has a led game that plays
  as well as the view lets it, beside the AI and idle. No M5 judge saw the claim, because none
  had one.
- **Proofs on the stage** (T). The review can watch a rule's proof on the Tests screen.
- **Relay in modules** (S). `relay.mjs` splits along its seams before the vendors go in.
- **Codex beside Claude** (X). Section 6.
- **What may depend on what** (D), **tests that prove behaviour** (Q) and **one word, one
  meaning** (G): the codebase, static and prose levels of the checks.

## 4. For you to decide

- **Hand changes to the crew go through a PR.** You changed the crew by hand six times
  mid-milestone. One of them, 92939e3, dropped the weekly check, and the week went from 70% to
  97% in 22 hours. A small PR leaves a line the retro can count. It's a habit, not code.
- **Pieces opened mid-milestone.** M5 opened 23 pieces against eight, and for 58% of its hours
  nothing was ready, waiting on you. `m6.md` holds to nine. A piece you open partway through
  goes after them unless you give it an earlier `After` line.

## 5. Not built

- **One dispatch per batch of label events** (91 cancelled runs in 2.5 minutes on 12 Nov). They
  cost nothing but noise, so it waits until it gets in the way.
- **Keeping a killed step's `done` result when its commit passed** (X build-1). It cost one
  session in M5.
- **The whole step's start bar raised to 75%.** No M6 piece runs whole.
- **Counting 5-hour points across a reset.** One step in M5, and the reading is a floor.
- **A Sonnet high spec on a Henry Ford piece.** Dropped: a Henry Ford spec runs Opus.

## 6. Relay on two vendors

Relay runs Codex sessions as well as Claude ones. Each subscription is spent at the pace its
week allows, a review runs on the other vendor from the work it judges, and every step's cost
reaches the board on the same footing. Piece X builds it, after S has split
`relay.mjs`, and `relay/README.md` is updated to match.

### 6.1 What the probe found

One `codex exec --json` session (codex-cli 0.171.0, `gpt-6.2-sol`, low effort, "reply ok"):

- **The event stream** carries `thread.started` with the thread id and a `turn.completed`
  per turn with `usage`: `input_tokens` 19,204 (cached included), `cached_input_tokens`
  15,232, `output_tokens` 5 (reasoning included). It carries no model, no cost and no usage
  windows.
- **The rollout file**, `$CODEX_HOME/sessions/YYYY/MM/DD/rollout-*-<thread id>.jsonl`, carries
  the rest. `turn_context` names the model and effort. Each `token_count` event has the
  running totals, the last turn's tokens, `model_context_window` (475,000) and `rate_limits`:
  `primary` is the 5-hour window (`used_percent` 3, `window_minutes` 300, `resets_at`),
  `secondary` the week (43, 10080), and `plan_type` "plus".
- **The cost** is tokens at list price: uncached input 3,972 × $2/M + cached 15,232 ×
  $0.10/M + output 5 × $10/M = **$0.0095**. A one-word probe costs about a cent and under
  a point of the 5-hour window, so it can pace like Claude's probe does.

List prices per million tokens, input / cached / output: Sol $2 / $0.10 / $10, Astra $8 /
$0.40 / $40, and more past 272K input (Sol $4 / $15, Astra $16 / $60). These are from
third-party pages; check them against OpenAI's pricing page when `prices.json` is written.

### 6.2 Vendors

The vendor-specific parts of the crew move behind one shape, `relay/vendors/<name>.mjs`:
the session's command line, a parser from its stream to one record (model, result, cost,
context, compactions, usage windows, whether a limit ended it), the usage reading, the CLI
install, and its models. `claude.mjs` is what `relay.mjs` does today; `codex.mjs` is new.
A step's block gains `vendor`; nothing else in the crew knows which vendor ran it.

A Codex session runs:

```
codex exec --json -m <model> -c model_reasoning_effort=<effort>
           --dangerously-bypass-approvals-and-sandbox -
```

The runner is a throwaway VM, so the sandbox is off, as Claude's `auto` mode is: the session
needs the network for `git push` and `gh`. The crew reads the stream for the thread id and
turns, and tails the rollout file for the model, the windows and the context. Prices live in
`relay/vendors/prices.json`, a line a model.

- **Instructions.** Codex reads `AGENTS.md`, not `CLAUDE.md`. Each `CLAUDE.md` (root and
  `engine/`) moves to `AGENTS.md` beside it, and the `CLAUDE.md` becomes `@AGENTS.md`, so
  there is one text.
- **No hook.** Codex has no `PostToolUse`. The prompt gives the windows at the start, and
  the crew, which sees them in the rollout, stops the session at 85% of the 5-hour window
  itself. It already commits what an unfinished session leaves and tells the next attempt.
- **Sign-in.** Relay has a Codex sign-in of its own, made once on the desktop under
  `~/.codex-relay` and never used there again, so the desktop and CI never refresh the same
  token. `CODEX_AUTH_JSON` in the `relay` environment holds its `auth.json`, and the crew
  writes it to `$CODEX_HOME/auth.json` before a session.
- **Refresh.** Codex replaces the token as it runs. After every Codex session or probe,
  crashed ones included, the crew compares `auth.json` with what it started from and, when it
  changed, seals it with the `relay` environment's public key and writes it back to
  `CODEX_AUTH_JSON`. That takes the App's **Environments: write**, which writes environment
  secrets and variables but reads no secret and changes no environment's rules. When a Codex
  session or probe still fails to sign in, the crew routes everything to Claude, says in the
  run log "Codex sign-in: make a new one for `CODEX_AUTH_JSON`", and carries on.
- **Two tokens.** A session gets an installation token narrowed to what sessions use:
  contents, issues and pull requests write, actions read. The App's full token, with
  Environments, stays with the crew, so no session can write a secret.
- **The limit.** A rollout with `rate_limit_reached_type` set, or a 429, is a limit end: no
  attempt counted, the next waits for that vendor's reset.

### 6.3 Balance

Each vendor's week is spent at the same pace, not each vendor given the same steps.

- The pace rule runs per vendor: the 5-hour window under 75% (50% for a whole step), the
  week under day / 7 × 95%, each on that vendor's own cycle.
- A step goes to the vendor with the most room under its weekly line; a tie goes to the one
  with fewer points this week. A piece's `**Vendor:**` line pins its steps, and
  `/relay vendor <step> <claude|codex>` changes an open step.
- The crew stops only when both vendors are over their lines. The `wait` run sleeps until
  the first of them lifts.
- A twinned spec's two runs and its pick run on one vendor, so the pick compares efforts, not
  vendors.
- For M6, spec, play and the retro stay on Claude; builds and whole steps balance. The M6
  retro decides whether the rest balance too.

### 6.4 Cross-vendor reviews

`spec-review` and `review` run on the other vendor from the one that ran most of the points
they judge; for a whole piece, the vendor of its whole step. When that vendor is over its
line, the review waits up to six hours for it, then runs on the same vendor, and the PR says
so. A piece's `**Review:** same` opts out.

### 6.5 The ladder

`prompts/spec.md` keeps the points ladder and gains a Codex column. The designer picks the
rung; the crew picks the vendor, and the step runs that vendor's model for the rung. The
starting map, for the M6 retro to correct:

| Rung               | Claude        | Codex        |
| ------------------ | ------------- | ------------ |
| haiku low / medium | haiku         | sol low      |
| haiku high         | haiku high    | sol medium   |
| sonnet medium      | sonnet medium | sol high     |
| sonnet high        | sonnet high   | astra low    |
| opus low           | opus low      | astra low    |
| opus medium        | opus medium   | astra medium |

### 6.6 The board

- **Vendor**, a new single select: claude, codex.
- **Model** gains sol and astra.
- **List $** is Claude's `total_cost_usd` or Codex's tokens at list price, so the two add up.
- **5-hour points** and **Weekly points** are the step's own vendor's windows.
- The run log gives both vendors' windows, each week beside its day's share.
- A third view, **Vendors**: the Steps table grouped by Vendor, summing List $ and points.

### 6.7 What changes in the words

- `relay/README.md`: a Vendors section (sessions, balance, cross-review, sign-in), and Spend,
  the board and Running it for two vendors.
- `prompts/session.md`: "agreed with Claude" becomes vendor-neutral, and no prompt names a
  vendor the session may not be.
- `prompts/spec.md`: the ladder's Codex column.
- `prompts/retro.md`: the ladder angle reads cost and verdicts per vendor and per part, and
  the relay angle reads the balance: each vendor's weekly share against its line, and the
  steps that waited for the other vendor.

### 6.8 Guidance for the owner

- **Your own sessions share both windows.** Codex's Plus week was already at 43% when the
  probe ran. Heavy desktop use on either vendor moves Relay to the other one; that is the
  balance working, not a fault.
- **Plus is the smaller budget.** Expect Codex to take the smaller share of builds until the
  retro shows its points per window. Pro is the lever if Codex earns more of the work.
- **Read List $ for comparison, the points for spend.** On a subscription neither vendor's
  dollars are money; the windows are what run out.
- **The cross-review is the quality check.** A vendor whose builds the other sends back more
  often costs more than its List $ says. The retro's ladder angle counts that.
- **Keep `~/.codex-relay` Relay's.** Running Codex from it on the desktop refreshes the
  token and retires the copy CI holds. When the log says Codex can't sign in, make a new
  sign-in there (step 1 below) and paste it in again.

### 6.9 Your steps

1. Make Relay's sign-in: `$env:CODEX_HOME = "$HOME\.codex-relay"; codex login`, in a fresh
   PowerShell window. Paste `~\.codex-relay\auth.json` whole into a new secret,
   `CODEX_AUTH_JSON`, in the `relay` environment. Close that window.
2. On the sansfiat-relay App's Permissions & events, set Repository → **Environments** to
   Read and write. Leave Secrets and Agent secrets at No access. Accept the new permission
   on the installation.
3. On "Sans Fiat Work": add a **Vendor** single select (claude, codex), add **sol** and
   **astra** to **Model**, and make the **Vendors** view.
4. Read X's PR, which builds §6.2 to §6.7.
5. Give the next small piece `**Vendor:** codex`, and watch its log line and board row.
6. Drop the pin. From then on the crew balances, and the M6 retro reads the numbers.
