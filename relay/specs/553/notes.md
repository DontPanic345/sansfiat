# #553 notes

## spec → builders
- `probe.diff` applies to `b5def2c`. Its arguments are read first match wins, so don't repeat a name.
- The sketch's brew days ride on `nursing`; the finished rule gives them a row.
- `home_pull` must apply to staying as well as to each step, as the sketch does: it is inside `homes::step`'s `value`.
- Armies are never paid in beer: `exchange.rs` pays only a ware its market traded, and only civs' stores want beer.
- A brewer at a civ's market shows 0 beer at the turn's end: the levy took it. Its Brews row is where it shows.

## build-1 → later steps
- The draw is `15 DAY` (the sketch's 20 labour units), not the 20 `DAY` the first briefs said (`stages.md`).
- Readings (`stages.md`) are not `probe.md`'s on the retro maps: the finished rule reads above the sketch there.
  Compare with `stages.md`'s bold rows. Nudging a number by a millionth moves atciv200 by up to 100: trust means.
- build-2: `Clan.brew` is days, `Clan.brewed` the beer made (not in `inspect`'s JSON: derived). `Market.feast`,
  `Market.feasted`, `Civ.beer` (left out of the JSON at the default), `Ledger`'s `feast` cause, `EventKind::FeastHeld`
  (`civ`, `market`, `amount`). `feed.js` and `sounds.json` have no `feastHeld` entry yet; `wareRows` words beer as obsidian.
- A clan plans its brewing before the harvest; if it reaps less, the days are spent and less beer is made.
- Already so on main: a world read back from its JSON drifts unless floats parse exactly. `core`'s tests use
  `serde_json`'s `float_roundtrip`; the game loads by replaying, so it isn't affected.
- `judge_goods` counts only dug goods (salt, obsidian), so beer is not in its rows. build-4's beer group is its own.

## build-2 → later steps
- Page proof is `page.md`; `www/play/feast.mjs` stages it. A staged clan can be `settled` (`ClanSpec.settled`).
- The page's "days" are the engine's labour units, as its Route and Fields rows are: a beer reads 0.67 days (`0.5 * DAY`)
  and a full feast +20 days (`15 * DAY`).
- The Feast row's "n clans drank" counts who goes to the market at the turn's end, so it can differ from the feed's
  count by a clan that split or came since.
- build-3: in Gold's small 9 no starving clan holds beer (the sketch's 425 does); watched, clans 477, 503, 517 do.
  With the beer gift at 0, Gold falls at +22 to Red with no army raised.
- build-3: the jar (`map/layers/feasts.js`) sits over the capital's centre ring at whole-map zoom; it reads, and is
  large beside the clans there.

## build-3 → later steps
- Readings and the reasons are in `canvas.md`; compare build-4's rows with its bold row, not `stages.md`'s.
- `beer::draw(m, cost)` is no longer in `markets::desire`: it fades with the route's cost. `Market.usual` is what clans are used to. The view has `feast_days` on a
  festival and `days` on a civ's `feasts`, both below 0 when the beer runs short.
- Starving is +0.41 on the retro seven, near the half-point bound: the 24 held-out maps could go over it. If they do, `far` is the number to lower (16 reads +0.07
  there, with fewer clans).
- Doubling the beer gift adds little, as most stores run out. More beer would have to come from brewing (`BREW.hold`), which isn't tuned here.
- `live.mjs stepper Raise 4 go` raises nobody and says nothing in the lines I read; `button "Raise…"` then `press 'button[data-role="go"]'` works.

## review → later pieces
- What a market's feast adds or takes never fades to exactly 0. Ask `beer::held` and `beer::missed` whether to speak of it, not `feast > 0`.
- The AI pours 4 a turn whatever its store holds, so stores run dry and crowds come and go. The ideas issue has the question.
