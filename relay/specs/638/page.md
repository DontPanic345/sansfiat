# #638 page readings (build-5): `page-small2.mjs` --watch

What the script saw, line by line (ok / MISS). Shots: `page-won.png` (clan won by the army), `page-freed.png` (a Blue clan freed), `page-watch-60.png` (the watch at 60 turns).


## S2: small 2 led as Red, from the pick (turn 281)

Reach line at the pick: "in reach: raise a warrior to win clan 2 at (-13, 0)"
ok   AC4: the Reach line names an army (a raise), not a claim
Standing tooltip: tooltip: The people of its clans and units, as a share of everyone. Land counts for nothing: a clan on its land that isn’t its clan adds nothing
ok   AC6: the Standing tooltip has no land part (land counts for nothing)
ok   clan 429 is unaligned at (-3, -5) at the pick (civ null)
ok   Claim (P) and a click make (-3, -5) Red's land (tile civ 453)
ok   Raise… 1 warriors raises army 459 (stepper Raise…: {"max":10,"go":true,"title":"","options":["warriors","archers","a scout"]})
ok   AC4: a turn after the claim, clan 429 is unaligned (civ null) on Red's land (land 453)
ok   AC4: no feed line says clan 429 joined (0)
  clan 429's panel: Civ "None"
ok   AC4: clan 429's panel says Civ None
  Move to… -13,0: panel: Red's army 459 — Marching to -13, 0: 3 turns
ok   AC1: army 459 stands on clan 2's home -13,0 after turn 284
ok   AC1: inspect gives clan 2 civ 453 the turn the army stands there
ok   AC1: clan 2's panel: Civ "Red (yours): won by your army on turn 284"
ok   AC1: the feed: "284 ·✚Clan 2 joins Red: won by Red's army standing on its home"
  turn 285: army 459 is cut off or hungry: Raise… 1 warriors at the capital gives army 475
  t285 army 475 ok; Blue clans 32: 463 13st 8t, 247 14st 7t, 470 14st 7t, 423 15st 7t, 471 15st 5t, 117 16st 7t
  turn 285: Blue's clan 471 at (-3, 4), 5 turns' march (15 steps) from army 475
  Move to… -3,4: panel: Red's army 475 — Marching to -3, 4: 5 turns
  clan 471 is gone (merged or divided away) by the time army 475 stands there
  turn 290: army 475 is cut off or hungry: Raise… 1 warriors at the capital gives army 498
  turn 290: Blue's clan 282 at (0, 2), 6 turns' march (16 steps) from army 498
  Move to… 0,2: panel: Red's army 498 — Marching to 0, 2: 6 turns
  army 498 did not reach clan 282's home
  turn 296: army 498 is gone: Raise… 1 warriors at the capital gives army 517
  turn 296: Blue's clan 513 at (-13, 9), 5 turns' march (15 steps) from army 517
  Move to… -13,9: panel: Red's army 517 — Marching to -13, 9: 5 turns
  clan 513 is gone (merged or divided away) by the time army 517 stands there
  turn 301: army 517 is cut off or hungry: Raise… 1 warriors at the capital gives army 538
  turn 301: Blue's clan 528 at (-6, 3), 4 turns' march (11 steps) from army 538
  Move to… -6,3: panel: Red's army 538 — Marching to -6, 3: 4 turns
