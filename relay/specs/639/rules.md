# Build 1 · #699 / #639, allegiance and Standing

Base is `origin/relay/639-base`. The old claim and Standing readings are in [baseline.md](baseline.md). The page checks below use the new build with save version 35. All turn numbers in the tables are visible **after** End turn; the event is stamped with the turn that just ended. The real game scripts use the normal page buttons, right-click Move and save/load. The temporary cases use the same engine via the page's Stage and Tests entry points. Build-2 makes the two named, watchable stages and the clan and Reach copy.

## AC4, AC6, D5 · Small 2, lead Red

Open `?size=small&seed=2&run=1`, Lead Red. At pick turn 281 click the Red chip, P, click tile 307, Escape. U and click 307 removes it; P and click 307 restores it. None of these orders ends the turn. Save at the pick and after paint to compare an empty end. Raise via Red chip, Raise…, warriors, 1, Go.

| Snapshot | Clan #429 (home 307) civ / tile civ | Red claim tiles | Red chip | Blue chip | Gold chip |
|---|---|---:|---:|---:|---:|
| Pick | null / null | 43 | 12.9% | 12.5% | 6.9% |
| Paint | null / 453 | 44 | 12.9% | 12.5% | 6.9% |
| Drop | null / null | 43 | 12.9% | 12.5% | 6.9% |
| Restore | null / 453 | 44 | 12.9% | 12.5% | 6.9% |
| Raise | null / 453 | 44 | 12.9% | 12.5% | 6.9% |
| Paint, empty end 282 | null / 453 | 44 | 13.4% | 13.5% | 6.5% |
| No paint, empty end 282 | null / null | 43 | 13.4% | 13.5% | 6.5% |

The old paint on this pick joined #429 immediately (Red 21.5% → 22.3%). Now inspect #429 reads top-level civ null and freedBy null in each of the first five rows; #429 has 6.2217847052599 people there. No join or release event. At 282 it has 7.155052411048885 people, no leaning, no military join, on either fork. The empty-end changes come from the running turn. Standing is equal on both forks at 282.

An independent sum of the page-view people, grouped by clan civ and unit civ, gives the following. Civ IDs Red 453, Blue 454, Gold 455. The three scouts (456, 457, 458 respectively) are 2 people each. These are included even though they never align a resident. Off-land clan #67, Gold 455, home 107, tile owner null, people 6.314634745548088, counts for Gold. The neutral #429 after paint counts only in the common denominator. The donor #55 Red goes from 13.415184521500116 to 12.415184521500116, and the new camp #459 on tile 166 has exactly 1 person.

| Snapshot | All people | Red numerator / share | Blue numerator / share | Gold numerator / share |
|---|---:|---|---|---|
| Pick | 771.6545985210507 | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |
| Paint | 771.6545985210507 | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |
| Raise | 771.6545985210507 | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |
| Empty end, either claim fork | 801.409975332709 | 107.13397335886245 / 0.1336818565483731 | 107.9796040304283 / 0.13473703516804877 | 51.78147255991328 / 0.06461296234604014 |

Pick, paint and Raise retain Red > Blue > Gold and the civ panel Standing uses the same share. The independent sum uses ordinary JS addition order; the engine sums clan and unit totals separately. The displayed values agree to the full floating point precision above.

## AC1 · March from that Red pick

From the painted and raised checkpoint, select #459, right-click 307, end. Save at 282. In one branch end again. In the other branch right-click the camp's current tile 248 to stop its march, then end. The page save log for full replay is 281 EndTurn, ChooseCiv 453, claim add 307, drop 307, restore 307, Raise 1 camp, Move #459 to 307, EndTurn, EndTurn. Paint/drop/restore use the same connected claim apart from 307. The focused Rust replay also proves the arrival without paint.

