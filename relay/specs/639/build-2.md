# Build 2 · Read allegiance and watch it change

Read rules.md for the engine state and capture checkpoints. Implement clan selection, map feedback, full text coverage and the two Tests-screen cases. Write replay commands, turn and ID readings, text output, controls and verdicts in relay/specs/639/view.md. Put the repeatable short retro-page script in relay/specs/639/play-clans.mjs. Keep full game play out of CI.

Use the existing map cloth/circle and pale neutral tint. A clan's explicit owner is clan.civ wherever it lives. For a release on the current completed turn use the core's nullable freedBy; in the clan panel and normal play text say whose army freed it and that staying alone on its home another turn wins it. Use “yours” only for the led civ. Include rival and unaligned clans away from the player's market in the text view, addressable by clan ID (a compact roster by civ is enough). Keep visible reasons for military freeing, joining, gifts and trade distinct. Inspect already shares the engine reading. Confirm save/load and old hint expiry. Split roster and clan prose into cli/src/view_clans.rs and www/panels-clan.js. Check feed.js, inspect.js, panels-land.js, the Standing tooltip and the end screen for obsolete causes. Keep claim editing and land orders usable.

Update core/src/outlook.rs and its text/page callers so Reach can name a feasible army order to a home, a hold to finish, a market gift or an actual land objective as appropriate. A connected paint no longer advertises joined people. Preserve the pure claim_to tile path for build-3's historical control even though that offer disappears from the public clan guidance. Avoid duplicating a strategic planner in the outlook.

Register exactly two short StageSpec JSONs in core/stage and stage_test::LIST. First show a fed mobile army, a mixed household tile (unaligned and rival residents), instant join versus freedom, a gap/return and persistence after departure. Second separate claim/zone/scout-only residents from a home with two surviving rival camps, and contrast a sole-civ camp home. Include Standing across raising or claiming with a known positive neutral population on owned land. Keep homes alive and stable with food. Anchor holds to IDs or all residents with positive counts: stage_fact's first clan at a mark cannot prove both. Read the actual end-turn state in core. If extending stage_fact.rs, split clan/Standing fact evaluation and words into stage_fact/clans.rs. Use real orders, observed turns and visible core verdicts. Update stage list/UI pins and retire obsolete claims in page scripts. Run targeted checks, then engine/check.sh once.

## Checks owned by this step

## AC7

The rules are shown on one or two stage tests.

**Step:** build-2

**Page:** From Start open Tests, pick each new case, advance through the named turns, select the resident and watch cloth, border, armies and core verdict.

**Support:** Exactly two listed JSON cases. Test-list and verdict pins pass. Perturb occupation locally to confirm the relevant hold fails, then restore.

**Met:** Both cases visibly illustrate the conditions and finish held. An empty tile, dead test subject or green verdict with the wrong scene fails.

## D7

The page and the text view show each clan's civ. A rival's clan that a warrior made unaligned this turn shows that one more turn makes it yours. `game.inspect` gives a clan's civ, and the civ that made it unaligned.

**Step:** build-2

**Page:** On a real front select the same clan before freeing, on the freed turn and next end. Cycle through co-residents, select the occupier and check game.inspect('#ID') for each. Save and reload the freed turn.

**Support:** Read play --game for those saves, including a rival and a clan outside the largest/market lists. In a gap fork wait away, inspect again and check the hint expires.

**Met:** Owner or unaligned is explicit for each ID, independent of border tint. On release panel and text identify the civ that can finish next turn. Inspect returns real owner and releasing civ. No stale promise after waiting, joining by market, or capture.
