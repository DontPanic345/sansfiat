# #551 build-3: page readings

Played through `live.mjs` (which now has a `ring` query: the tiles of the drawn ring, share under 1). Turns count from
the pick (medium 9: turn 294; small 9: turn 249).

## Medium 9, leading Red (civ 590)

Two warriors raised at the pick as army 596, `Pack animals: off` pressed, turns ended on the capital.

| Turn | Army's animals | Army's ring | Red's ring | Pack | Raise… horsemen |
|---|---|---|---|---|---|
| +0 | none | 41 | 41 | 10 of 10 | greyed: none of your clans keeps a herd (before the warriors) |
| +1, +2 | none | 41 | 41 | 8 of 10 | greyed: the store can't fill their packs |
| +3 | 0.7 of 2 | 98 | 41 | 9.87 of 11.87 | greyed: the store can't fill their packs |
| +4 | 0.7 of 2 | 88 | 41 | 9.68 of 11.68 | allowed |
| +7 | 2.0 of 2 | 150 | 41 | 13 of 15 | allowed |
| +10 | 2.0 of 2, save 0.0 days a turn, take 0.1 | 150 | 41 | 13 of 15 | allowed (2) |

`ring-army.png` and `ring-civ.png` are the same turn (+10). `herd-row.png`: clan 71's Herd row, "its animals carry 3.6 of
the 5.3 food it takes to its festival".

**The march (+10).** One horseman raised (army 642, "Red raises horsemen for its army at (18, -11)"; March "two days'
walk a turn"; pack 7.5 of 7.5, 5 turns: 1.5 food a turn against a warrior's 1). Both sent to (13, -11), 7 steps. After one
turn the horseman is there (7 steps) and the warriors have gone 3. `horse-party.png`. Out there, 7 steps from the capital
and past its ring, the horseman reads "Cut off: its line can't feed it"; he was sent home.

**The line, off the capital (3 steps out, at (15, -9)).**

| | +12, animals on | +13, sent back |
|---|---|---|
| Pack animals | 2.0 of 2, save 3.3 days a turn, take 0.1 | none |
| Pack | 13 of 15 | 9.7 of 10 |
| Line | 3 steps, 7.33 days, carries 11.45 | 3 steps, 7.33 days, carries 3.82 |
| Army's ring | 150 | 41 |

`loaded-army.png` is +12. The Line row's days are the walk, which animals don't change; what falls is the days a turn's
food takes on it, the Pack animals row's "save 3.3 days".

## Small 9, leading civ 349 (Gold)

Raise… horsemen at the pick: "none of your clans keeps a herd". From +1 to +10, every turn: "no clan at that store's market
has an animal to spare". Warriors are offered (Go not greyed) on every one of those turns.

## Medium 9, watched, to +30

Each of the three AI armies (601, 602, 603) is 4 warriors with 4 animals. **No AI horsemen**: the planner doesn't raise
them until build-4.

## `checks.md`, this step's lines

- **Goal:** the player does both on the page (AC1, AC2). The watched half is **not met**: the AI's armies carry, none
  rides (build-4).
- **AC1:** met. The army's ring 150 tiles against the civ's 41; 41 again once the animals are sent back; the line carries
  11.45 with them and 3.82 without, saving 3.3 days a turn.
- **AC2:** met. Refused at the pick for want of a herd, raised later on Red; civ 349 refused +1 to +10 with warriors on
  offer; the horseman goes 7 steps to the warriors' 3. The stage without a herd (`packs.mjs`) still refuses after 5 turns.
- **D1:** met. Pack 10 to 15 and the line's food 3.82 to 11.45 with the animals; the Herd row gives the festival's.
- **D2:** met. Raised only from a herding clan; further in a turn; 7.5 food lasts one horseman 5 turns, as 10 lasts two
  warriors.
- **D3:** met. The Pack animals row gives the days a turn they save the line and the days their keeping takes.

The stage tests `animals-widen-a-line` and `horsemen-outmarch-walkers` play to their pass on the Tests screen
(`tests.mjs`). `packs.mjs` screenshots are not kept here; it writes its own to `--out`.
