# Build 1 · Allegiance and Standing

Engine revision 2083e7f, from origin/relay/639-base. The old observations are in baseline.md. No judge sweep ran. The two new demonstration stages and clan/Reach presentation are for build-2.

## Normal rules and machine readings

The step after units and claim groups living camps by home, with one civ or several as the result for each tile. It reads each resident once in ID order. A neutral resident joins a sole army civ and a rival resident is freed. There is no action for a contested home, a scout, a zone alone or a resident of the same civ. Capital fall happens first in units. The existing siege-and-fall stage now expects Red's clan on the fallen capital and a neutral clan at the outlying home. The old fall regression still checks the release before occupation.

All five routes to the former land-alignment pass are gone. Founding's reach, fallback clan and own-clan selection remain. The ordinary lean step remains before AI and units. Release keeps both credit maps, zeros drawn, and records `freed: {by, turn}` with the next visible world turn. Join clears this marker. The marker expires as World.turn advances. The event uses `kind: clanFreed, civ: former owner, other: army civ, by: army`. Joins use the normal counters and `clanJoined / by: army`. The loss has its own judge motion count and is visible to both civs in feed/alerts. Clan inspect exposes `civ` and nullable `freedBy` at the top level; tile inspect gives the land's civ separately. The wasm clan row carries the serialized `freed` field when present. It is safe to use its `by` when its `turn` equals the view's turn.

Standing now has one term, aligned clans' people plus each unit's people over all people. The judge samples it directly at +200, including solo gains and end ranks. Actual land-change, claim, held-tile and guard counts remain. Save version 35 and the CLI digests are pinned.

## Small 2 Red · page forks

From engine, start a fresh page with `node www/play/live.mjs start '?size=small&seed=2&run=1'` and lead Red. Use inspect #429, button Red, key p, click 307, Escape; inspect #429 and 307 independently. Key u and click 307 drops the tile, then p and click restores it. Raise… 1 warriors from the civ panel. Select #459 and right-click 307 (Move there), End turn twice. The control orders Move to 248 instead and ends twice. For departure select #459 and right-click 248, then end three times. The actual page checkpoints are below. The saved forks in field/ can be loaded from Start or with live.mjs load; they also replay in `target/debug/sansfiat inspect FILE '#429' --turn N`. The page controls produced the saves, including their complete order logs.

| Checkpoint | Turn | Home #429 | Clan civ | Army #459 home, people | Other living camps (id:civ@tile) |
|---|---:|---:|---|---|---|
| Pick | 281 | 307 | null | none | none |
| Paint, drop, restore | 281 | 307 | null | none | none |
| Raise | 281 | 307 | null | 166, 1 | none |
| Approach | 282 | 307 | null | 248, 1 | 466:454@378, 467:455@132 |
| Arrive (field/neutral-capture.json) | 283 | 307 | Red 453 | 307, 1 | 466:454@286, 467:455@230 |
| Hold short (field/neutral-control.json) | 283 | 307 | null | 248, 1 | 466:454@286, 467:455@230 |
| Depart | 284 | 338 | Red 453 | 249, 1 | 466:454@230, 467:455@286 |
| Depart | 285 | 338 | Red 453 | 248, 1 | 466:454@132, 467:455@410 |
| Depart (field/departure.json) | 286 | 338 | Red 453 | 248, 1 | 466:454@132, 467:455@410 |

At turn 281 #429 has 6.2217847052599 people. At 282 it has 7.155052411048885 and there is only a ClanFarming event. At 283 it has 4.114155136353109 after dividing (daughter #468 at 278). Only arrival emits ClanJoined turn 282, by army, for #429. The control has the same division and no join. No leaning or fall changes its civ in the departure interval. The clan moves its own home to 338 after capture, where there is no army.

The empty-end paint and no-paint forks both have #429 still neutral at 307, with 7.155052411048885 people on turn 282. Both Standing vectors are identical (Red 0.1336818565483731, Blue 0.13473703516804877, Gold 0.06461296234604014). Only the border differs. field/pick.json and field/paint.json are the pre-end forks. The old rule in baseline.md made the clan Red's on the claim order itself.

