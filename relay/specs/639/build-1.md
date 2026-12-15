# Build 1 · The home at the end of the turn

Work from relay/639. Implement allegiance and Standing through their normal engine entry points. The two stages and display copy belong to build-2. Leave the true state, causal events and machine readings it needs. Record the rule checks, before/after Standing arithmetic, page orders and replayable field checkpoints in relay/specs/639/rules.md. Where final presentation needs build-2, use inspection this step and give it those checkpoints.

- Replace leaning::land and all five routes into it (lean, claim order, claim step, settlement founding, initial claims). Keep the initial reach joins in civs::found, its own-clan selection, daughter inheritance, claim connectivity, combat and capital fall. Home and territory differ. Every resident including the founder follows the army rule.
- Add an allegiance module under core/src. Once per playing turn after units and claim, before Standing and victory, group surviving camps with living people by physical home and **distinct civ**, then traverse clans once in stable ID order. Apply exactly one transition per resident from its current owner. An army belonging to an eliminated civ cannot act. Honour a fall already resolved by units. Do not move the earlier market/lean step across the AI or change the economy's turn order.
- Military release sets civ to None, records who freed the clan and the completed turn, clears the consecutive defection counter, leaves accumulated leaning/gift credit available. No claimant lock. The next ordinary lean phase already includes it on anyone's land. Preserve the existing aligned off-land defection rule, daughter behaviour and threshold/tie logic. Military join uses the normal join bookkeeping and an army cause. Military release has a distinct observable loss from A by B without a join for B. Keep reasons, events, counters and feed consumers consistent. World increments turn after TURN, so test the marker at the first visible post-EndTurn view and after one more end. Marker lasts this completed turn only, including reload; clear on joining, reset when turn advances, never inherit it or set it for a fall. No new player order.
- Derive stats from aligned population plus every unit, denominator all people. Remove land from Standing consumers including judge at_200, solo gains, end, native text, wasm, page model and score labels. Preserve land-control measurements that actually count land. Inspect's clan extra.civ currently reads tile_civ: return clan.civ, plus nullable freedBy (civ ID) at the same level. Keep tile ownership independently inspectable.
- Adapt superseded land-join expectations and digest/version pins. Keep new allegiance logic outside clans.rs and civs.rs. If adding clan data/accessors to clans.rs split the allegiance types/helpers into allegiance.rs; if civs.rs needs new logic split founding/fall into civs/founding.rs. Do not grow markets.rs for the occupation rule. Update engine/AGENTS.md within its byte limit. Use focused fast regressions for same-civ stacks, contested tiles, several residents, moving homes, fall, replay and leaning. Run engine/check.sh once after changes. No judge sweep here.

## Checks owned by this step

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
