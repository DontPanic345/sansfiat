# Home objectives

Build-4, on the build-3 easel at 9c66613 (the planner there is unchanged from 099709c). The benchmark reference is origin/relay/639-base, never main. Save version 36 guards the changed replay. Earlier version-35 saves and readings remain evidence for their own builds.

## Policy and short play

The policy sees the physical home of each positive resident, regardless of tile claim or market. It sums all households at a home. An unaligned person is a gain of one; winning a rival person counts twice in the comparison because the rival loses one too. Divide by march ends (arrival itself counts) plus the additional end for any rival affiliation. A home freed this turn by the army's civ takes precedence over a fresh gain if the army is still there and can feed and fight. Prioritize attainable threatened friendly homes by people protected per approach turn, with a threatened capital first. An approaching rival's current destination and path give a deadline. An adjacent rival too strong to attack is also a capital threat. A friendly army with the objective as its destination or stationary home covers it. Equivalent scores prefer the lower tile, and every turn reads the homes afresh.

The walk is capped by PLAN.march using the planner's cached route and actual march labour, including banked labour if the same Move is retained. Supply tests the real ring (a line that can carry a turn's food) and current stocks. A well-fed line must still pay for marching with the pack; without it the pack must cover occupation, a walk back toward the starting point, and PLAN.low spare. This is a conservative local estimate, not a simulation of forage yields, future stores, changing claims, combat or the full route back to a distant store. A strong opposing camp on the home, a credible approaching army, or a rival zone stopping the route disqualifies an offensive home. The old feeding priorities still apply every turn. Existing capital, land, line-cutting, gift, muster, zone and fight orders follow home objectives. Land raids exclude non-owned clan homes that the home policy declines. The army cancels an obsolete destination when it returns to its post. All orders use the shared planner sink.

First pass used the raid's half-labour ring for stationary home supply and ranked gains only by incoming people. It won deliberate neutrals, but Blue led small 6 at +2 showed why that threshold is too restrictive. Red #418 left #222 uncovered despite having a viable line there, and that clan was freed at 255. The pack on leaving #324 was 5.88 for two warriors. A single-end return to #222 is feasible; its line can feed it while stationary. Widen the ring to the physical full-turn carrying limit for this objective, give the existing released home priority, and count the rival's population loss in choosing the gain. The half-labour threshold remains for raids. No extra tuning parameter is needed. See planner-first.txt, planner-defence.txt and the page. A strong rival beside the capital still gets the existing attack order when outweighed, as the focused old planner test requires.

## Page

Run `engine/build-web.sh` and `node relay/specs/639/play-front.mjs`. The script uses normal selection, Raise, Move, End turn, Watch and Load. It cycles from armies to resident clans and checks panel Civ against inspect, and the release hint against freedBy. planner-page.txt is the complete page run. The saved checkpoints in field/planner-*.json are version 36. No stage replaces the field proof.

### Led Red, small 2

| Turn | #429 home | Owner | People | Panel |
|---|---:|---|---:|---|
| 281 | 307 | Unaligned | 6.22178 | Walks to festival 105 |
| 282 | 307 | Unaligned | 7.15505 | Walks to festival 105 |
| 283 | 307 | Red | 4.11416 | Civ Red, farms and walks to festival 105 |

Raise one warrior at pick, select it, Move to 307 and end twice. #429 divides on arrival and joins by army. The saved page checkpoint is planner-red-join.json. No claim or gift order makes the join.

### Watch small 2

At 282 Red #465 is on 248, headed for then-neutral #429 at 307 (7.2 people, two ends). On the next end it changes to 277, one step away, for #338 (8.1 people, one end), which joins immediately. At 284 it takes #468 at 278 (4.1 people). #429 splits at 283 and moves its home toward the festival to 338 at 284; it remains unaligned at 291. Blue #466 chooses #315 at 417 and Gold #467 #125 at 127, each a two-end walk, and both join at 283. These decisions are deliberate and replayable. Blue's subsequent capital march and Red's capital march cause several incidental joins but also low packs, and both spend much of the next six ends trying to get home. Those incidental joins do not count as chosen home wins.

