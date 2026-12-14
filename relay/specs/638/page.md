# #638 build-5: the page on small 2

Written by `relay/specs/638/page-small2.mjs` (run from `engine/` with `node ../relay/specs/638/page-small2.mjs`), which drives
`www/play/live.mjs` on `?size=small&seed=2&run=1`. Shots: `page-small2-won.png` (the clan won by the first warrior), `page-small2-freed.png` (a
Blue clan the turn it is freed), `page-small2-watch.png` (the map 60 turns into the watch).

**every check passed.**

## Part 1: led as Red from the pick

Turn 281: turn 281 · Main game · Standing: Red 21.5%you▲; Blue 21.2%; Gold 8.4%
Standing's tooltip on the panel: "tooltip: The people of its aligned clans and units, as a share of everyone."
The bar's chip tooltip: "tooltip: Standing 21.5%: the people of Red's aligned clans and units, as a share of everyone; 1st of 3; click to select your civ"
- ok: the Standing tooltips have no land part
Red's clans (27) and units (1): 165.55 people of 771.65 = 21.45%; the bar says 21.5%
- ok: Standing at the pick is the people of Red's clans and units over everyone's (21.45% against 21.5%)
- ok: clan 429 is unaligned at the pick, its home at (-3,-5)
- ok: Red's claim takes the tile over clan 429's home (tile 307; 44 tiles)
- ok: raising a warrior leaves Standing as it was (21.5% -> 21.5%)
The Reach line after one warrior is raised, this turn: "in reach: raise a warrior to win clan 2 at (-13, 0)"
End turn 281 -> 282.
- ok: clan 429 is still unaligned the turn after the claim over its home (civ null; the clan's land civ is 453)
- ok: no feed line says clan 429 joined
- ok: clan 429 has no join event after the pick
The Reach line, turn 283: "in reach: army 471 to (-13, 0): wins clan 2, 4.4 people"
- ok: the Reach line names an army and a clan, and no claim
Army 471 sent to (-13,0): "marching to (-13, 0), 9 steps away"
- ok: army 471 stands on clan 2's home (-13,0) at turn 286
- ok: clan 2 is Red's the turn the army stands on its home (inspect: civ 453)
inspect #2 events: t285 clanJoined: Clan 2 joins Red: won by Red's army standing on its home | t22 clanStarving: Clan 2 is starving | t21 clanDivided: Clan 2 divides; clan 39 makes its home at (-14, 1) | t16 clanDivided: Clan 2 divides; clan 21 makes its home at (-12, 0) | t11 clanDivided: Clan 2 divides; clan 13 makes its home at (-13, -1) | t7 clanDivided: Clan 2 divides; clan 8 makes its home at (-12, 0) | t2 clanDivided: Clan 2 divides; clan 5 makes its home at (-14, 2)
- ok: the clan's join event is "Clan 2 joins Red: won by Red's army standing on its home" by army
- ok: the feed says "Clan N joins Red: won by Red's army standing on its home"
The clan's panel Civ row: "Red"
- ok: the clan's panel says Red
- ok: one more turn: clan 2 is still Red's
Blue's clans off its capital (tile 506): 40; the nearest to Red's capital: clan 463 (3, -4) 13; clan 487 (4, -5) 13; clan 247 (3, -3) 14; clan 462 (-2, 3) 15; clan 475 (-3, 4) 15; clan 117 (2, 0) 16
The first warrior (army 471) is sent home to the capital.
Army 490 sent to (3,-4): "marching to (3, -4), 24 steps away"
Clan 463 (Blue's, 13 steps from Red's capital): army 490 did not reach it; civ 454, freed null
Army 514 sent to (4,-5): "marching to (4, -5), 25 steps away"
Clan 487 (Blue's, 13 steps from Red's capital): army 514 did not reach it; civ 454, freed null
Army 529 sent to (-6,6): "marching to (-6, 6), 15 steps away"
Clan 120 (Blue's, 14 steps from Red's capital): army 529 (3 warriors raised) stands on it at turn 309; civ null, freed 453
- ok: a Blue clan off Blue's capital (clan 120) is unaligned with freed 453 the turn the army arrives (turn 309)
Clan 120's panel after the freeing turn: Civ "None", Freed "Freed by you: one more turn with an army on its home makes it yours on turn 308"
- ok: the clan panel says "Freed by you: one more turn with an army on its home makes it yours"
inspect #120 gives civ null, freed 453; its event: "Clan 120 is freed from Blue by Red's army: one more turn makes it Red's"
- ok: the freed event says Blue's clan is freed by Red's army
- ok: the page's feed has the freeing line
Clan 120 after the second turn: civ null, freed 453; its events: t308 Clan 120 is freed from Blue by Red's army: one more turn makes it Red's
Camps within a step of its home (-6, 6): none
Army 529 is gone.
(Not Red's: another civ's army took the freed clan, or Red's army left it; trying another Blue clan.)
Army 537 sent to (4,-4): "marching to (4, -4), 24 steps away"
Clan 507 (Blue's, 14 steps from Red's capital): army 537 did not reach it; civ 454, freed null
Army 555 sent to (-5,3): "marching to (-5, 3), 12 steps away"
Clan 189 (Blue's, 12 steps from Red's capital): army 555 (3 warriors raised) stands on it at turn 323; civ null, freed 453
Clan 189 after the second turn: civ 453, freed null; its events: t323 Clan 189 joins Red: won by Red's army standing on its home | t322 Clan 189 is freed from Blue by Red's army: one more turn makes it Red's
Camps within a step of its home (-5, 3): #555 civ 453 at (-5, 3) people 1
Army 555 now: (-5, 3), 1 people; its notes: t323 lost 1 warrior(s) to hunger; they rejoin clan 55 | t322 its line brings food from its capital, 41.3 days: the least labour of the stores that hold a turn of its food | t322 forages at (-5, 3)
- ok: a Blue clan off Blue's capital was freed by Red's army
- ok: the second turn: a freed clan is Red's (clan 189)
- ok: the feed says the freed clan joins Red, won by Red's army
Clan 2 was won at turn 286; the army has been away since; it is turn 324.
- ok: ten turns after the army left (turn 324), clan 2 is still Red's (civ 453)
Turn 324: Red's clans (33) and units (4): 279.53 of 984.40 = 28.40%; the bar says 28.4%
- ok: Standing still equals the people of Red's clans and units over everyone's after the wins

## Part 2: nobody led, 60 turns from the pick

Turn 281: turn 281 · Main game · Standing: Red 21.5%▲; Blue 21.2%; Gold 8.4%
Turn 341: turn 341 · Main game · Standing: Red 40.0%▲; Blue 32.5%; Gold 11.8%
The feed (read a turn at a time; a turn's last 14 lines) showed 55 clans won by an army {"Gold":20,"Blue":15,"Red":20} and 16 freed {"Blue":2,"Gold":13,"Red":1} in 60 turns.
  282 ·✚Clan 125 joins Gold: won by Gold's army standing on its home
  282 ·✚Clan 315 joins Blue: won by Blue's army standing on its home
  283 ·✚Clan 165 joins Gold: won by Gold's army standing on its home
  286 ·⇄Clan 477 is freed from Red by Blue's army: one more turn makes it Blue's
  292 ·⇄Clan 502 is freed from Red by Blue's army: one more turn makes it Blue's
  298 ·⇄Clan 330 is freed from Blue by Gold's army: one more turn makes it Gold's
- ok: the AI armies win and free clans on the page
- ok: all three civs win clans by army ({"Gold":20,"Blue":15,"Red":20})
8 armies stand on the map. Their reasons, as the panel gives them:
  army 466 (civ 453, 4 people), Cut off: its line can't feed it: because 338 · marches on Blue's capital at (3, 2): it outweighs it
  army 468 (civ 454, 3 people), At the capital: because 325 · sent 1 warrior(s) back; they rejoin clan 48
  army 470 (civ 455, 4 people), At the capital: because 340 · its line brings food from its capital, 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its settlement at (-8, 12) 14.7 days)
  army 566 (civ 455, 1 people), Marching to -13, 12: 1 turn: because 340 · no clan is worth its walk: it goes home
  army 571 (civ 453, 1 people), Marching to -8, -6: 1 turn: because 340 · no clan is worth its walk: it goes home
  army 581 (civ 453, 1 people), At -6, -2: because 340 · its line brings food from its settlement at (-6, -2), 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 18.0 days)
  army 586 (civ 453, 1 people), Hungry 1 turn: loses a warrior at 3: because 339 · no clan is worth its walk: it goes home
  army 587 (civ 455, 1 people), At -8, 12: because 340 · its line brings food from its settlement at (-8, 12), 0.0 days: the least labour of the stores that hold a turn of its food (other stores: its capital 17.3 days)
- ok: at least one AI army's reason names the clan or capital it goes for (5 of 8)