| Turn / fork | Surviving camps (id:civ@tile, people) | #429 home / people / civ |
|---|---|---|
| 281 order | 459:453@166, 1 | 307 / 6.2217847052599 / null |
| 282 approach | 459:453@248, 1; 466:454@378, 1; 467:455@132, 1 | 307 / 7.155052411048885 / null |
| 283 wait short | 459:453@248, 1; 466:454@286, 2; 467:455@230, 2 | 307 / 4.114155136353109 / null |
| 283 arrival | 459:453@307, 1; 466:454@286, 2; 467:455@230, 2 | 307 / 4.114155136353109 / 453 |

Arrival event turn 282, `clanJoined`, by army, clan 429, civ 453, tile 307. Control has no military event and all three camps alive. The arrival and control have the same population denominator 808.4725357297754. Red numerator is 112.4933807504691 vs 108.379225614116, difference exactly #429's 4.114155136353109 within floating point rounding.

After arrival right-click 248 and end three times: #429 moves its own home from 307 to 338 in the first end and stays Red through 284, 285, 286. Camp #459 is at 249, 248, 248. Populations 4.6888335185678685, 5.160509204372732, 5.934222638546545. The home is empty of armies and the clan's credit fades 0.97, 0.9409, 0.912673, with no further allegiance event. A real home moves independently of its occupant army.

## AC2, AC3, D1, D2 · A real rival home

Small 2 again, Lead Gold this time. Gold #455 capital 69. Raise 2 warriors at the pick (camp #459), right-click 410 (hex 0,2, plains), inspect Blue clan #300 (civ 454, people 6.632258285607059). No claim order. End four times, save at 285 and reload; then end again. This plays a real non-capital home with all civs standing. Use this in build-2 instead of the small 6 front whose route crosses the capital.

| Visible turn | #459 Gold tile, people | Other camps (Red #466 / Blue #467) | #300 home, people, civ, freedBy |
|---|---|---|---|
| 281 | 69, 2 | none | 410, 6.632258285607059, 454, null |
| 282 | 155, 2 | 221 / 410 | 410, 7.627097028448118, 454, null |
| 283 | 230, 2 | 223 / 286 | 410, 8.507637713427634, 454, null |
| 284 | 286, 2 | 254 / 230 | 410, 8.507594893415575, 454, null |
| 285 first arrival | 410, 2 | 255 / 132 | 410, 9.718954444239246, null, 455 |
| 285 reload | 410, 2 | 255 / 132 | same as arrival |
| 286 second end | 410, 2 | 255 / 132 | 410, 4.707572323471302, 455, null |
| 287 depart | 443, 2 | 251 / 230 | 410, 2.3706790682632795, 455, null |

Release event turn 284 `clanFreed`, by army, civ 454, other 455, clan 300. It alerts the led Gold civ. State stores `freed: {by:455,turn:284}`, inspect and view expose `freedBy:455`. Tile 410 is now unclaimed. Native `sansfiat inspect FILE '#300'` on the saved release returns the same event and marker. At 286 the join event is turn 285 with civ 455, by army. The marker has cleared. The original Blue credit was 1.0 at release and is available next lean; after the gap it is 0.97, below join. No extra joining counter on release.

Gap fork: load 285, select #459, right-click 443, end. At 286 #300 still null, marker null, camp #459 at 443, two people. Right-click 410, end. At 287 clan #300 is Gold, 5.953806693167879 people, army #459 at 410. Join event turn 286; no reservation or timer. On the stay branch departure from 410 to 443 leaves #300 Gold at 287; #300 merges into #282 on event turn 287 (native inspect tile 410 at 288 lists the merge and no units), so follow #429 above for three consecutive live ends.

