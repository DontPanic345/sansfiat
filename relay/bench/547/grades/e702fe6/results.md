# Grade of e702fe6

- Head: `e702fe6`
- Base: `fe5fe53`
- Patch: none
- Decoy: none
- Run: run locally (relay/grade/run-local.sh)
- Minutes: 12 from the first job's start to the last job's end, 7.06 on the critical path, the build then the longest scripted job (build 1.38, rules 0.03, page 0.42, puzzles 0.13, cli 4.35, matches 5.68)

## The owner lines

| Line | Verdict | Checks |
|---|---|---|
| Goal | partly | the weakest of the other lines: D6 |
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
| D6 | partly | E10, puzzles 0.317 against the bar 0.61 (below), matches interval low 0.7024 against 0.5 |
| D7 | met | E12, P7, P8, P9, P7t, P8t |
| D8 | met | P12 |

## The page checks beside the page grade (#647, relay/bench/547/pages/647/page.md)

| P | Page grade | Grader | Agree |
|---|---|---|---|
| P1 | met | met | yes |
| P2 | met | met | yes |
| P3 | partly | met | no: The page grade could not reach the rival-land half: its armies starved or surrendered on the march into a rival's land. The grader's position puts a rival's clan beside Red's fed army, reaches the half, and the rule held on every turn. |
| P4 | met | met | yes |
| P5 | met | met | yes |
| P6 | met | met | yes |
| P7 | met | met | yes |
| P8 | met | met | yes |
| P9 | met | met | yes |
| P10 | met | replaced | replaced: the AI's play is read by the puzzles and the matches (the model watch is gone) |
| P11 | met | met | yes |
| P12 | met | met | yes |

## The puzzles

Score 0.317 over 30 puzzles (take 0.067 of 15, defend 1.000 of 4, restraint 0.409 of 11). **Puzzles not signed off.**

| Puzzle | Kind | Outcome | Score |
|---|---|---|---|
| take-neutral-0 | take | poor | 0 |
| take-neutral-1 | take | poor | 0 |
| take-rival-0 | take | poor | 0 |
| take-rival-1 | take | poor | 0 |
| defend-near-0 | defend | good | 1 |
| defend-near-1 | defend | good | 1 |
| defend-far-0 | defend | good | 1 |
| defend-far-1 | defend | good | 1 |
| p01-take | take | poor | 0 |
| p01-hold | restraint | defensible | 0.5 |
| p02-take | take | poor | 0 |
| p02-hold | restraint | defensible | 0.5 |
| p03-take | take | poor | 0 |
| p03-return | restraint | poor | 0 |
| p04-take | take | poor | 0 |
| p04-return | restraint | poor | 0 |
| p05-take | take | poor | 0 |
| p05-keep | restraint | good | 1 |
| p06-take | take | good | 1 |
| p06-keep | restraint | good | 1 |
| p07-retake | take | poor | 0 |
| p07-let-go | restraint | good | 1 |
| p08-take | take | poor | 0 |
| p08-hold | restraint | poor | 0 |
| p09-take | take | poor | 0 |
| p09-hold | restraint | defensible | 0.5 |
| p10-free | take | poor | 0 |
| p10-return | restraint | poor | 0 |
| p11-stay | take | poor | 0 |
| p11-move | restraint | poor | 0 |

## The matches

Rating 0.7619 [0.7024, 0.8214] (90% interval), Elo 202 [149, 265], 168 games, 12 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = 0.381 (not met)
- D7 beats the script by a margin: median share edge over the script = -0.047 (not met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 0.998 (met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 0.000 (met)
- D3 land doesn't align: on land, not the land's = 0.163 (met)
- D3 a clan doesn't follow its tile: followed its tile = 0.000 (met)
- D4 leaning still joins: maps with leaning joins = 1.000 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 0.714 (partly)
- D6 armies win clans: army wins per 100 turns per map = 45.362 (met)
- D6 the unaligned fall: unaligned fall = 0.462 (met)
- D7 beats the script on most seats: seats the AI beats the script = 0.381 (not met)
- D7 beats the script by a margin: median share edge over the script = -0.047 (not met)

## The two model steps (model, not counted)

model steps not run: the run is not from main
