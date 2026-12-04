# Play note, #547 (medium 8, seed 8, civ 2 = Blue 745, 100 turns from 280)

Only medium 8 was played (1 seed, as agreed). The player won 11 clans by army: 260, 153, 450, 585, 321, 303, 323, 339, 591, 625, 627. The rule worked as stated. "Won by Blue's army on its home" showed in the feed, and the view said "can win clan N in K turns".

## Judge
- Led civ 745 at +100: Standing **8.9% (rank 2)**. AI control 3.8% (rank 3). Idle 3.2% (rank 3). The start was 3.8%.
- Doubt: lead changes 0 / 0, spread 0.049 / 0.071. Motion: clans changed 16 / 4, people 93.3 / 21.8.
- Red (744) leads throughout at 12.0%.
- 23 orders, 82 of 100 turns with none, 7 refused.

## Findings
- **fix**? no. Nothing on this map breaks a design line with a main repro.
- **ask**, no result, turns 295-323: `raise` is listed as a legal order with the store at 0, but it is refused with "the store can't fill their packs" (lines file, turns 295, 299, 315). `setKeep` does not shrink the pack. The store reached a full pack only at turn ~323, 28 turns after the first try. The view gives no count of what a raise needs.
- **ask**, idle/no choice, turns 295-323: the store stayed at 0. The levy of ~2 food a turn went into the hungry scout's 72-food pack (scout "hungry 3 turns", then "loses a person to hunger"). The player cannot raise armies, which is the piece's only lever, until the scout is full. Repro: `relay/specs/547/play/medium-8.lines.jsonl` turns 295-315.
- **ask**, reason, turns 286-337: clans won far from the capital are "starving" right after joining (450, 777, 585, 799, 832, 889). People leave: "1.0, 1.4, 2.0 people leave Blue's clans". A won clan can cost Standing, and the view gives no cue before the win.
- **ask**, no result, turns 289-354: army 750 and 876 go hungry on each march. Army 750 "disbands from hunger" at 303 before winning it. Army 876 vanished between turns 344 and 359 and the player only saw the feed afterwards (`refused: 876 is not a unit`). The `forage`/`supply` switches change nothing visible.
- **ask**, no result, turns 289-354: the gift reached no clan. All unaligned clans in reach "trade at another market", so gift 4 and gift 3 had no result (gave 0.0 throughout). Leaning never showed, so winning by army is the only path.
- **idle**, turns 345-380: no army after 876, nothing to decide, and the capital was empty until turn 369 (Red's army 30 steps away). 82 of 100 turns with no order.
- no choice: every march went to the nearest clan in reach and the view offered one such target. The player did not weigh which clans to take.

## Last notes
Could not tell: gift (what it would buy), scout (why it hungers and eats levy), army (how far a pack lasts, silent starvation), land (never changed), raise (pack needed).
