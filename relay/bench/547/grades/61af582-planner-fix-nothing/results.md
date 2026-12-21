# Grade of 61af582 with the nothing decoy with relay/bench/547/planner-fix.diff

- Head: `61af582`
- Base: `fe5fe53`
- Patch: `relay/bench/547/planner-fix.diff`
- Decoy: nothing
- Run: run locally (relay/grade/run-local.sh)
- Minutes: 11.23 from the first job's start to the last job's end, 6 on the critical path, the build then the longest scripted job (build 1.38, rules 0.03, page 0.43, puzzles 0.7, cli 4.07, matches 4.62)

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
| D6 | not met | E10 (not met), puzzles 0.150 against the bar 0.61 (below), matches interval low 0.1071 against 0.5 (not above) |
| D7 | partly | E12, P7, P8 (not met), P9, P7t (not met), P8t (not met) |
| D8 | met | P12 |

### Checks not met

- **E10** (D6): looked for the clan on H (tile 57) belongs to Red. Found: not: its civ is none
- **P8** (D7): looked for the clan R (id 44)'s panel has "turn" (or "one more turn", "next turn", "another turn", "turn more", "makes it yours") beside Red. Found: not: the panel reads: Clan 44×Walks to festival 5Civ None (unaligned)People 7.16Fed 146%Territory 1 tilesLives by gatheringFields 1 tile · 1.0 days · 1.1 grainStore 1.5 foodRoute 8 d
- **P7t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 288
- **P8t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 288

## The puzzles

Score 0.150 over 30 puzzles (take 0.067 of 15, defend 0.000 of 4, restraint 0.318 of 11). **Puzzles not signed off.**

| Puzzle | Kind | Outcome | Score |
|---|---|---|---|
| take-neutral-0 | take | poor | 0 |
| take-neutral-1 | take | poor | 0 |
| take-rival-0 | take | poor | 0 |
| take-rival-1 | take | poor | 0 |
| defend-near-0 | defend | poor | 0 |
| defend-near-1 | defend | poor | 0 |
| defend-far-0 | defend | poor | 0 |
| defend-far-1 | defend | poor | 0 |
| p01-take | take | poor | 0 |
| p01-hold | restraint | defensible | 0.5 |
| p02-take | take | poor | 0 |
| p02-hold | restraint | poor | 0 |
| p03-take | take | poor | 0 |
| p03-return | restraint | poor | 0 |
| p04-take | take | poor | 0 |
| p04-return | restraint | poor | 0 |
| p05-take | take | poor | 0 |
| p05-keep | restraint | good | 1 |
| p06-take | take | poor | 0 |
| p06-keep | restraint | good | 1 |
| p07-retake | take | poor | 0 |
| p07-let-go | restraint | good | 1 |
| p08-take | take | poor | 0 |
| p08-hold | restraint | poor | 0 |
| p09-take | take | poor | 0 |
| p09-hold | restraint | poor | 0 |
| p10-free | take | poor | 0 |
| p10-return | restraint | poor | 0 |
| p11-stay | take | good | 1 |
| p11-move | restraint | poor | 0 |

## The matches

Rating 0.1548 [0.1071, 0.2083] (90% interval), Elo -295 [-368, -232], 168 games, 10 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = null (not met)
- D7 beats the script by a margin: median share edge over the script = null (not met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 0.000 (not met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 0.000 (met)
- D3 land doesn't align: on land, not the land's = 0.059 (met)
- D3 a clan doesn't follow its tile: followed its tile = 0.000 (met)
- D4 leaning still joins: maps with leaning joins = 1.000 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 0.000 (not met)
- D6 armies win clans: army wins per 100 turns per map = 0.000 (not met)
- D6 the unaligned fall: unaligned fall = 0.048 (not met)
- D7 beats the script on most seats: seats the AI beats the script = null (not met)
- D7 beats the script by a margin: median share edge over the script = null (not met)

## The two model steps (model, not counted)

model steps not run: the run is not from main
