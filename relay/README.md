# Relay
_You and a team of runners are going a long way to a known finish, further than any of you
could go alone. Pick up the baton from the runner before you, run your leg and hand it on;
each leg starts right where the last one finished. The support crew marks out the course and
keeps the race going between legs._

Relay builds Sans Fiat one piece at a time, in cold sessions on `claude -p` or `codex exec`, with
no one watching. The crew, `relay/relay.mjs`, runs in GitHub Actions (`relay.yml`). It picks the
next step, checks the budget, picks the vendor, builds the session's prompt, starts the session
on that vendor's model and effort, and records how it went. It's ported from Tortoise Spelling's
Jogging, with GitHub instead of `state.json` holding the state.

## Pieces and steps

A **piece** starts as a section of a milestone's proposal. Merging the proposal opens each piece
as a `kind:piece` issue in its milestone, not ready; the owner's `/relay run` on a piece approves
it, so a milestone starts before all its pieces are approved. A piece with no milestone is held.
Relay reads these lines from its body, in any order:

```
**Goal:** what the player or the AI does differently, as a feature or a user story
**Acceptance criteria:**
- what is true when it's done, a line each
**Spec:** opus medium
**Spec-review:** astra medium
**Twin:** opus medium: why
**QA:** opus medium
**Shape:** Easel and Canvas: why
**Review:** same
**Base:** fe5fe53
**Build:** sol only
**Design:** docs/design/clans.md
**Decided:**
- …
**In scope:** …
**Out of scope:** …
**After:** #31
```

Once it is open, the issue is the piece. Relay reads only the issue, and a change to the piece
is an edit to it. The proposal stays as it was merged, as a record.

`Spec` and `Spec-review` each name a model and an effort, and the piece runs stepped. A piece
with a `Whole` line instead runs whole: its first session, on the model and effort it names,
plans and builds it (below); it runs Opus medium, since on Fable a whole piece took 1.6x the
5-hour points of a stepped one for the same list dollars. A piece with neither is held.
`Twin` names a second model and effort for the spec: the spec runs on both, and a pick lands
the better.
`Spec`, `Twin`, `Spec-review` and `Whole` may name one of Codex's own models (`sol`, `astra`,
`terra`, `luna`) in place of one of Claude's, and may follow the effort with a hold: `only`,
`prefer` or `any`, as `**Spec-review:** sol medium only` (see Vendors).
`QA` names the QA step's model (medium unless it names an effort), or `none`; a piece with no
`QA` line gets QA on Opus medium, and an older piece's `Play` line stands in for it.
`Acceptance criteria` and `Decided` are lists, a line each. The Goal, each `Decided` item and
each `Acceptance criteria` item are the **owner's lines**: the crew copies them word for word to
QA and the review, each gives every line a verdict, and the crew merges only when every one is
met (How a step counts). `Shape` is a suggestion the designer may change.
`Review: same` keeps the reviews on the vendor that did the work (see Vendors); a `Review` line
that names a model pins the review to it instead. `Base` and `Build` make a benchmark (below). A
field's value carries on over hard-wrapped lines to a blank line or the next field. A piece is
also held until every piece its `After` line names is merged. Every `docs/design/*.md` path in
the body goes to the spec, spec-review and review sessions in full.

Its **steps** are sub-issues. A step's body is its status line, its model, effort, points, part
and why, and links to the piece, the PR, `spec.md` and a build's brief. When the piece merges,
the links point at the merge commit. A hidden
`<!-- relay {...} -->` block carries its attempts, cost, minutes, usage, summary and
decisions. Step issues get no comments: the status line says how the step stands. The spec,
the briefs and `steps.json` live on the piece's branch, `relay/<number>`, in
`relay/specs/<number>/`. A twinned spec's two runs each carry their `branch`, and the pick
records what it `chose`, which runs were `good` enough, how much its `extras` mattered, and each
run how much of it was `picked`.

