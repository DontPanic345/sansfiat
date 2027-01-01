# Clans and the pre-game

The pre-game spreads a light population over the world before play starts, so wherever a
player could get to, people already live. As they settle, small centres grow up around
fertile land on their own, with festivals where people gather. Once enough of those centres
have formed, the game can start.

A clan is an actor (`actors.md`): its labour, territory, routes and market work as every
actor's do. merge4's clans are the starting point. Its rules for diet, growth and dividing are
kept unless this file changes them.

## 1. Time

1. A turn has no fixed length. It's however long it takes the seasons to average out: a year,
   or longer. Nothing in the rules counts days or seasons.

2. Every year is the same for now. Good and bad years are out of scope (see the end).

## 2. Scale

1. Early in the game, the world is sparsely populated, but people live everywhere they can
   reach. Only an isolated pocket, such as an island or a valley cut off by mountains, might
   stay empty. By the end game nearly every tile has people on it, often several trading
   groups to a tile. The engine is built for that end state: per-clan work must not grow with
   the number of clans in the world, and markets exist to keep the number of trading pairs
   manageable.

## 3. The land

1. Each terrain carries a cap of each food it can grow. The foods are game, grain, fruit, fish
   and shellfish.
2. Fertility varies in patches, scaling a tile's caps, so some places are clearly better than
   others. Fertile areas are where centres should form.
3. Food that's taken regrows each turn towards its cap. Game breeds: a hunted-out tile
   recovers slowly.
4. **Depletion.** A tile harvested past what it regrows wears down: its cap falls. It recovers
   once it rests.
5. Foods are spread unevenly. A clan's land seldom carries every food, so clans start out
   specialised by where they live.

## 4. Trails

1. A route walked year after year (`actors.md`) wears a trail. Trails belong to the tile, not to whoever wore
   them, so everyone uses them. A trail nobody walks wears away again.

## 5. Clans

1. A clan is a group of people living off a territory.

2. **Seeds.** The world starts with a few small clans, and the population spreads from them.
3. **Territory.** A clan holds a connected patch of tiles around its home tile.
4. **Labour.** A clan divides its gathering evenly over its territory, as every actor divides
   its labour. Walking inside its own territory costs a clan little, but enough that trails
   still form.
5. **Holding land.** A clan holds land as every actor does: a poor tile takes labour from
   better ones, so it can lower the harvest. A hungry clan swaps its worst tile for a better
   one, so it drifts towards better ground. Home follows the middle of the territory.
6. **Diet.** A clan needs one food per person per turn. Variety counts: any one food counts in
   full only up to a share of what the clan needs, and is worth less beyond that.
7. **Growth.** A clan grows only on what it harvests beyond its need. One that just meets its
   need holds; well short, it starves and shrinks. So the pre-game settles on a light
   population the land carries without strain.
8. **Dividing.** A big clan splits its land and people in two. A starving clan sends a daughter
   off to find land within a few days' walk.
9. **Moving on.** A clan that starves for several turns walks to a better site.
10. **Storage.** A clan keeps a small store of what it didn't eat. The store spoils.

## 6. Taming

1. Clans tame the grain they live with.

2. Grain on a tile a clan holds tames a little each turn, and keeps taming through the main
   game; its grain grows with it. Grain on land nobody holds slowly goes wild again.
3. Fields tame it further (`farming.md`); irrigation later.

4. Tamed grain is what makes a fertile area a centre that can feed a civ.

## 7. Festivals

1. A clan's market (`actors.md`) is a **festival**. Clans have little to trade there, since food is too heavy to
   carry far: they trade people, and later ideas and small goods such as obsidian.

2. **One route.** Each clan walks one route, to one festival, each turn. It changes festival
   when another is worth more.
3. **Forming.** A festival forms where clans in reach have none worth going to, kept a
   distance from other festivals. A clan can hold one on its own.
4. **Going.** Going costs the walk there and back. It's worth going when what the clan gains
   there, plus its desire to gather, is more than the walk costs.
5. **Desire to gather.** Clans want to go to festivals: to see others, and to share their
   surplus. A clan holding a surplus gets a bonus towards going.
6. **Clearing.** The festival clears with the market algorithm and swaps the goods.
7. **Fading.** A festival nobody comes to fades away.

### 7.1 People at festivals

1. Clans at one festival trade people. Starving clans shed people to growing ones, so a
   growing clan there grows faster, and a starving one shrinks faster, than it would alone.
2. A clan too small to stand alone merges into another at its festival, or its people spread
   across the clans there.

## 8. The pre-game ends

1. The pre-game ends once enough centres have formed by themselves. A centre is a clan:

   - a large one, the biggest first,
   - settled at home a while,
   - going to a festival that enough clans come to,
   - with tamed grain on its own land,
   - and far from the other centres: its home is the centre's site.

2. There are always three players for now, so the pre-game waits for three centres. It ends when
   there are three and the people have spread over the land they can reach. A turn limit is the
   backstop. Founding a civ is `founding.md`.

## 9. The proof's question

1. Does a sparse world of clans, paying real labour to reach their food, spread across the land,
   level off, and form centres with festivals around fertile areas on its own, with no rule
   placing them?

## 10. Out of scope

1. Good and bad years, and any year-to-year variation.
2. Buildings, materials and crafts. Only food exists.
3. Work besides harvesting in the pre-game: traders, crafters, farmers. Clans farm from founding
   (`farming.md`).
4. More than one festival per clan.
5. Hidden trail costs and scouting (`scouting.md`).

## 11. Decided

1. Clans grow from this turn's harvest beyond need, not from the store. (#58)
2. A clan whose home is on a civ's land is that civ's from that turn, and changes civ with its tile; only a civ's own clan stays whatever land it is on. (#352)
3. A clan whose home is on nobody's land leans by gifts and trade and joins the civ it leans to most. A civ's clan off its land stays until it leans to a rival. (#102, #352)
4. A clan's home is where it lives, not land it holds: many clans may live on one tile. A clan gathers only the tiles it claims, and never claims a tile another clan holds. (#156)
5. A daughter, or a clan moving on, may go to its civ's signpost instead of its own best site, by chance weighted by the walk and the tile's worth; a clan that can't get there doesn't try, and the first of the civ's clans to live on a signpost founds a settlement there. Nobody is sent: the signpost is a draw, not an order. (#353)
6. Crowding kills: each turn a clan loses a share of its people that rises with the square of the people on its home tile past one clan's size. A lone clan loses none. A death from crowding is not starving. (#426)

---
7. After founding, land no longer makes a clan anyone's: a civ wins a clan by an army that ends a turn on its home with no other civ's army there, which makes an unaligned clan its own and a rival's unaligned, so a rival's clan takes two turn ends, in a row or apart. A scout wins nothing. A won clan stays its civ's after the army leaves, and a freed clan leans and joins by gifts and trade like any unaligned clan. This replaces 2, so Standing is won by sending people, not by painting land. (#547)
8. After founding, a clan still goes to one festival to gather with other clans. It can spend working days carrying goods to a second market, and a rival that blocks the way cuts that trade. (#554)
