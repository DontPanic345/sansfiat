# The #547 benchmark

#547 (a civ wins a clan by sending a warrior to it) merged as #598 with its AI planner still
marching on capitals (#618). It is rerun here from its base commit, `fe5fe53`, under different
top-tier designers and two builders, to test the owner's hypothesis: **Opus writing the spec for
Sol builds gives the best quality for the cost.** Every run is graded by one fixed grader that
reads what the build does in the game, never how it is written.

| File | What |
|---|---|
| `issue.md` | The benchmark issues: the spec, build and whole runs |
| `ask-astra.md` | The piece that has Astra high draft its rubric on Relay |
| `probe.rs` | An example that plays one all-AI game and prints a JSON line a turn from the pick |
| `grade.py`, `checks.json` | Score the probe's games on the seven retro maps against the owner's lines |
| `rubric.md` | The page checks, which grade each line, and how the readings support them |
| `rival.rs` | D7's games: one seat led by the arm's planner, or by it with a scripted player's clan choices |
| `stages.py`, `stages.rs` | The staged trials: eight mirrored worlds where the AI chooses which clan to take and which to defend |
| `grade-page.md` | The page session's prompt: one Opus high session runs the page checks on one head |
| `code-review.md` | The blind code review of each build's AI, with its reviewer's prompt |
| `judge-moments.md` | How the AI's decisions are judged blind at moments with a real choice, and the judge's prompt |
| `drafts/rubric-opus.md` | Opus high's independent draft of the whole rubric, with its own calibration |
| `drafts/rubric-astra.md` | Astra high's, written on Relay from the issue (`ask-astra.md`) |
| `results.md` | Each graded run: its head, its lines, its cost and its sessions' context |
| `calibration.md` | What the grader gives the base, #547's merge and a planner fix |
| `planner-fix.diff` | The planner fix: a positive control, applied to #547's merge |

## The grader

**The `grade` workflow grades each head** (`relay/grade/README.md`): one run builds the head, checks every
owner line by script (engine rules, page checks in headless Chrome, 30 decision puzzles, matches against the
base commit's planner), reads `grade.py` and D7 as supporting numbers, and has a model do only two things,
a blind code review and a look at the page's screenshots, both reported apart and not counted. It replaces
the page session (`grade-page.md`), the model watch of the AI (P10) and the judged moments
(`judge-moments.md`). The text below is how the checks were first drawn; the workflow is what grades.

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
- **Strategy**: the owner's line asks for clever strategic decisions and leaves "clever" open,
  so two measures rank the arms on it beside the AI line's floor. D7 (`grade.py`, `rival.rs`)
  plays every seat of the seven maps twice, led by the arm's planner and by the planner with a
  scripted player's clan choices (the nearest clan, never defending one), 200 turns from the
  pick, and asks on how many seats the arm's own choices end with more of the Standing. It runs
  on a script. The judged moments (`judge-moments.md`) take twelve moments from small 2 and
  medium 8 where an army had a real choice, and an Opus high session rates each move good,
  defensible or poor against what it could have done, with the arm's name hidden.
- **Staged** (`stages.py`, `stages.rs`, from both drafts): eight mirrored worlds where the arm's
  AI chooses, four between a home of 9 and a home of 3 to take, four where a rival marches on
  one of two of its homes. A scripted run of each world sets its deadline. The page checks force
  the rule's rare moments themselves: a clan freed and won with time between, a zone beside a
  home, two armies on one home, land claimed out to a clan.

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
Opus high, a Claude Code session on this branch, then drafted a whole rubric independently,
without reading v0 (`drafts/rubric-opus.md`). The two agree on every rule line and on the
planner's failure, and the draft adds staged scenarios and a Standing-over-idle check. Astra
high drafts the third on Relay, from the issue's lines on the base commit, without reading
either (`ask-astra.md`). The three are reconciled into one, recalibrated on the three controls,
and frozen before the first arm runs. No reference build is needed: the rubric comes from the
issue's lines, and the controls show it tells a pass from a fail.

## The arms

One stage. Only top-tier models design: Opus medium and Astra medium each write one spec and
stop. Each spec is then built by Sonnet and by Sol, at low, medium and high effort, every build
step on that model and effort. The builders share the spec, so the designers' comparison stays
clean. Opus, Astra, Sonnet and Sol also each do the whole piece in one `whole` session at
medium, so each builder is seen with and without a top-tier plan. Opus also builds its own spec
at medium, so Sol and Sonnet are measured against a top-tier builder on the same plan. No run has a spec-review, QA
or a review: the fixed grader judges every build.

| Run | Designer | Builder | Runs |
|---|---|---|---|
| Spec O, Spec A | Opus medium, Astra medium | none: the spec only | 2 |
| O-Sonnet, O-Sol | Opus's spec | Sonnet, Sol at low, medium, high | 6 |
| O-Opus | Opus's spec | Opus medium | 1 |
| A-Sonnet, A-Sol | Astra's spec | Sonnet, Sol at low, medium, high | 6 |
| W-O, W-A, W-Sonnet, W-Sol | each model alone, medium | its own (`Build` pins any builds it plans) | 4 |

That is 19 runs, one each, and 17 graded heads. Repeats cost more than they tell.

The comparisons it answers:

- **Plan:** Sonnet's and Sol's whole runs against the same model building Opus's or Astra's
  spec: what a top-tier plan adds to each builder.
- **Designer:** Opus's spec against Astra's, each built six ways.
- **Builder:** Sonnet against Sol, effort by effort, on the same spec: where one stops gaining;
  and both against Opus building its own spec, the top-tier builder the hypothesis would replace.
- **Shape:** Opus's and Astra's stepped pieces against their own whole runs.

## The order

1. Astra's rubric draft (`ask-astra.md`), then the reconciliation and the frozen grader.
2. The two spec runs.
3. The thirteen build runs, once their spec has ended, and the four whole runs.
4. Each head graded as it ends.

Relay paces every run on its vendor's windows; when one runs low, the runs wait for it.

## What a run costs, and what is measured

From each run's step blocks: the list price, the minutes, each vendor's 5-hour and weekly points,
the attempts, and each session's peak context and compactions. Relay records context and
compactions for both vendors: Claude's from its stream, Codex's from its rollout file.

The estimate scales #547's own run (#598): its Opus medium spec cost $2.57 and 1 weekly point,
its four builds $5.63, and its whole run about $13 for 6 points, so about $2.20 a Claude weekly
point. High effort costs about 1.5 times medium and low about 0.7 times. Sonnet is 0.6 times
Opus's price, Sol 0.4 times and Astra 1.6 times. A build run on Opus medium is about $12, and a
whole run about 1.6 times a stepped one.

| Runs | Claude, list $ | Claude weekly points | Codex, list $ |
|---|---|---|---|
| Astra's rubric draft | none | none | about $5 |
| Spec O, Spec A | about $3 | about 1 | about $4 |
| 6 Sonnet builds | about $47 | about 21 | none |
| 6 Sol builds | none | none | about $32 |
| O-Opus | about $12 | about 5 | none |
| W-O, W-Sonnet | about $24 | about 11 | none |
| W-A, W-Sol | none | none | about $30 |
| **All 19 runs** | **about $86** | **about 38** | **about $71** |

Grading adds a page session for each of the 17 heads, about 1 to 2 Claude weekly points each,
so 17 to 32 points, a judge session for each head's twelve moments, about 1 point each, so
about 17 more, and a code review session for each head, about 1 point each, so about 17 more; the readings and D7 run on a script. Codex's weekly points are measured on the
first runs: Relay reads the Codex windows but no run has measured a whole piece on them yet.

## The decision

Each run is graded line by line (met 2, partly 1, not met 0), and the AI line (D6) is reported on
its own beside the total, with the strategy measures (D7 and the judged moments' score) beside it.
The hypothesis holds if Opus's spec built by Sol meets as many lines, and the AI line and the
strategy measures as well, as the best run, and costs less than every run that does. It fails if
Sonnet builds of the same spec do as well for less, if Astra's spec does better under the same
builders, if Sol's whole run does as well without Opus's plan, if Sol's build of Opus's spec falls
short of Opus's own, or if only a whole run passes the AI line.

Each graded head is recorded by its SHA in `results.md`, with each line's verdict, the AI line,
the list price, the weekly points, the minutes, the attempts and each session's peak context and
compactions, and which session wrote each rubric draft, on which model and effort. Runs aren't
merged and their branches needn't be kept.
