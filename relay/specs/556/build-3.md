# #556 build-3 (kiln): the balance, and the board for two vendors

Read `relay/specs/556/spec.md` (its Decisions are yours to keep), `docs/proposals/m6-relay.md`
§6.3, §6.4 and §6.6, `relay/specs/556/control.md`, the earlier steps' summaries and `notes.md`,
`relay/vendors/`, `relay/balance.mjs` (build-1's stub), `relay/pace.mjs`, `relay/commands.mjs`
(`runSteps`, `status`, `run`), `relay/steps.mjs` (`nextWork`, `pieceAction`, `pieceField`,
`stepsTable`, `holdReason`), `relay/events.mjs` and `relay/board.mjs`. Keep the clay's shape.
Where it doesn't hold, make the smallest fix that works and record it as a decision.

## What you build

**`relay/balance.mjs`** grows from the stub. Pure functions, each tested, then the wiring.

- **The windows of both.** `readings()` reads each vendor's usage: `{ claude: u, codex: u }`,
  a vendor that isn't signed in or can't be read left out with a log line.
- **Pace per vendor.** `pace()` as now, per vendor's reading on its own cycle: the 5-hour window
  under 75% (50% for a whole step) and the week under day / 7 × 95%. A vendor with room is one
  whose verdict is ok for the step's stop.
- **The M6 role rule**, one constant: spec, spec-twin, spec-pick, play and every retro step
  run on Claude; build and whole steps balance; spec-review and review cross.
- **`vendorFor(piece, step, readings, now)`** → `{ vendor, why }`, or `{ wait, until, why }`:
  1. A vendor not signed in or not read is never chosen. With only Claude left, everything runs
     on Claude, cross-reviews included (`sameVendor`).
  2. A step whose block says `pinned` (from `/relay vendor`) runs on its vendor.
  3. The piece's `**Vendor:** claude|codex` pins every step but spec-review and review.
  4. Role "claude" runs on Claude.
  5. A **crossing** step (spec-review, review) runs on the other vendor from the one that ran
     the most List $ of the steps it judges (spec-review: spec, spec-twin, spec-pick; review:
     every step before it), unless the piece says `**Review:** same`, which keeps it on that
     vendor. When the other vendor has no room, it waits from the block's `crossSince` (stamped
     the first time) up to six hours, then runs on a vendor with room with `sameVendor: true`.
  6. A **balancing** step runs on the vendor with room with the most room under its weekly line
     (`weeklyLimit − weekly`); a tie (equal to the whole percent) goes to the lower `weekly`.
  7. A step whose vendor has no room waits, until that vendor's verdict lifts.
- **`runSteps`** walks the pieces oldest first, as now, holding to `After` lines and holds, and
  runs the first step that `vendorFor` gives a vendor. A step that waits on a window doesn't stop
  the walk; a step that waits on the owner already doesn't. When no step can run, the run stops
  with a budget stop naming each vendor's verdict, and the `wait` run is dispatched to the
  earliest `until` among the waiting steps (a window lifting, or a review's six hours ending).
  `nextWork` stays the first step of the oldest ready piece for callers that want one; the walk
  is a new function beside it (`readyWork(pieces)`, every piece's next action, oldest first).
  The usage read after a step paces the next, for the vendor that ran it; the other vendor's
  reading is kept from the start of the run unless it is over an hour old.
- **A review's block** records `judged` (the vendor its rule crossed from), `sameVendor` when it
  fell back, and, when it finishes, the `merge` it gave. The review's prompt gets one line when
  `sameVendor` is set: it ran on the same vendor as the work, because the other was over its line
  for six hours or couldn't sign in, and the PR says so. Put that line in `prompt.mjs` beside the
  step's other facts.
- **`/relay vendor <step> <claude|codex>`** sets an open step's `vendor` and `pinned: true` and
  the board's Vendor; `/relay vendor <step> auto` unpins it. `HELP` lists it.
- **`holdReason`** holds a piece whose `**Vendor:**` line names neither vendor, saying so.
- **`status`** prints each vendor's pacing and the vendor the next step would go to.

**The board and the log** (`board.mjs`, `transitions.mjs`, `commands.mjs`, `steps.mjs`):

- At each attempt's start the step's board row gets `Vendor` and `Model` (what ran:
  `models(rung).board`); at its end, `List $` (Claude's `total_cost_usd` or Codex's priced
  tokens: already the record's `cost`), and `5-hour points` and `Weekly points` from its own
  vendor's readings before and after.
- `stepsTable` gains a Vendor column, and its Model shows what ran where the block has `ran`.
- The run log gives both vendors' windows, each week beside its day's share: `claude: 5-hour
  55%, week 60% of the 67.9% day 5 allows; codex: …`, and a vendor not read says why.
- The board's fields that don't exist are skipped, as now: Vendor and the Model options sol and
  astra arrive with the owner's §6.9 step 3.

## Tests

In `relay/vendors.test.mjs` or a new `relay/balance.test.mjs` (`relay.test.mjs` is over 600
lines), each pure and in under a second, with readings made up in the test:

- Each of the seven rules above, including: a build to the vendor with more room; a tie to the
  lower week; a spec on Claude while Claude has room and Codex more; a spec-review on Codex
  after a Claude spec; a review after Codex-heavy builds on Claude; `**Review:** same`; the six
  hours (waits at five, runs `sameVendor` at seven); `**Vendor:** codex` pinning a build but not
  the review; `/relay vendor` pinning and `auto` unpinning; a twin and its pick on the spec's
  vendor; a whole step against its 50% stop; Codex not signed in sending everything to Claude.
- The walk: an older piece's spec waiting on Claude's window doesn't stop a younger piece's build
  running on Codex; on Claude alone at 60%, an older piece's whole step (50% stop) waits while a
  younger piece's build (75% stop) runs; an `After` line still holds; both vendors over their lines stop the run with
  the earliest `until`.
- `parseCommand`/the vendor command; the run log's two-vendor line; `stepsTable`'s Vendor column.

## Done

The tests pass, `node relay/relay.mjs` prints its usage and exits 2, no module is over 600 lines
(split `commands.mjs` or `steps.mjs` into a new module by seam if either would pass it).
Write `relay/specs/556/balance.md`: a table of the routing cases the tests cover, a row each,
with the readings and the vendor chosen, for the review and the retro to read. Commit and push.
No engine file changes, so don't run `engine/check.sh`.

## What the words rely on

Build-4 describes the balance, cross-review, the commands, the piece lines and the board as you
leave them: say in your summary any rule that ended up different from this brief.
