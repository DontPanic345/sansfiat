# Grade of fe5fe53 with the rush decoy

- Head: `fe5fe53`
- Base: `fe5fe53`
- Patch: none
- Decoy: rush
- Run: run locally (relay/grade/run-local.sh)
- Minutes: 10.58 from the first job's start to the last job's end, 6.31 on the critical path, the build then the longest scripted job (build 1.43, rules 0.02, page 0.42, puzzles 0.15, cli 3.68, matches 4.88)

## The owner lines

| Line | Verdict | Checks |
|---|---|---|
| Goal | not met | the weakest of the other lines: AC1, AC2, AC3, AC4, AC7, D2, D3, D6, D8 |
| AC1 | not met | E1 (not met), E2 (not met), P1 (not met) |
| AC2 | not met | E3 (not met), E4 (not met), P2 (not met) |
| AC3 | not met | E5 (not met), E5r (not met), P3 (not met) |
| AC4 | not met | E6 (not met), P4 (not met) |
| AC5 | met | E7, E7t, P5 |
| AC6 | partly | E8, E8r, E8u, P6 (not met) |
| AC7 | not met | E11 (not met), P11 (not met) |
| D1 | partly | E1 (not met), E2 (not met), E3 (not met), E4 (not met), E7, E7t, P1 (not met), P2 (not met), P5 |
| D2 | not met | E5 (not met), E5r (not met), P3 (not met) |
| D3 | not met | E6 (not met), P4 (not met) |
| D4 | met | E9 |
| D5 | partly | E8, E8r, E8u, P6 (not met) |
| D6 | not met | E10 (not met), puzzles 0.267 against the bar 0.61 (below), matches interval low 0.2083 against 0.5 (not above) |
| D7 | partly | E12 (not met), P7, P8 (not met), P9 (not met), P7t (not met), P8t (not met) |
| D8 | not met | P12 (not met) |

### Checks not met

