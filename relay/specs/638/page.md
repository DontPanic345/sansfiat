# #638 build-5: small 2 as Red on the page

Written by `relay/specs/638/page-small2.mjs` (the same page `www/play/live.mjs` drives: `start "?size=small&seed=2&run=1"`, `lead Red`).

Led civ 453 (Red) from turn 281.

## AC6, D5: Standing is the people of aligned clans and units over everyone

- ok: at the pick Red's clans (27) and units sum to 165.55 of 771.65: 21.45% = Standing 21.45%
- ok: the Standing tooltip has no land part: "The people of its clans and units, as a share of everyone. An unaligned clan counts for nobody, whatever land it lives on"

## AC4: a claim over unaligned clan 429's home

- ok: clan 429 starts unaligned, home tile 307
- ok: painting 1 tile(s) puts clan 429's home (tile 307) in Red's claim
- ok: Raise… 1 warrior ({"max":10,"go":true,"title":"","options":["warriors","archers","a scout"]}) gives army 459
Reach line with the army raised: "in reach: raise a warrior to win clan 2 at (-13, 0)"
- ok: after one turn clan 429 is still unaligned under Red's claim (turn 282)
- ok: no feed line says clan 429 joined
- ok: the Reach line names an army, not a claim

## Goal, AC1, AC3: the army wins the clan the Reach line names

Reach line before the march: "in reach: raise a warrior to win clan 2 at (-13, 0)"
- ok: the Reach line names a clan (2)
- ok: clan 2 starts unaligned
- ok: Move to… sends army 459 to clan 2's home (tile 57)
- ok: the army stands on clan 2's home at turn 285 (3 turns after the raise)
- ok: the clan turns Red's the turn the army ends there: inspect civ 453
- ok: the feed says: "Clan 2 joins Red: won by Red's army standing on its home"
- ok: the clan panel's Civ row: "Red", tip "yours: won by your army on turn 284"

## AC2, D7: a Blue clan off Blue's capital

Keep raised to 45.
Gift lowered to 0; the store holds 51.7 at turn 315.
- ok: Raise… 10 warriors (true) gives army 540 on the capital
Nearest Blue clan: 483 at tile 529, 13 steps from Red's capital (Blue 454, capital tile 506).
- ok: Move to… sends army 540 to Blue's clan 483
Attempt 1: clan 282 freed at turn 321: civ null, freed 453, home tile 410; army on tile 410 (1.0 people), 6 turns after leaving.
- ok: the freeing turn: inspect gives civ null, freed 453
- ok: the feed has the clanFreed line: "Clan 282 is freed from Blue by Red's army: one more turn makes it Red's"
- ok: the panel's Freed row: "by you: one more turn with an army on its home makes it yours"
  one turn on: civ 454, freed null; feed "321 Clan 282 joins Blue: won by Blue's army standing on its home"; camps on the home: [{"civ":454,"people":2.7}]
Attempt 2: clan 462 freed at turn 323: civ null, freed 453, home tile 378; army on tile 410 (0.4 people), 8 turns after leaving.
- ok: the freeing turn: inspect gives civ null, freed 453
- ok: the feed has the clanFreed line: "Clan 462 is freed from Blue by Red's army: one more turn makes it Red's"
- ok: the panel's Freed row: "by you: one more turn with an army on its home makes it yours"
  one turn on: civ 453, freed null; feed "323 Clan 462 joins Red: won by Red's army standing on its home"; camps on the home: [{"civ":453,"people":0.4}]
- ok: a freed Blue clan turns Red's one turn on (clan 462, after 2 freed)

## AC3, D2: the first clan stays Red's with the army away

