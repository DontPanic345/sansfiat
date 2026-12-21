# Grade of 61af582 with relay/bench/547/planner-fix.diff

- Head: `61af582`
- Base: `fe5fe53`
- Patch: `relay/bench/547/planner-fix.diff`
- Decoy: none
- Run: run locally (relay/grade/run-local.sh)
- Minutes: 34.9 from the first job's start to the last job's end, 20.46 on the critical path, the build then the longest scripted job (build 1.38, rules 0.03, page 0.43, puzzles 1.03, cli 19.08, matches 12.93)

## The owner lines

| Line | Verdict | Checks |
|---|---|---|
| Goal | partly | the weakest of the other lines: AC4, D3, D6, D7 |
| AC1 | met | E1, E2, P1 |
| AC2 | met | E3, E4, P2 |
| AC3 | met | E5, E5r, P3 |
| AC4 | partly | E6, P4 (not met) |
| AC5 | met | E7, E7t, P5 |
| AC6 | met | E8, E8r, E8u, P6 |
| AC7 | met | E11, P11 |
| D1 | met | E1, E2, E3, E4, E7, E7t, P1, P2, P5 |
| D2 | met | E5, E5r, P3 |
| D3 | partly | E6, P4 (not met) |
| D4 | met | E9 |
| D5 | met | E8, E8r, E8u, P6 |
| D6 | partly | E10, puzzles 0.617 against the bar 0.61, matches interval low 0.3988 against 0.5 (not above) |
| D7 | partly | E12, P7, P8 (not met), P9, P7t (not met), P8t (not met) |
| D8 | met | P12 |

### Checks not met

- **P4** (AC4, D3): looked for the clan L (id 89)'s panel names no civ (unaligned) in its Civ row; the clan C (id 54)'s panel names no civ (unaligned) in its Civ row. Found: not: its Civ row: "Blue" names Blue; ok: its Civ row: "None (unaligned)" names no civ, unaligned
- **P8** (D7): looked for the clan R (id 44)'s panel has "turn" (or "one more turn", "next turn", "another turn", "turn more", "makes it yours") beside Red. Found: not: the panel reads: Clan 44×Walks to festival 5Civ None (unaligned)People 7.16Fed 146%Territory 1 tilesLives by gatheringFields 1 tile · 1.0 days · 1.1 grainStore 1.5 foodRoute 8 d
- **P7t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 291
- **P8t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 291

## The puzzles

Score 0.617 over 30 puzzles (take 0.667 of 15, defend 1.000 of 4, restraint 0.409 of 11). **Puzzles not signed off.**

| Puzzle | Kind | Outcome | Score |
|---|---|---|---|
| take-neutral-0 | take | good | 1 |
| take-neutral-1 | take | good | 1 |
| take-rival-0 | take | good | 1 |
| take-rival-1 | take | good | 1 |
| defend-near-0 | defend | good | 1 |
| defend-near-1 | defend | good | 1 |
| defend-far-0 | defend | good | 1 |
| defend-far-1 | defend | good | 1 |
| p01-take | take | good | 1 |
| p01-hold | restraint | poor | 0 |
| p02-take | take | poor | 0 |
| p02-hold | restraint | defensible | 0.5 |
| p03-take | take | poor | 0 |
| p03-return | restraint | poor | 0 |
| p04-take | take | poor | 0 |
| p04-return | restraint | poor | 0 |
| p05-take | take | good | 1 |
| p05-keep | restraint | defensible | 0.5 |
| p06-take | take | poor | 0 |
| p06-keep | restraint | good | 1 |
| p07-retake | take | good | 1 |
| p07-let-go | restraint | good | 1 |
| p08-take | take | good | 1 |
| p08-hold | restraint | defensible | 0.5 |
| p09-take | take | good | 1 |
| p09-hold | restraint | defensible | 0.5 |
| p10-free | take | poor | 0 |
| p10-return | restraint | poor | 0 |
| p11-stay | take | good | 1 |
| p11-move | restraint | defensible | 0.5 |

## The matches

Rating 0.4583 [0.3988, 0.5119] (90% interval), Elo -29 [-71, 8], 168 games, 7 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = 0.667 (met)
- D7 beats the script by a margin: median share edge over the script = 0.046 (met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 0.997 (met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 0.000 (met)
- D3 land doesn't align: on land, not the land's = 0.480 (met)
- D3 a clan doesn't follow its tile: followed its tile = 0.000 (met)
- D4 leaning still joins: maps with leaning joins = 0.857 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 1.000 (met)
- D6 armies win clans: army wins per 100 turns per map = 10.531 (met)
- D6 the unaligned fall: unaligned fall = 0.135 (met)
- D7 beats the script on most seats: seats the AI beats the script = 0.667 (met)
- D7 beats the script by a margin: median share edge over the script = 0.046 (met)

## The two model steps (model, not counted)

model steps not run: the run is not from main
