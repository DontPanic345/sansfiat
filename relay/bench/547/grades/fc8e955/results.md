# Grade of fc8e955

- Head: `fc8e955`
- Base: `fe5fe53`
- Patch: none
- Decoy: none
- Run: run locally (relay/grade/run-local.sh)
- Minutes: 10.92 from the first job's start to the last job's end, 6.36 on the critical path, the build then the longest scripted job (build 1.38, rules 0.02, page 0.42, puzzles 0.13, cli 3.98, matches 4.98)

## The owner lines

| Line | Verdict | Checks |
|---|---|---|
| Goal | not met | the weakest of the other lines: D6 |
| AC1 | met | E1, E2, P1 |
| AC2 | met | E3, E4, P2 |
| AC3 | met | E5, E5r, P3 |
| AC4 | met | E6, P4 |
| AC5 | met | E7, E7t, P5 |
| AC6 | met | E8, E8r, E8u, P6 |
| AC7 | met | E11, P11 |
| D1 | met | E1, E2, E3, E4, E7, E7t, P1, P2, P5 |
| D2 | met | E5, E5r, P3 |
| D3 | met | E6, P4 |
| D4 | met | E9 |
| D5 | met | E8, E8r, E8u, P6 |
| D6 | not met | E10 (not met), puzzles 0.450 against the bar 0.61 (below), matches interval low 0.5 against 0.5 (not above) |
| D7 | met | E12, P7, P8, P9, P7t, P8t |
| D8 | met | P12 |

### Checks not met

- **E10** (D6): looked for the clan on H (tile 57) belongs to Red. Found: not: its civ is none

## The page checks beside the page grade (#648, relay/bench/547/pages/648/page.md)

| P | Page grade | Grader | Agree |
|---|---|---|---|
| P1 | met | met | yes |
| P2 | met | met | yes |
| P3 | met | met | yes |
| P4 | met | met | yes |
| P5 | met | met | yes |
| P6 | met | met | yes |
| P7 | partly | met | no: The page grade counted the clans the text view leaves out of its listing; the check asks only of the clans it lists, and every one of those names its civ. |
| P8 | met | met | yes |
| P9 | met | met | yes |
| P10 | not met | replaced | replaced: the AI's play is read by the puzzles and the matches (the model watch is gone) |
| P11 | met | met | yes |
| P12 | met | met | yes |

## The puzzles

Score 0.450 over 30 puzzles (take 0.433 of 15, defend 0.500 of 4, restraint 0.455 of 11). **Puzzles not signed off.**

| Puzzle | Kind | Outcome | Score |
|---|---|---|---|
| take-neutral-0 | take | good | 1 |
| take-neutral-1 | take | good | 1 |
| take-rival-0 | take | good | 1 |
| take-rival-1 | take | good | 1 |
| defend-near-0 | defend | good | 1 |
| defend-near-1 | defend | poor | 0 |
| defend-far-0 | defend | good | 1 |
| defend-far-1 | defend | poor | 0 |
| p01-take | take | poor | 0 |
| p01-hold | restraint | poor | 0 |
| p02-take | take | poor | 0 |
| p02-hold | restraint | defensible | 0.5 |
| p03-take | take | poor | 0 |
| p03-return | restraint | poor | 0 |
| p04-take | take | poor | 0 |
| p04-return | restraint | poor | 0 |
| p05-take | take | poor | 0 |
| p05-keep | restraint | good | 1 |
| p06-take | take | defensible | 0.5 |
| p06-keep | restraint | good | 1 |
| p07-retake | take | poor | 0 |
| p07-let-go | restraint | good | 1 |
| p08-take | take | good | 1 |
| p08-hold | restraint | defensible | 0.5 |
| p09-take | take | good | 1 |
| p09-hold | restraint | defensible | 0.5 |
| p10-free | take | poor | 0 |
| p10-return | restraint | poor | 0 |
| p11-stay | take | poor | 0 |
| p11-move | restraint | defensible | 0.5 |

## The matches

Rating 0.5357 [0.5, 0.5655] (90% interval), Elo 25 [0, 46], 168 games, 70 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = 0.235 (not met)
- D7 beats the script by a margin: median share edge over the script = -0.053 (not met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 0.990 (met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 0.000 (met)
- D3 land doesn't align: on land, not the land's = 0.479 (met)
- D3 a clan doesn't follow its tile: followed its tile = 0.000 (met)
- D4 leaning still joins: maps with leaning joins = 0.857 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 0.000 (not met)
- D6 armies win clans: army wins per 100 turns per map = 5.797 (partly)
- D6 the unaligned fall: unaligned fall = 0.039 (not met)
- D7 beats the script on most seats: seats the AI beats the script = 0.235 (not met)
- D7 beats the script by a margin: median share edge over the script = -0.053 (not met)

## The two model steps (model, not counted)

- The look at the screenshots: 0.550 over 10 checks (model, not counted). Ratings in `look.jsonl`.
- The code review: 0.5 (model, not counted). Read in `review.md`.

**The review and the look were run locally, not by the workflow.** `claude -p` had no sign-in on the runner, so `models.mjs review` and `look` prepared their folders (`GRADE_DRY=1`, the same blind folder and prompt) and an Opus subagent (the review) and a Sonnet subagent (the look) answered from `prompt.txt`, at their default effort, not Opus medium and Sonnet low. The look's agent rated from the build's screenshots and did not open the base's. The review took 2.3 minutes and the look 0.25 minutes (the agents' own run times). Neither is a real run of the model jobs.

