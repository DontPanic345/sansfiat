# Scouting and trails

A scout finds and improves routes across hard country. Every rough tile hides how cheap a
trail could make it, and a mountain hides whether it can be crossed at all. Give a scout two
points and it works out the best route between them, revealing only the tiles that could
change the answer, then builds trails along it.

`scout/` is the starting point. Its rules are kept unless this file changes them, and its
numbers are a place to start tuning from.

## 1. Who scouts

1. Only a civ scouts, so scouting comes after founding. A scout is a civ's unit, an actor
   (`actors.md`), made, fed, moved and disbanded like any unit (`founding.md`, `supply.md`); clans don't scout. Each civ
   starts with one scout. It forages along its route, so it seldom draws on its line.

## 2. Hidden costs

1. Each forest, hills and mountain tile has a hidden trail cost, fixed when the map is made:
   what a trail brings its move cost down to. A trail can bring forest and hills down a long way,
   and costs work to build, more on rougher ground. A mountain keeps a high cost even with a
   trail, and takes the most work.

2. A mountain can be crossed only where a bridge would span it, and only a few can. Bridge span
   is a technology later; for now every civ has the shortest span. A trail brings flat land down a
   little; walking wears one there, and a scout builds trails only on rough ground and mountains.

3. A mountain with no trail is closed to everyone but a scout. A mountain with a trail is open
   to everyone: a clan, an army, a supply line and a rival's units all walk it, at its trail
   cost.

## 3. Trails

1. A tile has one trail, however it got it. Clans wear one by walking a round (`clans.md`), or a
   scout builds one. Either way the trail brings the tile to its hidden trail cost. Only a scout
   puts the first trail on a mountain; once it is there, the traffic over it keeps it worn as on
   any tile.

2. Trails belong to the tile, so everyone uses them, enemies included. Any trail nobody uses
   wears away, as worn trails do now, and a mountain whose trail has worn away is closed again.

## 4. Knowledge

1. What a civ's scouts reveal is known to the civ, its allied clans and its allied civs.
   Revealed costs are the only thing hidden: there's no fog over terrain or food.

## 5. A route

1. The player selects a scout, picks a start (a city, say), then a target: an ally for a trade
   route, an enemy for a sneak attack. The scout keeps two routes in mind:

   - **known**: the best route it can be sure of, pricing every unrevealed tile at its bare cost.
   - **possible**: the best route the unrevealed tiles allow, pricing each at its cheapest trail.

2. While possible is cheaper than known, it reveals tiles on the possible route that could
   close the gap: impassable tiles first, since they decide whether a route exists, then the
   biggest saving. Once no reveal can help, it builds trails along the known route. A route with
   no way through ends with "no route can exist".

3. Revealing a forest or hills tile takes a little labour; revealing a mountain takes the
   scout's whole turn.

4. The scout should work outward from where it stands. Along a mountain range it checks the
   nearby mountains before crossing to try the far end, rather than walking back and forth
   between the ends as `scout/` does.

## 6. What the player sees

1. The page shows the revealed tiles, both routes with their costs, and trails being built. The
   event feed carries what the scout finds: a route found and its cost, no route can exist, a
   trail built.

2. The player gives every order through the page's own controls: select a scout, set its start,
   set its target. Debug views stay, but nothing in play needs them.

## 7. Out of scope

1. Fog of war.
2. Bridge span as a technology.
3. Alliances themselves: until they exist, knowledge is the civ's alone.
4. Several scouts sharing one route.

## 8. Decided

1. Trails, worn or built, make a route cheaper; a marsh trail only bridges its river. (#74, #76)
2. A trail brings plains and coast to three quarters of their bare cost, worn by traffic as on rough ground; marsh and desert gain nothing. The scout builds no flat trail. (#153)
3. A mountain tile a scout has bridged is walked by every actor at its trail cost: a clan, an army and a line, as well as the scout. (#337)

---
