# Decisions: the led civ's orders in each play (AC4)

Counted by `play/count.py NAME…` from the save, as `sansfiat judge`'s `player orders` line counts them (turns past the pick).
The first three rows are `probe.md`'s baselines. The next play adds a row.

| play | turns | orders | per 100 | without claims, per 100 | levers pulled more than once |
|---|---|---|---|---|---|
| M5 play check, small 2 | 110 | 18 | 16.4 | 6.4 | 2 (claim, gift) |
| #338, small 61288, Gold | 101 | 58 | 57.4 | 12.9 | 4 (claim, move, gift, raise) |
| #338, small 2, Red | 102 | 103 | 101.0 | 16.7 | 3 (claim, gift, raise) |
| #552, small 61288, Gold | 101 | 117 | 115.8 | 100.0 | 8 (claim, disband, move, pack, raise, route, setGift, zone) |
| #552, medium 9, Red | 100 | 91 | 91.0 | 91.0 | 7 (disband, move, pack, raise, route, switches, zone) |

| orders by kind | claim | clearRoute | disband | forage | move | pack | raise | resupply | route | setGift | setKeep | signpost | switches | unpost | zone |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| small 61288, Gold | 16 | 0 | 7 | 0 | 51 | 4 | 22 | 1 | 3 | 4 | 1 | 0 | 0 | 0 | 8 |
| medium 9, Red | 0 | 1 | 14 | 1 | 45 | 3 | 15 | 0 | 4 | 0 | 0 | 1 | 4 | 1 | 2 |

**AC4 is met on both maps.** Small rises from 57.4 to 115.8 orders per 100 turns and from 4 to 8 levers; medium from 16.4 to
91.0 and from 2 to 7 (its baseline is the M5 play on small 2, as the spec names it). Without claims small goes from 12.9 to 100.0.

What the number is made of: marches and raises are 73 of small's 117 orders and 60 of medium's 91. The loop is one loop: raise, march
to a free clan, win it, disband there or starve. Seven of medium's orders (four switches, two zone orders, one forage) are levers
tried once to see their result, with no other reason, and the notes say so; without them medium is at 84.0 and 5 levers. Small has none
inside the count. A turn with no order: 44 of 101 on small, 46 of 100 on medium, and never more than 4 in a row.

How the games went: Gold went from 3rd (13.0% at t236) to 2nd (23.6%, first for a while at 27.4%); Red on medium held 1st, 8.1% at t299 to
20.5%. With every civ on the AI the same civs stand at 13.6% and 10.9% (`sansfiat judge`).