The exact candidate readings (planner-eligible-choice.txt) give eleven feasible homes at 281. The first two scores are 307, 7.15505 people in two ends, and 277, 7.06555 in two ends. At 282 the home populations change: 277 now offers 8.12538 in one end, while 307 offers 4.11416 in one end after the clan divides. The army redirects to 277. By the next planning turn 278 is the only feasible home, with 4.11416 people. Three attempts, two completed intended home wins, 14 eligible home-turns in the three decision ends. The rival or inaccessible homes never enter the choice.

At 289 Gold #467 has four warriors at capital 69, 16 food and no hunger. The nearby homes in the supply-ring screen are Blue #482 at 134 (three steps, 4.6 people, two occupation ends including arrival) and neutral #231 at 136 (four steps, 2.44350 people). #231 fails the bounded approach screen on the actual turn. #482 is the feasible home and contributes 4.6 to Gold while removing the same from Blue. Gold's previous capital and nearby-neutral orders had taken other homes, but the present objective is an aligned resident. No rival army is on its route or home.

| Turn | Gold #467 home | #482 owner | freedBy | People | Army reason |
|---|---:|---|---|---:|---|
| 289 | 69 | Blue | none | 4.6 | At capital, fed |
| 290 | 134 | Unaligned | Gold | 4.6 | Occupies -10, 11 for 4.6 people (2 ends) |
| 291 | 134 | Gold | none | 7.20130 | Holds -10, 11 another end to win 7.2 people |

The people increase through clan change on the home; the event is by army. The page on release reads “Freed by Gold’s army. If that civ’s army stays alone on its home another turn, the clan becomes Gold’s.” The hint disappears at capture. Gold is still at 134 with four warriors, a deliberate second end. planner-army-release.json and planner-army-capture.json preserve these states. The screened #231 is unaligned at 289.

Over +1 through +10, eight distinct planned home walks in small 2 complete seven army wins (Red 277 and 278, Blue 417, Gold 127, 86, 85 and 134; the first intended 307 is redirected). There are also incidental army joins along capital and return routes. The attempted rival home yields one release and one completed win. The planner makes no claim to a clan by land. By contrast the easel 12-end watch in judge.md has five army joins and one release, with no deliberate occupation objective. The two early wins at 277 and 278 alone gain 12.2 people by the estimates before the respective one-end walks, and Red's later missed #429 remains neutral.

### Led release and capture, small 2 Gold

planner-gold-approach.json is a short legal Auto opening from pick, with Gold led and a four-person camp at its capital on turn 290. Its pack has 14.36739 food. The script loads it, selects #482 at 134 (Blue), selects #467, presses Move to and clicks 134, ends, then ends again. These final two ends are manual player actions.

| Turn | #482 owner | freedBy | People | Gold camp |
|---|---|---|---:|---|
| 290 | Blue | none | 4.6 | 69, 4 |
| 291 | Unaligned | Gold | 4.049144473790035 | 134, 4 |
| 292 | Gold | none | 5.803543011188314 | 134, 4 |

The release panel explicitly says Gold becomes the owner on another sole occupation end. The text view of planner-led-release.json has the unaligned roster entry and “clan #482 unaligned at 134 (-10, 11): freed by Gold's army. If that civ's army stays alone on its home another turn, it becomes yours.” Reach suggests holding. At capture the text roster moves #482 to Gold, its resident line says yours, and the hint disappears. The event is “Clan 482 joins Gold: won by Gold's army.”

From engine:

```sh
target/release/sansfiat inspect ../relay/specs/639/field/planner-led-release.json '#482'
target/release/sansfiat inspect ../relay/specs/639/field/planner-led-capture.json '#482'
target/release/sansfiat play --game ../relay/specs/639/field/planner-led-release.json
target/release/sansfiat play --game ../relay/specs/639/field/planner-led-capture.json
```

Both inspections agree exactly with the page's owner, home, freedBy and people above. The save replays through logged actions and the same AI rule. A withdrawal fork on the same led release issues Move back to 69 before the second end. At 292 #482 remains unaligned, has 5.803543011188314 people, and the marker expires (planner-led-withdraw.json). The old field regression in core/tests/allegiance.rs relies on the easel leaving #375 undefended on small 6; that approach no longer releases it. The regression now generates this real small-2 opening, checks the same release, save/reload and expiry assertions and also checks the hold fork. The old saved field readings remain valid on their original version.

## Close front, small 6

