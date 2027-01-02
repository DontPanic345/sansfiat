# #782 Fixes for M6

## What it delivers

Seven findings, each working as the line it names says, each with a test. Three still fail on main (c55761c) and need code. Four were fixed inside later pieces and hold on main: they need a test that pins them.

| # | Finding | On main | What this piece does |
|---|---|---|---|
| F1 | A herder loses its whole herd | Half fixed: a clan with no animals gives its share up (`herds::notch`), but a turn with no herding days still empties the herd | `herds::take` takes nothing when the land carries nothing |
| F2 | An army keeps more than one pack animal a person | Fixed at the cause in #812: the fallen and the disbanded take their share (`fight::fall`, `muster::disband_kind`). 0 army-turns over on 16 maps | A test |
| F3 | A route order hangs the text view | Fixed in #822: the view and the page share `units::route_turns` | A test |
| F4 | The gift names a market no one can walk to | Fixed: `gifts::gift_near` ranks by the walk and skips what it can't reach | A test |
| F5 | An empty route keeps and grows its share | Fixed in #839's review (`trading::empty`, `learned`) | A stage test over turns; the unit tests stay |
| F6 | A visitor wrecks a market's prices | Fails | The market clears once with the whole offer there, and a visitor's trade is then cut to its load at those prices |
| F7 | Traders walk with nothing | Fails | The load is set aside before the home festival sells it, and a trader with nothing to carry stays and works |

## Shape

Henry Ford, as the piece suggests: one `ford` step. `sketch.diff` is the three code fixes, run on 16 maps, so the build has no method or number left to find. Splitting it would make a second session reread the same clearing for a few tests.

## Settled by running

`cases.rs` counts each fault; `cases.txt` has main and the sketch. All AI, pick to +200, 16 maps (the seven retro maps, small 48, small 200 to 207; the last eight were never used in tuning):

- Herder-turns with no animals: some on 15 of 16 maps on main, 0 on all with the sketch.
- Route-turns that offered nothing: 763 of 15,682 on main, 13 of 17,068 with the sketch.
- Market-turns with obsidian past 100x: 2,163 on main, 261 with the sketch. Those where a visitor brought some: 116 to 9.
- Starving clan-turns: 5.8% on main, 5.7% with the sketch, the mean of the 16 maps; it moves both ways by map.
- Medium 9, market 350, turn 297, the finding's own case: obsidian 26,667.7 on main, 1.7 with the sketch.

**Why the prices ran away.** The old clearing shrank a heavy visitor's offer and cleared again, up to 12 times. A smaller offer sells dearer, so the walkers' small load ended up bought with a crumb of obsidian, and the crumb set the market's price. Keeping crumbs at home (`relay/specs/554/review/crumbs.txt`) refused fair small sales. Clearing once with the whole offer gives the price of what is really there; the trade is then undone in part, at those prices, among those who hold what the visitor sold. Every owner's goods still balance exactly, and the tests in `core/tests/trading.rs` pass unchanged.

**Why traders walked empty.** Their own festival sold the load before they left, or the household kept it, or the levy took it, or the re-clearing trimmed it to nothing.

## Decisions

1. The piece says each test fails on main. F2 to F5 no longer fail there, so their tests pass on main; the build shows each one failing with its fix undone.
2. A visitor sells at the price its whole offer makes, and only as much as its walkers can carry the return for. Buyers there get less than they'd take at that price.
3. What a trader is about to carry isn't for sale at its own festival that turn.
4. The levy still comes first (`goods.md`, Decided 2). A trader whose load the levy will take stays home and works its days.
5. A trader that stays home counts as an empty trip, so its route ends the next turn.
6. A turn with no herding days leaves the herd as it is, neither bred nor culled. It can still be eaten into by a hungry clan (`HERD.lean`).

## Left alone

- A herd on a turn with very few herding days is still culled to half of what those days keep (60 to 105 clan-turns a map, on four maps, lose over half, divided clans included). That is the rule as it stands.
- Salt at the price floor, and obsidian gluts between a market's own clans, happen with trade off too. They are most of the 261 left.
- None of the open ideas is taken: each needs a rule the owner would choose.

## For the review

Read `checks.md`. Play is none. The game that shows most is medium 9 watched, turns 294 to 312; small 2 at turn 287 shows the herd.
