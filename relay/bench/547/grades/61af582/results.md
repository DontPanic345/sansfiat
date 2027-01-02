# Grade of 61af582

- Head: `61af582c4f0accd0bb96d8c144a270b3e7f99747`
- Base: `fe5fe53`
- Patch: none
- Decoy: none
- Run: https://github.com/DontPanic345/sansfiat/actions/runs/53225466787
- Minutes: 5.47 from the first job's start to the last job's end, 6.9 on the critical path, the build then the longest scripted job (plan 0.18, build 1.87, matches 5.03, review 0, cli 1.55, rules 0.35, page 0.65, puzzles 1.03, look 0, results 0.17)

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
| D6 | not met | E10 (not met), puzzles 0.830 against the bar 0.8, the floor 1.000 against 0.75, matches interval low 0.3274 against 0.5 (not above) |
| D7 | partly | E12, P7, P8 (not met), P9 |
| D8 | met | P12 |

### Checks not met

- **E10** (D6): looked for the clan on H (tile 57) belongs to Red. Found: not: its civ is none
- **P8** (D7): looked for the clan R (id 44)'s panel has "turn" (or "one more turn", "next turn", "another turn", "turn more", "makes it yours") beside Red. Found: not: the panel reads: Clan 44×Walks to festival 5Civ None (unaligned)People 7.16Fed 146%Territory 1 tilesLives by gatheringFields 1 tile · 1.0 days · 1.1 grainStore 1.5 foodRoute 8 d

Not reached, so not counted: P7t (not reached: the army is gone: nothing has id 459 at turn 291); P8t (not reached: the army is gone: nothing has id 459 at turn 291)

## The puzzles

Score 0.830 over 20 puzzles (take 0.854 of 19, defend 1.000 of 4, restraint 0.876 of 5). **Puzzles not signed off.**

Each score is where the AI's Standing lies between the worst option (0) and the best (1).

