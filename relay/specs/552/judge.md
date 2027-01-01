# #552 judge (build-1): a report

One `sansfiat sweep --judge --json` on build-1 (seven retro maps, every civ on the AI), against main's in `relay/specs/551/review-sweep.json.gz`, by `sansfiat judge --compare`. Neither run carries floors, so the floors are #550's (`relay/specs/550/judge.md`), as #551 read them. A floor of 0 comes from one null run and is weak.

| Score | Main | build-1 | Change | Floor |
|---|---:|---:|---:|---:|
| Standing, aligned share at +200 | 46.55% | 46.04% | -0.51 | 0.94 |
| Standing, leader at +200 | 27.11% | 27.11% | +0.01 | 0.06 |
| Doubt, lead changes | 27 | 24 | -3 | 0 |
| Doubt, swings | 30 | 33 | +3 | 0 |
| Doubt, spread at +200 | 23.36% | 23.37% | +0.01 | 0.98 |
| Decisions, AI orders per 100 turns | 128.1 | 130.8 | +2.659 | 10.6 |
| Decisions, levers repeated | 6.19 | 6.143 | -0.04762 | - |
| Motion, clans changing hands | 677 | 694 | +17 | 3 |
| Motion, people changing hands | 4762 | 4697 | -64.22 | 93 |
| Motion, land changing hands | 2104 | 2118 | +14 | 162 |
| Armies, camps lost | 10 | 9 | -1 | 2 |
| Armies, warriors starved | 144 | 139 | -5 | - |
| Fight, taken | 22 | 16 | -6 | - |
| Economy, store mean | 20.52 | 20.86 | +0.336 | - |
| Health, panics | 0 | 0 | +0 | 0 |
| Health, digest mismatches | 0 | 0 | +0 | 0 |

## Past a floor

- Lead changes 27 to 24 (floor 0): falls.
- Swings 30 to 33 and clans changing hands 677 to 694: rise.
- Standing, orders, people, land and camps lost are within their floors.

The likely cause of the fall in lead changes: a gift now comes from each store by the clans there, so which civ a visiting clan leans to differs from main's from early on, and every later turn with it. No number was tuned for it.

The AI sets its gift more often (`setGift` 2.03 to 2.68 per 100 turns): it now sees clans at its settlements' markets too.

# The review's verdict: not shown

The sweep above still stands: no commit since build-1 moves the digest. It is every civ on the AI, where the piece's page changes play no part.

| Played on the page | Before | Now | AI control's Standing | Idle |
|---|---|---|---:|---:|
| small 61288, Gold | 57.4 orders per 100, 4 levers | 115.8, 8 levers | 13.6% against 23.6% played | - |
| small 2, Red | 101.0, 3 levers (#338); 16.4, 2 (M5) | 230.5, 5 levers | 33.1% against 61.8% played | falls at +41 |
| medium 9, Red | none | 91.0, 7 levers | 10.9% against 20.5% played | - |

Decisions rise on both maps that have an earlier play. The rise isn't shown to be this piece's: the earlier games predate #547, which made a march
the way to win a clan, and marches and raises are 157 of small 2's 189 orders. Nobody played main as a control. On the AI, lead changes fall 27 to
24 past a floor of 0 that rests on one null run.