ok   AC2: army 538 frees a Blue clan (clan 528 at (-6, 3))
ok   AC2, D7: after the first turn inspect gives clan 528 civ null, freed 453
ok   D7: the panel's Civ "None"
ok   D7: the panel's Freed "Freed by you: one more turn with an army on its home makes it yours"
ok   D7: the feed: "304 ·⚑Clan 528 is freed from Blue by Red's army: one more turn makes it Red's"
ok   D7: the text view's line: "clan 528 at 228 (-6, 3), 6.6 people: freed by you on turn 304: an army of yours ending a turn on its home makes it yours; civ 453 0.00, civ 454 0.00, civ 455 0.00; trades at market 36, so your gift doesn't reach it"
ok   AC4: the text view has 0 lines with a claim bringing a clan
  turn 306: clan 528 moved its home to (-5, 2) (moved its home to the middle of its land); the army follows
  Move to… -5,2: panel: Red's army 538 — Hungry 1 turn: loses a warrior at 3
  after the second turn: army 538 at gone; armies on the home: none
  ended 1 of 1: stopped for a new alert; turn 308; clan 528's home 255, at tile 255; its latest events: 307 Clan 528 divides; clan 560 makes its home at (-5, 3) | 306 Clan 528 joins Red: won by Red's army standing on its home | 306 Clan 550 merges into clan 528
ok   AC2: after the second turn on its home inspect gives clan 528 civ 453, freed null
ok   AC2: the panel: Civ "Red (yours): won by your army on turn 306", no Freed line
ok   AC2: the feed: "306 ·✚Clan 528 joins Red: won by Red's army standing on its home"
ok   AC3: clan 2 is Red's on turn 308, 23 turns after the army left it (civ 453)
ok   AC6: Red's clans and units 275.1 over everyone's 967.9 is 28.42%; the top bar says 28.4%
Turn 308, 27 turns past the pick.

## D6: small 2 watched, no civ led, 60 turns from the pick (turn 281)

Feed, 282 to 341: clans joined by army {"Red":31,"Blue":12,"Gold":25}; freed by {"Blue":2,"Gold":5,"Red":8}
  284 ·✚Clan 19 joins Red: won by Red's army standing on its home
  285 ·✚Clan 472 joins Blue: won by Blue's army standing on its home
  289 ·✚Clan 492 joins Gold: won by Gold's army standing on its home
  291 ·✚Clan 498 joins Gold: won by Gold's army standing on its home
  284 ·⚑Clan 472 is freed from Red by Blue's army: one more turn makes it Blue's
  295 ·⚑Clan 507 is freed from Blue by Gold's army: one more turn makes it Gold's
  303 ·⚑Clan 386 is freed from Blue by Red's army: one more turn makes it Red's
  306 ·⚑Clan 528 is freed from Blue by Red's army: one more turn makes it Red's
ok   D6: the feed shows Red's armies winning clans (31)
ok   D6: the feed shows Blue's armies winning clans (12)
ok   D6: the feed shows Gold's armies winning clans (25)
  Red's army 466 — Hungry 2 turns: loses a warrior at 3: because 340 · its line brings food from its settlement at (-6, -2), 15.3 days: the least labour of the stores that hold a turn of its food (other stores: its capital 33.3 days, its settlement at (-1, -9) 58.0 days)
  Blue's army 467 — Cut off: its line can't feed it: because 340 · its line is cut: it can't carry a turn's food for its warriors
  Gold's army 468 — Marching to -7, 6: 2 turns: because 340 · marching to (-7, 6), 10 steps away
  Gold's army 589 — Marching to -8, 3: 3 turns: because 340 · marching to (-8, 3), 13 steps away
  Blue's army 598 — Cut off: its line can't feed it: because 339 · its line is cut: it can't carry a turn's food for its warriors
  Gold's army 599 — Cut off: its line can't feed it: because 340 · its line brings food from its settlement at (-8, 12), 30.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 46.0 days)
  Red's army 608 — Cut off: its line can't feed it: because 340 · stopped at (-14, 6): a rival's people are there
  Red's army 637 — Cut off by Gold’s land: hungry 3 turns standing here, it surrenders: because 340 · forages at (-7, 6)
  Gold's army 640 — Cut off: its line can't feed it: because 340 · its line brings food from its settlement at (-8, 12), 22.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 38.0 days)
  Red's army 647 — Marching to -10, 11: 4 turns: because 340 · marching to (-10, 11), 15 steps away

All ok.