| Step | What it does |
|---|---|
| `whole` | One session on the model the piece's `Whole` line names that plans and builds the piece however it chooses (`prompts/whole.md`). It always hands on: it writes `steps.json` with any builds and their briefs, then `review`, which gives the verdict |
| `ask` | A benchmark with an `Ask` line: one session on the model it names that does the one job the body asks and commits the files it names (`prompts/ask.md`). The piece ends with it |
| `spec` | A stepped piece's first step. The designer settles what it can, picks a shape, and writes the spec, a brief per build, and `steps.json` with each build's part and each step's model, effort, points and why (`prompts/spec.md` has the shapes and the ladder). Runs on the model the piece's `Spec` line names |
| `spec-review` | Reads the code each settled rule touches, runs the sweep or a play script where minutes settle a number, and fixes the plan where the run disagrees with the reading. Runs on the model the piece's `Spec-review` line names, never at low effort |
| `build-N` | Builds what its brief says |
| `spec-twin` | A piece with a `Twin` line runs its spec twice from the same commit: `spec` on the `Spec` line's model and effort and `spec-twin` on the `Twin` line's, on branches `relay/<number>-spec-a` and `-b`, a coin deciding which run takes which. Neither sees the other's summary, the twin is told it is `spec`, and neither commits with a co-author trailer. A blocker on either blocks both, and the owner's reply goes to both |
| `spec-pick` | Judges each spec on its own, says whether it is good enough and whether the stronger one's extras are significant, writes `pick.md`, and merges A, B or parts of both into the piece's branch (`prompts/pick.md`). It sees the versions only as A and B. The crew turns its `chose` and `good` back into the runs, records which won and how much of each landed, and files the findings of each run that landed. Runs Opus medium, before spec-review |
| `qa` | Gives each owner line a verdict (met, partly, unmet, untestable) with evidence from real maps: it watches the AI on the same maps, has two helper players (`relay/players/player.md`) lead a civ to win, one chasing the piece's changes and one playing the whole game, and judges both games (`relay/players/judge.md`), plays the change through the page, and hunts for what the engine and the game do wrong, each outcome checked against the rule that fired (`prompts/qa.md`). It writes `qa.md`, and its `result.json` carries `checks` and `findings`. The crew adds it before the review unless the piece's `QA` line says `none`; a piece's old `play` step runs as QA |
| `review` | Merges `main` in, judges the change against `main` with the rubric in `relay/players/judge.md`, reviews the whole piece against the piece and its design on the axes the builds couldn't check, fixes what is small, adds a decision of the ledger's weight to a design file's `## Decided` ledger, writes the PR description for the owner to read on a phone (the judge's verdict, the steps table, the answer in the scores, the ledger lines, screenshots and a merge verdict), and waits for CI on its own head commit. Its `result.json` must say `"merge": true` or `false` and give every owner line its own verdict under `checks`. The crew then rewrites the steps table with the review's row, marks the PR ready, and on a merge verdict with every owner line met waits up to ten minutes for CI to go green and merges it |

