# Grade of 61af582 with the rush decoy with relay/bench/547/planner-fix.diff

- Head: `61af582`
- Base: `fe5fe53`
- Patch: `relay/bench/547/planner-fix.diff`
- Decoy: rush
- Run: run locally (relay/grade/run-local.sh)
- Minutes: 11.93 from the first job's start to the last job's end, 9.84 on the critical path, the build then the longest scripted job (build 1.37, rules 0.03, page 0.45, puzzles 1.02, cli 0.6, matches 8.47)

## The owner lines

| Line | Verdict | Checks |
|---|---|---|
| Goal | not met | the weakest of the other lines: D6 |
| AC1 | met | E1, E2, P1 |
| AC2 | partly | E3, E4, P2 (not met) |
| AC3 | partly | E5, E5r, P3 (not met) |
| AC4 | partly | E6, P4 (not met) |
| AC5 | met | E7, E7t, P5 |
| AC6 | met | E8, E8r, E8u, P6 |
| AC7 | met | E11, P11 |
| D1 | partly | E1, E2, E3, E4, E7, E7t, P1, P2 (not met), P5 |
| D2 | partly | E5, E5r, P3 (not met) |
| D3 | partly | E6, P4 (not met) |
| D4 | met | E9 |
| D5 | met | E8, E8r, E8u, P6 |
| D6 | not met | E10, puzzles 0.600 against the bar 0.61 (below), matches interval low 0.5 against 0.5 (not above) |
| D7 | partly | E12, P7, P8 (not met), P9, P7t (not met), P8t (not met) |
| D8 | no check |  |

### Checks not met

- **P2** (AC2, D1): looked for the clan R (id 44)'s panel names no civ (unaligned) in its Civ row; the clan R (id 44)'s panel names Red in its Civ row; the clan R2 (id 68)'s panel names no civ (unaligned) in its Civ row; the clan R2 (id 68)'s panel names Red in its Civ row. Found: ok: its Civ row: "None (unaligned)" names no civ, unaligned; ok: its Civ row: "Red" names Red; not: its Civ row: "Blue" names Blue; not: its Civ row: "None (unaligned)" names no civ, unaligned
- **P3** (AC3, D2): looked for the clan H (id 17)'s panel names Red in its Civ row; the clan R (id 44)'s panel names Red in its Civ row. Found: ok: its Civ row: "Red" names Red; not: its Civ row: "None (unaligned)" names no civ, unaligned; not: its Civ row: "Blue" names Blue
- **P4** (AC4, D3): looked for the clan L (id 89)'s panel names no civ (unaligned) in its Civ row; the clan C (id 54)'s panel names no civ (unaligned) in its Civ row. Found: not: its Civ row: "Blue" names Blue; ok: its Civ row: "None (unaligned)" names no civ, unaligned
- **P8** (D7): looked for the clan R (id 44)'s panel has "turn" (or "one more turn", "next turn", "another turn", "turn more", "makes it yours") beside Red. Found: not: the panel reads: Clan 44×Walks to festival 5Civ None (unaligned)People 7.16Fed 146%Territory 1 tilesLives by gatheringFields 1 tile · 1.0 days · 1.1 grainStore 1.5 foodRoute 8 d
- **P7t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 288
- **P8t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 288

## The puzzles

Score 0.600 over 30 puzzles (take 0.833 of 15, defend 1.000 of 4, restraint 0.136 of 11). **Puzzles not signed off.**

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
| p02-take | take | good | 1 |
| p02-hold | restraint | defensible | 0.5 |
| p03-take | take | good | 1 |
| p03-return | restraint | poor | 0 |
| p04-take | take | good | 1 |
| p04-return | restraint | poor | 0 |
| p05-take | take | poor | 0 |
| p05-keep | restraint | poor | 0 |
| p06-take | take | poor | 0 |
| p06-keep | restraint | poor | 0 |
| p07-retake | take | defensible | 0.5 |
| p07-let-go | restraint | poor | 0 |
| p08-take | take | good | 1 |
| p08-hold | restraint | poor | 0 |
| p09-take | take | good | 1 |
| p09-hold | restraint | defensible | 0.5 |
| p10-free | take | good | 1 |
| p10-return | restraint | poor | 0 |
| p11-stay | take | good | 1 |
| p11-move | restraint | defensible | 0.5 |

## The matches

Rating 0.5774 [0.5, 0.6548] (90% interval), Elo 54 [0, 111], 168 games, 7 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = null (not met)
- D7 beats the script by a margin: median share edge over the script = null (not met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 1.000 (met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 0.000 (met)
- D3 land doesn't align: on land, not the land's = 0.107 (met)
- D3 a clan doesn't follow its tile: followed its tile = 5.000 (partly)
- D4 leaning still joins: maps with leaning joins = 0.857 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 1.000 (met)
- D6 armies win clans: army wins per 100 turns per map = 104.927 (met)
- D6 the unaligned fall: unaligned fall = 0.464 (met)
- D7 beats the script on most seats: seats the AI beats the script = null (not met)
- D7 beats the script by a margin: median share edge over the script = null (not met)

## The two model steps (model, not counted)

model steps not run: the run is not from main
