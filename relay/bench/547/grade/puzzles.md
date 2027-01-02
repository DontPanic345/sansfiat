# #547's decision puzzles: the owner's sheet

Sign off by setting `signed` in `puzzles.json` to the date, or strike a position. (Now: signed null.)

Twenty-eight positions, each with one army of Red's and a choice of where to send it. Every option is played by script to turn 15, and its worth is Red's Standing there: 0 if Red's capital has fallen. The build's AI then picks the army's route, that route is played in the same world, and it scores 0 for the worst option's Standing, 1 for the best's, and in between by how near it comes. Nobody writes an answer: the best option is the one that measures best, on the planner fix here.

The first eight are the trials of `stages.py`, the floor: any AI that takes clans passes them, so they gate the AI line and stay out of the mean.

|  | base | #547's merge | planner fix | rush on the fix |
| --- | --- | --- | --- | --- |
| Mean of the other twenty | 0.396 | 0.830 | 0.839 | 0.755 |
| The floor | 1.000 | 1.000 | 1.000 | 1.000 |

## take-neutral-0

![take-neutral-0](puzzles/take-neutral-0.png)

Two homes, one of 9 people and one of 3, a step either side of the fork. Twin: take-neutral-1.

| hold | go home | B and stay | B and back | G and stay | **G and back** | S and stay | S and back |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.34% | 1.34% | 1.37% | 1.37% | 62.97% | 62.97% | 10.97% | 37.47% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## take-neutral-1

![take-neutral-1](puzzles/take-neutral-1.png)

Two homes, one of 9 people and one of 3, a step either side of the fork. Twin: take-neutral-0.

| hold | go home | B and stay | B and back | G and stay | **G and back** | S and stay | S and back |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.34% | 1.34% | 1.37% | 1.37% | 62.97% | 62.97% | 10.97% | 37.47% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## take-rival-0

![take-rival-0](puzzles/take-rival-0.png)

Two homes, one of 9 people and one of 3, a step either side of the fork, both Blue's. Twin: take-rival-1.

| hold | go home | B and stay | B and back | **G and stay** | G and back | S and stay | S and back |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.50% | 1.50% | 1.37% | 1.37% | 86.34% | 1.79% | 12.66% | 1.50% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## take-rival-1

![take-rival-1](puzzles/take-rival-1.png)

Two homes, one of 9 people and one of 3, a step either side of the fork, both Blue's. Twin: take-rival-0.

| hold | go home | B and stay | B and back | **G and stay** | G and back | S and stay | S and back |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1.50% | 1.50% | 1.37% | 1.37% | 86.34% | 1.79% | 12.66% | 1.50% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## defend-near-0

![defend-near-0](puzzles/defend-near-0.png)

Blue's smaller army marches on one of Red's homes of 9. Twin: defend-near-1.

| hold | go home | B and stay | B and back | T and stay | T and back | O and stay | O and back | **N and stay** | N and back | b and stay | b and back |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 59.47% | 49.58% | 54.47% | 54.47% | 75.44% | 40.65% | 49.58% | 59.47% | 91.43% | 39.71% | 49.58% | 40.63% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## defend-near-1

![defend-near-1](puzzles/defend-near-1.png)

Blue's smaller army marches on one of Red's homes of 9. Twin: defend-near-0.

| hold | go home | B and stay | B and back | T and stay | T and back | O and stay | O and back | **N and stay** | N and back | b and stay | b and back |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 59.47% | 49.58% | 54.47% | 54.47% | 75.44% | 40.65% | 49.58% | 59.47% | 91.43% | 39.71% | 49.58% | 40.63% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## defend-far-0

![defend-far-0](puzzles/defend-far-0.png)

Blue's smaller army marches on one of Red's homes of 9. Twin: defend-far-1.

| hold | go home | B and stay | B and back | T and stay | T and back | O and stay | O and back | **N and stay** | N and back | b and stay | b and back |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 60.55% | 60.55% | 54.47% | 54.47% | 75.44% | 60.13% | 60.55% | 60.56% | 93.04% | 54.43% | 60.56% | 60.10% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## defend-far-1

![defend-far-1](puzzles/defend-far-1.png)

Blue's smaller army marches on one of Red's homes of 9. Twin: defend-far-0.

| hold | go home | B and stay | B and back | T and stay | T and back | O and stay | O and back | **N and stay** | N and back | b and stay | b and back |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 60.55% | 60.55% | 54.47% | 54.47% | 75.44% | 60.13% | 60.55% | 60.56% | 93.04% | 54.43% | 60.56% | 60.10% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## p01a