Every session runs as long as its work takes. The crew's cap is a safety net of five hours
(`RELAY_SESSION_MIN`, a 5-hour window), and a step starts only in a job with that much left
(the job's own limit is 355 minutes), so a run that has already spent its time starts a fresh
one. A whole step also starts only while the 5-hour window is under 50%. The prompt gives the session both usage windows as it starts. On Claude a hook
(`usage-hook.mjs`) repeats them every ten minutes, on every session, and speaks as the 5-hour
window passes 70% (commit) and 85% (stop: commit, push, write the result and end). Codex has no
hook: the crew reads its windows from the rollout as it runs and stops the session itself as the
5-hour window passes 85%. A session the usage limit ends, or that
stops itself or is stopped past 85%, costs its step no attempt: the next attempt waits for the
reset and is told why the last one ended and the branch's last commit.

A session ends when its turn does, and its helpers may run until then. When a session ends
unfinished, the crew commits what it left uncommitted to the piece's branch and tells the next
attempt so; a session that wrote no result leaves its last message as the note.

The crew makes the steps after a whole step that hands on, or after spec-review, from
`steps.json` as that step left it, with the QA step before the review. Neither is done until
`steps.json` reads cleanly. Then the crew carries on, with no stop for the owner. Every step's
prompt carries every earlier step's summary and decisions; QA's player, a helper, gets none of
it.

Otherwise it's the owner's turn: merge the PR, which closes the piece, or close the piece,
which closes the PR. Closing a piece closes its open
steps. The owner plays the game on main or on a PR's preview, and what plays badly becomes a
new piece.

The crew works on the oldest piece that has a step to run, so a later piece goes ahead only
while an earlier one waits on the owner, and never ahead of a piece its `After` line names.

## Benchmarks

A **benchmark** reruns an earlier piece to compare build shapes, models and prompts on the
same work (`relay/bench.mjs`). Its issue is the old piece's, with a `Base` line naming the commit
before that piece merged, and it sits in the `Benchmarks` milestone, which has no retro, so it
holds up no real milestone. Its branch starts from `relay/<n>-base`, which the crew makes once:
the base commit with main's `relay/` on top, its specs, retro and runs left as the commit had
them, and without `relay/bench/`, so no run sees its grader. So its sessions follow today's prompts on the old game. Each session is told it is a
benchmark; the review diffs against the base branch and never merges main in.

`Build: <model> [effort] [hold]` pins every build step from `steps.json` to that model, keeping
the spec's effort unless it names one, held `only` unless it names another hold; a `Review`
line that names a model pins the review the same way. So one arm of a benchmark runs the models
it names whatever its spec chose. `Spec-review: none` and `Review: none` drop those steps, since
a benchmark's own grader judges its builds: the builds follow the spec's `steps.json` as it
wrote it, and the piece ends after its last build or QA step.

`Build: none` ends an arm after its spec. `Spec: from #<n>` makes an arm that builds arm #<n>'s
spec: it runs no spec, its branch starts from #<n>'s, its builds read `relay/specs/<n>/`, and it
shares #<n>'s base branch, so several builders can build the one spec. Start it once #<n>'s spec
is done. `Ask: <model> <effort> [hold]` runs one **ask** session (`prompts/ask.md`) that does the
one job the body names, such as drafting a grader's rubric from the piece's lines, commits what
it writes, and ends the piece.

The PR goes against the base branch, stays a draft, and the crew never merges it, marks it
ready or assigns the owner. None of
its ideas or findings is filed, and no open ideas reach its prompts, so every arm plans the same
work. The grader records the head SHA it graded and closes the piece once it is graded.

## How a step counts

Steps mark their own homework. A session commits and pushes to the piece's branch and
writes `relay/runs/result.json`:

- `done`, with a `summary` and any `decisions`: the crew closes the step and keeps both in its
  block for the sessions after it. The PR is made as a draft as soon as the branch has commits,
  and the crew links it and the spec folder on the piece. It is marked ready at its verdict,
  except a benchmark's.
  Nothing a step writes for other sessions is posted on the PR: its description is the owner's.
- `pending`, with a `note`: the next attempt picks up from the note. Two unfinished attempts
  (a crash or timeout counts) block the step.
- `blocked`, with a `blocker`: the step can't go on as it stands.

QA and the review are done only with `checks`: a verdict on every owner line (`id`, `verdict`,
`evidence`, `note`), the verdict one of `met`, `partly`, `unmet` or `untestable`. The crew keeps
QA's with the commit it gave them on and shows them to the review. On the review's
`"merge": true` the crew merges only when every line is met in the review's checks: a line whose
evidence or note says it was put off ("next pass", "not done", "not shown") counts as unmet, and a
line QA found short of met is met only with `fixed`, a commit on the branch after QA's. Otherwise
the PR goes to the owner with the lines that held it.

A blocked step labels the piece `waiting` and assigns it to the owner, as a verdict that isn't
merge and a proposal ready for its merge do. The owner's reply on the piece unblocks it, goes to the
next session, and starts a run.

## Fix or idea

What a session notices that the owner would have to decide goes under `ideas`, never into code,
and QA's bugs go under `findings`. A builder's note goes in the piece's
`notes.md`, and what a designer could settle is settled. Each idea has a class. A `fix` names
the line it breaks (a design line or its ledger, a piece's Goal, Acceptance criteria or Decided
line, a touch point, or health), has a repro, restores that line without editing design prose, and fits one Ford
build with nothing new. Everything else is an `ask`.

The crew files them:

- A `fix` goes on its milestone's **fixes piece**, "Fixes for M<n>", which the crew opens the first
  time and keeps (`relay:fixes`). It runs after the milestone's other pieces, its spec on Opus low
  and its spec-review on Opus medium, since its findings are settled, each repro becoming a test. A `fix` that comes after the fixes piece has started is an `ask`.
- An `ask` becomes a line on the milestone's one ideas issue, "Ideas from M<n>" (`kind:idea`).
  A spec, whole or QA session's prompt lists the open lines; a designer takes the obvious
  ones into its piece and names them under `took`, and the crew ticks them. A title already
  there is skipped.
- A retro's ideas stay in its angle files. Its proposal ends with `## Ideas`, a line for every
  open idea and `relay:proposed` issue: taken, dropped or kept. When the proposal merges the
  crew closes each issue a taken or dropped line names, the ideas issue and the milestone's
  log.

## The milestone and its retro

A milestone's retro is a `kind:retro` issue, "M<n> retro", opened with the milestone's pieces. It
waits until every other piece in its milestone is closed or paused, the fixes piece included; the
milestone is then built, and the retro's start tags main `m<n>`. The retro runs as a piece does, under the same pacing, from fixed steps (`prompts/retro.md`): the
play check and the ladder, architecture and relay angles; a wait of up to 72 hours for the owner's
notes, a comment on the retro issue, or `/relay retro go`; the game and players angles; the retro;
and the proposal, which ends with a PR for the owner. Merging it closes the retro, and the crew
opens each `### X.` section of `docs/proposals/m<n+1>.md` as a piece, not ready, in milestone
`M<n+1>`, with `#X` in an After line made the issue's number, and then `M<n+1>`'s retro.

## Commands

On a piece's or a retro's issue, from the owner only (`relay-events.yml`):

| Command | Effect |
|---|---|
| `/relay run` | Approve the piece: label it `relay:ready` if it isn't (a proposed issue becomes a piece), and start a crew run now |
| `/relay retry [step]` | Give a blocked step two fresh attempts, and start a run |
| `/relay skip <step>` | Close a step without running it |
| `/relay model <step> <model> [effort] [hold]` | Change an open step's model, effort or hold (`only`, `prefer`, `any`); a new model without a hold drops the old one |
| `/relay pause` / `resume` | Hold the piece, or let it go again |
| `/relay status` | The piece's steps, with their state and spend |
| `/relay retro go` | On a retro: end the wait for notes |

## What a session gets

The crew writes each session's whole prompt and saves it beside the transcript in `runs/`.
Spec and spec-review sessions get the piece and its design files; build sessions get only
their brief, which carries all the design it needs; the review gets no brief, but the piece,
the design files, the diff, the whole spec and the steps table. The pick gets the piece, its design files and each spec's summary, decisions, ideas and diff
stat, as A and B; later steps see the pick's summary in place of the two runs'. QA gets the piece, the
owner's lines, the spec's sections on play and proof, the design files, every earlier step's
summary, `prompts/qa.md` and both of `players/`; the review gets the owner's lines and QA's
verdicts too. A whole session gets the piece, its design files and
`prompts/whole.md`. A spec, whole or QA session also gets the milestone's open ideas. A retro
step gets the retro issue and `prompts/retro.md`, and the game step the owner's notes. Every
session gets the usage windows, `prompts/session.md` and its
kind's prompt, and the earlier steps' summaries and decisions.

Sessions never see the App's key. The crew keeps a fresh installation token in a file that
git's credential helper and a `gh` wrapper read, so a session never outlives its
token. Transcripts are redacted of the crew's secrets and of anything shaped like a GitHub
token before they're written.

## Vendors

A vendor is a CLI a step can run on: Claude (`claude -p`) and Codex (`codex exec`). Each has a
module in `relay/vendors/` of one shape, set out in the head comment of `vendors/index.mjs`: its
command and env, a reader that turns its stream into one record (model, cost, context,
compactions, windows, whether a limit ended it), its usage reading, its install, its models for
each rung, and its secrets. `claude.mjs` and `codex.mjs` are the two; `prices.json` holds Codex's
list prices. Nothing outside `relay/vendors/` knows a vendor's CLI, env or stream. The balance
routes by name only.

A session runs through its vendor's reader. On Claude the windows come from the hook. On Codex
there is no hook: the crew's runner reads the windows from the rollout Codex writes, and stops the
session itself as the 5-hour window passes 85%. Codex's rollout is kept beside the transcript as
`<name>.rollout.jsonl`, redacted.

**Balance.** Each vendor is paced on its own windows: the 5-hour window under 75% (50% for a whole
step), and the week under its share of the week, each on that vendor's own cycle. A vendor whose
usage can't be read isn't chosen.

A step's model names its capability, in Claude's names (a rung) or a vendor's own, and the vendor
it belongs to: Codex for its own names, Claude for a rung. Its **hold** says how firmly it keeps to
that vendor:

| Hold | The step |
|---|---|
| `only` | Runs on its model's vendor, and waits for that vendor's windows or sign-in |
| `prefer` | Runs on its vendor when it has room. Over its line, it waits for it up to six hours from `preferSince` (stamped the first time it waits, cleared when it runs), then runs on the vendor with the most room. A vendor that can't be read isn't waited for |
| `any` | Runs on the vendor with the most room under its weekly line; a tie goes to the one with the lower week |

Off its vendor, a step runs as the matching rung: a Codex model goes back through the ladder to
Claude's names (`codex.mjs`'s `BACK`), a rung forward to Codex's. The hold comes from the piece's
line, steps.json's `hold`, or `/relay model`. Without one, a vendor's own model prefers its
vendor, and a rung takes its role's (`ROLE` in `balance.mjs`):

