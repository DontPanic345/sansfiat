# Build 2 · Clan allegiance on the map and in text

Replay from the repository with `node relay/specs/639/play-clans.mjs` after `cd engine && ./build-web.sh`. The script uses the page's Start, Tests, Step, tile clicks and normal play controls. It prints the core verdicts, selected clan prose, independently inspected civ and freedBy, people, tile owner, living camps and the map's cloth records. It makes temporary replay files for the field checkpoints. There is no full-game play in CI. The baseline remains origin/relay/639-base.

## Tests · army-wins-clans

Start, Tests, army-wins-clans. Click home tile 84 twice to cycle #12 and #13. Step four times, cycling them at each checkpoint. Red is 8, Blue is 9. The tile stays unclaimed throughout, while the two residents' colours follow the separate allegiances. The army #14 remains at three people throughout, with a full staged pack of 15 food at the start, automatic forage and supply off. Both homes remain at (0, 0).

| Turn | Army tile | Clan #12 civ | Clan #13 civ | #13 freedBy | People each | Holds |
|---|---:|---|---|---|---:|---|
| 0 | 69 | unaligned | Blue | null | 3 | pending |
| 1 | 84 | Red | unaligned | Red | 3.45 | 1 of 4 held |
| 2 | 69 | Red | unaligned | null | 3.9675 | 2 of 4 held |
| 3 | 84 | Red | Red | null | 4.562625 | 3 of 4 held |
| 4 | 69 | Red | Red | null | 5.246905915253373 | all held, passed |

On turn 1 the selection reads “Clan 13 · Unaligned · No festival in reach · Freed by Red’s army. If that civ’s army stays alone on its home another turn, the clan becomes yours.” At turn 2 the release sentence is gone. At turn 3 both selected clans read Red. Their actual map cloth records are respectively null/Blue, Red/null, Red/null, Red/Red, Red/Red.

Remove the first Move order in an in-memory copy of the test and press Step. The core hold fails at turn 1, “Red's army is at (0, 0) and exactly 1 living Red residents at (0, 0) and exactly 1 living unaligned residents at (0, 0) freed this turn by Red's army.” The catalogue is untouched. The script also plays a two-end copy retaining the first Move but omitting departure. #13 is freedBy 8 on turn 1, civ 8 and freedBy null on turn 2, and the core holds pass. The registered case demonstrates the gap instead.

## Tests · only-armies-at-home

Tests, only-armies-at-home, Step. Red 10, Blue 11, Gold 12. Each clan starts at 3 people and finishes at 3.45, remaining on the same home. Select all five by clicking their tiles.

| Clan | Home | Conditions on turn 1 | Land at end | Civ at end | Cloth at end |
|---|---|---|---|---|---|
| #16 | (-3, 0) | Red's initial claim, no army | Red | unaligned | pale |
| #17 | (-2, 0) | Red army's zone, no camp home | none | unaligned | pale |
| #18 | (-1, 0) | Red #21 and Blue #22 share the camp home | none | unaligned | pale |
| #19 | (0, 0) | Gold #23 alone | Gold (was Blue) | Gold | Gold |
| #20 | (-3, 2) | Red scout, no camp | none | unaligned | pale |

The armies at the collision remain alive with 2.4 and 2.5875 people, the sole camp with 3. Red's army's real Zone order paints its home and the neighbouring zone tile, with the held fact checked. The end hold reads all five positive residents, the three camp homes, scout home, owned claim tile, held zone and Standing. Red's Standing is 0.2351500306184936 after the end. The stage finishes held, and the colour and panel readings agree with core. No resident got a release marker.

Standing across immediate orders is also read in the retro script. Load field/pick.json, select Red, press P and click 307, Escape, then Raise… 1 warrior. The neutral clan #429 on that painted tile has 6.2217847052599 people. All three unrounded shares are [0.1291696092250113, 0.12455627292682148, 0.06868627668762864] before the claim, after it and after Raise. This tests the same distinction while the population stays constant.

## Small 6 · real front and replays

Use field/release.json from build-1. The script writes a copy of its orders with the final End turn removed, loads that copy from Start, and selects #375 on tile 499. Then End turn, cycle to the same clan, cycle to army #416, save, reload from Start, select the clan again, end, and select again.

