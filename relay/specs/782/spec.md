# #782 Fixes for M6

The seven findings restore the existing herd, pack, scout, gift and trade rules. The issue's acceptance criterion also requires a failing stage repro on main for each. Current main is c55761c. Three behaviours already pass there, including the exact route order in the finding. The owner needs to decide their negative control before the crew builds. The evidence and the historical controls are in `spec-review.md`.

## The build

Henry Ford. One build owns the seven repros, their fixes and the readings. The checks give each a world state, an action and an observable result. The coupled market and labour cases use the same two clearings, so one session can check both ends of the trip. Play is none. The review runs the page script in `checks.md`, including the led medium 8 scout order and the watched medium 9 market. It compares the paired game evidence with the seven stage results in `readings.md`.

| Finding | Rule and implementation |
|---|---|
| F1 | Harvest takes no breeding stock when herding work carries nothing. Hunger still takes its existing lean share. At zero stock the existing notch releases the herding share. |
| F2 | Combat and disbanding already remove animals with the people. Complete the requested store transfer in pack loading. A packed army above the cap on an open supply line puts the excess after wear into that line's store. |
| F3 | Both views already use the planned walk cost. Bound the text renderer's regression test on a planned pass with no trail. |
| F4 | The hint already compares walking costs from the stores and skips unreachable markets. Pin both reachability and the ordering of reachable walks. |
| F5 | A tried empty route already gets no credit, even during its trial. Exercise the actual trip record and next job choice on the stage. |
| F6 | Price what the owners posted once. Fit the visiting offers at those prices and allot the goods using the market's own rationing. The largest possible holding of each good is the greater of the visitor's brought amount and its demand. Demand scales with the offer at fixed prices. Scaling to this weight bound protects the return even when several visitors share buyers. |
| F7 | A clan that cannot load after its household and the prior levy have kept their share works the turn at home. Use the actual larder, wear and reap. A load reserved after the levy at an earlier home festival remains available at departure, including when the clan buys more food there. A load can come home unsold. |

## Decisions and evidence

The whole posted supply sets the price when a visitor needs to cut its exchange. A reserved outbound ware can leave even if food subsequently bought at the home festival would raise the household's desired keep. The household gets first choice when packing, and the levy keeps its existing precedence. Staying produces an empty route observation for its next choice. These implement the issue's trade findings without a new price band, economic cutoff or tunable rule.

`cases.txt` and `sketch.diff` are the first experiment. Its counts include paid empty trips. Use `spec-review.md` and the reviewed experiment for the build. The timing of naturally occurring events can move after a correction. The readings name the actual clan or army, the turn and the before/after on each revision.

The stage assertions, compact source split and updated replay pins belong to build-1. The only owner choice outstanding is the AC1 comparison for behaviours already present on main. No design prose changes or milestone ideas are included.
