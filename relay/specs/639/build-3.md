# Build 3 · Measure the player who claims and guards

Port the historical policy in relay/retro/m5/game/reach.py into a small native judge player. Each turn before end read the starting position as the text script does. With fewer than four warriors at the capital try one legal warrior raise, preferentially into the capital army. Send the available connected claim_to path plus the current claim. Keep the two actions in that order. No marching, gifts or oracle. Preserve target selection and tie-breaks of the original claim offer even on the new rules. Use Action through the led player's door. Put the guard target with a note in core/src/data/game.rs. Share the claim helper with outlook; the visible Reach panel may now recommend different actions.

Extend cli/src/sweep_led.rs, using a separate sweep_reach.rs for the policy/report helper as needed. For each retro map and each civ in ID order print and serialize Standing and place in four columns: AI (watched all-AI game at its recorded end), idle (led, no orders), piece (led by script::Auto through act), Reach (led by the two-rule policy). Use actual rank_of, same seed, pick, config, extra null draws and end conditions. Label horizons, since led fall and watched end can differ. A watched game's +200 sample can be after its result or before its turn limit: take the frozen end or continue a copy to its end. Preserve existing fields and report modes except obsolete Standing land parts. No historical results hard-coded as runs.

Write relay/specs/639/judge.md with the four-way rows, map/civ coverage, rank and share by independent replay for one Reach row, page opening and matched orders. Run the assistant sweep once on the easel, capture JSON under relay/specs/639/ and exercise text rendering of the same rows. Record pre-games, digest mismatches and panics. For the reference use origin/relay/639-base, cached measurements only with verified matching game tree; port the same Reach policy to a scratch base harness or use the original script for the reference. Keep the old and new scores labelled by revision. Also record a bounded small 2 and small 6 pre-canvas trace: competing non-capital homes, threatened own homes, army orders/reasons, wins, frees, losses, people and turns. Hand the canvas specific saves or deterministic action sequences for quick forks. A long sweep is no substitute for these cases. Run engine/check.sh once on changed engine.

## Checks owned by this step

## D8

`sweep --judge` runs the Reach player as a fourth control. Each civ's row gives its Standing and place beside the AI's, idle's and the piece's.

**Step:** build-3

**Page:** Lead Red on small 2 from the pick. Execute the Reach opening's legal Raise and connected Claim, end and inspect the capital, clan and Standing. Compare the matching first Reach orders in the judge trace.

**Support:** Port relay/retro/m5/game/reach.py. Cross-check a complete civ's Standing and place with an independent replay. In judge.md verify all seven maps and every civ row in text and JSON with four identified sources.

**Met:** The page and replay agree at the checkpoint, and every row has measured Standing and place for Reach, AI, idle and piece. A missing run, a duplicate value copied from another controller or only totals fails.
