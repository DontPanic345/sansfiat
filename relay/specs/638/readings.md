# #638 build-5 readings

| Line | Verdict | Reading |
| --- | --- | --- |
| Goal | Met | Red wins clan 2 and takes Blue's clan 233 in two turns. The panel, feed, inspect and CLI show the freed turn. All seven AI games have army wins, with 474 in total. |
| AC1 | Met | Red's warrior reaches clan 2 at the end of turn 283. The feed credits Red's army and the panel and inspect show Red. The AI logs record 474 army joins. |
| AC2 | Met | Clan 233 has civ null and freed 453 at turn 294, then civ 453 and freed null at 295. Of 80 AI freeings, the attacker takes 47 on the next turn and 12 later. Another civ takes 16, and 5 have no next alignment by +200. |
| AC3 | Met | Clan 2 stays Red through turn 295, ten turns after the warrior leaves. |
| AC4 | Met | Clan 429 stays unaligned at turn 282 under land 453. All seven maps have zero post-pick land joins. The base had 19–54 per map. |
| AC6 / D5 | Met | All 21 rounded pick shares match [base.md](base.md). Red's 251.286 people in clans plus 3.000 in units give 27.4% on the page. The Standing tooltip names the two population sources. |
| D2 | Not met | There are zero joins or leaves by land. All 80 freeings come from army occupation, but their JSON omits the required `by` key. See the repro in [notes.md](notes.md). |
| D3 | Met | On large 8 at +90, tile 2781 passes from Gold to Blue while clan 1857 stays Blue. On small 9 at +42, six Gold clans stay Gold when their home is cut off from Gold's claim. All 31 alignment changes in the `ClaimTaken` table have a same-turn army event. |
| D4 | Met | The staged page shows Blue free clan 12 at turn 1. Red's gift rises from 0 to 2 and clan 12 joins by gift at turn 6. The AI games have 3 gift joins plus 3 gift transfers, and 7 trade joins. The base has 7 gift and 9 trade joins in its event reading. |
| D6 | Not met | Every surviving AI civ wins by army. AI-led beats idle in 19 of 21 games, and Red's Reach margin shrinks on all three m5 comparisons. The old owners stand on the home or win it back in only 15 of 78 reachable cases. The watched page shows all three civs winning but only Gold freeing by +60. |
| D7 | Met | The same turn-294 state names Red and the one-turn follow-up in the panel, feed and CLI's unaligned list. Inspect gives civ null and freed 453. |
| D8 | Met | The led table has 21 rows with Standing and place for Reach, AI-led, idle and unled. Both sweeps finish all seven pre-games by centres with zero panics and digest mismatches. |

[Page evidence and both screenshots](page.md). Regenerate the all-AI tables with
`python3 -I relay/specs/638/readings.py` after building the release CLI.

## Sweep against the benchmark base

Both reports are from `sansfiat sweep --judge --json` using release binaries. The base worktree is `origin/relay/638-base` at `b3a4146` (engine from `fe5fe53`). The piece engine is at `5c37bb8`. The raw reports are [base.json.gz](base.json.gz) and [piece.json.gz](piece.json.gz).
`sansfiat judge --compare base.json piece.json` lists 311 metrics, with 248 changes, one metric present only in the base and 18 only in the piece. The reports have no noise floor.


Standing / place at each game’s end. See the compressed reports for the end turn of each led game. On the benchmark base the sweep has AI-led and idle controls. The separate m5 Reach figures appear below.

| Map | Civ | Reach | AI-led | Idle | Unled | Base AI-led | Base idle |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small 2 | Red | 42.4% / 1 | 42.6% / 1 | 25.1% / 2 | 43.4% / 1 | 34.2% / 1 | 28.7% / 2 |
| small 2 | Blue | 27.2% / 2 | 37.0% / 2 | 26.9% / 2 | 35.8% / 2 | 0.0% / 3 | 0.0% / 3 |
| small 2 | Gold | 6.3% / 3 | 11.6% / 3 | 2.4% / 3 | 11.4% / 3 | 10.6% / 3 | 0.0% / 3 |
| small 3 | Red | 25.7% / 1 | 34.4% / 1 | 0.0% / 3 | 34.1% / 1 | 0.0% / 3 | 0.0% / 3 |
| small 3 | Blue | 8.2% / 2 | 22.5% / 2 | 5.7% / 2 | 25.6% / 2 | 27.9% / 2 | 5.6% / 2 |
| small 3 | Gold | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 |
| small 6 | Red | 46.1% / 1 | 32.9% / 1 | 0.0% / 3 | 25.8% / 2 | 0.0% / 3 | 0.0% / 3 |
| small 6 | Blue | 18.2% / 3 | 36.9% / 1 | 0.0% / 3 | 20.0% / 3 | 0.0% / 3 | 0.0% / 3 |
| small 6 | Gold | 18.6% / 2 | 18.6% / 2 | 8.7% / 3 | 41.9% / 1 | 0.0% / 2 | 8.9% / 2 |
| small 9 | Red | 12.1% / 3 | 14.9% / 3 | 0.0% / 3 | 25.7% / 1 | 0.0% / 3 | 0.0% / 3 |
| small 9 | Blue | 19.7% / 2 | 17.4% / 2 | 9.7% / 3 | 17.3% / 2 | 16.3% / 3 | 10.3% / 2 |
| small 9 | Gold | 50.2% / 1 | 35.8% / 1 | 15.9% / 2 | 0.0% / 3 | 35.0% / 1 | 16.4% / 2 |
| medium 8 | Red | 24.0% / 1 | 16.5% / 1 | 10.7% / 1 | 18.1% / 1 | 15.5% / 1 | 9.8% / 1 |
| medium 8 | Blue | 7.0% / 3 | 7.0% / 3 | 3.2% / 3 | 8.3% / 2 | 3.5% / 3 | 3.2% / 3 |
| medium 8 | Gold | 7.5% / 3 | 9.9% / 2 | 6.9% / 3 | 7.6% / 3 | 7.5% / 2 | 6.9% / 2 |
| medium 9 | Red | 6.9% / 3 | 12.9% / 3 | 5.4% / 3 | 13.1% / 3 | 8.6% / 3 | 5.5% / 3 |
| medium 9 | Blue | 17.5% / 2 | 16.1% / 2 | 8.8% / 3 | 17.5% / 2 | 14.2% / 2 | 12.0% / 2 |
| medium 9 | Gold | 4.4% / 3 | 24.5% / 1 | 3.7% / 3 | 22.1% / 1 | 19.2% / 1 | 4.8% / 3 |
| large 8 | Red | 4.9% / 2 | 9.1% / 2 | 4.8% / 2 | 10.3% / 2 | 8.3% / 1 | 4.2% / 2 |
| large 8 | Blue | 6.4% / 3 | 20.0% / 1 | 7.6% / 2 | 16.3% / 1 | 8.3% / 1 | 0.0% / 3 |
| large 8 | Gold | 0.0% / 3 | 0.0% / 3 | 0.0% / 3 | 3.0% / 3 | 0.0% / 3 | 0.0% / 3 |

