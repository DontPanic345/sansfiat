# #553 Beer: spec

**Question.** Does a feast move clans to a civ's markets and turn capitals into towns? In a sketch on main, yes. On the seven
retro maps clans at a civ's markets at +200 go from 285 to 365 and capital towns from 3 to 5; on twelve maps nothing was
tuned on, from 450 to 524 and from 3 to 7. Starving stays at main's level (`probe.md`; the sketch is `probe.diff`). Spec-review ran it on 24 more small maps: 835 to 1055, and 9 to 13.

## What the piece delivers

1. **Beer**, the ninth row of `GOOD`: weight 0.5, spoils 0.3 a turn against a food's 0.1, not eaten, `Use::Feast`.
2. **Brewing**, a row in the jobs table (`Job::Brew`), for a settled clan with fields that isn't starving. It takes half a day
   a beer and turns one grain into one beer, until the clan holds half a beer a person: at most about a fourteenth of its days. It uses only spare grain: past what the clan eats in full
   (`CLAN.diet_share`), and only as much as leaves it fed.
3. **Beer reaches a civ** by the levy, as salt does, up to a cap a store. Its capital's market can buy it too, as it buys salt, but in the
   sketch hardly ever does (7 market-turns over six maps): its own brewers fill its cups.
   No clan wants beer to keep, so a clan at no civ's market holds a little and it spoils.
4. **The feast.** Each turn each of a civ's stores gives beer at its own market, up to `Civ.beer` (default 4). Every clan there
   drinks, by its people. A clan not the civ's leans to it as for a gift of `FEAST.worth` (3) food a beer.
5. **The draw.** `Market.feast`, 0 to 1, is how full the cups were: beer given over a tenth of a beer a person, smoothed over turns
   as `activity` is. A full feast is worth 35 days more to a clan beside it choosing its festival, less with the walk and nothing at 18 days;
   a feast short of what clans are used to is missed, and stopped it takes from the festival's worth (build-3, `canvas.md`). It is worth food to a clan
   choosing its home, most at the market's door and less with each step away.
6. **The lever:** `Action::SetFeast { beer }`, and `Beer −1` and `Beer +1` on the civ's panel.
7. **The feed** names a feast when one starts: "Gold holds a feast at (q, r): 9 clans drink its beer".
8. **`Config.beer`**, on by default. Off, nobody brews and the world is main's.
9. The page, the text view, and the sweep's no-beer control with the judge's `beer` group.

## Shape: Easel and Canvas, not Clay, Kiln and Glaze

The piece suggests a clay for the good and the job. The sketch settled both: the core is a row, a job and a term in two
choices, all running and measured, so a clay step would hold nothing hard. What stays open is what a feast should be worth
and how it plays, which is judged in games on the finished rule: a canvas. The rule and the page are easels under it, and
a last easel takes the long readings.

The play step plays **small 9, leading Gold** (civ 349): its capital's market has one clan on main and seventeen by +9 with feasts.
Gold has no army at the pick and falls by +20 if it raises none.

## Left unsettled

- **What a feast is worth** (build-3): the draw, the home pull, the default gift, and whether giving beer is a choice the player feels.
  The starting numbers meet AC3 in the sketch. Between nearby settings capital towns on the seven maps vary from 3 to 7, so no
  number is to be picked by that count alone.
- **How a feast looks on the map** (build-2 draws what its brief fixes; build-3 looks at it in a game).

## Decisions the piece left open

1. **Only spare grain is brewed**: a clan never goes short to brew. Brewing all its glut starved clans.
2. **The feast is for everyone at the market**, the civ's own clans too; only the others lean for it. So a capital with only its own clans still draws.
3. **A civ sets one amount, and each of its stores gives up to that at its own market.** A settlement feasts on its own beer.
4. **Beer is a gift apart from food**: its own number and buttons. Units and Keep don't hold beer back, since nobody eats it.
5. **Design says (farming.md, Decided 4) a home is weighed "with no tie toward a festival".** A feast is now one: without it a feast fills the market
   and no capital becomes a town, on either map set.
6. **A feast draws any clan in reach**, a rival's too. A rival's clan goes home when the beer stops.
7. **A clan doesn't want beer at a market.** Only civs' stores buy it, so a clan's beer is worth something only near a civ.
8. **Every civ starts giving 4 beer a turn, and the AI leaves it there.** A player who does nothing still feasts if a brewer comes.
9. **The page names a feast when it starts**, and again only after ten turns without one. Feasts run for hundreds of turns.
10. **AC3's main reads 3 capital towns of 17 today**, not of 15. The bound is the control in the same sweep.

No open idea belongs to this goal, so none is taken.

## What the review runs

- `checks.md`, line by line, on the page at small 9.
- `judge.md` (build-4) against `probe.md`, the 24 maps nothing was tuned on among it. No second sweep unless the review changes a rule.