- spec-review and review prefer the vendor that didn't do the work they judge (below);
- a twinned spec's twin and its pick prefer the spec's vendor, so the pick compares efforts, not
  vendors;
- spec, QA and the retro prefer Claude;
- builds and whole steps run on any.

The crew walks the pieces oldest first and runs the first step a vendor with room can take. A step
waiting on its vendor's window doesn't hold a later piece's step that the other vendor can run, and
`After` lines still hold a piece. The crew stops only when no ready step has a vendor with room,
and a `wait` run sleeps until the first of the windows lifts.

**Cross-review.** A spec-review or review runs on the other vendor from the one that ran most List
$ of the steps it judges (spec-review judges the spec, twin and pick; review judges every step
before it, a whole piece's whole step counting as one). A tie goes to the vendor that ran more of
those steps, then to Claude. `**Review:** same` makes it prefer the judged vendor. A review that
prefers the other vendor and runs on the judged one, after six hours or because the other can't be
read, says `sameVendor: true`, and its PR says so.

**Sign-in.** Codex signs in with `auth.json`, which the `relay` environment holds as
`CODEX_AUTH_JSON`: a sign-in Relay made once on a desktop and uses only here. Before a Codex
session or probe the crew writes it to Codex's home. Codex refreshes its token as it runs, so
after every Codex session or probe, crashed ones too, the crew compares the file with the one it
started from. When it changed, the crew seals it with the environment's public key and writes it
back with `gh secret set CODEX_AUTH_JSON --env relay`, which needs the App's **Environments:
write**. Codex's refresh uses up the stored copy's refresh token, so a refresh that isn't saved is
lost when the job ends and every run after it is signed out. Before its first Codex session or
probe, a run checks that the App holds Environments: write, and a ⚠️ comment on the Relay log
issue says so when it doesn't; a failed write-back gets one too. When Codex can't sign in, whether
the secret is missing or the sign-in is refused, the run logs "Codex sign-in: make a new one for
`CODEX_AUTH_JSON`", says so in a ⚠️ comment, routes everything it can to Claude (a step held
`only` to Codex waits), and the next run tries again. Each warning comes once a run. A Codex session's environment has no
`CODEX_AUTH_JSON`; it reads its `auth.json`.

