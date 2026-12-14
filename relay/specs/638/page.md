# #638 build-5: the page on small 2 (`page-small2.mjs`, through `www/play/live.mjs`)

The second march waits 40 turns (WAIT) first: at the pick the nearest rival clan is 17 steps from Red's capital (Gold's) or 22 (Blue's), beyond what a warrior's pack carries (about 12 steps; armies sent at the pick at 17 and 22 steps starved or surrendered to Gold's or Blue's army: three tries, in the notes of `readings.md`). Blue's land has come to 14 steps by turn 334, and three armies of two go. The first warrior's pack stays empty off Red's line, so it stays on clan 2.

Run from `engine/`: `node ../relay/specs/638/page-small2.mjs`. Shots: `page-won.png` (the first clan won), `page-freed.png` (a rival's clan freed).

```
# small 2, led as Red, from the pick (turn 281)
Reach line: in reach: raise a warrior to win clan 2 at (-13, 0)
ok      the Reach line names an army and a clan to win, not a claim
ok      clan 429 is unaligned at the pick, home (-3, -5)
ok      Claim: the tile (-3, -5) over clan 429's home is Red's land
ok      raised one warrior: army 459
army 459: because 281 · marching to (-13, 0), 9 steps away
ok      clan 2 is unaligned before the army arrives
ok      clan 2 turns Red's: army arrived turn 284, clan Red's by turn 284
panel: Clan 2 — Walks to festival 31
  Civ Red
  Whose Yours: won by your army on turn 283
  because 283 · joined Red: won by Red's army standing on its home
ok      clan 2's panel: Civ Red, Whose "Yours: won by your army"
ok      the feed says "Clan 2 joins Red: won by Red's army standing on its home"
ok      clan 429 (claimed tile over its home) is still unaligned at turn 284
ok      no feed line says clan 429 joined
ok      clan 429's panel does not say Red
the warrior waits on clan 2, pack by turn: 0.65/5 0.39/5 0.32/5 0.3/5 0.3/5 0.3/5 0.3/5 0.3/5 0.3/5 0.3/5
ok      ten turns later clan 2 is still Red's (turn 294)
ok      raised 3 more armies of two warriors at the capital (a rival's clan is past one warrior's pack): 612, 613, 614
ok      the rival's clan nearest the capital by steps: clan 609 at (-4, 4), civ 454, 14 steps
army 612: because 334 · marching to (-4, 4), 14 steps away
  turn 335: army 612 at (-6, -4), 2 people, marching to (-4, 4), 14 steps away
  turn 336: army 612 at (-6, -2), 2 people, its line is cut: it can't carry a turn's food for its warriors
  turn 337: army 612 at (-5, 1), 2 people, its line is cut: it can't carry a turn's food for its warriors
  turn 338: army 612 at (-5, 2), 2 people, went hungry: its pack covered 84% of its need
  turn 339: army 612 at (-4, 4), 2 people, forages at (-4, 4)
  the clan merged away: the nearest rival's clan is 527 at (-1, 3)
  turn 340: army 612 at (-2, 4), 1 people, lost 1 warrior(s) to hunger; they rejoin clan 55
  turn 341: army 612 at (-1, 3), 1 people, its line brings food from its capital, 57.3 days: the least labour of the stores that hold a turn of its food
ok      after the army stands there: clan 527 is civ null, freed 453 (turn 341)
panel: Clan 527 — Farms three tenths of its days; walks to festival 114
  Civ None
  Whose Nobody’s
  Freed Freed by you: one more turn with an army on its home makes it yours
  because 340 · freed from Blue by Red's army standing on its home: one more turn makes it Red's
ok      the panel says "Freed by you: one more turn with an army on its home makes it yours"
ok      the feed says the clan is freed by Red's army
ok      one more turn: clan 527 is Red's (civ 453, turn 342)
ok      the feed says clan joins Red: won by Red's army
ok      clan 2 is Red's with the army gone
ok      Red's clans and units are 284.8 of 989.6 = 28.78%; the top bar says 28.8%
Standing tooltip: tooltip: Standing 28.8%: the people of Red's clans and units, as a share of everyone; 1st of 3; click to select your civ
ok      the Standing tooltip has no land part

# small 2, no civ led, 60 turns from the pick
turn 341: 38 clans won by army, 9 freed (feed lines)
  284 ·✚Clan 19 joins Red: won by Red's army standing on its home
  287 ·✚Clan 472 joins Gold: won by Gold's army standing on its home
  292 ·✚Clan 461 joins Blue: won by Blue's army standing on its home
  295 ·✚Clan 469 joins Red: won by Red's army standing on its home
  297 ·✚Clan 10 joins Red: won by Red's army standing on its home
  297 ·✚Clan 429 joins Red: won by Red's army standing on its home
  285 ·⚑Clan 480 is freed from Blue by Gold's army: one more turn makes it Gold's
  286 ·⚑Clan 472 is freed from Red by Gold's army: one more turn makes it Gold's
  302 ·⚑Clan 493 is freed from Gold by Blue's army: one more turn makes it Blue's
  307 ·⚑Clan 330 is freed from Blue by Gold's army: one more turn makes it Gold's
ok      the AI's armies win clans (ClanJoined by army in the feed)
  army 466 (civ 453) at (-6, 2): latest "lost 1 warrior(s) to hunger; they rejoin clan 55" (340)
  army 468 (civ 455) at (-13, 12): latest "its line brings food from its capital, 0.0 days: no store holds a turn of its food: the least labour (other stores: its settlement at (-7, 12) 16.7 days)" (332)
  army 637 (civ 453) at (0, 4): latest "its line brings food from its settlement at (-6, -2), 34.7 days: the least labour of the stores that hold a turn of its food (other stores: its capital 52.7 days)" (340); naming a clan: "goes to win clan 579 of 4.2 at (0, 4): unaligned, 12 steps from its stores" (340)
ok      an AI army's reason names a clan
ok      done
```
