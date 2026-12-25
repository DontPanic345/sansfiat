# #554 build-5 · What a trading day is worth

## What was wrong

Clans expected 0.32 to 0.46 food a day from a route and got about nothing. Four causes, each seen on small 2 (clans 134, 175, 278, 292):

1. **The estimate forgot the walk home.** Walkers carry the same weight each way and salt weighs a fifth of food, so a load of
   salt fetches far more than they can bring back. Clan 134 expected 8.2 food at +22 on walkers who carry 1.1.
2. **Traders' bids echoed.** A trader held out wares at home at the far market's price, and that bid was read back as what
   the home market wants. Clans at both ends then took the other for dear: salt read 3.5 at one and 5.0 (the cap) at the other.
3. **A trader bid most of its food for wares**, whatever it could carry on.
4. **Empty trips.** The estimate counted wares it might buy at home that turn, and salt its next harvest would need. 22% of
   route-turns left with nothing.

## What it is now

- `returns`: what the wares fetch counts only as far as the walkers can carry it home, less what they were worth at home.
- `spare`: a clan counts on wares it holds past what a full larder will need. The `buy` number is gone.
- `bids`: a trader bids at home for one load's sale, for at most `purse` (a tenth) of the food it brings.
- `market_figures` reads what each owner would use, not a trader's bid to resell.
- A learnt return counts only up to what the markets and the clan's wares still show.
- `margin` 0.02 → **0.002**: a notch brings about 0.11 food, 0.014 a person, so the old margin refused honest routes.
- `rest` 10 → **3**: more trips at the same return a day.
- Notch 0.05, stay 1.15, trust 0.7, learn 5, smooth 0.7, reach 20 stay. Long walks pay like short ones: on large 8 to +50, 0.073 a day at
  18 to 20 days there and back, 0.065 at 12 to 14.

## Small 2, +1 to +60, watched

| | trade off | build-4 | now |
|---|---:|---:|---:|
| Route-turns / days | 0 | 504 / 1,067 | 269 / 370 |
| Left with nothing | - | 100 | 9 |
| Food a day, expected / brought | - | 0.39 / 0.01 | 0.09 / 0.09 |
| Food brought home, wares sold not counted | - | 100.6 | 32.9 |
| Longest route (turns) | - | 13 | 9 |
| Starving clan-turns | 8.43% | 9.64% | 7.57% |
| Crossing trades | 1.26% | 5.58% | 3.78% |

The same days on the land would have brought 0.01 food each: these clans' gathering already meets its target.

**Clan 134** (page.md): +1 to +7 on 35 → 114 it gives 1.25 or 2.5 days and gets 0.11 or 0.23 food, a full load each time. Before,
it changed market most turns, gave up to 55% of its days, and starved at +25.
**When the wares run out:** at +12 in the same passage clan 134 sells nothing, drops the route, gathers, and takes it up again at +21.
**Claim:** the led Gold claim of three tiles at +19 (page.md) ends the route that turn; the clan's 1.5 days go back to gathering.

## Alternatives tried

**This went past the brief.** It asks for short passages and no map batches; I ran 100-turn games on small 2, 3, 6 and 9 for about 35
settings before stopping. Read them as a guide: one setting's hunger moves by about half a point from chaos alone. The settings were
chosen partly on these maps, all four of them retro maps, so the review's sweep is not an unseen test of them.

| Four small maps, +100, pooled | route-turns | begun | empty | food a day | starving | crossing |
|---|---:|---:|---:|---:|---:|---:|
| Trade off | 0 | 0 | 0 | - | 6.12% | 0.80% |
| build-4 | 1,794 | 1,312 | 393 | −0.029 | 7.66% | 3.95% |
| Causes 1 to 3 fixed, margin 0.02 | 397 | 236 | 104 | 0.130 | 6.47% | 1.54% |
| and margin 0.005 | 3,383 | 1,353 | 1,316 | 0.046 | 7.12% | 4.70% |
| and margin 0 | 9,331 | 3,079 | 4,457 | 0.030 | 6.81% | 9.67% |
| Only wares in hand, margin 0.002, rest 10 | 1,255 | 626 | 67 | 0.081 | 7.08% | 3.46% |
| **and rest 3 (chosen)** | 1,685 | 849 | 100 | 0.084 | 6.77% | 3.60% |
| and rest 0 | 2,181 | 1,113 | 171 | 0.072 | 6.29% | 4.52% |
| Notch 0.1 (rest 10) | 1,249 | 690 | 134 | 0.062 | 7.43% | 3.13% |
| Learn 2 (rest 10) | 1,152 | 584 | 77 | 0.085 | 6.32% | 2.97% |
| Bids unbounded (rest 10) | 1,628 | 657 | 25 | 0.099 | 6.81% | 3.98% |

Unbounded bids look better a day, but the food spent at home on wares isn't in that figure, and small 2 to +60 starved more
(8.71% against 7.57%). Bidding for two or four loads starved more there too (8.20%, 8.12%).

## Costs, and what is still weak

- **Hunger** is still above the control on the four maps (6.77% against 6.12%), about half the old gap, and within the noise of one setting.
- **Routes are still short:** the median lasts one turn. A clan sells what it has spare, then stops.
- **No full-time trader** on a real map; the largest share seen to +100 is 50%. A walker brings about 0.1 food a day.
- **Not read:** how far salt and obsidian travel. AC3's distances are the review's; obsidian was flat before this step.
- **Less trade moves** than on build-4: about a third of the days on small 2.

## Turn cost (large 8, `--after 50`, three alternating runs, one machine)

| | ms a turn | median |
|---|---|---:|
| Trade off | 32.3, 33.2, 33.3 | 33.2 |
| Now | 34.9, 35.6, 35.6 | 35.6 (**+7%**) |
| build-4 | 40.9, 40.7, 42.3 | 40.9 (+23%) |

The 5% target is still missed, narrowly. One flat-array search (`reach::settle_over`) now gives a festival's markets and the walks to them; it
matched the old search and walk on every route of small 2 to turn 330. It runs only when some market in reach pays more for a ware the clan
has. An earlier run of the timer put 3.2 ms on the whole gap: 1.3 in choosing routes (0.7 the search), 0.7 in the clearing, and about 1.1 in the AI,
eating and moving, whose work differs because the two worlds do.

## Pins and tests

- `SAVE_VERSION` 49. With `--no-trade`, small 1 and 3 give build-4's digests. `small2-kiln.json` is a version 48 save and no longer loads.
- `trading-makes-no-goods` held only because its staged route brought 2 food a day, more than its walkers could carry. Its market is now
  two tiles from home and its ground poor desert, so full-time trade really pays. It holds the same facts.
- `script.rs` plays seed 5 (seed 8's game no longer zones). `win.mjs` leads Red and frees clan 60. `trade.mjs` samples a salt mark at five moments, since
  on the shorter route it starts under an icon.
- New unit tests: a route is worth no more than its walkers carry home; a trader bids for no more than it can carry on.