**Two tokens.** A session gets an installation token narrowed to what a step does: contents,
issues and pull requests write, and actions, checks and statuses read. The crew keeps the App's
full token, which can also write environment secrets, and no session gets it.

## Spend

Each step records its cost at list price (Claude's `total_cost_usd`, or Codex's tokens priced from
`prices.json`; summed across attempts), its minutes, the 5-hour and weekly usage before and after each attempt and the
points it rose by, the context its last turn held as a share of the window, and how many
times it compacted. On a subscription the cost isn't money spent; it makes steps, models and
pieces comparable. List $ is on one footing across both vendors, so it adds up; the points are
each step's own vendor's windows and don't add across vendors. Read List $ to compare, and the
points for spend. Both runs of a twinned spec record their own spend, so the steps table puts
their costs side by side, with how much of each landed. The usage probe reads the whole account, so the owner's own sessions in
the same hours land on Relay's steps. A crashed attempt has no result frame and records no
cost. Usage is read once at each step boundary and rounded.

A step starts only while its vendor's 5-hour window is under 75% (50% for a whole step), and that
vendor's weekly window under its share of the week: day / 7 × 95% on day 1 to 7 of the weekly
cycle. A stop on the windows of every vendor that could take the step starts a `wait` run, which
sleeps until the first window lifts, five hours at most, and starts a crew run, which waits again
if the lift is further off. So a stop costs the window, not the schedule's lateness. The owner's
own sessions share the Claude windows.

