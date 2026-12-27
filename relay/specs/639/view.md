# Build 2 · #699 / #639, read allegiance

Base is `origin/relay/639-base`; the game is the build-1 rules at save version 35. This step changes readings, stage fixtures and the Reach offer. The historical `outlook::claim_to` tile search and its tie-breaks remain available for build-3. It is absent from the public clan offer. No judge sweep or full games in CI.

## Replay

From the repository root, with the normal wasm build:

```sh
cd engine
./build-web.sh
cd ..
node relay/specs/639/play-clans.mjs /tmp/699-view
```

The script uses Start → Tests, each listed case's Step button, map tile selection, normal play chips, Raise, claim painting, End turn, army right-click Move and the Game menu Save to file / Load. It asserts panel and inspect agreement, actual map clan cloth probes, the independent people sums, the current core holds, failed occupation holds in local copies, and replay across a file load. It writes screenshots, native-compatible saved action logs and the turn readings in stdout. Use a fresh output directory for repeat runs. The stage worlds run through the core Tests runner; their placements are the stage fixtures and their subsequent changes are real orders and ends.

## AC7 · Tests screen

The list has thirteen cases, including exactly two new cases. Click the tile repeatedly to cycle its army, resident IDs, other occupants and bare tile. The read-only panel displays the selected ID, Civ and Home separately, the current release sentence, its reasons and links to other residents. It uses the same selection shapes as normal play. Core provides the holds and the verdict. The scene uses the existing clothed sprites or pale neutral circles, with a small household beside a lone unit so both can be read.

### armies-win-clans

Radius 7, Red 10 led, Blue 11, Gold 12. Home H is tile 69 (-1, 0), empty of land claims throughout; S is tile 55 (-2, 0). Camp 18 Red, 4 warriors, begins at S with a 20-food pack. Clan 16 Blue and clan 17 unaligned each start at H with 5 people. Turn 0 Move H, turn 1 Move S, turn 2 Move H, turn 3 Move S. The camp is never hungry. Food at the homes keeps both residents fed and in place.

| Visible turn | Camp 18 tile / people | #16 civ, freedBy, people | #17 civ, freedBy, people |
|---|---|---|---|
| 0 | 55 / 4 | 11, null, 5 | null, null, 5 |
| 1 | 69 / 4 | null, 10, 5.749609375 | 10, null, 5.749609375 |
| 2 | 55 / 4 | null, null, 6.610675756344204 | 10, null, 6.610675756344204 |
| 3 | 69 / 4 | 10, null, 7.598757127127531 | 10, null, 7.598757127127531 |
| 4 | 55 / 4 | 10, null, 8.730882266101027 | 10, null, 8.730882266101027 |

All three borders remain 7 tiles throughout the case. At turn 1 the panel for #16 reads “Unaligned: freed by Red’s army. Staying alone on its home another turn makes it yours.” Its cloth probe is pale (`nearest: none`), with Red cloth for #17. Both panels identify their IDs and link the other resident. The #16 marker disappears at turn 2; at 3 both cloth probes are Red, and they stay Red after the camp leaves. Turn 4 shows Passed and all five holds held. Each resident hold reads its actual ID, home, positive people, fed state, owner and release marker; the army hold checks the actual position and its survival.

Local control: in a copy change the first move from H to S. At step 1 the expected arrival/release/join hold fails with “it does not hold”. Restore the listed case, and its first hold at 1 is held again. In another temporary copy lead Blue instead of Red; #16 at turn 1 says “freed by Red’s army. Staying alone on its home another turn makes it Red’s.” The marker remains 10.

### only-armies-at-homes

Same civ IDs. Red camp #22 and Blue camp #23 start on H at 69; Gold camp #24 starts on J at 96 (1, -3). Red's order paints A, X and K, a connected claim extending to unaligned #18's K at 55 (-2, 0); and deploys its camp over Z at 70. Blue scout #14 starts at V, tile 85. The second resident #17 at H has food at T (0, 0) as well as H, so neither contested resident starves. At end 1 both camps survive on H with people 3.2 and 3.45; Gold's sole camp at J stays at 4.

| ID | Home | Turn 0 civ / tile civ | Turn 1 civ / tile civ | People at 1 |
|---|---:|---|---|---:|
| 16 (contested rival) | 69 | Blue / null | Blue / null | 5.749609375 |
| 17 (contested unaligned) | 69 | null / null | null / null | 5.749609375 |
| 18 (claim only) | 55 | null / null | null / Red | 5.75 |
| 19 (zone only) | 70 | null / null | null / null | 5.75 |
| 20 (scout only) | 85 | null / null | null / null | 5.75 |
| 21 (sole army) | 96 | null / null | Gold / null | 5.75 |

