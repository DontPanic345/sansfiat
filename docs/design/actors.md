# Actors

Everything that acts in the world is an **actor**, and every actor works the same way. A clan,
the civ, an army's camp and a scout differ only in what they spend their labour on and who
chooses it. The other design files describe each actor; this file is the machine they share.

## 1. An actor

1. **People.** An actor is people, and its people give it labour each turn.
2. **Home.** An actor has a home tile: a clan's home, the civ's capital, the camp's tile, where
   a scout stands.
3. **Store.** An actor holds its goods in a store, or a pack if it moves. It eats from it, and
   the store spoils.
4. **Territory.** An actor works a territory: the tiles it spreads its labour over.
5. **Routes.** An actor walks routes beyond its territory: to its market, along its supply line,
   along a route it's scouting.

## 2. Labour

1. An actor divides its labour evenly over its territory, and spends what its routes need.

2. A hunter-gatherer clan divides its gathering over its territory.
3. An army divides its guarding over its zone.
4. A steward, later, divides his taxing over the land he taxes.

5. Each tile's share pays the walk to it first, then the work. So a tile far from home, or a
   poor one, takes labour from better ones: holding more land isn't always better. An actor adds a
   tile only if it does better with it, and drops the one it misses least.

## 3. The cost of a route

1. Every walk is costed the same way, whoever walks it: there and back, year on year, priced in
   the map's movement cost. A scout looking for a way through, a clan carrying its goods to
   market, and a camp drawing its supplies all pay this one cost. Trails lower it for everyone.

## 4. Markets

1. Every actor trades through the same market algorithm, with no money. It posts what its store
   holds beyond what it keeps, and takes what is allocated. A clan's market is a festival
   (`clans.md`); an army trades at the market its line ends at (`supply.md`).

## 5. Who chooses

1. The rules choose for clans: which tiles to hold, which festival to walk to. The player chooses
   for the civ's units, through orders and switches (`supply.md`). An order is a route or a
   territory the player has fixed; the actor divides its labour around it as any actor does.

## 6. Later actors

1. **The farmer** is a clan with a second job: fields on the river-side and floodplain ground of
   its tiles, worked from home and traded from home. Its days split between gathering and fields
   before each job divides over its tiles, and farmed land doesn't deplete as gathered land does
   (`farming.md`).
2. **The steward**, whose territory is the land he taxes, and a guard over the same land.

## 7. Decided

1. Every actor's store spoils the same way, and the civ is an actor whose store is its store. (#100)
2. An actor pays its routes first, then splits its days between its jobs by share, and each job divides over its own tiles. (#154)
3. A unit walks together: each of its people pays every step, so a scout walks at one person's pace, as a camp does. Its searching and trail work are not walking, and its people's labour for them is pooled. (#154)
4. An army trades at the market its stall is at, or one it stands on, that isn't a rival civ's or on a store of its civ: it brings the wares in its pack, only as many as buy its pack's room less what its stall holds, and the food it buys waits at its stall. (#356)

---
