# #560 One word, one meaning: the judge

`sansfiat sweep --judge --json` on `main` (A) and on this branch (B), compared with
`sansfiat judge --compare A B`. No rule changes: every Standing, Doubt, Decisions and Motion
number is the same, and the digests match. What moves is what the judge calls settled, and the
health it now reports.

## Settled

The judge counted a clan as a settled farmer after 10 farming turns in a row (`FIELD_SETTLED`),
a line of its own. It now reads the game's settled state, `Clan.settled` (farming §7.5), before
each turn, and every clan not settled is gathering, where before a gatherer was a clan with no
fields at all.

| Total over the seven maps | A | B |
|---|---|---|
| `fields_vs_control.settled_home_moves_per_100` | 0.4684 | 1.0596 |
| `fields_vs_control.settled_moved_on_per_100` | 0.0016 | 0.0469 |
| `fields_vs_control.gatherer_home_moves_per_100` | 0.2716 | 0.4576 |
| `fields_vs_control.gatherer_moved_on_per_100` | 0.0608 | 0.0510 |
| `towns_vs_control.moves.settled_turns` | 61064 | 76819 |
| `towns_vs_control.moves.settled_town_steps` | 258 | 708 |
| `towns_vs_control.moves.settled_other_moves` | 28 | 106 |

Settled clans are more than the judge's settled farmers: the clan a civ is founded on is settled
from founding, and a settled clan stays settled through a home move and for its turns under the
gathering line. Counted by the game's own state, settled clans move home more than gathering
clans (1.06 against 0.46 per 100 clan-turns), most of it town steps, and move on about as often
(0.047 against 0.051), where the judge's farmers almost never did (0.002).

## Health

The judge now counts the clans' part of health (process §4.1.5), starving and crowding apart
(clans §11.6): `scores.health.starving_turns` and `scores.health.crowding_deaths`.

```
total health: pre-games by centres 7 of 7, panics 0, digest mismatches 0, starving clan-turns 15149, crowding deaths 4582.3
```

98 metrics are only in B: these two on each map and each control.
