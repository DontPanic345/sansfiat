# build-3 · the clan in the player's view

Measured with build-3's engine (`SAVE_VERSION` 35, the rule of build-2). Games: small 2, seed 2, Red
(civ 453) leads, the others on the AI. The CLI reads `sansfiat play --game FILE`; the page reads the
same game through `www/play/win.mjs`.

## Reach at the pick and after raising (small 2, Red)

Both are the CLI's `reach:` line at the pick (turn 281), before and after one warrior is raised at the
capital (166).

- At the pick (no army), the line says what must happen, and the order it prints is legal:
  `reach: in reach: raise an army at your capital and march it to clan 10 at (-3, -12): 2 turns to march,
  then one turn end on its home`, with the raise `{"type":"raise","n":1}` and, under the land,
  `the raise above starts it at your capital; then march it to clan 10 at 300 (-3, -12): 2 turns, then one turn end there`.
- After raising (army 459 at 166, its store full), the line names the army:
  `reach: in reach: army 459 can win clan 10 at (-3, -12) in 3 turns: 2 turns to march there, then one turn end on its home`,
  and the printed order is `{"type":"move","unit":459,"to":300}  march army 459 to clan 10 at 300 (-3, -12): 2 turns, then one turn end there`.
  `move` to 300 is accepted by the engine (`cli/tests/play.rs`, the claim-order test, runs it).

The real opening (the orders in `rule-lines.txt`: raise, then the army to 155) puts clan 189 under Red's
army at +4, and at +6 the army is on clan 29's home (155). The clan-29 readings below are at the view of
turn 287 (six End turns after the pick at 281) and turn 288.

## The release, CLI and page

| View | Clan 29 (home 155) | Where it is read |
|---|---|---|
| 287 | unaligned; `freed {by: 453 Red, from: 455 Gold, turn: 286}`; `freshRelease: true` | `sansfiat inspect` (top-level `civ` is `null`, `landCiv` `null`) |
| 287 | roster line `freed this turn: clan 29 at 155 (-9, 8) by Red from Gold: one more turn here makes it yours` | CLI text view |
| 287 | panel `Civ: None (unaligned)`, tip `Freed by Red’s army from Gold this turn: one more turn here makes it yours`; feed `Clan 29 is freed from Gold by Red's army at (-9, 8)` | page, `release-panel.png` and the page feed |
| 287 | reason line in the panel: `286 freed from Gold by Red's army at (-9, 8)` | `release-panel.png` |
| 288 | Red's, won by the army on its home at the end of 287; `freed` cleared; `freshRelease: false` | inspect, panel (the fresh cue is gone) |

Clan 472 (home 286, Red's, freed by Gold at 286) shows the rival's side in the same roster:
`freed this turn: clan 472 at 286 (-4, 4) by Gold from Red: lost to Gold` (CLI). It is Gold's at 288
(the rule.md table). The page's readings of 472 were not taken.

The inspect's top-level `civ` is the clan's civ (`null` while unaligned); `landCiv` is the tile's owner.
At 288 clan 29's home 155 is on no civ's land, so `landMatches` is false; the check is shown, not inferred.

## Files

- `release-panel.png`: the page at turn 287, clan 29's panel (Civ, the fresh reason in its Why list).
- `release-feed.png`: the same turn with the feed open, the release entry.
- Page script: `engine/www/play/win.mjs` (in `all.mjs`'s run). It checks each point above and exits non-zero on a miss.
- CLI regressions: `cli/tests/play.rs` (`the_claim_order_names_every_tile_of_the_land_and_the_army_march_is_accepted`),
  `core/tests/outlook.rs` (the home in reach, its blocked order, no fight, the claim alone brings nothing).
- Expiry: the release is cued for one turn only. The script's army stays on the home and wins the clan at 287,
  so it never marches away; the 288 check covers the suppressed cue, and the CLI at 288 has no `freed this turn` line for clan 29.

## Builder's notes for the next step

- `outlook::home_to` runs one `units::path_between` per (army, clan) pair, with the army's turns from `units::turns`.
  The brief asked to avoid repeated full searches from one origin; a shared cost map would need the planner's private
  path cache, so this step reads each pair. It runs on every view read (CLI and page), not in the sweep. Time it
  on medium before a fight-heavy piece relies on it.
- `Reach.home` replaces `Reach.claim`; `outlook::claim_to` stays for `script::Reach`, which still reads it.
