# Checks for #639

Run the player checks through engine/www/play/live.mjs or play.mjs. Start from a normal pick or load a save of ordinary orders. Use small 2 Red for the claim control and small 6 for the close front. Re-identify a moving or merged clan by inspecting its ID. The build records the actual turn, ID, order and control in its evidence, so review replays the biting interval instead of searching the whole game. An independent economic change needs its own event. A single staged verdict cannot establish field behaviour.

## Goal

As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page and in the text view which civ each clan belongs to and when one more turn will make a freed clan mine. The AI wins and defends clans the same way.

**Step:** build-4

**Page:** On small 2 lead Red. Raise one warrior, select its army, Move to a non-capital clan home, end until arrival, hold or leave. Cycle to the clan at each change. Replay the front as a watcher and follow the AI's army.

**Support:** Save the led game at release and at capture. Compare play --game and inspect on both saves. Read the AI capture and defence forks in planner.md.

**Met:** A player can name the owner, see whom another turn of occupation benefits and predict the next owner. AI armies win and keep people by the same transitions. Missing text, a misleading hint or only incidental AI gains fails.

## AC1

An army that ends its turn alone on an unaligned clan's home makes the clan its civ's.

**Step:** build-1

**Page:** From the small 2 pick choose a still-neutral clan (start with #429). Inspect its current home, march onto it and end. Compare a saved fork where the army waits one tile short.

**Support:** Record the last approach and first arrival, surviving army IDs, clan ID and before/after civs. The first stage also has two clans at the home.

**Met:** At arrival every neutral resident joins the army's civ. The control has no military join. Passing through or merely approaching gives none.

## AC2

An army alone on a rival's clan makes it unaligned on the first turn and its own on the second.

**Step:** build-1

**Page:** On the front march to an aligned non-capital rival home. Inspect the resident before arrival and after each of the first two uncontested ends without moving.

**Support:** First stage pins both transitions for the same ID. Compare with a fork leaving after the first end.

**Met:** The sequence is rival, unaligned, occupier. A direct transfer, or an extra waiting turn without an intervening cause, fails.

## AC3

An aligned clan stays its civ's after the army leaves.

**Step:** build-1

**Page:** After capture move the warrior away, end and select the same clan again on the now-empty home.

**Support:** Follow its ID over the next few ends. Log home, armies and any independent leaning or fall event.

**Met:** Its colour and civ persist across departure. Becoming neutral merely because the warrior left fails.

## AC4

Claiming land alone no longer makes a clan anyone's.

**Step:** build-1

**Page:** On small 2 Red paint tile 307 into the connected claim before marching. Compare clan #429 and the Standing chip immediately before/after, then after an empty end against the same pick with no claim.

**Support:** baseline.md gives the old same-turn join. Separate later market events from the claim.

**Met:** The border moves, allegiance and Standing stay put across the order. A land join or a gain on the order fails.

## AC5

A tile two civs' armies stand on, and a scout, align nobody.

**Step:** build-1

**Page:** Follow the scout at a neutral home and a front where both sides' surviving armies end on the home. Inspect the occupants and resident before/after. Use the Tests screen to hold the exact collision when a field fight retreats.

**Support:** Second stage keeps both armies alive and present at assessment, and separately leaves a scout alone. Sample a zone-only resident as well.

**Met:** None changes allegiance by occupation. Once only one army civ remains, scouts and adjacent enemy zones do not veto it.

## AC6

Standing counts aligned clans and units, not land.

**Step:** build-1

**Page:** On the small 2 claim fork sum people by inspected clan civ and by unit civ, divide by all clan and unit people. Compare each chip at its display precision before and immediately after paint and Raise.

**Support:** Record full-precision numerator, denominator and standing for all three. Include an unaligned resident on owned land and an aligned resident off its civ's land.

**Met:** Both sums match in every snapshot. Any land credit, omitted scout, or change when a warrior is raised fails.

## AC7

The rules are shown on one or two stage tests.

**Step:** build-2

**Page:** From Start open Tests, pick each new case, advance through the named turns, select the resident and watch cloth, border, armies and core verdict.

**Support:** Exactly two listed JSON cases. Test-list and verdict pins pass. Perturb occupation locally to confirm the relevant hold fails, then restore.

**Met:** Both cases visibly illustrate the conditions and finish held. An empty tile, dead test subject or green verdict with the wrong scene fails.

## D1

At the end of a turn, a civ's army on a clan's home tile, with no army of another civ on that tile, acts on every clan living there. An unaligned clan becomes that civ's. A rival's clan becomes unaligned. So winning a rival's clan takes two turns, either both turns in a row or with time between them. A clan of the army's own civ stays as it is. Only the army's own tile counts, not the rest of its zone. A scout aligns nobody.

**Step:** build-1

**Page:** On the capture fork leave after freeing, wait an end, return to the same still-unaligned clan. Compare with staying. Inspect all residents and army homes here and on the neighbouring painted zone.

**Support:** Two stages plus a fast focused test for stacks of the same civ, mixed ownership at one home, mixed civs, scout and zone. Log each resident separately.

**Met:** One resolution per resident per end. A gap does not reset a timer or reserve the clan. Own residents stay, and only physical sole-civ army presence acts.

## D2

A clan stays aligned after the army leaves. It changes only when a rival's army stands on it, when it leans and joins as below, or when its civ falls.

**Step:** build-1

**Page:** Track an occupied clan through departure, a rival arrival and on a separate front the turn its civ falls. Select the clan and inspect the relevant feed item each time.

**Support:** Keep the existing capital-fall regression. At fall inspect an outlying clan away from any occupier. Check that walking across a border and dropping a claim do not change membership.

**Met:** Any allegiance change has a military, leaning or fall cause. An outlying clan of a fallen civ is freed without a warrior-release hint.

## D3

A clan whose home is on a civ's land is no longer that civ's because of it, and no longer changes civ with its tile. This replaces clans.md Decided 2 (#352) and war.md Decided 4.

**Step:** build-1

**Page:** On the claim fork drop and restore the tile, then watch a rival take a connecting tile and inspect a resident of the disconnected part without an army at home.

**Support:** Read claim order, founding's initial claim, settlement founding and end-turn land taking. Exercise the cut in the second stage or a focused integration test.

**Met:** Land can be added, dropped, cut off or change owner while the resident keeps its allegiance. Its feed has no land join.

## D4

Leaning stays as clans.md Decided 3 has it. An unaligned clan leans by gifts and trade at a civ's market and joins the civ it leans to most, wherever its home is. That includes a clan an army just made unaligned.

**Step:** build-1

**Page:** Select an unaligned attendee at a civ market whose home is claimed. Set Gift with food available, end, and inspect the leaning and eventual join beside a no-gift fork. For a released attendee, move the army away on the next turn.

**Support:** Focused cases cross the existing threshold with gift and trade credit, including a newly freed clan on rival land. Record actual award, fade, winning civ, cause and tie order.

**Met:** The strongest qualifying living civ gets the clan by the ordinary market rule. A tile-owner override, reset of earned leaning or a military cooldown fails.

## D5

Standing is the people of a civ's aligned clans and of its units, over the people of every clan and unit. Unaligned clans on a civ's land no longer count (the `land` part of `stats::standing_parts` goes). Units still count, so raising an army neither wins nor loses Standing (vision #101).

**Step:** build-1

**Page:** At the pick and the control points of AC6 read the top bar and civ panel. Raise one warrior before ending, and compare the donor and army people immediately.

**Support:** Check the unrounded shares and identical rank before/after muster. Repeat the sum on the freed turn with its people still in the world denominator. Trace end rankings and judge through stats.

**Met:** Raising moves one person within the numerator. Freedom removes the clan's people from the former owner's numerator only. Land contributes no term to the report or display.

## D6

The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

**Step:** build-4

**Page:** Watch small 2 and the small 6 front. Follow a decision between feasible homes, an extra end to finish a release, and a decision to stand on or return to a threatened friendly home. Select army and clan, record destination, reason, rival approach and result.

**Support:** At the same turn replay the same seed/civ with the easel planner or a led hold/withdraw fork. Count eligible opportunities, attempted and completed wins and defended or lost people over that window. Show an alternative target and the cost of yielding the defence.

**Met:** The chosen orders secure people worth the walk and protect a clan that the control loses or frees. A generic border patrol, an incidental join or a reason without the resulting motion fails.

## D7

The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the civ that made it unaligned.

**Step:** build-2

**Page:** On a real front select the same clan before freeing, on the freed turn and next end. Cycle through co-residents, select the occupier and check game.inspect('#ID') for each. Save and reload the freed turn.

**Support:** Read play --game for those saves, including a rival and a clan outside the largest/market lists. In a gap fork wait away, inspect again and check the hint expires.

**Met:** Owner or unaligned is explicit for each ID, independent of border tint. On release panel and text identify the civ that can finish next turn. Inspect returns real owner and releasing civ. No stale promise after waiting, joining by market, or capture.

## D8

`sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing and place beside the AI's, idle's and the piece's.

**Step:** build-3

**Page:** Lead Red on small 2 from the pick. Execute the Reach opening's legal Raise and connected Claim, end and inspect the capital, clan and Standing. Compare the matching first Reach orders in the judge trace.

**Support:** Port relay/retro/m5/game/reach.py. Cross-check a complete civ's Standing and place with an independent replay. In judge.md verify all seven maps and every civ row in text and JSON with four identified sources.

**Met:** The page and replay agree at the checkpoint, and every row has measured Standing and place for Reach, AI, idle and piece. A missing run, a duplicate value copied from another controller or only totals fails.
