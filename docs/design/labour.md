# Time, distance and labour

How far is the next town? A day's walk. Distance is measured in time and pace, and so is
everything else a person does: the day is the yardstick, and every rule that spends labour,
walks a route or carries a load is priced in it.

## 1. The day

1. A **day** is one person's labour for one day. A turn is a year, and a year is a fixed
   count of days (`engine/core/src/data.rs`); nothing in the rules counts seasons, and
   `clans.md`'s rule stands: a turn is however long the seasons take to average out.
2. Each person gives the actor they belong to that many days a turn. Walking, gathering,
   tending a field, carrying, guarding, searching and fighting all spend them, and a day
   spent one way isn't spent another.
3. A person eats every day whether they work or not.

## 2. Distance

1. A **tile** is a day's walk: what a person crosses in a day along a marked route, carrying
   nothing. Rough ground takes more days; a trail brings a tile back toward one day,
   whatever the ground, so a trail makes a difference everywhere, plains included.
2. A route's cost is days there and back, as `actors.md` says, and every actor pays it the
   same way.

## 3. Carrying

1. A person carries a load up to a weight, and up to a bulk past which more is awkward
   whatever it weighs. Grain and most food hit the weight first; fodder and straw the bulk.
2. Carrying a full load takes more of the day than walking empty: a loaded walk costs more
   days per tile.
3. A full load is some days' food. So food walks a few tiles at most before the carrier has
   eaten what he carries, and a surplus is worth more the nearer the mouth it feeds. That is
   why towns sit a day apart, and why the market comes to the farmer before the farmer walks
   far to the market (`farming.md`).

## 4. Land

1. A field is sized by the days it takes, not by the tile: a person tends only so much land
   in a year with hands and a hoe, and more once an animal pulls for him (`animals.md`).
2. A tile is far bigger than anyone works. What limits a tile's fields is the land that will
   take them (river-side, floodplain, later irrigated ground), and the days its people have.

## 5. Supply as a flow

1. A supply line is a **flow**: food per turn, which is the days put on it over the days a
   round trip takes, times what one person carries. Longer and rougher lines carry less for
   the same labour; trails raise the flow, pack animals raise it more (`animals.md`).
2. Round a civ there is a **ring**: inside it an army's line brings more than the army eats
   a turn, with days to spare for fighting; at its edge every day goes on staying fed and
   none on fighting; outside it the army lives on its pack and the land. The ring is drawn
   from the civ as it stands, from every tile a line may start at, and it moves as the civ
   does. The page draws it when an army is selected.

## 6. What it needs first

1. Every actor's labour, walk, pack and store already run through `actors.rs`. This file
   changes what the units of those numbers mean, so that a day is one number everywhere and
   the move cost of a tile, the labour of a person and the food of a load are read against it.

## 7. What it isn't

1. Not a calendar. There are no seasons, and no turn is longer or shorter than another.
2. Not a speed stat. Nothing moves faster than a person except what carries him (`animals.md`).
3. Not a hard limit on reach. Reach runs out because days do.

## 8. Decided

1. A trail on flat land costs one day's walk; bare plains cost a day and a third, forest and hills two and two thirds, marsh and a pass four. No reach changed with the unit. (#154)
2. A walk is paid by every person who walks it. A clan's festival walk takes one walker for each 2 food it carries there, and at least one, so a clan of twenty carrying its fill pays more than a clan of two. (#154)
3. A clan going to its festival brings its first load of 2 whatever it has, with the walker who goes anyway, and each further load of 2 from its surplus (the food beyond a food a person) while what it trades for at the market's last prices is worth more than its walker's days. A clan on its festival's tile brings its whole surplus, or its first load if that is more. No fixed cap. (#426)
4. A child costs its clan days out of the next year's labour, as a route's days do: four days for a gathering clan, which carries its children on its walks, and a day and a half for a settled one. (#426)

---