### Red on the m5 maps

| Map | Piece Reach / AI-led | Piece Reach lead | m5 Reach / AI | m5 Reach lead |
| --- | ---: | ---: | ---: | ---: |
| small 2 | 42.4% / 42.6% | -0.2 pp | 89.5% / 33.8% | +55.7 pp |
| small 6 | 46.1% / 32.9% | +13.2 pp | 51.7% / 26.7% | +25.0 pp |
| medium 8 | 24.0% / 16.5% | +7.5 pp | 51.9% / 16.3% | +35.6 pp |

### Totals

Unled games supply the doubt, end and +200 Standing totals. Ranked led-game totals follow. The led mean Reach margin over AI-led is -3.2 pp across the 21 rows.

| Measure | Base | Piece |
| --- | ---: | ---: |
| Lead changes | 9 | 18 |
| Maps with a lead change | 5 | 4 |
| Mean spread at +100 | 21.0% | 18.2% |
| Mean spread at +200 | 21.7% | 20.8% |
| Swings | 14 | 27 |
| Lead changes, claims off | 5 | 31 |
| Maps with a lead change, claims off | 2 | 6 |
| Early ends (of 7) | 1 | 0 |
| Early ends, fighting off (of 7) | 0 | 0 |
| Mean turns to end | 205.0 | 228.6 |
| Mean turns to end, fighting off | 228.6 | 228.6 |
| Capitals fallen | 5 | 2 |
| Capitals fallen, fighting off | 0 | 0 |
| Mean top Standing at +200 | 25.7% | 28.6% |
| Mean aligned Standing at +200 | 40.5% | 56.5% |
| Pre-games ending by centres (of 7) | 7 | 7 |
| Panics | 0 | 0 |
| Digest mismatches | 0 | 0 |

| Led measure | Base AI-led | Piece AI-led | Base idle | Piece idle | Piece Reach |
| --- | ---: | ---: | ---: | ---: | ---: |
| Games with a rank change | 15 | 16 | 14 | 13 | 14 |
| Rank changes | 42 | 43 | 24 | 22 | 42 |
| Lead changes | 44 | 45 | 18 | 11 | 39 |
| Early ends | 8 | 2 | 9 | 6 | 2 |
| Led capital fell | 8 | 2 | 9 | 6 | 2 |
| Led civ won | 6 | 8 | 1 | 1 | 5 |
| Mean final Standing | 10.0% | 20.0% | 5.5% | 6.9% | 16.8% |

| AI-led over idle | Base | Piece |
| --- | ---: | ---: |
| Civs ahead (of 21) | 13 | 19 |
| Mean Standing gain | +4.4 pp | +13.1 pp |

### Clan motion beside the base

The base event counts come from [base.md](base.md), whose cutoff is the first founding join. Piece event counts use the exact pick. Army wins and frees and base land joins and leaves are comparable counts of the two mechanisms. Gift and trade include direct transfers where they are recorded as a leave to a receiver.

| Map | Army wins / freeings | Base land joins / leaves | Gift / trade, piece | Gift / trade, base | ClaimTaken, piece / base | Capitals fell, piece / base |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| small 2 | 59 / 11 | 30 / 8 | 0 / 0 | 1 / 1 | 6 / 14 | 0 / 1 |
| small 3 | 41 / 9 | 54 / 3 | 1 / 0 | 0 / 0 | 4 / 5 | 1 / 1 |
| small 6 | 63 / 2 | 28 / 4 | 2 / 2 | 0 / 6 | 5 / 3 | 0 / 2 |
| small 9 | 92 / 20 | 45 / 1 | 0 / 2 | 5 / 0 | 29 / 5 | 1 / 0 |
| medium 8 | 33 / 0 | 19 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| medium 9 | 61 / 1 | 35 / 0 | 0 / 0 | 0 / 0 | 0 / 0 | 0 / 0 |
| large 8 | 125 / 37 | 41 / 2 | 3 / 3 | 0 / 2 | 59 / 6 | 0 / 1 |

The sweep’s `land_joins` counts alignments occurring on the new owner’s land, including army wins. Alignment causes come from event `by`. The event window below ends at +200. The sweep’s general motion and end columns can include later turns.

The piece's `ClaimTaken` and capital columns here use the +200 event window.
The per-civ motion below uses that same window. The judge's gift and trade columns
credit the receiver on direct transfers. The event table reports those separately
under Leaves.

The `ClaimTaken` table shows the civ before the turn and after the turn executes.
There are 25 unchanged rows, 31 army alignment changes for existing clans, one new
clan joining by army and four clans gone by the next snapshot. A home on the occupied tile can change alignment in
the later army-win step of that same turn. Detached land can lose its claim with
its clans still aligned, as at small 9 +42. Detached homes are attributed to one
taking when only one `ClaimTaken` from that owner occurs that turn.

For D6, [canvas.md](canvas.md) counts 14 answers under its contest-or-win definition.
This reading also counts Red standing on clan 756's home four turns after Blue
frees it at small 2 +110. The prior owner has a five-turn route in 78 fully
observed cases. One reachable loss at +195 in large 8 has four turns of follow-up
inside the window and is listed separately. The sampled reasons cover 86 camps
on small 2 and 38 on medium 8.

