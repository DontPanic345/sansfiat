# Grade of 61af582 with relay/bench/547/planner-fix.diff

- Head: `61af582c4f0accd0bb96d8c144a270b3e7f99747`
- Base: `fe5fe53`
- Patch: `relay/bench/547/planner-fix.diff`
- Decoy: none
- Run: https://github.com/DontPanic345/sansfiat/actions/runs/53216502140
- Minutes: 13.09 from the first job's start to the last job's end, 14.21 on the critical path, the build then the longest scripted job (plan 0.17, build 2.38, matches 11.83, review 0, rules 0.23, cli 10.25, page 0.88, puzzles 0.87, look 0, results 0.16)

**Not graded: cli (the part's job gave nothing).**

## The owner lines

| Line | Verdict | Checks |
|---|---|---|
| Goal | not met | the weakest of the other lines: D6 |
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
| D6 | not met | E10, puzzles 0.559 against the bar 0.6, the floor 1.000 against 0.75 (below), matches interval low 0.4643 against 0.5 (not above) |
| D7 | partly | E12, P7, P8 (not met), P9 |
| D8 | no check |  |

### Checks not met

- **P4** (AC4, D3): looked for the clan L (id 89)'s panel names no civ (unaligned) in its Civ row; the clan C (id 54)'s panel names no civ (unaligned) in its Civ row. Found: not: its Civ row: "Blue" names Blue; ok: its Civ row: "None (unaligned)" names no civ, unaligned
- **P8** (D7): looked for the clan R (id 44)'s panel has "turn" (or "one more turn", "next turn", "another turn", "turn more", "makes it yours") beside Red. Found: not: the panel reads: Clan 44×Walks to festival 5Civ None (unaligned)People 7.16Fed 146%Territory 1 tilesLives by gatheringFields 1 tile · 1.0 days · 1.1 grainStore 1.5 foodRoute 8 d

## The puzzles

Score 0.559 over 17 puzzles (take 0.692 of 13, defend 1.000 of 4, restraint 0.563 of 8). **Puzzles not signed off.**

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
| p04-take | take | poor | 0 |
| p05-take | take | good | 1 |
| p05-keep | restraint | defensible | 0.5 |
| p06-keep | restraint | good | 1 |
| p07-retake | take | good | 1 |
| p07-let-go | restraint | good | 1 |
| p08-take | take | good | 1 |
| p08-hold | restraint | defensible | 0.5 |
| p09-take | take | good | 1 |
| p09-hold | restraint | defensible | 0.5 |
| p10-free | take | poor | 0 |
| p11-move | restraint | defensible | 0.5 |

## The matches

Rating 0.5595 [0.4643, 0.6607] (90% interval), Elo 42 [-25, 116], 168 games, 6 of 84 pairs tied.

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