Scout control: from a fresh pick, select Red's scout #456 and right-click 307, no Raise. At 282 scout home 248; at 283 home 307, #429 still neutral. Other camps at 286 and 42. The scout's arrival alone produces no military join.

### Standing arithmetic

From the page's full clan and unit rows, all people = 771.6545985210507 at every immediate pick/order reading below. Red #453 rank 1, Blue #454 rank 2, Gold #455 rank 3. Each has one two-person scout (#456, #457, #458). Clan #67 is Gold's but lives off its land at tile 107, with 6.314634745548088 people. #429 remains neutral on Red's painted tile.

| Order reading | Red numerator / share | Blue numerator / share | Gold numerator / share |
|---|---|---|---|
| Pick | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |
| Paint 307 | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |
| Drop 307 | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |
| Restore and Raise 1 | 99.67432294764711 / 0.1291696092250113 | 96.11442077862485 / 0.12455627292682148 | 53.00208126129788 / 0.06868627668762864 |

Displayed chips are Red 12.9%, Blue 12.5%, Gold 6.9% in each snapshot (old pick 21.5%, 21.2%, 8.4% in baseline.md). The donor #55 has 13.415184521500116 before, 12.415184521500116 after, #459 has 1.0. At arrival Red numerator 112.4933807504691 and denominator 808.4725357297754 for 0.13914310725339096, against the short control 0.13405430713399122 on the same world population. Difference 4.114155136353109 / 808.4725357297754. The border order and muster add no Standing.

## Small 6 Blue · field release and fall

The closest rival home #238 is tile 501. A direct march from Blue's capital 755 to 501 takes Red's capital 472 on its fourth end, visible turn 254. #238 is neutral at that view, away from the army, with no freed marker; next end the army #416 at 501 joins it by army. This is fall plus join. To avoid the capital, use a waypoint march.

A durable resident is #375, Red 410, 6.037168786211578 people at home 499. Lead Blue #411 at turn 250; raise a single warrior #416. Move to 499 for three ends, arriving at 669, 592, 505. Then move to 504, 503, 502, 501, 500, 499, ending after each. At 258 Red #418 stands at 501 with 5 warriors; Blue #416 is at 500 with 1. At 259 Blue is alone at 499, Red at 500, #375 is unaligned and inspect freedBy is 411. The feed has ClanFreed turn 258, civ 410, other 411, by army. field/release-one.json is that view. Holding one more end loses Blue's army, Red #418 survives at 499 (4.78 people), and #375 joins Red by army at 260. This confirms a different army civ can win the freed clan but does not prove two uncontested Blue ends.

For the expiry and reload checkpoint use field/release.json. From Blue's pick raise one, raise another into #416, end; raise one into #416, end; raise two more into #416. At turn 252 it has five warriors. Move to 499 and End turn, repeat five times. Blue #416 follows 669, 564, 474, 470, 499. At 257 it is alone at 499, Red #418 is at 206 with 3 people. #375 changes Red → null; feed turn 256, freedBy 411. The army has 0 food and hungry 2. Load the save from Start. Page inspect on reload: turn 257, civ null, freedBy 411, digest 69cf27f915538daa. After one end the army surrenders, #375 stays at 499 neutral, freedBy null, digest 112734e906f8e8c7. The replay regression reproduces these orders, saves at 257 and asserts expiry at 258. Build-2 can use this save to read the release and expiry and use its fed demonstration stage for a clean second uncontested end.

Standing on the 257 release: denominator 630.4566665184763. Red numerator 55.859799663861004 / share 0.08860212387368573; Blue 55.743875729485225 / 0.08841825091217682; Gold 57.47712125148831 / 0.0911674414815691. Chips 8.9%, 8.8%, 9.1%. Holding the snapshot's other people fixed, before military release Red would have 61.89696845007258, and it loses exactly 6.037168786211578 from its numerator. Denominator is unchanged. The focused test also checks the same arithmetic without concurrent economy changes (7 people released).

## Focused checks

