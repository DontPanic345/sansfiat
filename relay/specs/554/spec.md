# #554 Jobs and trade: spec

**Question.** Can trade between markets come out of what clans already do? In a sketch on main, yes. A clan with salt nobody at its festival wants walks it to
the next market and brings food back. On 24 small maps nothing was tuned on, salt is found 3.5 steps from its source against 3.1, obsidian 3.3 against 2.7, and 13% of
ware sales are of goods from another market against 4%. Starving rises about half a point (`probe.md`; the sketch is `probe.diff`).

## What the piece delivers

1. **One way to build a clearing's rows.** `markets/clearing.rs`: a `Row { owner, brought, kept, worth }` for every clan, trader, army and civ store. No branch builds its own.
2. **Trading, a row in the jobs table** (`Job::Trade`). It gathers nothing. Its days walk a route between the clan's festival and a second market.
3. **The route.** The cheapest path between the two markets' tiles a line of the clan's civ could take, at most 20 days there and back for one walker. A clan of no civ has no rivals, so nothing cuts its route.
4. **The loads.** The trading days over one walker's walk there and back are the walkers a year, and may be under one: a walk made every few years. Each carries what a clan's walker does, herd and all.
5. **What it carries.** Out, the wares it can spare that are worth more at the far market, best for their weight first. Back, whatever that market's clearing gives it.
6. **What it values.** At each of its two markets a trader values a ware at the more of its own use for it and what it would fetch at the other. So it buys salt where it's cheap to sell where it isn't, with no rule that says so.
7. **The share.** It moves a notch (0.05) toward what feeds the clan best, as fields and herds do, by what the route returns: the goods back less the goods out, at its festival's prices, smoothed. A new route goes by an estimate for five turns. A share rises only while its loads are full. A route that doesn't pay is dropped, and the clan rests ten turns before another.
8. **The cut.** A rival's land or held ground across the route, with no way round in reach, cuts it, and so does the far market becoming a rival's. The clan makes no walk that turn and the feed says whose land it was.
9. **The page**: the flow layer draws routes with goods moving along them, the clan's panel says what it trades, a cut is a cross on the map. The text view says the same.
10. **`Config.trade`**, on by default; off is main. The sweep's control and the judge's trade group.

## Shape: Clay, Kiln and Glaze, as the piece suggests

The clearing's rows and the trading rule are one clay: every other step reads its `Trading` state, and it has to be fast. The page is a kiln. What a route is worth is the glaze, tuned with
the page there to watch it. The sweep's control and the long readings come last, as a second kiln, because they measure the tuned numbers.

The play step plays **small 2, leading Blue** (454): clans trade to its capital's market from the first turns, and its land cuts routes.

## Left unsettled

- **How to make it fast** (build-1): the sketch adds 30% to a large turn. The bound is 5%.
- **What a route is worth** (build-3): the notch, the margin, the estimate's trust, the rest, the reach. Two things to bring down: starving, and routes dropped within ten turns.
- **Whether any clan becomes a trader in play** (build-3). None does in the sketch; the most is 0.40 of its days.
- **How moving goods read on the map** (build-2 draws them, build-3 looks in a game).

## Decisions the piece left open

1. **Nobody trades before the pick**, as nobody farms or herds. `clans.md` puts traders out of the pre-game.
2. **A route may be walked less than once a year.** The festival walk keeps its one walker at least; a trading route's cost follows its load.
3. **Only wares set a trader's price** (salt and obsidian). Food comes back, but is not carried out to fill a load: that lost food in the sketch. Beer isn't traded on a route: only civs want it, and it spoils.
4. **The walk is priced by the load going out**, as a festival's walk is. So food can come back at no more cost. Pricing the way back by weight would end trade: a walker brings two food home for a walk that costs twelve.
5. **A rival's market is out of reach to a civ's clan**, as it never ends a line. A clan of no civ may trade there.
6. **A clan belongs to its first festival only**: people, merging, the levy, gifts and feasts stay there. It adds nothing to the far market's attendance. It does lean by trade to a civ whose market it trades at, near or far, as `clans.md` says.
7. **A civ's own clan doesn't trade**: it lives on the capital and keeps its market.
8. **A starving clan takes up no route**, and keeps one that pays.
9. **A trader is a clan whose trading takes all its days after its walks and brewing.** The page calls it one from 0.95.
10. **A trade crosses when a row sells a ware last traded at another market**, read from its lots. The control has a few of these already, from levies, armies' pay and clans that change festival. Food has no lots, so it isn't counted.
11. **AC3's "further from their source" is the judge's steps to the nearest source**, salt and obsidian each.
12. **Design says (goods.md, Decided 4) clans don't walk to a second festival.** The piece ends that. The review rewrites the ledger line, and `goods.md` §7's "no traders" with an entry of its own.

No open idea belongs to this goal, so none is taken.

## What the review runs

- `checks.md`, line by line, on small 2's page.
- `judge.md` (build-4) against `probe.md`, with 24 maps nobody tuned on. No second sweep unless the review changes a rule.
- `bench --size large 8 --after 50` beside main, if build-3 changed what a turn weighs.
