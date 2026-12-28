# Seven retro maps

The benchmark base uses the engine measured in `relay/specs/546/judge-wear.json.gz`. The #701 release sweep completed on all seven maps. These readings come from the archived whole run (GitHub Actions 52216473459).

| Measure | Base | #701 |
|---|---:|---:|
| Mean top Standing at +200 | 25.72% | 16.22% |
| Mean aligned Standing at +200 | 40.49% | 31.40% |
| Lead changes, watched games | 9 | 26 |
| Mean final Standing, planner-led | 9.96% | 10.64% |
| Mean final Standing, idle | 5.54% | 6.71% |
| Planner finishes ahead of idle | 13/21 | 20/21 |
| Planner wins | 6/21 | 7/21 |
| Pre-games ending by centres | 7/7 | 7/7 |
| Panics / digest mismatches | 0 / 0 | 0 / 0 |

The archive retains this complete example from the 21 civ rows. Each place is read at that game's end.

| Map and civ | Piece | Watched AI | Idle | Reach |
|---|---:|---:|---:|---:|
| Small 2, Red (#453) | 23.54%, 1st | 20.83%, 2nd | 16.90%, 1st | 16.64%, 2nd |

The Reach player raised and claimed through turn +200. The full sweep JSON was temporary on the earlier runner.