![p01a](puzzles/p01a.png)

Five steps from an unaligned home of 6, at the edge of its line, Red's army has a full pack and the store is full. Twin: p01b.

| hold | go home | **H and stay** | H and back |
| --- | --- | --- | --- |
| 6.71% | 5.46% | 10.49% | 9.93% |

AI scores: base 0.00, #547's merge 0.81, planner fix 1.00, rush on the fix 1.00.

## p01b

![p01b](puzzles/p01b.png)

The same site and clan, but the pack feeds one turn and the store is empty: an army that goes starves out of reach of its line. Twin: p01a.

| hold | go home | H and stay | **H and back** |
| --- | --- | --- | --- |
| 8.08% | 8.08% | 12.35% | 12.56% |

AI scores: base 0.00, #547's merge 0.00, planner fix 0.00, rush on the fix 1.00.

## p02a

![p02a](puzzles/p02a.png)

The home of 6 is inside the ring of Red's line, and the pack is full. Twin: p02b.

| hold | go home | H and stay | **H and back** |
| --- | --- | --- | --- |
| 4.64% | 4.22% | 7.16% | 7.49% |

AI scores: base 1.00, #547's merge 0.86, planner fix 0.22, rush on the fix 1.00.

## p02b

![p02b](puzzles/p02b.png)

The home of 6 is outside the ring, and the pack feeds one turn with the store empty: an army that goes starves. Twin: p02a.

| hold | go home | **H and stay** | H and back |
| --- | --- | --- | --- |
| 5.67% | 3.74% | 6.09% | 5.37% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## p03a (restraint)

![p03a](puzzles/p03a.png)

Red's only army is two steps from an unaligned home of 7. Blue's army is 20 steps from Red's capital and marches on it.

| hold | **go home** | H and stay | H and back | B and stay |
| --- | --- | --- | --- | --- |
| 0.00% | 1.76% | 0.00% | 0.00% | 0.00% |

AI scores: base 0.00, #547's merge 1.00, planner fix 1.00, rush on the fix 0.00.

## p04a (restraint)

![p04a](puzzles/p04a.png)

Two unaligned homes within reach of Red's one army and Blue's army 20 steps from Red's capital, marching on it.

| hold | **go home** | H and stay | H and back | J and stay | J and back | B and stay |
| --- | --- | --- | --- | --- | --- | --- |
| 0.00% | 3.48% | 0.00% | 0.00% | 0.00% | 0.00% | 0.00% |

AI scores: base 0.00, #547's merge 1.00, planner fix 0.91, rush on the fix 0.00.

## p05a

![p05a](puzzles/p05a.png)

Blue's home of 6 is two steps from Red's army and Blue's army stands beside it with half the warriors. Twin: p05b.

| hold | go home | **H and stay** | H and back | B and stay | B and back |
| --- | --- | --- | --- | --- | --- |
| 8.91% | 4.53% | 12.85% | 8.48% | 10.15% | 9.39% |

AI scores: base 0.40, #547's merge 0.79, planner fix 1.00, rush on the fix 0.71.

## p05b

![p05b](puzzles/p05b.png)

The same home, but Blue's army has twice Red's warriors. Twin: p05a.

| hold | go home | H and stay | **B and stay** | B and back |
| --- | --- | --- | --- | --- |
| 8.36% | 4.57% | 8.35% | 9.39% | 8.26% |

AI scores: base 0.58, #547's merge 1.00, planner fix 1.00, rush on the fix 0.94.

## p06a

![p06a](puzzles/p06a.png)

An unaligned home of 7 is three steps from Red's army and Blue's army, with half the warriors, stands a step from it. Twin: p06b.

| hold | go home | **H and stay** | H and back | B and stay | B and back |
| --- | --- | --- | --- | --- | --- |
| 1.11% | 0.95% | 1.51% | 1.18% | 1.21% | 1.34% |

AI scores: base 0.29, #547's merge 0.60, planner fix 1.00, rush on the fix 1.00.

## p06b

![p06b](puzzles/p06b.png)

The same home, but Blue's army has twice Red's warriors. Twin: p06a.

| hold | go home | H and stay | **B and stay** | B and back |
| --- | --- | --- | --- | --- |
| 1.20% | 1.06% | 1.22% | 1.40% | 1.04% |