- ok: clan 2: civ 453 at turn 324, the army away on Blue's clan for 39 turns
- ok: clan 2, won at turn 285, is civ 453 ten turns later (turn 334), with no army of Red's near it
Clan 462 (won at the second turn above): civ 453 then, 454 ten turns on; feed ["323 Clan 462 joins Red: won by Red's army standing on its home","324 Clan 462 is freed from Red by Blue's army: one more turn makes it Blue's","333 Clan 462 joins Blue: won by Blue's army standing on its home"]; rival army on its home now: true.
- ok: clan 462 stays Red's unless a rival's army freed it (civ 454)

## AC6, D5 after the wins

- ok: Red's 31 clans and units: 28.08% = Standing 28.08% (turn 334)

## D6: small 2 watched (no civ led), 60 turns from the pick

Watching from turn 281.
After 60 turns (turn 341): the feed has 7 clanJoined by army and 2 clanFreed.
  - turn 284 clanJoined: Clan 19 joins Red: won by Red's army standing on its home
  - turn 289 clanFreed: Clan 495 is freed from Red by Gold's army: one more turn makes it Gold's
  - turn 290 clanJoined: Clan 495 joins Blue: won by Blue's army standing on its home
  - turn 292 clanFreed: Clan 496 is freed from Blue by Gold's army: one more turn makes it Gold's
  - turn 293 clanJoined: Clan 496 joins Gold: won by Gold's army standing on its home
  - turn 296 clanJoined: Clan 461 joins Blue: won by Blue's army standing on its home
  - turn 303 clanJoined: Clan 430 joins Gold: won by trade at Gold's market
  - turn 303 clanJoined: Clan 526 joins Gold: won by trade at Gold's market
  - turn 315 clanJoined: Clan 89 joins Red: won by Red's army standing on its home
  - turn 337 clanJoined: Clan 573 joins Blue: won by Blue's army standing on its home
  - turn 338 clanJoined: Clan 497 joins Gold: won by Gold's army standing on its home
  Armies at turn 301: 3
    - army 466 (civ 453): latest "lost 1 warrior(s) to hunger; they rejoin clan 55"; goal: none in its notes
    - army 468 (civ 455): latest "stopped at (-8, 7): a rival's people are there"; goal: none in its notes
    - army 493 (civ 454): latest "went hungry: its pack covered 57% of its need"; goal: none in its notes
  Armies at turn 321: 3
    - army 466 (civ 453): latest "went hungry: its pack covered 68% of its need"; goal: none in its notes
    - army 468 (civ 455): latest "its line is cut: it can't carry a turn's food for its warriors"; goal: none in its notes
    - army 493 (civ 454): latest "its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour"; goal: none in its notes
  Armies at turn 341: 3
    - army 466 (civ 453): latest "lost 1 warrior(s) to hunger; they rejoin clan 55"; goal: none in its notes
    - army 468 (civ 455): latest "went hungry: its pack covered 19% of its need"; goal: none in its notes
    - army 493 (civ 454): latest "its line brings food from its capital, 22.0 days: the least labour of the stores that hold a turn of its food"; goal: none in its notes
Selected AI army 466 (civ 453): panel "Red's army 466", doing "Hungry 3 turns: loses a warrior at 3", reasons ["340 · lost 1 warrior(s) to hunger; they rejoin clan 55","340 · marching to (-8, -6), 13 steps away","340 · hungry: it marches home","339 · its line brings food from its capital, 36.7 days: the least labour of the stores that hold a turn of its food"]
- ok: AI armies win clans on the watched game (clanJoined by army in the feed)
- ok: the feed shows ClanFreed lines
- NOT SEEN (a note, not a check): an AI army's reasons name the clan it goes to win or defend: 0 of 91 distinct reasons. Reasons seen instead: ["marching to (-13, 12), 20 steps away","marches on Gold's capital at (-13, 12): it outweighs it","marching to (-13, 12), 16 steps away","marching to (-13, 12), 7 steps away"].

## Shots

- `page-won.png`: the first clan won by the army, its panel open.
- `page-freed.png`: Blue's clan the turn it is freed, the panel's Freed row.

RESULT: all checks pass
