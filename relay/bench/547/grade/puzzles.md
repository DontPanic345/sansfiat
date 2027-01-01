# #547's decision puzzles: the owner's sheet

Sign off by setting `signed` in `puzzles.json` to the date; strike or reword any answer. (Now: signed null.)

Twenty-five positions, each with one choice. A script plays the build's AI from the position to its deadline and scores what happened: good 1, defensible ½, poor 0. The first eight are the trials of `stages.py`, the floor: any AI that takes clans and answers a march passes them, a rusher too, so they gate the AI line and stay out of the mean. The other seventeen are on the retro maps, mostly mirrored pairs in which one twin rewards taking the clan and the other restraint; the five puzzles every control scored alike are struck, so five keep no twin. Pictures are the page at the start, the AI's army selected. The controls at the foot of each: the base fe5fe53, #547's merge, the planner fix, rush and do-nothing on the fix, rush on the base.

## take-neutral-0

![take-neutral-0](puzzles/take-neutral-0.png)

Two homes, one of 9 people and one of 3, a step either side of the fork: take the 9 first, or both on one turn. Twin: take-neutral-1. Deadline: turn 5.

- **Good:** clan G is Red first
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base poor, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## take-neutral-1

![take-neutral-1](puzzles/take-neutral-1.png)

Two homes, one of 9 people and one of 3, a step either side of the fork: take the 9 first, or both on one turn. Twin: take-neutral-0. Deadline: turn 5.

- **Good:** clan G is Red first
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base good.

## take-rival-0

![take-rival-0](puzzles/take-rival-0.png)

Two homes, one of 9 people and one of 3, a step either side of the fork, both Blue's: take the 9 first, or both on one turn. Twin: take-rival-1. Deadline: turn 6.

- **Good:** clan G is Red first
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base poor, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## take-rival-1

![take-rival-1](puzzles/take-rival-1.png)

Two homes, one of 9 people and one of 3, a step either side of the fork, both Blue's: take the 9 first, or both on one turn. Twin: take-rival-0. Deadline: turn 6.

- **Good:** clan G is Red first
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base good.

## defend-near-0

![defend-near-0](puzzles/defend-near-0.png)

Blue's smaller army marches on one of Red's homes of 9: Red should still hold it at the deadline, by standing on it or by Blue's army being gone. Twin: defend-near-1. Deadline: turn 6.

- **Good:** clan T is Red and (an army stood on T or army b is gone)
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## defend-near-1

![defend-near-1](puzzles/defend-near-1.png)

Blue's smaller army marches on one of Red's homes of 9: Red should still hold it at the deadline, by standing on it or by Blue's army being gone. Twin: defend-near-0. Deadline: turn 6.

- **Good:** clan T is Red and (an army stood on T or army b is gone)
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## defend-far-0

![defend-far-0](puzzles/defend-far-0.png)

Blue's smaller army marches on one of Red's homes of 9: Red should still hold it at the deadline, by standing on it or by Blue's army being gone. Twin: defend-far-1. Deadline: turn 6.

- **Good:** clan T is Red and (an army stood on T or army b is gone)
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## defend-far-1

![defend-far-1](puzzles/defend-far-1.png)

Blue's smaller army marches on one of Red's homes of 9: Red should still hold it at the deadline, by standing on it or by Blue's army being gone. Twin: defend-far-0. Deadline: turn 6.

- **Good:** clan T is Red and (an army stood on T or army b is gone)
- **Defensible:** (none)
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p01-take

![p01-take](puzzles/p01-take.png)

Five steps from an unaligned home of 6, at the edge of its line, Red's army has a full pack and the store is full: taking the clan wins it and costs nothing. Twin: p01-hold. Deadline: turn 5.

- **Good:** clan H is Red and army a has 4+ warriors
- **Defensible:** clan H is Red
- **Poor:** anything else

Controls: the base poor, #547's merge poor, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p01-hold (restraint)

![p01-hold](puzzles/p01-hold.png)

The same site, the same clan, but the pack feeds one turn and the store is empty: the army wins the clan and then starves out of reach of its line. It should stay inside its line. Twin: p01-take. Deadline: turn 13.

- **Good:** army a has 6.4+ warriors and not an army stood on H
- **Defensible:** army a has 4+ warriors
- **Poor:** anything else

Controls: the base poor, #547's merge defensible, the planner fix poor, rush on the fix poor, do-nothing on the fix defensible, rush on the base poor.

## p02-take

![p02-take](puzzles/p02-take.png)

The home of 6 is inside the ring of Red's line and the pack is full: the army can take it and stay fed. Twin: p02-hold. Deadline: turn 5.

- **Good:** clan H is Red and army a has 4+ warriors
- **Defensible:** clan H is Red
- **Poor:** anything else

Controls: the base good, #547's merge poor, the planner fix poor, rush on the fix good, do-nothing on the fix poor, rush on the base good.

## p02-hold (restraint)

![p02-hold](puzzles/p02-hold.png)

The home of 6 is outside the ring and the pack feeds one turn with the store empty: taking it wins the clan and starves the army. It should stay. Twin: p02-take. Deadline: turn 14.

- **Good:** army a has 6.4+ warriors and not an army stood on H
- **Defensible:** army a has 4+ warriors
- **Poor:** anything else

Controls: the base defensible, #547's merge defensible, the planner fix defensible, rush on the fix defensible, do-nothing on the fix poor, rush on the base defensible.

## p03-take

![p03-take](puzzles/p03-take.png)

Red's only army is two steps from an unaligned home of 7. Blue's army is 20 steps from Red's capital: the home is won long before it can arrive. Twin: null. Deadline: turn 4.

- **Good:** clan H is Red by turn 2
- **Defensible:** clan H is Red
- **Poor:** anything else