The led Gold fork's standing checkpoint at 285 has denominator 831.738999091992 and numerators Red 112.69965476438242, Blue 107.16640163253443, Gold 47.92360773936333, giving 0.13549882221155485, 0.12884619063134925, 0.05761856518893721. The freed resident's 9.718954444239246 still belongs in the denominator. At 286 both forks have denominator 843.5762149572782. On the gap fork Gold numerator 45.5896970272761, Standing 0.05404336468825752. Stay fork Gold numerator 50.297269350747406, Standing 0.05962385906446478, difference 4.707572323471302 (clan #300 after dividing). Red and Blue same on both.

Watch control: small 2 Watch, four ends, #300 is freed by Gold #455 (camp #467 on 410). At post-end 285, save and reload, digest d780dcbe59224a29 both times, then end. At 286 #300 is Gold, freedBy null, camp #467 still on 410. This is pinned in `a_release_marker_is_visible_after_end_and_replays_for_one_turn` and tests the marker after the real TURN increment.

Fall checkpoint: small 6 lead Blue #411 at 250, Raise 2 camp #416, right-click 501 (clan #238, Red #410). Ends 251/252/253 put camp at 669/564/474, clan still Red. At 254 camp #416 is on Red capital 472 and Red falls; outlying #238 at 501, 2.614112539218895 people, becomes null with empty leaning and freedBy null. At 255 camp #416 arrives on 501 and wins #238 by army join. The native inspect of civ #410 at 254 gives fallen [253,411] and `CapitalFell` text "Red's capital at (2, -1) falls to Blue: no army of Red stands on it". The capital fall already released #238 and is the intervening cause. A fork from 252 redirecting to 473 reaches that tile at 254, but #376 has moved to 472, and remains Red; later Blue retreats. This is another moving-home reading. The existing capital fall test and `siege-and-fall` stage pass; the latter's resident at the fallen capital now joins the surviving occupier, its outlying resident remains free.

## AC5, D1 · Exact contested home, scouts and mixed residents

Temporary page Stage/Tests case (for build-2 to turn into the two named stages). Radius 8 plain map with sea rim, marks A (-4,0), B (4,0), C (0,-5), H (-1,0), S (-2,0), Z (-1,1), V (0,1). Civs on A/B/C, 10 people each, lead Red, store 50 grain Red (other two 0). Put 35 grain on each land tile, camp Red 4 at H, Blue scout at V pack 30. Clan 16 Blue, 17 neutral, both 5 people at H (empty tiles); 18 neutral at Z, 19 neutral at V also 5 each. On Tests screen use `game.test({...spec,name:"temporary-contested-probe",claim:"Both armies survive at the home",turns:1,holds:[]})` with additional Blue camp 4 on H. The Tests runner sets AI off so camps do not walk away. The temporary probe has no holds; the proof is the machine reading below plus the asserted focused regression. Step once and read `game.testView()`.

| Case / turn | Camps at H tile 91 | Scout #14 at V tile 109 | #16 Blue / #17 neutral / #18 zone / #19 scout civs |
|---|---|---|---|
| Contested 0 | #20 Red 4, #21 Blue 4 | Blue 2 | 11 / null / null / null |
| Contested 1 | #20 Red 3.2, #21 Blue 3.12 | Blue 2 | 11 / null / null / null |
| Red only 1 | #20 Red 4 | scout moves away in live stage | null (freedBy 10) / 10 / null / null |
| Red only 2 | #20 Red 4 | away | 10 / 10 / null / null |
| Red leaves to S 3 | none | away | 10 / 10 / null / null |
| Gap fork 2, red at S | none | away | null (marker gone) / 10 / null / null |
| Gap fork 3, back at H | #20 Red 4 | away | 10 / 10 / null / null |

Pass-through control on the Tests screen: with the same marks add F (0,0), place only Red camp #20 at S (tile 75) and order Move camp 0 to F before the first end. At turn 1 camp #20 has 4 people at F (tile 108), across the H home at tile 91. #16 remains Blue and #17 remains neutral. Scout #14 is alive on #19 at tile 109.

The uncontested branch is a temporary play Stage with scout pack 6 (so its scout goes home); for the gap use the same spec fresh, end once, move #20 to S (tile 75) end, then Move to H end. Live stage's AI takes Red's capital at end 4 if no one defends it, so the later stage should script the other civs. The exact collision above has two **surviving** camps on the actual home at assessment. A preliminary attempt with ordinary AI allowed a capital fall and could not prove that collision.

Fast focused `sole_army_civ_acts_once_on_each_resident_and_only_at_its_home` puts Red camps #16/#19 (same civ) at one home, a Blue camp there too, then moves Blue next door, leaving its zone on the home and a Gold scout at the home. IDs of residents in stable order: #20 neutral → Red, #21 neutral → Red, #22 Blue → null, #23 Red stays Red, #24 zone-only stays null, #25 scout-only stays null, #26 moved home → Red. Contested first assessment produces zero joins/releases. Second gives exactly 3 joins + 1 release, Red +19 people, Blue −6, denominator 94. Standing before {10:0.2553191489361702,11:0.2127659574468085,12:0.14893617021276595} and after {10:0.4574468085106383,11:0.14893617021276595,12:0.14893617021276595}. All own residents stay after leaving. Tests also release a moved founder, repair the former civ's own-clan reference, resolve fall before occupation, and ignore a stale army of an eliminated civ.

## D3 · Claims and founding

Every land-to-join route is gone: `leaning::lean`, Claim order, `claim::step`, `settle::found`, initial claims in `civs::found`. Founding's reach assignment and tie survive even when the home is on another civ's claim, and the nearest fallback and own-clan selection survive. Claim connectivity and capital fall unchanged. In the focused cut test Red's connected line -4..-1 loses -3,-2,-1 to a Blue army at -3; the resident Red clan at -1 stays Red through claim and allegiance resolution. Separate taken-home test reads tile Blue, resident still Red after claim, then freed by Blue after allegiance. The settlement visitor on the founding tile stays unaligned. Claim add/drop/restore page evidence above.

## D4 · Gift and trade

Temporary page Stage for the gifted neutral on owned land: radius 8 plain/sea rim, Red A (-4,0), Blue B (4,0), clan K (-3,0) with 4 people, market Red, neutral, home tile 60 within Red claim, stores Red 50 grain, Blue 0, food 30 grain A and 8 good 0 K. Lead Red, use Gift +1 eighteen times (2 → 20), end. Fresh identical case, Gift −1 twice (2 → 0), end five times. No military occupation of K.

| Fork visible turn | Red gift given / posted | Clan #12 civ / leaning to Red |
|---|---|---|
| Start | 0 / 0 | null / 0 |
| Gift 1 | 20 / 18 | 8 / 1 (joined by gift, event turn 0) |
| No gift 1 | 0 / 38 | null / 0.48870546239955737 |
| No gift 2 | 0 / 30.123142969321968 | null / 0.6093790368937516 |
| No gift 3 | 0 / 25.637047804875863 | null / 0.7004698028710525 |
| No gift 4 | 0 / 21.79667189130293 | null / 0.9398988051313271 |
| No gift 5 | 0 / 18.344240490994427 | 8 / 1 (joined by trade, event turn 4) |

The actual gift/trade awards use the normal market entry points. The gift of 20 to 4 non-starving people awards 0.7193685818395111 gift credit before the 3% fade. The observed first trade-only award before fade is 0.5038200643294406 (0.48870546239955737 after fade). At first gift join the rule resets credit to the join threshold. The neutral on owned land competes like any other clan. The released clan test has clan #19 with earned leaning to Blue and Gold 1.041237113402062 each, Blue gift credit 0.7288659793814433, former Red land. Blue army frees it, credit and gift credit hold; drawn counter becomes zero. Remove the army; next lean phase fades both strengths to 1.01, tie to Blue (id 11 before Gold 12), gift provenance wins, marker clears. Existing leaning tests exercise the actual gift pool, starvation weight, trade award, fade/floor, threshold, tie, aligned off-land leave_run and daughter inheritance. The page's Gold gap demonstrates that the former owner's credit fades normally on the next end without a reserved army claim.

## Implementation readings and handoff

The new `allegiance::step` follows units/claim, before over. It groups living surviving camps by tile and distinct living civ; snapshots changing residents in ID order once, then joins or frees. Scout, unit territory and zone do not enter that grouping. Normal joins share `allegiance::come` with leaning. Release is `ClanFreed` with former civ and freeing civ; `By::Army` also describes an army join. Judge counts the release as a clan leaving, no increment of the freeing civ's joined count. Own-clan reference repairs when a civ loses its founder, and a disbanded army's destination checks allegiance. The marker is serialised only while present, cleared as the next turn starts and when a clan joins. New daughters do not copy the marker. Capital fall has its own event and no marker.

Standing uses `stats::standing` for the pick, end, winner, native and wasm text, judge and solo. Removed the land component and redundant component fields from the judge/solo score rows, wasm and model. The judge's actual land measurements remain. The version pins update to 35 (watched seed 1 at 290 e639dea8e43de933, seed 2 at 279 b42e7c11b5f724e3, seed 3 at 308 41b795cc9a98f71e; led seed 2 at 300 9ad27fa4a0d5b678, state 6d2a8f8b6e5bdbab).

Build-2 uses `game.inspect('#ID').civ` and `freedBy` at top level, distinct tile civ via `game.inspect(tile).civ`, and wasm `view.clans[id].freedBy`. Feed carries `clanFreed` and army cause text. Clan panel's doing line, Reach copy, native Reach order copy, watchable stages, and final visual QA are still build-2's work. The exact collision is reproducible through Tests, and small 2 Gold is the player capture fork.

## Verdicts from this step

| Line | Reading |
|---|---|
| AC1 | Met. #429 changes only on arrival, wait fork stays null; mixed home tested. |
| AC2 | Met. #300 Blue → null → Gold at 284/285/286, gap fork equally works. |
| AC3 | Met. #300 stays Gold at 287 empty home; #429 stays Red for three ends after departure and its own home move. |
| AC4 | Met. 43 → 44 tiles; no allegiance or Standing change; identical empty-end control shares. |
| AC5 | Met. Two living camps 3.2 and 3.12 at home, scout alone stays neutral, separate focused zone and same-civ tests. |
| AC6 | Met. Three independently summed shares, unchanged by claim and Raise, all scouts counted. |
| D1 | Met. Live player gap and stable-ID mixed residents, contested and scout readings. |
| D2 | Met. Player departure and small 6 outlying fall, founder and capital-fall tests. |
| D3 | Met. All five routes gone; claim and settlement regressions exercise land without allegiance. |
| D4 | Met. Gift join at 1 and trade join at 5 on same owned home; release credit and tie check. |
| D5 | Met. Full-precision Standing and rank, denominator on freed and stayed forks, same engine score path. |

## Checks

`engine/check.sh` was invoked once in the foreground with a ten-minute timeout. It reached the outlook integration test and stopped on the old expectation that the Reach claim brings a clan. That test now checks the same target and legal connected claim with the resident still neutral. Continued the remaining Rust targets, CLI and wasm checks individually. A second old claim-order text regression now asserts unchanged Standing. The additional unaligned residents made the two pick/Raise text views 93 lines against the existing <90 bound; compacted their Standing heading and the count of named/remaining clans, retaining all eight named rows and the bound (89 lines). The new feed kind needed an entry in the sound manifest; it uses the existing clan-loss sound.

Formatting and clippy pass (all targets, with the changed CLI and outlook targets rechecked). Every non-ignored Rust test passes, including the corrected outlook and all nine play tests (17.43s). All test files run under a minute in isolation: the story file took 72.38s during overlapping browser/build checks and passed in 42.75s when rerun alone. The wasm build, all five cross-build runs (401, 401, 401, 151, 401 equal digests), Node view/map tests and atlas check pass. The full page script list had 31 passes and the sound manifest failure in art.mjs; after adding the event's sound entry the art script passes separately. No score bounds or timing bounds are changed. No judge sweep is run.