- core/tests/allegiance.rs: mixed residents 6 neutral, 7 rival, 8 own and a 9-person resident in the neighbouring zone. Two red camps and one blue camp on the home change nobody. Move blue off: neutral joins Red, rival becomes neutral, own unchanged, neighbouring resident neutral. Separate gap fork removes the Red camps, waits, then Gold joins the freed rival. Staying gives Red the freed rival on its second assessment. Moving the neighbouring resident's home to the camp makes it join on the next assessment. Leaving all but scout gives no new alignment. The same test checks one military loss event, marker timing, and removal of the freed person's share only from the former civ.
- Market credit: release of a Blue resident on Blue land by Red leaves both Blue and Gold leanings at 2.0, Blue gift credit 2.0 and drawn reset from 2 to zero. After Red leaves and ordinary lean fades by 3%, the two 1.94 scores tie; Blue (lower civ ID) joins by Gift and clears the marker. The existing strongest/tie test uses 1.001 / 0.97 credit, fading to 1.001 (or 1.5015 for the stronger rival), lower civ wins ties; under-threshold 0.9 fades to 0.873. Existing Gift/Trade tests check causes with 80%/20% gift provenance, award splitting, trade-only market credit and 3% decay. Existing page civ touch point shows gift leaning rises in one end. Small 2 Red had no neutral attendee on its claimed land in reach of its actual capital market at pick or the following ten empty ends, so the specified retro gift fork was not established.
- Fall: an outlying clan remains neutral without marker even if a leftover camp of the fallen civ is present. Existing capital-fall regression checks release and stores; siege stage checks the occupied capital resident joins the winner and outlying resident remains neutral.
- Claim cut: the existing cut test now includes a Red resident on the disconnected tile (-1,0), still Red after Blue takes the connector (-3,0) and allegiance runs. Claim/drop, initial claim and settlement founding no longer call a land-alignment pass.
- The 25 leaning, 15 claim and 32 units focused regressions passed. The three allegiance regressions passed in the first full check including the normal field replay. The first full check stopped on three old save-version messages. Corrected those pins, the superseded siege hold and the native view line-count regression without raising the existing bound. The final check result is below.

## Owned-line verdicts

| Line | Verdict | Reading |
|---|---|---|
| AC1 | Met | #429 arrival and short control, 282–283. Mixed resident check covers every resident at the home. |
| AC2 | Not met in the specified field proof | #375 is Red then free, but the army is gone on the next field end. Focused rule proves the second uncontested end joins. No clean second uncontested field end recorded. |
| AC3 | Met | #429 keeps Red through departure and own home move, 284–286. |
| AC4 | Met | Claim/drop/restore and empty-end fork, border only, unchanged Standing. |
| AC5 | Not met in the full page proof | Scout #456 on #429 is neutral, focused contested, scout and zone checks pass. Collision stage belongs to build-2. |
| AC6 | Met | Three full-precision chip sums at pick, paint and Raise; neutral on land, aligned off land. |
| D1 | Not met in the full page proof | Focused same-civ stack, contested, gap and return checks hold; small 6 field release/hold is interrupted by army loss. |
| D2 | Met | #429 departure, #375 release by rival army, #238 released by capital fall off the occupied home. |
| D3 | Met | Page paint/drop/restore, claim cut resident holds its membership; no blanket land alignment routes. |
| D4 | Not met in the full page proof | Focused gift/trade, tie, fade and freed-credit join checks pass; the claimed-home retro gift control was unavailable in this interval. |
| D5 | Met | Full-precision chip sums, same rank after Raise, freed numerator arithmetic, judge and end read stats. |

## Final checks

The corrected full check passed formatting, clippy with warnings denied, all Rust tests (including the old siege stage, CLI save pins and new release replay), wasm build, native/wasm cross-build comparisons (1755 digests in five cases), Node data/map checks and atlas check. The command reached the ten-minute timeout during the page scripts after detecting the missing ClanFreed sound entry. The manifest now maps this event to the existing clan-loss sound. The art script passed on its focused rerun. The full browser suite then passed all 32 scripts in a separate call on the final tree, including art, civ, game, inspect, save and Tests. No judge sweep ran.
