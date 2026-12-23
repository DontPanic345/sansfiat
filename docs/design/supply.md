# Supply lines

A unit's reach comes from the food it can get, not from a rule about distance. It carries a
pack, refills it along a supply line from its capital, and lives off the land past the
line's end. The further from home, the more of its labour goes on staying fed.

Every unit is an actor (`actors.md`) and works this way: the army's camp, whose pack is the
camp's stock, and the scout.
The pack is also what an army posts from at a market its line ends at.

The idea is `docs/notes/Supply Line Mechanic.md`, and merge4's numbers are a place to start
tuning from.

## 1. The pack

1. A unit carries its food in a pack and eats from it each turn, wherever it stands.
2. A full pack holds several turns of food. The pack is the army's train: what it carries with it, measured in turns of its eating.
3. A unit with an empty pack goes hungry; hungry for a few turns, it disbands.
4. A unit is made with a full pack, taken from the store.

## 2. The line

1. A unit's supply line runs from its tile to the capital, where the store is, along the
   cheapest path. It's costed as every route is (`actors.md`).
2. What a line carries each turn is the labour put on it over the line's cost. The unit pays
   the labour, so a long line takes most of a unit's turn, and past some length it's cut off.
3. The line can't pass through a rival civ's land, or ground a rival army holds.
4. Trails lower the line's cost like any path, so the scout's trails stretch a civ's reach.

## 3. A line to a market

1. Food is heavy and a line carries it a short way. A light good goes much further for the same
   labour, and a market near the army turns it back into food.

2. **Pay.** An army its line home can't feed is paid along that line in the goods its store
   holds that buy food at the nearest market that trades one of them. A good is pay only while that market
   gives more food for it than its own weight in food: nothing is named as pay, and what pays
   changes with what the market wants.
3. **The stall.** The army keeps a stall at that market. Its pay goes into the market's
   clearing as any trader's goods do, and the food it buys waits at the stall.
4. **The end.** The line ends at the stall instead of the store when the food waiting there
   feeds the army better, so an army far from home lives off a friendly market.
5. A rival's market never ends a line, and the line to the market is cut as any line is.
6. The store keeps its armies' pay back from its own use, so an army's pay comes before the
   store's keeping.

## 4. Past the line

1. **Forage**, on the civ's own or unclaimed land: labour for food from the tile.
2. **Pillage**, on a rival's land: more food for less labour than foraging.
3. Either way the tile yields nothing to anyone for a while. Clans harvest those tiles too,
   so foraging near home takes food from the civ's own clans, and pillaging starves a rival's.

## 5. Switches

1. Every unit has two:

   - **Auto-forage**, on by default: forages or pillages the tile it stands on. A scout forages
     along its route, and seldom needs its line.
   - **Auto-supply**, on by default: resupplies along the line each turn for what foraging
     didn't cover.

2. Both run at the end of the turn on the labour left over. A move the player ordered always comes
   first, so there's no reserve to set.

## 6. On the page

1. Selecting a unit draws its line home, coloured by what it carries for its cost.
2. The selection panel shows the pack and any hunger, with buttons to resupply, forage or
   pillage, and the two switches.
3. The feed reports resupplied, cut off, went hungry, foraged and pillaged.

## 7. Out of scope

1. Porters, caches, depots, roads and pack animals.
2. Rivers carrying supply.
3. Fighting.

## 8. Decided

1. Held ground blocks rivals' lines, and lets your own line through their land. (#88, #90)
2. Foraging takes only what it takes, for every unit: the tile keeps the rest of its food and rests in proportion. (#104)
3. A civ can raise people into an army only while that army's line is open, so a cut-off army can't be reinforced. (#104)
4. The ring is every tile from which a civ's line feeds an army with days to spare. It is the same for every army and scout of the civ, and a rival's held ground is past it. (#154)
5. A unit's line runs to the store of its civ, capital or settlement, that feeds it for the least labour, and draws on that store alone. A store that doesn't hold a turn of the unit's food is passed over while another does, and a line a rival cuts looks for another store. The ring is every store's ring together. (#354)
6. A scout's food is its pack, filled at a store of its civ: it never forages or draws on a line, so an errand is trips out and home between stores and a rival further than a pack there and back waits for a nearer store. (#337)
7. An army its line home can't feed is paid along that line, at each good's weight, in any good its store holds that buys more food than its own weight in food at the nearest friendly market that trades it; it posts the pay in that market's clearing, the food waits at its stall there, and its line ends at the stall when that feeds it better than its store. A store keeps its armies' pay back from its keeping. (#356)

---

8. An army's ring follows what its people eat and what their pack animals carry, because two armies of one civ can feed themselves at different distances. The civ's ring shows a warrior on foot. This revises 4. (#551)
