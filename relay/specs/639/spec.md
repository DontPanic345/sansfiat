# #639 · Win a clan at its home

Can a player or the AI change Standing by committing warriors where people live, and tell from one turn's outcome whether staying gains those people? The observable cost is a real army's walk, food and absence from another home. The player uses the existing Raise, Move and End turn actions. A resident's civ, the owner of its home tile and the army standing there are three separate facts.

This is the spec-only benchmark on relay/639-base. The manifest and briefs describe the build that would follow. The issue selects only this Astra medium spec session. No game changes, design-ledger edits or later sessions are part of this submission.

## Resolution

After movement, fighting, retreat, surrender, capital fall and the ordinary claim step, read each surviving camp's physical tile and civ once. For each living clan read its current home. A single army civ on that tile acts once per resident, irrespective of stack count, zone, scout presence, tile owner or which civ leads. Apply this table to the owner at the start of that assessment.

| Army civs on home | Clan before | Clan after | What the player learns |
|---|---|---|---|
| Zero or several | Any | Same | No military change |
| A alone | None | A | Army won it |
| A alone | A | A | No new event or join |
| A alone | B | None | A freed it. Stay alone one more end to win it |

A release is a completed change with a cause, never a pending order. One marker records A and the completed turn for display/inspection. A new turn or another alignment clears the hint. Another civ can win a still-free clan when it gets there. Two ends may be separated by any interval. A clan that moves is assessed at its new home. Do not transfer an entire family when an army occupies one member's home.

Keep founding's reach assignments and normal daughter inheritance. Remove the blanket land pass on founding, claim editing, land taking, settlement founding and each lean turn. Territory, capture of land and the capital-fall procedure keep their own rules. Where an army takes a capital, fall releases that civ's clans first; the end-of-turn occupation then sees the surviving world, including any now-free residents on that exact tile. A distant civilian released by fall gets no military marker.

Market trade and lean resolution keep their existing earlier slot. Preserve accumulated leaning and gift provenance at military release. A sufficiently drawn free clan can join at the next ordinary lean phase, wherever its home is, without a reserved turn or immunity. A different market outcome before the next assessment can change what that warrior finds. Keep the existing off-land aligned defection and daughter rules of clans.md Decided 3. Use causal events to distinguish an economic join from a warrior's act. End-turn scores use the final population and allegiance.

The Standing numerator is the people of aligned clans plus every unit of that civ, scouts included. The denominator includes unaligned people and all units exactly once. Claim edits and muster alone leave the ratio unchanged. Remove the territorial component in stats, judge and renderers. Keep observations of land ownership for other purposes.

## What the player reads

Keep clan cloth and distant circles coloured by actual civ and neutral ones pale. Selection and text identify every resident by ID and owner, even for shared homes, rival clans and clans outside the current market. For a release the panel, feed and text identify the freeing army's civ. Make the conditional next end clear to the player and neutral observers. game.inspect('#ID') exposes nullable civ and freedBy; game.inspect(tile).civ remains the land reading. Save/load must reproduce the same turn's hint. Replace old claims about land joins everywhere a player meets them, including Reach orders and Standing tooltips.

## Shape and handoffs

Easel and Canvas. The occupation table, accounting, public view, stages and historical control have definite outcomes. Which homes an army should prioritise, when it should stay for the second turn and when defence warrants the lost opportunity are decisions that require play. They belong together in the last step.

| Step | Provides | Evidence in this directory |
|---|---|---|
| 1 · easel | Occupation, leaning, events, public inspect fields, Standing and its consumers | rules.md, with page and arithmetic checkpoints |
| 2 · easel | Clan and Reach views, two watchable cases, repeatable player fork | view.md and play-clans.mjs |
| 3 · easel | Four controller readings from actual games, easel AI opportunities before tuning | judge.md and the named sweep report |
| 4 · canvas | Shared planner for winning and defending homes, integrated player and AI proof | planner.md and play-front.mjs |

Only build-4 searches for what works. It can revise the easel. Give it measured front positions rather than a long sweep to run. The field question is whether it secures or saves people against a realistic alternative, including the cost of leaving another home. Higher aggregate Standing for one colour is no proof when every colour uses the planner.

## Decisions for the owner

1. The release marker identifies the freeing civ only on the completed release turn. The feed retains the history. After a gap the next occupation reads current allegiance.
2. Release preserves earned market leanings and precedes the next ordinary lean assessment. This gives a visible freed turn without moving trade or creating a special delay. A surviving army acts on residents after a capital fall as on any other home.
3. Reach in the judge preserves the M5 two-order policy, including the historical claim target search even when the page stops promising people for paint. The four readings distinguish the watched all-AI game, idle led game, piece's led planner and historical Reach player. Show each at its own game end and label it.
4. Design says Reach names a claim that brings a clan and the feed names land as a cause (page.md Decided 2 and 4). Here only a warrior or the existing market rule earns that join in play. Keep the Reach line, show the relevant army or market action, and keep the claim's actual border effect visible.

## What review plays and measures

Run the two short page scripts on the final revision. Start with the small 2 claim fork from baseline.md, then the small 6 front. Open the two cases from Start → Tests and advance to the holds for mixed residents, a gap and a contested home. Load the saved release turn in the page and text view. For each owner line in checks.md read the named fields and turn and try the specified control. For D6 watch real attack and defence outcomes, an alternative the army passes over and a branch that yields the home. An empty opportunity count cannot pass. For D8 reconcile one complete Reach replay with its own row and inspect the coverage of all civs. Keep counts and replay commands in the evidence file, including any failure.

Use origin/relay/639-base for old readings. Build-3 takes the long control measurements. Review may run the final sweep once after planner changes and report Standing, places, doubt and health beside the verified base. Mark an intermediate planner report with its revision. Give each owner line its own verdict. Keep benchmark findings here and leave the PR unmerged.