The watched opening deliberately takes #222 and #394 at 251, #324 and #326 at 252; Gold's homes include #345 at 252 and #285 at 253. Red also chooses neutral #138 after Blue's capital falls. Gold's #419 at 255 walks to tile 91 for 13.1 people, where two residents #6 and #421 join on the same end. However Blue's #418 abandons #593 on a capital defence march and incidentally frees Red #324 at 253. Blue's army cannot get back to its capital ahead of Red; the capital falls at 254. #324 returns to Red by trade. This is a missed defence, and the planner's expected arrival can be wrong when a rival stops the march. The new rule does not force the intended owner in this conflict. Gold later must retreat hungry, and Red foregoes neutral homes #143, #224 and #307 during its capital march and resupply. These are costs of the old march/feeding fallback remaining in play.

For sustained home defence, lead Blue from the pick instead of watching. Raise exactly one warrior at 250, end twice (the army stays on 755), then Move to tile 505, new Red clan #222's home. The order gives a visible three-end approach and the defender is one end away. Same legal Blue order on the original easel gives Blue the home while Red marches on a capital. Use planner-fork.rs for both revisions; planner-easel.txt and planner-defence.txt record the full short traces. The page fork saves the action checkpoint at 252 and the result at 255.

| Turn | Blue #416 | Red #418 | #222 owner | People |
|---|---|---|---|---:|
| 252 | 755, 1, destination 505, 4 food | 593, 2, 5.88 food | Red | 6.34865 |
| 253 | 669, destination 505, 2.60 food | 505, 2, holds, 3.72 food | Red | 6.34865 |
| 254 | 564, destination 505, 1.34 food | 505, 3, holds, 9.35 food | Red | 6.34865 |
| 255 | 535, retreat, 0.04 warrior left | 505, 3.8, holds, 15.11 food | Red | 6.34865 |

Red's reason at 253 is “defends (3, 1) with 6.3 people before a rival arrives.” The next two ends keep its army on the home. Blue arrives and fights at 255, losing 0.96 warrior, then retreats. Red loses 0.20 warriors. It protects the clan throughout three ends, with zero release events. One endangered target, one attempt, one successful defence, 6.34865 people held. The force must give up its next offensive walk for these ends. At 252 the alternative #224 (5.31 people at 408, eight steps from #418) is in the supply ring. The capital of Blue and #394 at 669 lie on the alternative offensive route. The first pass takes that route and the subsequent low pack forces it to forage as Blue approaches #222: at 255 Blue frees all 6.34865 people. It returns to Red by trade on 257 and the eventual army encounter happens later. In the easel replay of the same led Blue action, #222 was unaligned before the approach, Blue joins all 6.34865 on 255 and remains Blue at 258. Red finally frees it at 259 after combat. That is the cost of losing the home opportunity and leaving it uncovered.

### Same-state control and eligible costs

The easel can take Blue's capital early if replayed from the new approach at 252, so that fork alone is not a defence counterfactual (planner-control-252.txt). Fork again from the new play at 254, one end before Blue reaches the home, using its 252 save with two EndTurn actions appended. The two branches start with the identical Red #418 at 505, three warriors and 9.349137 food; Blue #416 is at 564, one warrior, 1.34 food, destination 505. Only Red's planner is exchanged for the unmodified easel policy at this checkpoint; Gold continues with the new policy and all ordinary turn rules are shared. The control uses the same legal AI order sink.

| Turn | New Red home, warriors, pack | New #222 | Easel Red home, warriors, pack | Easel #222 |
|---|---|---|---|---|
| 254 | 505, 3, 9.349 | Red | 505, 3, 9.349 | Red |
| 255 | 505, 3.8, 15.114 | Red | 564, 4, 8.914 | unaligned, freed by Blue |
| 256 | 473, 4.8, 13.303 | Red | 505, 3.78, 4.243 | Red |
| 257 | 408, 5.8, 14.627 | Red | 535, 4.736, 8.222 | Red |

The easel marches onto the rival's *previous* tile because it outweighs it. Blue reaches the vacated home and releases all 6.348652311253046 people. The new policy stays and fights at arrival, keeps every resident aligned, and loses 0.20 warriors compared with 0.22 on the easel's belated return. The easel regains the clan next end by trade while fighting the Blue army. At 257 the new army can reach a different neutral home, while the easel spends the third end chasing the weakened invader. This same-state reading meets the control's loss-or-release condition without relying on a different opening.