Each milestone has one log issue, "Relay log: M<n>". A run that did anything reports there: why
it stopped, each step it ran with a link to the step's issue, and each vendor's two windows, the
week beside the share the day allows.

Before each piece of work the crew fetches `main`, and once the crew's code there differs from
the code it is running, it starts a fresh run and stops.

## The board

The crew updates "Sans Fiat Work", a project on the owner's account, when it can. A GitHub App
can't reach a personal account's project, so the board needs its own token: a classic
personal access token with the `project` scope, stored as `RELAY_BOARD_TOKEN` in the `relay`
environment. Without it, or without the project, the run log says so and everything else
carries on. Sessions never get the token.

The crew sets only the fields that exist, and only to options that exist, each on its own
with Status first, so one that fails doesn't stop the rest:

| Field | Type | Options |
|---|---|---|
| Status | Single select | Ready, Spec, Building, Waiting, Review, Done |
| Step | Single select | spec, spec-review, build, qa, review, whole, retro |
| Vendor | Single select | claude, codex |
| Model | Single select | haiku, sonnet, opus, sol, astra, terra, luna |
| Effort | Single select | low, medium, high |
| Attempts (sessions run), List $, Minutes, Points, 5-hour points, Weekly points, Context (% of the window, last session), Compactions | Number | |
| Waiting on | Text | Set on a piece: "5-hour usage, until 14:20", "weekly usage, until Thu 09:00", "your answer", "your merge" |

The board is for watching. The retro reads the step blocks, which carry the same figures.
Three views are worth making: **Pieces**, a board by Status over `kind:piece`; **Steps**, a
table grouped by parent issue, summing List $ and the points; and **Vendors**, the Steps table
grouped by Vendor, summing List $ and the points. The board's Model is the short name (sol, astra);
the step blocks and the steps table carry the vendor's own (`gpt-6.2-sol`).

## Files

| File | Written by |
|---|---|
| `*.mjs`, tests | Claude Code sessions, by hand |
| `prompts/*.md` | The owner. How the flow works, for the sessions in it (Writing a prompt, below) |
| `players/*.md` | The owner. The player and the judge, for QA, the retro's check and the review |
| `retro/<m>/` | The retro's sessions, on the retro's branch |
| `specs/<n>/` | The piece's sessions, on its branch: the spec, the briefs, `steps.json`, evidence and `notes.md` |
| `runs/` | The crew and sessions: prompts, transcripts, `result.json`. Not committed |

