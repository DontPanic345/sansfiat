# Build 4 · Home decisions on the front

Engine revision 663bb13, regression tests through b4a64fe. The control is the easel at 5fba04d (the game tree used for build 3's short traces), and its existing led small 6 checkpoints. The historical benchmark reference remains origin/relay/639-base. There is no new sweep in this step.

## Decisions

- A home is the objective. Gather the living people sharing each tile, by allegiance. A fresh neutral resident costs the end of arrival, a rival resident costs that end and another, and the value of taking a rival is twice its people because two Standing numerators move. Rank by people per end, with the actual path's walking time including banked labour when continuing. Ties in the initial ranking go to the lower tile. Re-read the homes each turn, including changes during clan movement; finish an available unaligned household under the army before setting out for a new prize. A claim is irrelevant to who can join. Small 2 at 282 #338 is unaligned on Red land, and at 290 #484 is Blue on Gold land. Both are won by occupation.
- Feed and a cut line keep their usual priority. The search estimates the approach with a bounded march cost map, then checks actual path and opposition in optimistic value order. A destination in the food ring can be fed on stationary ends. Outside it, require food for travel, the occupation and an end to leave. Rivals at the objective, their held ground, and announced arrivals during occupation count against the army's strength. An actual rival camp blocking the path rules it out. The pack and estimates are read anew on the next end. The earlier easel sends a nearly empty party toward an unguarded capital even across a long march. The first trial of the home ranking also does that once its nearby candidates run out. In the final policy the ordinary capital fallback is bounded by the march horizon and fills before a new sortie; a party still forages, pillages and cuts lines under the ordinary rules. At 284 Red #465 gives up a rich co-resident objective with a 1.88-turn pack and goes to fill, arriving at 287. The first trial gained it incidentally by marching toward a distant capital, then lost a warrior to hunger on the return at 291. A feasible opportunity is worth less when it leaves the army unable to maintain itself.
- An actual incoming march to the capital, or a nearby stationary army too strong to march onto, warrants a guard. Otherwise an announced attack on an aligned home within two ends warrants an intercept if the defender can arrive in time, has food, and has at least the fight's retreat ratio of the rival's strength. When more than one home is threatened, protect people per end of approach. Defence takes priority over new wins, and a friendly army already standing at or ordered to an objective releases the others for another task. Predict the incoming army's route even when the defender is presently in its way; the defender may leave that intervening tile. The first trial blocked its own threat prediction, sent Blue #418 to 593 and then 595, and let Red #416 free #116. The final policy sends it to 714 before Red arrives. The interception can still fail in combat, as in the Gold-led attack below.
- The home module owns the grouping, travel, commitment, opposition and ranking. The old land raid chooses land by distance, without the previous preference for a rival clan's ground. The ordinary capital fall, feeding, muster, gifts, claims, fighting and allegiance steps do the actual work. The planner uses Move, and in the stationary case gives no new Move because that would reset entrenchment. AI and Auto call the same plan; the legal-order sink also remains the same. A release marker is a player-visible fact that clears at the next end, so the planner can finish the occupation from the current neutral household even after the marker clears in the AI's turn.

PLAN uses a two-end threat horizon and a rival people's value of two. The former allows an anticipatory defence (small 6 below); the latter reflects the change to both civs' Standing. Food and population use the existing rules and numbers. Focused tests include a rival pair at a shared home off rival land, a new home while the army was ordered to the old one, an alternative when a rich home is held by an equal opposing stack, a defended household, and two friendly armies separating their commitments. The existing capital, land, gift, feed, cut and Auto tests pass. The actual replay fingerprint changes and the save version is 36.

## Goal · The normal page and text agree

**Met.** Run `node relay/specs/639/play-front.mjs /tmp/front-proof` after building the page. Two runs (the second has assertions for army rather than trade, the hold reason, and defensive reasoning at both ends) finish with byte-identical save and reading files, no console errors. The checked-in readings and seven saves are in `front/`. The script selects by cycling the map tile, orders with the normal Raise stepper and right click, uses the End turn button, and inspects the selected clan and army after the ends. It asserts the displayed Civ, freedBy and the named beneficiary of the remaining end.

Small 2 Red, pick 281, raises one warrior #459 and orders Move to tile 307. Clan #429 starts unaligned (6.221785 people), stays so at 282 (7.155052) while the army is at 248, and joins Red by army at 283 (4.114155) as it stands on 307. The next end moves the clan's home to 338; its owner stays Red. The army remains on 307. This march uses the normal pick and the existing claim.

For a rival release the same normal small 2 pick leads Gold, raises two into #459, moves to 410 and holds through five ends. Blue's #300 is on 410 throughout.

| Visible turn | #300 owner | People | #459 position | Page wording |
|---|---|---:|---:|---|
| 281 | Blue | 6.632258 | 69 | Walks to festival 114 |
| 282 | Blue | 7.627097 | 155 | Blue |
| 283 | Blue | 8.507638 | 230 | Blue |
| 284 | Blue | 8.507595 | 346 | Blue |
| 285 | Unaligned, freed by 455 | 9.718954 | 410 | Unaligned: freed by Gold’s army. Staying alone on its home another turn makes it yours. |
| 286 | Gold | 4.707572 | 410 | Gold, no remaining-turn hint |

At 285 Blue's #467 has attempted defence over the preceding two ends, arriving on 410 with one warrior. Gold's two defeat it. Ordinary combat sends Blue back to 443 (0.6 people) and Gold loses 0.2. This is a missed defence, despite the right destination and time; comparable strength matters. At 286 Blue raises another and chooses the 16.1 neutral people at the shared home 502; #300 joins by the army with Gold alone on 410. The clan has divided and starved, hence its reduced population. The release and capture can be predicted directly from the panel. The watched Gold #484 case below proves the same end without a led army.

Native replay of the page saves gives the following identical digests; `sansfiat inspect FILE '#300'` matches the page's owner, freedBy, people and home in both cases. `sansfiat play --game FILE` with no additional actions shows the release line exactly as follows.

```
  clan 300 unaligned: freed by Gold's army; staying alone on its home another turn makes it yours
```

At 286 the line is absent, and the clan roster contains `Gold (yours): ... #300@410 ...`. Red's roster contains `#429@307` at 283. The two watched saves likewise give `civ: null, freedBy: 455` then `civ: 455, freedBy: null` for #484. Both small 6 saves show #116 at 714 and `civ: 411, freedBy: null`.

| Save in front/ | Turn | Page and native digest |
|---|---:|---|
| red-capture.json | 283 | 79909fbb4e240181 |
| gold-release.json | 285 | 2917ad6fa084edec |
| gold-capture.json | 286 | 2326c9164978e502 |
| watch2-release-484.json | 291 | 3a7e21d5e59629ea |
| watch2-capture-484.json | 292 | be5026dcb8b34c48 |
| front-defence.json | 252 | 6593f21979fcb764 |
| front-secured.json | 253 | f635205f1ea4376f |

## D6 · Watch the competing homes and the close front

**Met.** Small 2 watched, at the end of 281 Red #465 chooses #429's home 307, worth 7.2 people two ends away. At visible 282 it stands at 248, with a 3.5-turn pack. Its feasible alternatives are near #338 at 277 (7.0655 people, cost 2.667 days), #435 at 222 (6.2049, cost 5), and the earlier #429 at 307 (7.1551, cost 5.333). #338 is already on Red's claim although its allegiance is free. The next plan raises another warrior, reads 8.1 people at #338, changes its destination to 277 and wins them on that end. At 283 #429 has 4.1142 people at 307 and #401 has 4.4294 at 338. In the next turn's clan movement #429 shifts to 338. #465 orders the shared home, 9.4 people in two ends, and ends at 307 on the approach. At visible 284 the shared home 338 has 9.3741 people, only one step further but a nominal line taking 2.095 times its labour. The 1.88-turn pack cannot cover both the end of arrival and the reserve end. It returns to fill, missing both households over the measured window. Later it takes unaligned #435 on Red land at 289. This is a real alternative, home change and declined objective, with the actual army motion. The focused redirect test isolates the case where a home moves while the old destination remains ordered.

At 290 Gold #467 is at capital 69, with three warriors and 4.0 pack turns before muster. Its feasible candidates include Blue #484 at 134 (4.6 people, cost 3 days, ring 0.667), free #476 at 85 (5.9292 people, cost 5.333, ring 0.952), and free #181 at 212 (7.7351 people, cost 9.667, ring 1.619). The tile at 134 is Gold's claim already (`inspect ... '-10,11' --turn 290`), and the resident is Blue. By the end's population reading the rival is 5.3 people. Four warriors set out, arrive and free it.

| Visible turn | Gold army #467 | #484 allegiance and people | Reason |
|---|---|---|---|
| 290 | 69, 3 warriors | Blue, 4.6000 | Alternative neutral homes present |
| 291 | 134, 4 warriors | Unaligned, 5.2900 | marches to clan homes [484]: 0.0 free and 5.3 rival people, 2 ends to win |
| 292 | 134, 4 warriors | Gold, 3.6425 | holds clan homes [484]: 3.6 free and 0.0 rival people, 1 ends to win |
| 293 | 185, destined 212 | Gold | leaves to pursue another home |

It has 3.361 pack turns at 291, so both the next end and the departure are viable. #476 has moved to 107 and is still 5.8375 people, cost 6 days, #181 remains worth 7.7351 but now 6.667 days away. The army stays for the end, without another Move, and #484's join event is by army. This is different from the earlier Gold #300 incidental join while foraging on a capital march. The new planner also weighs several households: Blue #466 at 291 can walk to #423 at 504 for 4.9125 people, cost 3, or the two households #247 and #493 at 502, 15.1745 people for cost 5. The plan reads 16.2 people at 502, chooses that shared friendly-land home, and wins both at 293 (17.3729 people). #423 stays free in that window.

### Same led attack, two policies

Play the ordinary small 6 pick at 250, Lead Red, Raise 2 (#416), Move to Blue's #116 at tile 714. The new `front/front-defence.json` has identical config and action log to the easel `small-6-red-approach.json`. The same is true of `front/front-secured.json` and `small-6-red-release.json`. Only the save version and resulting replay differ. Both forks have all the normal war, food and legal-order rules enabled.

| Visible turn | Red #416 tile / people (new) | Blue #418 tile / people (new) | #116 owner / people (new) | Easel Red / Blue tile | Easel #116 |
|---|---|---|---|---|---|
| 250 | 472 / 2 | none | Blue / 3.959133 | 472 / none | Blue |
| 251 | 505 / 2 | 669 / 1 | Blue / 3.889627 | 505 / — | Blue |
| 252 | 619 / 2 | 714 / 2 | Blue / 3.889627 | 619 / 592 | Blue / 3.889627 |
| 253 | 692 / 1.34 | 714 / 2.60 | Blue / 3.874982 | 714 / 619 | Unaligned / 3.879996, freedBy 410 |
| 254 | 692 / 1.34 | 739 / 3.60 | Blue / 3.859114 | 714 / 714 | Blue by trade / 3.879996 |

At 251 the defending Blue #418 has just won nearby #394 at 669 and has 3.62 pack turns. Red is on a known march toward 714. Blue's alternative is to continue winning nearby neutral households, e.g. #326 at 566 (5 people over a one-end walk in the unpressured watch). It turns from these toward #116, now two steps from Blue, with the reason “defends clans [116] (3.9 people) against army 416 arriving in 2 ends.” It reaches the attacked home on the next end before Red. The rival is one end from the home at 252; Blue stays, raises its third legal warrior from supply and reads the imminent attack again. At 253 the fight's reason gives strength 3.3 vs 2.0 with entrenchment ×1.1. Blue loses 0.40 warriors, Red loses 0.66 and retreats to 692. No release event occurs. At 254 the threat's order is gone, Blue leaves to pursue another home and #116 stays Blue. The easel's broad capital defence reached a turn late and allowed the release; the easel hold fork at 254 has two camps still on 714 and Blue's trade credit is what joins #116. Its withdraw fork keeps the clan Blue because Red voluntarily pulls back. The new policy keeps the same household aligned against the original attack without reliance on credit or withdrawal. The cost of yielding the defence is a turn of 3.88 people unaligned with a credible second-end Gold-like gain for the attacker; the control happens to regain them through trade.

### Opportunities and outcomes over the measured windows

Both watches run exactly 13 ends (small 2, 281–293; small 6, 250–262). The short engine trace `front/small-{2,6}-watch.json` uses the same observer as build 3's `small-{2,6}-front.json`. Opportunities are observed per camp per turn at the beginning, excluding actual rival camps on the home, living non-capital non-owned residents with a legal Move and either reachable on the current pack or in the nominal food ring. They include repeat observations. The stricter eligible column applies the occupation model to those readings: require a known packed march cost, convert it to a ceiling of days / UNIT.labour (3.5 days), at most four turns of approach, add a second occupation end for a rival and a reserve end outside the ring. At home the arrival time is zero and the occupation takes one end. Inside the ring only the walk must be paid. This is a conservative starting-turn approximation to the planner's exact, post-economy path calculation with banked labour, fresh population and muster. A threat observation records a rival within two steps or with orders to the home. Distinct attempted homes count each civ/tile once when the notes say the policy marches or holds for residents there, using the surviving camp's destination or arrived tile. Completed home wins require an army join at that intended tile. In this window there are no failed watched battles changing those destinations.

| Map / policy | Observations | Eligible | Threat observations | Distinct deliberate home attempts | Intended homes won | All army joins / people at event-end | All army frees / people at event-end |
|---|---:|---:|---:|---:|---:|---:|---:|
| small 2 easel | 393 | 91 | 22 | 0 | 0 | 5 / 29.636917 | 2 / 13.870067 |
| small 2 canvas | 453 | 110 | 0 | 16 | 13 | 14 / 93.477387 | 1 / 5.290000 |
| small 6 easel | 385 | 101 | 10 | 0 | 0 | 6 / 31.495338 | 1 / 3.879996 |
| small 6 canvas | 328 | 92 | 10 | 21 | 19 | 21 / 120.246190 | 0 / 0 |

The watches include first raises and movement even though the opportunity observer sees no camp at the pick. The easel's gains are incidental to its other orders. All the new military joins fall on intended homes, including two shared homes in the small 6 Gold case. Some attempts change when a home moves (small 2 Red to 307, small 6 Gold to 133/88), when food runs short (small 2 Red to 338) or remain in progress at the horizon (small 2 Gold to 212 was abandoned when a nearer free home improved). The led small 6 comparison has one announced attacked home, one successful timed defence of the 3.89 people with the new policy and zero releases; the easel has zero timed home-defence decisions and one release of 3.88 people. The Gold-led case has one announced attacked home, one failed new timed defence, and one completed attacker win with 4.71 people remaining after division. These outcomes measure people and motion.

At the end of the short small 2 window, Red/Blue/Gold Standing is 0.179173/0.198533/0.082168 versus 0.167756/0.148935/0.054482 on the easel. Small 6 gives 0.170047/0.114708/0.150343 versus 0.139056/0/0.082103. Blue falls in the easel watch and survives on the new front. The two maps establish the requested decisions, with the missed and failed occupations above; the longer game's scores belong to review.

## Reproduce the support

From the repository root, build the page and CLI and run `node relay/specs/639/play-front.mjs /tmp/front-proof`. Use the normal player saves with these reads (the CLI path assumes a dev build):

```sh
engine/target/debug/sansfiat play --game /tmp/front-proof/gold-release.json </dev/null
engine/target/debug/sansfiat inspect /tmp/front-proof/gold-release.json '#300'
engine/target/debug/sansfiat play --game /tmp/front-proof/gold-capture.json </dev/null
engine/target/debug/sansfiat inspect /tmp/front-proof/gold-capture.json '#300'
engine/target/debug/sansfiat inspect /tmp/front-proof/watch2-release-484.json '#467'
engine/target/debug/sansfiat inspect /tmp/front-proof/watch2-capture-484.json '#484'
engine/target/debug/sansfiat inspect /tmp/front-proof/front-secured.json '#418'
```

For the same bounded native observer as build 3, copy `measure-reach.rs` into `engine/core/examples/measure-reach/main.rs` and `engine/cli/src/sweep_reach.rs` beside it as `policy.rs`. From engine, run `cargo run -p engine --example measure-reach -- --front-only /tmp/front-proof`. This mode only runs the two 13-end traces. Remove the scratch example afterwards. Compare its files with `front/small-{2,6}-watch.json` and the easel's `small-{2,6}-front.json`. `front/page-readings.json` contains the selected panels, native-equivalent inspected reasons, and all watched army positions through both windows.

## Checks

Focused engine planner, allegiance and stores tests and planner clippy pass. First the page script and then the native support pass as recorded above. Save pins are updated together with the replay version. The single foreground `timeout 600 engine/check.sh` on b4a64fe finishes within the ten-minute limit. Formatting, workspace clippy, all 524 Rust tests (7 ignored, zero failed, longest test file 35.08 seconds), wasm build, the five native/wasm comparisons (1755 matching digests), both Node checks and atlas pass. Of the 32 page scripts, 31 pass. `army.mjs` still assumes the staged two-person mixed stack stays on the contested tile. The new opposing planner musters seven strength by the skirmish at turn 6; the led stack has strength 3.4, retreats to 108 from 125 and cannot be selected there. The fixture already tests the initial one-warrior/one-archer label, raising, and the five warriors at home. It now legally raises two more warriors one at a time into the marching stack after those checks; the stage has a single giver per Raise. The targeted page rerun passes every original assertion plus the new force check. At turn 6 its strength 6.2 against 7.0 loses 1.40, kills 1.23 and fights on, and its panel reads “Fighting at (1, 0)” with the fight reason. No assertion or bound changes. This test preparation is the sole engine-directory edit after the full foreground command. The game code, digests and the other 31 passing page scripts are unchanged. No second whole check or sweep is needed for this fixture correction.