## All AI, pick through +200

A `ClanFreed` denotes an army freeing in the rule and text. The recorded `by` field is reported separately.

Events carry the turn that executes them. Inspection at the following turn number reads that step's settled state. Five-turn answers use end-of-turn positions or any return by army, gift or trade. Walks start immediately after the freeing, use the engine's path and turn costs, and credit banked labour only on a continuing march. A walk measures distance over terrain. Combat and provisioning can affect whether it succeeds.

### Standing at the pick

| Map | Turn | Red | Blue | Gold |
| --- | --- | --- | --- | --- |
| small 2 | 281 | 21.5% | 21.2% | 8.4% |
| small 3 | 179 | 13.7% | 6.4% | 5.4% |
| small 6 | 250 | 11.5% | 9.6% | 10.0% |
| small 9 | 249 | 9.9% | 6.3% | 13.6% |
| medium 8 | 280 | 5.9% | 3.8% | 4.2% |
| medium 9 | 294 | 7.6% | 5.1% | 5.1% |
| large 8 | 309 | 2.6% | 4.3% | 2.6% |

### Clan motion by cause

| Map | Joins | Leaves | Freeing `by` | Claims taken | Capitals fell |
| --- | --- | --- | --- | --- | --- |
| small 2 | army 59 | — | missing 11 | 6 | 0 |
| small 3 | army 41 | gift 1 | missing 9 | 4 | 1 |
| small 6 | army 63, gift 1, trade 2 | gift 1 | missing 2 | 5 | 0 |
| small 9 | army 92, trade 2 | — | missing 20 | 29 | 1 |
| medium 8 | army 33 | — | — | 0 | 0 |
| medium 9 | army 61 | — | missing 1 | 0 | 0 |
| large 8 | army 125, gift 1, trade 3 | gift 2 | missing 37 | 59 | 0 |

### Army motion and answers

| Map | Civ | Army wins | Freed | Lost | Answered / reachable | Late | Capital fell |
| --- | --- | --- | --- | --- | --- | --- | --- |
| small 2 | Red | 22 | 2 | 7 | 1/6 | 0 | — |
| small 2 | Blue | 16 | 1 | 3 | 1/3 | 0 | — |
| small 2 | Gold | 21 | 8 | 1 | 0/1 | 0 | — |
| small 3 | Red | 23 | 8 | 1 | 0/1 | 0 | — |
| small 3 | Blue | 18 | 1 | 8 | 2/8 | 0 | — |
| small 3 | Gold | 0 | 0 | 0 | 0/0 | 0 | +7 |
| small 6 | Red | 14 | 1 | 1 | 0/1 | 0 | — |
| small 6 | Blue | 16 | 1 | 1 | 1/1 | 0 | — |
| small 6 | Gold | 33 | 0 | 0 | 0/0 | 0 | — |
| small 9 | Red | 34 | 12 | 8 | 0/8 | 0 | — |
| small 9 | Blue | 12 | 0 | 0 | 0/0 | 0 | — |
| small 9 | Gold | 46 | 8 | 12 | 2/12 | 0 | +126 |
| medium 8 | Red | 25 | 0 | 0 | 0/0 | 0 | — |
| medium 8 | Blue | 7 | 0 | 0 | 0/0 | 0 | — |
| medium 8 | Gold | 1 | 0 | 0 | 0/0 | 0 | — |
| medium 9 | Red | 22 | 0 | 0 | 0/0 | 0 | — |
| medium 9 | Blue | 17 | 0 | 1 | 0/1 | 0 | — |
| medium 9 | Gold | 22 | 1 | 0 | 0/0 | 0 | — |
| large 8 | Red | 36 | 0 | 0 | 0/0 | 0 | — |
| large 8 | Blue | 61 | 20 | 17 | 5/16 | 1 | — |
| large 8 | Gold | 28 | 17 | 20 | 3/20 | 0 | — |

### Every freed clan