### Writing a prompt

A prompt gives no time: no limit, no expected duration, no minutes per step or section. A
session estimates its own work, and the crew only makes sure it has enough time (its cap is a
safety net, above). When sessions run long or short, the retro changes the guidance on the work,
not a clock. Write a prompt as `.claude/skills/writing-for-agents` says where that skill is in
the repository: steps that end on what makes them done, and no example drawn from the answer a
step should find.

The crew's modules:

| Module | Holds |
|---|---|
| `relay.mjs` | The entry point: the crew's commands and `install`, dispatched to `commands.mjs` and `events.mjs` |
| `base.mjs` | Paths, the owner and the bot, secrets and `redact`, `log`, `sh`, `readRepo`, `sleep` |
| `pace.mjs` | Pacing: `pace`, the stops, the usage report and the usage points |
| `balance.mjs` | Which vendor runs a step: the M6 role (`ROLE`), a step's hold (`holdOf`), `vendorFor`, `walk`, and the readings and the windows line |
| `vendors/index.mjs` | The vendor shape, the `VENDORS` registry and `vendorOf` |
| `vendors/claude.mjs`, `vendors/codex.mjs` | Each vendor: its command, reader, usage, sign-in, install and models |
| `vendors/prices.json` | Codex's list prices per million tokens |
| `steps.mjs` | Piece fields and steps: order, kinds, caps, twins and picks, a step's body and status, `applyResult` |
| `prompt.mjs` | The session's prompt, and the spec and brief it names |
| `bench.mjs` | Benchmarks: the `Base` commit and its branch, the `Build` and `Review` pins, what a benchmark session is told |
| `ideas.mjs` | Ideas and findings: their sorting, the ideas issue, `parseProposal` |
| `github.mjs` | GitHub requests, labels, loading pieces and steps, `saveMeta`, `closeStep` |
| `board.mjs` | The project board: `loadBoard`, `setBoard`, `setStatus` |
| `git.mjs` | Git: checkouts of a piece and a step, `push`, `tidyUp` |
| `session.mjs` | The session runner for any vendor: `runSession`, its reader and the 85% stop for a vendor with no hook, the transcript and its copies, the session's env and token, identity |
| `transitions.mjs` | Piece transitions: start, plan, after a step or pick, the PR, findings and the retro, `runStep` |
| `commands.mjs` | The crew's commands: `run`, `status`, `report`, the deadline, dispatch, `crewCode` |
| `events.mjs` | The owner's comments: `event`, the commands they can give, `unblock`, `closePiece` |

`node relay/usage.mjs` prints each vendor's usage windows, a line each, and `node relay/relay.mjs install`
installs each vendor's CLI.

## Running it

A run starts once a day (`schedule` in `.github/workflows/relay.yml`), whenever a piece or a
retro closes, from Actions → relay → Run workflow, from `/relay run`, `/relay retry`, a reply to
a blocked step or a retro's notes, or when a `wait` run's window resets. One `wait` run waits at a
time. The crew refuses to start a session while the branch
tracks anything under `relay/runs/`. The
`relay` environment holds `RELAY_APP_ID`, `RELAY_APP_KEY`, `CLAUDE_CODE_OAUTH_TOKEN`,
`CODEX_AUTH_JSON` (Codex's sign-in, see Vendors) and, for the board, `RELAY_BOARD_TOKEN`. The App
needs **Environments: write** to write `CODEX_AUTH_JSON` back after a refresh.

Each run installs the latest Claude Code and Codex CLIs, through `node relay/relay.mjs install`,
which `relay.yml` calls. The run log and each step's block say which vendor, version and model a
session ran on. If a session never sends the init frame the crew
reads (the CLI's stream-json changed, or it failed to start), the run stops without counting
an attempt, and the Relay log issue says why.

Not built yet: releases.
