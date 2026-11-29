# Founding

The pre-game ends with three centres (`clans.md`). Founding turns each into a civ, the player
picks one to lead, and the main game starts. This file covers what a civ needs to keep its
units; the rest of a civ comes in later pieces.

## 1. Founding

1. At each centre, its clan becomes the civ, with a name and colour. Its home tile is the
   capital. The capital gets a market of its own there, unless one is already on that tile; the
   festival the clan went to stays where it is. The capital's market never fades.
2. At founding, every clan whose path to a capital's market costs no more than its path to its
   festival switches to the capital's market. After that, clans choose festivals as ever.
3. The player picks a civ to lead, or watches all three on the AI. The pick shows each civ's
   clans, people, tamed grain, terrain and distance to the nearest rival.
4. Every clan that comes to a founding festival joins its civ. A civ that gets none takes the
   nearest unaligned clan. Other clans stay unaligned.
5. Clans that join keep living as they did; the clan rules run for every clan in the main
   game, and the other festivals keep forming and fading as in the pre-game.
6. A civ clan's daughters belong to its civ, so a civ grows as its clans do.

7. The civs don't have to be able to reach each other.

## 2. The store

1. Each civ has one store, at the capital, holding every good.
2. It starts with the boon year's surplus: the civ's clans' stores are empty at founding.
3. **The levy.** A civ clan pays a share of its surplus into the store when it walks to the
   capital's market. A civ clan that goes to another festival pays nothing. The levy slows the
   clans' growth, since a clan grows only on its surplus.
4. Food in the store spoils, as it does in a clan's store.
5. The store has a cap. Past it, the excess is lost.

## 3. Units

1. A unit is people, and its people belong to the civ, not to a clan. The civ and each unit are
   actors (`actors.md`), and a unit carries a pack, eats from it, and fills it as `supply.md`
   says.

2. **The army** is a camp of warriors. The player moves the camp, not the warriors, and the
   army divides its guarding over its zone.
3. **The start.** A civ starts with one scout and nothing else: no army and no guard. It raises
   both itself, from its clans and its store.
4. **Raising** warriors takes people from the civ's clans, whose people drop by one each.
5. **Disbanding** sends warriors back to the civ's own clan.
6. **The scout** is a small party that walks the country (`scouting.md`).
7. **Moving.** Select a unit, right-click a tile, and it paths there over the cheapest route
   it knows, a turn's labour at a time.

## 4. Out of scope

1. The boon year itself; the surplus stands in for it.
2. Clans joining or leaving after founding.
3. Winning and losing, so civs needn't reach each other.
4. Cities beyond the capital, projects, materials and crafts, posting to markets, good and bad
   years, discoveries and fog.
5. Anything the AI civs do beyond keeping their units.

## 5. Decided

1. The levy is a share of the food civ clans bring to the capital's festival, until the store is full. (#72)
2. A civ gives its spare food at its festival to win clans; how much it gives is the player's choice. (#81)
3. A civ can lose clans and people to its rivals. (#58, #63, M3 answer 2)
4. A civ's clans pay its levy at its festival, and no others do. A clan whose home is on a civ's first claim is that civ's from the pick, whichever capital is nearer. (#102, #352)
5. A civ's gifts go to every clan at its festival that isn't its own, a rival's clans included. Trade leaning reaches its own clans too. (#102)
6. A civ may have any number of armies, of warriors and archers. Raising names a kind and a place: a new army at the capital, or into an army. Disbanding names a kind, or takes all kinds in proportion. (#104)
7. A civ starts with its scout alone: no army and no guard. The scout's pack comes from the store, and the rest of the boon year's food stays there. (#152)
8. Winning and losing are in: a civ loses when its capital falls (`vision.md`, Winning). (#152)
9. A settlement is a market that never fades and a store of its own, which only the levy of its civ's clans at that market fills; it holds half the capital's, and nothing draws on it yet. A claim holds where it joins the capital or a settlement, and a settlement a rival army stands on, with no army of its civ there, is taken with its store. (#353)
10. A unit is raised at any store, capital or settlement, from the clans that go to its market, with a pack from it. Warriors added to an army come from the store its line ends at. A settlement's store feeds the units whose line ends there. (#354)
11. The gift's readout is the clans it reaches now (those not the civ's own that trade at its capital market), what it gave, and what was left unspent. (#338)
12. The clan a civ is founded on is settled at founding, whatever its ground; after that it goes back to gathering as any clan does. (#427)

---