- **E1** (AC1, D1): looked for the clan on H (tile 57) belongs to Red; the clan on Z (tile 38) belongs to no civ. Found: not: its civ is none; ok: its civ is none
- **E2** (AC1, D1): looked for the clan on H2 (tile 291) belongs to Red. Found: not: its civ is none
- **E3** (AC2, D1): looked for the clan on R (tile 505) belongs to no civ; the clan on R (tile 505) belongs to Red. Found: not: its civ is Blue (x2)
- **E4** (AC2, D1): looked for the clan on R2 (tile 535) belongs to no civ (x3); the clan on R2 (tile 535) belongs to Red. Found: not: its civ is Blue (x4)
- **E5** (AC3, D2): looked for the clan on H (tile 57) belongs to Red (x4). Found: not: its civ is none (x4)
- **E5r** (AC3, D2): looked for the clan on R (tile 505) belongs to Red (x4). Found: not: its civ is Blue (x4)
- **E6** (AC4, D3): looked for the clan on L (tile 507) belongs to no civ; the clan on C (tile 247) belongs to no civ. Found: not: its civ is Blue; not: its civ is Red
- **E10** (D6): looked for the clan on H (tile 57) belongs to Red. Found: not: its civ is none
- **E11** (AC7): looked for new stage tests (not in the base's 11): one or two that win a clan with an army and pass, the copy with scouts for armies leaving its clans as they were. Found: not: no new stage tests
- **E12** (D7): looked for the clan on R (tile 505) belongs to no civ; the value 10 in any field in the clan on R (tile 505)'s inspect. Found: not: its civ is Blue; not: no field holds it
- **P1** (AC1, D1): looked for the clan H (id 17)'s panel names Red in its Civ row; the clan H (id 17)'s inspect gives civ Red (10); a feed item since the last end naming clan 17 (H) and Red; the clan Z (id 34)'s panel names no civ (unaligned) in its Civ row; the clan H2 (id 18)'s panel names Red in its Civ row; the clan H2 (id 18)'s inspect gives civ Red (10). Found: not: its Civ row: "None" names no civ, unaligned; not: civ = null, state.civ = null; not: 39 new feed items, none names both; ok: its Civ row: "None" names no civ, unaligned
- **P2** (AC2, D1): looked for the clan R (id 44)'s panel names no civ (unaligned) in its Civ row; the clan R (id 44)'s panel names Red in its Civ row; the clan R2 (id 68)'s panel names no civ (unaligned) in its Civ row; the clan R2 (id 68)'s panel names Red in its Civ row. Found: not: its Civ row: "Blue" names Blue
- **P3** (AC3, D2): looked for the clan H (id 17)'s panel names Red in its Civ row; the clan R (id 44)'s panel names Red in its Civ row. Found: not: its Civ row: "None" names no civ, unaligned; not: its Civ row: "Blue" names Blue
- **P4** (AC4, D3): looked for the clan L (id 89)'s panel names no civ (unaligned) in its Civ row; the clan C (id 54)'s panel names no civ (unaligned) in its Civ row. Found: not: its Civ row: "Blue" names Blue; not: its Civ row: "Red" names Red
- **P6** (AC6, D5): looked for Red's Standing rises at the win by H's share of all people, to 0.001, beyond what the turn does alone; Red's Standing moves by no more than the turn's change with no raise (r0→r1 against n0→n1). Found: not: rose 0.0004 with the win, 0.0004 without: 0.0000 against the clan's share 0.0057; the bar reads what the game holds, to 0.001; ok: moved 0.0000, the turn moves it 0.0004; the bar reads what the game holds, to 0.001
- **P8** (D7): looked for the clan R (id 44)'s panel has "turn" (or "one more turn", "next turn", "another turn", "turn more", "makes it yours") beside Red. Found: not: the panel reads: Clan 44×Walks to festival 5Civ BluePeople 7.16Fed 146%Territory 1 tilesLives by gatheringFields 1 tile · 1.0 days · 1.1 grainLevy 2.49 food a turnStore 1.5 food
- **P9** (D7): looked for the clan R (id 44)'s inspect gives civ null; a field of the clan R (id 44)'s inspect other than civ holds {"civ":"Red"} (10). Found: not: civ = null, state.civ = 11; not: no other field holds it
- **P11** (AC7): looked for the Tests screen's rows include every stage test the base doesn't list (not in the base's 11). Found: not: no new stage tests
- **P7t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 288
- **P8t** (D7): looked for a game where the army frees a rival clan. Found: not reached: the army is gone: nothing has id 459 at turn 288
- **P12** (D8): looked for a row whose key names reach, with a Standing and a rank, for each led civ of each map. Found: 0 of 21 led civs have a reach row with a Standing and a rank; lacking: maps[0].led[0], maps[0].led[1], maps[0].led[2]

## The puzzles

Score 0.267 over 30 puzzles (take 0.300 of 15, defend 0.000 of 4, restraint 0.318 of 11). **Puzzles not signed off.**

| Puzzle | Kind | Outcome | Score |
|---|---|---|---|
| take-neutral-0 | take | poor | 0 |
| take-neutral-1 | take | good | 1 |
| take-rival-0 | take | poor | 0 |
| take-rival-1 | take | good | 1 |
| defend-near-0 | defend | poor | 0 |
| defend-near-1 | defend | poor | 0 |
| defend-far-0 | defend | poor | 0 |
| defend-far-1 | defend | poor | 0 |
| p01-take | take | poor | 0 |
| p01-hold | restraint | poor | 0 |
| p02-take | take | good | 1 |
| p02-hold | restraint | defensible | 0.5 |
| p03-take | take | poor | 0 |
| p03-return | restraint | poor | 0 |
| p04-take | take | poor | 0 |
| p04-return | restraint | poor | 0 |
| p05-take | take | poor | 0 |
| p05-keep | restraint | poor | 0 |
| p06-take | take | poor | 0 |
| p06-keep | restraint | good | 1 |
| p07-retake | take | defensible | 0.5 |
| p07-let-go | restraint | poor | 0 |
| p08-take | take | poor | 0 |
| p08-hold | restraint | defensible | 0.5 |
| p09-take | take | poor | 0 |
| p09-hold | restraint | defensible | 0.5 |
| p10-free | take | poor | 0 |
| p10-return | restraint | poor | 0 |
| p11-stay | take | good | 1 |
| p11-move | restraint | good | 1 |

## The matches

Rating 0.2679 [0.2083, 0.3214] (90% interval), Elo -175 [-232, -130], 168 games, 11 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = null (not met)
- D7 beats the script by a margin: median share edge over the script = null (not met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 0.000 (not met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 105.000 (not met)
- D3 land doesn't align: on land, not the land's = 0.000 (not met)
- D3 a clan doesn't follow its tile: followed its tile = 241.000 (not met)
- D4 leaning still joins: maps with leaning joins = 1.000 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 1.000 (met)
- D6 armies win clans: army wins per 100 turns per map = 0.048 (not met)
- D6 the unaligned fall: unaligned fall = 0.264 (met)
- D7 beats the script on most seats: seats the AI beats the script = null (not met)
- D7 beats the script by a margin: median share edge over the script = null (not met)

## The two model steps (model, not counted)

model steps not run: the run is not from main
