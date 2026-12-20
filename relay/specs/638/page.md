# Small 2, on the page

With the release CLI and web build in place, reproduce with `node relay/specs/638/page-small2.mjs`.

> Reach in reach: raise a warrior to win clan 2 at (-13, 0)

> Turn 282, clan 429 at (-3, -5) has land 453, civ null and no join since the pick.

> 283 ·✚Clan 2 joins Red: won by Red's army standing on its home

> panel: Clan 2 — Walks to festival 31
>   Civ Yours: won by your army on turn 283

![small2-won](small2-won.png)

> 293 ·⚑Clan 233 is freed from Blue by Red's army: one more turn makes it Red's

> panel: Clan 233 — Walks to festival 114
>   Freed by you: one more turn with an army on its home makes it yours
> inspect at 294 gives civ null and freed 453.

![small2-freed](small2-freed.png)

> 293   Clan 233 is freed from Blue by Red's army: one more turn makes it Red's
> clan 233 at 316 (-3, 4), 6.9 people: civ 453 0.00, civ 454 0.00, civ 455 0.00; trades at market 114, so your gift doesn't reach it; freed by you on turn 293: an army of yours ending a turn on its home makes it yours

> 294 ·✚Clan 233 joins Red: won by Red's army standing on its home

> inspect at 295 gives civ 453 and freed null.

> Clan 2 still has civ 453 at turn 295, at least ten turns after the warrior leaves.

> tooltip: The people of its aligned clans and units, as a share of everyone
> Red has 251.286 people in 32 clans and 3.000 in units. Their share of 928.868 people is 27.4%, as on the bar.

## Watching all AI civs

> Clan 120 joins Gold: won by Gold's army standing on its home
> Clan 315 joins Blue: won by Blue's army standing on its home
> Clan 429 joins Red: won by Red's army standing on its home
> Clan 64 is freed from Red by Gold's army: one more turn makes it Gold's

> panel: Gold's army 591 — Cut off: its line can't feed it
>   because 340 · frees and wins clan 435 at (-6, -4): there's time to hold its home
>   because 339 · wins clan 628 at (-12, 8): one more turn on its freed home

> By +60, the live feed shows freeing by Gold. See readings.md for the full event log counts and D6 verdict.

## Gifts after freeing, on the staged page

> Blue leaves clan 12 unaligned at turn 1. Red's gift rises from 0 to 2. Clan 12 joins at turn 6, after Blue moves away.
> Clan 12 joins Red: won by Red's gifts