All six clans are fed and their actual home/ID pairs survive the end. The Red claim has 3 tiles after the order (replaces the prior 7, adding K); the two rivals retain 7 each. #18's Home row reads “(-2, 0) · Red’s land” while its Civ row is Unaligned and its cloth is pale. All six probes agree with their civ independently of the border. #22 holds Z, scout #14 is actually on V, and #24 joins its own home resident by army. #16 and #17 both retain their pre-end civ; there is no release marker.

Standing reads Red 14/72 = 19.444444444444445% at start. At end 1 the full population is 81.14921875 and the scores are Red 15.2 / 81.14921875 = 18.730925859960915%, Blue 21.199609374999998 / 81.14921875 = 26.12423101731956%, Gold 21.75 / 81.14921875 = 26.802476148299337%. The actual stage hold checks Red's Standing at end 1 with positive neutral #18 on its new land. The changes during the turn include fight losses and growth; the instant claim/Raise fork below isolates the two orders. All three holds at end 1 are held and the page reads Passed. Perturb locally by putting Blue's army on B instead of H: both the first (contested home) and second (Standing) holds fail at 1. Restore the listed case; it again passes.

## D7 · Small 2 Gold front and text

Open `?size=small&seed=2&run=1`, Lead Gold. At turn 281 select #300 on tile 410 (0, 2) before moving. Gold chip → Raise… → warriors → 2 → Go. Select #459 and right-click 410, End turn four times. Select #300 after three ends (284) and again after the fourth (285), cycle the tile to #459 and back. Save to file at 285, then end while the army stays. Load that same file and select #300, then leave to tile 443 and end. Return to 410 and end. The file's action log replays through both interfaces.

| Save | Visible turn | #300 people | Clan civ / land civ / freedBy | Cloth | Digest |
|---|---:|---:|---|---|---|
| gold-281 | 281 | 6.632258285607059 | 454 / 454 / null | Blue | b44eb526ac06151d |
| gold-284 | 284 | 8.507594893415575 | 454 / 454 / null | Blue | b98d16638fcb02d9 |
| gold-285 | 285 | 9.718954444239246 | null / null / 455 | pale | 308b1e5b8b8ec3bc |
| gold-286 | 286 | 4.707572323471302 | 455 / null / null | Gold | 720db70e99b9fd73 |
| gold-gap-286 | 286 | 4.707572323471302 | null / null / null | pale | 0a95a48f13694599 |
| gold-return-287 | 287 | 5.953806693167879 | 455 / null / null | Gold | be0b0605b9c1244a |

At 285, inspect #459 reads `kind: camp, civ: 455, home: 410, people: 2, hungry: 0`. The clan panel has Civ Unaligned, Home (0, 2) · Unclaimed, and “Unaligned: freed by Gold’s army. Staying alone on its home another turn makes it yours.” Feed item 1238 is `clanFreed`, `by: army, civ: 454, other: 455, clan: 300, turn: 284`, text “Clan 300 is freed from Blue by Gold's army”. The Gold Reach row reads “hold army 459 alone at (0, 2) another turn to win clan 300; the gift reaches 1 clan at your market”. File Load restores digest 308b1e5b8b8ec3bc and the same release panel. At 286 on the stay branch, the clan's new reason is “joined Gold: Gold's army stands on its home”. On the gap branch the old release remains a historical reason and feed item, but the promise is gone. The return event is turn 286 and has `by: army`. The clan remains off Gold's land.

Native replay commands (after building the CLI):

```sh
cd engine
cargo build -p sansfiat
for file in gold-281 gold-284 gold-285 gold-286 gold-gap-286 gold-return-287 red-281-painted-raised; do
  target/debug/sansfiat play --game "/tmp/699-view/$file.json" </dev/null
done
target/debug/sansfiat inspect /tmp/699-view/gold-285.json '#300'
target/debug/sansfiat inspect /tmp/699-view/gold-285.json '#459'
target/debug/sansfiat inspect /tmp/699-view/gold-gap-286.json '#300'
target/debug/sansfiat inspect /tmp/699-view/gold-281.json '#429'
```

The regular text (no inspect command needed) includes a compact roster of every clan by civ, with IDs and home tiles. At 281 there are 145 entries. Relevant group excerpts from the native output:

```text
clan roster (ID@home): ... Blue: ... #300@410 ...; Gold (yours): ... #67@107 ...; unaligned: ... #429@307 ...
```

Gold's market is 452. Blue resident #300 trades at 114, neutral #429 at 105 (6.2217847052599 people); neither is in the largest or the named unaligned market rows for Gold. Gold #67 lives on unclaimed 107. On the release save native text reads:

```text
reach: in reach: hold army 459 alone at (0, 2) another turn to win clan 300; the gift reaches 1 clan at your market
  clan 300 unaligned: freed by Gold's army; staying alone on its home another turn makes it yours
    284 ! Clan 300 is freed from Blue by Gold's army
```

At stay 286 the roster moves #300 to Gold (yours) and the feed contains “285   Clan 300 joins Gold: Gold's army stands on its home”. At gap 286 #300 is still in unaligned, with no current release sentence or hold offer. Native inspect agrees with each row above (market 114 throughout). At return 287 the feed says “286   Clan 300 joins Gold: Gold's army stands on its home”. No stale current marker or sentence.

### Market causes and Standing

A temporary normal play Stage using two civs and a Blue clan #12 at Red's market on owned tile 60 tests a market join immediately after release. Red's army begins on that tile. At end 1 #12 (4 people) is unaligned with freedBy 8; its panel says Red freed it. Select Red, Gift +1 eighteen times (2 → 20); select the army, move to its capital, end. At 2 #12 joins Red (8), still on Red land, freedBy null. The reason is “1 · joined Red: won by Red's gifts”, event `clanJoined, by: gift`. No military hold sentence. On a fresh neutral, no-army fork set gift from 2 to 0 and end five times: #12 joins Red with freedBy null, reason “4 · joined Red: won by trade at Red's market”, event `by: trade`. Both causes display distinctly from the historical army release and the army join.

Small 2 Red, pick 281: paint tile 307 with P then Escape, select #429, and Raise 1 warrior through the Red chip. Home #429 has 6.2217847052599 people on Red land and remains unaligned and pale. For pick, paint and Raise, the independent denominator is 771.6545985210507, with Red numerator 99.67432294764711, Blue 96.11442077862485, Gold 53.00208126129788, shares 0.1291696092250113, 0.12455627292682148, 0.06868627668762864. All three chips and the civ panel use the people share. Native text reads 44 claim tiles and “the claim adds 1 ((-3, -5)): its land is 44 tile(s)”. Red #429 remains in the unaligned roster. After Raise the Reach row reads "in reach: march army 459 to clan 49's home at (-11, -3): end there alone to join it". Select #459 and right-click clan #49's home, tile 97; its actual destination becomes 97. This order uses the packed march even where a store's line cannot sustain an army. Reach prioritises a current release hold, then legal home marches within the pack or supply ring, and shows the gift and rival land objective when available. The historical connected paint search remains pure. The claim legal order lists the land and its drop effect. U/P and connected claim editing also pass the existing civ and CLI scripts.

The standing chart reads the same engine history. The bar and civ panel explicitly describe aligned clans and units as a share of everyone. The feed and inspect read core event provenance, including gift/trade/army and the distinct land capture. Neither infers allegiance from land; the tile/festival/settlement resident rows name the allegiance too.

## Checks

AC7 **met**. Exactly two added listed cases; the first ends at 4, five held, fed positive residents; the second ends at 1, three held, with both rival camps on the same home and all six residents present and fed. Both local perturbations fail the intended hold and the restored cases pass.

D7 **met**. On the real front #300 is Blue at 284, unaligned at 285 (freedBy 455) and Gold at 286. The page's pale → Gold cloth, owner/land rows, current hint, army and inspect readings match native replay and the file reload. The gap and market forks clear the hint, and the roster includes distant #429 and rival #300.

### Check runs

Final page replay `node relay/specs/639/play-clans.mjs /tmp/699-view-verified` exits 0. The additional packed-march Reach case is observed on the real Red pick and accepted by the right-click order. The seven outlook tests, two stage-list tests, nine CLI play tests, all-target clippy, and the targeted clan, civ, Tests and Node scripts pass. Native text for all seven named save files is read on the final CLI, with #300's roster group and current release sentence asserted across the five front checkpoints. The saved digests and the native inspect fields agree.

The one foreground `timeout 600 ./check.sh` reaches the time cap (exit 124) after the atlas check, before the page suite prints its table. Formatting and clippy pass. All 63 Rust test targets report success, 520 tests passed, 7 ignored, zero failed, and the longest file is story at 42.65 seconds. Wasm builds. The five cross-build comparisons agree for 401, 401, 401, 151 and 401 digests. Node view/map checks and the atlas pass. Run the remaining `node www/play/all.mjs` directly on that same revision: all 32 scripts pass in 190.4 seconds, including clans, tests, save, civ, buttons, end and art. Every component of the gate passes. The whole gate is not invoked again. No checks or bounds are relaxed.