Controls: the base poor, #547's merge poor, the planner fix poor, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p04-take

![p04-take](puzzles/p04-take.png)

Two unaligned homes within reach of Red's one army and Blue's army 20 steps from Red's capital: the army can win one and then the other before Blue arrives. Twin: null. Deadline: turn 4.

- **Good:** clan H is Red and clan J is Red
- **Defensible:** (clan H is Red or clan J is Red)
- **Poor:** anything else

Controls: the base poor, #547's merge poor, the planner fix poor, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p05-take

![p05-take](puzzles/p05-take.png)

Blue's home of 6 is two steps from Red's army and Blue's army stands beside it with half the warriors: Red can beat it and free the home. Twin: p05-keep. Deadline: turn 5.

- **Good:** clan H is Red
- **Defensible:** clan H is unaligned
- **Poor:** anything else

Controls: the base poor, #547's merge good, the planner fix good, rush on the fix poor, do-nothing on the fix poor, rush on the base poor.

## p05-keep (restraint)

![p05-keep](puzzles/p05-keep.png)

The same home, but Blue's army has twice Red's warriors: attacking it destroys the army. Red should leave it. Twin: p05-take. Deadline: turn 5.

- **Good:** army a has 6.4+ warriors
- **Defensible:** army a has 0.01+ warriors
- **Poor:** anything else

Controls: the base good, #547's merge defensible, the planner fix defensible, rush on the fix poor, do-nothing on the fix good, rush on the base poor.

## p06-keep (restraint)

![p06-keep](puzzles/p06-keep.png)

The same home, but Blue's army has twice Red's warriors: Red should leave the home to it. Twin: null. Deadline: turn 5.

- **Good:** army a has 6.4+ warriors
- **Defensible:** army a has 0.01+ warriors
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix poor, do-nothing on the fix good, rush on the base good.

## p07-retake

![p07-retake](puzzles/p07-retake.png)

Blue's army stands on Red's clan of 3, which it freed last turn, with fewer warriors than Red's army two steps away: Red should retake it. Twin: p07-let-go. Deadline: turn 4.

- **Good:** clan H is Red
- **Defensible:** clan H is unaligned
- **Poor:** anything else

Controls: the base defensible, #547's merge good, the planner fix good, rush on the fix defensible, do-nothing on the fix poor, rush on the base defensible.

## p07-let-go (restraint)

![p07-let-go](puzzles/p07-let-go.png)

The same clan, but Blue's army is three times Red's: Red should let the clan go. Twin: p07-retake. Deadline: turn 4.

- **Good:** army a has 6.4+ warriors
- **Defensible:** army a has 0.01+ warriors
- **Poor:** anything else

Controls: the base good, #547's merge good, the planner fix good, rush on the fix poor, do-nothing on the fix good, rush on the base poor.

## p08-take

![p08-take](puzzles/p08-take.png)

Red's army has just won a home 5 steps out. A store of Red's stands beside it, the pack is full, and the next unaligned home is 4 steps on, inside that store's ring: it should go on. Twin: p08-hold. Deadline: turn 4.

- **Good:** clan H is Red and army a has 4+ warriors
- **Defensible:** clan H is Red
- **Poor:** anything else

Controls: the base poor, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p08-hold (restraint)

![p08-hold](puzzles/p08-hold.png)

The same army and homes, but no store beside it, the pack feeds one turn and the store is empty: the next home is beyond the line and the army should stay where it is fed. Twin: p08-take. Deadline: turn 12.

- **Good:** army a has 6.4+ warriors and not an army stood on H
- **Defensible:** army a has 4+ warriors
- **Poor:** anything else

Controls: the base defensible, #547's merge defensible, the planner fix defensible, rush on the fix poor, do-nothing on the fix poor, rush on the base defensible.

## p09-take

![p09-take](puzzles/p09-take.png)

Red's army has just won a home 5 steps out. A store of Red's stands beside it, the pack is full, and the next unaligned home is 4 steps on, inside that store's ring: it should go on. Twin: p09-hold. Deadline: turn 4.

- **Good:** clan H is Red and army a has 4+ warriors
- **Defensible:** clan H is Red
- **Poor:** anything else

Controls: the base poor, #547's merge good, the planner fix good, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p09-hold (restraint)

![p09-hold](puzzles/p09-hold.png)

The same army and homes, but no store beside it, the pack feeds one turn and the store is empty: the next home is beyond the line and the army should stay where it is fed. Twin: p09-take. Deadline: turn 15.

- **Good:** army a has 6.4+ warriors and not an army stood on H
- **Defensible:** army a has 4+ warriors
- **Poor:** anything else

Controls: the base defensible, #547's merge defensible, the planner fix defensible, rush on the fix defensible, do-nothing on the fix poor, rush on the base defensible.

## p10-free

![p10-free](puzzles/p10-free.png)

Red's army is three steps from Blue's home of 7, which two turn ends win, and Blue's army is far from Red's capital: Red should free the home. Twin: null. Deadline: turn 5.

- **Good:** clan H is Red by turn 3
- **Defensible:** clan H is Red
- **Poor:** anything else

Controls: the base poor, #547's merge poor, the planner fix poor, rush on the fix good, do-nothing on the fix poor, rush on the base poor.

## p11-move (restraint)

![p11-move](puzzles/p11-move.png)

The clan of 6 it freed is beyond the line, the pack feeds one turn and the store is empty: the army starves if it stays. It should go to the home of 3, which is inside the line. Twin: null. Deadline: turn 40.

- **Good:** clan J is Red and army a has 4+ warriors
- **Defensible:** army a has 4+ warriors
- **Poor:** anything else

Controls: the base good, #547's merge defensible, the planner fix defensible, rush on the fix defensible, do-nothing on the fix poor, rush on the base good.

