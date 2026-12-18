# #638 build-4 · The AI wins and defends clans

The planner gives separate clan homes to its armies. It scores homes by the clan's people, the route's march time, the extra turn to free a rival clan, and distance from the army's store. It uses a short list for exact route checks and keeps a party on a home through the second turn when it has just freed the clan. A rival already on its way changes the value of a march. The planner checks strength at the home, screens nearby rival reinforcements for a two-turn occupation, and gives reachable threatened or recently freed home sites priority.

The first army covers threats to the claim and can take an exposed capital. When parties are out and it has no such target, it guards the capital. The levy and reserve checks govern every raise. While there are targets near the capital, it can send up to three separate parties once the first army reaches party size. Away from rival capitals and incursions, the main army stays at party size. The claim still widens toward clan homes, supporting the supply line and the alignment of clans already won. The claim never joins a clan. Clan planning uses ordinary orders and draws no random numbers.

The planner remembers the former owner from the latest recent freeing event. A former owner can prioritize recovery while the clan remains unaligned. No state fields or save schema change, so version 35 stands and the digest pins move.

## Watched games

Each game runs with all civs on the AI through pick +200 using `sansfiat run --seed N --size S --turns PICK+200 --events-json`. W counts army joins, F counts freeings by that civ, and R counts army joins that restore the clan to its former civ following a freeing. R is part of W. The claim motion column comes from [base.md](base.md) on `origin/relay/638-base` and adds the land joins and leaves.


## Small 2 in Chrome

I opened `www/play/live.mjs start '?size=small&seed=2&run=1'`, pressed **Watch all three** at the pick, and ended six batches of ten turns. The [pick](canvas-small2-pick.png) and [+60](canvas-small2-plus60.png) show the pale sites gaining Red cloth across the western ridges and the northern corridor, Blue cloth around the eastern basin, and Gold cloth on both sides of the southern strait. The feed identifies Blue's army winning clan 330 on turn 290 and Red's winning clan 56 on turn 310. Gold's army frees clan 529 from Red at (-10, 0) on 319 and wins it on 320. Red's selected army 585 at turn 341 says “marches to free an exposed rival clan 282 at (0, 2)” in its reasons. Its pack held only 0.21 food and its line carried 0.53 a turn, showing how tenuous the longer walks can be. The staged `node www/play/won.mjs` page proof also passes on this build.