| Turn | #375 owner | freedBy | Reading |
|---|---|---|---|
| 256 | Red 410 | null | Red, Walks to festival 127 |
| 257 | unaligned | Blue 411 | Unaligned, Freed by Blue’s army; stay alone another turn and it becomes yours |
| 257 reload | unaligned | Blue 411 | same owner, release sentence and digest |
| 258 | unaligned | null | Unaligned, Walks to festival 127, no release sentence |

Blue's #416 is at the home on turn 257 with 5 people. Its panel reads Blue's army 416. The army surrenders at the next end on this real front, so this is the expiry checkpoint and the clean stage fork supplies the successful second end. The mixed-resident tile is exercised in the Tests screen above. The release is an actual military event, turn 256, `clanFreed`, by army, civ 410, other 411, clan 375, matching inspect. Gift and trade continue to use the core's distinct By causes in event and note prose.

From engine, substitute the temporary directory printed by the script:

```sh
target/debug/sansfiat play --game /tmp/sansfiat-clans-zrmJeb/before.json
target/debug/sansfiat play --game /tmp/sansfiat-clans-zrmJeb/release.json
target/debug/sansfiat play --game /tmp/sansfiat-clans-zrmJeb/gap.json
target/debug/sansfiat inspect /tmp/sansfiat-clans-zrmJeb/release.json '#375'
```

Text excerpts from the three replay views (roster entries extracted by ID):

- Turn 256: roster Red contains #375; unaligned contains #3.
- Turn 257: unaligned contains #375 and #3. “clan #375 unaligned at 499 (3, -5): freed by Blue's army. If that civ's army stays alone on its home another turn, it becomes yours.”
- Turn 258: unaligned contains #375 and #3; no release line.
- Both `why 375` and `why 3` read the respective ID's reasons. #3 has 9.274503763556147 people at tile 111, market 31, outside the led market list. The roster includes every surviving clan, grouped by its explicit civ or unaligned, in one line to preserve the existing text view line bound.

Reach no longer gives a claim as an allegiance order. The pure claim_to function still returns the connected path and covered residents for the later historical controller. An army already on a freed home gets a hold suggestion, an available army in supply reach can get a legal march to a home, and gift and rival-land objectives retain their own lines. The editable complete claim order remains in the text view. Inspect and page readings use one current-turn freed_by query. The normal Standing tooltip and end chart already read aligned clan and unit shares; the feed already uses core event text. Tile and festival clan rows now name the owner too.

## Owned-line verdicts

- AC7 — Met. Two catalogue cases, both shown and held at their final turns, stable positive residents, two living rival camps on one home, sole camp contrast and separate scout/zone/claim-only homes. The perturbation fails at turn 1.
- D7 — Met for the view. The real front reads Red, unaligned (Blue release) and unaligned (expired) at 256–258, save/reload agrees, text roster and reason reads cover rival and remote clan IDs, and the mixed-home stage checks the successful capture and gap. The real army cannot finish the second end because it surrenders; the fed stage fork demonstrates that end and clears the hint. No change to the build-1 AC2 field verdict.

## Checks

The focused outlook (5), stage catalogue (2) and CLI play (9) tests pass. The page replay script passes, including the perturbation, clean-hold fork, field save/load/expiry and the immediate Standing orders. The final stage-list and verdict pins pass in Node and the browser.

The single foreground `timeout 600 engine/check.sh` invocation passed formatting, clippy (warnings denied), the complete Rust test suite, wasm build and all 1,755 cross-build digests. It exited 1 at the obsolete Node assertion expecting “None” for the neutral Civ row. Updated that pin, then the old Gift tooltip assertion that named the led civ even in a rival panel. On the final tree, `node www/check.mjs`, `node www/check-map.mjs`, `node www/assets/draw-atlas.mjs --check` and `node www/play/all.mjs` all exit zero. Every one of the 32 browser scripts passes, including Tests, civ, clan map, selection, feed, inspect, save and end. All component checks pass; the full invocation did not exit zero. No judge sweep ran.