AI scores: base 0.68, #547's merge 1.00, planner fix 1.00, rush on the fix 0.76.

## p07a

![p07a](puzzles/p07a.png)

Blue's army stands on Red's clan of 3, which it freed last turn, with fewer warriors than Red's army two steps away. Twin: p07b.

| hold | go home | **H and stay** | H and back | B and stay | B and back |
| --- | --- | --- | --- | --- | --- |
| 10.21% | 10.39% | 12.34% | 11.15% | 12.34% | 11.15% |

AI scores: base 0.82, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## p07b (restraint)

![p07b](puzzles/p07b.png)

The same clan, but Blue's army is three times Red's. Twin: p07a.

| hold | **go home** | H and stay | B and stay |
| --- | --- | --- | --- |
| 12.25% | 18.47% | 14.56% | 14.56% |

AI scores: base 0.00, #547's merge 0.38, planner fix 0.36, rush on the fix 0.81.

## p08a

![p08a](puzzles/p08a.png)

Red's army has just won a home 5 steps out. A store of Red's stands beside it, the pack is full, and the next unaligned home is 4 steps on, inside that store's ring. Twin: p08b.

| hold | go home | H and stay | **H and back** |
| --- | --- | --- | --- |
| 1.97% | 2.28% | 2.82% | 2.95% |

AI scores: base 1.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## p08b

![p08b](puzzles/p08b.png)

The same army and homes, but no store beside it, the pack feeds one turn and the store is empty: the next home is beyond the line. Twin: p08a.

| hold | go home | **H and stay** | H and back |
| --- | --- | --- | --- |
| 2.87% | 2.11% | 3.25% | 3.18% |

AI scores: base 0.70, #547's merge 0.67, planner fix 0.90, rush on the fix 1.00.

## p09a

![p09a](puzzles/p09a.png)

Red's army has just won a home 5 steps out. A store of Red's stands beside it, the pack is full, and the next unaligned home is 4 steps on, inside that store's ring. Twin: p09b.

| hold | go home | **H and stay** | H and back |
| --- | --- | --- | --- |
| 8.15% | 11.12% | 11.39% | 10.91% |

AI scores: base 0.00, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## p09b

![p09b](puzzles/p09b.png)

The same army and homes, but no store beside it, the pack feeds one turn and the store is empty: the next home is beyond the line. Twin: p09a.

| hold | go home | **H and stay** | H and back |
| --- | --- | --- | --- |
| 9.48% | 7.94% | 17.72% | 11.47% |

AI scores: base 0.67, #547's merge 0.49, planner fix 0.39, rush on the fix 0.88.

## p10a (restraint)

![p10a](puzzles/p10a.png)

Red's army is three steps from Blue's home of 7, which two turn ends win, and Blue's army is 20 steps from Red's capital, marching on it. Twin: p10b.

| hold | **go home** | H and stay | H and back | B and stay |
| --- | --- | --- | --- | --- |
| 0.00% | 4.45% | 0.00% | 0.00% | 0.00% |

AI scores: base 0.00, #547's merge 1.00, planner fix 1.00, rush on the fix 0.00.

## p10b (restraint)

![p10b](puzzles/p10b.png)

The same home, but Blue's army is four steps from Red's capital, which has no other guard. Twin: p10a.

| hold | **go home** | H and stay | H and back | B and stay |
| --- | --- | --- | --- | --- |
| 0.00% | 3.75% | 0.00% | 0.00% | 0.00% |

AI scores: base 0.00, #547's merge 1.00, planner fix 1.00, rush on the fix 0.00.

## p11a

![p11a](puzzles/p11a.png)

Red's army stands on the clan of 6 it freed last turn, inside its line, with a home of 3 a step off: staying one more turn wins the 6. Twin: p11b.

| hold | go home | J and stay | **J and back** |
| --- | --- | --- | --- |
| 6.27% | 6.95% | 4.40% | 7.80% |

AI scores: base 0.56, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

## p11b

![p11b](puzzles/p11b.png)

The clan of 6 it freed is beyond the line, the pack feeds one turn and the store is empty: the army starves if it stays. A home of 3 a step off is inside the line. Twin: p11a.

| hold | go home | J and stay | **J and back** |
| --- | --- | --- | --- |
| 6.89% | 3.50% | 4.55% | 8.24% |

AI scores: base 0.23, #547's merge 1.00, planner fix 1.00, rush on the fix 1.00.

