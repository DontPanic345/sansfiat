# #547 QA: whose each clan is, turn by turn, all-AI watched games on the branch (wasm Sim, rules.mjs)

Every clan, every turn from the pick to +200 (+250 medium): its civ before and after the turn end, set beside the
armies (by civ) and scouts standing on its home after the turn. Rerun: `node relay/specs/547/qa/rules.mjs SEED RADIUS TURNS` (small 16, medium 23).

| case | small 2 | small 3 | small 6 | small 9 | medium 8 | medium 9 |
|---|---|---|---|---|---|---|
| sole-unaligned:won | 11 | 3 | 1 | 3 | 4 | 2 |
| sole-unaligned:NOT-WON | 0 | 0 | 0 | 0 | 0 | 0 |
| sole-rival:freed | 12 | 0 | 0 | 1 | 0 | 0 |
| sole-rival:WON-IN-ONE | 0 | 1 | 0 | 0 | 0 | 0 |
| sole-own:stays | 362 | 252 | 653 | 841 | 216 | 866 |
| sole-own:CHANGED | 0 | 0 | 0 | 0 | 0 | 0 |
| shared:none | 2 | 0 | 0 | 0 | 0 | 0 |
| shared:CHANGED | 0 | 0 | 0 | 0 | 0 | 0 |
| no-army:joined | 2 | 1 | 5 | 8 | 0 | 4 |
| no-army:LOST-CIV | 0 | 3 | 0 | 0 | 0 | 0 |
| no-army:SWITCHED | 1 | 0 | 0 | 0 | 0 | 0 |
| land-changed:clan-civ-same | 101 | 36 | 95 | 107 | 16 | 35 |
| land-changed:CLAN-CIV-CHANGED | 9 | 4 | 1 | 2 | 0 | 0 |
| max Standing error (recomputed vs reported) | 1.1e-16 | 2.8e-17 | 2.8e-17 | 2.8e-17 | 0.0e+00 | 0.0e+00 |
| result | limit +200 | limit +200 | limit +200 | limit +200 | limit +250 | limit +250 |

Standing at the end (watched):

- small 2: {'Red': 33.32, 'Blue': 27.55, 'Gold': 4.98} (aligned total 65.8%), clans {'Red': 40, 'Blue': 37, 'Gold': 9}
- small 3: {'Red': 17.29, 'Blue': 9.75, 'Gold': 0} (aligned total 27.0%), clans {'Red': 18, 'Blue': 8, 'Gold': 0}
- small 6: {'Red': 16.31, 'Blue': 10.39, 'Gold': 12.33} (aligned total 39.0%), clans {'Red': 20, 'Blue': 12, 'Gold': 17}
- small 9: {'Red': 9.12, 'Blue': 8.31, 'Gold': 11.76} (aligned total 29.2%), clans {'Red': 14, 'Blue': 13, 'Gold': 14}
- medium 8: {'Red': 11.48, 'Blue': 3.74, 'Gold': 7.22} (aligned total 22.4%), clans {'Red': 29, 'Blue': 12, 'Gold': 17}
- medium 9: {'Red': 5.57, 'Blue': 11.92, 'Gold': 3.85} (aligned total 21.3%), clans {'Red': 11, 'Blue': 23, 'Gold': 10}