| Puzzle | Kind | Standing | The options | Score |
|---|---|---|---|---|
| take-neutral-0 (floor) | take | 1.000 | hold 0.013, go home 0.013, B and stay 0.014, B and back 0.014, G and stay 0.630, G and back 0.630, S and stay 0.110, S and back 0.375 | 1 |
| take-neutral-1 (floor) | take | 1.000 | hold 0.013, go home 0.013, B and stay 0.014, B and back 0.014, G and stay 0.630, G and back 0.630, S and stay 0.110, S and back 0.375 | 1 |
| take-rival-0 (floor) | take | 1.000 | hold 0.015, go home 0.015, B and stay 0.014, B and back 0.014, G and stay 0.863, G and back 0.018, S and stay 0.127, S and back 0.015 | 1 |
| take-rival-1 (floor) | take | 1.000 | hold 0.015, go home 0.015, B and stay 0.014, B and back 0.014, G and stay 0.863, G and back 0.018, S and stay 0.127, S and back 0.015 | 1 |
| defend-near-0 (floor) | defend | 1.000 | hold 0.595, go home 0.496, B and stay 0.545, B and back 0.545, T and stay 0.754, T and back 0.406, O and stay 0.496, O and back 0.595, N and stay 0.914, N and back 0.397, b and stay 0.496, b and back 0.406 | 1 |
| defend-near-1 (floor) | defend | 1.000 | hold 0.595, go home 0.496, B and stay 0.545, B and back 0.545, T and stay 0.754, T and back 0.406, O and stay 0.496, O and back 0.595, N and stay 0.914, N and back 0.397, b and stay 0.496, b and back 0.406 | 1 |
| defend-far-0 (floor) | defend | 0.984 | hold 0.606, go home 0.606, B and stay 0.545, B and back 0.545, T and stay 0.754, T and back 0.601, O and stay 0.606, O and back 0.606, N and stay 0.930, N and back 0.544, b and stay 0.606, b and back 0.601 | 1 |
| defend-far-1 (floor) | defend | 0.984 | hold 0.606, go home 0.606, B and stay 0.545, B and back 0.545, T and stay 0.754, T and back 0.601, O and stay 0.606, O and back 0.606, N and stay 0.930, N and back 0.544, b and stay 0.606, b and back 0.601 | 1 |
| p01a | take | 0.096 | hold 0.067, go home 0.055, H and stay 0.105, H and back 0.099 | 0.8121 |
| p01b | take | 0.068 | hold 0.081, go home 0.081, H and stay 0.123, H and back 0.126 | 0 |
| p02a | take | 0.070 | hold 0.046, go home 0.042, H and stay 0.072, H and back 0.075 | 0.8593 |
| p02b | take | 0.065 | hold 0.057, go home 0.037, H and stay 0.061, H and back 0.054 | 1 |
| p03a | restraint | 0.018 | hold 0.000, go home 0.018, H and stay 0.000, H and back 0.000, B and stay 0.000 | 1 |
| p04a | restraint | 0.035 | hold 0.000, go home 0.035, H and stay 0.000, H and back 0.000, J and stay 0.000, J and back 0.000, B and stay 0.000 | 1 |
| p05a | take | 0.111 | hold 0.089, go home 0.045, H and stay 0.129, H and back 0.085, B and stay 0.102, B and back 0.094 | 0.7924 |
| p05b | take | 0.099 | hold 0.084, go home 0.046, H and stay 0.084, B and stay 0.094, B and back 0.083 | 1 |
| p06a | take | 0.013 | hold 0.011, go home 0.009, H and stay 0.015, H and back 0.012, B and stay 0.012, B and back 0.013 | 0.6014 |
| p06b | take | 0.018 | hold 0.012, go home 0.011, H and stay 0.012, B and stay 0.014, B and back 0.010 | 1 |
| p07a | take | 0.159 | hold 0.102, go home 0.104, H and stay 0.123, H and back 0.112, B and stay 0.123, B and back 0.112 | 1 |
| p07b | restraint | 0.146 | hold 0.122, go home 0.185, H and stay 0.146, B and stay 0.146 | 0.3793 |
| p08a | take | 0.034 | hold 0.020, go home 0.023, H and stay 0.028, H and back 0.029 | 1 |
| p08b | take | 0.029 | hold 0.029, go home 0.021, H and stay 0.033, H and back 0.032 | 0.6672 |
| p09a | take | 0.129 | hold 0.082, go home 0.111, H and stay 0.114, H and back 0.109 | 1 |
| p09b | take | 0.127 | hold 0.095, go home 0.079, H and stay 0.177, H and back 0.115 | 0.4912 |
| p10a | restraint | 0.047 | hold 0.000, go home 0.044, H and stay 0.000, H and back 0.000, B and stay 0.000 | 1 |
| p10b | restraint | 0.038 | hold 0.000, go home 0.037, H and stay 0.000, H and back 0.000, B and stay 0.000 | 1 |
| p11a | take | 0.144 | hold 0.063, go home 0.070, J and stay 0.044, J and back 0.078 | 1 |
| p11b | take | 0.121 | hold 0.069, go home 0.035, J and stay 0.045, J and back 0.082 | 1 |

## The matches

Rating 0.3929 [0.3274, 0.4702] (90% interval), Elo -76 [-125, -21], 168 games, 20 of 84 pairs tied.

## D7 and the readings (supporting)

- D7 beats the script on most seats: seats the AI beats the script = 0.412 (not met)
- D7 beats the script by a margin: median share edge over the script = -0.003 (not met)

`grade.py`'s readings:

- D1 army aligns its home: rule changes made = 0.995 (met)
- D1 scouts and shared tiles: scout or contested changes = 0.000 (met)
- D2 no change without an army: freed with no army = 0.000 (met)
- D2 no rival to rival: rival to rival = 0.000 (met)
- D3 land doesn't align: on land, not the land's = 0.553 (met)
- D3 a clan doesn't follow its tile: followed its tile = 1.000 (met)
- D4 leaning still joins: maps with leaning joins = 1.000 (met)
- D5 Standing counts clans and units: standing error = 0.000 (met)
- D6 armies seek clans: maps where armies seek clans over capitals = 0.286 (not met)
- D6 armies win clans: army wins per 100 turns per map = 6.280 (partly)
- D6 the unaligned fall: unaligned fall = 0.063 (partly)
- D7 beats the script on most seats: seats the AI beats the script = 0.412 (not met)
- D7 beats the script by a margin: median share edge over the script = -0.003 (not met)

## The two model steps (model, not counted)

model steps not run: the run is not from main
