# Build 4 · Choose whom to win and whom to defend

The easel supplies exact home occupation, release-turn state, market/claim separation, two stages, readable panels, a Reach control and short field checkpoints in rules.md, view.md and judge.md. Shape the strategy in units/ai.rs and a new units/ai/clans.rs. Split the clan targeting and associated paths out of the 631-line planner. You may change the easel where real play exposes a flaw. Record any design choice, the reason and the before/after cases.

Plan for actual homes, including unaligned people on friendly land, rival clans off rival land and several households worth one walk. Consider people gained or protected, approach and two-end cost, supply, credible opposition, leaving a capital or a threatened home uncovered, and other friendly armies already committed. Show that an army can hold through the second end, redirect if the home moves, decline a bad target and defend before or at a rival arrival. Retain the ordinary feed, fall, muster, gifts, land, fight and order rules. The AI and Auto share one deterministic policy and use the player's legal orders. No bonuses to AI, free claims, free units or special capture code. Put new numeric parameters, if needed, beside PLAN with one reason. Choose ranking, priorities and any weights by short play. A scripted preference for a fixture or a raw count of orders is insufficient.

Use small 2 Red for the player script and small 6 for a close-front fork, using a normal player's legal approach to create pressure when necessary. Give the same opportunity to the easel policy or use the existing save/withdraw action fork on the new rules. Follow the relevant army until the attacked clan is won and the threatened one secured or lost. Include missed opportunities and reasons; one cherry-picked neutral join does not prove strategy. Read behaviour against population and cost, without a prescribed win-rate or score threshold. Run only short pointed field games and focused tests plus the required engine/check.sh. Review owns the optional final sweep. Save a repeatable page check as relay/specs/639/play-front.mjs and the decisions, controls, turns and observed outcomes in relay/specs/639/planner.md.

## Checks owned by this step

## Goal

As a player, I win a clan by sending a warrior to stand on its home, and I can see on the page and in the text view which civ each clan belongs to and when one more turn will make a freed clan mine. The AI wins and defends clans the same way.

**Step:** build-4

**Page:** On small 2 lead Red. Raise one warrior, select its army, Move to a non-capital clan home, end until arrival, hold or leave. Cycle to the clan at each change. Replay the front as a watcher and follow the AI's army.

**Support:** Save the led game at release and at capture. Compare play --game and inspect on both saves. Read the AI capture and defence forks in planner.md.

**Met:** A player can name the owner, see whom another turn of occupation benefits and predict the next owner. AI armies win and keep people by the same transitions. Missing text, a misleading hint or only incidental AI gains fails.

## D6

The AI and its planner (`units/ai.rs`) play by the new rule, and makes clever strategic decisions about which clans to take and which to defend.

**Step:** build-4

**Page:** Watch small 2 and the small 6 front. Follow a decision between feasible homes, an extra end to finish a release, and a decision to stand on or return to a threatened friendly home. Select army and clan, record destination, reason, rival approach and result.

**Support:** At the same turn replay the same seed/civ with the easel planner or a led hold/withdraw fork. Count eligible opportunities, attempted and completed wins and defended or lost people over that window. Show an alternative target and the cost of yielding the defence.

**Met:** The chosen orders secure people worth the walk and protect a clan that the control loses or frees. A generic border patrol, an incidental join or a reason without the resulting motion fails.