Accepted home candidates counted after filtering (planner-eligible-defence.txt) are 1 at 252 (the threatened home), 5 at 253 (four offensive and the defence), 6 at 254 (five offensive and the defence). Across this three-end window there are 12 eligible home-turns, six distinct offensive tiles (406, 407, 408, 529, 467 and 527), one distinct defensive tile, three decisions to defend it, one successful defence and zero attempted offensive walks. At 254, the best unaligned alternative is tile 407 with 8.645836 people, two ends away and supplied. The army forgoes that gain to protect #222, which the same-state easel releases. The control has one attempted interception, zero protected homes at arrival and 6.34865 people released, recovered one end later. At 257 the new army reaches tile 408 instead.

For Gold's two-end occupation, exact filtering gives one eligible home at 289, tile 134, and one at 290, the same tile with the release marker (planner-eligible-capture.txt). One distinct attempt, one completed win, with 4.6 people released and 7.201299 joining by the next end. #231 is a ring-screen alternative but it does not survive the actual planner filters. Do not count it as an eligible objective.

## Reproduction and limits

The page uses the final planner. The exact control is reproduced in a detached worktree at dabfb83 with the original ai.rs from 9c66613 copied to units/ai_easel.rs and its shared Decision/Give imported from units/ai.rs (remove the duplicate type declarations), then export `plan_easel` from units/mod.rs. Copy planner-exact.rs to cli/examples/exact.rs. Run it with the 252 save or a copy with two EndTurn actions appended. It replays the new checkpoint, then forks and gives Red the old planner for three ends, skipping the usual AI step only after calling both planners once. This changes no turn-system rule. Candidate counts are read by printing each accepted candidate immediately before the priority comparison in clans.rs of that detached worktree; no diagnostics enter the engine branch. planner-control-252.txt, planner-control-254.txt and planner-eligible-defence.txt are the outputs. planner-front.rs records the 12-end watch; planner-fork.rs records the legal Blue pressure from pick; planner-capture.rs records the led Gold Auto opening. Copy the chosen file to engine/cli/examples/ with a valid Rust example name and run `cargo run -p sansfiat --release --example NAME` from engine. The watch trace is from the intermediate full-supply version immediately before the adjacency guard is narrowed to retain the stronger-army attack rule; the overlapping page checkpoints on the final version agree. The first pass and easel have their own separate traces. A supply-ring opportunity screen is only a screen; the final planner also tests actual walk, pack, rival approach and friendly commitments. No multi-map sweep runs.

The focused planner tests show multiple residents at one home, a release held through the next occupation, later relocation of a neutral home, and the same legal Move order to a threatened friendly home. Existing tests retain the old feeding, capital attack, line-cut and land raid expectations. All twelve focused planner tests pass.

## Checks and verdicts

- Goal — Met. On the page, led Red raises one warrior, moves to #429 and sees it join at 283. Watched Gold deliberately releases #482 on 290 and remains through capture on 291; led Gold uses the same legal Move and End turn at 291–292. Page Civ, release hint, text roster, Reach, inspect and save replay agree. The legal withdrawal fork expires the hint without a join.
- D6 — Met. Small 2 Red chooses between 11 feasible homes, then between two and redirects after the population changes. Gold deliberately wins the rival home through both ends. Small 6 Red returns to #222 two ends ahead of Blue and stands through the arrival, protecting 6.348652 people. On the same 254 checkpoint the easel pursues Blue's previous tile and releases the entire clan; the new policy repels Blue while the clan remains aligned. The accepted alternative homes, attempted/completed walks, troop and pack costs, missed capital defence and lost opportunities are recorded above.

The single foreground `timeout 600 engine/check.sh` invocation passes formatting and Clippy, then stops at the existing small-6 release regression. It expects a release at 257 where Red's new planner prevents it. The regression is retargeted to the real small-2 Gold release and retains the release, replay and expiry bounds, with an additional hold check. The final-tree formatting and Clippy pass; `cargo test` passes 518 tests in 63 groups (7 ignored, longest group 46.64 seconds), the wasm build succeeds, all 1,755 native/wasm digest comparisons agree, Node and atlas checks pass, and all 32 browser scripts pass. The final page proof exits zero. All components pass, though the single required full invocation exits 101 at the superseded regression. No judge sweep runs.