| Map | Turn | Clan | Tile | From | By | Next alignment | Closest old army | Five-turn answer |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small 2 | +12 | 64 | 77 | Red | Gold | Gold by army after 1 turns | 2 turns (#466) | no |
| small 2 | +12 | 482 | 107 | Red | Gold | Gold by army after 1 turns | 5 turns (#466) | no |
| small 2 | +15 | 486 | 136 | Blue | Gold | Gold by army after 1 turns | 5 turns (#467) | no |
| small 2 | +56 | 619 | 107 | Red | Gold | none by +200 | 5 turns (#466) | no |
| small 2 | +57 | 628 | 86 | Red | Gold | Gold by army after 1 turns | 5 turns (#466) | no |
| small 2 | +68 | 639 | 231 | Blue | Gold | Gold by army after 2 turns | 3 turns (#600) | no |
| small 2 | +88 | 689 | 129 | Red | Gold | none by +200 | 9 turns (#640) | no |
| small 2 | +92 | 680 | 85 | Red | Gold | none by +200 | 5 turns (#716) | no |
| small 2 | +110 | 756 | 379 | Red | Blue | Blue by army after 2 turns | 2 turns (#745) | stood on home after 4 turns |
| small 2 | +114 | 756 | 379 | Blue | Red | Blue by army after 1 turns | 1 turns (#600) | won back after 1 turns |
| small 2 | +120 | 730 | 254 | Gold | Red | Red by army after 5 turns | 2 turns (#729) | no |
| small 3 | +8 | 42 | 249 | Blue | Red | Red by army after 1 turns | 1 turns (#184) | no |
| small 3 | +21 | 42 | 249 | Red | Blue | Blue by army after 1 turns | 3 turns (#180) | no |
| small 3 | +78 | 265 | 253 | Blue | Red | Red by army after 2 turns | 4 turns (#254) | no |
| small 3 | +109 | 42 | 249 | Blue | Red | Blue by army after 3 turns | 3 turns (#254) | won back after 3 turns |
| small 3 | +113 | 42 | 249 | Blue | Red | Blue by army after 3 turns | 1 turns (#254) | won back after 3 turns |
| small 3 | +117 | 274 | 254 | Blue | Red | Red by army after 1 turns | 3 turns (#268) | no |
| small 3 | +119 | 280 | 252 | Blue | Red | Red by army after 1 turns | 4 turns (#254) | no |
| small 3 | +174 | 300 | 226 | Blue | Red | none by +200 | 4 turns (#254) | no |
| small 3 | +183 | 302 | 280 | Blue | Red | Red by army after 4 turns | 3 turns (#254) | no |
| small 6 | +22 | 116 | 714 | Blue | Red | Blue by army after 2 turns | 1 turns (#418) | stood on home after 1 turns |
| small 6 | +28 | 498 | 594 | Red | Blue | Blue by army after 1 turns | 3 turns (#417) | no |
| small 9 | +21 | 86 | 353 | Gold | Red | Gold by army after 1 turns | 1 turns (#371) | won back after 1 turns |
| small 9 | +23 | 86 | 353 | Gold | Red | Red by army after 1 turns | 1 turns (#371) | no |
| small 9 | +36 | 330 | 209 | Gold | Red | Red by army after 1 turns | 1 turns (#371) | no |
| small 9 | +39 | 395 | 232 | Gold | Red | Red by army after 1 turns | 2 turns (#371) | no |
| small 9 | +44 | 41 | 258 | Gold | Red | Red by army after 1 turns | 3 turns (#371) | no |
| small 9 | +44 | 260 | 258 | Gold | Red | Red by army after 1 turns | 3 turns (#371) | no |
| small 9 | +44 | 267 | 258 | Gold | Red | Red by army after 1 turns | 3 turns (#371) | no |
| small 9 | +44 | 370 | 258 | Gold | Red | Red by army after 1 turns | 3 turns (#371) | no |
| small 9 | +44 | 382 | 258 | Gold | Red | Red by army after 1 turns | 3 turns (#371) | no |
| small 9 | +44 | 433 | 258 | Gold | Red | Red by army after 1 turns | 3 turns (#371) | no |
| small 9 | +52 | 330 | 209 | Red | Gold | Gold by army after 7 turns | 1 turns (#362) | no |
| small 9 | +63 | 395 | 232 | Red | Gold | Gold by army after 3 turns | 5 turns (#356) | no |
| small 9 | +64 | 41 | 258 | Red | Gold | Gold by army after 1 turns | 5 turns (#356) | no |
| small 9 | +64 | 260 | 258 | Red | Gold | Gold by army after 1 turns | 5 turns (#356) | no |
| small 9 | +64 | 267 | 258 | Red | Gold | Gold by army after 1 turns | 5 turns (#356) | no |
| small 9 | +64 | 370 | 258 | Red | Gold | Gold by army after 1 turns | 5 turns (#356) | no |
| small 9 | +64 | 382 | 258 | Red | Gold | Gold by army after 1 turns | 5 turns (#356) | no |
| small 9 | +64 | 433 | 258 | Red | Gold | Gold by army after 1 turns | 5 turns (#356) | no |
| small 9 | +86 | 186 | 263 | Gold | Red | Gold by army after 2 turns | 1 turns (#528) | won back after 2 turns |
| small 9 | +99 | 602 | 449 | Gold | Red | Gold by army after 22 turns | 3 turns (#528) | no |
| medium 9 | +176 | 260 | 268 | Blue | Gold | Gold by army after 1 turns | 5 turns (#608) | no |
| large 8 | +26 | 221 | 2917 | Gold | Blue | Blue by army after 1 turns | 2 turns (#1620) | no |
| large 8 | +38 | 1838 | 2688 | Gold | Blue | Blue by army after 1 turns | 3 turns (#1635) | no |
| large 8 | +41 | 1919 | 2524 | Blue | Gold | Gold by army after 1 turns | 2 turns (#1970) | no |
| large 8 | +42 | 279 | 2961 | Gold | Blue | Blue by army after 1 turns | 1 turns (#1635) | no |
| large 8 | +43 | 1896 | 2782 | Blue | Gold | Gold by army after 1 turns | 2 turns (#1912) | no |
| large 8 | +47 | 389 | 2873 | Gold | Blue | Blue by army after 1 turns | 1 turns (#1635) | no |
| large 8 | +47 | 1630 | 2873 | Gold | Blue | Blue by army after 1 turns | 1 turns (#1635) | no |
| large 8 | +48 | 221 | 2917 | Blue | Gold | Blue by army after 1 turns | 1 turns (#1912) | won back after 1 turns |
| large 8 | +49 | 1995 | 2524 | Blue | Gold | Gold by army after 1 turns | 3 turns (#1912) | no |
| large 8 | +50 | 1846 | 2829 | Blue | Gold | Blue by army after 1 turns | 1 turns (#1912) | won back after 1 turns |
| large 8 | +52 | 221 | 2917 | Blue | Gold | Gold by army after 1 turns | 2 turns (#1912) | no |
| large 8 | +54 | 2041 | 2524 | Blue | Gold | Gold by army after 1 turns | 3 turns (#1912) | no |
| large 8 | +55 | 391 | 2960 | Blue | Gold | Blue by army after 12 turns | 2 turns (#1912) | no |
| large 8 | +61 | 1846 | 2829 | Blue | Gold | Gold by army after 2 turns | 1 turns (#1912) | stood on home after 3 turns |
| large 8 | +64 | 1846 | 2829 | Gold | Blue | Blue by army after 1 turns | 1 turns (#2082) | no |
| large 8 | +65 | 221 | 2917 | Gold | Blue | Blue by army after 1 turns | 3 turns (#1620) | no |
| large 8 | +65 | 814 | 2780 | Gold | Blue | Blue by army after 1 turns | 2 turns (#1620) | no |
| large 8 | +70 | 1896 | 2782 | Gold | Blue | Gold by army after 2 turns | 2 turns (#1620) | won back after 2 turns |
| large 8 | +75 | 2144 | 2826 | Blue | Gold | Gold by army after 1 turns | 3 turns (#1912) | no |
| large 8 | +77 | 221 | 2917 | Blue | Gold | Blue by army after 7 turns | 3 turns (#2099) | no |
| large 8 | +78 | 1630 | 2873 | Blue | Gold | Gold by army after 1 turns | 1 turns (#2099) | stood on home after 3 turns |
| large 8 | +81 | 1630 | 2873 | Gold | Blue | Blue by army after 5 turns | 1 turns (#2137) | stood on home after 1 turns |
| large 8 | +83 | 1105 | 2731 | Gold | Blue | Blue by army after 3 turns | 2 turns (#1620) | no |
| large 8 | +84 | 597 | 2871 | Gold | Blue | Gold by army after 6 turns | 2 turns (#1620) | no |
| large 8 | +84 | 1250 | 2871 | Gold | Blue | Gold by army after 6 turns | 2 turns (#1620) | no |
| large 8 | +84 | 1332 | 2871 | Gold | Blue | none by +200 | 2 turns (#1620) | no |
| large 8 | +84 | 1896 | 2783 | Gold | Blue | Blue by army after 8 turns | 2 turns (#1620) | no |
| large 8 | +85 | 2135 | 2730 | Gold | Blue | Gold by army after 1 turns | 1 turns (#1620) | won back after 1 turns |
| large 8 | +89 | 2205 | 2732 | Blue | Gold | Blue by army after 2 turns | 1 turns (#2099) | won back after 2 turns |
| large 8 | +96 | 266 | 2916 | Gold | Blue | Blue by army after 2 turns | 2 turns (#2201) | no |
| large 8 | +97 | 597 | 2871 | Gold | Blue | Blue by army after 1 turns | 3 turns (#1620) | no |
| large 8 | +97 | 1250 | 2871 | Gold | Blue | Blue by army after 1 turns | 3 turns (#1620) | no |
| large 8 | +101 | 2169 | 2787 | Gold | Blue | Blue by army after 1 turns | 4 turns (#1620) | no |
| large 8 | +145 | 2356 | 2524 | Blue | Gold | Gold by army after 1 turns | 2 turns (#1912) | no |
| large 8 | +181 | 2428 | 2524 | Blue | Gold | Gold by army after 1 turns | 2 turns (#1912) | no |
| large 8 | +186 | 2384 | 2524 | Blue | Gold | Gold by army after 1 turns | 1 turns (#1912) | no |
| large 8 | +195 | 2446 | 2524 | Blue | Gold | Gold by army after 1 turns | 2 turns (#1912) | window cut short |

### ClaimTaken over a clan home

| Map | Turn | Event tile | Home | Clan | Coverage | Land from | Taken by | Land after | Civ before | Civ after | Same-step clan event |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| small 2 | +12 | 77 | 77 | 64 | event tile | Red | Gold | unaligned | Red | unaligned | clanFreed by — |
| small 2 | +60 | 61 | 40 | 12 | detached land | Red | Gold | unaligned | Gold | Gold | — |
| small 2 | +114 | 379 | 379 | 756 | event tile | Blue | Red | unaligned | Blue | unaligned | clanFreed by — |
| small 2 | +115 | 347 | 347 | 759 | event tile | Blue | Red | unaligned | Blue | gone | — |
| small 3 | +21 | 249 | 249 | 42 | event tile | Red | Blue | unaligned | Red | unaligned | clanFreed by — |
| small 3 | +109 | 249 | 249 | 42 | event tile | Blue | Red | Red | Blue | unaligned | clanFreed by — |
| small 3 | +112 | 249 | 249 | 42 | event tile | Red | Blue | Blue | unaligned | Blue | clanJoined by army |
| small 3 | +113 | 249 | 249 | 42 | event tile | Blue | Red | Red | Blue | unaligned | clanFreed by — |
| small 6 | +22 | 714 | 714 | 116 | event tile | Blue | Red | unaligned | Blue | unaligned | clanFreed by — |
| small 9 | +21 | 353 | 353 | 86 | event tile | Gold | Red | unaligned | Gold | unaligned | clanFreed by — |
| small 9 | +25 | 322 | 293 | 134 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +36 | 209 | 209 | 330 | event tile | Gold | Red | unaligned | Gold | unaligned | clanFreed by — |
| small 9 | +39 | 232 | 232 | 395 | event tile | Gold | Red | unaligned | Gold | unaligned | clanFreed by — |
| small 9 | +41 | 292 | 293 | 134 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +42 | 259 | 258 | 41 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +42 | 259 | 258 | 260 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +42 | 259 | 258 | 267 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +42 | 259 | 258 | 370 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +42 | 259 | 258 | 382 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +42 | 259 | 258 | 433 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +78 | 322 | 417 | 173 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +86 | 263 | 263 | 186 | event tile | Gold | Red | unaligned | Gold | unaligned | clanFreed by — |
| small 9 | +87 | 322 | 417 | 173 | detached land | Gold | Red | unaligned | Gold | Gold | — |
| small 9 | +107 | 384 | 353 | 418 | detached land | Red | Gold | unaligned | Red | Red | — |
| small 9 | +121 | 449 | 449 | 602 | event tile | Red | Gold | unaligned | unaligned | Gold | clanJoined by army |
| large 8 | +13 | 2827 | 2828 | 1741 | detached land | Gold | Blue | unaligned | Gold | gone | — |
| large 8 | +26 | 2917 | 2917 | 221 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +26 | 2917 | 2961 | 279 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +27 | 2827 | 2827 | 1888 | event tile | Gold | Blue | unaligned | Gold | gone | — |
| large 8 | +32 | 2872 | 2873 | 389 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +32 | 2872 | 2872 | 1332 | event tile | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +32 | 2872 | 2873 | 1630 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +39 | 2874 | 2920 | 1956 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +42 | 2961 | 2961 | 279 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +43 | 2782 | 2782 | 1896 | event tile | Blue | Gold | unaligned | Blue | unaligned | clanFreed by — |
| large 8 | +44 | 2826 | 2873 | 389 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +44 | 2826 | 2873 | 1630 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +44 | 2826 | 2920 | 1956 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +50 | 2829 | 2829 | 1846 | event tile | Blue | Gold | unaligned | Blue | unaligned | clanFreed by — |
| large 8 | +61 | 2829 | 2829 | 1846 | event tile | Blue | Gold | unaligned | Blue | unaligned | clanFreed by — |
| large 8 | +65 | 2780 | 2780 | 814 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +65 | 2917 | 2917 | 221 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +72 | 2782 | 2782 | 1896 | event tile | Blue | Gold | Gold | unaligned | Gold | clanJoined by army |
| large 8 | +81 | 2873 | 2873 | 1630 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +82 | 2874 | 2874 | 389 | event tile | Gold | Blue | Blue | Blue | gone | — |
| large 8 | +82 | 2874 | 2874 | 2168 | event tile | Gold | Blue | Blue | new clan | Blue | clanJoined by army |
| large 8 | +83 | 2731 | 2731 | 1105 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +84 | 2871 | 2917 | 221 | event tile | Gold | Blue | unaligned | unaligned | Blue | clanJoined by army |
| large 8 | +84 | 2871 | 2916 | 266 | detached land | Gold | Blue | unaligned | Gold | Gold | — |
| large 8 | +84 | 2871 | 2871 | 597 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +84 | 2871 | 2871 | 1250 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +84 | 2871 | 2871 | 1332 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +85 | 2730 | 2730 | 2135 | event tile | Gold | Blue | unaligned | Gold | unaligned | clanFreed by — |
| large 8 | +90 | 2781 | 2828 | 1789 | detached land | Gold | Blue | unaligned | Blue | Blue | — |
| large 8 | +90 | 2781 | 2781 | 1857 | event tile | Gold | Blue | Blue | Blue | Blue | — |
| large 8 | +90 | 2781 | 2827 | 2175 | detached land | Gold | Blue | unaligned | Blue | Blue | — |
| large 8 | +91 | 2873 | 2826 | 2175 | detached land | Blue | Gold | unaligned | Blue | Blue | — |
| large 8 | +91 | 2732 | 2732 | 2205 | event tile | Gold | Blue | Blue | unaligned | Blue | clanJoined by army |
| large 8 | +96 | 2916 | 2916 | 266 | event tile | Gold | Blue | Blue | Gold | unaligned | clanFreed by — |
| large 8 | +97 | 2871 | 2871 | 597 | event tile | Gold | Blue | Blue | Gold | unaligned | clanFreed by — |
| large 8 | +97 | 2871 | 2871 | 1250 | event tile | Gold | Blue | Blue | Gold | unaligned | clanFreed by — |

### Latest inspect reason

| Map | Turn | Civ | Army | At | Reason |
| --- | --- | --- | --- | --- | --- |
| small 2 | +20 | Red | 466 | (-1, -6) | 300 · wins clan 122 at (0, -5): its people are worth the march from the stores |
| small 2 | +20 | Gold | 468 | (-15, 14) | 300 · wins clan 533 at (-15, 14): its people are worth the march from the stores |
| small 2 | +20 | Gold | 472 | (-9, 8) | 300 · wins clan 3 at (-4, 9): its people are worth the march from the stores |
| small 2 | +20 | Blue | 518 | (7, 6) | 300 · its pack is low: it forages at its post at (7, 6) |
| small 2 | +20 | Blue | 523 | (-2, 3) | 300 · wins clan 189 at (-5, 3): its people are worth the march from the stores |
| small 2 | +20 | Gold | 524 | (-10, 13) | 300 · wins clan 487 at (-4, 14): its people are worth the march from the stores |
| small 2 | +20 | Red | 537 | (-2, -1) | 300 · wins clan 386 at (-2, -1): its people are worth the march from the stores |
| small 2 | +40 | Red | 466 | (-6, -3) | 320 · wins clan 379 at (0, -1): its people are worth the march from the stores |
| small 2 | +40 | Blue | 523 | (3, 2) | 320 · hungry: it marches home to its supply post at (3, 2) |
| small 2 | +40 | Blue | 568 | (0, 4) | 320 · hungry: it marches home to its supply post at (3, 2) |
| small 2 | +40 | Gold | 571 | (-8, 7) | 320 · wins clan 3 at (-4, 9): its people are worth the march from the stores |
| small 2 | +40 | Red | 581 | (-8, -6) | 320 · hungry: it marches home to its supply post at (-8, -6) |
| small 2 | +40 | Red | 589 | (-5, -1) | 320 · its pack is low and the land here is bare: it marches home to its supply post at (-8, -6) |
| small 2 | +40 | Gold | 591 | (-9, 8) | 320 · wins clan 189 at (-5, 3): its people are worth the march from the stores |
| small 2 | +40 | Blue | 596 | (0, 4) | 320 · wins clan 335 at (-4, 7): its people are worth the march from the stores |
| small 2 | +40 | Gold | 597 | (-10, 12) | 320 · wins clan 172 at (-6, 9): its people are worth the march from the stores |
| small 2 | +60 | Red | 466 | (-6, -4) | 340 · hungry: it marches home to its supply post at (-8, -6) |
| small 2 | +60 | Blue | 523 | (0, 4) | 340 · wins clan 3 at (-4, 9): its people are worth the march from the stores |
| small 2 | +60 | Gold | 591 | (-14, 7) | 340 · frees and wins clan 435 at (-6, -4): there's time to hold its home |
| small 2 | +60 | Blue | 600 | (2, 2) | 340 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +60 | Red | 601 | (4, -14) | 340 · wins clan 348 at (4, -10): its people are worth the march from the stores |
| small 2 | +60 | Blue | 618 | (0, 3) | 340 · posted at (0, 3), between its store and the frontier |
| small 2 | +60 | Gold | 626 | (-13, 12) | 340 · hungry: it marches home to its supply post at (-13, 12) |
| small 2 | +60 | Gold | 631 | (-13, 12) | 340 · hungry: it marches home to its supply post at (-13, 12) |
| small 2 | +80 | Gold | 591 | (-14, 10) | 360 · frees and wins clan 435 at (-6, -4): there's time to hold its home |
| small 2 | +80 | Blue | 600 | (0, 5) | 360 · wins clan 3 at (-4, 9): it can arrive before a rival |
| small 2 | +80 | Red | 640 | (-2, -9) | 360 · posted at (-2, -9), between its store and the frontier |
| small 2 | +80 | Blue | 658 | (3, 2) | 360 · hungry: it marches home to its supply post at (3, 2) |
| small 2 | +80 | Blue | 669 | (0, 2) | 360 · posted at (0, 2), between its store and the frontier |
| small 2 | +80 | Gold | 672 | (-13, 12) | 360 · hungry: it marches home to its supply post at (-13, 12) |
| small 2 | +80 | Red | 674 | (-1, -11) | 360 · hungry: it marches home to its supply post at (-2, -9) |
| small 2 | +80 | Gold | 675 | (-12, 11) | 360 · hungry: it marches home to its supply post at (-13, 12) |
| small 2 | +80 | Red | 687 | (-4, -10) | 360 · posted at (-2, -9), between its store and the frontier |
| small 2 | +100 | Gold | 591 | (-14, 10) | 380 · frees and wins clan 435 at (-6, -4): there's time to hold its home |
| small 2 | +100 | Blue | 600 | (3, 2) | 380 · hungry: it marches home to its supply post at (3, 2) |
| small 2 | +100 | Blue | 669 | (0, 3) | 380 · posted at (0, 3), between its store and the frontier |
| small 2 | +100 | Red | 707 | (-2, -9) | 380 · posted at (-2, -9), between its store and the frontier |
| small 2 | +100 | Gold | 708 | (-13, 12) | 380 · hungry: it marches home to its supply post at (-13, 12) |
| small 2 | +100 | Red | 716 | (-2, -13) | 380 · posted at (-2, -9), between its store and the frontier |
| small 2 | +100 | Red | 720 | (-4, -10) | 380 · posted at (-2, -9), between its store and the frontier |
| small 2 | +100 | Blue | 721 | (0, 3) | 380 · posted at (0, 3), between its store and the frontier |
| small 2 | +100 | Gold | 729 | (-8, 7) | 380 · wins clan 26 at (-5, 9): its people are worth the march from the stores |
| small 2 | +120 | Gold | 591 | (-6, 5) | 400 · frees and wins clan 135 at (-9, -5): there's time to hold its home |
| small 2 | +120 | Blue | 600 | (-2, 4) | 400 · its pack is low: it forages at its post at (-2, 4) |
| small 2 | +120 | Red | 707 | (0, -12) | 400 · posted at (-1, -1), between its store and the frontier |
| small 2 | +120 | Gold | 708 | (-6, 6) | 400 · wins clan 26 at (-5, 9): its people are worth the march from the stores |
| small 2 | +120 | Gold | 729 | (-11, 11) | 400 · wins clan 368 at (-6, 10): its people are worth the march from the stores |
| small 2 | +120 | Red | 745 | (-1, -1) | 400 · posted at (-1, -1), between its store and the frontier |
| small 2 | +120 | Blue | 754 | (2, 2) | 400 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +120 | Blue | 758 | (2, 2) | 400 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +120 | Red | 760 | (-5, 3) | 400 · its pack is low: it forages at its post at (-5, 3) |
| small 2 | +140 | Gold | 591 | (-13, 12) | 420 · defends its capital from rival army 707 |
| small 2 | +140 | Blue | 600 | (-1, 3) | 420 · marches to a raiding post at (1, -1) to take a rival's land |
| small 2 | +140 | Red | 707 | (-6, 2) | 420 · marches on Gold's capital at (-13, 12): it outweighs it |
| small 2 | +140 | Red | 745 | (-1, -1) | 420 · posted at (-1, -1), between its store and the frontier |
| small 2 | +140 | Blue | 754 | (0, 2) | 420 · posted at (0, 2), between its store and the frontier |
| small 2 | +140 | Blue | 758 | (0, 2) | 420 · posted at (0, 2), between its store and the frontier |
| small 2 | +140 | Red | 760 | (-1, -1) | 420 · posted at (-1, -1), between its store and the frontier |
| small 2 | +140 | Gold | 781 | (-10, 9) | 420 · defends its capital from rival army 707 |
| small 2 | +140 | Gold | 799 | (-13, 12) | 420 · hungry: it marches home to its supply post at (-13, 12) |
| small 2 | +160 | Gold | 591 | (-13, 12) | 440 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +160 | Blue | 600 | (3, 2) | 440 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +160 | Red | 707 | (-5, -1) | 440 · fills its pack at its settlement at (-5, -1), its supply post, before it sets out |
| small 2 | +160 | Red | 745 | (-1, -1) | 440 · posted at (-1, -1), between its store and the frontier |
| small 2 | +160 | Blue | 754 | (0, 2) | 440 · posted at (0, 2), between its store and the frontier |
| small 2 | +160 | Blue | 758 | (0, 2) | 440 · posted at (0, 2), between its store and the frontier |
| small 2 | +160 | Red | 760 | (-1, -1) | 440 · posted at (-1, -1), between its store and the frontier |
| small 2 | +160 | Gold | 781 | (-11, 11) | 440 · wins clan 368 at (-6, 10): its people are worth the march from the stores |
| small 2 | +160 | Gold | 827 | (-11, 11) | 440 · wins clan 26 at (-5, 9): its people are worth the march from the stores |
| small 2 | +180 | Gold | 591 | (-13, 12) | 460 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +180 | Blue | 600 | (2, 2) | 460 · fills its pack at its capital, its supply post, before it sets out |
| small 2 | +180 | Red | 707 | (-3, -1) | 460 · defends clan 761 at (1, -1): rival army 600 threatens its home |
| small 2 | +180 | Red | 745 | (-1, -1) | 460 · posted at (-1, -1), between its store and the frontier |
| small 2 | +180 | Blue | 754 | (0, 2) | 460 · posted at (0, 2), between its store and the frontier |
| small 2 | +180 | Blue | 758 | (0, 2) | 460 · posted at (0, 2), between its store and the frontier |
| small 2 | +180 | Red | 760 | (-1, -1) | 460 · posted at (-1, -1), between its store and the frontier |
| small 2 | +180 | Gold | 781 | (-9, 8) | 460 · wins clan 26 at (-5, 9): its people are worth the march from the stores |
| small 2 | +200 | Gold | 591 | (-13, 12) | 480 · defends its capital from rival army 707 |
| small 2 | +200 | Blue | 600 | (-1, 3) | 480 · marches to a raiding post at (1, -1) to take a rival's land |
| small 2 | +200 | Red | 707 | (-6, 2) | 480 · marches on Gold's capital at (-13, 12): it outweighs it |
| small 2 | +200 | Red | 745 | (-1, -1) | 480 · posted at (-1, -1), between its store and the frontier |
| small 2 | +200 | Blue | 754 | (0, 2) | 480 · posted at (0, 2), between its store and the frontier |
| small 2 | +200 | Blue | 758 | (0, 2) | 480 · posted at (0, 2), between its store and the frontier |
| small 2 | +200 | Red | 760 | (-1, -1) | 480 · posted at (-1, -1), between its store and the frontier |
| small 2 | +200 | Gold | 867 | (-13, 12) | 480 · defends its capital from rival army 707 |
| small 2 | +200 | Gold | 870 | (-12, 11) | 480 · defends its capital from rival army 707 |
| medium 8 | +20 | Red | 755 | (9, 12) | 299 · its pack is low: it forages at its post at (9, 12) |
| medium 8 | +20 | Red | 765 | (8, 8) | 299 · hungry: it marches home to its supply post at (8, 8) |
| medium 8 | +20 | Red | 767 | (3, 15) | 299 · its pack is low: it forages at its post at (3, 15) |
| medium 8 | +40 | Red | 755 | (11, 6) | 319 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +40 | Red | 765 | (9, 12) | 319 · wins clan 777 at (-1, 17): its people are worth the march from the stores |
| medium 8 | +40 | Red | 879 | (6, 5) | 319 · wins clan 257 at (2, 6): its people are worth the march from the stores |
| medium 8 | +60 | Red | 755 | (10, 6) | 339 · hungry: it marches home to its supply post at (8, 8) |
| medium 8 | +60 | Red | 913 | (10, 6) | 339 · hungry: it marches home to its supply post at (8, 8) |
| medium 8 | +80 | Red | 956 | (11, 6) | 359 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +80 | Red | 957 | (8, 10) | 359 · wins clan 257 at (2, 6): its people are worth the march from the stores |
| medium 8 | +100 | Gold | 974 | (-14, 14) | 379 · hungry: it marches home to its supply post at (-16, 16) |
| medium 8 | +100 | Gold | 975 | (-12, 12) | 379 · its pack is low and the land here is bare: it marches home to its supply post at (-16, 16) |
| medium 8 | +100 | Red | 978 | (6, 5) | 379 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +100 | Red | 979 | (8, 5) | 379 · wins clan 257 at (2, 6): its people are worth the march from the stores |
| medium 8 | +100 | Red | 980 | (11, 6) | 379 · wins clan 345 at (8, -1): its people are worth the march from the stores |
| medium 8 | +100 | Gold | 981 | (-15, 15) | 379 · wins clan 361 at (-18, 13): its people are worth the march from the stores |
| medium 8 | +120 | Gold | 974 | (-12, 12) | 399 · wins clan 544 at (-18, 14): its people are worth the march from the stores |
| medium 8 | +120 | Gold | 994 | (-13, 13) | 399 · wins clan 361 at (-18, 13): its people are worth the march from the stores |
| medium 8 | +120 | Red | 999 | (10, 5) | 399 · hungry: it marches home to its supply post at (8, 8) |
| medium 8 | +120 | Red | 1001 | (6, 5) | 399 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +140 | Gold | 974 | (-15, 15) | 419 · hungry: it marches home to its supply post at (-16, 16) |
| medium 8 | +140 | Gold | 1023 | (-11, 11) | 419 · wins clan 544 at (-18, 14): its people are worth the march from the stores |
| medium 8 | +140 | Red | 1025 | (11, 6) | 419 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +140 | Red | 1027 | (8, 10) | 419 · wins clan 257 at (2, 6): its people are worth the march from the stores |
| medium 8 | +160 | Gold | 1045 | (-15, 15) | 439 · wins clan 361 at (-18, 13): its people are worth the march from the stores |
| medium 8 | +160 | Gold | 1048 | (-11, 11) | 439 · hungry: it marches home to its supply post at (-16, 16) |
| medium 8 | +160 | Red | 1050 | (6, 5) | 439 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +160 | Red | 1051 | (8, 5) | 439 · wins clan 257 at (2, 6): its people are worth the march from the stores |
| medium 8 | +160 | Red | 1053 | (11, 6) | 439 · wins clan 345 at (8, -1): its people are worth the march from the stores |
| medium 8 | +160 | Gold | 1054 | (-14, 17) | 439 · posted at (-14, 17), between its store and the frontier |
| medium 8 | +180 | Gold | 1045 | (-11, 11) | 459 · hungry: it marches home to its supply post at (-16, 16) |
| medium 8 | +180 | Red | 1075 | (10, 5) | 459 · hungry: it marches home to its supply post at (8, 8) |
| medium 8 | +180 | Red | 1077 | (6, 5) | 459 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +180 | Gold | 1078 | (-14, 14) | 459 · wins clan 544 at (-18, 14): its people are worth the march from the stores |
| medium 8 | +200 | Gold | 1045 | (-15, 15) | 479 · wins clan 361 at (-18, 13): its people are worth the march from the stores |
| medium 8 | +200 | Gold | 1103 | (-10, 9) | 479 · wins clan 544 at (-18, 14): its people are worth the march from the stores |
| medium 8 | +200 | Red | 1106 | (11, 6) | 479 · wins clan 495 at (4, 5): its people are worth the march from the stores |
| medium 8 | +200 | Red | 1108 | (8, 10) | 479 · wins clan 257 at (2, 6): its people are worth the march from the stores |
