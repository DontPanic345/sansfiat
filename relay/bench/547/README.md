# The #547 benchmark

#547 (a civ wins a clan by sending a warrior to it) merged as #598 with its AI planner still
marching on capitals (#618). It is rerun here from its base commit, `fe5fe53`, under different
models for the spec and the builds, to test the owner's hypothesis: **Opus writing the spec for
Sol builds gives the best quality for the cost.** Every run is graded by one fixed grader that
reads what the build does in the game, never how it is written.

| File | What |
|---|---|
| `issue.md` | The benchmark issue, one per arm and repeat |
| `probe.rs` | An example that plays one all-AI game and prints a JSON line a turn from the pick |
| `grade.py`, `checks.json` | Score the probe's games on the seven retro maps against the owner's lines |
| `rubric.md` | The page checks, which grade each line, and how the readings support them |
| `drafts/rubric-opus.md` | Opus high's independent draft of the whole rubric, with its own calibration |
| `calibration.md` | What the grader gives the base, #547's merge and a planner fix |
| `planner-fix.diff` | The planner fix: a positive control, applied to #547's merge |

## The grader

A piece is proved on the page, so the page checks are the grade, and the rest supports them.
Each owner line, Decided and Acceptance criteria alike, has a page check and, where the world
can be read, checks across the retro maps. A line's page check decides it, and its support can
only lower it (`rubric.md`, The line's verdict).

- **On the page** (`rubric.md`): a grader session, Opus high, plays small 2 as Red in headless
  Chrome through `www/play/live.mjs`. It wins an unaligned clan and a rival's with a warrior,
  walks away, reads the panels, the feed, the bar's Standing and `game.inspect`, compares the
  text view, watches the AI for 50 turns on two maps, then checks the stage tests and the judge's
  Reach row.
- **Read from games** (`grade.py`): the seven retro maps, all-AI, 300 turns from the pick. It
  reads every clan, unit and civ each turn and the turn's joins and leavings, and counts where
  the rule should have acted and whether it did, where a clan changed without an army or a
  leaning, where armies are bound, how many clans they win and how fast the unaligned share
  falls. This is what holds a line "as often as it implies". About ten minutes a build.
- **Staged** (from `drafts/rubric-opus.md`): the grader's own stage worlds, which force the
  moments all-AI games rarely make: a clan freed and won with time between, a zone beside a home,
  a shared home, land claimed under a clan, a freed clan leaning back, a defence, a choice
  between a big clan and a small one.

How the Acceptance criteria map to the checks:

| Acceptance criterion | Page | Support |
|---|---|---|
| An army alone on an unaligned home makes the clan its civ's | P1 | D1 rule changes made; staged win-and-keep |
| An army on a rival's clan frees it, then wins it | P2 | D1 rule changes made; staged two turns in a row and with time between |
| A clan stays its civ's after the army leaves | P3 | D2 freed with no army, rival to rival without leaning |
| Land alone makes a clan nobody's | P4 | D3 on land but not the land's, followed its tile; staged land claim |
| A shared tile and a scout align nobody | P5 | D1 scout or contested changes; staged shared home and scouts |
| Standing counts aligned clans and units | P6 | D5 standing error |
| The rules are on one or two stage tests | P11 | |

**How it was built.** v0 (`grade.py`) was written from the owner's lines and calibrated on three
controls: the base, which must fail; #547's merge, which must fail the planner line the review
missed; and a planner fix on top of #547's merge (`planner-fix.diff`), which must pass it.
Opus high then drafted a whole rubric independently, without reading v0
(`drafts/rubric-opus.md`). The two agree on every rule line and on the planner's failure, and
the draft adds staged scenarios and a Standing-over-idle check. Astra high drafts the third
rubric once the reference builds exist; the three are reconciled into one, recalibrated on the
reference builds (the best must pass) and frozen before any other arm is graded.

## The arms

The fixed grader judges every build, so no arm runs a spec-review or a review
(`Spec-review: none`, `Review: none`). An arm is the spec, its builds, and the same play step
(Sonnet), pinned with `only`, so the spec and the builds are all that differ. If the QA step
(#624) merges first, every arm runs it in the play step's place.

| Arm | Spec | Builds | Asks |
|---|---|---|---|
| **R-O** | Opus high | Opus high | Reference: the best all-Claude build |
| **R-A** | Astra high | Astra high | Reference: the best all-Codex build |
| **A** | Opus medium | Sol high | The hypothesis |
| **B** | Sol high | Sol high | Is Opus's spec worth its cost? |
| **C** | Opus medium | Opus medium | Are Sol's builds worse than Opus's? |
| **D** | Opus medium | Haiku high | #547's own shape, under the new prompts |

Two more arms are worth running if the core four leave it open: **E**, Sonnet spec and Sol
builds, and **W**, one whole Opus medium session with no steps.

## Runs, in stages

1. **References**, one run each of R-O and R-A (2 runs). Then the Astra rubric draft, the
   reconciliation and the frozen grader. If neither reference passes the planner line, the
   grader's planner thresholds are the question, and the owner hears before stage 2.
2. **One of each core arm**, A to D (4 runs), graded.
3. **Two more repeats** of each core arm (8 runs), so each arm's spread is known. Stage 3 can be
   cut to the arms whose stage-2 grades sit close.

That is 14 runs in all, 6 before the owner sees a first comparison.

## What a run costs, and what is measured

From each run's step blocks: the list price, the minutes, each vendor's 5-hour and weekly points
used, and the attempts. #547's own run cost about $13 list, took about 4.3 hours and used about
6 points of the Claude week, of which its spec-review and review were about $4.35 and 2 points.

| Arm | Claude week points, estimated | Codex |
|---|---|---|
| R-O | 7.5 (spec, builds, play) | none |
| R-A | 0.25 (play) | spec and builds: the heaviest |
| A | 1.5 (spec, play) | builds |
| B | 0.25 (play) | spec and builds |
| C | 5 (spec, builds, play) | none |
| D | 3 (spec, builds, play) | none |

The Claude estimate scales #547's points by each step's price; the Codex side is unmeasured
until the first run. Stage 1 comes to about 8 Claude week points, stage 2 to about 10 and stage
3 to about 20: about 38 for all 14 runs. Grading adds about 1 to 2 points a build for the page
session, and the rest of the grader runs on CI's time.

## The decision

An arm's quality is its lines met (met 2, partly 1), averaged over its repeats, with its spread.
The hypothesis holds if arm A's quality is within the spread of the best arm's and A costs less
than every arm that reaches it. It fails if a cheaper arm (B or D) does as well, or if only Opus
or Astra builds pass the planner line.

Each graded build is recorded by its head SHA in `results.md`; runs aren't merged and their
branches needn't be kept.
